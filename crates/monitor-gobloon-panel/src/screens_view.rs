//! The Screens view: the filter, then one card per screen (sleep, signal, HDR, the monitor's
//! own controls, sleep options).

use eframe::egui::{self, RichText, Vec2};
use gob_i18n::I18n;
use gob_ui::icon as glyph;
use mg_core::ipc::{Choice, Command, Level, ScreenStatus};
use mg_core::settings::{AUTO_SLEEP, BLACK_TO_STANDBY, step};
use mg_core::{Action, Filter, SleepHow, vcp};

use crate::App;

/// `5 min`, `1 h`, `1.5 h`, `Off`.
pub fn duration(i18n: &I18n, minutes: u32) -> String {
    match minutes {
        0 => i18n.tr("duration-off"),
        m if m < 60 => i18n.trf("duration-min", &[("n", m.into())]),
        m if m % 60 == 0 => i18n.trf("duration-h", &[("n", (m / 60).into())]),
        m => i18n.trf("duration-h", &[("n", (f64::from(m) / 60.0).into())]),
    }
}

/// `3:07`, `1:02:05`.
fn clock(secs: u64) -> String {
    if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
    } else {
        format!("{}:{:02}", secs / 60, secs % 60)
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    filter_row(app, ui);
    ui.add_space(gob_ui::SPACE_S);
    let Some(status) = app.status.clone() else {
        return;
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if status.filter_whole_desktop && app.settings.filter != Filter::Off {
                hint(ui, glyph::INFO, &app.i18n.tr("filter-desktop"), false);
            }
            if status.screens.is_empty() {
                ui.label(app.i18n.tr("panel-no-screens"));
            }
            for s in &status.screens {
                card(app, ui, s, &status.hotkeys_taken);
                ui.add_space(gob_ui::SPACE_S);
            }
        });
}

fn filter_row(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let mut changed = false;
        for (f, g, key) in [
            (Filter::Off, glyph::CIRCLE_DASHED, "filter-off"),
            (Filter::Red, glyph::MOON, "filter-red"),
            (Filter::Warm, glyph::LAMP, "filter-warm"),
        ] {
            if gob_ui::tab(ui, app.settings.filter == f, g, &app.i18n.tr(key)).clicked()
                && app.settings.filter != f
            {
                app.settings.filter = f;
                changed = true;
            }
        }
        if changed {
            app.save();
        }
    });
    if app.settings.filter != Filter::Off {
        ui.horizontal(|ui| {
            ui.label(RichText::new(glyph::DROP_HALF).size(gob_ui::ICON_SIZE))
                .on_hover_text(app.i18n.tr("filter-strength"));
            ui.spacing_mut().slider_width = ui.available_width() - 90.0;
            let r = gob_ui::slider(ui, &mut app.settings.filter_strength, 10..=100, 5.0, " %");
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                app.save();
            }
        });
    }
}

fn hint(ui: &mut egui::Ui, g: &str, text: &str, warn: bool) {
    ui.horizontal_wrapped(|ui| {
        let color = if warn {
            ui.visuals().warn_fg_color
        } else {
            ui.visuals().weak_text_color()
        };
        ui.label(RichText::new(g).color(color));
        ui.label(RichText::new(text).color(color).small());
    });
}

