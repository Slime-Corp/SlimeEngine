//! Windows' keyboard: Win32's messages of the keys turned into `uwui-types`'s keys, modifiers and
//! focus
//! (`docs/adr/0318-windows-keys-from-their-messages-altgr-neither-control-nor-alt-touch-and-the-pen-through-pointer-messages.md`).
//!
//! The translation is a function of the messages, of Windows' state of the modifier keys at each,
//! and of a table of the layout: it knows Win32 by its numbers alone, so that it is compiled and
//! tested on every platform. Windows' layer (`windows::keyboard`) reads what it needs of Win32: the
//! next message of the keyboard, left in the queue, the state of the keys (`GetKeyState`), the
//! layout's table (`ToUnicodeEx`).
//!
//! - A key is told from its message, `WM_KEYDOWN`, `WM_KEYUP` and their `WM_SYS*` forms; its text
//!   from the character messages that `TranslateMessage` puts behind a press, joined: a press waits
//!   for them while the next message of the keyboard is one.
//! - `physical` is the scan code, its bit 7 cleared, `0xE000` added where extended, else read from
//!   the virtual key where Windows gives none; Pause, Num Lock, Print Screen, the right Shift under
//!   an input method and Korean's language keys by a table of exceptions; `VK_PACKET`'s, the keys
//!   that a program sends as characters, `Unidentified`.
//! - `logical` is a named key by its virtual key, which Control does not change; else the
//!   character that the press's messages give, where they give one character; else the layout's
//!   table, a character as Shift, AltGr and Caps Lock make it, never Control, or a dead key. A
//!   dead key's press is [`Key::Dead`] with its character.
//! - The text is `TranslateMessage`'s, with three rules: a named key's is the one that every
//!   platform gives, Space's its own characters where it has some, a dead key's after one, which
//!   Windows types alone, else a space; where Control is held without
//!   Alt, the table's character without Control; text that follows no press is told as the press
//!   of an `Unidentified` key with that text, then its release. A lone high surrogate waits for the
//!   next character message.
//! - A press is a repeat where `lParam` says that the key was down before, a Shift key only where
//!   the layer holds that same Shift; a count above one is told as that many presses. Windows'
//!   repeats of the modifiers and of the lock keys are not told.
//! - A release of a key that the layer does not hold, as Print Screen's, is told as its press then
//!   its release; a modifier's, whose state the modifiers tell, not at all.
//! - The left Control that Windows sends with AltGr, at the same message time as the right Alt, is
//!   not told; the right Alt is AltGr where the layout types with it, and holds neither Control nor
//!   Alt. Windows' one release of both Shift keys releases both.
//! - The modifiers are Windows' own state of each side's key, told once per change, before the key
//!   that changes them; a Shift or Windows key that the layer holds and Windows finds up at a turn
//!   is told released.
//! - The key that completes Alt+Space, which opens the system's menu, or Alt+F4 is not told.
//! - The focus is told as it changes, then the modifiers held, or released as it goes; the keys
//!   held and a lone surrogate are forgotten then, as the keys held at the end of a modal loop. The
//!   layer keeps no dead key of its own: the press that ends one reads what Windows types, wherever
//!   Windows keeps it.

use uwui_types::input::{ButtonState, Key, KeyCode, KeyEvent, Modifiers, NamedKey};

use crate::Input;

// Win32's numbers, which `windows-sys` declares only on Windows; a test there checks each.

// The keyboard's messages.
pub(crate) const WM_KEYDOWN: u32 = 0x0100;
pub(crate) const WM_KEYUP: u32 = 0x0101;
pub(crate) const WM_CHAR: u32 = 0x0102;
pub(crate) const WM_DEADCHAR: u32 = 0x0103;
pub(crate) const WM_SYSKEYDOWN: u32 = 0x0104;
pub(crate) const WM_SYSKEYUP: u32 = 0x0105;
pub(crate) const WM_SYSCHAR: u32 = 0x0106;
pub(crate) const WM_SYSDEADCHAR: u32 = 0x0107;

// The flags of a key message's `lParam`, above its repeat count and its scan code: `KF_*`, which
// Win32 gives for the high word.
pub(crate) const KF_EXTENDED: u32 = 0x0100 << 16;
pub(crate) const KF_ALTDOWN: u32 = 0x2000 << 16;
pub(crate) const KF_REPEAT: u32 = 0x4000 << 16;

/// The system's command of the menu that Alt or F10 opens, `WM_SYSCOMMAND`'s.
pub(crate) const SC_KEYMENU: u32 = 0xF100;

// The virtual keys.
pub(crate) const VK_CANCEL: u32 = 0x03;
pub(crate) const VK_BACK: u32 = 0x08;
pub(crate) const VK_TAB: u32 = 0x09;
pub(crate) const VK_RETURN: u32 = 0x0D;
pub(crate) const VK_SHIFT: u32 = 0x10;
pub(crate) const VK_CONTROL: u32 = 0x11;
pub(crate) const VK_MENU: u32 = 0x12;
pub(crate) const VK_PAUSE: u32 = 0x13;
pub(crate) const VK_CAPITAL: u32 = 0x14;
pub(crate) const VK_ESCAPE: u32 = 0x1B;
pub(crate) const VK_SPACE: u32 = 0x20;
pub(crate) const VK_PRIOR: u32 = 0x21;
pub(crate) const VK_NEXT: u32 = 0x22;
pub(crate) const VK_END: u32 = 0x23;
pub(crate) const VK_HOME: u32 = 0x24;
pub(crate) const VK_LEFT: u32 = 0x25;
pub(crate) const VK_UP: u32 = 0x26;
pub(crate) const VK_RIGHT: u32 = 0x27;
pub(crate) const VK_DOWN: u32 = 0x28;
pub(crate) const VK_SNAPSHOT: u32 = 0x2C;
pub(crate) const VK_INSERT: u32 = 0x2D;
pub(crate) const VK_DELETE: u32 = 0x2E;
pub(crate) const VK_LWIN: u32 = 0x5B;
pub(crate) const VK_RWIN: u32 = 0x5C;
pub(crate) const VK_APPS: u32 = 0x5D;
pub(crate) const VK_F1: u32 = 0x70;
pub(crate) const VK_F4: u32 = 0x73;
pub(crate) const VK_F24: u32 = 0x87;
pub(crate) const VK_NUMLOCK: u32 = 0x90;
pub(crate) const VK_SCROLL: u32 = 0x91;
pub(crate) const VK_LSHIFT: u32 = 0xA0;
pub(crate) const VK_RSHIFT: u32 = 0xA1;
pub(crate) const VK_LCONTROL: u32 = 0xA2;
pub(crate) const VK_RCONTROL: u32 = 0xA3;
pub(crate) const VK_LMENU: u32 = 0xA4;
pub(crate) const VK_RMENU: u32 = 0xA5;
pub(crate) const VK_VOLUME_MUTE: u32 = 0xAD;
pub(crate) const VK_VOLUME_DOWN: u32 = 0xAE;
pub(crate) const VK_VOLUME_UP: u32 = 0xAF;
pub(crate) const VK_MEDIA_NEXT_TRACK: u32 = 0xB0;
pub(crate) const VK_MEDIA_PREV_TRACK: u32 = 0xB1;
pub(crate) const VK_MEDIA_STOP: u32 = 0xB2;
pub(crate) const VK_MEDIA_PLAY_PAUSE: u32 = 0xB3;
pub(crate) const VK_PACKET: u32 = 0xE7;

/// When an input was, as the layer stamps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stamp {
    /// At its message's time, milliseconds of the system's tick (`GetMessageTime`).
    Message(u32),
    /// As the layer received it: the focus, and what the layer finds itself.
    Received,
}

/// A message of the keyboard, as the window's procedure gets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Keystroke {
    /// Which: one of the four of the keys, or of the four of their characters.
    pub(crate) message: u32,
    /// A key's virtual key, or a character message's UTF-16 unit.
    pub(crate) wparam: u32,
    /// A key's repeat count, scan code and flags, which its characters' messages repeat.
    pub(crate) lparam: u32,
    /// Its time, milliseconds of the system's tick.
    pub(crate) time: u32,
}

impl Keystroke {
    fn is_key(self) -> bool {
        matches!(
            self.message,
            WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP
        )
    }

    fn is_press(self) -> bool {
        matches!(self.message, WM_KEYDOWN | WM_SYSKEYDOWN)
    }

    fn is_character(self) -> bool {
        matches!(
            self.message,
            WM_CHAR | WM_DEADCHAR | WM_SYSCHAR | WM_SYSDEADCHAR
        )
    }

    fn vk(self) -> u32 {
        self.wparam & 0xFF
    }

    fn extended(self) -> bool {
        self.lparam & KF_EXTENDED != 0
    }

    /// How many presses Windows merged into the message, one at least.
    fn count(self) -> u16 {
        ((self.lparam & 0xFFFF) as u16).max(1)
    }
}

/// Windows' state of the modifier keys, each side's, left then right, and of Caps Lock, as the
/// thread's messages have it (`GetKeyState`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KeyState {
    pub(crate) shift: [bool; 2],
    pub(crate) control: [bool; 2],
    pub(crate) alt: [bool; 2],
    pub(crate) win: [bool; 2],
    pub(crate) caps_lock: bool,
}

/// What turns a key's character on a layout: Shift, AltGr, which is Control and Alt to Windows,
/// and Caps Lock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Level {
    pub(crate) shift: bool,
    pub(crate) altgr: bool,
    pub(crate) caps_lock: bool,
}

/// How many levels a layout's table holds for each key.
const LEVELS: usize = 8;

impl Level {
    fn of(state: KeyState) -> Self {
        let any = |[left, right]: [bool; 2]| left || right;
        Self {
            shift: any(state.shift),
            altgr: any(state.control) && any(state.alt),
            caps_lock: state.caps_lock,
        }
    }

    fn index(self) -> usize {
        usize::from(self.shift) | usize::from(self.altgr) << 1 | usize::from(self.caps_lock) << 2
    }

    fn from_index(index: usize) -> Self {
        Self {
            shift: index & 1 != 0,
            altgr: index & 2 != 0,
            caps_lock: index & 4 != 0,
        }
    }
}

/// What a key gives at a level of a layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Produced {
    /// Its characters, one usually.
    Text(String),
    /// A dead key, with the character that it gives on its own.
    Dead(char),
}

impl Produced {
    /// What `ToUnicodeEx` gave: `written`, its answer, and the UTF-16 units that it wrote in
    /// `buffer`: a dead key's character where negative, nothing for zero.
    pub(crate) fn translated(written: i32, buffer: &[u16]) -> Option<Self> {
        if written < 0 {
            let dead = char::from_u32(u32::from(*buffer.first()?))?;
            return Some(Self::Dead(dead));
        }
        let length = usize::try_from(written).ok()?.min(buffer.len());
        let text = String::from_utf16(&buffer[..length]).ok()?;
        (!text.is_empty()).then_some(Self::Text(text))
    }
}

