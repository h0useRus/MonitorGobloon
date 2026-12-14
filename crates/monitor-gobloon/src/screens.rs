//! The tray's state: every screen with its clock, black overlay and DDC/CI values; hotkeys and
//! auto-sleep; and what the panel is told.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Instant;

use gob_i18n::I18n;
use mg_app::icon::Look;
use mg_core::ipc::{self, Command, Ddc, ScreenStatus, Status};
use mg_core::sleep::{Clock, Due};
use mg_core::{Action, Hotkey, Settings, SleepHow, vcp};
use mg_platform::Rect;
use mg_platform::activity::{self, Gamepads};
use mg_platform::display::{self, Display};
use mg_platform::looper::{Event, Host};
use mg_platform::overlay::Overlay;

use crate::update::{self, Updater};
use crate::worker::{self, Job, Results};

const TIMER_TICK: usize = 1;
/// Display changes come in bursts: read the screens again once they settle.
const TIMER_DISPLAYS: usize = 2;

pub struct Screen {
    pub d: Display,
    pub clock: Clock,
    pub overlay: Option<Overlay>,
    pub ddc: Option<Ddc>,
    pub ddc_read: bool,
}

pub struct App<'a> {
    host: &'a Host,
    dir: PathBuf,
    pub settings: Settings,
    pub i18n: I18n,
    screens: Vec<Screen>,
    start: Instant,
    panel_open: bool,
    /// When the panel last said Bye: a click on the tray icon that closed it (by taking the
    /// focus) must not open it again.
    panel_closed: Option<std::time::Instant>,
    /// The last CPU time sample, for the panel's usage line.
    cpu_sample: Option<(std::time::Instant, u64)>,
    hotkeys_paused: bool,
    hotkeys_taken: Vec<String>,
    registered: Vec<i32>,
    last_input: u32,
    gamepads: Gamepads,
    jobs: Sender<Job>,
    results: Results,
    /// Screens whose weak signal was already told this run.
    warned: HashSet<String>,
    timer_ms: u32,
    updater: Updater,
}

fn now_secs(start: Instant) -> u64 {
    start.elapsed().as_secs()
}

