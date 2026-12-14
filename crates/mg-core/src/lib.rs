//! Monitor Gobloon's logic without any OS call: what the settings hold, how hotkeys are written,
//! what a monitor's DDC/CI capabilities and EDID say, the colour filters, when a screen falls
//! asleep, and the messages the tray and the panel exchange. Everything here is testable on its
//! own; Windows calls live in mg-platform.

pub mod caps;
pub mod edid;
pub mod filter;
pub mod hotkey;
pub mod ipc;
pub mod settings;
pub mod sleep;
pub mod vcp;

pub use hotkey::{Action, Hotkey};
pub use settings::{Filter, ScreenSettings, Settings, SleepHow, Theme};
