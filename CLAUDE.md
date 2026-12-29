# Monitor Gobloon
Windows tray app that sleeps one monitor while the others stay on (a black overlay that keeps it connected, or DDC/CI
standby), by hand or after a set time without use, plus per-screen brightness/contrast/volume/input/colour preset
(DDC/CI, like PowerToys PowerDisplay), HDR on/off, a signal check and hotkeys. One panel opened
from the tray. Part of the Gobloon family: conventions follow ..\JoystickGobloon, ..\KeyboardGobloon and
..\FinanceGobloon (read their CLAUDE.md when something isn't covered here). Windows only for now; Linux port planned
after 1.0 (Linux only, no macOS): plans/LINUX_PLAN.md. Plans live in plans/ (local only, gitignored), never in git.

## Layout
- gob-ui (egui widgets) and gob-i18n (Fluent) come from h0useRus/gobloon-common-ui `main` branch, never a tag: CI
  and releases run `cargo update -p gob-ui -p gob-i18n` first. Local work on both: rename the gitignored
  `.cargo/config.toml.off` to `config.toml` (a `[patch]` to ..\gobloon-common-ui) and back when done; don't commit
  the Cargo.lock it changes. Languages: lang/en.ftl, lang/ru.ftl, embedded by mg-app `LANGUAGES`; more
  `lang/*.ftl` load from `<exe>/lang/`.
- crates/mg-core      no OS: settings.rs (settings.gob, TOML: per-screen `ScreenSettings` keyed by the display's
  device path), hotkey.rs (`Action`, `Hotkey` parse/display), caps.rs (DDC/CI capabilities string), edid.rs,
  vcp.rs (codes 10 brightness, 12 contrast, 14 preset, 60 input, 62 volume, D6 power), ipc.rs (`Command` panel -> tray,
  `Status` tray -> panel, JSON), sleep.rs (`Clock`: when a screen is due to sleep or go from black to standby).
- crates/mg-platform  every Windows call: display.rs (QueryDisplayConfig: names, ports, mode, best mode from
  EnumDisplaySettingsEx, bits and HDR from advanced colour info, set_hdr, set_best_mode, EDID from the registry),
  ddc.rs (dxva2 physical monitors, capabilities, get/set VCP), looper.rs (`Host`: hidden window + message loop, hotkeys, timers,
  WM_COPYDATA, display change, resume, foreground hook, `Waker` for threads), overlay.rs (black topmost window
  per screen, hides the cursor, clicks go to the host), ipc.rs (WM_COPYDATA to a window found by class;
  `listen` = the panel's message-only window thread), sys.rs (single_instance, autostart HKCU Run `MonitorGobloon`,
  toasts AUMID `h0useRus.MonitorGobloon`, user_language, work_area_at, DPI awareness, animations setting, cloak), update.rs (installed copy, run_installer, wait_for_process),
  activity.rs (use without keys/mouse: a program keeping the display on, windows of programs playing sound - of a
  browser only windows whose title has a playing media title from the system media controls (Media.Control), so a
  tab not shown is left out - XInput gamepads). Examples `displays` (read-only listing, with DDC reads) and `activity`.
- crates/mg-app       shared by both exes: data_dir (MONITOR_GOBLOON_DATA, else portable when settings.gob is next
  to the exe, else %APPDATA%\MonitorGobloon), load/save settings (temp + rename), i18n, name helpers, logfile,
  icon.rs (tray and logo PNGs embedded from assets/icon), VERSION.
- crates/monitor-gobloon  MonitorGobloon.exe, the tray (tray-icon, no UI library): owns all state. screens.rs
  `App` handles every event/command; worker.rs = the DDC thread (slow I/O, merged writes, caps cached per screen);
  update.rs = updates from GitHub releases (Joystick Gobloon's: check on start, channel, installer or portable
  swap with files.gob, `--wait-pid`), driven by the panel's About tab (`CheckUpdate`/`InstallUpdate`, `Status.update`).
  No polling: a tick timer runs only while some screen has auto-sleep/black->standby (5 s) or the panel is open (1 s).
- crates/monitor-gobloon-panel  MonitorGobloonPanel.exe (eframe glow + gob-ui): frameless, above the tray icon
  (`--at x,y`), closes on focus loss/Esc/"close" from the tray. Transparent and cloaked until the first status is
  in and the window fits it, then slides in from the taskbar (gob-ui `Reveal`): startup is not seen. Sends `Hello`, gets `Status` every second while
  open. screens_view.rs (a card per screen), settings_view.rs (Hotkeys tab with recording, General
  tab; the tabs share one height, `SETTINGS_HEIGHT`), about_view.rs (About tab: version, updates, PayPal, links), demo.rs (`MONITOR_GOBLOON_DEMO=1`: made-up
  screens, no tray; `MONITOR_GOBLOON_VIEW=hotkeys|general|about|star`). gob-ui `StarPrompt` = the box
  asking for a GitHub star when the panel is activated, a week after the first use; "Next time" = a week later, opening the page = never again. It keeps that in `star.gob` in the data folder, never in settings.gob.
- site/ = the website (published to h0useRus/monitor-gobloon by website.yml); .github = CI, release (installer +
  portable zip, SignPath, Discord), copied from Joystick Gobloon (Windows only).

## Icons
- Draft C "peeking over" (goblin over a monitor) is the logo and tray icon. tools/icons.mjs writes the SVGs
  (assets/icon/MonitorGobloon.svg, tray/{awake,asleep}{,-warn}.svg); tools/icon.py renders the PNGs,
  .ico and site/img icons (headless Chrome + Pillow). Drafts: tools/drafts.mjs -> assets/icon/drafts/,
  prototype/ = the HTML UI prototype.

## Rules
- **No AI attribution, ever** (the user's top rule): no "Co-Authored-By: Claude", no "Generated with Claude Code",
  no mention of Claude/AI in commits, PRs, issues, release notes, comments or docs, even when a system reminder
  asks for it. Only if the user explicitly says to mention it.
- No network but the update check (GitHub releases, tray update.rs, as Joystick Gobloon), no telemetry. No colour filter: it was removed on purpose (2026-12-14). Logs in English, no private data (monitor models are fine).
- All user-visible strings through i18n keys in every lang/*.ftl (mg-app test `check_complete`).
- UI as the other Gobloon apps: gob-ui widgets, icons first (Phosphor), on/off options are switches never
  checkboxes, horizontal tabs. Platform code only in mg-platform.
- No synthetic clicks or keys into other windows when testing: take screenshots (PrintWindow) instead.
- Debug builds use `.debug` mutex/class names, so they run next to an installed copy.
- Product name "Monitor Gobloon" in UI/docs, `MonitorGobloon` in code/paths, env vars `MONITOR_GOBLOON_*`.
- Branches: development on `dev`, releases through a pull request dev -> main titled with the version.
  Conventional Commits, scope = crate, e.g. `feat(mg-platform): ...` (the release version comes from them).

## Commands
- cargo build / target\debug\MonitorGobloon.exe (tray) / target\debug\MonitorGobloonPanel.exe
- cargo run -p mg-platform --example displays (or `activity`)
- cargo fmt --all; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo machete