fn card(app: &mut App, ui: &mut egui::Ui, s: &ScreenStatus, taken: &[String]) {
    let fill = if s.asleep.is_some() {
        ui.visuals().panel_fill
    } else {
        ui.visuals().window_fill
    };
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(gob_ui::RADIUS)
        .inner_margin(egui::Margin::same(gob_ui::SPACE_M as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let i18n = &app.i18n;
            let name = mg_app::screen_name(i18n, &s.name, s.port);
            // Number, name, connector; Sleep or Wake.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} {}", glyph::MONITOR, s.number))
                        .size(15.0)
                        .color(gob_ui::accent(ui)),
                );
                ui.vertical(|ui| {
                    ui.label(RichText::new(&name).strong());
                    let mut sub = format!(
                        "{} · {}×{}",
                        mg_app::port_name(i18n, s.port),
                        s.width,
                        s.height
                    );
                    if s.primary {
                        sub.push_str(&format!(" · {}", i18n.tr("screen-main")));
                    }
                    ui.label(RichText::new(sub).small().weak());
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let keys = app.settings.hotkey(Action::SleepScreen(s.number));
                    let (g, text, on) = match s.asleep {
                        Some(_) => (glyph::SUN, i18n.tr("screen-wake"), false),
                        None => (glyph::MOON, i18n.tr("screen-sleep"), true),
                    };
                    let b = ui.add(
                        egui::Button::new(format!("{g}  {text}"))
                            .corner_radius(gob_ui::RADIUS)
                            .min_size(Vec2::new(0.0, 30.0)),
                    );
                    if b.on_hover_text(keys).clicked() {
                        app.send(&Command::Sleep {
                            key: s.key.clone(),
                            on,
                        });
                    }
                });
            });

            // Signal and HDR.
            let sig = s.signal();
            ui.horizontal(|ui| {
                let mut line = format!("{} Hz", s.hz);
                if let Some(b) = s.bits {
                    line.push_str(&format!(" · {b}-bit"));
                }
                ui.label(RichText::new(line).small().weak());
                if app.settings.signal_check && !sig.is_fine() {
                    gob_ui::warn_mark(ui, glyph::WARNING, &signal_text(i18n, &sig));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if s.hdr_supported {
                        let mut on = s.hdr_on;
                        if ui
                            .add(gob_ui::switch(&mut on, i18n.tr("screen-hdr")))
                            .changed()
                        {
                            app.send(&Command::Hdr {
                                key: s.key.clone(),
                                on,
                            });
                        }
                    } else {
                        ui.label(RichText::new(i18n.tr("screen-sdr")).small().weak())
                            .on_hover_text(i18n.tr("screen-sdr-tip"));
                    }
                });
            });
            if app.settings.signal_check && sig.hz.is_some() {
                ui.horizontal_wrapped(|ui| {
                    let warn = ui.visuals().warn_fg_color;
                    ui.label(RichText::new(signal_text(i18n, &sig)).small().color(warn));
                    if ui
                        .link(RichText::new(i18n.tr("screen-best")).small())
                        .clicked()
                    {
                        app.send(&Command::BestMode { key: s.key.clone() });
                    }
                });
            }

            // Awake / asleep, and its hotkey.
            ui.horizontal(|ui| {
                let accent = gob_ui::accent(ui);
                match &s.asleep {
                    None => {
                        let set = app.settings.screen(&s.key);
                        ui.label(
                            RichText::new(format!("{} {}", glyph::SUN, i18n.tr("screen-awake")))
                                .small()
                                .color(accent),
                        );
                        let idle = if set.auto_sleep > 0 {
                            i18n.trf(
                                "screen-idle-of",
                                &[
                                    ("time", clock(s.idle_secs).into()),
                                    ("limit", duration(i18n, set.auto_sleep).into()),
                                ],
                            )
                        } else {
                            i18n.trf("screen-idle", &[("time", clock(s.idle_secs).into())])
                        };
                        ui.label(RichText::new(idle).small().weak());
                    }
                    Some(a) => {
                        let set = app.settings.screen(&s.key);
                        let mut text = i18n.tr(if a.standby {
                            "screen-asleep-standby"
                        } else {
                            "screen-asleep-black"
                        });
                        let can_standby = s.ddc.as_ref().is_some_and(|d| d.standby);
                        if !a.standby
                            && can_standby
                            && set.how == SleepHow::Black
                            && set.black_to_standby > 0
                        {
                            let left = u64::from(set.black_to_standby) * 60;
                            text.push_str(" · ");
                            text.push_str(&i18n.trf(
                                "screen-standby-in",
                                &[("time", clock(left.saturating_sub(a.secs)).into())],
                            ));
                        }
                        ui.label(
                            RichText::new(format!("{} {text}", glyph::MOON))
                                .small()
                                .weak(),
                        );
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let action = Action::SleepScreen(s.number);
                    let keys = app.settings.hotkey(action);
                    if taken.contains(&action.id()) {
                        gob_ui::warn_mark(ui, glyph::WARNING, &i18n.tr("settings-taken"));
                    }
                    ui.label(RichText::new(keys).small().weak());
                });
            });

            if s.asleep.is_none() {
                ui.separator();
                controls(app, ui, s);
            }
            sleep_options(app, ui, s);
        });
}

