//! Use of a screen without key or mouse input: a program asks Windows to keep the display on
//! (a video or a game plays), the windows of programs playing sound, and gamepads.

use std::collections::{HashMap, HashSet};

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT, S_OK};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2,
    IMMDeviceEnumerator, MMDeviceEnumerator, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::Power::{
    CallNtPowerInformation, ES_DISPLAY_REQUIRED, SystemExecutionState,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::XboxController::{XINPUT_GAMEPAD, XINPUT_STATE, XInputGetState};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetWindowLongW, GetWindowRect, GetWindowTextLengthW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, Interface, PWSTR};

use crate::sys::Rect;

/// Some program asks Windows to keep the display on: a video plays, a game runs, a presentation
/// is shown. Windows itself does not turn screens off then.
pub fn display_required() -> bool {
    let mut state = 0u32;
    // SAFETY: a u32 output buffer of the size given.
    let status = unsafe {
        CallNtPowerInformation(
            SystemExecutionState,
            None,
            0,
            Some(&mut state as *mut u32 as *mut _),
            size_of::<u32>() as u32,
        )
    };
    status.is_ok() && state & ES_DISPLAY_REQUIRED.0 != 0
}

/// Below this peak level (0..1) a session counts as silent.
const SILENT: f32 = 0.001;

/// Processes playing sound right now on any output, Windows' own sounds left out.
fn sounding_processes() -> HashSet<u32> {
    let mut pids = HashSet::new();
    // SAFETY: COM calls on interfaces Windows hands out; failures end the walk early.
    unsafe {
        // Already set up on this thread (in any mode) is fine.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(en) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return pids;
        };
        let Ok(devices) = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return pids;
        };
        for i in 0..devices.GetCount().unwrap_or(0) {
            let Ok(device) = devices.Item(i) else {
                continue;
            };
            let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
                continue;
            };
            let Ok(sessions) = manager.GetSessionEnumerator() else {
                continue;
            };
            for j in 0..sessions.GetCount().unwrap_or(0) {
                let Ok(session) = sessions.GetSession(j) else {
                    continue;
                };
                if session.GetState().ok() != Some(AudioSessionStateActive) {
                    continue;
                }
                let Ok(control) = session.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                if control.IsSystemSoundsSession() == S_OK {
                    continue;
                }
                let peak = session
                    .cast::<IAudioMeterInformation>()
                    .and_then(|m| m.GetPeakValue())
                    .unwrap_or(0.0);
                if peak < SILENT {
                    continue;
                }
                if let Ok(pid) = control.GetProcessId()
                    && pid != 0
                {
                    pids.insert(pid);
                }
            }
        }
    }
    pids
}

/// A process's exe path; None when it cannot be opened (another user's, protected).
fn exe_path(pid: u32) -> Option<String> {
    // SAFETY: a limited query handle, closed before returning.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        ok.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]).to_lowercase())
    }
}

struct Walk {
    pids: HashSet<u32>,
    exes: HashSet<String>,
    /// Window pid -> its exe path, read once per walk.
    seen: HashMap<u32, Option<String>>,
    found: Vec<Rect>,
}

unsafe extern "system" fn walk_window(w: HWND, lp: LPARAM) -> BOOL {
    // SAFETY: lp is the &mut Walk that playing_windows passes for this synchronous walk.
    let walk = unsafe { &mut *(lp.0 as *mut Walk) };
    // SAFETY: plain queries on a window handle EnumWindows gives.
    unsafe {
        if !IsWindowVisible(w).as_bool()
            || IsIconic(w).as_bool()
            || GetWindowTextLengthW(w) == 0
            || GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0
        {
            return true.into();
        }
        // Windows on another virtual desktop, and suspended store apps, are cloaked.
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(
            w,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut _,
            size_of::<u32>() as u32,
        )
        .is_ok()
            && cloaked != 0
        {
            return true.into();
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(w, Some(&mut pid));
        // Browsers play sound from a helper process of the same exe as the window's.
        let ours = walk.pids.contains(&pid)
            || walk
                .seen
                .entry(pid)
                .or_insert_with(|| exe_path(pid))
                .as_ref()
                .is_some_and(|e| walk.exes.contains(e));
        let mut r = RECT::default();
        if ours && GetWindowRect(w, &mut r).is_ok() {
            walk.found.push(Rect::from_win(r));
        }
    }
    true.into()
}

/// The visible windows of the programs playing sound right now.
pub fn playing_windows() -> Vec<Rect> {
    let pids = sounding_processes();
    if pids.is_empty() {
        return Vec::new();
    }
    let exes = pids.iter().filter_map(|&p| exe_path(p)).collect();
    let mut walk = Walk {
        pids,
        exes,
        seen: HashMap::new(),
        found: Vec::new(),
    };
    // SAFETY: walk outlives the synchronous EnumWindows call.
    unsafe {
        let _ = EnumWindows(Some(walk_window), LPARAM(&mut walk as *mut Walk as isize));
    }
    walk.found
}

/// XInput's dead zones: smaller stick or trigger moves are noise.
const STICK_DEAD: i32 = 7849;
const TRIGGER_DEAD: i32 = 30;

/// Gamepads (XInput, up to 4), to see whether one was played since the last look:
/// Windows' last-input time counts only keys and the mouse.
#[derive(Default)]
pub struct Gamepads {
    last: [Option<(u32, XINPUT_GAMEPAD)>; 4],
}

impl Gamepads {
    pub fn new() -> Gamepads {
        let mut g = Gamepads::default();
        g.moved();
        g
    }

    /// A gamepad was played since the last call: its state changed (XInput's packet number)
    /// and it moved past its dead zones, or it is held off rest (a button down, a stick or a
    /// trigger pushed): calls come seconds apart, so a held stick counts too.
    pub fn moved(&mut self) -> bool {
        let mut moved = false;
        for (i, last) in self.last.iter_mut().enumerate() {
            let mut st = XINPUT_STATE::default();
            // SAFETY: an XINPUT_STATE to fill; 0 = connected.
            let now = (unsafe { XInputGetState(i as u32, &mut st) } == 0)
                .then_some((st.dwPacketNumber, st.Gamepad));
            if let (Some((p0, g0)), Some((p1, g1))) = (*last, now)
                && p0 != p1
                && (differs(&g0, &g1) || held(&g1))
            {
                moved = true;
            }
            *last = now;
        }
        moved
    }
}

/// A button down, or a stick or a trigger pushed past its dead zone.
fn held(g: &XINPUT_GAMEPAD) -> bool {
    differs(g, &XINPUT_GAMEPAD::default())
}

fn differs(a: &XINPUT_GAMEPAD, b: &XINPUT_GAMEPAD) -> bool {
    let far = |x: i16, y: i16, dead: i32| (i32::from(x) - i32::from(y)).abs() > dead;
    a.wButtons != b.wButtons
        || far(a.sThumbLX, b.sThumbLX, STICK_DEAD)
        || far(a.sThumbLY, b.sThumbLY, STICK_DEAD)
        || far(a.sThumbRX, b.sThumbRX, STICK_DEAD)
        || far(a.sThumbRY, b.sThumbRY, STICK_DEAD)
        || far(a.bLeftTrigger.into(), b.bLeftTrigger.into(), TRIGGER_DEAD)
        || far(a.bRightTrigger.into(), b.bRightTrigger.into(), TRIGGER_DEAD)
}