/// A keyboard layout's table: what each virtual key gives at each level.
#[derive(Debug, Default)]
pub(crate) struct Layout {
    keys: Vec<[Option<Produced>; LEVELS]>,
    altgr: bool,
}

impl Layout {
    /// The table of a layout whose virtual key `vk` gives `produced(vk, level)` at each level.
    pub(crate) fn new(mut produced: impl FnMut(u8, Level) -> Option<Produced>) -> Self {
        let keys: Vec<[Option<Produced>; LEVELS]> = (0..=u8::MAX)
            .map(|vk| std::array::from_fn(|index| produced(vk, Level::from_index(index))))
            .collect();
        // A layout types with AltGr where a key gives something else with Control and Alt.
        let altgr = keys.iter().any(|levels| {
            (0..LEVELS).filter(|index| index & 2 != 0).any(|index| {
                let typed = match &levels[index] {
                    Some(Produced::Text(text)) => printable(text),
                    Some(Produced::Dead(_)) => true,
                    None => false,
                };
                typed && levels[index] != levels[index & !2]
            })
        });
        Self { keys, altgr }
    }

    /// Whether the right Alt is AltGr, which types other characters.
    pub(crate) fn has_altgr(&self) -> bool {
        self.altgr
    }

    /// What the virtual key `vk` gives at `level`; at AltGr's, what it gives without AltGr where
    /// it gives nothing with it.
    pub(crate) fn produced(&self, vk: u32, level: Level) -> Option<&Produced> {
        let levels = self.keys.get(usize::try_from(vk).ok()?)?;
        levels[level.index()].as_ref().or_else(|| {
            level
                .altgr
                .then(|| {
                    levels[Level {
                        altgr: false,
                        ..level
                    }
                    .index()]
                    .as_ref()
                })
                .flatten()
        })
    }
}

/// Whether `text` holds something and no control character.
fn printable(text: &str) -> bool {
    !text.is_empty() && !text.chars().any(char::is_control)
}

/// The logical key of what a layout's key gives.
fn produced_key(produced: Option<&Produced>) -> Key {
    match produced {
        Some(Produced::Text(text)) if printable(text) => Key::Character(text.clone()),
        Some(Produced::Dead(dead)) => Key::Dead(Some(*dead)),
        _ => Key::Unidentified,
    }
}

/// The text of what a layout's key gives: none for a dead key.
fn produced_text(produced: Option<&Produced>) -> Option<String> {
    match produced {
        Some(Produced::Text(text)) if printable(text) => Some(text.clone()),
        _ => None,
    }
}

/// Whether `SC_KEYMENU`, `WM_SYSCOMMAND`'s command `command` with the character `character` in its
/// `lParam`, is answered without Windows' menu: Alt alone and F10, which give no character, and
/// Alt with a letter, which would beep; Alt+Space opens the system's menu still.
pub(crate) fn keeps_the_menu_closed(command: u32, character: u32) -> bool {
    command & 0xFFF0 == SC_KEYMENU && character != u32::from(b' ')
}

/// The physical key of a key message, by its place: its scan code, bit 7 cleared, `0xE000` added
/// where extended; where it has none, `scan_of` reads it from the virtual key, its prefix in the
/// high byte (`MapVirtualKeyExW`'s `MAPVK_VK_TO_VSC_EX`).
pub(crate) fn place(stroke: Keystroke, scan_of: impl FnOnce(u32) -> u32) -> KeyCode {
    let vk = stroke.vk();
    if vk == VK_PACKET {
        // A character that a program sends, which no key gives.
        return KeyCode::Unidentified;
    }
    // Bit 7 is a release's in the keyboard's own codes, which an on-screen keyboard leaves set.
    let scan = (stroke.lparam >> 16) & 0x7F;
    let code = if scan == 0 {
        scan_of(vk)
    } else if stroke.extended() {
        0xE000 | scan
    } else {
        scan
    };
    key_code(code)
}

/// The physical key of a scan code, its prefix in the high byte, as the W3C's `code` values name
/// the key at that place: Windows' table of scan codes, "Keyboard Input", and its exceptions.
fn key_code(code: u32) -> KeyCode {
    use KeyCode as C;
    match code {
        0x01 => C::Escape,
        0x02 => C::Digit1,
        0x03 => C::Digit2,
        0x04 => C::Digit3,
        0x05 => C::Digit4,
        0x06 => C::Digit5,
        0x07 => C::Digit6,
        0x08 => C::Digit7,
        0x09 => C::Digit8,
        0x0A => C::Digit9,
        0x0B => C::Digit0,
        0x0C => C::Minus,
        0x0D => C::Equal,
        0x0E => C::Backspace,
        0x0F => C::Tab,
        0x10 => C::KeyQ,
        0x11 => C::KeyW,
        0x12 => C::KeyE,
        0x13 => C::KeyR,
        0x14 => C::KeyT,
        0x15 => C::KeyY,
        0x16 => C::KeyU,
        0x17 => C::KeyI,
        0x18 => C::KeyO,
        0x19 => C::KeyP,
        0x1A => C::BracketLeft,
        0x1B => C::BracketRight,
        0x1C => C::Enter,
        0x1D => C::ControlLeft,
        0x1E => C::KeyA,
        0x1F => C::KeyS,
        0x20 => C::KeyD,
        0x21 => C::KeyF,
        0x22 => C::KeyG,
        0x23 => C::KeyH,
        0x24 => C::KeyJ,
        0x25 => C::KeyK,
        0x26 => C::KeyL,
        0x27 => C::Semicolon,
        0x28 => C::Quote,
        0x29 => C::Backquote,
        0x2A => C::ShiftLeft,
        0x2B => C::Backslash,
        0x2C => C::KeyZ,
        0x2D => C::KeyX,
        0x2E => C::KeyC,
        0x2F => C::KeyV,
        0x30 => C::KeyB,
        0x31 => C::KeyN,
        0x32 => C::KeyM,
        0x33 => C::Comma,
        0x34 => C::Period,
        0x35 => C::Slash,
        // The right Shift, which an input method of China's, Japan's or Korea's marks extended.
        0x36 | 0xE036 => C::ShiftRight,
        0x37 => C::NumpadMultiply,
        0x38 => C::AltLeft,
        0x39 => C::Space,
        0x3A => C::CapsLock,
        0x3B => C::F1,
        0x3C => C::F2,
        0x3D => C::F3,
        0x3E => C::F4,
        0x3F => C::F5,
        0x40 => C::F6,
        0x41 => C::F7,
        0x42 => C::F8,
        0x43 => C::F9,
        0x44 => C::F10,
        // Pause shares Num Lock's code, without the extended flag; with Control it is Break,
        // extended 0x46; read from its virtual key, it is 0xE11D, the first of its own sequence.
        0x45 | 0xE046 | 0xE11D => C::Pause,
        0xE045 => C::NumLock,
        0x46 => C::ScrollLock,
        0x47 => C::Numpad7,
        0x48 => C::Numpad8,
        0x49 => C::Numpad9,
        0x4A => C::NumpadSubtract,
        0x4B => C::Numpad4,
        0x4C => C::Numpad5,
        0x4D => C::Numpad6,
        0x4E => C::NumpadAdd,
        0x4F => C::Numpad1,
        0x50 => C::Numpad2,
        0x51 => C::Numpad3,
        0x52 => C::Numpad0,
        0x53 => C::NumpadDecimal,
        // Print Screen with Alt is SysRq, 0x54.
        0x54 | 0xE037 => C::PrintScreen,
        0x56 => C::IntlBackslash,
        0x57 => C::F11,
        0x58 => C::F12,
        0x59 => C::NumpadEqual,
        0x64 => C::F13,
        0x65 => C::F14,
        0x66 => C::F15,
        0x67 => C::F16,
        0x68 => C::F17,
        0x69 => C::F18,
        0x6A => C::F19,
        0x6B => C::F20,
        0x6C => C::F21,
        0x6D => C::F22,
        0x6E => C::F23,
        0x70 => C::KanaMode,
        // Korea's Hanja and Hangul keys, which come as releases alone, their bit 7 set: 0xF1 and
        // 0xF2.
        0x71 => C::Lang2,
        0x72 => C::Lang1,
        0x73 => C::IntlRo,
        0x76 => C::F24,
        0x77 => C::Lang4,
        0x78 => C::Lang3,
        0x79 => C::Convert,
        0x7B => C::NonConvert,
        0x7D => C::IntlYen,
        0x7E => C::NumpadComma,
        0xE010 => C::MediaTrackPrevious,
        0xE019 => C::MediaTrackNext,
        0xE01C => C::NumpadEnter,
        0xE01D => C::ControlRight,
        0xE020 => C::AudioVolumeMute,
        0xE021 => C::LaunchApp2,
        0xE022 => C::MediaPlayPause,
        0xE024 => C::MediaStop,
        0xE02E => C::AudioVolumeDown,
        0xE030 => C::AudioVolumeUp,
        0xE032 => C::BrowserHome,
        0xE035 => C::NumpadDivide,
        0xE038 => C::AltRight,
        0xE047 => C::Home,
        0xE048 => C::ArrowUp,
        0xE049 => C::PageUp,
        0xE04B => C::ArrowLeft,
        0xE04D => C::ArrowRight,
        0xE04F => C::End,
        0xE050 => C::ArrowDown,
        0xE051 => C::PageDown,
        0xE052 => C::Insert,
        0xE053 => C::Delete,
        0xE05B => C::SuperLeft,
        0xE05C => C::SuperRight,
        0xE05D => C::ContextMenu,
        0xE05E => C::Power,
        0xE05F => C::Sleep,
        0xE063 => C::WakeUp,
        0xE065 => C::BrowserSearch,
        0xE066 => C::BrowserFavorites,
        0xE067 => C::BrowserRefresh,
        0xE068 => C::BrowserStop,
        0xE069 => C::BrowserForward,
        0xE06A => C::BrowserBack,
        0xE06B => C::LaunchApp1,
        0xE06C => C::LaunchMail,
        0xE06D => C::MediaSelect,
        _ => C::Unidentified,
    }
}

fn is_shift(vk: u32) -> bool {
    matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT)
}

/// The other side's place of a Shift, Control or Alt key at `physical`.
fn other_side(physical: KeyCode) -> Option<KeyCode> {
    use KeyCode as C;
    match physical {
        C::ShiftLeft => Some(C::ShiftRight),
        C::ShiftRight => Some(C::ShiftLeft),
        C::ControlLeft => Some(C::ControlRight),
        C::ControlRight => Some(C::ControlLeft),
        C::AltLeft => Some(C::AltRight),
        C::AltRight => Some(C::AltLeft),
        _ => None,
    }
}

