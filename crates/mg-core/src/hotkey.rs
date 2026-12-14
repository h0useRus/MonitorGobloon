//! Hotkeys: the actions they run and how keys are written (`Ctrl+Alt+F1`). Keys are Windows
//! virtual-key codes, kept as numbers so this stays free of OS calls.

/// Screens with their own sleep hotkey (Windows' display numbers 1 to 6).
pub const MAX_SCREENS: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Sleep or wake the screen with this display number.
    SleepScreen(u8),
    /// Sleep every screen but the one under the mouse pointer.
    SleepOthers,
    WakeAll,
    /// Off -> red -> warm -> off.
    FilterCycle,
    /// HDR on or off on the screen under the pointer.
    HdrToggle,
    Brighter,
    Dimmer,
}

impl Action {
    /// Every action, in the order of the Hotkeys tab.
    pub fn all() -> Vec<Action> {
        let mut v: Vec<Action> = (1..=MAX_SCREENS).map(Action::SleepScreen).collect();
        v.extend([
            Action::SleepOthers,
            Action::WakeAll,
            Action::FilterCycle,
            Action::HdrToggle,
            Action::Brighter,
            Action::Dimmer,
        ]);
        v
    }

    /// The key in settings.gob and the end of its i18n key (`hotkey-<id>`).
    pub fn id(self) -> String {
        match self {
            Action::SleepScreen(n) => format!("sleep-{n}"),
            Action::SleepOthers => "sleep-others".into(),
            Action::WakeAll => "wake-all".into(),
            Action::FilterCycle => "filter".into(),
            Action::HdrToggle => "hdr".into(),
            Action::Brighter => "brighter".into(),
            Action::Dimmer => "dimmer".into(),
        }
    }

    pub fn default_keys(self) -> &'static str {
        match self {
            Action::SleepScreen(1) => "Alt+Win+F1",
            Action::SleepScreen(2) => "Alt+Win+F2",
            Action::SleepScreen(3) => "Alt+Win+F3",
            Action::SleepScreen(4) => "Alt+Win+F4",
            Action::SleepScreen(5) => "Alt+Win+F5",
            Action::SleepScreen(6) => "Alt+Win+F6",
            Action::SleepScreen(_) => "",
            Action::SleepOthers => "Alt+Win+F12",
            Action::WakeAll => "Alt+Win+F11",
            // Not Alt+Win+R (Game Bar recording) or Alt+Win+B (Windows' own HDR switch).
            Action::FilterCycle => "Alt+Win+F9",
            Action::HdrToggle => "Alt+Win+F10",
            Action::Brighter => "Alt+Win+PgUp",
            Action::Dimmer => "Alt+Win+PgDn",
        }
    }

    /// A small number for RegisterHotKey's id, and back.
    pub fn code(self) -> i32 {
        match self {
            Action::SleepScreen(n) => i32::from(n),
            Action::SleepOthers => 100,
            Action::WakeAll => 101,
            Action::FilterCycle => 102,
            Action::HdrToggle => 103,
            Action::Brighter => 104,
            Action::Dimmer => 105,
        }
    }

    pub fn from_code(code: i32) -> Option<Action> {
        Action::all().into_iter().find(|a| a.code() == code)
    }
}

/// One key with its modifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    /// Windows virtual-key code.
    pub vk: u16,
}

/// Names of the keys that are not a letter, digit or F-key.
const NAMES: &[(&str, u16)] = &[
    ("Space", 0x20),
    ("PgUp", 0x21),
    ("PgDn", 0x22),
    ("End", 0x23),
    ("Home", 0x24),
    ("Left", 0x25),
    ("Up", 0x26),
    ("Right", 0x27),
    ("Down", 0x28),
    ("Insert", 0x2D),
    ("Delete", 0x2E),
    ("Pause", 0x13),
    ("Num0", 0x60),
    ("Num1", 0x61),
    ("Num2", 0x62),
    ("Num3", 0x63),
    ("Num4", 0x64),
    ("Num5", 0x65),
    ("Num6", 0x66),
    ("Num7", 0x67),
    ("Num8", 0x68),
    ("Num9", 0x69),
    ("Num*", 0x6A),
    ("Num+", 0x6B),
    ("Num-", 0x6D),
    ("Num.", 0x6E),
    ("Num/", 0x6F),
    (";", 0xBA),
    ("=", 0xBB),
    (",", 0xBC),
    ("-", 0xBD),
    (".", 0xBE),
    ("/", 0xBF),
    ("`", 0xC0),
    ("[", 0xDB),
    ("\\", 0xDC),
    ("]", 0xDD),
    ("'", 0xDE),
];

