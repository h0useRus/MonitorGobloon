//! Monitor Gobloon's panel: one small window next to the tray icon with every screen and
//! the settings. A process of its own, started by the tray and gone when closed (a
//! click elsewhere, Esc, or the tray icon again), so egui's memory is freed. The tray owns the
//! screens: the panel shows its status and sends it commands. Settings are saved on every
//! change and the tray is told to read them again.

// Release builds run without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about_view;
mod demo;
mod screens_view;
mod settings_view;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32, RichText, Vec2};
use gob_i18n::I18n;
use gob_ui::{Palette, Palettes, Reveal, RevealFrom, icon as glyph};
use mg_app::{APP_NAME, icon};
use mg_core::ipc::{Command, Status};
use mg_core::{Settings, Theme};

/// Goblin green, as the other Gobloon apps.
const PALETTES: Palettes = Palettes {
    dark: Palette {
        accent: Color32::from_rgb(0x8c, 0xc8, 0x2c),
        panel: Color32::from_rgb(0x1b, 0x1d, 0x22),
        window: Color32::from_rgb(0x23, 0x26, 0x2c),
        faint: Color32::from_rgb(0x2a, 0x2d, 0x34),
    },
    light: Palette {
        accent: Color32::from_rgb(0x6f, 0x9e, 0x1e),
        panel: Color32::from_rgb(0xf4, 0xf5, 0xf7),
        window: Color32::from_rgb(0xff, 0xff, 0xff),
        faint: Color32::from_rgb(0xe8, 0xea, 0xee),
    },
};

/// The Gobloon green, as `[r, g, b]` (the dark theme's accent).
pub const DEFAULT_ACCENT: [u8; 3] = [0x8c, 0xc8, 0x2c];

/// How much darker the light theme's accent is than the dark one's (on white it needs more
/// contrast), as the green has.
const LIGHT_SHADE: f32 = 0.8;

/// The palettes with the accent the user picked, as Joystick Gobloon does.
pub fn palettes(accent: Option<[u8; 3]>) -> Palettes {
    let mut p = PALETTES;
    if let Some([r, g, b]) = accent {
        p.dark.accent = Color32::from_rgb(r, g, b);
        let darker = |c: u8| (f32::from(c) * LIGHT_SHADE).round() as u8;
        p.light.accent = Color32::from_rgb(darker(r), darker(g), darker(b));
    }
    p
}

/// Colours and theme from the settings.
pub fn apply_style(ctx: &egui::Context, settings: &Settings) {
    gob_ui::apply(
        ctx,
        &palettes(settings.accent),
        theme_preference(settings.theme),
    );
}

/// The panel's width in points; its height follows the screen.
const WIDTH: f32 = 400.0;
/// Before the first status: the window then fits its content.
const START_HEIGHT: f32 = 300.0;
const MIN_HEIGHT: f32 = 200.0;
/// Every settings tab has this height, so switching tabs never resizes the panel. A tab taller than
/// that (a longer translation) makes all of them grow, until the panel closes.
const SETTINGS_HEIGHT: f32 = 680.0;
/// Without the tray's first status by then, the panel shows that the tray does not run.
const TRAY_WAIT: f64 = 1.5;

/// Where the panel sits (logical pixels): it grows from the edge next to the taskbar.
#[derive(Clone, Copy)]
pub struct Place {
    x: f32,
    /// The work area's top and bottom, less a margin.
    top: f32,
    bottom: f32,
    /// The taskbar is at the top: the panel hangs from `top`.
    from_top: bool,
    /// False: a normal window (the demo), only its size changes.
    positioned: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Screens,
    Hotkeys,
    General,
    About,
}

/// What the listener thread hands over.
#[derive(Default)]
struct Inbox {
    status: Option<Status>,
    close: bool,
}