/// Shift, Control, Alt, AltGr and the Windows keys.
fn is_modifier(vk: u32) -> bool {
    matches!(
        vk,
        VK_SHIFT
            | VK_CONTROL
            | VK_MENU
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_LMENU
            | VK_RMENU
            | VK_LWIN
            | VK_RWIN
    )
}

fn is_lock(vk: u32) -> bool {
    matches!(vk, VK_CAPITAL | VK_NUMLOCK | VK_SCROLL)
}

/// The named key of the virtual key `vk`, at the place `physical` and `level`, on `layout`.
/// Control changes none: the virtual keys that Num Lock and Scroll Lock give with it, and Pause's
/// Break, are read by their place. The space bar is Space where it types a space or nothing, a
/// character key where its level types another, as Linux's keymaps make it.
fn named_key(vk: u32, physical: KeyCode, level: Level, layout: &Layout) -> Option<NamedKey> {
    use NamedKey as N;
    let named = match vk {
        VK_BACK => N::Backspace,
        VK_TAB => N::Tab,
        VK_RETURN => N::Enter,
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT => N::Shift,
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL => N::Control,
        VK_MENU | VK_LMENU | VK_RMENU if physical == KeyCode::AltRight && layout.has_altgr() => {
            N::AltGraph
        }
        VK_MENU | VK_LMENU | VK_RMENU => N::Alt,
        VK_PAUSE | VK_CANCEL => match physical {
            KeyCode::NumLock => N::NumLock,
            KeyCode::ScrollLock => N::ScrollLock,
            _ => N::Pause,
        },
        VK_CAPITAL => N::CapsLock,
        VK_ESCAPE => N::Escape,
        VK_SPACE => match layout.produced(vk, level) {
            Some(Produced::Text(text)) if text != " " => return None,
            _ => N::Space,
        },
        VK_PRIOR => N::PageUp,
        VK_NEXT => N::PageDown,
        VK_END => N::End,
        VK_HOME => N::Home,
        VK_LEFT => N::ArrowLeft,
        VK_UP => N::ArrowUp,
        VK_RIGHT => N::ArrowRight,
        VK_DOWN => N::ArrowDown,
        VK_SNAPSHOT => N::PrintScreen,
        VK_INSERT => N::Insert,
        VK_DELETE => N::Delete,
        VK_LWIN | VK_RWIN => N::Super,
        VK_APPS => N::ContextMenu,
        VK_F1..=VK_F24 => FUNCTION_KEYS[usize::try_from(vk - VK_F1).ok()?],
        VK_NUMLOCK => N::NumLock,
        VK_SCROLL => N::ScrollLock,
        VK_VOLUME_MUTE => N::AudioVolumeMute,
        VK_VOLUME_DOWN => N::AudioVolumeDown,
        VK_VOLUME_UP => N::AudioVolumeUp,
        VK_MEDIA_NEXT_TRACK => N::MediaTrackNext,
        VK_MEDIA_PREV_TRACK => N::MediaTrackPrevious,
        VK_MEDIA_STOP => N::MediaStop,
        VK_MEDIA_PLAY_PAUSE => N::MediaPlayPause,
        _ => return None,
    };
    Some(named)
}

/// F1 to F24, in their virtual keys' order.
const FUNCTION_KEYS: [NamedKey; 24] = [
    NamedKey::F1,
    NamedKey::F2,
    NamedKey::F3,
    NamedKey::F4,
    NamedKey::F5,
    NamedKey::F6,
    NamedKey::F7,
    NamedKey::F8,
    NamedKey::F9,
    NamedKey::F10,
    NamedKey::F11,
    NamedKey::F12,
    NamedKey::F13,
    NamedKey::F14,
    NamedKey::F15,
    NamedKey::F16,
    NamedKey::F17,
    NamedKey::F18,
    NamedKey::F19,
    NamedKey::F20,
    NamedKey::F21,
    NamedKey::F22,
    NamedKey::F23,
    NamedKey::F24,
];

/// Whether `stroke` is the left Control that Windows sends with AltGr: a left Control followed, at
/// the same time, by a right Alt going the same way; Microsoft documents the sequence, and SDL and
/// GLFW tell it by the time.
fn is_altgr_control(stroke: Keystroke, next: Option<Keystroke>) -> bool {
    stroke.is_key()
        && stroke.vk() == VK_CONTROL
        && !stroke.extended()
        && next.is_some_and(|next| {
            next.is_key()
                && next.is_press() == stroke.is_press()
                && next.vk() == VK_MENU
                && next.extended()
                && next.time == stroke.time
        })
}

/// A key's event.
fn key_event(physical: KeyCode, logical: Key, text: Option<String>, pressed: bool) -> KeyEvent {
    KeyEvent {
        physical,
        logical,
        text,
        state: if pressed {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        },
        repeat: false,
    }
}

/// A press that waits for the character messages behind it.
#[derive(Debug)]
struct Press {
    time: u32,
    vk: u32,
    physical: KeyCode,
    repeat: bool,
    /// How many presses Windows merged into its message.
    count: u16,
    level: Level,
    /// Whether Control is held without Alt, whose characters are control codes.
    control_alone: bool,
    /// Its characters' UTF-16 units.
    units: Vec<u16>,
    /// The character of a dead key, where its message says that the key is one.
    dead: Option<u16>,
}

/// What waits for the character messages behind it.
#[derive(Debug)]
enum Waiting {
    Press(Press),
    /// The key that completes Alt+Space or Alt+F4, whose characters are not told either.
    System,
    /// Characters that follow no press, from the time of the first.
    Text {
        time: u32,
        units: Vec<u16>,
    },
}

/// The keyboard of a window: what it told, what it holds and what waits.
#[derive(Debug, Default)]
pub(crate) struct Keys {
    focused: bool,
    /// The modifiers last told.
    told: Modifiers,
    /// The keys whose press was told and whose release was not, by their place.
    held: Vec<KeyCode>,
    /// The keys that completed Alt+Space or Alt+F4, whose release is not told either.
    system: Vec<KeyCode>,
    /// Whether the left Control that Windows sends with AltGr is down.
    altgr_control: bool,
    /// A high surrogate, which waits for its low one.
    high: Option<u16>,
    waiting: Option<Waiting>,
}

impl Keys {
    /// The keyboard's message `stroke`, Windows' state of the modifier keys `state` at it, the
    /// keyboard's next message in the queue `next`, which the layer leaves there: what it tells
    /// goes to `out`. `scan_of` reads a virtual key's scan code where the message gives none.
    pub(crate) fn message(
        &mut self,
        stroke: Keystroke,
        next: Option<Keystroke>,
        state: KeyState,
        layout: &Layout,
        scan_of: impl FnOnce(u32) -> u32,
        out: &mut Vec<(Stamp, Input)>,
    ) {
        if stroke.is_key() {
            // A press whose characters never came.
            self.finish(layout, out);
            self.key(stroke, next, state, layout, scan_of, out);
        } else if stroke.is_character() {
            self.character(stroke);
        }
        // The characters of a press come right behind it: what waits for them ends at the next
        // message that is not one.
        if !next.is_some_and(Keystroke::is_character) {
            self.finish(layout, out);
        }
    }

    fn key(
        &mut self,
        stroke: Keystroke,
        next: Option<Keystroke>,
        state: KeyState,
        layout: &Layout,
        scan_of: impl FnOnce(u32) -> u32,
        out: &mut Vec<(Stamp, Input)>,
    ) {
        if !self.focused {
            return;
        }
        let at = Stamp::Message(stroke.time);
        let pressed = stroke.is_press();
        if is_altgr_control(stroke, next) {
            self.altgr_control = pressed;
            self.tell_modifiers(state, layout, at, out);
            return;
        }
        self.altgr_control &= state.control[0];
        self.tell_modifiers(state, layout, at, out);
        let physical = place(stroke, scan_of);
        let level = Level::of(state);
        if pressed {
            self.press(stroke, physical, level);
        } else {
            self.release(stroke, physical, state, layout, out);
        }
    }

    fn press(&mut self, stroke: Keystroke, physical: KeyCode, level: Level) {
        let vk = stroke.vk();
        let mut repeat = stroke.lparam & KF_REPEAT != 0;
        // Shift's, Control's and Alt's virtual keys name no side: Windows marks one side's press
        // as a repeat while the other side is down.
        if other_side(physical).is_some_and(|other| self.held.contains(&other)) {
            repeat &= self.held.contains(&physical);
        }
        let repeats = !(is_modifier(vk) || is_lock(vk));
        if repeat && !repeats {
            // Linux's keymaps repeat none of them.
            return;
        }
        if stroke.message == WM_SYSKEYDOWN
            && stroke.lparam & KF_ALTDOWN != 0
            && matches!(vk, VK_SPACE | VK_F4)
        {
            // Alt+Space opens the system's menu, which the Space would press a button under;
            // Alt+F4 closes the window.
            if !self.system.contains(&physical) {
                self.system.push(physical);
            }
            // Alt's release would then read as Alt alone, which opens uwui's bar of menus where
            // the program keeps its window: the modifiers alone tell it.
            self.held
                .retain(|key| !matches!(key, KeyCode::AltLeft | KeyCode::AltRight));
            self.waiting = Some(Waiting::System);
            return;
        }
        // A key pressed again: the release of what completed Alt+Space did not come.
        self.system.retain(|key| *key != physical);
        // Keys without a place are held each, as two characters that a program sends at once.
        if !self.held.contains(&physical) || (physical == KeyCode::Unidentified && !repeat) {
            self.held.push(physical);
        }
        self.waiting = Some(Waiting::Press(Press {
            time: stroke.time,
            vk,
            physical,
            repeat,
            count: if repeats { stroke.count() } else { 1 },
            level,
            control_alone: self.told.control && !self.told.alt,
            units: Vec::new(),
            dead: None,
        }));
    }

