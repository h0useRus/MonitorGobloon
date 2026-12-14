//! Colour filters: a gamma ramp per screen, or (where Windows refuses a ramp that strong) the
//! magnifier's colour effect over the whole desktop.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Graphics::Gdi::{CreateDCW, DeleteDC};
use windows::Win32::UI::ColorSystem::SetDeviceGammaRamp;
use windows::Win32::UI::Magnification::{
    MAGCOLOREFFECT, MagInitialize, MagSetFullscreenColorEffect,
};
use windows::core::{PCWSTR, w};

use crate::sys::wide;

/// Sets the ramp (red, green, blue; 256 values each) of one screen; false when refused.
pub fn set_ramp(gdi: &str, ramp: &[[u16; 256]; 3]) -> bool {
    let name = wide(gdi);
    // SAFETY: a DC for the display device, deleted after use; the ramp is 3 x 256 u16.
    unsafe {
        let dc = CreateDCW(w!("DISPLAY"), PCWSTR(name.as_ptr()), PCWSTR::null(), None);
        if dc.is_invalid() {
            return false;
        }
        let ok = SetDeviceGammaRamp(dc, ramp.as_ptr().cast()).as_bool();
        let _ = DeleteDC(dc);
        ok
    }
}

static MAG: AtomicBool = AtomicBool::new(false);

/// The colour effect over the whole desktop (row-major 5x5 matrix); identity turns it off.
/// Call from the thread that runs the message loop.
pub fn set_desktop_effect(matrix: &[f32; 25]) -> bool {
    // SAFETY: MagInitialize once per process; the effect is a plain 5x5 matrix.
    unsafe {
        if !MAG.load(Ordering::Relaxed) {
            if !MagInitialize().as_bool() {
                return false;
            }
            MAG.store(true, Ordering::Relaxed);
        }
        let mut effect = MAGCOLOREFFECT::default();
        effect.transform.copy_from_slice(matrix);
        MagSetFullscreenColorEffect(&effect).as_bool()
    }
}
