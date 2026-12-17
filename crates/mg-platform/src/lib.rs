//! Everything OS-specific. The tray and the panel call these functions and never `windows::`
//! themselves: displays and their signal, DDC/CI, HDR, black overlays, input activity (keys, mouse, gamepads, a video or sound playing), the tray's message loop with hotkeys and timers,
//! messages between the two processes, autostart, toasts, one instance per process kind and updates (installer, waiting for the old copy).

pub mod activity;
pub mod ddc;
pub mod display;
pub mod ipc;
pub mod looper;
pub mod overlay;
mod sys;
mod update;

pub use sys::*;
pub use update::*;
