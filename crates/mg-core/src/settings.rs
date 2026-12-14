//! settings.gob (TOML): written by the panel on every change, read by the tray when the panel
//! says so. Missing or broken values fall back to defaults, so an old file always loads.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::hotkey::Action;

pub const FILE: &str = "settings.gob";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// The colour filter over the screens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Filter {
    #[default]
    Off,
    /// Only red light: the strongest help before sleep.
    Red,
    /// A warm white, like a 3400 K lamp.
    Warm,
}

impl Filter {
    /// Off -> Red -> Warm -> Off (the filter hotkey).
    pub fn next(self) -> Filter {
        match self {
            Filter::Off => Filter::Red,
            Filter::Red => Filter::Warm,
            Filter::Warm => Filter::Off,
        }
    }
}

/// What "asleep" means for one screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SleepHow {
    /// The monitor's own power saving over DDC/CI. Some monitors then drop off the system,
    /// which moves windows: Black avoids that.
    Standby,
    /// A black window over the whole screen: it stays connected, windows never move. OLED
    /// pixels are off when black.
    #[default]
    Black,
}

/// Choices of the "Auto-sleep after" field, in minutes; 0 = never.
pub const AUTO_SLEEP: &[u32] = &[0, 1, 2, 5, 10, 15, 20, 30, 45, 60, 90, 120];
/// Choices of the "Black -> standby" field, in minutes; 0 = never.
pub const BLACK_TO_STANDBY: &[u32] = &[0, 15, 30, 60, 120, 240];

/// The next or previous value of `list` from `current` (a value not in the list counts as
/// the nearest one below it).
pub fn step(list: &[u32], current: u32, up: bool) -> u32 {
    let i = list.iter().rposition(|&v| v <= current).unwrap_or(0);
    let i = if up {
        (i + 1).min(list.len() - 1)
    } else {
        i.saturating_sub(1)
    };
    list[i]
}

/// Per screen, kept by the screen's key (its device path: stable across restarts and ports).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenSettings {
    pub how: SleepHow,
    /// Minutes without use before the screen sleeps; 0 = never.
    pub auto_sleep: u32,
    /// Minutes a black screen stays black before the monitor goes to standby; 0 = never.
    pub black_to_standby: u32,
    /// The colour filter applies to this screen.
    pub filter: bool,
}

impl Default for ScreenSettings {
    fn default() -> Self {
        ScreenSettings {
            how: SleepHow::Black,
            auto_sleep: 0,
            black_to_standby: 0,
            filter: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Empty = Windows' language.
    pub language: String,
    pub theme: Theme,
    pub filter: Filter,
    /// 10..=100 %.
    pub filter_strength: u8,
    /// A click on a black screen wakes it.
    pub click_wakes: bool,
    /// The mouse pointer is hidden over a black screen.
    pub hide_cursor: bool,
    /// A full-screen window (a game, a video) counts as use of its screen.
    pub fullscreen_is_use: bool,
    /// Compare each screen's refresh rate and colour depth with its best.
    pub signal_check: bool,
    /// A Windows notification when a screen runs below its best.
    pub signal_toast: bool,
    /// Action id -> keys (`Ctrl+Alt+F1`); missing = the default, empty = none.
    pub hotkeys: BTreeMap<String, String>,
    pub screens: BTreeMap<String, ScreenSettings>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: String::new(),
            theme: Theme::System,
            filter: Filter::Off,
            filter_strength: 70,
            click_wakes: true,
            hide_cursor: true,
            fullscreen_is_use: true,
            signal_check: true,
            signal_toast: true,
            hotkeys: BTreeMap::new(),
            screens: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// Reads settings text; broken text gives the defaults (the caller logs it).
    pub fn parse(text: &str) -> Result<Settings, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    pub fn to_text(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_default()
    }

    pub fn screen(&self, key: &str) -> ScreenSettings {
        self.screens.get(key).cloned().unwrap_or_default()
    }

    pub fn screen_mut(&mut self, key: &str) -> &mut ScreenSettings {
        self.screens.entry(key.to_string()).or_default()
    }

    /// The keys of `action`: the user's, else the default.
    pub fn hotkey(&self, action: Action) -> String {
        self.hotkeys
            .get(&action.id())
            .cloned()
            .unwrap_or_else(|| action.default_keys().to_string())
    }

    pub fn set_hotkey(&mut self, action: Action, keys: &str) {
        if keys == action.default_keys() {
            self.hotkeys.remove(&action.id());
        } else {
            self.hotkeys.insert(action.id(), keys.to_string());
        }
    }

    pub fn strength(&self) -> f32 {
        f32::from(self.filter_strength.clamp(10, 100)) / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_marker_file() {
        // The portable zip ships a settings.gob with only a comment.
        let s = Settings::parse("# Monitor Gobloon settings (portable copy).\n").unwrap();
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn round_trip() {
        let mut s = Settings {
            filter: Filter::Red,
            ..Settings::default()
        };
        s.screen_mut(r"\\?\DISPLAY#DELA1F8#5&1").auto_sleep = 10;
        s.set_hotkey(Action::WakeAll, "Ctrl+Shift+W");
        let back = Settings::parse(&s.to_text()).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.hotkey(Action::WakeAll), "Ctrl+Shift+W");
        assert_eq!(back.hotkey(Action::FilterCycle), "Ctrl+Alt+R");
    }

    #[test]
    fn missing_fields_take_defaults() {
        let s = Settings::parse("filter = \"warm\"\n[screens.a]\nauto_sleep = 5\n").unwrap();
        assert_eq!(s.filter, Filter::Warm);
        assert!(s.click_wakes);
        assert_eq!(s.screen("a").auto_sleep, 5);
        assert!(s.screen("a").filter);
        assert_eq!(s.screen("b"), ScreenSettings::default());
    }

    #[test]
    fn steps_through_lists() {
        assert_eq!(step(AUTO_SLEEP, 0, true), 1);
        assert_eq!(step(AUTO_SLEEP, 10, true), 15);
        assert_eq!(step(AUTO_SLEEP, 10, false), 5);
        assert_eq!(step(AUTO_SLEEP, 120, true), 120);
        assert_eq!(step(AUTO_SLEEP, 0, false), 0);
        assert_eq!(step(AUTO_SLEEP, 7, true), 10);
    }

    #[test]
    fn default_keys_are_not_stored() {
        let mut s = Settings::default();
        s.set_hotkey(Action::WakeAll, Action::WakeAll.default_keys());
        assert!(s.hotkeys.is_empty());
        s.set_hotkey(Action::WakeAll, "");
        assert_eq!(s.hotkey(Action::WakeAll), "");
    }
}
