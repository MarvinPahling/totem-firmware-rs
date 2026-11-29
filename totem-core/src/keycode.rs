//! HID keycodes, modifiers, consumer usages and key-name parser.
use crate::action::{Action, LayerId};
/// Keyboard page usage; zero means no key.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KeyCode(pub u8);
/// HID keyboard modifier bit field.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mods(pub u8);
impl Mods {
    /// Left Control bit.
    pub const LCTRL: Self = Self(1);
    /// Left Shift bit.
    pub const LSHIFT: Self = Self(2);
    /// Left Alt bit.
    pub const LALT: Self = Self(4);
    /// Left GUI bit.
    pub const LGUI: Self = Self(8);
    /// Right Control bit.
    pub const RCTRL: Self = Self(16);
    /// Right Shift bit.
    pub const RSHIFT: Self = Self(32);
    /// Right Alt bit.
    pub const RALT: Self = Self(64);
    /// Right GUI bit.
    pub const RGUI: Self = Self(128);
    /// Combines two modifier bit fields.
    #[must_use]
    pub const fn union(self, o: Self) -> Self {
        Self(self.0 | o.0)
    }
}
/// Consumer page usage; zero means no usage.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ConsumerUsage(pub u16);
/// Failure parsing a keymap name or function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyParseError {
    /// Name is absent from `NAMES`.
    UnknownName,
    /// Function name is not recognized.
    UnknownFunction,
    /// Function call has no closing parenthesis.
    MissingCloseParen,
    /// Layer argument is not a decimal `u8`.
    BadLayerNumber,
    /// Layer number is outside the configured layer count.
    LayerOutOfRange,
    /// Modifier functions may wrap only keyboard keys.
    ModifierNeedsKey,
    /// Text remains after a complete key expression.
    TrailingInput,
}
/// Sorted table of accepted plain names.
pub const NAMES: &[(&str, Action)] = &[
    ("BT_CLR", Action::ClearHostBond),
    (
        "DE_0",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(39),
        },
    ),
    (
        "DE_1",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(30),
        },
    ),
    (
        "DE_2",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(31),
        },
    ),
    (
        "DE_3",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(32),
        },
    ),
    (
        "DE_4",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(33),
        },
    ),
    (
        "DE_5",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(34),
        },
    ),
    (
        "DE_6",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(35),
        },
    ),
    (
        "DE_7",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(36),
        },
    ),
    (
        "DE_8",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(37),
        },
    ),
    (
        "DE_9",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(38),
        },
    ),
    (
        "DE_A",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(4),
        },
    ),
    (
        "DE_ACUT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(46),
        },
    ),
    (
        "DE_ADIA",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(52),
        },
    ),
    (
        "DE_AMPR",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(35),
        },
    ),
    (
        "DE_ASTR",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(48),
        },
    ),
    (
        "DE_AT",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(20),
        },
    ),
    (
        "DE_B",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(5),
        },
    ),
    (
        "DE_BSLS",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(45),
        },
    ),
    (
        "DE_C",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(6),
        },
    ),
    (
        "DE_CIRC",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(53),
        },
    ),
    (
        "DE_COLN",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(55),
        },
    ),
    (
        "DE_COMM",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(54),
        },
    ),
    (
        "DE_D",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(7),
        },
    ),
    (
        "DE_DEG",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(53),
        },
    ),
    (
        "DE_DLR",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(33),
        },
    ),
    (
        "DE_DOT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(55),
        },
    ),
    (
        "DE_DQUO",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(31),
        },
    ),
    (
        "DE_E",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(8),
        },
    ),
    (
        "DE_EQL",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(39),
        },
    ),
    (
        "DE_EURO",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(8),
        },
    ),
    (
        "DE_EXLM",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(30),
        },
    ),
    (
        "DE_F",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(9),
        },
    ),
    (
        "DE_G",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(10),
        },
    ),
    (
        "DE_GRV",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(46),
        },
    ),
    (
        "DE_H",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(11),
        },
    ),
    (
        "DE_HASH",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(50),
        },
    ),
    (
        "DE_I",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(12),
        },
    ),
    (
        "DE_J",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(13),
        },
    ),
    (
        "DE_K",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(14),
        },
    ),
    (
        "DE_L",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(15),
        },
    ),
    (
        "DE_LABK",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(100),
        },
    ),
    (
        "DE_LBRC",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(37),
        },
    ),
    (
        "DE_LCBR",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(36),
        },
    ),
    (
        "DE_LPRN",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(37),
        },
    ),
    (
        "DE_M",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(16),
        },
    ),
    (
        "DE_MICR",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(16),
        },
    ),
    (
        "DE_MINS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(56),
        },
    ),
    (
        "DE_N",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(17),
        },
    ),
    (
        "DE_O",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(18),
        },
    ),
    (
        "DE_ODIA",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(51),
        },
    ),
    (
        "DE_P",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(19),
        },
    ),
    (
        "DE_PERC",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(34),
        },
    ),
    (
        "DE_PIPE",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(100),
        },
    ),
    (
        "DE_PLUS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(48),
        },
    ),
    (
        "DE_Q",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(20),
        },
    ),
    (
        "DE_QUES",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(45),
        },
    ),
    (
        "DE_QUOT",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(50),
        },
    ),
    (
        "DE_R",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(21),
        },
    ),
    (
        "DE_RABK",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(100),
        },
    ),
    (
        "DE_RBRC",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(38),
        },
    ),
    (
        "DE_RCBR",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(39),
        },
    ),
    (
        "DE_RPRN",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(38),
        },
    ),
    (
        "DE_S",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(22),
        },
    ),
    (
        "DE_SCLN",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(54),
        },
    ),
    (
        "DE_SECT",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(32),
        },
    ),
    (
        "DE_SLSH",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(36),
        },
    ),
    (
        "DE_SS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(45),
        },
    ),
    (
        "DE_SUP2",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(31),
        },
    ),
    (
        "DE_SUP3",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(32),
        },
    ),
    (
        "DE_T",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(23),
        },
    ),
    (
        "DE_TILD",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(48),
        },
    ),
    (
        "DE_U",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(24),
        },
    ),
    (
        "DE_UDIA",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(47),
        },
    ),
    (
        "DE_UNDS",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(56),
        },
    ),
    (
        "DE_V",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(25),
        },
    ),
    (
        "DE_W",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(26),
        },
    ),
    (
        "DE_X",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(27),
        },
    ),
    (
        "DE_Y",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(29),
        },
    ),
    (
        "DE_Z",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(28),
        },
    ),
    (
        "KC_0",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(39),
        },
    ),
    (
        "KC_1",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(30),
        },
    ),
    (
        "KC_2",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(31),
        },
    ),
    (
        "KC_3",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(32),
        },
    ),
    (
        "KC_4",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(33),
        },
    ),
    (
        "KC_5",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(34),
        },
    ),
    (
        "KC_6",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(35),
        },
    ),
    (
        "KC_7",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(36),
        },
    ),
    (
        "KC_8",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(37),
        },
    ),
    (
        "KC_9",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(38),
        },
    ),
    (
        "KC_A",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(4),
        },
    ),
    (
        "KC_ALGR",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(0),
        },
    ),
    (
        "KC_APP",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(101),
        },
    ),
    (
        "KC_APPLICATION",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(101),
        },
    ),
    ("KC_AUDIO_MUTE", Action::Consumer(ConsumerUsage(0x00E2))),
    ("KC_AUDIO_VOL_DOWN", Action::Consumer(ConsumerUsage(0x00EA))),
    ("KC_AUDIO_VOL_UP", Action::Consumer(ConsumerUsage(0x00E9))),
    (
        "KC_B",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(5),
        },
    ),
    (
        "KC_BACKSLASH",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(49),
        },
    ),
    (
        "KC_BACKSPACE",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(42),
        },
    ),
    ("KC_BRID", Action::Consumer(ConsumerUsage(0x0070))),
    (
        "KC_BRIGHTNESS_DOWN",
        Action::Consumer(ConsumerUsage(0x0070)),
    ),
    ("KC_BRIGHTNESS_UP", Action::Consumer(ConsumerUsage(0x006F))),
    ("KC_BRIU", Action::Consumer(ConsumerUsage(0x006F))),
    (
        "KC_BSLS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(49),
        },
    ),
    (
        "KC_BSPC",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(42),
        },
    ),
    (
        "KC_C",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(6),
        },
    ),
    (
        "KC_CAPS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(57),
        },
    ),
    (
        "KC_CAPS_LOCK",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(57),
        },
    ),
    (
        "KC_COMM",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(54),
        },
    ),
    (
        "KC_COMMA",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(54),
        },
    ),
    (
        "KC_D",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(7),
        },
    ),
    (
        "KC_DEL",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(76),
        },
    ),
    (
        "KC_DELETE",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(76),
        },
    ),
    (
        "KC_DOT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(55),
        },
    ),
    (
        "KC_DOWN",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(81),
        },
    ),
    (
        "KC_E",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(8),
        },
    ),
    (
        "KC_END",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(77),
        },
    ),
    (
        "KC_ENT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(40),
        },
    ),
    (
        "KC_ENTER",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(40),
        },
    ),
    (
        "KC_EQL",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(46),
        },
    ),
    (
        "KC_EQUAL",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(46),
        },
    ),
    (
        "KC_ESC",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(41),
        },
    ),
    (
        "KC_ESCAPE",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(41),
        },
    ),
    (
        "KC_F",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(9),
        },
    ),
    (
        "KC_F1",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(58),
        },
    ),
    (
        "KC_F10",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(67),
        },
    ),
    (
        "KC_F11",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(68),
        },
    ),
    (
        "KC_F12",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(69),
        },
    ),
    (
        "KC_F13",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(104),
        },
    ),
    (
        "KC_F14",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(105),
        },
    ),
    (
        "KC_F15",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(106),
        },
    ),
    (
        "KC_F16",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(107),
        },
    ),
    (
        "KC_F17",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(108),
        },
    ),
    (
        "KC_F18",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(109),
        },
    ),
    (
        "KC_F19",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(110),
        },
    ),
    (
        "KC_F2",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(59),
        },
    ),
    (
        "KC_F20",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(111),
        },
    ),
    (
        "KC_F21",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(112),
        },
    ),
    (
        "KC_F22",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(113),
        },
    ),
    (
        "KC_F23",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(114),
        },
    ),
    (
        "KC_F24",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(115),
        },
    ),
    (
        "KC_F3",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(60),
        },
    ),
    (
        "KC_F4",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(61),
        },
    ),
    (
        "KC_F5",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(62),
        },
    ),
    (
        "KC_F6",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(63),
        },
    ),
    (
        "KC_F7",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(64),
        },
    ),
    (
        "KC_F8",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(65),
        },
    ),
    (
        "KC_F9",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(66),
        },
    ),
    (
        "KC_G",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(10),
        },
    ),
    (
        "KC_GRAVE",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(53),
        },
    ),
    (
        "KC_GRV",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(53),
        },
    ),
    (
        "KC_H",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(11),
        },
    ),
    (
        "KC_HOME",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(74),
        },
    ),
    (
        "KC_I",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(12),
        },
    ),
    (
        "KC_INS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(73),
        },
    ),
    (
        "KC_INSERT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(73),
        },
    ),
    (
        "KC_J",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(13),
        },
    ),
    (
        "KC_K",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(14),
        },
    ),
    (
        "KC_KP_0",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(98),
        },
    ),
    (
        "KC_KP_1",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(89),
        },
    ),
    (
        "KC_KP_2",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(90),
        },
    ),
    (
        "KC_KP_3",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(91),
        },
    ),
    (
        "KC_KP_4",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(92),
        },
    ),
    (
        "KC_KP_5",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(93),
        },
    ),
    (
        "KC_KP_6",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(94),
        },
    ),
    (
        "KC_KP_7",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(95),
        },
    ),
    (
        "KC_KP_8",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(96),
        },
    ),
    (
        "KC_KP_9",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(97),
        },
    ),
    (
        "KC_KP_ASTERISK",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(85),
        },
    ),
    (
        "KC_KP_DOT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(99),
        },
    ),
    (
        "KC_KP_ENTER",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(88),
        },
    ),
    (
        "KC_KP_MINUS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(86),
        },
    ),
    (
        "KC_KP_PLUS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(87),
        },
    ),
    (
        "KC_KP_SLASH",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(84),
        },
    ),
    (
        "KC_L",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(15),
        },
    ),
    (
        "KC_LALT",
        Action::Key {
            mods: Mods(4),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LBRC",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(47),
        },
    ),
    (
        "KC_LCMD",
        Action::Key {
            mods: Mods(8),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LCTL",
        Action::Key {
            mods: Mods(1),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LEFT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(80),
        },
    ),
    (
        "KC_LEFT_ALT",
        Action::Key {
            mods: Mods(4),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LEFT_BRACKET",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(47),
        },
    ),
    (
        "KC_LEFT_CTRL",
        Action::Key {
            mods: Mods(1),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LEFT_GUI",
        Action::Key {
            mods: Mods(8),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LEFT_SHIFT",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LGUI",
        Action::Key {
            mods: Mods(8),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LOPT",
        Action::Key {
            mods: Mods(4),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LSFT",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(0),
        },
    ),
    (
        "KC_LWIN",
        Action::Key {
            mods: Mods(8),
            code: KeyCode(0),
        },
    ),
    (
        "KC_M",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(16),
        },
    ),
    (
        "KC_MEDIA_NEXT_TRACK",
        Action::Consumer(ConsumerUsage(0x00B5)),
    ),
    (
        "KC_MEDIA_PLAY_PAUSE",
        Action::Consumer(ConsumerUsage(0x00CD)),
    ),
    (
        "KC_MEDIA_PREV_TRACK",
        Action::Consumer(ConsumerUsage(0x00B6)),
    ),
    ("KC_MEDIA_STOP", Action::Consumer(ConsumerUsage(0x00B7))),
    (
        "KC_MINS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(45),
        },
    ),
    (
        "KC_MINUS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(45),
        },
    ),
    ("KC_MNXT", Action::Consumer(ConsumerUsage(0x00B5))),
    ("KC_MPLY", Action::Consumer(ConsumerUsage(0x00CD))),
    ("KC_MPRV", Action::Consumer(ConsumerUsage(0x00B6))),
    ("KC_MSTP", Action::Consumer(ConsumerUsage(0x00B7))),
    ("KC_MUTE", Action::Consumer(ConsumerUsage(0x00E2))),
    (
        "KC_N",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(17),
        },
    ),
    ("KC_NO", Action::NoOp),
    (
        "KC_NONUS_BACKSLASH",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(100),
        },
    ),
    (
        "KC_NONUS_HASH",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(50),
        },
    ),
    (
        "KC_NUBS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(100),
        },
    ),
    (
        "KC_NUHS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(50),
        },
    ),
    (
        "KC_NUM",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(83),
        },
    ),
    (
        "KC_NUM_LOCK",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(83),
        },
    ),
    (
        "KC_O",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(18),
        },
    ),
    (
        "KC_P",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(19),
        },
    ),
    (
        "KC_P0",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(98),
        },
    ),
    (
        "KC_P1",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(89),
        },
    ),
    (
        "KC_P2",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(90),
        },
    ),
    (
        "KC_P3",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(91),
        },
    ),
    (
        "KC_P4",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(92),
        },
    ),
    (
        "KC_P5",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(93),
        },
    ),
    (
        "KC_P6",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(94),
        },
    ),
    (
        "KC_P7",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(95),
        },
    ),
    (
        "KC_P8",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(96),
        },
    ),
    (
        "KC_P9",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(97),
        },
    ),
    (
        "KC_PAGE_DOWN",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(78),
        },
    ),
    (
        "KC_PAGE_UP",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(75),
        },
    ),
    (
        "KC_PAST",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(85),
        },
    ),
    (
        "KC_PAUS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(72),
        },
    ),
    (
        "KC_PAUSE",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(72),
        },
    ),
    (
        "KC_PDOT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(99),
        },
    ),
    (
        "KC_PENT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(88),
        },
    ),
    (
        "KC_PGDN",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(78),
        },
    ),
    (
        "KC_PGUP",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(75),
        },
    ),
    (
        "KC_PMNS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(86),
        },
    ),
    (
        "KC_PPLS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(87),
        },
    ),
    (
        "KC_PRINT_SCREEN",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(70),
        },
    ),
    (
        "KC_PSCR",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(70),
        },
    ),
    (
        "KC_PSLS",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(84),
        },
    ),
    (
        "KC_Q",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(20),
        },
    ),
    (
        "KC_QUOT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(52),
        },
    ),
    (
        "KC_QUOTE",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(52),
        },
    ),
    (
        "KC_R",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(21),
        },
    ),
    (
        "KC_RALT",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RBRC",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(48),
        },
    ),
    (
        "KC_RCMD",
        Action::Key {
            mods: Mods(128),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RCTL",
        Action::Key {
            mods: Mods(16),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RGHT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(79),
        },
    ),
    (
        "KC_RGUI",
        Action::Key {
            mods: Mods(128),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RIGHT",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(79),
        },
    ),
    (
        "KC_RIGHT_ALT",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RIGHT_BRACKET",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(48),
        },
    ),
    (
        "KC_RIGHT_CTRL",
        Action::Key {
            mods: Mods(16),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RIGHT_GUI",
        Action::Key {
            mods: Mods(128),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RIGHT_SHIFT",
        Action::Key {
            mods: Mods(32),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RSFT",
        Action::Key {
            mods: Mods(32),
            code: KeyCode(0),
        },
    ),
    (
        "KC_RWIN",
        Action::Key {
            mods: Mods(128),
            code: KeyCode(0),
        },
    ),
    (
        "KC_S",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(22),
        },
    ),
    (
        "KC_SCLN",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(51),
        },
    ),
    (
        "KC_SCRL",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(71),
        },
    ),
    (
        "KC_SCROLL_LOCK",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(71),
        },
    ),
    (
        "KC_SEMICOLON",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(51),
        },
    ),
    (
        "KC_SLASH",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(56),
        },
    ),
    (
        "KC_SLSH",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(56),
        },
    ),
    (
        "KC_SPACE",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(44),
        },
    ),
    (
        "KC_SPC",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(44),
        },
    ),
    (
        "KC_T",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(23),
        },
    ),
    (
        "KC_TAB",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(43),
        },
    ),
    ("KC_TRANSPARENT", Action::Transparent),
    ("KC_TRNS", Action::Transparent),
    (
        "KC_U",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(24),
        },
    ),
    (
        "KC_UP",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(82),
        },
    ),
    (
        "KC_V",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(25),
        },
    ),
    ("KC_VOLD", Action::Consumer(ConsumerUsage(0x00EA))),
    ("KC_VOLU", Action::Consumer(ConsumerUsage(0x00E9))),
    (
        "KC_W",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(26),
        },
    ),
    (
        "KC_X",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(27),
        },
    ),
    (
        "KC_Y",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(28),
        },
    ),
    (
        "KC_Z",
        Action::Key {
            mods: Mods(0),
            code: KeyCode(29),
        },
    ),
    (
        "LALT",
        Action::Key {
            mods: Mods(4),
            code: KeyCode(0),
        },
    ),
    (
        "LCTL",
        Action::Key {
            mods: Mods(1),
            code: KeyCode(0),
        },
    ),
    (
        "LGUI",
        Action::Key {
            mods: Mods(8),
            code: KeyCode(0),
        },
    ),
    (
        "LSFT",
        Action::Key {
            mods: Mods(2),
            code: KeyCode(0),
        },
    ),
    ("MEDIA_NEXT", Action::Consumer(ConsumerUsage(0x00B5))),
    ("MEDIA_PLAY", Action::Consumer(ConsumerUsage(0x00CD))),
    ("MEDIA_PREV", Action::Consumer(ConsumerUsage(0x00B6))),
    ("MEDIA_STOP", Action::Consumer(ConsumerUsage(0x00B7))),
    ("QK_BOOT", Action::Bootloader),
    ("QK_BOOTLOADER", Action::Bootloader),
    (
        "RALT",
        Action::Key {
            mods: Mods(64),
            code: KeyCode(0),
        },
    ),
    (
        "RCTL",
        Action::Key {
            mods: Mods(16),
            code: KeyCode(0),
        },
    ),
    (
        "RGUI",
        Action::Key {
            mods: Mods(128),
            code: KeyCode(0),
        },
    ),
    (
        "RSFT",
        Action::Key {
            mods: Mods(32),
            code: KeyCode(0),
        },
    ),
    ("XXXXXXX", Action::NoOp),
    ("_______", Action::Transparent),
];
/// Parses a plain key name or a layer/modifier function.
#[expect(
    clippy::indexing_slicing,
    reason = "binary_search returns an in-range name-table index"
)]
#[doc = "

