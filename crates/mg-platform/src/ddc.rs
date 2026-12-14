//! DDC/CI: the monitor's own controls over the video cable (dxva2). Every call talks to the
//! monitor and takes tens of milliseconds: call these from a worker thread only.

use windows::Win32::Devices::Display::{
    CapabilitiesRequestAndCapabilitiesReply, DestroyPhysicalMonitors, GetCapabilitiesStringLength,
    GetNumberOfPhysicalMonitorsFromHMONITOR, GetPhysicalMonitorsFromHMONITOR,
    GetVCPFeatureAndVCPFeatureReply, PHYSICAL_MONITOR, SetVCPFeature,
};
use windows::Win32::Graphics::Gdi::HMONITOR;

/// The physical monitors behind one HMONITOR (one, unless screens are cloned).
pub struct Monitor {
    handles: Vec<PHYSICAL_MONITOR>,
}

// SAFETY: physical monitor handles may be used from any thread, one call at a time.
unsafe impl Send for Monitor {}

impl Monitor {
    pub fn open(hmonitor: isize) -> Option<Monitor> {
        let m = HMONITOR(hmonitor as *mut _);
        let mut n = 0u32;
        // SAFETY: plain queries; the array is as long as Windows said.
        unsafe {
            GetNumberOfPhysicalMonitorsFromHMONITOR(m, &mut n).ok()?;
            if n == 0 {
                return None;
            }
            let mut handles = vec![PHYSICAL_MONITOR::default(); n as usize];
            GetPhysicalMonitorsFromHMONITOR(m, &mut handles).ok()?;
            Some(Monitor { handles })
        }
    }

    /// The capabilities string (slow: up to a second or two).
    pub fn capabilities(&self) -> Option<String> {
        let h = self.handles.first()?.hPhysicalMonitor;
        let mut len = 0u32;
        // SAFETY: the buffer is as long as the monitor said.
        unsafe {
            if GetCapabilitiesStringLength(h, &mut len) == 0 || len == 0 {
                return None;
            }
            let mut buf = vec![0u8; len as usize];
            if CapabilitiesRequestAndCapabilitiesReply(h, &mut buf) == 0 {
                return None;
            }
            let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
            Some(String::from_utf8_lossy(&buf[..end]).into_owned())
        }
    }

    /// (current, maximum) of a VCP code.
    pub fn get(&self, code: u8) -> Option<(u32, u32)> {
        let h = self.handles.first()?.hPhysicalMonitor;
        let (mut cur, mut max) = (0u32, 0u32);
        // SAFETY: out values only.
        (unsafe { GetVCPFeatureAndVCPFeatureReply(h, code, None, &mut cur, Some(&mut max)) } != 0)
            .then_some((cur, max))
    }

    /// Sets a VCP code on every physical monitor behind the screen.
    pub fn set(&self, code: u8, value: u32) -> bool {
        let mut ok = false;
        for m in &self.handles {
            // SAFETY: a handle this struct owns.
            ok |= unsafe { SetVCPFeature(m.hPhysicalMonitor, code, value) } != 0;
        }
        ok
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        // SAFETY: the handles came from GetPhysicalMonitorsFromHMONITOR.
        unsafe {
            let _ = DestroyPhysicalMonitors(&self.handles);
        }
    }
}
