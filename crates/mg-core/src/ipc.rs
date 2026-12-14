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

/// How the colour travels on the cable. YCbCr 4:2:2 and 4:2:0 halve or quarter the colour
/// detail (soft, fringed text): drivers fall back to them when RGB does not fit the bandwidth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Encoding {
    #[default]
    Rgb,
    Ycbcr444,
    Ycbcr422,
    Ycbcr420,
    Intensity,
}

impl Encoding {
    /// DISPLAYCONFIG_COLOR_ENCODING.
    pub fn from_windows(v: i32) -> Option<Encoding> {
        Some(match v {
            0 => Encoding::Rgb,
            1 => Encoding::Ycbcr444,
            2 => Encoding::Ycbcr422,
            3 => Encoding::Ycbcr420,
            4 => Encoding::Intensity,
            _ => return None,
        })
    }

    /// Its usual technical name (the same in every language).
    pub fn label(self) -> &'static str {
        match self {
            Encoding::Rgb => "RGB",
            Encoding::Ycbcr444 => "YCbCr 4:4:4",
            Encoding::Ycbcr422 => "YCbCr 4:2:2",
            Encoding::Ycbcr420 => "YCbCr 4:2:0",
            Encoding::Intensity => "Mono",
        }
    }

    /// Colour detail is lost.
    pub fn subsampled(self) -> bool {
        matches!(self, Encoding::Ycbcr422 | Encoding::Ycbcr420)
    }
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
    #[serde(default)]
    pub encoding: Option<Encoding>,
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
    /// Colour sent subsampled (YCbCr 4:2:2 or 4:2:0).
    pub subsampled: Option<Encoding>,
}

impl Signal {
    pub fn is_fine(&self) -> bool {
        self.hz.is_none() && self.bits.is_none() && self.subsampled.is_none()
    }
}

impl ScreenStatus {
    pub fn signal(&self) -> Signal {
        let hz = (self.hz > 0 && self.best_hz > self.hz + 1).then_some((self.hz, self.best_hz));
        let bits = match (self.bits, self.best_bits) {
            (Some(b), Some(best)) if b < best && b > 0 => Some((b, best)),
            _ => None,
        };
        let subsampled = self.encoding.filter(|e| e.subsampled());
        Signal {
            hz,
            bits,
            subsampled,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    pub screens: Vec<ScreenStatus>,
    /// Hotkeys another program holds (action ids).
    pub hotkeys_taken: Vec<String>,
    /// What the tray process uses.
    #[serde(default)]
    pub usage: Usage,
    /// Where the update check stands.
    #[serde(default)]
    pub update: UpdateState,
}

/// The tray's update check, as the About page shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum UpdateState {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available {
        version: String,
    },
    Downloading {
        version: String,
    },
    /// The check or the download failed.
    Failed {
        error: String,
    },
    /// The update could not be started.
    InstallFailed {
        error: String,
    },
}

/// A process's memory and CPU use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// Private bytes.
    pub memory: u64,
    /// CPU in tenths of a percent of the whole machine (as Task Manager counts), over the last
    /// interval.
    pub cpu_tenths: u32,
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
    /// Look for a new version now.
    CheckUpdate,
    /// Download the version found and install it (the tray restarts).
    InstallUpdate,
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
            Command::CheckUpdate,
            Command::InstallUpdate,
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
                bits: Some((8, 10)),
                subsampled: None,
            }
        );
        s.encoding = Some(Encoding::Ycbcr422);
        assert_eq!(s.signal().subsampled, Some(Encoding::Ycbcr422));
        s.encoding = Some(Encoding::Ycbcr444);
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

    #[test]
    fn update_state_round_trip() {
        let status = Status {
            update: UpdateState::Available {
                version: "0.2.0".into(),
            },
            ..Default::default()
        };
        assert_eq!(Status::from_json(&status.to_json()), Some(status));
        // A status from a tray without the field.
        let old = Status::from_json("{\"screens\":[],\"hotkeys_taken\":[]}").unwrap();
        assert_eq!(old.update, UpdateState::Idle);
    }
}
