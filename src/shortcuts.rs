use crate::model::RdpFile;
use crate::win32::{
    GetAsyncKeyState, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, VK_ALT, VK_CONTROL, VK_LWIN,
    VK_RWIN, VK_SHIFT,
};

pub const SEARCH: usize = 10;
pub const REFRESH: usize = 11;
pub const MINIMIZE: usize = 12;
pub const RESTORE: usize = 13;
pub const DISCONNECT: usize = 14;
pub const CONNECTION_BAR: usize = 15;
pub const COUNT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub modifiers: u32,
    pub key: u16,
}

impl Hotkey {
    pub const fn new(modifiers: u32, key: u16) -> Self {
        Self { modifiers, key }
    }

    pub fn pressed(key: u16) -> Self {
        Self {
            modifiers: modifier_state(),
            key,
        }
    }

    pub fn display(&self) -> String {
        let mut parts = Vec::new();
        if self.modifiers & MOD_CONTROL != 0 {
            parts.push("Ctrl");
        }
        if self.modifiers & MOD_ALT != 0 {
            parts.push("Alt");
        }
        if self.modifiers & MOD_SHIFT != 0 {
            parts.push("Shift");
        }
        if self.modifiers & MOD_WIN != 0 {
            parts.push("Win");
        }
        parts.push(key_name(self.key));
        parts.join(" + ")
    }

    pub fn parse(value: &str) -> Option<Self> {
        let mut modifiers = 0;
        let mut key = None;
        for part in value
            .split('+')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => modifiers |= MOD_CONTROL,
                "alt" => modifiers |= MOD_ALT,
                "shift" => modifiers |= MOD_SHIFT,
                "win" | "windows" => modifiers |= MOD_WIN,
                _ if key.is_none() => key = Some(parse_key(part)?),
                _ => return None,
            }
        }
        Some(Self {
            modifiers,
            key: key?,
        })
    }

    pub fn is_modifier(&self) -> bool {
        matches!(self.key, VK_CONTROL | VK_SHIFT | VK_ALT | VK_LWIN | VK_RWIN)
    }
}

fn modifier_state() -> u32 {
    let mut modifiers = 0;
    unsafe {
        if GetAsyncKeyState(VK_CONTROL as i32) < 0 {
            modifiers |= MOD_CONTROL;
        }
        if GetAsyncKeyState(VK_ALT as i32) < 0 {
            modifiers |= MOD_ALT;
        }
        if GetAsyncKeyState(VK_SHIFT as i32) < 0 {
            modifiers |= MOD_SHIFT;
        }
        if GetAsyncKeyState(VK_LWIN as i32) < 0 || GetAsyncKeyState(VK_RWIN as i32) < 0 {
            modifiers |= MOD_WIN;
        }
    }
    modifiers
}

fn key_name(key: u16) -> &'static str {
    match key {
        0x08 => "Backspace",
        0x09 => "Tab",
        0x0d => "Enter",
        0x1b => "Esc",
        0x20 => "Space",
        0x21 => "PageUp",
        0x22 => "PageDown",
        0x23 => "End",
        0x24 => "Home",
        0x25 => "Left",
        0x26 => "Up",
        0x27 => "Right",
        0x28 => "Down",
        0x2d => "Insert",
        0x2e => "Delete",
        0x60..=0x69 => NUMPAD_KEYS[(key - 0x60) as usize],
        0x6a => "Num*",
        0x6b => "NumAdd",
        0x6c => "NumEnter",
        0x6d => "Num-",
        0x6e => "Num.",
        0x6f => "Num/",
        0x30..=0x39 => DIGIT_KEYS[(key - 0x30) as usize],
        0x41..=0x5a => LETTER_KEYS[(key - 0x41) as usize],
        0x70..=0x87 => FUNCTION_KEYS[(key - 0x70) as usize],
        _ => "Unknown",
    }
}

const DIGIT_KEYS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
const LETTER_KEYS: [&str; 26] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S",
    "T", "U", "V", "W", "X", "Y", "Z",
];
const NUMPAD_KEYS: [&str; 10] = [
    "Num0", "Num1", "Num2", "Num3", "Num4", "Num5", "Num6", "Num7", "Num8", "Num9",
];
const FUNCTION_KEYS: [&str; 24] = [
    "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13", "F14", "F15",
    "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24",
];

