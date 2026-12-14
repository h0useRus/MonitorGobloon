//! The screens: names, connectors, positions, refresh rate and colour depth now and at best,
//! HDR; and which screen the user works on (pointer, foreground window, last input).

use mg_core::edid;
use mg_core::ipc::Port;
use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
    DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_DEVICE_INFO_HEADER,
    DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO,
    DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EXTERNAL,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_USB_TUNNEL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DVI,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HD15, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HDMI,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS,
    DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE,
    DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME, DisplayConfigGetDeviceInfo,
    DisplayConfigSetDeviceInfo, GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS,
    QueryDisplayConfig,
};
use windows::Win32::Foundation::{ERROR_SUCCESS, LPARAM, LUID, RECT};
use windows::Win32::Graphics::Gdi::{
    CDS_UPDATEREGISTRY, ChangeDisplaySettingsExW, DEVMODEW, DISP_CHANGE_SUCCESSFUL,
    ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_FLAGS, ENUM_DISPLAY_SETTINGS_MODE,
    EnumDisplayMonitors, EnumDisplaySettingsExW, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_BINARY, RegGetValueW};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetDesktopWindow, GetForegroundWindow, GetShellWindow, GetWindowRect,
    MONITORINFOF_PRIMARY,
};
use windows::core::{BOOL, HSTRING, PCWSTR};

use crate::sys::{Rect, from_wide, wide};

// Windows 11 24H2 split HDR from "advanced colour" (which now also means automatic colour
// management on SDR screens): HDR is read and set with these newer packets, missing from the
// windows crate's metadata. The older ones stay as the fallback for earlier Windows.
const GET_ADVANCED_COLOR_INFO_2: i32 = 15;
const SET_HDR_STATE: i32 = 16;
/// DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR.
const COLOR_MODE_HDR: i32 = 2;

#[repr(C)]
#[derive(Default)]
struct AdvancedColorInfo2 {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    /// Bit 4: HDR supported, bit 5: HDR switched on by the user.
    flags: u32,
    color_encoding: i32,
    bits_per_color_channel: u32,
    active_color_mode: i32,
}

#[repr(C)]
#[derive(Default)]
struct SetHdrState {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    /// Bit 0: enable HDR.
    enable: u32,
}

/// One active screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Display {
    /// The monitor's device path (stable per monitor and connector); the GDI name without one.
    pub key: String,
    /// `\\.\DISPLAY1`.
    pub gdi: String,
    /// Windows' display number.
    pub number: u8,
    pub name: String,
    pub port: Port,
    pub rect: Rect,
    pub primary: bool,
    pub hz: u32,
    pub best_hz: u32,
    pub bits: Option<u8>,
    pub best_bits: Option<u8>,
    pub encoding: Option<mg_core::ipc::Encoding>,
    pub hdr_supported: bool,
    pub hdr_on: bool,
    /// HMONITOR, for DDC/CI.
    pub hmonitor: isize,
    adapter: (u32, i32),
    target: u32,
}

fn header<T>(
    kind: windows::Win32::Devices::Display::DISPLAYCONFIG_DEVICE_INFO_TYPE,
    adapter: LUID,
    id: u32,
) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
    DISPLAYCONFIG_DEVICE_INFO_HEADER {
        r#type: kind,
        size: size_of::<T>() as u32,
        adapterId: adapter,
        id,
    }
}

fn port(tech: i32) -> Port {
    match tech {
        t if t == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EXTERNAL.0 => Port::DisplayPort,
        t if t == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_USB_TUNNEL.0 => Port::UsbC,
        t if t == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HDMI.0 => Port::Hdmi,
        t if t == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DVI.0 => Port::Dvi,
        t if t == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HD15.0 => Port::Vga,
        t if t == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL.0
            || t == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED.0
            || t == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS.0 =>
        {
            Port::Internal
        }
        _ => Port::Other,
    }
}

/// The EDID Windows keeps for a monitor device path
/// (`\\?\DISPLAY#DELA1F8#5&2a2d&0&UID4353#{guid}` -> `Enum\DISPLAY\DELA1F8\5&2a2d&0&UID4353`).
fn edid_of(path: &str) -> Option<Vec<u8>> {
    let mut parts = path.trim_start_matches(r"\\?\").split('#');
    let (_, model, instance) = (parts.next()?, parts.next()?, parts.next()?);
    let key =
        format!(r"SYSTEM\CurrentControlSet\Enum\DISPLAY\{model}\{instance}\Device Parameters");
    let mut buf = vec![0u8; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: the buffer is as long as `len` says.
    let r = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(key),
            &HSTRING::from("EDID"),
            RRF_RT_REG_BINARY,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut len),
        )
    };
    (r == ERROR_SUCCESS).then(|| {
        buf.truncate(len as usize);
        buf
    })
}

