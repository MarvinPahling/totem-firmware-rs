//! Battery test for the TOTEM (Seeed XIAO nRF52840).
//!
//! Advertises as a discoverable BLE device so you can check that the board runs from
//! the battery alone. The advertised name carries the live measurement, for example
//! `TOTEM BAT 3.91V 78%`, so a BLE scanner shows it without connecting.
//!
//! - BLE: Battery Service (battery level in %, notify) plus a custom characteristic
//!   with the battery voltage in mV. The name is refreshed every few seconds.
//! - LED: blue blink = advertising, green blink = connected, red blink = battery low.
//! - USB (when plugged in): serial status line once per second, and the 1200 baud
//!   touch reboots into the UF2 bootloader, so `just flash` keeps working.
//!
//! The BLE stack is TrouBLE on Nordic's SoftDevice Controller (nrf-sdc). The S140
//! SoftDevice that the bootloader keeps in flash stays unused, same as with ZMK.

#![no_std]
#![no_main]

use core::cell::RefCell;
use core::fmt::Write as _;
use core::pin::pin;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, Ordering};

use embassy_executor::Spawner;
use embassy_futures::join::{join, join4};

use embassy_futures::select::{Either, select};
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_nrf::interrupt::{InterruptExt, Priority};
use embassy_nrf::mode::Async;
use embassy_nrf::peripherals::{RNG, USBD};
use embassy_nrf::saadc::{self, ChannelConfig, Saadc};
use embassy_nrf::usb::vbus_detect::SoftwareVbusDetect;
use embassy_nrf::usb::{self, Driver};
use embassy_nrf::{bind_interrupts, interrupt, pac, rng};
use embassy_time::{Duration, Timer};
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use embassy_usb::{Builder, Config};
use nrf_sdc::mpsl::MultiprotocolServiceLayer;
use nrf_sdc::{self as sdc, mpsl};
use static_cell::StaticCell;
use trouble_host::prelude::*;

bind_interrupts!(struct Irqs {
    RNG => rng::InterruptHandler<RNG>;
    SAADC => saadc::InterruptHandler;
    USBD => usb::InterruptHandler<USBD>;
    EGU0_SWI0 => mpsl::LowPrioInterruptHandler;
    CLOCK_POWER => mpsl::ClockInterruptHandler;
    RADIO => mpsl::HighPrioInterruptHandler;
    TIMER0 => mpsl::HighPrioInterruptHandler;
    RTC0 => mpsl::HighPrioInterruptHandler;
});

/// Magic value the Adafruit nRF52 bootloader checks in GPREGRET to stay in UF2 mode.
const DFU_MAGIC_UF2_RESET: u8 = 0x57;

/// Name in the GAP service (shown after connecting).
const GAP_NAME: &str = "TOTEM battery test";

/// How often the advertised name is refreshed with the latest measurement.
const ADV_REFRESH: Duration = Duration::from_secs(5);

/// Below this voltage the LED blinks red.
const LOW_BATTERY_MV: u16 = 3500;

// Shared state between the measurement, BLE, LED and USB tasks.
static BATTERY_MV: AtomicU16 = AtomicU16::new(0);
static BATTERY_PCT: AtomicU8 = AtomicU8::new(0);
static USB_POWER: AtomicBool = AtomicBool::new(false);
static CONNECTED: AtomicBool = AtomicBool::new(false);
static SAFE_MODE: AtomicBool = AtomicBool::new(false);
static BLE_STATUS: cortex_m::interrupt::Mutex<RefCell<StrBuf<96>>> =
    cortex_m::interrupt::Mutex::new(RefCell::new(StrBuf::new()));

/// Bytes handed to the SoftDevice Controller. A larger buffer than needed only warns.
const SDC_MEM_SIZE: usize = 16 * 1024;

fn set_status(args: core::fmt::Arguments) {
    cortex_m::interrupt::free(|cs| {
        let mut s = BLE_STATUS.borrow(cs).borrow_mut();
        s.clear();
        let _ = s.write_fmt(args);
    });
}