impl<'a> App<'a> {
    pub fn new(dir: PathBuf, host: &'a Host) -> App<'a> {
        let settings = mg_app::load_settings(&dir);
        let i18n = mg_app::i18n(&settings.language);
        let (jobs, results) = worker::start(host.waker());
        let mut app = App {
            host,
            dir,
            settings,
            i18n,
            screens: Vec::new(),
            start: Instant::now(),
            panel_open: false,
            panel_closed: None,
            cpu_sample: None,
            hotkeys_paused: false,
            hotkeys_taken: Vec::new(),
            registered: Vec::new(),
            last_input: display::input_ticks().1,
            gamepads: Gamepads::new(),
            jobs,
            results,
            warned: HashSet::new(),
            timer_ms: 0,
            updater: Updater::new(host.waker()),
        };
        app.refresh_displays();
        app.register_hotkeys();
        app.schedule();
        if app.settings.check_updates && update::enabled() {
            app.updater.check(true, app.settings.update_channel);
        }
        app
    }

    fn now(&self) -> u64 {
        now_secs(self.start)
    }

    // ---- events ----

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Hotkey(code) => {
                if !self.hotkeys_paused
                    && let Some(a) = Action::from_code(code)
                {
                    self.run_action(a);
                }
            }
            Event::Message(text) => {
                if let Some(c) = Command::from_json(&text) {
                    self.command(c);
                }
            }
            Event::DisplayChanged => self.host.set_timer(TIMER_DISPLAYS, 700),
            Event::Resumed => {
                self.refresh_displays();
            }
            Event::Timer(TIMER_DISPLAYS) => {
                self.host.kill_timer(TIMER_DISPLAYS);
                self.refresh_displays();
                self.push_status();
            }
            Event::Timer(_) => self.tick(),
            Event::OverlayClick(id) => {
                if self.settings.click_wakes
                    && let Some(i) = self
                        .screens
                        .iter()
                        .position(|s| s.overlay.as_ref().is_some_and(|o| o.id() == id))
                {
                    self.wake(i);
                }
            }
            Event::Foreground => {
                // The user switched windows: that screen is in use, and overlays go back on top.
                if let Some(i) = self.foreground_screen() {
                    let now = self.now();
                    self.screens[i].clock.used(now);
                }
                for s in &self.screens {
                    if let Some(o) = &s.overlay {
                        o.place(s.d.rect);
                    }
                }
            }
            Event::Wake => {
                self.take_results();
                self.poll_update();
            }
            Event::Pumped => {}
        }
    }

    fn command(&mut self, c: Command) {
        match c {
            Command::Hello => {
                self.panel_open = true;
                self.cpu_sample = None;
                self.read_all_ddc();
                self.schedule();
                self.push_status();
            }
            Command::Bye => {
                self.panel_open = false;
                self.panel_closed = Some(std::time::Instant::now());
                if self.hotkeys_paused {
                    self.hotkeys_paused = false;
                    self.register_hotkeys();
                }
                self.schedule();
            }
            Command::Sleep { key, on } => {
                if let Some(i) = self.index(&key) {
                    if on {
                        self.sleep(i, None)
                    } else {
                        self.wake(i)
                    }
                }
            }
            Command::SleepOthers => self.sleep_others(),
            Command::WakeAll => self.wake_all(),
            Command::Hdr { key, on } => {
                if let Some(i) = self.index(&key) {
                    self.set_hdr(i, on);
                }
            }
            Command::Vcp { key, code, value } => {
                if let Some(i) = self.index(&key) {
                    self.set_vcp(i, code, value);
                }
            }
            Command::BestMode { key } => {
                if let Some(i) = self.index(&key)
                    && !display::set_best_mode(&self.screens[i].d)
                {
                    log::warn!(
                        "Windows refused the best mode of screen {}",
                        self.screens[i].d.number
                    );
                }
            }
            Command::Reload => {
                let channel = self.settings.update_channel;
                self.settings = mg_app::load_settings(&self.dir);
                if self.settings.update_channel != channel {
                    self.updater.forget();
                }
                mg_app::set_language(&mut self.i18n, &self.settings.language);
                self.register_hotkeys();
                for s in &self.screens {
                    if let Some(o) = &s.overlay {
                        o.set_hide_cursor(self.settings.hide_cursor);
                    }
                }
                self.schedule();
            }
            Command::CheckUpdate => self.updater.check(false, self.settings.update_channel),
            Command::InstallUpdate => self.updater.download(),
            Command::PauseHotkeys { on } => {
                // Unregistered meanwhile: a registered hotkey never reaches the panel.
                self.hotkeys_paused = on;
                if on {
                    for id in self.registered.drain(..) {
                        self.host.unregister_hotkey(id);
                    }
                } else {
                    self.register_hotkeys();
                }
            }
        }
        self.push_status();
    }

    fn run_action(&mut self, a: Action) {
        match a {
            Action::SleepScreen(n) => {
                if let Some(i) = self.screens.iter().position(|s| s.d.number == n) {
                    if self.screens[i].clock.asleep.is_some() {
                        self.wake(i)
                    } else {
                        self.sleep(i, None)
                    }
                }
            }
            Action::SleepOthers => self.sleep_others(),
            Action::WakeAll => self.wake_all(),
            Action::HdrToggle => {
                if let Some(i) = self.cursor_screen() {
                    let on = !self.screens[i].d.hdr_on;
                    self.set_hdr(i, on);
                }
            }
            Action::Brighter | Action::Dimmer => {
                if let Some(i) = self.cursor_screen()
                    && let Some(b) = self.screens[i]
                        .ddc
                        .as_ref()
                        .and_then(|d| d.brightness.clone())
                {
                    let step = (b.max / 10).max(1);
                    let value = if a == Action::Brighter {
                        (b.value + step).min(b.max)
                    } else {
                        b.value.saturating_sub(step)
                    };
                    self.set_vcp(i, vcp::BRIGHTNESS, value);
                }
            }
        }
        self.push_status();
    }

    // ---- screens ----

    fn index(&self, key: &str) -> Option<usize> {
        self.screens.iter().position(|s| s.d.key == key)
    }

    fn screen_at(&self, x: i32, y: i32) -> Option<usize> {
        self.screens.iter().position(|s| s.d.rect.contains(x, y))
    }

    fn cursor_screen(&self) -> Option<usize> {
        let (x, y) = mg_platform::cursor();
        self.screen_at(x, y)
    }

    /// Use without keys or the mouse: a gamepad played counts for the foreground window's screen;
    /// while a program keeps the display on (a video, a game), the screens of the windows
    /// playing sound count, or the foreground one when none plays sound (a muted video).
    fn playing(&mut self, now: u64) {
        let mut used = Vec::new();
        if self.gamepads.moved() {
            used.extend(self.foreground_screen());
        }
        if activity::display_required() {
            let sounding: Vec<usize> = activity::playing_windows()
                .iter()
                .filter_map(|r| self.screen_at(r.x + r.w / 2, r.y + r.h / 2))
                .collect();
            if sounding.is_empty() {
                used.extend(self.foreground_screen());
            } else {
                used.extend(sounding);
            }
        }
        for i in used {
            self.screens[i].clock.used(now);
        }
    }

    fn foreground_screen(&self) -> Option<usize> {
        let r = display::foreground_rect()?;
        self.screen_at(r.x + r.w / 2, r.y + r.h / 2)
    }

    /// Reads the screens again, keeping each one's clock, overlay and DDC/CI values.
    fn refresh_displays(&mut self) {
        let now = self.now();
        let mut old: Vec<Screen> = std::mem::take(&mut self.screens);
        let mut fresh = Vec::new();
        for d in display::displays() {
            let screen = match old.iter().position(|s| s.d.key == d.key) {
                Some(i) => {
                    let mut s = old.swap_remove(i);
                    let moved = s.d.hmonitor != d.hmonitor;
                    s.d = d;
                    if let Some(o) = &s.overlay {
                        o.place(s.d.rect);
                    }
                    if moved {
                        s.ddc_read = false;
                    }
                    s
                }
                None => {
                    log::info!(
                        "screen {} found ({}x{}, {} Hz)",
                        d.number,
                        d.rect.w,
                        d.rect.h,
                        d.hz
                    );
                    Screen {
                        d,
                        clock: Clock::new(now),
                        overlay: None,
                        ddc: None,
                        ddc_read: false,
                    }
                }
            };
            fresh.push(screen);
        }
        if !old.is_empty() {
            log::info!("{} screen(s) gone", old.len());
        }
        self.screens = fresh;
        for s in &self.screens {
            if !s.ddc_read {
                let _ = self.jobs.send(Job::Read {
                    key: s.d.key.clone(),
                    hmonitor: s.d.hmonitor,
                });
            }
        }
        self.warn_signal();
    }

    fn read_all_ddc(&self) {
        for s in &self.screens {
            let _ = self.jobs.send(Job::Read {
                key: s.d.key.clone(),
                hmonitor: s.d.hmonitor,
            });
        }
    }

    fn take_results(&mut self) {
        let done: Vec<_> = self
            .results
            .lock()
            .map(|mut r| std::mem::take(&mut *r))
            .unwrap_or_default();
        for r in done {
            if let Some(i) = self.index(&r.key) {
                let s = &mut self.screens[i];
                // A screen in standby answers nothing: keep what we knew.
                if r.ddc.is_some() || s.clock.asleep.is_none() {
                    s.ddc = r.ddc;
                }
                s.ddc_read = true;
            }
        }
        self.push_status();
    }

    pub fn sleep(&mut self, i: usize, how: Option<SleepHow>) {
        let now = self.now();
        let key = self.screens[i].d.key.clone();
        let how = how.unwrap_or(self.settings.screen(&key).how);
        let s = &mut self.screens[i];
        if s.clock.asleep.is_some() {
            return;
        }
        if s.overlay.is_none() {
            s.overlay = Overlay::new(self.host.id(), s.d.rect, self.settings.hide_cursor);
        }
        let standby = how == SleepHow::Standby && s.ddc.as_ref().is_some_and(|d| d.standby);
        if standby {
            let _ = self.jobs.send(Job::Set {
                key,
                hmonitor: s.d.hmonitor,
                code: vcp::POWER,
                value: vcp::POWER_STANDBY,
            });
        }
        s.clock.sleep(now, standby);
        log::info!(
            "screen {} asleep ({})",
            s.d.number,
            if standby { "standby" } else { "black" }
        );
        self.schedule();
    }

    pub fn wake(&mut self, i: usize) {
        let now = self.now();
        let s = &mut self.screens[i];
        let Some(a) = s.clock.asleep else { return };
        if a.standby {
            let _ = self.jobs.send(Job::Set {
                key: s.d.key.clone(),
                hmonitor: s.d.hmonitor,
                code: vcp::POWER,
                value: vcp::POWER_ON,
            });
        }
        s.overlay = None;
        s.clock.wake(now);
        log::info!("screen {} awake", s.d.number);
        self.schedule();
    }

    pub fn sleep_others(&mut self) {
        let keep = self.cursor_screen();
        for i in 0..self.screens.len() {
            if Some(i) != keep {
                self.sleep(i, None);
            }
        }
        self.push_status();
    }

    pub fn wake_all(&mut self) {
        for i in 0..self.screens.len() {
            self.wake(i);
        }
        self.push_status();
    }

    /// The panel closed a moment ago (the click that took its focus).
    pub fn panel_just_closed(&self) -> bool {
        self.panel_closed
            .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(400))
    }

    fn set_hdr(&mut self, i: usize, on: bool) {
        if !display::set_hdr(&self.screens[i].d, on) {
            log::warn!(
                "Windows refused HDR {} on screen {}",
                if on { "on" } else { "off" },
                self.screens[i].d.number
            );
        }
        self.refresh_displays();
    }

    fn set_vcp(&mut self, i: usize, code: u8, value: u32) {
        let s = &mut self.screens[i];
        if let Some(d) = s.ddc.as_mut() {
            let level = match code {
                vcp::BRIGHTNESS => d.brightness.as_mut(),
                vcp::CONTRAST => d.contrast.as_mut(),
                vcp::VOLUME => d.volume.as_mut(),
                _ => None,
            };
            if let Some(l) = level {
                l.value = value.min(l.max);
            }
            match code {
                vcp::INPUT => {
                    if let Some(c) = d.input.as_mut() {
                        c.value = value as u16;
                    }
                }
                vcp::COLOR_PRESET => {
                    if let Some(c) = d.preset.as_mut() {
                        c.value = value as u16;
                    }
                }
                _ => {}
            }
        }
        let _ = self.jobs.send(Job::Set {
            key: s.d.key.clone(),
            hmonitor: s.d.hmonitor,
            code,
            value,
        });
    }

    // ---- hotkeys ----

    fn register_hotkeys(&mut self) {
        for id in self.registered.drain(..) {
            self.host.unregister_hotkey(id);
        }
        self.hotkeys_taken.clear();
        for a in Action::all() {
            let Some(k) = Hotkey::parse(&self.settings.hotkey(a)) else {
                continue;
            };
            if self.host.register_hotkey(a.code(), k.modifiers(), k.vk) {
                self.registered.push(a.code());
            } else {
                log::warn!("hotkey {} is taken by another program", a.id());
                self.hotkeys_taken.push(a.id());
            }
        }
    }

    // ---- time ----

    /// The tick timer runs only while it has something to do.
    fn schedule(&mut self) {
        let clocks = self.screens.iter().any(|s| {
            let set = self.settings.screen(&s.d.key);
            set.auto_sleep > 0 || (s.clock.asleep.is_some() && set.black_to_standby > 0)
        });
        let ms = if self.panel_open {
            1000
        } else if clocks {
            5000
        } else {
            0
        };
        if ms != self.timer_ms {
            if ms == 0 {
                self.host.kill_timer(TIMER_TICK)
            } else {
                self.host.set_timer(TIMER_TICK, ms)
            }
            self.timer_ms = ms;
        }
    }

    fn tick(&mut self) {
        let now = self.now();
        let (_, last) = display::input_ticks();
        if last != self.last_input {
            self.last_input = last;
            if let Some(i) = self.cursor_screen() {
                self.screens[i].clock.used(now);
            }
            if let Some(i) = self.foreground_screen() {
                self.screens[i].clock.used(now);
            }
        }
        if self.settings.fullscreen_is_use
            && let Some(r) = display::foreground_rect()
            && let Some(i) = self.screens.iter().position(|s| covers(r, s.d.rect))
        {
            self.screens[i].clock.used(now);
        }
        if self.settings.playing_is_use {
            self.playing(now);
        }
        let cursor = self.cursor_screen();
        for i in 0..self.screens.len() {
            let s = &self.screens[i];
            let set = self.settings.screen(&s.d.key);
            let can_standby = s.ddc.as_ref().is_some_and(|d| d.standby);
            match s.clock.due(now, &set, can_standby) {
                // Never the screen the pointer is on.
                Some(Due::Sleep) if cursor == Some(i) => self.screens[i].clock.used(now),
                Some(Due::Sleep) => self.sleep(i, None),
                Some(Due::Standby) => {
                    let s = &mut self.screens[i];
                    let _ = self.jobs.send(Job::Set {
                        key: s.d.key.clone(),
                        hmonitor: s.d.hmonitor,
                        code: vcp::POWER,
                        value: vcp::POWER_STANDBY,
                    });
                    if let Some(a) = s.clock.asleep.as_mut() {
                        a.standby = true;
                    }
                    log::info!("screen {} black -> standby", s.d.number);
                }
                None => {}
            }
        }
        self.push_status();
    }

    // ---- what is shown ----

    fn status(&self) -> Status {
        let now = self.now();
        Status {
            screens: self
                .screens
                .iter()
                .map(|s| ScreenStatus {
                    key: s.d.key.clone(),
                    number: s.d.number,
                    name: s.d.name.clone(),
                    port: s.d.port,
                    width: s.d.rect.w as u32,
                    height: s.d.rect.h as u32,
                    primary: s.d.primary,
                    hz: s.d.hz,
                    best_hz: s.d.best_hz,
                    bits: s.d.bits,
                    best_bits: s.d.best_bits,
                    encoding: s.d.encoding,
                    hdr_supported: s.d.hdr_supported,
                    hdr_on: s.d.hdr_on,
                    ddc: s.ddc.clone(),
                    ddc_read: s.ddc_read,
                    asleep: s.clock.asleep.map(|a| ipc::Asleep {
                        standby: a.standby,
                        secs: now.saturating_sub(a.since),
                    }),
                    idle_secs: s.clock.idle(now),
                })
                .collect(),
            hotkeys_taken: self.hotkeys_taken.clone(),
            usage: Default::default(),
            update: self.updater.state(),
        }
    }

    /// A finished update check or download: the panel hears of it, a downloaded update is
    /// installed and the tray closes for it.
    fn poll_update(&mut self) {
        let (changed, prepared) = self.updater.poll();
        if let Some(prepared) = prepared {
            // The panel's files are replaced too: it goes first.
            let _ = mg_platform::ipc::send(&mg_platform::ipc::panel_class(), "close");
            // The installer waits for the tray's mutex.
            mg_platform::release_instance();
            match update::apply(&prepared) {
                Ok(()) => {
                    log::info!("update: closing for the new version");
                    mg_platform::looper::quit();
                    return;
                }
                Err(e) => {
                    // Still running: hold the instance again.
                    let _ = mg_platform::single_instance("tray");
                    self.updater.failed(e);
                }
            }
        }
        if changed {
            self.push_status();
        }
    }

    /// Memory now and CPU since the last call.
    fn usage(&mut self) -> mg_core::ipc::Usage {
        let (memory, cpu) = mg_platform::process_usage();
        let now = std::time::Instant::now();
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        let cpu_tenths = match self.cpu_sample {
            Some((at, before)) => {
                let wall = now.duration_since(at).as_secs_f64();
                let used = cpu.saturating_sub(before) as f64 / 1e7;
                if wall > 0.0 {
                    (used / wall / cores * 1000.0).round() as u32
                } else {
                    0
                }
            }
            None => 0,
        };
        self.cpu_sample = Some((now, cpu));
        mg_core::ipc::Usage { memory, cpu_tenths }
    }

    fn push_status(&mut self) {
        if !self.panel_open {
            return;
        }
        let mut status = self.status();
        status.usage = self.usage();
        if !mg_platform::ipc::send(&mg_platform::ipc::panel_class(), &status.to_json()) {
            // The panel is gone without saying so.
            self.panel_open = false;
            if self.hotkeys_paused {
                self.hotkeys_paused = false;
                self.register_hotkeys();
            }
            self.schedule();
        }
    }

    fn warn_signal(&mut self) {
        if !self.settings.signal_check {
            return;
        }
        for s in &self.screens {
            let st = ScreenStatus {
                hz: s.d.hz,
                best_hz: s.d.best_hz,
                bits: s.d.bits,
                best_bits: s.d.best_bits,
                encoding: s.d.encoding,
                ..Default::default()
            };
            let sig = st.signal();
            if sig.is_fine() || !self.warned.insert(s.d.key.clone()) {
                continue;
            }
            log::info!("screen {} runs below its best", s.d.number);
            if self.settings.signal_toast {
                let lines = mg_app::signal_lines(&self.i18n, &sig);
                let name = mg_app::screen_name(&self.i18n, &s.d.name, s.d.port);
                let title = self.i18n.trf(
                    "toast-signal",
                    &[("n", u32::from(s.d.number).into()), ("name", name.into())],
                );
                if let Err(e) = mg_platform::toast(&title, &lines) {
                    log::warn!("toast failed: {e}");
                }
            }
        }
    }

    /// The tray goblin: asleep while a screen sleeps; the badge when a screen runs below
    /// its best.
    pub fn look(&self) -> (Look, bool) {
        let warn = self.settings.signal_check
            && self.screens.iter().any(|s| {
                !ScreenStatus {
                    hz: s.d.hz,
                    best_hz: s.d.best_hz,
                    bits: s.d.bits,
                    best_bits: s.d.best_bits,
                    encoding: s.d.encoding,
                    ..Default::default()
                }
                .signal()
                .is_fine()
            });
        let look = if self.screens.iter().any(|s| s.clock.asleep.is_some()) {
            Look::Asleep
        } else {
            Look::Awake
        };
        (look, warn)
    }

    pub fn tooltip(&self) -> String {
        let asleep = self
            .screens
            .iter()
            .filter(|s| s.clock.asleep.is_some())
            .count() as u32;
        let on = self.screens.len() as u32 - asleep;
        format!(
            "{}\n{}",
            mg_app::APP_NAME,
            self.i18n.trf(
                "tray-tooltip",
                &[("on", on.into()), ("asleep", asleep.into())]
            )
        )
    }

    /// Before exit: every screen awake.
    pub fn shutdown(&mut self) {
        self.wake_all();
        for id in self.registered.drain(..) {
            self.host.unregister_hotkey(id);
        }
        let _ = self.jobs.send(Job::Quit);
        // Let the worker send the wake commands before the process ends.
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

/// The window covers the whole screen (a full-screen game or video).
fn covers(w: Rect, screen: Rect) -> bool {
    w.x <= screen.x
        && w.y <= screen.y
        && w.x + w.w >= screen.x + screen.w
        && w.y + w.h >= screen.y + screen.h
}