fn modes(gdi: &str) -> (Option<DEVMODEW>, Vec<DEVMODEW>) {
    let name = wide(gdi);
    let get = |i: ENUM_DISPLAY_SETTINGS_MODE| {
        let mut dm = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        // SAFETY: a DEVMODEW with its size set.
        unsafe {
            EnumDisplaySettingsExW(
                PCWSTR(name.as_ptr()),
                i,
                &mut dm,
                ENUM_DISPLAY_SETTINGS_FLAGS(0),
            )
        }
        .as_bool()
        .then_some(dm)
    };
    let current = get(ENUM_CURRENT_SETTINGS);
    let mut all = Vec::new();
    let mut i = 0;
    while let Some(dm) = get(ENUM_DISPLAY_SETTINGS_MODE(i)) {
        all.push(dm);
        i += 1;
        if i > 2000 {
            break;
        }
    }
    (current, all)
}

/// The highest refresh rate at the current resolution, and that mode.
fn best_mode(gdi: &str) -> Option<(DEVMODEW, DEVMODEW)> {
    let (current, all) = modes(gdi);
    let current = current?;
    let best = all
        .into_iter()
        .filter(|m| m.dmPelsWidth == current.dmPelsWidth && m.dmPelsHeight == current.dmPelsHeight)
        .max_by_key(|m| m.dmDisplayFrequency)?;
    Some((current, best))
}

struct GdiMonitor {
    hmonitor: isize,
    rect: Rect,
    primary: bool,
    gdi: String,
}

unsafe extern "system" fn collect(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    // SAFETY: `data` is the Vec passed by `gdi_monitors`, alive during the enumeration.
    let list = unsafe { &mut *(data.0 as *mut Vec<GdiMonitor>) };
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: a MONITORINFOEXW with its size set.
    if unsafe { GetMonitorInfoW(m, &mut info.monitorInfo) }.as_bool() {
        list.push(GdiMonitor {
            hmonitor: m.0 as isize,
            rect: Rect::from_win(info.monitorInfo.rcMonitor),
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
            gdi: from_wide(&info.szDevice),
        });
    }
    BOOL(1)
}

fn gdi_monitors() -> Vec<GdiMonitor> {
    let mut list: Vec<GdiMonitor> = Vec::new();
    // SAFETY: the callback only writes into `list`, which outlives the call.
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut list as *mut _ as isize),
        );
    }
    list
}

/// Every active screen, ordered by display number.
pub fn displays() -> Vec<Display> {
    let monitors = gdi_monitors();
    let mut paths = vec![];
    let mut modes = vec![];
    // SAFETY: buffers sized by GetDisplayConfigBufferSizes; retried when the config changes.
    unsafe {
        for _ in 0..3 {
            let (mut np, mut nm) = (0u32, 0u32);
            if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm) != ERROR_SUCCESS
            {
                break;
            }
            paths = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
            modes = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
            let r = QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut np,
                paths.as_mut_ptr(),
                &mut nm,
                modes.as_mut_ptr(),
                None,
            );
            if r == ERROR_SUCCESS {
                paths.truncate(np as usize);
                break;
            }
            paths.clear();
        }
    }
    let mut out = Vec::new();
    for p in &paths {
        let s = &p.sourceInfo;
        let t = &p.targetInfo;
        let mut src = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            header: header::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(
                DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                s.adapterId,
                s.id,
            ),
            ..Default::default()
        };
        let mut tgt = DISPLAYCONFIG_TARGET_DEVICE_NAME {
            header: header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(
                DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                t.adapterId,
                t.id,
            ),
            ..Default::default()
        };
        let mut color = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO {
            header: header::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>(
                DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
                t.adapterId,
                t.id,
            ),
            ..Default::default()
        };
        let mut color2 = AdvancedColorInfo2 {
            header: header::<AdvancedColorInfo2>(
                windows::Win32::Devices::Display::DISPLAYCONFIG_DEVICE_INFO_TYPE(
                    GET_ADVANCED_COLOR_INFO_2,
                ),
                t.adapterId,
                t.id,
            ),
            ..Default::default()
        };
        // SAFETY: each packet starts with a header naming its own type and size.
        let (src_ok, tgt_ok, color_ok, color2_ok) = unsafe {
            (
                DisplayConfigGetDeviceInfo(&mut src.header) == 0,
                DisplayConfigGetDeviceInfo(&mut tgt.header) == 0,
                DisplayConfigGetDeviceInfo(&mut color.header) == 0,
                DisplayConfigGetDeviceInfo(&mut color2.header) == 0,
            )
        };
        if !src_ok {
            continue;
        }
        let gdi = from_wide(&src.viewGdiDeviceName);
        let Some(m) = monitors.iter().find(|m| m.gdi.eq_ignore_ascii_case(&gdi)) else {
            continue;
        };
        let path = if tgt_ok {
            from_wide(&tgt.monitorDevicePath)
        } else {
            String::new()
        };
        let mut name = if tgt_ok {
            from_wide(&tgt.monitorFriendlyDeviceName)
        } else {
            String::new()
        };
        let tech = if tgt_ok {
            tgt.outputTechnology.0
        } else {
            t.outputTechnology.0
        };
        let port = port(tech);
        if name.is_empty() {
            name = if port == Port::Internal {
                String::new()
            } else {
                gdi.trim_start_matches(r"\\.\").to_string()
            };
        }
        let (current, best) = match best_mode(&gdi) {
            Some((c, b)) => (c.dmDisplayFrequency, b.dmDisplayFrequency),
            None => (0, 0),
        };
        let hz = if t.refreshRate.Denominator > 0 {
            ((f64::from(t.refreshRate.Numerator) / f64::from(t.refreshRate.Denominator)).round())
                as u32
        } else {
            current
        };
        // SAFETY: reading the bit field of a union filled by the call above.
        let flags = if color_ok {
            unsafe { color.Anonymous.value }
        } else {
            0
        };
        let info = edid_of(&path).map(|e| edid::parse(&e)).unwrap_or_default();
        out.push(Display {
            key: if path.is_empty() { gdi.clone() } else { path },
            number: gdi.trim_start_matches(r"\\.\DISPLAY").parse().unwrap_or(0),
            gdi,
            name,
            port,
            rect: m.rect,
            primary: m.primary,
            hz,
            best_hz: best.max(hz),
            bits: (color_ok && color.bitsPerColorChannel > 0)
                .then_some(color.bitsPerColorChannel as u8),
            best_bits: info.max_bits,
            encoding: color_ok
                .then(|| mg_core::ipc::Encoding::from_windows(color.colorEncoding.0))
                .flatten(),
            hdr_supported: if color2_ok {
                color2.flags & 1 << 4 != 0
            } else {
                flags & 1 != 0
            },
            hdr_on: if color2_ok {
                color2.active_color_mode == COLOR_MODE_HDR
            } else {
                flags & 2 != 0
            },
            hmonitor: m.hmonitor,
            adapter: (t.adapterId.LowPart, t.adapterId.HighPart),
            target: t.id,
        });
    }
    out.sort_by_key(|d| d.number);
    out
}