fn parse_key(name: &str) -> Option<u16> {
    let upper = name.to_ascii_uppercase();
    if let Some(index) = LETTER_KEYS.iter().position(|key| *key == upper) {
        return Some(b'A' as u16 + index as u16);
    }
    if let Some(index) = DIGIT_KEYS.iter().position(|key| *key == name) {
        return Some(b'0' as u16 + index as u16);
    }
    if let Some(index) = NUMPAD_KEYS
        .iter()
        .position(|key| key.eq_ignore_ascii_case(&upper))
    {
        return Some(0x60 + index as u16);
    }
    if let Some(index) = FUNCTION_KEYS.iter().position(|key| *key == upper) {
        return Some(0x70 + index as u16);
    }
    Some(match upper.as_str() {
        "BACKSPACE" => 0x08,
        "TAB" => 0x09,
        "ENTER" => 0x0d,
        "ESC" | "ESCAPE" => 0x1b,
        "SPACE" => 0x20,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        "END" => 0x23,
        "HOME" => 0x24,
        "LEFT" => 0x25,
        "UP" => 0x26,
        "RIGHT" => 0x27,
        "DOWN" => 0x28,
        "INSERT" => 0x2d,
        "DELETE" => 0x2e,
        "NUM*" | "MULTIPLY" => 0x6a,
        "NUM+" | "NUMADD" | "ADD" => 0x6b,
        "NUMENTER" => 0x6c,
        "NUM-" | "SUBTRACT" => 0x6d,
        "NUM." | "DECIMAL" => 0x6e,
        "NUM/" | "DIVIDE" => 0x6f,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutSettings {
    values: [Hotkey; COUNT],
}

impl Default for ShortcutSettings {
    fn default() -> Self {
        let control = MOD_CONTROL;
        Self {
            values: [
                Hotkey::new(control, b'1' as u16),
                Hotkey::new(control, b'2' as u16),
                Hotkey::new(control, b'3' as u16),
                Hotkey::new(control, b'4' as u16),
                Hotkey::new(control, b'5' as u16),
                Hotkey::new(control, b'6' as u16),
                Hotkey::new(control, b'7' as u16),
                Hotkey::new(control, b'8' as u16),
                Hotkey::new(control, b'9' as u16),
                Hotkey::new(control, b'0' as u16),
                Hotkey::new(0, 0x72),
                Hotkey::new(0, 0x74),
                Hotkey::new(control, 0x61),
                Hotkey::new(control, 0x62),
                Hotkey::new(control, 0x63),
                Hotkey::new(control, 0x64),
            ],
        }
    }
}

impl ShortcutSettings {
    pub fn load(document: &RdpFile) -> Self {
        let mut settings = Self::default();
        for (index, key) in STORAGE_KEYS.iter().enumerate() {
            if let Some(value) = document.string(key).as_deref().and_then(Hotkey::parse) {
                if value.key != 0 && !value.is_modifier() {
                    settings.values[index] = value;
                }
            }
        }
        settings.repair_duplicates();
        settings
    }

    pub fn save(&self, document: &mut RdpFile) {
        for (index, key) in STORAGE_KEYS.iter().enumerate() {
            document.set_string(key, self.values[index].display());
        }
    }

    pub fn get(&self, index: usize) -> Hotkey {
        self.values[index]
    }

    pub fn set(&mut self, index: usize, hotkey: Hotkey) -> Result<(), usize> {
        if let Some(existing) = self
            .values
            .iter()
            .enumerate()
            .find(|(position, value)| *position != index && **value == hotkey)
            .map(|(position, _)| position)
        {
            return Err(existing);
        }
        self.values[index] = hotkey;
        Ok(())
    }

    pub fn repair_duplicates(&mut self) {
        let defaults = Self::default();
        for index in 0..COUNT {
            let value = self.values[index];
            if self.values[..index].contains(&value) {
                self.values[index] = defaults.values[index];
            }
        }
    }

    pub fn session_bindings(&self) -> [Hotkey; 4] {
        [
            self.values[MINIMIZE],
            self.values[RESTORE],
            self.values[DISCONNECT],
            self.values[CONNECTION_BAR],
        ]
    }
}

pub fn label(index: usize) -> &'static str {
    match index {
        0 => "打开第 1 个连接",
        1 => "打开第 2 个连接",
        2 => "打开第 3 个连接",
        3 => "打开第 4 个连接",
        4 => "打开第 5 个连接",
        5 => "打开第 6 个连接",
        6 => "打开第 7 个连接",
        7 => "打开第 8 个连接",
        8 => "打开第 9 个连接",
        9 => "打开第 10 个连接",
        SEARCH => "聚焦搜索",
        REFRESH => "刷新连接",
        MINIMIZE => "远程：最小化",
        RESTORE => "远程：全屏 / 还原",
        DISCONNECT => "远程：断开连接",
        CONNECTION_BAR => "远程：显示连接栏",
        _ => "",
    }
}

const STORAGE_KEYS: [&str; COUNT] = [
    "shortcut connect 1",
    "shortcut connect 2",
    "shortcut connect 3",
    "shortcut connect 4",
    "shortcut connect 5",
    "shortcut connect 6",
    "shortcut connect 7",
    "shortcut connect 8",
    "shortcut connect 9",
    "shortcut connect 10",
    "shortcut search",
    "shortcut refresh",
    "shortcut minimize",
    "shortcut restore",
    "shortcut disconnect",
    "shortcut connection bar",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_round_trip_through_settings_file() {
        let mut values = ShortcutSettings::default();
        values
            .set(0, Hotkey::new(MOD_CONTROL | MOD_SHIFT, b'Q' as u16))
            .unwrap();
        let mut document = RdpFile::empty();
        values.save(&mut document);
        assert_eq!(ShortcutSettings::load(&document), values);
    }

    #[test]
    fn parses_main_keys_numpad_and_modifiers() {
        assert_eq!(
            Hotkey::parse("Ctrl + 1"),
            Some(Hotkey::new(MOD_CONTROL, 0x31))
        );
        assert_eq!(
            Hotkey::parse("Ctrl + Num1"),
            Some(Hotkey::new(MOD_CONTROL, 0x61))
        );
        assert_eq!(
            Hotkey::parse("Alt + Shift + F8"),
            Some(Hotkey::new(MOD_ALT | MOD_SHIFT, 0x77))
        );
        assert_eq!(
            Hotkey::parse("Ctrl + NumAdd").unwrap().display(),
            "Ctrl + NumAdd"
        );
    }

    #[test]
    fn rejects_duplicate_shortcuts() {
        let mut values = ShortcutSettings::default();
        let duplicate = values.get(REFRESH);
        assert_eq!(values.set(SEARCH, duplicate), Err(REFRESH));
        assert_eq!(values.get(SEARCH), ShortcutSettings::default().get(SEARCH));
    }
}