/// The name of a virtual key (`F1`, `A`, `PgUp`), if it may be a hotkey.
pub fn key_name(vk: u16) -> Option<String> {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => Some(char::from(vk as u8).to_string()),
        0x70..=0x87 => Some(format!("F{}", vk - 0x6F)),
        _ => NAMES
            .iter()
            .find(|(_, v)| *v == vk)
            .map(|(n, _)| n.to_string()),
    }
}

fn key_code(name: &str) -> Option<u16> {
    let upper = name.to_ascii_uppercase();
    if upper.len() == 1 {
        let c = upper.as_bytes()[0];
        if c.is_ascii_alphanumeric() {
            return Some(u16::from(c));
        }
    }
    if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u16>().ok())
        && (1..=24).contains(&n)
    {
        return Some(0x6F + n);
    }
    NAMES
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| *v)
}

impl Hotkey {
    /// `Ctrl+Alt+F1`; None for an empty or unknown text.
    pub fn parse(text: &str) -> Option<Hotkey> {
        let mut k = Hotkey::default();
        let mut key = None;
        // A trailing `+` key is written `Ctrl++`: split from the right once for it.
        let text = text.trim();
        let (mods, last) = match text.strip_suffix("++") {
            Some(rest) => (rest, "+"),
            None => text.rsplit_once('+').unwrap_or(("", text)),
        };
        for part in mods.split('+').filter(|p| !p.is_empty()) {
            match part.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" => k.ctrl = true,
                "alt" => k.alt = true,
                "shift" => k.shift = true,
                "win" => k.win = true,
                _ => return None,
            }
        }
        if last == "+" {
            key = Some(0xBB);
        }
        let vk = key.or_else(|| key_code(last.trim()))?;
        k.vk = vk;
        Some(k)
    }

    /// RegisterHotKey's modifier bits (MOD_ALT 1, MOD_CONTROL 2, MOD_SHIFT 4, MOD_WIN 8).
    pub fn modifiers(self) -> u32 {
        u32::from(self.alt)
            | u32::from(self.ctrl) << 1
            | u32::from(self.shift) << 2
            | u32::from(self.win) << 3
    }

    pub fn has_modifier(self) -> bool {
        self.ctrl || self.alt || self.shift || self.win
    }
}

impl std::fmt::Display for Hotkey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        if self.win {
            parts.push("Win".to_string());
        }
        parts.push(key_name(self.vk).unwrap_or_else(|| format!("#{}", self.vk)));
        f.write_str(&parts.join("+"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_writes() {
        for text in [
            "Ctrl+Alt+F1",
            "Ctrl+Alt+PgUp",
            "Shift+Win+A",
            "Alt+Win+F9",
            "Alt+5",
            "Ctrl+[",
        ] {
            let k = Hotkey::parse(text).unwrap();
            assert_eq!(k.to_string(), text);
        }
        let k = Hotkey::parse("ctrl+alt+f12").unwrap();
        assert_eq!((k.ctrl, k.alt, k.vk), (true, true, 0x7B));
        assert_eq!(k.modifiers(), 3);
        assert_eq!(Hotkey::parse(""), None);
        assert_eq!(Hotkey::parse("Ctrl+Nope"), None);
        assert_eq!(Hotkey::parse("Hyper+A"), None);
    }

    #[test]
    fn defaults_use_win() {
        for a in Action::all() {
            let k = Hotkey::parse(a.default_keys()).unwrap();
            assert!(k.alt && k.win && !k.ctrl && !k.shift, "{a:?}");
        }
        // Distinct keys.
        let mut all: Vec<_> = Action::all().iter().map(|a| a.default_keys()).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), Action::all().len());
    }

    #[test]
    fn every_default_parses() {
        for a in Action::all() {
            let k = Hotkey::parse(a.default_keys()).unwrap();
            assert!(k.has_modifier(), "{a:?}");
            assert_eq!(Action::from_code(a.code()), Some(a));
        }
    }
}
