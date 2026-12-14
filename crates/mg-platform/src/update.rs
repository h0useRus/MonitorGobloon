//! Updates: the Inno Setup installer (installed copies) and the portable zip.

use std::path::Path;
use std::time::Duration;

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR};

/// Copies installed by the setup have its uninstaller next to the exe.
pub fn installed_copy(exe_dir: &Path) -> bool {
    exe_dir.join("unins000.exe").exists()
}

/// The end of the release file name this copy updates from.
pub fn update_asset(installed: bool) -> &'static str {
    if installed {
        "-setup.exe"
    } else {
        "-portable.zip"
    }
}

/// Runs the new installer silently; it waits for the tray to exit and starts the new one
/// (`/UPDATE=1`). It installs for the user, without administrator rights.
pub fn run_installer(setup: &Path) -> Result<(), String> {
    let params = "/SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /UPDATE=1";
    let (file, params) = (HSTRING::from(setup.as_os_str()), HSTRING::from(params));
    // SAFETY: the strings outlive the call.
    let h = unsafe {
        ShellExecuteW(
            None,
            &HSTRING::from("open"),
            &file,
            &params,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Values above 32 mean success.
    if h.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!(
            "could not start the installer (code {})",
            h.0 as isize
        ))
    }
}

/// Waits (at most `timeout`) for process `pid` to exit.
pub fn wait_for_process(pid: u32, timeout: Duration) {
    // SAFETY: the handle is closed after the wait.
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(h, timeout.as_millis().min(u128::from(u32::MAX)) as u32);
            let _ = CloseHandle(h);
        }
    }
}
