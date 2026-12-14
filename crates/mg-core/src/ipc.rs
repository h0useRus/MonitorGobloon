//! What the tray and the panel tell each other (as JSON in WM_COPYDATA). The tray owns every
//! screen; the panel shows its `Status` and sends `Command`s.

use serde::{Deserialize, Serialize};

/// The connector a screen hangs on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Port {
    DisplayPort,
    Hdmi,
    Dvi,
    Vga,
    UsbC,
    Internal,
    #[default]
    Other,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    pub value: u32,
    pub max: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub value: u16,
    /// What the monitor lists; may be empty when it lists nothing.
    pub options: Vec<u16>,
}

/// The monitor's own controls over DDC/CI; a field is None when the monitor lacks it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ddc {
    pub brightness: Option<Level>,
    pub contrast: Option<Level>,
    pub volume: Option<Level>,
    pub input: Option<Choice>,
    pub preset: Option<Choice>,
    /// It can go to standby (VCP D6).
    pub standby: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asleep {
    /// The monitor is in standby (else a black screen covers it).
    pub standby: bool,
    /// Seconds since it fell asleep.
    pub secs: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenStatus {
    /// Stable id (the monitor's device path): settings are kept by it.
    pub key: String,
    /// Windows' display number (1 for \\.\DISPLAY1).
    pub number: u8,
    pub name: String,
    pub port: Port,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
    pub hz: u32,
    /// The highest refresh rate at the current resolution.
    pub best_hz: u32,
    pub bits: Option<u8>,
    /// The deepest colour the monitor takes (EDID).
    pub best_bits: Option<u8>,
    pub hdr_supported: bool,
    pub hdr_on: bool,
    /// None: no DDC/CI (or not read yet, see `ddc_read`).
    pub ddc: Option<Ddc>,
    pub ddc_read: bool,
    pub asleep: Option<Asleep>,
    pub idle_secs: u64,
}

/// Below its best: the refresh rate (now, best) and the colour depth (now, best).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signal {
    pub hz: Option<(u32, u32)>,
    pub bits: Option<(u8, u8)>,
}

impl Signal {
    pub fn is_fine(&self) -> bool {
        self.hz.is_none() && self.bits.is_none()
    }
}

impl ScreenStatus {
    pub fn signal(&self) -> Signal {
        let hz = (self.hz > 0 && self.best_hz > self.hz + 1).then_some((self.hz, self.best_hz));
        let bits = match (self.bits, self.best_bits) {
            (Some(b), Some(best)) if b < best && b > 0 => Some((b, best)),
            _ => None,
        };
        Signal { hz, bits }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    pub screens: Vec<ScreenStatus>,
    /// The filter now (hotkeys and the tray menu change it too).
    #[serde(default)]
    pub filter: crate::settings::Filter,
    /// Windows refused a per-screen gamma ramp: the filter tints the whole desktop.
    pub filter_whole_desktop: bool,
    /// Hotkeys another program holds (action ids).
    pub hotkeys_taken: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "kebab-case")]
pub enum Command {
    /// The panel opened: send status every second, read DDC values now.
    Hello,
    /// The panel closed.
    Bye,
    Sleep {
        key: String,
        on: bool,
    },
    /// Sleep every screen but the one under the pointer.
    SleepOthers,
    WakeAll,
    Hdr {
        key: String,
        on: bool,
    },
    Vcp {
        key: String,
        code: u8,
        value: u32,
    },
    /// Switch the screen to its highest refresh rate.
    BestMode {
        key: String,
    },
    /// settings.gob changed.
    Reload,
    /// The panel records a hotkey: don't run hotkeys meanwhile.
    PauseHotkeys {
        on: bool,
    },
}

impl Command {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Option<Command> {
        serde_json::from_str(s).ok()
    }
}

impl Status {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Option<Status> {
        serde_json::from_str(s).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_round_trip() {
        for c in [
            Command::Hello,
            Command::Sleep {
                key: "k".into(),
                on: true,
            },
            Command::Vcp {
                key: "k".into(),
                code: 0x10,
                value: 75,
            },
            Command::PauseHotkeys { on: false },
        ] {
            assert_eq!(Command::from_json(&c.to_json()), Some(c));
        }
        assert_eq!(Command::from_json("{\"cmd\":\"nope\"}"), None);
    }

    #[test]
    fn signal_below_best() {
        let mut s = ScreenStatus {
            hz: 100,
            best_hz: 144,
            bits: Some(8),
            best_bits: Some(10),
            ..Default::default()
        };
        assert_eq!(
            s.signal(),
            Signal {
                hz: Some((100, 144)),
                bits: Some((8, 10))
            }
        );
        // 59 vs 60 Hz is the same mode.
        s.hz = 143;
        s.bits = Some(10);
        assert!(s.signal().is_fine());
        let back = Status::from_json(
            &Status {
                screens: vec![s.clone()],
                ..Default::default()
            }
            .to_json(),
        )
        .unwrap();
        assert_eq!(back.screens[0], s);
    }
}