pub struct App {
    pub i18n: I18n,
    pub settings: Settings,
    dir: PathBuf,
    pub view: View,
    pub logo: egui::TextureHandle,
    inbox: Arc<Mutex<Inbox>>,
    pub status: Option<Status>,
    /// Sample screens, no tray (MONITOR_GOBLOON_DEMO=1, for screenshots).
    pub demo: bool,
    /// The panel had the focus once: losing it now closes the panel.
    focused_once: bool,
    /// Index into Action::all() of the hotkey being recorded.
    pub recording: Option<usize>,
    /// Screens whose sleep options are unfolded.
    pub open_options: std::collections::HashSet<String>,
    pub autostart: bool,
    /// The accent changed while the picker is being dragged: saved once the mouse is let go.
    pub accent_unsaved: bool,
    place: Place,
    /// The inner height last asked for.
    height: f32,
    /// The settings tabs' height: the tallest one shown so far.
    settings_height: f32,
    /// This frame's scroll area: its visible height and its content's height.
    pub fit: Option<(f32, f32)>,
    /// The panel stays see-through until its content is in and fitted, then slides in from the
    /// taskbar: starting up and the first resize are not seen.
    reveal: Reveal,
    /// The box asking for a star on GitHub.
    star: gob_ui::StarPrompt,
    /// The window, hidden from view (cloaked) until the entrance starts.
    window: Option<isize>,
}

fn theme_preference(theme: Theme) -> egui::ThemePreference {
    match theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    }
}

/// Debug builds open the view named in `MONITOR_GOBLOON_VIEW` (screens | hotkeys | general | about),
/// to check a view by screenshot without clicking.
fn start_view() -> View {
    let wanted = std::env::var("MONITOR_GOBLOON_VIEW").ok();
    if std::env::args().any(|a| a == "--settings") {
        return View::General;
    }
    match wanted.as_deref() {
        Some("hotkeys") if cfg!(debug_assertions) => View::Hotkeys,
        Some("general") if cfg!(debug_assertions) => View::General,
        Some("about") if cfg!(debug_assertions) => View::About,
        _ => View::Screens,
    }
}

