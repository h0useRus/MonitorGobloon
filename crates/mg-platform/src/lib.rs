//! Everything OS-specific. The tray and the panel call these functions and never `windows::`
//! themselves: displays and their signal, DDC/CI, HDR, gamma ramps and the desktop colour
//! effect, black overlays, input activity, the tray's message loop with hotkeys and timers,
//! messages between the two processes, autostart, toasts and one instance per process kind.

pub mod ddc;
pub mod display;
pub mod gamma;
pub mod ipc;
pub mod looper;
pub mod overlay;
mod sys;

pub use sys::*;
