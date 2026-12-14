//! Black overlays: a topmost black window over a whole screen. The screen stays connected, so
//! windows never move; OLED pixels are off. The overlay never takes the focus; a click on it is
//! reported to the host window.

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetWindowLongPtrW, HWND_TOPMOST,
    IDC_ARROW, LoadCursorW, MA_NOACTIVATE, PostMessageW, RegisterClassExW, SW_SHOWNOACTIVATE,
    SWP_NOACTIVATE, SetCursor, SetWindowLongPtrW, SetWindowPos, ShowWindow, WM_LBUTTONDOWN,
    WM_MOUSEACTIVATE, WM_RBUTTONDOWN, WM_SETCURSOR, WNDCLASSEXW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::w;

use crate::looper::WM_OVERLAY_CLICK;
use crate::sys::Rect;

static OWNER: AtomicIsize = AtomicIsize::new(0);
static CLASS: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            // SAFETY: our own window's user data: 1 = hide the pointer.
            if unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } == 1 {
                // SAFETY: no cursor over this window.
                unsafe { SetCursor(None) };
                return LRESULT(1);
            }
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
            let owner = OWNER.load(Ordering::Relaxed);
            if owner != 0 {
                // SAFETY: posts to the host window, which outlives every overlay.
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(owner as *mut _)),
                        WM_OVERLAY_CLICK,
                        WPARAM(0),
                        LPARAM(hwnd.0 as isize),
                    );
                }
            }
            return LRESULT(0);
        }
        _ => {}
    }
    // SAFETY: default handling.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

pub struct Overlay(HWND);

impl Overlay {
    /// A black window over `r`. `owner`: the host window ([`crate::looper::Host::id`]).
    pub fn new(owner: isize, r: Rect, hide_cursor: bool) -> Option<Overlay> {
        OWNER.store(owner, Ordering::Relaxed);
        // SAFETY: a window class registered once, and a window of it owned by this thread.
        unsafe {
            let instance = GetModuleHandleW(None).ok()?;
            if !CLASS.swap(true, Ordering::Relaxed) {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(proc),
                    hInstance: instance.into(),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                    lpszClassName: w!("MonitorGobloon.black"),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
            }
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("MonitorGobloon.black"),
                w!("Monitor Gobloon"),
                WS_POPUP,
                r.x,
                r.y,
                r.w,
                r.h,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .ok()?;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, isize::from(hide_cursor));
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let o = Overlay(hwnd);
            o.place(r);
            Some(o)
        }
    }

    pub fn id(&self) -> isize {
        self.0.0 as isize
    }

    /// Moves it over `r` and on top of other topmost windows again.
    pub fn place(&self, r: Rect) {
        // SAFETY: our own window.
        unsafe {
            let _ = SetWindowPos(
                self.0,
                Some(HWND_TOPMOST),
                r.x,
                r.y,
                r.w,
                r.h,
                SWP_NOACTIVATE,
            );
        }
    }

    pub fn set_hide_cursor(&self, hide: bool) {
        // SAFETY: our own window's user data.
        unsafe {
            SetWindowLongPtrW(self.0, GWLP_USERDATA, isize::from(hide));
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        // SAFETY: our own window, destroyed on the thread that made it.
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}
