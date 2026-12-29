//! Settings: the Hotkeys tab (every action, click to record new keys), the General tab and
//! the About tab (about_view.rs).

use eframe::egui::{self, Key, RichText};
use gob_ui::icon as glyph;
use mg_core::ipc::Command;
use mg_core::{Action, Hotkey, Theme};

use crate::{App, View};

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if gob_ui::tab(
            ui,
            app.view == View::Hotkeys,
            glyph::KEYBOARD,
            &app.i18n.tr("settings-hotkeys"),
        )
        .clicked()
        {
            app.view = View::Hotkeys;
        }
        if gob_ui::tab(
            ui,
            app.view == View::General,
            glyph::SLIDERS_HORIZONTAL,
            &app.i18n.tr("settings-general"),
        )
        .clicked()
        {
            stop_recording(app);
            app.view = View::General;
        }
        if gob_ui::tab(
            ui,
            app.view == View::About,
            glyph::INFO,
            &app.i18n.tr("settings-about"),
        )
        .clicked()
        {
            stop_recording(app);
            app.view = View::About;
        }
    });
    ui.add_space(gob_ui::SPACE_S);
    let out = egui::ScrollArea::vertical()
        // Each tab scrolls on its own.
        .id_salt(app.view as u8)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            match app.view {
                View::Hotkeys => hotkeys(app, ui),
                View::About => crate::about_view::show(app, ui),
                _ => general(app, ui),
            }
            ui.add_space(gob_ui::SPACE_S);
        });
    app.fit = Some((out.inner_rect.height(), out.content_size.y));
}

fn caption(app: &App, a: Action) -> String {
    match a {
        Action::SleepScreen(n) => app.i18n.trf("hotkey-sleep", &[("n", u32::from(n).into())]),
        _ => app.i18n.tr(&format!("hotkey-{}", a.id())),
    }
}

fn stop_recording(app: &mut App) {
    if app.recording.take().is_some() {
        app.send(&Command::PauseHotkeys { on: false });
    }
}

/// The name Hotkey::parse takes for an egui key.
fn key_name(k: Key) -> Option<String> {
    let name = match k {
        Key::PageUp => "PgUp".into(),
        Key::PageDown => "PgDn".into(),
        Key::ArrowUp => "Up".into(),
        Key::ArrowDown => "Down".into(),
        Key::ArrowLeft => "Left".into(),
        Key::ArrowRight => "Right".into(),
        Key::Minus => "-".into(),
        Key::Equals | Key::Plus => "=".into(),
        Key::Comma => ",".into(),
        Key::Period => ".".into(),
        Key::Slash => "/".into(),
        Key::Backslash => "\\".into(),
        Key::Semicolon => ";".into(),
        Key::Quote => "'".into(),
        Key::Backtick => "`".into(),
        Key::OpenBracket => "[".into(),
        Key::CloseBracket => "]".into(),
        Key::Num0
        | Key::Num1
        | Key::Num2
        | Key::Num3
        | Key::Num4
        | Key::Num5
        | Key::Num6
        | Key::Num7
        | Key::Num8
        | Key::Num9 => k.name().to_string(),
        other => other.name().to_string(),
    };
    Hotkey::parse(&name).map(|_| name)
}

fn hotkeys(app: &mut App, ui: &mut egui::Ui) {
    let taken = app
        .status
        .as_ref()
        .map(|s| s.hotkeys_taken.clone())
        .unwrap_or_default();
    // Keys pressed while recording.
    if let Some(i) = app.recording {
        let events = ui.input(|inp| inp.events.clone());
        for e in events {
            let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = e
            else {
                continue;
            };
            let action = Action::all()[i];
            match key {
                Key::Escape => stop_recording(app),
                Key::Backspace => {
                    app.settings.set_hotkey(action, "");
                    stop_recording(app);
                    app.save();
                }
                _ => {
                    let Some(name) = key_name(key) else { continue };
                    let mut parts = Vec::new();
                    if modifiers.ctrl {
                        parts.push("Ctrl".to_string());
                    }
                    if modifiers.alt {
                        parts.push("Alt".to_string());
                    }
                    if modifiers.shift {
                        parts.push("Shift".to_string());
                    }
                    if mg_platform::win_key_down() {
                        parts.push("Win".to_string());
                    }
                    parts.push(name);
                    if let Some(k) = Hotkey::parse(&parts.join("+")) {
                        app.settings.set_hotkey(action, &k.to_string());
                        stop_recording(app);
                        app.save();
                    }
                }
            }
            break;
        }
    }
    for (i, a) in Action::all().into_iter().enumerate() {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let keys = app.settings.hotkey(a);
                let text = if app.recording == Some(i) {
                    RichText::new(app.i18n.tr("settings-press")).color(gob_ui::accent(ui))
                } else if keys.is_empty() {
                    RichText::new(app.i18n.tr("settings-none")).weak()
                } else {
                    RichText::new(keys)
                };
                let b = egui::Button::new(text)
                    .selected(app.recording == Some(i))
                    .corner_radius(gob_ui::RADIUS)
                    .min_size(egui::vec2(130.0, 28.0));
                if ui.add(b).clicked() {
                    if app.recording == Some(i) {
                        stop_recording(app);
                    } else {
                        if app.recording.is_none() {
                            app.send(&Command::PauseHotkeys { on: true });
                        }
                        app.recording = Some(i);
                    }
                }
                if taken.contains(&a.id()) {
                    gob_ui::warn_mark(ui, glyph::WARNING, &app.i18n.tr("settings-taken"));
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let text = caption(app, a);
                    ui.add(egui::Label::new(text.clone()).truncate())
                        .on_hover_text(text);
                });
            });
        });
        ui.add_space(gob_ui::SPACE_XS);
    }
    ui.add_space(gob_ui::SPACE_S);
    ui.label(
        RichText::new(app.i18n.tr("settings-hotkeys-help"))
            .small()
            .weak(),
    );
}