# Errors

Returns the specific parse failure for unknown names, malformed functions, or invalid layers."]
pub fn parse_key(text: &str, layer_count: u8) -> Result<Action, KeyParseError> {
    if let Ok(i) = NAMES.binary_search_by_key(&text, |e| e.0) {
        return Ok(NAMES[i].1);
    }
    if let Some((name, _)) = text.split_once('(') {
        if !text.ends_with(')') {
            return Err(KeyParseError::MissingCloseParen);
        }
        let inner = &text[name.len() + 1..text.len() - 1];
        if name == "MO" || name == "TG" {
            if inner.is_empty() || !inner.bytes().all(|b| b.is_ascii_digit()) {
                return Err(KeyParseError::BadLayerNumber);
            }
            let n = inner
                .parse::<u8>()
                .map_err(|_| KeyParseError::BadLayerNumber)?;
            if n >= layer_count {
                return Err(KeyParseError::LayerOutOfRange);
            }
            return Ok(if name == "MO" {
                Action::MomentaryLayer(LayerId(n))
            } else {
                Action::ToggleLayer(LayerId(n))
            });
        }
        let bit = match name {
            "LCTL" | "C" => 1,
            "LSFT" | "S" => 2,
            "LALT" | "A" => 4,
            "LGUI" | "G" => 8,
            "RCTL" => 16,
            "RSFT" => 32,
            "RALT" | "ALGR" => 64,
            "RGUI" => 128,
            _ => return Err(KeyParseError::UnknownFunction),
        };
        let action = parse_key(inner, layer_count)?;
        return match action {
            Action::Key { mods, code } => Ok(Action::Key {
                mods: mods.union(Mods(bit)),
                code,
            }),
            _ => Err(KeyParseError::ModifierNeedsKey),
        };
    }
    if text.contains(')') {
        Err(KeyParseError::TrailingInput)
    } else {
        Err(KeyParseError::UnknownName)
    }
}
/// Finds the closest known name within edit distance two.
pub fn suggest(text: &str) -> Option<&'static str> {
    NAMES
        .iter()
        .filter_map(|(n, _)| {
            let d = distance(text, n);
            if d <= 2 { Some((*n, d)) } else { None }
        })
        .min_by_key(|(n, d)| (*d, *n))
        .map(|(n, _)| n)
}
#[expect(
    clippy::needless_range_loop,
    reason = "the edit-distance recurrence requires neighboring indexed cells"
)]
#[expect(
    clippy::indexing_slicing,
    reason = "the dynamic-programming row is bounded to 64 entries"
)]
fn distance(a: &str, b: &str) -> usize {
    let x = a.as_bytes();
    let y = b.as_bytes();
    let mut row = [0usize; 64];
    if y.len() >= row.len() {
        return usize::MAX;
    }
    for j in 0..=y.len() {
        row[j] = j;
    }
    for (i, ca) in x.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for j in 0..y.len() {
            let old = row[j + 1];
            row[j + 1] = (row[j + 1] + 1)
                .min(row[j] + 1)
                .min(prev + usize::from(ca != &y[j]));
            prev = old;
        }
    }
    row[y.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_sorted_unique_and_round_trip() {
        assert!(NAMES.windows(2).all(|w| w[0].0 < w[1].0));
        for (name, action) in NAMES {
            assert_eq!(parse_key(name, 8), Ok(*action), "{name}");
        }
    }
    #[test]
    fn parse_errors_and_suggestion_are_specific() {
        let bad = [
            ("NOT_A_KEY", KeyParseError::UnknownName),
            ("WAT(1)", KeyParseError::UnknownFunction),
            ("MO(", KeyParseError::MissingCloseParen),
            ("MO(x)", KeyParseError::BadLayerNumber),
            ("MO(2)", KeyParseError::LayerOutOfRange),
            ("LSFT(MO(1))", KeyParseError::ModifierNeedsKey),
            ("KC_A)", KeyParseError::TrailingInput),
        ];
        for (input, expected) in bad {
            assert_eq!(parse_key(input, 2), Err(expected), "{input}");
        }
        assert_eq!(suggest("KC_ESCC"), Some("KC_ESC"));
        assert_eq!(
            parse_key("KC_F13", 2),
            Ok(Action::Key {
                mods: Mods(0),
                code: KeyCode(0x68)
            })
        );
        assert_eq!(
            parse_key("KC_F24", 2),
            Ok(Action::Key {
                mods: Mods(0),
                code: KeyCode(0x73)
            })
        );
    }
    #[test]
    fn modifiers_nest_and_german_aliases_are_independent() {
        assert_eq!(
            parse_key("LSFT(RALT(KC_4))", 2),
            Ok(Action::Key {
                mods: Mods(66),
                code: KeyCode(0x21)
            })
        );
        let aliases = [
            ("DE_Y", 0x1d, 0),
            ("DE_Z", 0x1c, 0),
            ("DE_AT", 0x14, 64),
            ("DE_LBRC", 0x25, 64),
            ("DE_EXLM", 0x1e, 2),
            ("DE_UDIA", 0x2f, 0),
            ("DE_MICR", 0x10, 64),
        ];
        for (name, code, mods) in aliases {
            assert_eq!(
                parse_key(name, 2),
                Ok(Action::Key {
                    mods: Mods(mods),
                    code: KeyCode(code)
                }),
                "{name}"
            );
        }
    }
}

