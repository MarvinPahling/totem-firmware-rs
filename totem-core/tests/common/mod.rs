use totem_core::{
    engine::{Engine, KeyEvent, Output},
    geometry::KeyIndex,
    hid::KeyboardReport,
    time::Millis,
};
pub fn press<const L: usize>(engine: &mut Engine<'_, L>, key: u8, at: u32) -> Output {
    engine.process(KeyEvent {
        key: KeyIndex::new(key).unwrap(),
        pressed: true,
        at: Millis(at),
    })
}
pub fn release<const L: usize>(engine: &mut Engine<'_, L>, key: u8, at: u32) -> Output {
    engine.process(KeyEvent {
        key: KeyIndex::new(key).unwrap(),
        pressed: false,
        at: Millis(at),
    })
}
pub fn assert_report(output: Output, expected: Option<KeyboardReport>) {
    assert_eq!(output.keyboard, expected);
}