// --- GATT -------------------------------------------------------------------

#[gatt_server]
struct Server {
    battery: BatteryService,
}

#[gatt_service(uuid = service::BATTERY)]
struct BatteryService {
    /// Battery level in percent (standard Battery Level characteristic).
    #[characteristic(uuid = characteristic::BATTERY_LEVEL, read, notify, value = 0)]
    level: u8,
    /// Battery voltage in millivolts (little endian u16).
    #[descriptor(uuid = descriptors::MEASUREMENT_DESCRIPTION, read, value = "Battery voltage (mV)")]
    #[characteristic(uuid = "6e4b0001-7a3c-4d2b-9f1e-546f74656d00", read, notify, value = 0)]
    voltage_mv: u16,
}

// --- MPSL / SoftDevice Controller -------------------------------------------

#[embassy_executor::task]
async fn mpsl_task(mpsl: &'static MultiprotocolServiceLayer<'static>) -> ! {
    mpsl.run().await
}

const L2CAP_TXQ: u8 = 3;
const L2CAP_RXQ: u8 = 3;

fn build_sdc<'d, const N: usize>(
    p: sdc::Peripherals<'d>,
    rng: &'d mut rng::Rng<Async>,
    mpsl: &'d MultiprotocolServiceLayer,
    mem: &'d mut sdc::Mem<N>,
) -> Result<sdc::SoftdeviceController<'d>, sdc::Error> {
    let builder = sdc::Builder::new()?
        .support_adv()
        .support_peripheral()
        .peripheral_count(1)?
        .buffer_cfg(
            DefaultPacketPool::MTU as u16,
            DefaultPacketPool::MTU as u16,
            L2CAP_TXQ,
            L2CAP_RXQ,
        )?;
    let required = builder.required_memory()?;
    if required > N {
        set_status(format_args!("SDC needs {} bytes, has {}", required, N));
    }
    builder.build(p, rng, mpsl, mem)
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    // A panic or HardFault in the previous boot leaves a record: start in safe mode
    // (USB serial only, no BLE) and report it, so the board stays reachable.
    let crash = crash::take();
    SAFE_MODE.store(crash.is_some(), Ordering::Relaxed);

    // MPSL owns interrupt priority 0. Keep everything else below it.
    let mut config = embassy_nrf::config::Config::default();
    config.gpiote_interrupt_priority = Priority::P2;
    config.time_interrupt_priority = Priority::P2;
    let p = embassy_nrf::init(config);

    // The UF2 bootloader leaves the POWER USB interrupts enabled. CLOCK_POWER is bound
    // to the MPSL handler, which never clears these events: USBPWRRDY (raised when
    // USBD is enabled) would then retrigger the interrupt forever and starve the
    // executor. VBUS is polled instead (see `vbus_task`).
    pac::POWER.intenclr().write(|w| {
        w.set_usbdetected(true);
        w.set_usbremoved(true);
        w.set_usbpwrrdy(true);
    });
    pac::POWER.events_usbdetected().write_value(0);
    pac::POWER.events_usbremoved().write_value(0);
    pac::POWER.events_usbpwrrdy().write_value(0);
    interrupt::RNG.set_priority(Priority::P2);
    interrupt::SAADC.set_priority(Priority::P3);
    interrupt::USBD.set_priority(Priority::P2);

    // XIAO BLE LEDs are active low: red P0.26, green P0.30, blue P0.06.
    let red = Output::new(p.P0_26, Level::High, OutputDrive::Standard);
    let green = Output::new(p.P0_30, Level::High, OutputDrive::Standard);
    let blue = Output::new(p.P0_06, Level::High, OutputDrive::Standard);

    // Battery divider (1 MΩ / 510 kΩ) on P0.31 (AIN7). P0.14 low connects its bottom
    // end to ground. Never drive P0.14 high: P0.31 would then see more than VDD.
    let vbat_enable = Output::new(p.P0_14, Level::Low, OutputDrive::Standard);
    let mut adc_config = saadc::Config::default();
    adc_config.oversample = saadc::Oversample::Over16x;
    let mut adc_channel = ChannelConfig::single_ended(p.P0_31);
    adc_channel.time = saadc::Time::_40US; // high source impedance from the divider
    let adc = Saadc::new(p.SAADC, Irqs, adc_config, [adc_channel]);

    // Multiprotocol service layer: owns the radio, clocks, RTC0 and TIMER0.
    let mpsl: Option<&'static MultiprotocolServiceLayer> = if crash.is_none() {
        let mpsl_p =
            mpsl::Peripherals::new(p.RTC0, p.TIMER0, p.TEMP, p.PPI_CH19, p.PPI_CH30, p.PPI_CH31);
        let lfclk_cfg = mpsl::raw::mpsl_clock_lfclk_cfg_t {
            source: mpsl::raw::MPSL_CLOCK_LF_SRC_RC as u8,
            rc_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_CTIV as u8,
            rc_temp_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_TEMP_CTIV as u8,
            accuracy_ppm: mpsl::raw::MPSL_DEFAULT_CLOCK_ACCURACY_PPM as u16,
            skip_wait_lfclk_started: mpsl::raw::MPSL_DEFAULT_SKIP_WAIT_LFCLK_STARTED != 0,
        };
        static MPSL: StaticCell<MultiprotocolServiceLayer> = StaticCell::new();
        match MultiprotocolServiceLayer::new(mpsl_p, Irqs, lfclk_cfg) {
            Ok(m) => {
                let m: &'static MultiprotocolServiceLayer = MPSL.init(m);
                spawner.spawn(mpsl_task(m).unwrap());
                Some(m)
            }
            Err(e) => panic!("MPSL init failed: {}", e),
        }
    } else {
        set_status(format_args!("safe mode, BLE off"));
        None
    };

    // USB: VBUS is polled, because the MPSL owns the CLOCK_POWER interrupt.
    static VBUS: StaticCell<SoftwareVbusDetect> = StaticCell::new();
    let vbus: &'static SoftwareVbusDetect = VBUS.init(SoftwareVbusDetect::new(false, false));
    let driver = Driver::new(p.USBD, Irqs, vbus);

    let mut usb_config = Config::new(0x1209, 0x0001); // pid.codes test VID/PID
    usb_config.manufacturer = Some("TOTEM");
    usb_config.product = Some("TOTEM Rust battery test");
    usb_config.serial_number = Some("totem-rs");
    usb_config.max_power = 100;
    usb_config.max_packet_size_0 = 64;

    let mut config_descriptor = [0; 256];
    let mut bos_descriptor = [0; 256];
    let mut msos_descriptor = [0; 256];
    let mut control_buf = [0; 64];
    let mut state = State::new();
    let mut builder = Builder::new(
        driver,
        usb_config,
        &mut config_descriptor,
        &mut bos_descriptor,
        &mut msos_descriptor,
        &mut control_buf,
    );
    let class = CdcAcmClass::new(&mut builder, &mut state, 64);
    let mut usb = builder.build();
    let (tx, rx, control) = class.split_with_control();

    let usb_fut = join(usb.run(), vbus_task(vbus, mpsl));
    let serial_fut = join(serial_task(tx, crash), bootloader_task(rx, control));

    // BLE controller. Built after USB is set up, so a failure shows on the serial port.
    let ble_fut = async {
        let Some(mpsl) = mpsl else {
            return core::future::pending::<()>().await;
        };
        let sdc_p = sdc::Peripherals::new(
            p.PPI_CH17, p.PPI_CH18, p.PPI_CH20, p.PPI_CH21, p.PPI_CH22, p.PPI_CH23, p.PPI_CH24,
            p.PPI_CH25, p.PPI_CH26, p.PPI_CH27, p.PPI_CH28, p.PPI_CH29,
        );
        static RNG_CELL: StaticCell<rng::Rng<Async>> = StaticCell::new();
        let rng = RNG_CELL.init(rng::Rng::new(p.RNG, Irqs));
        static SDC_MEM: StaticCell<sdc::Mem<SDC_MEM_SIZE>> = StaticCell::new();
        let sdc_mem = SDC_MEM.init(sdc::Mem::new());
        match build_sdc(sdc_p, rng, mpsl, sdc_mem) {
            Ok(sdc) => {
                set_status(format_args!("advertising"));
                ble_task(sdc).await
            }
            Err(e) => {
                set_status(format_args!("BLE controller init failed: {}", e));
                core::future::pending::<()>().await
            }
        }
    };

    join4(
        ble_fut,
        battery_task(adc, vbat_enable),
        led_task(red, green, blue),
        join(usb_fut, serial_fut),
    )
    .await;
}

