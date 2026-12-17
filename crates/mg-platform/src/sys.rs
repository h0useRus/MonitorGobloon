//! Small calls: start programs, one instance, autostart, toasts, the user's language, the tray
//! icon size, the pointer, work areas, display scaling, the animations setting and hiding a
//! window from view while it gets ready.

use std::path::Path;

use anyhow::Result;
use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, ERROR_SUCCESS, GetLastError, HWND, POINT, RECT,
};
use windows::Win32::Globalization::GetUserDefaultLocaleName;
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAK, DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, GetCursorPos, GetSystemMetrics, SM_CXSMICON,
    SPI_GETCLIENTAREAANIMATION, SW_SHOWNORMAL, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SystemParametersInfoW,
};
use windows::core::{HSTRING, PCWSTR, w};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "MonitorGobloon";
const AUMID: &str = "h0useRus.MonitorGobloon";

/// Debug builds use their own names, so they run next to an installed copy.
pub fn debug_suffix() -> &'static str {
    if cfg!(debug_assertions) { ".debug" } else { "" }
}

/// A rectangle in physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub(crate) fn from_win(r: RECT) -> Rect {
        Rect {
            x: r.left,
            y: r.top,
            w: r.right - r.left,
            h: r.bottom - r.top,
        }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

/// Opens a file, folder or link with its default program.
pub fn open(target: &str) {
    run(target, None);
}

/// Starts a program with optional arguments.
pub fn run(target: &str, args: Option<&str>) {
    let target = HSTRING::from(target);
    let args = args.map(HSTRING::from);
    let params = args.as_ref().map_or(PCWSTR::null(), |a| PCWSTR(a.as_ptr()));
    // SAFETY: plain strings that outlive the call.
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &target,
            params,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// False when another copy of this process kind (`tray`, `panel`) already runs. The mutex
/// lives as long as the process; the installer looks for the tray's.
pub fn single_instance(kind: &str) -> bool {
    let name = HSTRING::from(format!("MonitorGobloon.{kind}{}", debug_suffix()));
    // SAFETY: a named mutex; the handle is kept for the process lifetime on purpose (or until
    // release_instance).
    unsafe {
        let Ok(h) = CreateMutexW(None, true, &name) else {
            return false;
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return false;
        }
        INSTANCE.store(h.0 as isize, std::sync::atomic::Ordering::Relaxed);
        true
    }
}

/// The mutex single_instance holds.
static INSTANCE: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Lets go of the single-instance mutex before the process ends: the installer of an update
/// waits for it.
pub fn release_instance() {
    let h = INSTANCE.swap(0, std::sync::atomic::Ordering::Relaxed);
    if h != 0 {
        // SAFETY: the handle CreateMutexW gave, closed once.
        unsafe {
            let _ = windows::Win32::System::Threading::ReleaseMutex(
                windows::Win32::Foundation::HANDLE(h as *mut _),
            );
            let _ = windows::Win32::Foundation::CloseHandle(windows::Win32::Foundation::HANDLE(
                h as *mut _,
            ));
        }
    }
}

fn set_string(subkey: &str, name: &str, value: &str) -> bool {
    let data: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: the buffer is as long as the size passed.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(subkey),
            &HSTRING::from(name),
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        ) == ERROR_SUCCESS
    }
}

pub fn autostart() -> bool {
    // SAFETY: only checks the value exists.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(RUN_KEY),
            &HSTRING::from(RUN_VALUE),
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        ) == ERROR_SUCCESS
    }
}

/// Starts `app` (the tray exe) with Windows, or stops that.
pub fn set_autostart(app: &Path, on: bool) -> bool {
    if on {
        set_string(RUN_KEY, RUN_VALUE, &format!("\"{}\"", app.display()))
    } else {
        // SAFETY: deletes one value of the user's Run key.
        unsafe {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(RUN_KEY),
                &HSTRING::from(RUN_VALUE),
            ) == ERROR_SUCCESS
        }
    }
}

