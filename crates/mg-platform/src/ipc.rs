//! Messages between the tray and the panel: WM_COPYDATA to a window found by its class. The
//! tray's window is its [`crate::looper::Host`]; the panel listens on a message-only window of
//! its own thread.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowExW, GetMessageW, HWND_MESSAGE,
    MSG, RegisterClassExW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_COPYDATA, WNDCLASSEXW,
};
use windows::core::PCWSTR;

use crate::looper::COPYDATA_MAGIC;
use crate::sys::{debug_suffix, wide};

/// Class of the tray's hidden window.
pub fn tray_class() -> String {
    format!("MonitorGobloon.tray{}", debug_suffix())
}

/// Class of the panel's message window.
pub fn panel_class() -> String {
    format!("MonitorGobloon.panel{}", debug_suffix())
}

fn find(class: &str) -> Option<HWND> {
    let c = wide(class);
    // SAFETY: lookups by class name.
    unsafe {
        FindWindowExW(None, None, PCWSTR(c.as_ptr()), PCWSTR::null())
            .or_else(|_| {
                FindWindowExW(Some(HWND_MESSAGE), None, PCWSTR(c.as_ptr()), PCWSTR::null())
            })
            .ok()
    }
}

/// True when a window of `class` exists (the other process runs).
pub fn exists(class: &str) -> bool {
    find(class).is_some()
}

/// Sends `text` to the window of `class`; false when there is none or it did not take it.
pub fn send(class: &str, text: &str) -> bool {
    let Some(hwnd) = find(class) else {
        return false;
    };
    let cds = COPYDATASTRUCT {
        dwData: COPYDATA_MAGIC,
        cbData: text.len() as u32,
        lpData: text.as_ptr() as *mut _,
    };
    let mut result = 0usize;
    // SAFETY: the data lives until SendMessageTimeoutW returns (it copies it).
    unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&cds as *const _ as isize),
            SMTO_ABORTIFHUNG,
            500,
            Some(&mut result),
        )
        .0 != 0
            && result == 1
    }
}

type Handler = Box<dyn FnMut(String)>;

thread_local! {
    static HANDLER: RefCell<Option<Handler>> = RefCell::new(None);
}

unsafe extern "system" fn listen_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_COPYDATA {
        // SAFETY: Windows passes a COPYDATASTRUCT valid during this call.
        let cds = unsafe { &*(lp.0 as *const COPYDATASTRUCT) };
        if cds.dwData == COPYDATA_MAGIC && !cds.lpData.is_null() {
            // SAFETY: cbData bytes at lpData.
            let bytes =
                unsafe { std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize) };
            let text = String::from_utf8_lossy(bytes).into_owned();
            HANDLER.with(|h| {
                if let Some(f) = h.borrow_mut().as_mut() {
                    f(text);
                }
            });
            return LRESULT(1);
        }
        return LRESULT(0);
    }
    // SAFETY: default handling.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

/// Listens on a message-only window of `class` on a thread of its own; `f` gets every text.
/// Returns once the window exists (false when it could not be made), so the other process can
/// answer right away.
pub fn listen(class: String, f: impl FnMut(String) + Send + 'static) -> bool {
    let (ready, made) = std::sync::mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("mg-listen".into())
        .spawn(move || {
            HANDLER.with(|h| *h.borrow_mut() = Some(Box::new(f)));
            let c = wide(&class);
            // SAFETY: a class and a message-only window owned by this thread, and its loop.
            unsafe {
                let Ok(instance) = GetModuleHandleW(None) else {
                    let _ = ready.send(false);
                    return;
                };
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(listen_proc),
                    hInstance: instance.into(),
                    lpszClassName: PCWSTR(c.as_ptr()),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
                if CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    PCWSTR(c.as_ptr()),
                    PCWSTR(c.as_ptr()),
                    WINDOW_STYLE(0),
                    0,
                    0,
                    0,
                    0,
                    Some(HWND_MESSAGE),
                    None,
                    Some(instance.into()),
                    None,
                )
                .is_err()
                {
                    let _ = ready.send(false);
                    return;
                }
                let _ = ready.send(true);
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    DispatchMessageW(&msg);
                }
            }
        });
    spawned.is_ok() && made.recv().unwrap_or(false)
}