fn signal_text(i18n: &I18n, sig: &mg_core::ipc::Signal) -> String {
    let mut parts = Vec::new();
    if let Some((now, best)) = sig.hz {
        parts.push(i18n.trf("signal-hz", &[("now", now.into()), ("best", best.into())]));
    }
    if let Some((now, best)) = sig.bits {
        parts.push(i18n.trf(
            "signal-bits",
            &[
                ("now", u32::from(now).into()),
                ("best", u32::from(best).into()),
            ],
        ));
    }
    parts.join(". ")
}

/// Brightness, contrast, volume, input and colour preset over DDC/CI.
fn controls(app: &mut App, ui: &mut egui::Ui, s: &ScreenStatus) {
    let i18n = &app.i18n;
    let Some(ddc) = &s.ddc else {
        if s.ddc_read {
            hint(ui, glyph::INFO, &i18n.tr("screen-no-ddc"), false);
        } else {
            hint(ui, glyph::HOURGLASS, &i18n.tr("screen-reading"), false);
        }
        return;
    };
    let mut sends = Vec::new();
    for (level, code, g, key) in [
        (
            &ddc.brightness,
            vcp::BRIGHTNESS,
            glyph::SUN,
            "screen-brightness",
        ),
        (
            &ddc.contrast,
            vcp::CONTRAST,
            glyph::CIRCLE_HALF,
            "screen-contrast",
        ),
        (
            &ddc.volume,
            vcp::VOLUME,
            glyph::SPEAKER_HIGH,
            "screen-volume",
        ),
    ] {
        if let Some(l) = level
            && let Some(v) = level_row(ui, l, g, &i18n.tr(key), (&s.key, code))
        {
            sends.push((code, v));
        }
    }
    ui.columns(2, |cols| {
        if let Some(c) = &ddc.input
            && let Some(v) = choice(
                &mut cols[0],
                c,
                glyph::PLUGS,
                &i18n.tr("screen-input"),
                (&s.key, "in"),
                |v| mg_app::input_name(i18n, v),
            )
        {
            sends.push((vcp::INPUT, u32::from(v)));
        }
        if let Some(c) = &ddc.preset
            && let Some(v) = choice(
                &mut cols[1],
                c,
                glyph::PALETTE,
                &i18n.tr("screen-color"),
                (&s.key, "pr"),
                |v| mg_app::preset_name(i18n, v),
            )
        {
            sends.push((vcp::COLOR_PRESET, u32::from(v)));
        }
    });
    if app.settings.filter != Filter::Off && s.hdr_on && app.settings.screen(&s.key).filter {
        hint(ui, glyph::WARNING, &i18n.tr("filter-hdr"), true);
    }
    for (code, value) in sends {
        app.send(&Command::Vcp {
            key: s.key.clone(),
            code,
            value,
        });
        // Shown at once, before the tray's next status.
        if let Some(st) = app.status.as_mut()
            && let Some(sc) = st.screens.iter_mut().find(|x| x.key == s.key)
            && let Some(d) = sc.ddc.as_mut()
        {
            let l = match code {
                vcp::BRIGHTNESS => d.brightness.as_mut(),
                vcp::CONTRAST => d.contrast.as_mut(),
                vcp::VOLUME => d.volume.as_mut(),
                _ => None,
            };
            if let Some(l) = l {
                l.value = value;
            }
            if code == vcp::INPUT
                && let Some(c) = d.input.as_mut()
            {
                c.value = value as u16;
            }
            if code == vcp::COLOR_PRESET
                && let Some(c) = d.preset.as_mut()
            {
                c.value = value as u16;
            }
        }
    }
}

/// A slider in percent of the monitor's maximum; the new raw value when moved.
fn level_row(ui: &mut egui::Ui, l: &Level, g: &str, tip: &str, id: (&str, u8)) -> Option<u32> {
    let mut pct = (l.value * 100).checked_div(l.max).unwrap_or(0);
    let r = ui
        .push_id(id, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(g).size(gob_ui::ICON_SIZE))
                    .on_hover_text(tip);
                ui.spacing_mut().slider_width = ui.available_width() - 90.0;
                gob_ui::slider(ui, &mut pct, 0..=100, 1.0, " %")
            })
            .inner
        })
        .inner;
    r.changed().then(|| (pct * l.max).div_ceil(100))
}

