//! USB and BLE HID report values and descriptors.
use crate::keycode::{ConsumerUsage, KeyCode, Mods};
/// Eight-byte boot-compatible keyboard report.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KeyboardReport {
    /// Modifier bit field.
    pub mods: Mods,
    /// Six-key rollover array, oldest key first.
    pub keys: [KeyCode; 6],
}
impl KeyboardReport {
    /// Empty keyboard state.
    pub const EMPTY: Self = Self {
        mods: Mods(0),
        keys: [KeyCode(0); 6],
    };
    /// Serializes modifier, reserved byte and six usages.
    pub const fn to_bytes(&self) -> [u8; 8] {
        [
            self.mods.0,
            0,
            self.keys[0].0,
            self.keys[1].0,
            self.keys[2].0,
            self.keys[3].0,
            self.keys[4].0,
            self.keys[5].0,
        ]
    }
}
/// Two-byte consumer report.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ConsumerReport(pub ConsumerUsage);
impl ConsumerReport {
    /// Serializes a little-endian consumer usage.
    pub const fn to_bytes(&self) -> [u8; 2] {
        self.0.0.to_le_bytes()
    }
}
/// Report sent to an HID endpoint.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HidReport {
    /// Keyboard interface report.
    Keyboard(KeyboardReport),
    /// Consumer interface report.
    Consumer(ConsumerReport),
}
/// USB boot-compatible keyboard descriptor.
pub const USB_KEYBOARD_DESCRIPTOR: [u8; 65] = [
    0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x05, 0x07, 0x19, 0xE0, 0x29, 0xE7, 0x15, 0x00, 0x25, 0x01,
    0x75, 0x01, 0x95, 0x08, 0x81, 0x02, 0x95, 0x01, 0x75, 0x08, 0x81, 0x01, 0x95, 0x05, 0x75, 0x01,
    0x05, 0x08, 0x19, 0x01, 0x29, 0x05, 0x91, 0x02, 0x95, 0x01, 0x75, 0x03, 0x91, 0x01, 0x95, 0x06,
    0x75, 0x08, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x05, 0x07, 0x19, 0x00, 0x2A, 0xFF, 0x00, 0x81, 0x00,
    0xC0,
];
/// USB consumer-control descriptor.
pub const USB_CONSUMER_DESCRIPTOR: [u8; 23] = [
    0x05, 0x0C, 0x09, 0x01, 0xA1, 0x01, 0x15, 0x00, 0x26, 0xFF, 0x03, 0x19, 0x00, 0x2A, 0xFF, 0x03,
    0x75, 0x10, 0x95, 0x01, 0x81, 0x00, 0xC0,
];
/// BLE report map including report IDs.
pub const BLE_REPORT_MAP: [u8; 92] = make_ble();
/// BLE keyboard report ID.
pub const BLE_KEYBOARD_REPORT_ID: u8 = 1;
/// BLE consumer report ID.
pub const BLE_CONSUMER_REPORT_ID: u8 = 2;
#[expect(
    clippy::many_single_char_names,
    reason = "the short names follow descriptor byte-offset conventions"
)]
#[expect(
    clippy::indexing_slicing,
    reason = "descriptor copies use fixed, range-checked offsets"
)]
const fn make_ble() -> [u8; 92] {
    let mut a = [0; 92];
    let mut i = 0;
    while i < 6 {
        a[i] = USB_KEYBOARD_DESCRIPTOR[i];
        i += 1;
    }
    a[6] = 0x85;
    a[7] = BLE_KEYBOARD_REPORT_ID;
    let mut k = 6;
    while k < 65 {
        a[k + 2] = USB_KEYBOARD_DESCRIPTOR[k];
        k += 1;
    }
    let mut j = 0;
    while j < 6 {
        a[67 + j] = USB_CONSUMER_DESCRIPTOR[j];
        j += 1;
    }
    a[73] = 0x85;
    a[74] = BLE_CONSUMER_REPORT_ID;
    let mut n = 6;
    while n < 23 {
        a[75 + n - 6] = USB_CONSUMER_DESCRIPTOR[n];
        n += 1;
    }
    a
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hid_report_bytes_and_ble_descriptor_match_layout() {
        assert_eq!(
            KeyboardReport {
                mods: Mods(3),
                keys: [
                    KeyCode(4),
                    KeyCode(0),
                    KeyCode(0),
                    KeyCode(0),
                    KeyCode(0),
                    KeyCode(0)
                ]
            }
            .to_bytes(),
            [3, 0, 4, 0, 0, 0, 0, 0]
        );
        assert_eq!(ConsumerReport(ConsumerUsage(0x00cd)).to_bytes(), [0xcd, 0]);
        assert_eq!(USB_KEYBOARD_DESCRIPTOR.len(), 65);
        assert_eq!(USB_CONSUMER_DESCRIPTOR.len(), 23);
        assert_eq!(BLE_REPORT_MAP.len(), 92);
        assert_eq!(
            &BLE_REPORT_MAP,
            &[
                &USB_KEYBOARD_DESCRIPTOR[..6],
                &[0x85, BLE_KEYBOARD_REPORT_ID],
                &USB_KEYBOARD_DESCRIPTOR[6..],
                &USB_CONSUMER_DESCRIPTOR[..6],
                &[0x85, BLE_CONSUMER_REPORT_ID],
                &USB_CONSUMER_DESCRIPTOR[6..],
            ]
            .concat()
            .as_slice()
        );
        assert_eq!(&BLE_REPORT_MAP[6..8], &[0x85, 1]);
        assert_eq!(&BLE_REPORT_MAP[73..75], &[0x85, 2]);
        assert_eq!(&BLE_REPORT_MAP[4..6], &[0xA1, 0x01]);
        assert_eq!(&BLE_REPORT_MAP[71..73], &[0xA1, 0x01]);
    }
}