// --- Battery measurement ----------------------------------------------------

async fn battery_task(mut adc: Saadc<'static, 1>, _vbat_enable: Output<'static>) -> ! {
    adc.calibrate().await;
    loop {
        let mut buf = [0i16; 1];
        adc.sample(&mut buf).await;
        let mv = raw_to_battery_mv(buf[0]);
        BATTERY_MV.store(mv, Ordering::Relaxed);
        BATTERY_PCT.store(lipo_percent(mv), Ordering::Relaxed);
        Timer::after_secs(1).await;
    }
}

/// 12 bit, gain 1/6, 0.6 V reference: full scale 3.6 V at the pin.
/// The divider scales the battery voltage by 510k / (1M + 510k).
fn raw_to_battery_mv(raw: i16) -> u16 {
    let raw = raw.max(0) as u32;
    // 3600 mV * 1510 / 510 = 10659 mV full scale.
    (raw * 10659 / 4096) as u16
}

/// Rough LiPo state of charge from the resting voltage.
fn lipo_percent(mv: u16) -> u8 {
    const CURVE: [(u16, u8); 11] = [
        (3300, 0),
        (3500, 5),
        (3600, 10),
        (3700, 20),
        (3750, 30),
        (3800, 40),
        (3850, 50),
        (3900, 60),
        (4000, 75),
        (4100, 90),
        (4200, 100),
    ];
    if mv <= CURVE[0].0 {
        return 0;
    }
    for w in CURVE.windows(2) {
        let ((v0, p0), (v1, p1)) = (w[0], w[1]);
        if mv <= v1 {
            let span = (p1 - p0) as u32 * (mv - v0) as u32 / (v1 - v0) as u32;
            return p0 + span as u8;
        }
    }
    100
}