fn choice(
    ui: &mut egui::Ui,
    c: &Choice,
    g: &str,
    caption: &str,
    id: (&str, &str),
    name: impl Fn(u16) -> String,
) -> Option<u16> {
    ui.label(RichText::new(format!("{g}  {caption}")).small().weak());
    let mut options = c.options.clone();
    if !options.contains(&c.value) {
        options.insert(0, c.value);
    }
    let mut picked = c.value;
    egui::ComboBox::from_id_salt(id)
        .width(ui.available_width())
        .selected_text(name(c.value))
        .show_ui(ui, |ui| {
            for o in options {
                ui.selectable_value(&mut picked, o, name(o));
            }
        });
    (picked != c.value).then_some(picked)
}

fn sleep_options(app: &mut App, ui: &mut egui::Ui, s: &ScreenStatus) {
    let open = app.open_options.contains(&s.key);
    let set = app.settings.screen(&s.key);
    let summary = if open {
        app.i18n.tr("screen-sleep-options")
    } else {
        let how = app.i18n.tr(if set.how == SleepHow::Black {
            "screen-black"
        } else {
            "screen-standby"
        });
        format!(
            "{} · {}, {}",
            app.i18n.tr("screen-sleep-options"),
            how.to_lowercase(),
            duration(&app.i18n, set.auto_sleep).to_lowercase()
        )
    };
    let caret = if open {
        glyph::CARET_DOWN
    } else {
        glyph::CARET_RIGHT
    };
    if ui
        .add(egui::Button::new(RichText::new(format!("{caret}  {summary}")).small()).frame(false))
        .clicked()
    {
        if open {
            app.open_options.remove(&s.key);
        } else {
            app.open_options.insert(s.key.clone());
        }
    }
    if !open {
        return;
    }
    let can_standby = s.ddc.as_ref().is_some_and(|d| d.standby);
    let mut set = set;
    let before = set.clone();
    let i18n = &app.i18n;
    egui::Grid::new(("sleep", &s.key))
        .num_columns(2)
        .spacing([gob_ui::SPACE_M, gob_ui::SPACE_S])
        .show(ui, |ui| {
            ui.label(i18n.tr("screen-when-asleep"));
            ui.horizontal(|ui| {
                let tip = if can_standby {
                    i18n.tr("screen-standby-tip")
                } else {
                    i18n.tr("screen-standby-none")
                };
                let r = ui.add_enabled(
                    can_standby,
                    egui::Button::new(i18n.tr("screen-standby"))
                        .selected(set.how == SleepHow::Standby)
                        .corner_radius(gob_ui::RADIUS),
                );
                if r.on_hover_text(tip)
                    .on_disabled_hover_text(i18n.tr("screen-standby-none"))
                    .clicked()
                {
                    set.how = SleepHow::Standby;
                }
                let r = ui.add(
                    egui::Button::new(i18n.tr("screen-black"))
                        .selected(set.how == SleepHow::Black)
                        .corner_radius(gob_ui::RADIUS),
                );
                if r.on_hover_text(i18n.tr("screen-black-tip")).clicked() {
                    set.how = SleepHow::Black;
                }
            });
            ui.end_row();
            ui.label(i18n.tr("screen-auto-sleep"));
            stepper(ui, &mut set.auto_sleep, AUTO_SLEEP, i18n);
            ui.end_row();
            if set.how == SleepHow::Black && can_standby {
                ui.label(i18n.tr("screen-black-to-standby"));
                stepper(ui, &mut set.black_to_standby, BLACK_TO_STANDBY, i18n);
                ui.end_row();
            }
            ui.label(i18n.tr("screen-use-filter"));
            ui.add(gob_ui::switch(&mut set.filter, ""));
            ui.end_row();
        });
    if set != before {
        *app.settings.screen_mut(&s.key) = set;
        app.save();
    }
}

/// `−  10 min  +` over a list of choices.
fn stepper(ui: &mut egui::Ui, value: &mut u32, list: &[u32], i18n: &I18n) {
    ui.horizontal(|ui| {
        if gob_ui::icon_button(ui, *value > list[0], glyph::MINUS, "").clicked() {
            *value = step(list, *value, false);
        }
        ui.add_sized(
            [64.0, ui.spacing().interact_size.y],
            egui::Label::new(duration(i18n, *value)),
        );
        if gob_ui::icon_button(ui, *value < list[list.len() - 1], glyph::PLUS, "").clicked() {
            *value = step(list, *value, true);
        }
    });
}