fn general(app: &mut App, ui: &mut egui::Ui) {
    let mut changed = false;
    let mut autostart = app.autostart;
    if ui
        .add(gob_ui::switch(
            &mut autostart,
            app.i18n.tr("settings-autostart"),
        ))
        .changed()
        && let Some(exe) = mg_app::exe_dir().map(|d| d.join(mg_app::TRAY_EXE))
        && mg_platform::set_autostart(&exe, autostart)
    {
        app.autostart = autostart;
    }
    ui.add_space(gob_ui::SPACE_XS);
    let s = &mut app.settings;
    for (value, key) in [
        (&mut s.click_wakes, "settings-click-wakes"),
        (&mut s.hide_cursor, "settings-hide-cursor"),
        (&mut s.fullscreen_is_use, "settings-fullscreen"),
        (&mut s.playing_is_use, "settings-playing"),
        (&mut s.signal_check, "settings-signal"),
        (&mut s.signal_toast, "settings-signal-toast"),
        (&mut s.check_updates, "settings-check-updates"),
    ] {
        changed |= ui.add(gob_ui::switch(value, app.i18n.tr(key))).changed();
        ui.add_space(gob_ui::SPACE_XS);
    }
    ui.add_space(gob_ui::SPACE_S);
    egui::Grid::new("general")
        .num_columns(2)
        .spacing([gob_ui::SPACE_M, gob_ui::SPACE_S])
        .show(ui, |ui| {
            ui.label(app.i18n.tr("settings-theme"));
            ui.horizontal(|ui| {
                for (t, g, key) in [
                    (Theme::System, glyph::DESKTOP, "theme-system"),
                    (Theme::Light, glyph::SUN, "theme-light"),
                    (Theme::Dark, glyph::MOON, "theme-dark"),
                ] {
                    if gob_ui::icon_toggle(ui, app.settings.theme == t, g, &app.i18n.tr(key))
                        .clicked()
                        && app.settings.theme != t
                    {
                        app.settings.theme = t;
                        ui.ctx().set_theme(match t {
                            Theme::System => egui::ThemePreference::System,
                            Theme::Light => egui::ThemePreference::Light,
                            Theme::Dark => egui::ThemePreference::Dark,
                        });
                        changed = true;
                    }
                }
            });
            ui.end_row();
            ui.label(app.i18n.tr("settings-accent"));
            ui.horizontal(|ui| {
                let mut rgb = app.settings.accent.unwrap_or(crate::DEFAULT_ACCENT);
                if gob_ui::color_button(ui, &mut rgb, &app.i18n.tr("settings-accent")).changed() {
                    app.settings.accent = (rgb != crate::DEFAULT_ACCENT).then_some(rgb);
                    crate::apply_style(ui.ctx(), &app.settings);
                    app.accent_unsaved = true;
                }
                if gob_ui::icon_button(
                    ui,
                    app.settings.accent.is_some(),
                    glyph::ARROW_COUNTER_CLOCKWISE,
                    &app.i18n.tr("settings-accent-reset"),
                )
                .clicked()
                {
                    app.settings.accent = None;
                    crate::apply_style(ui.ctx(), &app.settings);
                    changed = true;
                }
            });
            ui.end_row();
            ui.label(app.i18n.tr("settings-language"));
            let current = if app.settings.language.is_empty() {
                app.i18n.tr("settings-language-system")
            } else {
                app.i18n
                    .languages()
                    .into_iter()
                    .find(|(c, _)| *c == app.settings.language)
                    .map(|(_, n)| n)
                    .unwrap_or_default()
            };
            let mut picked = app.settings.language.clone();
            egui::ComboBox::from_id_salt("language")
                .selected_text(current)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut picked,
                        String::new(),
                        app.i18n.tr("settings-language-system"),
                    );
                    for (code, name) in app.i18n.languages() {
                        ui.selectable_value(&mut picked, code, name);
                    }
                });
            if picked != app.settings.language {
                app.settings.language = picked;
                mg_app::set_language(&mut app.i18n, &app.settings.language);
                changed = true;
            }
            ui.end_row();
        });
    // The picker changes the colour on every frame of a drag: saved once it is let go.
    if app.accent_unsaved && !ui.input(|i| i.pointer.any_down()) {
        app.accent_unsaved = false;
        changed = true;
    }
    if changed {
        app.save();
    }
}