// --- BLE --------------------------------------------------------------------

async fn ble_task<C: Controller>(controller: C) {
    let mut resources: HostResources<DefaultPacketPool, 1, 2> = HostResources::new();
    let stack = trouble_host::new(controller, &mut resources)
        .set_random_address(device_address())
        .build();
    let mut runner = stack.runner();
    let mut peripheral = stack.peripheral();

    let Ok(server) = Server::new_with_config(GapConfig::Peripheral(PeripheralConfig {
        name: GAP_NAME,
        appearance: &appearance::power_device::GENERIC_POWER_DEVICE,
    })) else {
        set_status(format_args!("GATT server init failed"));
        return;
    };

    let runner_fut = async {
        loop {
            if runner.run().await.is_err() {
                Timer::after_millis(100).await;
            }
        }
    };

    let app_fut = async {
        // Wait for the first measurement, so the first advertisement is not empty.
        while BATTERY_MV.load(Ordering::Relaxed) == 0 {
            Timer::after_millis(50).await;
        }
        loop {
            match advertise(&mut peripheral).await {
                Ok(conn) => match conn.with_attribute_server(&server) {
                    Ok(conn) => {
                        CONNECTED.store(true, Ordering::Relaxed);
                        select(gatt_events(&conn), notify_loop(&server, &conn)).await;
                        CONNECTED.store(false, Ordering::Relaxed);
                    }
                    Err(_) => Timer::after_millis(100).await,
                },
                Err(_) => Timer::after_millis(500).await,
            }
        }
    };

    join(runner_fut, app_fut).await;
}

