//! What both processes share: the data folder, settings.gob, the log, the icon pictures, the
//! languages and the names of things shown in both (ports, inputs, presets).

pub mod icon;
pub mod logfile;

use std::path::{Path, PathBuf};

use gob_i18n::I18n;
use mg_core::Settings;
use mg_core::ipc::Port;

/// Product name in UI.
pub const APP_NAME: &str = "Monitor Gobloon";
pub const TRAY_EXE: &str = "MonitorGobloon.exe";
pub const PANEL_EXE: &str = "MonitorGobloonPanel.exe";

/// The version CI sets (`MONITOR_GOBLOON_VERSION`), else from git, else the crate's.
pub const VERSION: &str = env!("MONITOR_GOBLOON_VERSION");

pub const LANGUAGES: &[(&str, &str)] = &[
    ("en", include_str!("../../../lang/en.ftl")),
    ("ru", include_str!("../../../lang/ru.ftl")),
];

/// `MONITOR_GOBLOON_DATA`, else the exe's folder when a settings.gob lies there (portable), else
/// %APPDATA%\MonitorGobloon.
pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("MONITOR_GOBLOON_DATA")
        && !d.is_empty()
    {
        return PathBuf::from(d);
    }
    if let Some(exe_dir) = exe_dir()
        && exe_dir.join(mg_core::settings::FILE).exists()
    {
        return exe_dir;
    }
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("MonitorGobloon")
}

pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf))
}

/// The settings in `dir`; defaults when missing or broken (logged).
pub fn load_settings(dir: &Path) -> Settings {
    let path = dir.join(mg_core::settings::FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => Settings::parse(&text).unwrap_or_else(|e| {
            log::warn!("settings.gob is broken, using defaults: {e}");
            Settings::default()
        }),
        Err(_) => Settings::default(),
    }
}

/// Writes settings.gob through a temporary file, so a crash never leaves half a file.
pub fn save_settings(dir: &Path, s: &Settings) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join("settings.gob.tmp");
    std::fs::write(&tmp, s.to_text())?;
    std::fs::rename(tmp, dir.join(mg_core::settings::FILE))
}

/// Localization in the settings' language; empty = Windows' language. More `<code>.ftl` load
/// from `<exe>/lang/`.
pub fn i18n(language: &str) -> I18n {
    let lang_dir = exe_dir().map(|d| d.join("lang"));
    let mut i18n = I18n::new(LANGUAGES, lang_dir.as_deref());
    set_language(&mut i18n, language);
    i18n
}

pub fn set_language(i18n: &mut I18n, language: &str) {
    let code = Some(language.to_string())
        .filter(|c| !c.is_empty())
        .or_else(mg_platform::user_language)
        .unwrap_or_else(|| gob_i18n::DEFAULT_LANG.into());
    i18n.set_language(&code);
}

pub fn port_name(i18n: &I18n, port: Port) -> String {
    i18n.tr(match port {
        Port::DisplayPort => "port-dp",
        Port::Hdmi => "port-hdmi",
        Port::Dvi => "port-dvi",
        Port::Vga => "port-vga",
        Port::UsbC => "port-usbc",
        Port::Internal => "port-internal",
        Port::Other => "port-other",
    })
}

/// `DisplayPort 1`; an unknown code as `Input 0x1F`.
pub fn input_name(i18n: &I18n, value: u16) -> String {
    match mg_core::vcp::input_name(value) {
        Some((key, n)) => i18n.trf(key, &[("n", u32::from(n).into())]),
        None => i18n.trf("input-other", &[("code", format!("{value:02X}").into())]),
    }
}

/// `sRGB`, `6500 K`, `User 1`; an unknown code as `Preset 0x1F`.
pub fn preset_name(i18n: &I18n, value: u16) -> String {
    match mg_core::vcp::preset_name(value) {
        Some((key, n)) => i18n.trf(key, &[("n", u32::from(n).into())]),
        None => i18n.trf("preset-other", &[("code", format!("{value:02X}").into())]),
    }
}

/// What is below its best, one sentence each.
pub fn signal_lines(i18n: &I18n, sig: &mg_core::ipc::Signal) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some((now, best)) = sig.hz {
        lines.push(i18n.trf("signal-hz", &[("now", now.into()), ("best", best.into())]));
    }
    if let Some((now, best)) = sig.bits {
        lines.push(i18n.trf(
            "signal-bits",
            &[
                ("now", u32::from(now).into()),
                ("best", u32::from(best).into()),
            ],
        ));
    }
    if let Some(e) = sig.subsampled {
        lines.push(i18n.trf("signal-subsampled", &[("format", e.label().into())]));
    }
    lines
}

/// A screen's name for the user: its model, or "Built-in display".
pub fn screen_name(i18n: &I18n, name: &str, port: Port) -> String {
    if name.is_empty() || port == Port::Internal && name.starts_with("DISPLAY") {
        i18n.tr("screen-builtin")
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    /// egui's built-in fonts lack arrows, bullets and other symbols: they show as boxes. Icons
    /// come from the Phosphor font in code, never from the language files.
    #[test]
    fn texts_use_only_drawable_characters() {
        for (code, text) in super::LANGUAGES {
            for (n, line) in text.lines().enumerate() {
                for c in line.chars() {
                    let ok = c.is_ascii()
                        || ('\u{00A0}'..='\u{024F}').contains(&c) // Latin
                        || ('\u{0400}'..='\u{04FF}').contains(&c) // Cyrillic
                        || matches!(c, '–' | '—' | '‘' | '’' | '“' | '”' | '…' | '·' | '«' | '»');
                    assert!(ok, "{code}.ftl line {}: {c:?} has no glyph", n + 1);
                }
            }
        }
    }

    #[test]
    fn every_language_has_every_key() {
        assert_eq!(gob_i18n::check_complete(super::LANGUAGES), Ok(()));
    }

    #[test]
    fn names_without_isolation_marks() {
        let i = super::i18n("en");
        assert_eq!(super::input_name(&i, 0x0F), "DisplayPort 1");
        assert_eq!(super::preset_name(&i, 0x05), "6500 K");
        assert_eq!(super::input_name(&i, 0x55), "Input 55");
        let mut i = super::i18n("ru");
        super::set_language(&mut i, "ru");
        assert_eq!(super::input_name(&i, 0x11), "HDMI 1");
    }

    #[test]
    fn every_action_has_a_caption() {
        let i = super::i18n("en");
        for a in mg_core::Action::all() {
            let key = format!("hotkey-{}", a.id());
            let text = match a {
                mg_core::Action::SleepScreen(n) => {
                    i.trf("hotkey-sleep", &[("n", u32::from(n).into())])
                }
                _ => i.tr(&key),
            };
            assert!(!text.starts_with("hotkey-"), "{key} missing in lang/en.ftl");
        }
    }
}
