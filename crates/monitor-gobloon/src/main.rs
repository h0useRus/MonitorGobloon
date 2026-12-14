#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Monitor Gobloon's background process: the tray icon, and the owner of every screen. It
//! sleeps screens (a black overlay, or the monitor's standby over DDC/CI), runs the colour
//! filter, hotkeys and auto-sleep, and checks each screen's signal. No UI library here: the
//! panel (MonitorGobloonPanel.exe, egui + gob-ui) is a separate process started from the tray
//! and gone when closed.
//!
//! Main thread: the tray, a hidden window and the Windows message loop (mg-platform looper).
//! `mg-ddc` thread: DDC/CI (worker.rs). Nothing polls: a timer runs only while auto-sleep is on
//! for some screen (every 5 s) or the panel is open (every second).

mod screens;
mod worker;

use anyhow::Result;
use mg_app::icon::{self, Look};
use mg_platform::looper::{Event, Host};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::screens::App;

fn tray_icon(look: Look, warn: bool) -> Icon {
    let img = icon::tray(look, warn, mg_platform::tray_icon_size());
    Icon::from_rgba(img.rgba, img.size, img.size).expect("square RGBA")
}

fn main() {
    mg_platform::dpi_aware();
    let dir = mg_app::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    mg_app::logfile::init(&dir, "MonitorGobloon");
    if !mg_platform::single_instance("tray") {
        log::info!("already running");
        // A second start opens the panel of the running copy.
        open_panel(None);
        return;
    }
    log::info!("start, version {}", mg_app::VERSION);
    if let Err(e) = run(dir) {
        log::error!("tray failed: {e:#}");
    }
    log::info!("exit");
}

/// Starts the panel next to the tray icon (`at`: the icon's top centre), or closes it when it
/// is open.
pub fn open_panel(at: Option<(i32, i32)>) {
    if mg_platform::ipc::send(&mg_platform::ipc::panel_class(), "close") {
        return;
    }
    let Some(exe) = mg_app::exe_dir().map(|d| d.join(mg_app::PANEL_EXE)) else {
        return;
    };
    if !exe.exists() {
        log::warn!("{} not found next to the tray exe", mg_app::PANEL_EXE);
        return;
    }
    let (x, y) = at.unwrap_or_else(mg_platform::cursor);
    mg_platform::allow_foreground();
    mg_platform::run(&exe.to_string_lossy(), Some(&format!("--at {x},{y}")));
}

struct Menus {
    others: MenuItem,
    wake: MenuItem,
    off: CheckMenuItem,
    red: CheckMenuItem,
    warm: CheckMenuItem,
    settings: MenuItem,
    quit: MenuItem,
}

impl Menus {
    fn new(i18n: &gob_i18n::I18n) -> Menus {
        Menus {
            others: MenuItem::new(i18n.tr("tray-sleep-others"), true, None),
            wake: MenuItem::new(i18n.tr("tray-wake-all"), true, None),
            off: CheckMenuItem::new(i18n.tr("filter-off"), true, false, None),
            red: CheckMenuItem::new(i18n.tr("filter-red"), true, false, None),
            warm: CheckMenuItem::new(i18n.tr("filter-warm"), true, false, None),
            settings: MenuItem::new(i18n.tr("tray-settings"), true, None),
            quit: MenuItem::new(i18n.tr("tray-exit"), true, None),
        }
    }

    fn retitle(&self, i18n: &gob_i18n::I18n) {
        self.others.set_text(i18n.tr("tray-sleep-others"));
        self.wake.set_text(i18n.tr("tray-wake-all"));
        self.off.set_text(i18n.tr("filter-off"));
        self.red.set_text(i18n.tr("filter-red"));
        self.warm.set_text(i18n.tr("filter-warm"));
        self.settings.set_text(i18n.tr("tray-settings"));
        self.quit.set_text(i18n.tr("tray-exit"));
    }
}

fn run(dir: std::path::PathBuf) -> Result<()> {
    let host = Host::new(&mg_platform::ipc::tray_class())?;
    let mut app = App::new(dir, &host);
    mg_platform::init_toasts(mg_app::APP_NAME);

    let menus = Menus::new(&app.i18n);
    let menu = Menu::new();
    menu.append_items(&[
        &menus.others,
        &menus.wake,
        &PredefinedMenuItem::separator(),
        &menus.off,
        &menus.red,
        &menus.warm,
        &PredefinedMenuItem::separator(),
        &menus.settings,
        &menus.quit,
    ])?;
    let (look, warn) = app.look();
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(tray_icon(look, warn))
        .with_tooltip(app.tooltip())
        .build()?;
    let mut shown = (look, warn);
    let mut tooltip = app.tooltip();
    let mut language = app.settings.language.clone();

    host.run(|event| {
        if event == Event::Pumped {
            while let Ok(e) = MenuEvent::receiver().try_recv() {
                let id = e.id();
                if id == menus.others.id() {
                    app.sleep_others();
                } else if id == menus.wake.id() {
                    app.wake_all();
                } else if id == menus.off.id() {
                    app.set_filter(mg_core::Filter::Off);
                } else if id == menus.red.id() {
                    app.set_filter(mg_core::Filter::Red);
                } else if id == menus.warm.id() {
                    app.set_filter(mg_core::Filter::Warm);
                } else if id == menus.settings.id() {
                    open_panel(None);
                } else if id == menus.quit.id() {
                    mg_platform::looper::quit();
                }
            }
            while let Ok(e) = TrayIconEvent::receiver().try_recv() {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    rect,
                    ..
                } = e
                {
                    let x = rect.position.x as i32 + rect.size.width as i32 / 2;
                    let y = rect.position.y as i32;
                    if !app.panel_just_closed() {
                        open_panel(Some((x, y)));
                    }
                }
            }
        } else {
            app.handle(event);
        }
        // What the tray shows follows the app's state.
        let now = app.look();
        if now != shown {
            let _ = tray.set_icon(Some(tray_icon(now.0, now.1)));
            shown = now;
        }
        let tip = app.tooltip();
        if tip != tooltip {
            let _ = tray.set_tooltip(Some(&tip));
            tooltip = tip;
        }
        let f = app.settings.filter;
        menus.off.set_checked(f == mg_core::Filter::Off);
        menus.red.set_checked(f == mg_core::Filter::Red);
        menus.warm.set_checked(f == mg_core::Filter::Warm);
        if app.settings.language != language {
            language = app.settings.language.clone();
            menus.retitle(&app.i18n);
        }
    });
    app.shutdown();
    drop(tray);
    Ok(())
}