/// Advertise until a central connects. Every `ADV_REFRESH` the advertising data is
/// replaced, so the name carries the latest measurement.
async fn advertise<'d, C: Controller>(
    peripheral: &mut Peripheral<'d, C, DefaultPacketPool>,
) -> Result<Connection<'d, DefaultPacketPool>, BleHostError<C::Error>> {
    let mut adv_data = [0; 31];
    let len = encode_adv_data(&mut adv_data)?;
    let params = AdvertisementParameters {
        interval_min: Duration::from_millis(100),
        interval_max: Duration::from_millis(150),
        ..Default::default()
    };
    let advertiser = peripheral
        .advertise(
            &params,
            Advertisement::ConnectableScannableUndirected {
                adv_data: &adv_data[..len],
                scan_data: &[],
            },
        )
        .await?;

    // Legacy advertising has no controller timeout: keep it running and swap the data.
    let mut accept = pin!(advertiser.accept());
    loop {
        match select(&mut accept, Timer::after(ADV_REFRESH)).await {
            Either::First(conn) => return Ok(conn?),
            Either::Second(()) => {
                let len = encode_adv_data(&mut adv_data)?;
                peripheral
                    .update_adv_data(Advertisement::ConnectableScannableUndirected {
                        adv_data: &adv_data[..len],
                        scan_data: &[],
                    })
                    .await?;
            }
        }
    }
}

/// Flags, Battery Service UUID, and a name like `TOTEM BAT 3.91V 78%`.
fn encode_adv_data(buf: &mut [u8; 31]) -> Result<usize, trouble_host::Error> {
    let mut name = StrBuf::<24>::new();
    let mv = BATTERY_MV.load(Ordering::Relaxed);
    let source = if USB_POWER.load(Ordering::Relaxed) {
        "USB"
    } else {
        "BAT"
    };
    let _ = write!(
        name,
        "TOTEM {} {}.{:02}V {}%",
        source,
        mv / 1000,
        (mv % 1000) / 10,
        BATTERY_PCT.load(Ordering::Relaxed)
    );
    Ok(AdStructure::encode_slice(
        &[
            AdStructure::Flags(LE_GENERAL_DISCOVERABLE | BR_EDR_NOT_SUPPORTED),
            AdStructure::CompleteServiceUuids16(&[[0x0f, 0x18]]), // Battery Service
            AdStructure::CompleteLocalName(name.as_bytes()),
        ],
        &mut buf[..],
    )?)
}

/// Answer GATT requests until the central disconnects.
async fn gatt_events<P: PacketPool>(conn: &GattConnection<'_, '_, P>) {
    loop {
        match conn.next().await {
            GattConnectionEvent::Disconnected { .. } => return,
            GattConnectionEvent::Gatt { event } => {
                if let Ok(reply) = event.accept() {
                    reply.send().await;
                }
            }
            _ => {}
        }
    }
}

/// Push the latest measurement to the central every 2 seconds.
async fn notify_loop<P: PacketPool>(server: &Server<'_>, conn: &GattConnection<'_, '_, P>) {
    let level = server.battery.level;
    let voltage = server.battery.voltage_mv;
    loop {
        let pct = BATTERY_PCT.load(Ordering::Relaxed);
        let mv = BATTERY_MV.load(Ordering::Relaxed);
        // Notify fails when the central has not subscribed: the stored value is still updated.
        let _ = level.notify(conn, &pct, true).await;
        let _ = voltage.notify(conn, &mv, true).await;
        Timer::after_secs(2).await;
    }
}

/// Static random address from the factory-programmed FICR device address.
fn device_address() -> Address {
    let lo = pac::FICR.deviceaddr(0).read().to_le_bytes();
    let hi = pac::FICR.deviceaddr(1).read().to_le_bytes();
    // A static random address needs the two most significant bits set.
    Address::random([lo[0], lo[1], lo[2], lo[3], hi[0], hi[1] | 0xC0])
}

// --- LED --------------------------------------------------------------------