/// HDR on or off; false when Windows refused.
pub fn set_hdr(d: &Display, on: bool) -> bool {
    let adapter = LUID {
        LowPart: d.adapter.0,
        HighPart: d.adapter.1,
    };
    let hdr = SetHdrState {
        header: header::<SetHdrState>(
            windows::Win32::Devices::Display::DISPLAYCONFIG_DEVICE_INFO_TYPE(SET_HDR_STATE),
            adapter,
            d.target,
        ),
        enable: u32::from(on),
    };
    // SAFETY: a set packet starting with its own header (Windows 11 24H2 and later).
    if unsafe { DisplayConfigSetDeviceInfo(&hdr.header) } == 0 {
        return true;
    }
    let mut packet = DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE {
        header: header::<DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE>(
            DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE,
            LUID {
                LowPart: d.adapter.0,
                HighPart: d.adapter.1,
            },
            d.target,
        ),
        ..Default::default()
    };
    packet.Anonymous.value = u32::from(on);
    // SAFETY: a set packet with its own header.
    unsafe { DisplayConfigSetDeviceInfo(&packet.header) == 0 }
}

/// Switches the screen to the highest refresh rate of its resolution.
pub fn set_best_mode(d: &Display) -> bool {
    let Some((_, mut best)) = best_mode(&d.gdi) else {
        return false;
    };
    best.dmFields |= windows::Win32::Graphics::Gdi::DM_DISPLAYFREQUENCY;
    let name = wide(&d.gdi);
    // SAFETY: a mode Windows listed for this device.
    unsafe {
        ChangeDisplaySettingsExW(
            PCWSTR(name.as_ptr()),
            Some(&best),
            None,
            CDS_UPDATEREGISTRY,
            None,
        ) == DISP_CHANGE_SUCCESSFUL
    }
}

/// Milliseconds since Windows started (wraps after 49 days) and of the last key or mouse input.
pub fn input_ticks() -> (u32, u32) {
    let mut li = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: a LASTINPUTINFO with its size set.
    unsafe {
        let _ = GetLastInputInfo(&mut li);
        (GetTickCount(), li.dwTime)
    }
}

/// The foreground window's rectangle, unless it is the desktop itself.
pub fn foreground_rect() -> Option<Rect> {
    // SAFETY: plain queries on the foreground window handle.
    unsafe {
        let w = GetForegroundWindow();
        if w.is_invalid() || w == GetDesktopWindow() || w == GetShellWindow() {
            return None;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(w, &mut class) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        if matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(w, &mut r).ok()?;
        Some(Rect::from_win(r))
    }
}
