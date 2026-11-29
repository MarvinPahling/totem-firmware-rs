//! Hello world for the TOTEM (Seeed XIAO nRF52840).
//!
//! - Blinks the onboard RGB LED (green).
//! - Enumerates as a USB CDC-ACM serial port and prints "Hello, world!" once per second.
//! - Opening the port at 1200 baud reboots into the UF2 bootloader, so `just flash`
//!   works without double-tapping reset.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::join::join3;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_nrf::usb::vbus_detect::HardwareVbusDetect;
use embassy_nrf::usb::{self, Driver};
use embassy_nrf::{bind_interrupts, pac, peripherals};
use embassy_time::Timer;
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use embassy_usb::{Builder, Config};
use panic_halt as _;
// The crate-wide critical-section implementation comes from nrf-mpsl (see battery-test).
use nrf_mpsl as _;

bind_interrupts!(struct Irqs {
    USBD => usb::InterruptHandler<peripherals::USBD>;
    CLOCK_POWER => usb::vbus_detect::InterruptHandler;
});

/// Magic value the Adafruit nRF52 bootloader checks in GPREGRET to stay in UF2 mode.
const DFU_MAGIC_UF2_RESET: u8 = 0x57;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_nrf::init(Default::default());

    // The USB peripheral needs the external high-frequency crystal.
    pac::CLOCK.tasks_hfclkstart().write_value(1);
    while pac::CLOCK.events_hfclkstarted().read() != 1 {}

    // XIAO BLE LEDs are active low: red P0.26, green P0.30, blue P0.06.
    let mut led = Output::new(p.P0_30, Level::High, OutputDrive::Standard);

    let driver = Driver::new(p.USBD, Irqs, HardwareVbusDetect::new(Irqs));

    let mut config = Config::new(0x1209, 0x0001); // pid.codes test VID/PID
    config.manufacturer = Some("TOTEM");
    config.product = Some("TOTEM Rust hello");
    config.serial_number = Some("totem-rs");
    config.max_power = 100;
    config.max_packet_size_0 = 64;

    let mut config_descriptor = [0; 256];
    let mut bos_descriptor = [0; 256];
    let mut msos_descriptor = [0; 256];
    let mut control_buf = [0; 64];
    let mut state = State::new();

    let mut builder = Builder::new(
        driver,
        config,
        &mut config_descriptor,
        &mut bos_descriptor,
        &mut msos_descriptor,
        &mut control_buf,
    );
    let class = CdcAcmClass::new(&mut builder, &mut state, 64);
    let mut usb = builder.build();

    let (mut tx, rx, control) = class.split_with_control();

    let usb_fut = usb.run();

    let blink_fut = async {
        loop {
            led.set_low();
            Timer::after_millis(100).await;
            led.set_high();
            Timer::after_millis(900).await;
        }
    };

    let serial_fut = async {
        loop {
            tx.wait_connection().await;
            let mut n: u32 = 0;
            loop {
                let mut buf = [0u8; 32];
                let msg = fmt_hello(&mut buf, n);
                if tx.write_packet(msg).await.is_err() {
                    break;
                }
                n = n.wrapping_add(1);
                Timer::after_secs(1).await;
            }
        }
    };

    let bootloader_fut = async {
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
    };

    join3(
        usb_fut,
        blink_fut,
        embassy_futures::join::join(serial_fut, bootloader_fut),
    )
    .await;
}

/// Formats "Hello, world! #<n>\r\n" without pulling in core::fmt.
fn fmt_hello(buf: &mut [u8; 32], mut n: u32) -> &[u8] {
    const PREFIX: &[u8] = b"Hello, world! #";
    buf[..PREFIX.len()].copy_from_slice(PREFIX);
    let mut digits = [0u8; 10];
    let mut len = 0;
    loop {
        digits[len] = b'0' + (n % 10) as u8;
        len += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    let mut i = PREFIX.len();
    for d in digits[..len].iter().rev() {
        buf[i] = *d;
        i += 1;
    }
    buf[i] = b'\r';
    buf[i + 1] = b'\n';
    &buf[..i + 2]
}