async fn led_task(
    mut red: Output<'static>,
    mut green: Output<'static>,
    mut blue: Output<'static>,
) -> ! {
    loop {
        let low = !USB_POWER.load(Ordering::Relaxed)
            && BATTERY_MV.load(Ordering::Relaxed) < LOW_BATTERY_MV;
        if SAFE_MODE.load(Ordering::Relaxed) {
            red.toggle();
            Timer::after_millis(100).await;
            continue;
        }
        let led = if low {
            &mut red
        } else if CONNECTED.load(Ordering::Relaxed) {
            &mut green
        } else {
            &mut blue
        };
        led.set_low();
        Timer::after_millis(50).await;
        led.set_high();
        Timer::after_millis(950).await;
    }
}

// --- USB --------------------------------------------------------------------

/// Polls VBUS, feeds the USB driver, and holds the HFXO while USB is powered.
async fn vbus_task(
    vbus: &'static SoftwareVbusDetect,
    mpsl: Option<&'static MultiprotocolServiceLayer<'static>>,
) -> ! {
    if mpsl.is_none() {
        // Safe mode: no MPSL, so start the external crystal directly and keep it on.
        pac::CLOCK.tasks_hfclkstart().write_value(1);
        while pac::CLOCK.events_hfclkstarted().read() != 1 {}
    }
    let mut hfclk = None;
    let mut detected = false;
    let mut ready = false;
    loop {
        let status = pac::POWER.usbregstatus().read();
        if status.vbusdetect() != detected {
            detected = status.vbusdetect();
            ready = false;
            USB_POWER.store(detected, Ordering::Relaxed);
            if let (true, Some(mpsl)) = (detected, mpsl) {
                // The USBD peripheral needs the external crystal.
                if let Ok(clk) = mpsl.request_hfclk().await {
                    let _ = nrf_mpsl::Hfclk::wait().await;
                    hfclk = Some(clk);
                }
            } else {
                hfclk = None;
            }
            vbus.detected(detected);
        }
        if detected && !ready && status.outputrdy() {
            ready = true;
            vbus.ready();
        }
        let _ = &hfclk;
        Timer::after_millis(100).await;
    }
}

type UsbDriver<'d> = Driver<'d, &'static SoftwareVbusDetect>;

async fn serial_task<'d>(
    mut tx: embassy_usb::class::cdc_acm::Sender<'d, UsbDriver<'d>>,
    crash: Option<StrBuf<{ crash::MSG_LEN }>>,
) -> ! {
    loop {
        tx.wait_connection().await;
        loop {
            let mut line = StrBuf::<192>::new();
            if let Some(crash) = &crash {
                let _ = line.write_str("previous boot crashed: ");
                let _ = line.write_bytes(crash.as_bytes());
                let _ = line.write_str("\r\n");
            }
            let mv = BATTERY_MV.load(Ordering::Relaxed);
            let _ = write!(
                line,
                "battery {} mV ({}%), usb {}, ble ",
                mv,
                BATTERY_PCT.load(Ordering::Relaxed),
                if USB_POWER.load(Ordering::Relaxed) {
                    "on"
                } else {
                    "off"
                },
            );
            if CONNECTED.load(Ordering::Relaxed) {
                let _ = line.write_str("connected");
            } else {
                cortex_m::interrupt::free(|cs| {
                    let _ = line.write_bytes(BLE_STATUS.borrow(cs).borrow().as_bytes());
                });
            }
            let _ = line.write_str("\r\n");
            if write_all(&mut tx, line.as_bytes()).await.is_err() {
                break;
            }
            Timer::after_secs(1).await;
        }
    }
}

async fn write_all<'d>(
    tx: &mut embassy_usb::class::cdc_acm::Sender<'d, UsbDriver<'d>>,
    data: &[u8],
) -> Result<(), embassy_usb::driver::EndpointError> {
    for chunk in data.chunks(64) {
        tx.write_packet(chunk).await?;
    }
    if data.len().is_multiple_of(64) {
        tx.write_packet(&[]).await?;
    }
    Ok(())
}

