//! The tray's thread: a hidden top-level window (it gets display changes, power events,
//! hotkeys, timers and the panel's messages) and the message loop. Window procedures only queue
//! an [`Event`]; the loop hands them to the app after each message, so the app never runs
//! inside a window procedure.

use std::cell::RefCell;
use std::collections::VecDeque;

use anyhow::{Result, bail};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, EVENT_SYSTEM_FOREGROUND, GetMessageW,
    KillTimer, MSG, PBT_APMRESUMEAUTOMATIC, PostQuitMessage, PostThreadMessageW, RegisterClassExW,
    SetTimer, TranslateMessage, WINEVENT_OUTOFCONTEXT, WM_APP, WM_COPYDATA, WM_DISPLAYCHANGE,
    WM_HOTKEY, WM_NULL, WM_POWERBROADCAST, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSEXW,
    WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::PCWSTR;

use crate::sys::wide;

/// Thread message: a worker has news for the loop.
const WM_WAKE: u32 = WM_APP + 1;
/// To the host window from a black overlay: it was clicked (lparam = the overlay).
pub(crate) const WM_OVERLAY_CLICK: u32 = WM_APP + 2;
/// Marks WM_COPYDATA from the other Monitor Gobloon process.
pub(crate) const COPYDATA_MAGIC: usize = 0x4D47_0001;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A hotkey registered with this id.
    Hotkey(i32),
    /// Text the panel sent.
    Message(String),
    /// Screens were added, removed or changed mode.
    DisplayChanged,
    /// The computer woke from sleep.
    Resumed,
    Timer(usize),
    /// A black overlay was clicked.
    OverlayClick(isize),
    /// Another window came to the front.
    Foreground,
    /// A [`Waker`] woke the loop.
    Wake,
    /// Called after every message: drain other channels (the tray icon's) here.
    Pumped,
}

thread_local! {
    static QUEUE: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
}

fn push(e: Event) {
    let first = QUEUE.with(|q| {
        let mut q = q.borrow_mut();
        q.push_back(e);
        q.len() == 1
    });
    if first {
        // Sent messages (WM_COPYDATA, WM_DISPLAYCHANGE, WM_POWERBROADCAST...) are handled inside
        // GetMessageW, which then keeps waiting: a posted no-op makes it return, so the loop
        // runs the queued event now instead of at the next posted message.
        // SAFETY: posts to this thread's own queue.
        unsafe {
            let _ = PostThreadMessageW(GetCurrentThreadId(), WM_NULL, WPARAM(0), LPARAM(0));
        }
    }
}

unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => push(Event::Hotkey(wp.0 as i32)),
        WM_TIMER => push(Event::Timer(wp.0)),
        WM_DISPLAYCHANGE => push(Event::DisplayChanged),
        // Display scaling or the work area changed: positions may have too.
        WM_SETTINGCHANGE => push(Event::DisplayChanged),
        WM_POWERBROADCAST => {
            if wp.0 as u32 == PBT_APMRESUMEAUTOMATIC {
                push(Event::Resumed);
            }
        }
        WM_OVERLAY_CLICK => push(Event::OverlayClick(lp.0)),
        WM_COPYDATA => {
            // SAFETY: Windows passes a COPYDATASTRUCT valid during this call.
            let cds = unsafe { &*(lp.0 as *const COPYDATASTRUCT) };
            if cds.dwData == COPYDATA_MAGIC && !cds.lpData.is_null() {
                // SAFETY: cbData bytes at lpData.
                let bytes = unsafe {
                    std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize)
                };
                push(Event::Message(String::from_utf8_lossy(bytes).into_owned()));
                return LRESULT(1);
            }
            return LRESULT(0);
        }
        _ => {}
    }
    // SAFETY: default handling.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

unsafe extern "system" fn foreground_hook(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    push(Event::Foreground);
}

/// The hidden window and its loop. Lives on the thread that made it.
pub struct Host {
    hwnd: HWND,
    thread: u32,
}

/// Wakes the loop from another thread with [`Event::Wake`].
#[derive(Clone, Copy)]
pub struct Waker(u32);

impl Waker {
    pub fn wake(self) {
        // SAFETY: a thread message without pointers.
        unsafe {
            let _ = PostThreadMessageW(self.0, WM_WAKE, WPARAM(0), LPARAM(0));
        }
    }
}

impl Host {
    /// Creates the hidden window of class `class` (the panel finds the tray by it).
    pub fn new(class: &str) -> Result<Host> {
        let class_w = wide(class);
        // SAFETY: a window class and a hidden window, both owned by this thread.
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(host_proc),
                hInstance: instance.into(),
                lpszClassName: PCWSTR(class_w.as_ptr()),
                ..Default::default()
            };
            if RegisterClassExW(&wc) == 0 {
                bail!("RegisterClassExW failed");
            }
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                PCWSTR(class_w.as_ptr()),
                PCWSTR(class_w.as_ptr()),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(foreground_hook),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
            Ok(Host {
                hwnd,
                thread: GetCurrentThreadId(),
            })
        }
    }

    /// The window as a number, for overlays to report clicks to.
    pub fn id(&self) -> isize {
        self.hwnd.0 as isize
    }

    pub fn waker(&self) -> Waker {
        Waker(self.thread)
    }

    /// False when another program holds these keys.
    pub fn register_hotkey(&self, id: i32, modifiers: u32, vk: u16) -> bool {
        // SAFETY: a hotkey for our own window.
        unsafe {
            RegisterHotKey(
                Some(self.hwnd),
                id,
                HOT_KEY_MODIFIERS(modifiers) | MOD_NOREPEAT,
                u32::from(vk),
            )
            .is_ok()
        }
    }

    pub fn unregister_hotkey(&self, id: i32) {
        // SAFETY: our own window's hotkey.
        unsafe {
            let _ = UnregisterHotKey(Some(self.hwnd), id);
        }
    }

    /// A repeating timer; setting an id again changes its period.
    pub fn set_timer(&self, id: usize, ms: u32) {
        // SAFETY: a timer on our own window.
        unsafe {
            SetTimer(Some(self.hwnd), id, ms, None);
        }
    }

    pub fn kill_timer(&self, id: usize) {
        // SAFETY: a timer on our own window.
        unsafe {
            let _ = KillTimer(Some(self.hwnd), id);
        }
    }

    /// Runs until [`quit`]; `f` gets every event.
    pub fn run(&self, mut f: impl FnMut(Event)) {
        let mut msg = MSG::default();
        loop {
            // SAFETY: the standard message loop of this thread.
            if unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 <= 0 {
                break;
            }
            if msg.hwnd.is_invalid() && msg.message == WM_WAKE {
                push(Event::Wake);
            } else {
                // SAFETY: a message this thread just received.
                unsafe {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            while let Some(e) = QUEUE.with(|q| q.borrow_mut().pop_front()) {
                f(e);
            }
            f(Event::Pumped);
        }
    }
}

/// Ends the loop of the calling thread.
pub fn quit() {
    // SAFETY: posts WM_QUIT to this thread.
    unsafe { PostQuitMessage(0) };
}