    fn release(
        &mut self,
        stroke: Keystroke,
        physical: KeyCode,
        state: KeyState,
        layout: &Layout,
        out: &mut Vec<(Stamp, Input)>,
    ) {
        let vk = stroke.vk();
        let at = Stamp::Message(stroke.time);
        if let Some(index) = self.system.iter().position(|key| *key == physical) {
            self.system.swap_remove(index);
            return;
        }
        let level = Level::of(state);
        let logical = named_key(vk, physical, level, layout)
            .map_or_else(|| produced_key(layout.produced(vk, level)), Key::Named);
        let release =
            |physical, logical| (at, Input::Key(key_event(physical, logical, None, false)));
        if let Some(index) = self.held.iter().position(|key| *key == physical) {
            self.held.remove(index);
            if is_shift(vk) {
                // Windows tells one release of both Shift keys held: the first let go is told
                // here, where Windows finds it up too.
                let (other, down) = match physical {
                    KeyCode::ShiftLeft => (KeyCode::ShiftRight, state.shift[1]),
                    _ => (KeyCode::ShiftLeft, state.shift[0]),
                };
                if !down && let Some(index) = self.held.iter().position(|key| *key == other) {
                    self.held.remove(index);
                    out.push(release(other, Key::Named(NamedKey::Shift)));
                }
            }
            out.push(release(physical, logical));
        } else if matches!(
            physical,
            KeyCode::PrintScreen | KeyCode::Lang1 | KeyCode::Lang2
        ) {
            // A key that Windows tells by its release alone.
            out.push((
                at,
                Input::Key(key_event(physical, logical.clone(), None, true)),
            ));
            out.push(release(physical, logical));
        } else if !is_modifier(vk) {
            // A key whose press went elsewhere, to Win32's modal loop or before the focus came:
            // its release alone, as on Linux. A modifier's is not told: the modifiers tell it.
            out.push(release(physical, logical));
        }
    }

    fn character(&mut self, stroke: Keystroke) {
        if !self.focused {
            return;
        }
        let unit = stroke.wparam as u16;
        let dead = matches!(stroke.message, WM_DEADCHAR | WM_SYSDEADCHAR);
        match &mut self.waiting {
            Some(Waiting::Press(press)) if dead => press.dead = Some(unit),
            Some(Waiting::Press(press)) => press.units.push(unit),
            Some(Waiting::System) => {}
            Some(Waiting::Text { units, .. }) => {
                if !dead {
                    units.push(unit);
                }
            }
            // A dead key's character after no press: Windows keeps the dead key, and the press
            // that ends it reads its characters.
            None if dead => {}
            None => {
                self.waiting = Some(Waiting::Text {
                    time: stroke.time,
                    units: vec![unit],
                });
            }
        }
    }

    /// Tells what waited for its characters.
    fn finish(&mut self, layout: &Layout, out: &mut Vec<(Stamp, Input)>) {
        match self.waiting.take() {
            None | Some(Waiting::System) => {}
            Some(Waiting::Text { time, units }) => {
                if let Some(text) = self.decoded(&units) {
                    let at = Stamp::Message(time);
                    let unidentified = |text, pressed| {
                        Input::Key(key_event(
                            KeyCode::Unidentified,
                            Key::Unidentified,
                            text,
                            pressed,
                        ))
                    };
                    out.push((at, unidentified(Some(text), true)));
                    out.push((at, unidentified(None, false)));
                }
            }
            Some(Waiting::Press(press)) => self.finish_press(press, layout, out),
        }
    }

    fn finish_press(&mut self, press: Press, layout: &Layout, out: &mut Vec<(Stamp, Input)>) {
        let text = self.decoded(&press.units).filter(|text| printable(text));
        let produced = layout.produced(press.vk, press.level);
        let (logical, text) = if let Some(dead) = press.dead {
            (Key::Dead(char::from_u32(u32::from(dead))), None)
        } else if let Some(named) = named_key(press.vk, press.physical, press.level, layout) {
            // Space's own characters: a dead key's after one, which Windows types alone.
            let space = || Some(text.clone().unwrap_or_else(|| " ".to_owned()));
            (Key::Named(named), crate::named_text(named, space))
        } else if press.control_alone {
            // Control turns the characters into control codes.
            (produced_key(produced), produced_text(produced))
        } else {
            match text {
                // What the key typed, a dead key's composition included.
                Some(text) if text.chars().count() == 1 => {
                    (Key::Character(text.clone()), Some(text))
                }
                // A dead key and a character that it does not combine with, or none.
                text => (produced_key(produced), text),
            }
        };
        let at = Stamp::Message(press.time);
        for repeat in std::iter::once(press.repeat).chain((1..press.count).map(|_| true)) {
            let mut event = key_event(press.physical, logical.clone(), text.clone(), true);
            event.repeat = repeat;
            out.push((at, Input::Key(event)));
        }
    }

    /// The text of the UTF-16 units `units`, after a high surrogate that waited; a high surrogate
    /// at their end waits for the next.
    fn decoded(&mut self, units: &[u16]) -> Option<String> {
        let mut all: Vec<u16> = self
            .high
            .take()
            .into_iter()
            .chain(units.iter().copied())
            .collect();
        if all
            .last()
            .is_some_and(|unit| (0xD800..0xDC00).contains(unit))
        {
            self.high = all.pop();
        }
        let text: String = char::decode_utf16(all).filter_map(Result::ok).collect();
        (!text.is_empty()).then_some(text)
    }

    /// The modifiers of Windows' state `state`: AltGr's Control and its right Alt neither Control
    /// nor Alt.
    fn modifiers(&self, state: KeyState, layout: &Layout) -> Modifiers {
        let [left_control, right_control] = state.control;
        let [left_alt, right_alt] = state.alt;
        let mut modifiers = Modifiers::default();
        modifiers.shift = state.shift[0] || state.shift[1];
        modifiers.control = right_control || (left_control && !self.altgr_control);
        modifiers.alt = left_alt || (right_alt && !layout.has_altgr());
        modifiers.super_key = state.win[0] || state.win[1];
        modifiers
    }

    fn tell_modifiers(
        &mut self,
        state: KeyState,
        layout: &Layout,
        at: Stamp,
        out: &mut Vec<(Stamp, Input)>,
    ) {
        let modifiers = self.modifiers(state, layout);
        if modifiers != self.told {
            self.told = modifiers;
            out.push((at, Input::Modifiers(modifiers)));
        }
    }

    /// The window took the keyboard's focus, or lost it: told, then the modifiers held in Windows'
    /// state `state`, or released. As it goes, what the layer held is forgotten.
    pub(crate) fn focus(
        &mut self,
        focused: bool,
        state: KeyState,
        layout: &Layout,
        out: &mut Vec<(Stamp, Input)>,
    ) {
        if focused == self.focused {
            return;
        }
        if focused {
            self.focused = true;
            out.push((Stamp::Received, Input::Focus(true)));
            self.tell_modifiers(state, layout, Stamp::Received, out);
            return;
        }
        // A press that came while focused, whose characters will not be told.
        self.finish(layout, out);
        out.push((Stamp::Received, Input::Focus(false)));
        if self.told != Modifiers::default() {
            out.push((Stamp::Received, Input::Modifiers(Modifiers::default())));
        }
        *self = Self::default();
    }

    /// Win32's modal loop of a move, a resize or a menu ended, which took the keys meanwhile: the
    /// keys held are forgotten, the modifiers of Windows' state `state` told.
    pub(crate) fn modal_ended(
        &mut self,
        state: KeyState,
        layout: &Layout,
        out: &mut Vec<(Stamp, Input)>,
    ) {
        self.finish(layout, out);
        self.held.clear();
        self.altgr_control &= state.control[0];
        if self.focused {
            self.tell_modifiers(state, layout, Stamp::Received, out);
        }
    }