async fn bootloader_task<'d>(
    rx: embassy_usb::class::cdc_acm::Receiver<'d, UsbDriver<'d>>,
    control: embassy_usb::class::cdc_acm::ControlChanged<'d>,
) -> ! {
    loop {
        control.control_changed().await;
        if rx.line_coding().data_rate() == 1200 {
            Timer::after_millis(50).await;
            pac::POWER
                .gpregret()
                .write(|w| w.0 = DFU_MAGIC_UF2_RESET as u32);
            cortex_m::peripheral::SCB::sys_reset();
        }
    }
}

// --- helpers ----------------------------------------------------------------

/// Fixed-capacity string for `write!` without an allocator.
struct StrBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> StrBuf<N> {
    const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }

    fn clear(&mut self) {
        self.len = 0;
    }

    /// Appends raw bytes, truncating at capacity.
    fn write_bytes(&mut self, bytes: &[u8]) -> core::fmt::Result {
        let n = bytes.len().min(N - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&bytes[..n]);
        self.len += n;
        Ok(())
    }
}

impl<const N: usize> core::fmt::Write for StrBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.write_bytes(s.as_bytes())
    }
}

// --- crash handling ---------------------------------------------------------

/// Panics and HardFaults save a message, set a flag in GPREGRET2, and reset.
/// The next boot finds the flag, starts in safe mode and prints the message.
mod crash {
    use core::mem::MaybeUninit;

    use embassy_nrf::pac;

    use super::StrBuf;

    pub const MSG_LEN: usize = 120;
    const FLAG: u32 = 0xA5;
    const MAGIC: u32 = 0x544f_5445; // "TOTE"

    #[repr(C)]
    struct Record {
        magic: u32,
        len: u32,
        msg: [u8; MSG_LEN],
    }

    /// Not zeroed at boot, so it survives the soft reset (unless the bootloader reuses it).
    #[unsafe(link_section = ".uninit.crash")]
    static mut RECORD: MaybeUninit<Record> = MaybeUninit::uninit();

    pub fn save(args: core::fmt::Arguments) -> ! {
        cortex_m::interrupt::disable();
        let mut msg = StrBuf::<MSG_LEN>::new();
        let _ = core::fmt::write(&mut msg, args);
        // SAFETY: interrupts are off and this never returns, so nothing else touches RECORD.
        unsafe {
            let r = (&raw mut RECORD).cast::<Record>();
            (&raw mut (*r).msg)
                .cast::<u8>()
                .copy_from_nonoverlapping(msg.as_bytes().as_ptr(), msg.as_bytes().len());
            (&raw mut (*r).len).write_volatile(msg.as_bytes().len() as u32);
            (&raw mut (*r).magic).write_volatile(MAGIC);
        }
        pac::POWER.gpregret2().write(|w| w.0 = FLAG);
        cortex_m::peripheral::SCB::sys_reset()
    }

    /// Returns the message of a crash in the previous boot and clears the flag.
    pub fn take() -> Option<StrBuf<MSG_LEN>> {
        if pac::POWER.gpregret2().read().0 != FLAG {
            return None;
        }
        pac::POWER.gpregret2().write(|w| w.0 = 0);
        let mut out = StrBuf::new();
        // SAFETY: plain reads of a POD record; the magic check rejects garbage.
        unsafe {
            let r = (&raw const RECORD).cast::<Record>();
            let len = (&raw const (*r).len).read_volatile() as usize;
            if (&raw const (*r).magic).read_volatile() == MAGIC && len <= MSG_LEN {
                let msg = core::slice::from_raw_parts((&raw const (*r).msg).cast::<u8>(), len);
                let _ = out.write_bytes(msg);
            } else {
                let _ = out.write_bytes(b"(message lost)");
            }
            (&raw mut (*(&raw mut RECORD).cast::<Record>()).magic).write_volatile(0);
        }
        Some(out)
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    crash::save(format_args!("panic: {}", info))
}

#[cortex_m_rt::exception]
unsafe fn HardFault(ef: &cortex_m_rt::ExceptionFrame) -> ! {
    crash::save(format_args!(
        "HardFault pc={:#010x} lr={:#010x}",
        ef.pc(),
        ef.lr()
    ))
}