/// Toasts from an app without a Start menu shortcut need its name registered under the user's
/// classes. Call once on the thread that shows toasts.
pub fn init_toasts(display_name: &str) {
    // SAFETY: WinRT for this thread.
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let key = format!(r"Software\Classes\AppUserModelId\{AUMID}");
    set_string(&key, "DisplayName", display_name);
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn toast(title: &str, lines: &[String]) -> Result<()> {
    let mut texts = format!("<text>{}</text>", xml_escape(title));
    for l in lines.iter().take(2) {
        texts.push_str(&format!("<text>{}</text>", xml_escape(l)));
    }
    let xml = format!(
        "<toast><visual><binding template=\"ToastGeneric\">{texts}</binding></visual></toast>"
    );
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(xml))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))?.Show(&toast)?;
    Ok(())
}

/// The Windows display language as a two-letter code (`ru`, `en`).
pub fn user_language() -> Option<String> {
    let mut buf = [0u16; 85];
    // SAFETY: the buffer is as long as the slice says.
    let len = unsafe { GetUserDefaultLocaleName(&mut buf) };
    let name = String::from_utf16_lossy(buf.get(..(len as usize).checked_sub(1)?)?);
    name.split('-').next().map(str::to_lowercase)
}

/// The tray icon's size in pixels: 16 at 100 % scaling, 20 at 125 %, ...
pub fn tray_icon_size() -> u32 {
    // SAFETY: no arguments.
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
    if size > 0 { size as u32 } else { 16 }
}

/// The system's "Animation effects" setting (Settings > Accessibility > Visual effects): off
/// means windows appear without sliding or fading.
pub fn animations() -> bool {
    let mut on = windows::core::BOOL(1);
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL into the local it points to.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut on).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    ok.is_err() || on.as_bool()
}

/// Hides a window of ours from view (`on`) or shows it again, without hiding it: it stays
/// "visible" to itself, so it keeps laying out and painting, and nothing of that is seen.
/// Also turns off the system's open/close animation for it (the app draws its own).
pub fn cloak(window: isize, on: bool) {
    let hwnd = HWND(window as *mut _);
    let flag = windows::core::BOOL::from(on);
    let off = windows::core::BOOL(1);
    let size = std::mem::size_of::<windows::core::BOOL>() as u32;
    // SAFETY: the caller's own top-level window; each attribute reads one BOOL from a local.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&raw const off).cast(),
            size,
        );
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, (&raw const flag).cast(), size);
    }
}

/// Lets a program we start next take the foreground (the user just clicked our tray).
pub fn allow_foreground() {
    // SAFETY: no arguments that matter.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}

/// The mouse pointer in physical pixels.
/// This process's private bytes and total CPU time (100 ns units, kernel + user).
pub fn process_usage() -> (u64, u64) {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let mut mem = PROCESS_MEMORY_COUNTERS_EX {
        cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..Default::default()
    };
    let (mut c, mut e, mut k, mut u) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: the pseudo handle of this process and structs sized for the calls.
    unsafe {
        let p = GetCurrentProcess();
        let _ = GetProcessMemoryInfo(
            p,
            (&mut mem as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
            mem.cb,
        );
        let _ = GetProcessTimes(p, &mut c, &mut e, &mut k, &mut u);
    }
    let ft = |f: FILETIME| u64::from(f.dwHighDateTime) << 32 | u64::from(f.dwLowDateTime);
    (mem.PrivateUsage as u64, ft(k) + ft(u))
}

/// A Windows key is held now (egui does not report it as a modifier on Windows).
pub fn win_key_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LWIN, VK_RWIN};
    // SAFETY: reads the key state, no pointers.
    unsafe {
        GetAsyncKeyState(i32::from(VK_LWIN.0)) < 0 || GetAsyncKeyState(i32::from(VK_RWIN.0)) < 0
    }
}

pub fn cursor() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: writes one POINT.
    let _ = unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// The work area (without the taskbar) and the scale (1.0 = 96 DPI) of the screen at a point.
pub fn work_area_at(x: i32, y: i32) -> (Rect, Rect, f32) {
    // SAFETY: plain value queries.
    unsafe {
        let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let _ = GetMonitorInfoW(m, &mut info);
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        (
            Rect::from_win(info.rcWork),
            Rect::from_win(info.rcMonitor),
            dx as f32 / 96.0,
        )
    }
}

/// UTF-16 with a trailing zero, for Win32 calls taking a PCWSTR.
pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// A UTF-16 buffer up to its first zero.
pub(crate) fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// Positions and sizes in physical pixels for this process (call first thing in main).
pub fn dpi_aware() {
    // SAFETY: a process-wide setting, before any window exists.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