    /// A turn of the host: a Shift or Windows key that the layer holds and that Windows' state
    /// `state` finds up is told released, its release lost after a hotkey, or a Shift's merged
    /// with the other Shift's.
    pub(crate) fn turn(&mut self, state: KeyState, layout: &Layout, out: &mut Vec<(Stamp, Input)>) {
        let found: Vec<(KeyCode, NamedKey)> = [
            (KeyCode::ShiftLeft, NamedKey::Shift, state.shift[0]),
            (KeyCode::ShiftRight, NamedKey::Shift, state.shift[1]),
            (KeyCode::SuperLeft, NamedKey::Super, state.win[0]),
            (KeyCode::SuperRight, NamedKey::Super, state.win[1]),
        ]
        .into_iter()
        .filter(|(key, _, down)| !down && self.held.contains(key))
        .map(|(key, named, _)| (key, named))
        .collect();
        if found.is_empty() {
            return;
        }
        self.held
            .retain(|key| found.iter().all(|(up, _)| up != key));
        self.tell_modifiers(state, layout, Stamp::Received, out);
        for (key, named) in found {
            out.push((
                Stamp::Received,
                Input::Key(key_event(key, Key::Named(named), None, false)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The virtual keys of the letters, which Win32 names by them, and of the key right of P on a
    // French keyboard, `^`, dead.
    const VK_A: u32 = 0x41;
    const VK_E: u32 = 0x45;
    const VK_Q: u32 = 0x51;
    const VK_OEM_6: u32 = 0xDD;
    const VK_NUMPAD1: u32 = 0x61;
    const VK_HANGUL: u32 = 0x15;
    const VK_HANJA: u32 = 0x19;

    // Scan codes, `0xE0` in the high byte for an extended key.
    const SCAN_ESCAPE: u32 = 0x01;
    const SCAN_BACKSPACE: u32 = 0x0E;
    const SCAN_TAB: u32 = 0x0F;
    const SCAN_Q: u32 = 0x10;
    const SCAN_E: u32 = 0x12;
    const SCAN_BRACKET_LEFT: u32 = 0x1A;
    const SCAN_ENTER: u32 = 0x1C;
    const SCAN_CONTROL: u32 = 0x1D;
    const SCAN_A: u32 = 0x1E;
    const SCAN_SHIFT_LEFT: u32 = 0x2A;
    const SCAN_SHIFT_RIGHT: u32 = 0x36;
    const SCAN_ALT: u32 = 0x38;
    const SCAN_SPACE: u32 = 0x39;
    const SCAN_CAPS_LOCK: u32 = 0x3A;
    const SCAN_F4: u32 = 0x3E;
    const SCAN_NUMPAD1: u32 = 0x4F;
    const SCAN_CONTROL_RIGHT: u32 = 0xE01D;
    const SCAN_PRINT_SCREEN: u32 = 0xE037;
    const SCAN_ALT_RIGHT: u32 = 0xE038;
    const SCAN_ARROW_LEFT: u32 = 0xE04B;
    const SCAN_DELETE: u32 = 0xE053;
    const SCAN_SUPER_LEFT: u32 = 0xE05B;

    fn text(text: &str) -> Option<Produced> {
        Some(Produced::Text(text.to_owned()))
    }

    /// `letter` as Shift and Caps Lock make it.
    fn letter(letter: char, level: Level) -> Option<Produced> {
        if level.shift == level.caps_lock {
            text(&letter.to_string())
        } else {
            text(&letter.to_uppercase().to_string())
        }
    }

    /// What the named keys give, as `ToUnicodeEx` gives it on every layout.
    fn named_characters(vk: u32) -> Option<Produced> {
        match vk {
            VK_SPACE => text(" "),
            VK_RETURN => text("\r"),
            VK_BACK => text("\u{8}"),
            VK_TAB => text("\t"),
            VK_ESCAPE => text("\u{1b}"),
            VK_NUMPAD1 => text("1"),
            _ => None,
        }
    }

    /// The United States' layout of the keys that the tests press: nothing with AltGr.
    fn english() -> Layout {
        Layout::new(|vk, level| match (u32::from(vk), level.altgr) {
            (_, true) => None,
            (VK_A, _) => letter('a', level),
            (VK_E, _) => letter('e', level),
            (VK_Q, _) => letter('q', level),
            (vk, _) => named_characters(vk),
        })
    }

    /// France's: `^` and `¨` dead right of P, `€` with AltGr and E.
    fn french() -> Layout {
        Layout::new(|vk, level| match (u32::from(vk), level.altgr) {
            (VK_E, true) => text("€"),
            (VK_OEM_6, false) => Some(Produced::Dead(if level.shift { '¨' } else { '^' })),
            (_, true) => None,
            (VK_A, _) => letter('a', level),
            (VK_E, _) => letter('e', level),
            (VK_Q, _) => letter('q', level),
            (vk, _) => named_characters(vk),
        })
    }

    /// Germany's: `@` with AltGr and Q, `€` with AltGr and E.
    fn german() -> Layout {
        Layout::new(|vk, level| match (u32::from(vk), level.altgr) {
            (VK_Q, true) => text("@"),
            (VK_E, true) => text("€"),
            (_, true) => None,
            (VK_A, _) => letter('a', level),
            (VK_E, _) => letter('e', level),
            (VK_Q, _) => letter('q', level),
            (vk, _) => named_characters(vk),
        })
    }

    /// A key's message `message`: the virtual key `vk` at the scan code `scan`, with `flags` more;
    /// a release's flags as Windows sets them. Its time is the test's to give, or the next.
    fn stroke(message: u32, vk: u32, scan: u32, flags: u32) -> Keystroke {
        let extended = if scan >> 8 == 0xE0 { KF_EXTENDED } else { 0 };
        let released = if matches!(message, WM_KEYUP | WM_SYSKEYUP) {
            KF_REPEAT | 1 << 31
        } else {
            0
        };
        Keystroke {
            message,
            wparam: vk,
            lparam: 1 | (scan & 0xFF) << 16 | extended | released | flags,
            time: 0,
        }
    }

    fn down(vk: u32, scan: u32) -> Keystroke {
        stroke(WM_KEYDOWN, vk, scan, 0)
    }

    fn up(vk: u32, scan: u32) -> Keystroke {
        stroke(WM_KEYUP, vk, scan, 0)
    }

    /// A press with Alt held, without Control.
    fn sys_down(vk: u32, scan: u32) -> Keystroke {
        stroke(WM_SYSKEYDOWN, vk, scan, KF_ALTDOWN)
    }

    fn sys_up(vk: u32, scan: u32) -> Keystroke {
        stroke(WM_SYSKEYUP, vk, scan, KF_ALTDOWN)
    }

    /// The press `stroke` as Windows repeats it, the key down before, `count` presses merged.
    fn repeated(stroke: Keystroke, count: u32) -> Keystroke {
        Keystroke {
            lparam: stroke.lparam & !0xFFFF | KF_REPEAT | count,
            ..stroke
        }
    }

    fn at(stroke: Keystroke, time: u32) -> Keystroke {
        Keystroke { time, ..stroke }
    }

    fn unit(message: u32, unit: u16) -> Keystroke {
        Keystroke {
            message,
            wparam: u32::from(unit),
            lparam: 1,
            time: 0,
        }
    }

    fn typed(character: char) -> Keystroke {
        unit(WM_CHAR, character as u16)
    }

    fn dead(character: char) -> Keystroke {
        unit(WM_DEADCHAR, character as u16)
    }

    /// The scan codes that Windows reads from the virtual keys that the tests send without one.
    fn scan_of(vk: u32) -> u32 {
        match vk {
            VK_MEDIA_PLAY_PAUSE => 0xE022,
            VK_PAUSE => 0xE11D,
            _ => 0,
        }
    }

    /// Windows as the tests play it, and a window's keyboard: the messages given in turn, each
    /// with the next as the window's queue holds it, Windows' state of the keys following the key
    /// messages, a message's time the one that the test gives, else 10 ms after the last.
    struct Windows {
        keys: Keys,
        layout: Layout,
        state: KeyState,
        clock: u32,
    }

    impl Windows {
        /// A focused window, typed into with `layout`.
        fn new(layout: Layout) -> Self {
            let mut windows = Self::unfocused(layout);
            assert_eq!(windows.focus(true), [Input::Focus(true)]);
            windows
        }

        fn unfocused(layout: Layout) -> Self {
            Self {
                keys: Keys::default(),
                layout,
                state: KeyState::default(),
                clock: 1000,
            }
        }

        /// What the window tells of `messages`.
        fn send(&mut self, messages: &[Keystroke]) -> Vec<Input> {
            untimed(self.timed(messages))
        }

        /// What the window tells of `messages`, with when.
        fn timed(&mut self, messages: &[Keystroke]) -> Vec<(Stamp, Input)> {
            let messages: Vec<Keystroke> = messages
                .iter()
                .map(|stroke| {
                    self.clock = if stroke.time == 0 {
                        self.clock + 10
                    } else {
                        stroke.time
                    };
                    at(*stroke, self.clock)
                })
                .collect();
            let mut out = Vec::new();
            for (index, stroke) in messages.iter().enumerate() {
                self.follow(*stroke);
                self.keys.message(
                    *stroke,
                    messages.get(index + 1).copied(),
                    self.state,
                    &self.layout,
                    scan_of,
                    &mut out,
                );
            }
            out
        }

        /// Windows' state of the keys after the key message `stroke`.
        fn follow(&mut self, stroke: Keystroke) {
            if !stroke.is_key() {
                return;
            }
            let pressed = stroke.is_press();
            let right =
                usize::from(stroke.extended() || (stroke.lparam >> 16) & 0xFF == SCAN_SHIFT_RIGHT);
            match stroke.vk() {
                VK_SHIFT => self.state.shift[right] = pressed,
                VK_CONTROL => self.state.control[right] = pressed,
                VK_MENU => self.state.alt[right] = pressed,
                VK_LWIN => self.state.win[0] = pressed,
                VK_RWIN => self.state.win[1] = pressed,
                VK_CAPITAL if pressed && stroke.lparam & KF_REPEAT == 0 => {
                    self.state.caps_lock = !self.state.caps_lock;
                }
                _ => {}
            }
        }

        fn focus(&mut self, focused: bool) -> Vec<Input> {
            let mut out = Vec::new();
            self.keys.focus(focused, self.state, &self.layout, &mut out);
            assert!(
                out.iter()
                    .filter(|(_, input)| matches!(input, Input::Focus(_) | Input::Modifiers(_)))
                    .all(|(stamp, _)| *stamp == Stamp::Received),
                "the focus and its modifiers are told as received"
            );
            untimed(out)
        }

        fn turn(&mut self) -> Vec<(Stamp, Input)> {
            let mut out = Vec::new();
            self.keys.turn(self.state, &self.layout, &mut out);
            out
        }

        fn modal_ended(&mut self) -> Vec<Input> {
            let mut out = Vec::new();
            self.keys.modal_ended(self.state, &self.layout, &mut out);
            untimed(out)
        }
    }

    fn untimed(told: Vec<(Stamp, Input)>) -> Vec<Input> {
        told.into_iter().map(|(_, input)| input).collect()
    }

    fn character(text: &str) -> Key {
        Key::Character(text.to_owned())
    }

    fn named(named: NamedKey) -> Key {
        Key::Named(named)
    }

    fn event(physical: KeyCode, logical: Key, text: Option<&str>, pressed: bool) -> KeyEvent {
        key_event(physical, logical, text.map(str::to_owned), pressed)
    }

    fn press(physical: KeyCode, logical: Key, text: Option<&str>) -> Input {
        Input::Key(event(physical, logical, text, true))
    }

    fn repeat(physical: KeyCode, logical: Key, text: Option<&str>) -> Input {
        let mut event = event(physical, logical, text, true);
        event.repeat = true;
        Input::Key(event)
    }

    fn release(physical: KeyCode, logical: Key) -> Input {
        Input::Key(event(physical, logical, None, false))
    }

    /// The modifiers held: Shift, Control, Alt and the system's key, in that order.
    fn modifiers([shift, control, alt, super_key]: [bool; 4]) -> Input {
        let mut modifiers = Modifiers::default();
        modifiers.shift = shift;
        modifiers.control = control;
        modifiers.alt = alt;
        modifiers.super_key = super_key;
        Input::Modifiers(modifiers)
    }

    const NONE: [bool; 4] = [false; 4];
    const SHIFT: [bool; 4] = [true, false, false, false];
    const CONTROL: [bool; 4] = [false, true, false, false];
    const ALT: [bool; 4] = [false, false, true, false];

    #[test]
    fn a_character_key_gives_its_character_at_its_time_and_its_release_no_text() {
        let mut windows = Windows::new(english());
        assert_eq!(
            windows.timed(&[
                at(down(VK_A, SCAN_A), 5000),
                typed('a'),
                at(up(VK_A, SCAN_A), 5100),
            ]),
            [
                (
                    Stamp::Message(5000),
                    press(KeyCode::KeyA, character("a"), Some("a"))
                ),
                (Stamp::Message(5100), release(KeyCode::KeyA, character("a"))),
            ]
        );
    }

    #[test]
    fn the_layout_gives_the_logical_key_and_the_place_its_physical_one() {
        let mut windows = Windows::new(french());
        // On a French keyboard, the key at the place of Q types `a`, and the one at A's `q`.
        assert_eq!(
            windows.send(&[
                down(VK_A, SCAN_Q),
                typed('a'),
                down(VK_Q, SCAN_A),
                typed('q')
            ]),
            [
                press(KeyCode::KeyQ, character("a"), Some("a")),
                press(KeyCode::KeyA, character("q"), Some("q")),
            ]
        );
    }

    #[test]
    fn a_dead_key_composes_with_the_next_or_gives_both_characters() {
        let mut windows = Windows::new(french());
        let circumflex = [
            down(VK_OEM_6, SCAN_BRACKET_LEFT),
            dead('^'),
            up(VK_OEM_6, SCAN_BRACKET_LEFT),
        ];
        let told_circumflex = [
            press(KeyCode::BracketLeft, Key::Dead(Some('^')), None),
            release(KeyCode::BracketLeft, Key::Dead(Some('^'))),
        ];
        // They combine: the press is the composed character, the release the plain one.
        assert_eq!(windows.send(&circumflex), told_circumflex);
        assert_eq!(
            windows.send(&[down(VK_E, SCAN_E), typed('ê'), up(VK_E, SCAN_E)]),
            [
                press(KeyCode::KeyE, character("ê"), Some("ê")),
                release(KeyCode::KeyE, character("e")),
            ]
        );
        // They do not: Windows types both, the key is the plain character.
        assert_eq!(windows.send(&circumflex), told_circumflex);
        assert_eq!(
            windows.send(&[down(VK_Q, SCAN_A), typed('^'), typed('q'), up(VK_Q, SCAN_A)]),
            [
                press(KeyCode::KeyA, character("q"), Some("^q")),
                release(KeyCode::KeyA, character("q")),
            ]
        );
    }

    #[test]
    fn after_a_dead_key_space_gives_its_character_and_a_named_key_its_own_text() {
        let mut windows = Windows::new(french());
        let circumflex = [down(VK_OEM_6, SCAN_BRACKET_LEFT), dead('^')];
        windows.send(&circumflex);
        assert_eq!(
            windows.send(&[down(VK_SPACE, SCAN_SPACE), typed('^')]),
            [press(KeyCode::Space, named(NamedKey::Space), Some("^"))]
        );
        assert_eq!(
            windows.send(&[down(VK_SPACE, SCAN_SPACE), typed(' ')]),
            [press(KeyCode::Space, named(NamedKey::Space), Some(" "))]
        );
        // Enter after it: Windows gives both characters, the key its own.
        windows.send(&circumflex);
        assert_eq!(
            windows.send(&[down(VK_RETURN, SCAN_ENTER), typed('^'), typed('\r')]),
            [press(KeyCode::Enter, named(NamedKey::Enter), Some("\r"))]
        );
        // A key that types nothing leaves the dead key to the next that types.
        windows.send(&circumflex);
        assert_eq!(
            windows.send(&[down(VK_LEFT, SCAN_ARROW_LEFT), up(VK_LEFT, SCAN_ARROW_LEFT)]),
            [
                press(KeyCode::ArrowLeft, named(NamedKey::ArrowLeft), None),
                release(KeyCode::ArrowLeft, named(NamedKey::ArrowLeft)),
            ]
        );
        assert_eq!(
            windows.send(&[down(VK_SPACE, SCAN_SPACE), typed('^')]),
            [press(KeyCode::Space, named(NamedKey::Space), Some("^"))]
        );
    }

    #[test]
    fn a_dead_key_typed_before_the_focus_moved_gives_its_character_after_it() {
        // `^` typed in one window, then the focus moved to another of the program's windows, and
        // Space there: what Windows types, `^` where it kept the dead key.
        let mut windows = Windows::new(french());
        windows.focus(true);
        windows.send(&[down(VK_OEM_6, SCAN_BRACKET_LEFT), dead('^')]);
        windows.send(&[up(VK_OEM_6, SCAN_BRACKET_LEFT)]);
        windows.focus(false);
        windows.focus(true);
        assert_eq!(
            windows.send(&[down(VK_SPACE, SCAN_SPACE), typed('^')]),
            [press(KeyCode::Space, named(NamedKey::Space), Some("^"))]
        );
    }

    #[test]
    fn named_keys_give_the_same_text_as_on_every_platform() {
        let mut windows = Windows::new(english());
        assert_eq!(
            windows.send(&[
                down(VK_RETURN, SCAN_ENTER),
                typed('\r'),
                down(VK_BACK, SCAN_BACKSPACE),
                typed('\u{8}'),
                down(VK_ESCAPE, SCAN_ESCAPE),
                typed('\u{1b}'),
                down(VK_DELETE, SCAN_DELETE),
                down(VK_SHIFT, SCAN_SHIFT_LEFT),
                down(VK_TAB, SCAN_TAB),
                typed('\t'),
            ]),
            [
                press(KeyCode::Enter, named(NamedKey::Enter), Some("\r")),
                press(
                    KeyCode::Backspace,
                    named(NamedKey::Backspace),
                    Some("\u{8}")
                ),
                press(KeyCode::Escape, named(NamedKey::Escape), Some("\u{1b}")),
                press(KeyCode::Delete, named(NamedKey::Delete), None),
                modifiers(SHIFT),
                press(KeyCode::ShiftLeft, named(NamedKey::Shift), None),
                press(KeyCode::Tab, named(NamedKey::Tab), Some("\t")),
            ]
        );
        // With Control, Windows gives other control codes: the keys keep their own.
        windows.send(&[
            up(VK_SHIFT, SCAN_SHIFT_LEFT),
            down(VK_CONTROL, SCAN_CONTROL),
        ]);
        assert_eq!(
            windows.send(&[
                down(VK_RETURN, SCAN_ENTER),
                typed('\n'),
                down(VK_BACK, SCAN_BACKSPACE),
                typed('\u{7f}'),
            ]),
            [
                press(KeyCode::Enter, named(NamedKey::Enter), Some("\r")),
                press(
                    KeyCode::Backspace,
                    named(NamedKey::Backspace),
                    Some("\u{8}")
                ),
            ]
        );
    }

    #[test]
    fn control_without_alt_gives_the_tables_character_and_with_alt_windows_text() {
        let mut windows = Windows::new(german());
        assert_eq!(
            windows.send(&[
                down(VK_CONTROL, SCAN_CONTROL),
                down(VK_A, SCAN_A),
                typed('\u{1}')
            ]),
            [
                modifiers(CONTROL),
                press(KeyCode::ControlLeft, named(NamedKey::Control), None),
                press(KeyCode::KeyA, character("a"), Some("a")),
            ]
        );
        assert_eq!(
            windows.send(&[
                down(VK_SHIFT, SCAN_SHIFT_LEFT),
                down(VK_A, SCAN_A),
                typed('\u{1}')
            ])[2..],
            [press(KeyCode::KeyA, character("A"), Some("A"))]
        );
        // Control and Alt, both held, type as AltGr does on Windows.
        windows.send(&[up(VK_SHIFT, SCAN_SHIFT_LEFT)]);
        assert_eq!(
            windows.send(&[down(VK_MENU, SCAN_ALT), down(VK_Q, SCAN_Q), typed('@')]),
            [
                modifiers([false, true, true, false]),
                press(KeyCode::AltLeft, named(NamedKey::Alt), None),
                press(KeyCode::KeyQ, character("@"), Some("@")),
            ]
        );
    }

    #[test]
    fn altgr_is_neither_control_nor_alt_and_its_control_goes_untold_at_the_same_time() {
        let mut windows = Windows::new(german());
        // The left Control that Windows sends with AltGr, at the same time: neither told nor held.
        assert_eq!(
            windows.send(&[
                at(down(VK_CONTROL, SCAN_CONTROL), 2000),
                at(down(VK_MENU, SCAN_ALT_RIGHT), 2000),
                down(VK_Q, SCAN_Q),
                typed('@'),
                up(VK_Q, SCAN_Q),
                at(up(VK_CONTROL, SCAN_CONTROL), 2100),
                at(sys_up(VK_MENU, SCAN_ALT_RIGHT), 2100),
            ]),
            [
                press(KeyCode::AltRight, named(NamedKey::AltGraph), None),
                press(KeyCode::KeyQ, character("@"), Some("@")),
                release(KeyCode::KeyQ, character("@")),
                release(KeyCode::AltRight, named(NamedKey::AltGraph)),
            ]
        );
        // A left Control of the person's own, at another time: told, and held with AltGr.
        assert_eq!(
            windows.send(&[
                at(down(VK_CONTROL, SCAN_CONTROL), 3000),
                at(down(VK_MENU, SCAN_ALT_RIGHT), 3005),
                at(up(VK_MENU, SCAN_ALT_RIGHT), 3100),
                at(up(VK_CONTROL, SCAN_CONTROL), 3200),
            ]),
            [
                modifiers(CONTROL),
                press(KeyCode::ControlLeft, named(NamedKey::Control), None),
                press(KeyCode::AltRight, named(NamedKey::AltGraph), None),
                release(KeyCode::AltRight, named(NamedKey::AltGraph)),
                modifiers(NONE),
                release(KeyCode::ControlLeft, named(NamedKey::Control)),
            ]
        );
        // The right Control and AltGr: Control.
        assert_eq!(
            windows.send(&[
                down(VK_CONTROL, SCAN_CONTROL_RIGHT),
                at(down(VK_CONTROL, SCAN_CONTROL), 4000),
                at(down(VK_MENU, SCAN_ALT_RIGHT), 4000),
            ]),
            [
                modifiers(CONTROL),
                press(KeyCode::ControlRight, named(NamedKey::Control), None),
                press(KeyCode::AltRight, named(NamedKey::AltGraph), None),
            ]
        );
    }

    #[test]
    fn on_a_layout_without_altgr_the_right_alt_is_alt() {
        let mut windows = Windows::new(english());
        assert!(!english().has_altgr());
        assert_eq!(
            windows.send(&[
                sys_down(VK_MENU, SCAN_ALT_RIGHT),
                sys_up(VK_MENU, SCAN_ALT_RIGHT)
            ]),
            [
                modifiers(ALT),
                press(KeyCode::AltRight, named(NamedKey::Alt), None),
                modifiers(NONE),
                release(KeyCode::AltRight, named(NamedKey::Alt)),
            ]
        );
    }

    #[test]
    fn both_shift_keys_are_told_apart_and_their_one_release_releases_both() {
        let mut windows = Windows::new(english());
        // Windows marks the second Shift's press as a repeat: a press still.
        assert_eq!(
            windows.send(&[
                down(VK_SHIFT, SCAN_SHIFT_LEFT),
                repeated(down(VK_SHIFT, SCAN_SHIFT_LEFT), 1),
                repeated(down(VK_SHIFT, SCAN_SHIFT_RIGHT), 1),
                repeated(down(VK_SHIFT, SCAN_SHIFT_RIGHT), 1),
            ]),
            [
                modifiers(SHIFT),
                press(KeyCode::ShiftLeft, named(NamedKey::Shift), None),
                press(KeyCode::ShiftRight, named(NamedKey::Shift), None),
            ]
        );
        // The left let go, of which Windows tells nothing, then the right: one release.
        windows.state.shift[0] = false;
        assert_eq!(
            windows.send(&[up(VK_SHIFT, SCAN_SHIFT_RIGHT)]),
            [
                modifiers(NONE),
                release(KeyCode::ShiftLeft, named(NamedKey::Shift)),
                release(KeyCode::ShiftRight, named(NamedKey::Shift)),
            ]
        );
        // Where Windows tells each release, the other Shift still down stays held.
        windows.send(&[
            down(VK_SHIFT, SCAN_SHIFT_LEFT),
            repeated(down(VK_SHIFT, SCAN_SHIFT_RIGHT), 1),
        ]);
        assert_eq!(
            windows.send(&[up(VK_SHIFT, SCAN_SHIFT_LEFT)]),
            [release(KeyCode::ShiftLeft, named(NamedKey::Shift))]
        );
        assert_eq!(
            windows.send(&[up(VK_SHIFT, SCAN_SHIFT_RIGHT)]),
            [
                modifiers(NONE),
                release(KeyCode::ShiftRight, named(NamedKey::Shift)),
            ]
        );
    }

    #[test]
    fn a_repeat_comes_from_lparam_and_a_count_above_one_gives_as_many() {
        let mut windows = Windows::new(english());
        assert_eq!(
            windows.send(&[
                down(VK_A, SCAN_A),
                typed('a'),
                repeated(down(VK_A, SCAN_A), 1),
                typed('a'),
                repeated(down(VK_A, SCAN_A), 3),
                typed('a'),
            ]),
            [
                press(KeyCode::KeyA, character("a"), Some("a")),
                repeat(KeyCode::KeyA, character("a"), Some("a")),
                repeat(KeyCode::KeyA, character("a"), Some("a")),
                repeat(KeyCode::KeyA, character("a"), Some("a")),
                repeat(KeyCode::KeyA, character("a"), Some("a")),
            ]
        );
    }

    #[test]
    fn the_modifiers_and_the_lock_keys_repeat_nothing() {
        let mut windows = Windows::new(english());
        let held = |vk, scan| {
            [
                down(vk, scan),
                repeated(down(vk, scan), 1),
                repeated(down(vk, scan), 4),
            ]
        };
        assert_eq!(
            windows.send(&held(VK_SHIFT, SCAN_SHIFT_LEFT)),
            [
                modifiers(SHIFT),
                press(KeyCode::ShiftLeft, named(NamedKey::Shift), None),
            ]
        );
        assert_eq!(
            windows.send(&held(VK_CONTROL, SCAN_CONTROL))[1..],
            [press(KeyCode::ControlLeft, named(NamedKey::Control), None)]
        );
        assert_eq!(
            windows.send(&held(VK_LWIN, SCAN_SUPER_LEFT))[1..],
            [press(KeyCode::SuperLeft, named(NamedKey::Super), None)]
        );
        assert_eq!(
            windows.send(&held(VK_CAPITAL, SCAN_CAPS_LOCK)),
            [press(KeyCode::CapsLock, named(NamedKey::CapsLock), None)]
        );
        // Caps Lock locked types capitals.
        assert_eq!(
            windows
                .send(&[
                    up(VK_SHIFT, SCAN_SHIFT_LEFT),
                    up(VK_CONTROL, SCAN_CONTROL),
                    up(VK_LWIN, SCAN_SUPER_LEFT),
                    down(VK_A, SCAN_A),
                    typed('A')
                ])
                .last(),
            Some(&press(KeyCode::KeyA, character("A"), Some("A")))
        );
    }

    #[test]
    fn the_scan_codes_name_each_key_by_its_place_their_exceptions_included() {
        let place_of = |vk, scan, flags| place(stroke(WM_KEYDOWN, vk, scan, flags), scan_of);
        let cases = [
            // Bit 7 set, as an on-screen keyboard leaves it.
            (VK_A, 0x80 | SCAN_A, 0, KeyCode::KeyA),
            // None given: read from the virtual key, or unknown.
            (VK_MEDIA_PLAY_PAUSE, 0, 0, KeyCode::MediaPlayPause),
            (VK_PAUSE, 0, 0, KeyCode::Pause),
            (VK_A, 0, 0, KeyCode::Unidentified),
            // Pause shares Num Lock's code, without the extended flag; with Control it is Break.
            (VK_PAUSE, 0x45, 0, KeyCode::Pause),
            (VK_NUMLOCK, 0xE045, 0, KeyCode::NumLock),
            (VK_CANCEL, 0xE046, 0, KeyCode::Pause),
            // Print Screen, and with Alt, SysRq.
            (VK_SNAPSHOT, SCAN_PRINT_SCREEN, 0, KeyCode::PrintScreen),
            (VK_SNAPSHOT, 0x54, 0, KeyCode::PrintScreen),
            // The right Shift that an input method marks extended.
            (VK_SHIFT, 0xE036, 0, KeyCode::ShiftRight),
            // Korea's Hangul and Hanja keys, their bit 7 set.
            (VK_HANGUL, 0xF2, 0, KeyCode::Lang1),
            (VK_HANJA, 0xF1, 0, KeyCode::Lang2),
            // A character that a program sends, whatever its scan code.
            (VK_PACKET, SCAN_A, 0, KeyCode::Unidentified),
            (VK_PACKET, 0, 0, KeyCode::Unidentified),
        ];
        for (vk, scan, flags, key) in cases {
            assert_eq!(place_of(vk, scan, flags), key, "{vk:#x} at {scan:#x}");
        }
        // The virtual keys that Control gives Num Lock and Pause: their own names still.
        let layout = english();
        assert_eq!(
            named_key(VK_PAUSE, KeyCode::NumLock, Level::default(), &layout),
            Some(NamedKey::NumLock)
        );
        assert_eq!(
            named_key(VK_CANCEL, KeyCode::Pause, Level::default(), &layout),
            Some(NamedKey::Pause)
        );
    }

    #[test]
    fn print_screen_and_the_language_keys_released_alone_are_told_pressed_then_released() {
        let mut windows = Windows::new(english());
        let alone = |logical: Key, physical| {
            vec![
                (Stamp::Message(7000), press(physical, logical.clone(), None)),
                (Stamp::Message(7000), release(physical, logical)),
            ]
        };
        assert_eq!(
            windows.timed(&[at(up(VK_SNAPSHOT, SCAN_PRINT_SCREEN), 7000)]),
            alone(named(NamedKey::PrintScreen), KeyCode::PrintScreen)
        );
        assert_eq!(
            windows.timed(&[at(up(VK_HANGUL, 0xF2), 7000)]),
            alone(Key::Unidentified, KeyCode::Lang1)
        );
        // Another key's, whose press went elsewhere: its release alone, as on Linux.
        assert_eq!(
            windows.send(&[up(VK_RETURN, SCAN_ENTER)]),
            [release(KeyCode::Enter, named(NamedKey::Enter))]
        );
        // A modifier's, whose press another took: its state alone is told.
        windows.state.alt[0] = true;
        windows.send(&[down(VK_A, SCAN_A), typed('a'), up(VK_A, SCAN_A)]);
        windows.state.alt[0] = false;
        let told = windows.send(&[sys_up(VK_MENU, SCAN_ALT)]);
        assert_eq!(told, [modifiers(NONE)]);
    }

    #[test]
    fn a_programs_characters_are_told_their_surrogates_joined() {
        let mut windows = Windows::new(english());
        let packet = |unit: u16| [down(VK_PACKET, 0), self::unit(WM_CHAR, unit)];
        assert_eq!(
            windows.send(&[packet('é' as u16).as_slice(), &[up(VK_PACKET, 0)]].concat()),
            [
                press(KeyCode::Unidentified, character("é"), Some("é")),
                release(KeyCode::Unidentified, Key::Unidentified),
            ]
        );
        // A character beyond the first plane, sent as two surrogates, both pressed before either
        // is released.
        assert_eq!(
            windows.send(
                &[
                    packet(0xD83D).as_slice(),
                    &packet(0xDE00),
                    &[up(VK_PACKET, 0), up(VK_PACKET, 0)]
                ]
                .concat()
            ),
            [
                press(KeyCode::Unidentified, Key::Unidentified, None),
                press(KeyCode::Unidentified, character("😀"), Some("😀")),
                release(KeyCode::Unidentified, Key::Unidentified),
                release(KeyCode::Unidentified, Key::Unidentified),
            ]
        );
    }

    #[test]
    fn text_that_follows_no_press_is_told_as_an_unidentified_keys() {
        let mut windows = Windows::new(english());
        // Alt and the numeric pad's digits: the character comes as Alt goes up.
        let told = windows.timed(&[
            sys_down(VK_MENU, SCAN_ALT),
            sys_down(VK_NUMPAD1, SCAN_NUMPAD1),
            sys_up(VK_NUMPAD1, SCAN_NUMPAD1),
            at(up(VK_MENU, SCAN_ALT), 8000),
            at(typed('é'), 8000),
        ]);
        assert_eq!(
            untimed(told.clone()),
            [
                modifiers(ALT),
                press(KeyCode::AltLeft, named(NamedKey::Alt), None),
                press(KeyCode::Numpad1, character("1"), None),
                release(KeyCode::Numpad1, character("1")),
                modifiers(NONE),
                release(KeyCode::AltLeft, named(NamedKey::Alt)),
                press(KeyCode::Unidentified, Key::Unidentified, Some("é")),
                release(KeyCode::Unidentified, Key::Unidentified),
            ]
        );
        assert!(
            told[6..]
                .iter()
                .all(|(stamp, _)| *stamp == Stamp::Message(8000))
        );
        // An input method's characters, in a row: one press.
        assert_eq!(
            windows.send(&[typed('日'), typed('本')]),
            [
                press(KeyCode::Unidentified, Key::Unidentified, Some("日本")),
                release(KeyCode::Unidentified, Key::Unidentified),
            ]
        );
    }

    #[test]
    fn the_key_that_completes_alt_space_or_alt_f4_is_not_told() {
        let mut windows = Windows::new(english());
        assert_eq!(
            windows.send(&[
                sys_down(VK_MENU, SCAN_ALT),
                sys_down(VK_SPACE, SCAN_SPACE),
                unit(WM_SYSCHAR, u16::from(b' ')),
                repeated(sys_down(VK_SPACE, SCAN_SPACE), 1),
                sys_up(VK_SPACE, SCAN_SPACE),
                sys_down(VK_F4, SCAN_F4),
                sys_up(VK_F4, SCAN_F4),
            ]),
            [
                modifiers(ALT),
                press(KeyCode::AltLeft, named(NamedKey::Alt), None)
            ]
        );
        // Alt, whose press Alt+F4 or Alt+Space completed, is let go untold: alone, it would open
        // uwui's bar of menus, where the program keeps its window.
        assert_eq!(
            windows.send(&[sys_up(VK_MENU, SCAN_ALT)]),
            [modifiers(NONE)]
        );
        // Space again, without Alt, is the person's.
        assert_eq!(
            windows.send(&[
                down(VK_SPACE, SCAN_SPACE),
                typed(' '),
                up(VK_SPACE, SCAN_SPACE)
            ]),
            [
                press(KeyCode::Space, named(NamedKey::Space), Some(" ")),
                release(KeyCode::Space, named(NamedKey::Space)),
            ]
        );
        // Windows' menu opens for Alt+Space alone.
        assert!(keeps_the_menu_closed(SC_KEYMENU, 0));
        assert!(keeps_the_menu_closed(SC_KEYMENU, u32::from(b'f')));
        assert!(!keeps_the_menu_closed(SC_KEYMENU, u32::from(b' ')));
        // Its low four bits are Windows' own.
        assert!(keeps_the_menu_closed(SC_KEYMENU | 2, 0));
        // SC_CLOSE, as Alt+F4 asks.
        assert!(!keeps_the_menu_closed(0xF060, 0));
    }

    #[test]
    fn the_focus_is_told_then_the_modifiers_held_and_released_as_it_goes() {
        let mut windows = Windows::unfocused(french());
        windows.state.shift[0] = true;
        // Nothing reaches a window without the focus.
        assert_eq!(
            windows.send(&[down(VK_A, SCAN_Q), typed('A'), typed('b')]),
            []
        );
        assert_eq!(windows.focus(true), [Input::Focus(true), modifiers(SHIFT)]);
        assert_eq!(windows.focus(true), []);
        // A dead key of the layer's own, and the press that waits for its characters, as the
        // focus goes.
        windows.send(&[down(VK_OEM_6, SCAN_BRACKET_LEFT), dead('¨')]);
        let mut out = Vec::new();
        windows.follow(down(VK_A, SCAN_Q));
        windows.keys.message(
            at(down(VK_A, SCAN_Q), 9000),
            Some(typed('A')),
            windows.state,
            &windows.layout,
            scan_of,
            &mut out,
        );
        assert_eq!(out, []);
        assert_eq!(
            windows.focus(false),
            [
                press(KeyCode::KeyQ, character("A"), None),
                Input::Focus(false),
                modifiers(NONE),
            ]
        );
        assert_eq!(windows.send(&[typed('A')]), []);
        assert_eq!(windows.focus(false), []);
        // Back: the dead key is forgotten; Windows' own, which the desktop shares, gives the
        // press its character.
        windows.state.shift[0] = false;
        assert_eq!(windows.focus(true), [Input::Focus(true)]);
        assert_eq!(
            windows.send(&[
                down(VK_SPACE, SCAN_SPACE),
                typed(' '),
                down(VK_E, SCAN_E),
                typed('ë')
            ]),
            [
                press(KeyCode::Space, named(NamedKey::Space), Some(" ")),
                press(KeyCode::KeyE, character("ë"), Some("ë")),
            ]
        );
    }

    #[test]
    fn the_modifiers_are_told_once_per_change_before_their_key() {
        let mut windows = Windows::new(english());
        let told = windows.timed(&[
            at(down(VK_SHIFT, SCAN_SHIFT_LEFT), 6000),
            down(VK_A, SCAN_A),
            typed('A'),
            up(VK_A, SCAN_A),
            at(up(VK_SHIFT, SCAN_SHIFT_LEFT), 6100),
        ]);
        assert_eq!(
            told,
            [
                (Stamp::Message(6000), modifiers(SHIFT)),
                (
                    Stamp::Message(6000),
                    press(KeyCode::ShiftLeft, named(NamedKey::Shift), None)
                ),
                (
                    Stamp::Message(6010),
                    press(KeyCode::KeyA, character("A"), Some("A"))
                ),
                (Stamp::Message(6030), release(KeyCode::KeyA, character("A"))),
                (Stamp::Message(6100), modifiers(NONE)),
                (
                    Stamp::Message(6100),
                    release(KeyCode::ShiftLeft, named(NamedKey::Shift))
                ),
            ]
        );
    }

    #[test]
    fn a_shift_or_windows_key_found_up_at_a_turn_is_released() {
        let mut windows = Windows::new(english());
        windows.send(&[down(VK_LWIN, SCAN_SUPER_LEFT), down(VK_A, SCAN_A)]);
        assert_eq!(windows.turn(), []);
        // A hotkey of the system's took the key's release.
        windows.state.win[0] = false;
        assert_eq!(
            windows.turn(),
            [
                (Stamp::Received, modifiers(NONE)),
                (
                    Stamp::Received,
                    release(KeyCode::SuperLeft, named(NamedKey::Super))
                ),
            ]
        );
        assert_eq!(windows.turn(), []);
        // The first of two Shift keys let go, which Windows tells nothing of.
        windows.send(&[
            down(VK_SHIFT, SCAN_SHIFT_LEFT),
            repeated(down(VK_SHIFT, SCAN_SHIFT_RIGHT), 1),
        ]);
        windows.state.shift[0] = false;
        assert_eq!(
            untimed(windows.turn()),
            [release(KeyCode::ShiftLeft, named(NamedKey::Shift))]
        );
        // A key held up at a turn is Windows' to tell.
        windows.state.shift[1] = false;
        assert_eq!(
            untimed(windows.turn()),
            [
                modifiers(NONE),
                release(KeyCode::ShiftRight, named(NamedKey::Shift))
            ]
        );
    }

    #[test]
    fn a_modal_loop_forgets_the_keys_held_and_tells_the_modifiers() {
        let mut windows = Windows::new(english());
        windows.send(&[sys_down(VK_MENU, SCAN_ALT), sys_down(VK_A, SCAN_A)]);
        // The loop took Alt's release.
        windows.state.alt[0] = false;
        assert_eq!(windows.modal_ended(), [modifiers(NONE)]);
        assert_eq!(windows.send(&[sys_up(VK_MENU, SCAN_ALT)]), []);
        // A, told pressed before the loop, is told released once.
        assert_eq!(
            windows.send(&[up(VK_A, SCAN_A)]),
            [release(KeyCode::KeyA, character("a"))]
        );
        // Escape, whose press closed the system's menu, presses nothing.
        windows.send(&[
            sys_down(VK_MENU, SCAN_ALT),
            sys_down(VK_SPACE, SCAN_SPACE),
            unit(WM_SYSCHAR, u16::from(b' ')),
        ]);
        windows.state.alt[0] = false;
        windows.modal_ended();
        assert_eq!(
            windows.send(&[up(VK_ESCAPE, SCAN_ESCAPE)]),
            [release(KeyCode::Escape, named(NamedKey::Escape))]
        );
    }

    #[test]
    fn the_second_side_of_a_modifier_is_told_though_windows_marks_it_a_repeat() {
        let mut windows = Windows::new(english());
        assert_eq!(
            windows.send(&[
                down(VK_CONTROL, SCAN_CONTROL),
                repeated(down(VK_CONTROL, SCAN_CONTROL_RIGHT), 1),
                repeated(down(VK_CONTROL, SCAN_CONTROL_RIGHT), 1),
            ])[1..],
            [
                press(KeyCode::ControlLeft, named(NamedKey::Control), None),
                press(KeyCode::ControlRight, named(NamedKey::Control), None),
            ]
        );
        assert_eq!(
            windows.send(&[
                up(VK_CONTROL, SCAN_CONTROL_RIGHT),
                up(VK_CONTROL, SCAN_CONTROL),
                sys_down(VK_MENU, SCAN_ALT),
                repeated(sys_down(VK_MENU, SCAN_ALT_RIGHT), 1),
            ]),
            [
                release(KeyCode::ControlRight, named(NamedKey::Control)),
                modifiers(NONE),
                release(KeyCode::ControlLeft, named(NamedKey::Control)),
                modifiers(ALT),
                press(KeyCode::AltLeft, named(NamedKey::Alt), None),
                press(KeyCode::AltRight, named(NamedKey::Alt), None),
            ]
        );
        // A modifier held as the focus came, repeated alone: nothing, as on Linux.
        let mut windows = Windows::unfocused(english());
        windows.state.control[0] = true;
        windows.focus(true);
        assert_eq!(
            windows.send(&[repeated(down(VK_CONTROL, SCAN_CONTROL), 1)]),
            []
        );
    }

    #[test]
    fn the_space_bar_is_a_character_key_where_its_level_types_another_character() {
        // A layout whose space bar types U+00A0 with Shift and `_` with AltGr.
        let layout = Layout::new(
            |vk, level| match (u32::from(vk), level.shift, level.altgr) {
                (VK_SPACE, _, true) => text("_"),
                (VK_SPACE, true, _) => text("\u{a0}"),
                (vk, _, _) => named_characters(vk),
            },
        );
        let mut windows = Windows::new(layout);
        assert_eq!(
            windows.send(&[
                at(down(VK_CONTROL, SCAN_CONTROL), 2000),
                at(down(VK_MENU, SCAN_ALT_RIGHT), 2000),
                down(VK_SPACE, SCAN_SPACE),
                typed('_'),
                up(VK_SPACE, SCAN_SPACE),
            ])[1..],
            [
                press(KeyCode::Space, character("_"), Some("_")),
                release(KeyCode::Space, character("_")),
            ]
        );
        windows.send(&[
            at(up(VK_CONTROL, SCAN_CONTROL), 3000),
            at(sys_up(VK_MENU, SCAN_ALT_RIGHT), 3000),
        ]);
        assert_eq!(
            windows.send(&[
                down(VK_SHIFT, SCAN_SHIFT_LEFT),
                down(VK_SPACE, SCAN_SPACE),
                typed('\u{a0}'),
            ])[2..],
            [press(KeyCode::Space, character("\u{a0}"), Some("\u{a0}"))]
        );
        // Without either, Space.
        windows.send(&[up(VK_SPACE, SCAN_SPACE), up(VK_SHIFT, SCAN_SHIFT_LEFT)]);
        assert_eq!(
            windows.send(&[down(VK_SPACE, SCAN_SPACE), typed(' ')]),
            [press(KeyCode::Space, named(NamedKey::Space), Some(" "))]
        );
    }

    #[test]
    fn a_layouts_table_reads_to_unicode_ex_and_finds_altgr() {
        assert_eq!(
            Produced::translated(-1, &['^' as u16, 0]),
            Some(Produced::Dead('^'))
        );
        assert_eq!(
            Produced::translated(2, &['l' as u16, 'j' as u16, 0]),
            text("lj")
        );
        assert_eq!(Produced::translated(0, &[0; 4]), None);
        // More written than the buffer holds: what it holds.
        assert_eq!(Produced::translated(9, &['a' as u16]), text("a"));
        assert!(german().has_altgr() && french().has_altgr());
        assert!(!english().has_altgr());
        // Control codes with Control and Alt are not AltGr's characters.
        let controls = Layout::new(|vk, level| match (u32::from(vk), level.altgr) {
            (VK_BACK, true) => text("\u{7f}"),
            (vk, _) => named_characters(vk),
        });
        assert!(!controls.has_altgr());
        // AltGr's level gives the key's own where it gives nothing.
        let altgr = Level {
            altgr: true,
            ..Level::default()
        };
        assert_eq!(german().produced(VK_A, altgr), text("a").as_ref());
        assert_eq!(german().produced(VK_Q, altgr), text("@").as_ref());
        assert_eq!(Layout::default().produced(VK_A, altgr), None);
    }
}