#[cfg(test)]
mod german_table_tests {
    use super::*;
    const EXPECTED: [(&str, &str, u8); 79] = [
        ("DE_A", "KC_A", 0),
        ("DE_B", "KC_B", 0),
        ("DE_C", "KC_C", 0),
        ("DE_D", "KC_D", 0),
        ("DE_E", "KC_E", 0),
        ("DE_F", "KC_F", 0),
        ("DE_G", "KC_G", 0),
        ("DE_H", "KC_H", 0),
        ("DE_I", "KC_I", 0),
        ("DE_J", "KC_J", 0),
        ("DE_K", "KC_K", 0),
        ("DE_L", "KC_L", 0),
        ("DE_M", "KC_M", 0),
        ("DE_N", "KC_N", 0),
        ("DE_O", "KC_O", 0),
        ("DE_P", "KC_P", 0),
        ("DE_Q", "KC_Q", 0),
        ("DE_R", "KC_R", 0),
        ("DE_S", "KC_S", 0),
        ("DE_T", "KC_T", 0),
        ("DE_U", "KC_U", 0),
        ("DE_V", "KC_V", 0),
        ("DE_W", "KC_W", 0),
        ("DE_X", "KC_X", 0),
        ("DE_Y", "KC_Z", 0),
        ("DE_Z", "KC_Y", 0),
        ("DE_1", "KC_1", 0),
        ("DE_2", "KC_2", 0),
        ("DE_3", "KC_3", 0),
        ("DE_4", "KC_4", 0),
        ("DE_5", "KC_5", 0),
        ("DE_6", "KC_6", 0),
        ("DE_7", "KC_7", 0),
        ("DE_8", "KC_8", 0),
        ("DE_9", "KC_9", 0),
        ("DE_0", "KC_0", 0),
        ("DE_CIRC", "KC_GRV", 0),
        ("DE_SS", "KC_MINS", 0),
        ("DE_ACUT", "KC_EQL", 0),
        ("DE_UDIA", "KC_LBRC", 0),
        ("DE_PLUS", "KC_RBRC", 0),
        ("DE_ODIA", "KC_SCLN", 0),
        ("DE_ADIA", "KC_QUOT", 0),
        ("DE_HASH", "KC_NUHS", 0),
        ("DE_LABK", "KC_NUBS", 0),
        ("DE_COMM", "KC_COMM", 0),
        ("DE_DOT", "KC_DOT", 0),
        ("DE_MINS", "KC_SLSH", 0),
        ("DE_DEG", "KC_GRV", 2),
        ("DE_EXLM", "KC_1", 2),
        ("DE_DQUO", "KC_2", 2),
        ("DE_SECT", "KC_3", 2),
        ("DE_DLR", "KC_4", 2),
        ("DE_PERC", "KC_5", 2),
        ("DE_AMPR", "KC_6", 2),
        ("DE_SLSH", "KC_7", 2),
        ("DE_LPRN", "KC_8", 2),
        ("DE_RPRN", "KC_9", 2),
        ("DE_EQL", "KC_0", 2),
        ("DE_QUES", "KC_MINS", 2),
        ("DE_GRV", "KC_EQL", 2),
        ("DE_ASTR", "KC_RBRC", 2),
        ("DE_QUOT", "KC_NUHS", 2),
        ("DE_RABK", "KC_NUBS", 2),
        ("DE_SCLN", "KC_COMM", 2),
        ("DE_COLN", "KC_DOT", 2),
        ("DE_UNDS", "KC_SLSH", 2),
        ("DE_SUP2", "KC_2", 64),
        ("DE_SUP3", "KC_3", 64),
        ("DE_LCBR", "KC_7", 64),
        ("DE_LBRC", "KC_8", 64),
        ("DE_RBRC", "KC_9", 64),
        ("DE_RCBR", "KC_0", 64),
        ("DE_BSLS", "KC_MINS", 64),
        ("DE_AT", "KC_Q", 64),
        ("DE_EURO", "KC_E", 64),
        ("DE_TILD", "KC_RBRC", 64),
        ("DE_PIPE", "KC_NUBS", 64),
        ("DE_MICR", "KC_M", 64),
    ];
    #[test]
    fn all_german_aliases_match_configuration_spec_targets() {
        assert_eq!(
            NAMES
                .iter()
                .filter(|(name, _)| name.starts_with("DE_"))
                .count(),
            EXPECTED.len()
        );
        for (alias, base, modifier) in EXPECTED {
            let Action::Key { code, .. } = parse_key(base, 2).expect("base keyboard name") else {
                panic!("base name is not a key");
            };
            assert_eq!(
                parse_key(alias, 2),
                Ok(Action::Key {
                    mods: Mods(modifier),
                    code
                }),
                "{alias}"
            );
        }
    }
}