/// Asks for a star on GitHub. The demo never does, except for a screenshot: debug builds show the
/// box at once with `MONITOR_GOBLOON_VIEW=star`.
fn star_prompt(demo: bool, dir: Option<PathBuf>) -> gob_ui::StarPrompt {
    if !demo {
        return gob_ui::StarPrompt::new(dir);
    }
    if cfg!(debug_assertions) && std::env::var("MONITOR_GOBLOON_VIEW").is_ok_and(|v| v == "star") {
        return gob_ui::StarPrompt::preview();
    }
    gob_ui::StarPrompt::new(None)
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, demo: bool, place: Place) -> Self {
        let dir = mg_app::data_dir();
        let settings = mg_app::load_settings(&dir);
        let i18n = mg_app::i18n(&settings.language);
        let mut fonts = egui::FontDefinitions::default();
        gob_ui::add_icon_font(&mut fonts);
        cc.egui_ctx.set_fonts(fonts);
        apply_style(&cc.egui_ctx, &settings);
        let small = icon::logo(false);
        let logo = cc.egui_ctx.load_texture(
            "logo",
            egui::ColorImage::from_rgba_unmultiplied([small.size as usize; 2], &small.rgba),
            egui::TextureOptions::LINEAR,
        );
        let window = window_id(cc);
        if let Some(w) = window {
            mg_platform::cloak(w, true);
        }
        let inbox: Arc<Mutex<Inbox>> = Arc::default();
        let status = if demo {
            Some(demo::status())
        } else {
            let ctx = cc.egui_ctx.clone();
            let shared = inbox.clone();
            let listening =
                mg_platform::ipc::listen(mg_platform::ipc::panel_class(), move |text| {
                    if let Ok(mut b) = shared.lock() {
                        if text == "close" {
                            b.close = true;
                        } else if let Some(s) = Status::from_json(&text) {
                            b.status = Some(s);
                        }
                    }
                    ctx.request_repaint();
                });
            if !listening {
                log::warn!("panel listener not started");
            }
            None
        };
        let star = star_prompt(demo, Some(dir.clone()));
        let app = App {
            star,
            i18n,
            settings,
            dir,
            view: start_view(),
            logo,
            inbox,
            status,
            demo,
            focused_once: false,
            recording: None,
            open_options: Default::default(),
            autostart: mg_platform::autostart(),
            accent_unsaved: false,
            place,
            height: START_HEIGHT.min(place.bottom - place.top),
            settings_height: SETTINGS_HEIGHT,
            fit: None,
            reveal: Reveal::new(
                if place.from_top {
                    RevealFrom::Above
                } else {
                    RevealFrom::Below
                },
                mg_platform::animations(),
            ),
            window,
        };
        if !demo {
            app.send(&Command::Hello);
        }
        app
    }

    /// To the tray; false when it does not run.
    pub fn send(&self, c: &Command) -> bool {
        self.demo || mg_platform::ipc::send(&mg_platform::ipc::tray_class(), &c.to_json())
    }

    /// Saves settings.gob and tells the tray.
    pub fn save(&mut self) {
        if self.demo {
            return;
        }
        if let Err(e) = mg_app::save_settings(&self.dir, &self.settings) {
            log::warn!("settings not saved: {e}");
        }
        self.send(&Command::Reload);
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.set_min_height(gob_ui::TOOLBAR_BUTTON);
            if self.view == View::Screens {
                ui.add(egui::Image::new(&self.logo).fit_to_exact_size(Vec2::splat(24.0)));
                ui.label(RichText::new(APP_NAME).size(15.0).strong());
            } else {
                if gob_ui::icon_button(ui, true, glyph::ARROW_LEFT, &self.i18n.tr("panel-back"))
                    .clicked()
                {
                    self.view = View::Screens;
                }
                ui.label(
                    RichText::new(self.i18n.tr("panel-settings"))
                        .size(15.0)
                        .strong(),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let settings = self.view != View::Screens;
                if gob_ui::icon_toggle(ui, settings, glyph::GEAR, &self.i18n.tr("panel-settings"))
                    .clicked()
                {
                    self.view = if settings {
                        View::Screens
                    } else {
                        View::General
                    };
                }
                if self.view == View::Screens && self.status.is_some() {
                    let wake = format!(
                        "{} · {}",
                        self.i18n.tr("panel-wake-all"),
                        self.settings.hotkey(mg_core::Action::WakeAll)
                    );
                    if gob_ui::icon_button(ui, true, glyph::SUN_HORIZON, &wake).clicked() {
                        self.send(&Command::WakeAll);
                    }
                    let others = format!(
                        "{} · {}",
                        self.i18n.tr("panel-sleep-others"),
                        self.settings.hotkey(mg_core::Action::SleepOthers)
                    );
                    if gob_ui::icon_button(ui, true, glyph::MOON_STARS, &others).clicked() {
                        self.send(&Command::SleepOthers);
                    }
                }
                // Support development (PayPal), as on the About page.
                let tip = format!(
                    "{} · {}",
                    self.i18n.tr("about-support"),
                    self.i18n.tr("about-support-tip")
                );
                if gob_ui::icon_button(ui, true, glyph::HEART, &tip).clicked() {
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab(about_view::DONATE_URL));
                }
            });
        });
    }

    fn footer(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(s) = &self.status {
                let u = s.usage;
                let text = self.i18n.trf(
                    "panel-usage",
                    &[
                        (
                            "mem",
                            format!("{:.1}", u.memory as f64 / 1_048_576.0).into(),
                        ),
                        (
                            "cpu",
                            format!("{}.{}", u.cpu_tenths / 10, u.cpu_tenths % 10).into(),
                        ),
                    ],
                );
                let own = mg_platform::process_usage().0;
                let tip = self.i18n.trf(
                    "panel-usage-tip",
                    &[("panel", format!("{:.0}", own as f64 / 1_048_576.0).into())],
                );
                ui.label(RichText::new(text).small().weak())
                    .on_hover_text(tip);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("v{}", mg_app::VERSION))
                        .small()
                        .weak(),
                );
            });
        });
    }

    /// Tall enough for everything, so nothing scrolls, up to the height of the screen; then the
    /// content scrolls inside. The settings tabs share one height. Grows away from the taskbar.
    /// True when the window already has the size this frame was laid out for.
    fn fit_content(&mut self, ctx: &egui::Context) -> bool {
        let Some((visible, content)) = self.fit.take() else {
            return false;
        };
        let max = (self.place.bottom - self.place.top).floor();
        // From the window's real height: a resize asked for may not have landed yet.
        let now = ctx.viewport_rect().height();
        let mut wanted = (now - visible + content).ceil();
        if self.view != View::Screens {
            wanted = wanted.max(self.settings_height);
            // Kept only once everything fits: until then a scroll bar takes some width, and texts
            // wrapped by it would leave all tabs too tall.
            if content <= visible {
                self.settings_height = wanted;
            }
        }
        let wanted = wanted.clamp(MIN_HEIGHT.min(max), max);
        if (wanted - self.height).abs() < 1.0 {
            return (now - self.height).abs() < 1.0;
        }
        self.height = wanted;
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(WIDTH, wanted)));
        if self.place.positioned {
            let y = if self.place.from_top {
                self.place.top
            } else {
                self.place.bottom - wanted
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                self.place.x,
                y,
            )));
        }
        false
    }

    /// Starts the entrance once the content is in (the tray's status, or long enough without
    /// it) and the window fits it.
    fn reveal_when_ready(&mut self, ctx: &egui::Context, fitted: bool) {
        if self.reveal.started() {
            return;
        }
        let time = ctx.input(|i| i.time);
        let waiting = self.view == View::Screens && self.status.is_none() && !self.demo;
        if (fitted && !waiting) || time > TRAY_WAIT {
            log::debug!("panel shown {:.0} ms after start", time * 1000.0);
            self.reveal.start(ctx);
            if let Some(w) = self.window {
                mg_platform::cloak(w, false);
            }
        } else {
            // The tray's status and a resize repaint by themselves; this only catches the
            // timeout and a resize that landed without one.
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }

    /// Once the entrance is over: asks for a star on GitHub, a week after the first use.
    fn ask_for_star(&mut self, ctx: &egui::Context) {
        let texts = gob_ui::StarTexts {
            title: &self.i18n.tr("star-title"),
            text: &self.i18n.tr("star-text"),
            star: &self.i18n.tr("star-open"),
            later: &self.i18n.tr("star-later"),
        };
        // Above the footer.
        self.star.show(ctx, 28.0, about_view::REPO_URL, &texts);
    }

    fn no_tray(&mut self, ui: &mut egui::Ui) {
        ui.add_space(gob_ui::SPACE_XL);
        ui.vertical_centered(|ui| {
            ui.label(self.i18n.tr("panel-no-tray"));
            ui.add_space(gob_ui::SPACE_M);
            if ui
                .button(format!("{}  {}", glyph::PLAY, self.i18n.tr("panel-start")))
                .clicked()
                && let Some(exe) = mg_app::exe_dir().map(|d| d.join(mg_app::TRAY_EXE))
            {
                mg_platform::run(&exe.to_string_lossy(), None);
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        if let Ok(mut b) = self.inbox.lock() {
            if let Some(s) = b.status.take() {
                self.status = Some(s);
            }
            if b.close {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        // A click elsewhere closes the panel, as the system's flyouts do.
        match ctx.input(|i| i.viewport().focused) {
            Some(true) => self.focused_once = true,
            Some(false) if self.focused_once && !self.demo => {
                // Say Bye now, not at exit: the click on the tray icon that took the focus
                // must find the panel closing, or the tray opens it again.
                self.focused_once = false;
                self.send(&Command::Bye);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close)
            }
            _ => {}
        }
        if self.recording.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let frame = egui::Frame::central_panel(root.style())
            .inner_margin(egui::Margin::same(gob_ui::SPACE_M as i8));
        let entrance = self.reveal.frame(&ctx);
        entrance.show(root, |root| {
            egui::CentralPanel::default().frame(frame).show(root, |ui| {
                self.header(ui);
                ui.add_space(gob_ui::SPACE_XS);
                egui::Panel::bottom("footer")
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        ui.separator();
                        self.footer(ui);
                    });
                match self.view {
                    View::Screens => {
                        if self.status.is_none() && !self.demo {
                            // The tray answers Hello within a moment; without one it does not run.
                            if ctx.input(|i| i.time) > TRAY_WAIT {
                                self.no_tray(ui);
                            } else {
                                ctx.request_repaint_after(std::time::Duration::from_millis(200));
                            }
                        } else {
                            screens_view::show(self, ui);
                        }
                    }
                    View::Hotkeys | View::General | View::About => settings_view::show(self, ui),
                }
            });
        });
        let fitted = self.fit_content(&ctx);
        self.reveal_when_ready(&ctx, fitted);
        if entrance.progress() >= 1.0 {
            self.ask_for_star(&ctx);
        }
    }

    /// See-through until the content paints itself (see `reveal`).
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Reveal::CLEAR
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.recording.is_some() {
            self.send(&Command::PauseHotkeys { on: false });
        }
        if !self.demo {
            self.send(&Command::Bye);
        }
    }
}

/// The native window's id, for mg-platform.
fn window_id(cc: &eframe::CreationContext<'_>) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match cc.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

/// `--at x,y`: where the tray icon is (physical pixels).
fn anchor() -> Option<(i32, i32)> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--at")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.split_once(','))
        .and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)))
}

fn main() -> eframe::Result {
    let demo = std::env::var("MONITOR_GOBLOON_DEMO").is_ok_and(|v| v == "1");
    if !demo && !mg_platform::single_instance("panel") {
        // The tray toggles the panel; a stray second start just closes the first.
        mg_platform::ipc::send(&mg_platform::ipc::panel_class(), "close");
        return Ok(());
    }
    let dir = mg_app::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    mg_app::logfile::init(&dir, "MonitorGobloonPanel");

    // Above the tray icon, inside the work area of its screen.
    let at = anchor();
    let (ax, ay) = at.unwrap_or_else(mg_platform::cursor);
    let (work, _, scale) = mg_platform::work_area_at(ax, ay);
    let w = (WIDTH * scale) as i32;
    let margin = (12.0 * scale) as i32;
    let left = work.x + margin;
    let x = (ax - w / 2).clamp(left, (work.x + work.w - w - margin).max(left));
    let place = Place {
        x: x as f32 / scale,
        top: (work.y + margin) as f32 / scale,
        bottom: (work.y + work.h - margin) as f32 / scale,
        // The taskbar at the top puts the panel below it.
        from_top: ay < work.y + work.h / 2,
        positioned: !demo || at.is_some(),
    };
    let height = START_HEIGHT.min(place.bottom - place.top);
    let y = if place.from_top {
        place.top
    } else {
        place.bottom - height
    };

    let small = icon::logo(false);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_inner_size([WIDTH, height])
        .with_resizable(false)
        // The entrance: see-through until the content is ready (App::reveal).
        .with_transparent(true)
        .with_icon(egui::IconData {
            rgba: small.rgba,
            width: small.size,
            height: small.size,
        });
    // The demo opens as a normal window, unless placed like the real panel.
    if place.positioned {
        viewport = viewport
            .with_decorations(false)
            .with_always_on_top()
            .with_taskbar(false)
            .with_position([place.x, y]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, demo, place)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_accent_is_the_green() {
        let [r, g, b] = DEFAULT_ACCENT;
        assert_eq!(PALETTES.dark.accent, Color32::from_rgb(r, g, b));
        assert_eq!(palettes(None), PALETTES);
    }

    #[test]
    fn picked_accent_is_darker_in_the_light_theme() {
        let p = palettes(Some([200, 100, 50]));
        assert_eq!(p.dark.accent, Color32::from_rgb(200, 100, 50));
        assert_eq!(p.light.accent, Color32::from_rgb(160, 80, 40));
        assert_eq!(p.dark.panel, PALETTES.dark.panel);
    }
}
