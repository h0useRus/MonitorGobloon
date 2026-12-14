# Contributing to Monitor Gobloon

Thanks for wanting to help! Monitor Gobloon is a small tray app, and most of what makes it better comes from people
telling how it works with their screens.

**Quick links:** [Website](https://h0userus.github.io/monitor-gobloon/) ·
[Discord](https://discord.gg/8cd9APqwG4) · [Issues](https://github.com/h0useRus/MonitorGobloon/issues) ·
[Discussions](https://github.com/h0useRus/MonitorGobloon/discussions)

## What you can do

| You want to… | Do this |
| --- | --- |
| Ask how something works | [Discord](https://discord.gg/8cd9APqwG4) is the fastest |
| Report a bug | [New issue → Something doesn't work](https://github.com/h0useRus/MonitorGobloon/issues/new/choose); attach the log |
| Suggest a feature | [New issue → Idea](https://github.com/h0useRus/MonitorGobloon/issues/new/choose), or a discussion if it needs talking through |
| Translate | See [Translations](#translations) below |
| Write code | Read on |

## A good bug report

1. **The log:** `MonitorGobloon.log` in `%APPDATA%\MonitorGobloon` (or next to the program for a portable copy).
2. **Your screens:** the models, how each is connected (DisplayPort, HDMI, USB-C, a dock) and the graphics card.
   Brightness, contrast, volume, input and colour go over DDC/CI, and what works depends on the monitor and the
   cable.

Plus the version (bottom right of the panel) and the steps.

## Translations

The app's texts are [Fluent](https://projectfluent.org/) files in [`lang/`](../lang), one per language
(`en.ftl` is the original). To fix a translation, edit the file and open a pull request, or post the corrected
lines in an issue.

A new language: copy `en.ftl` to `<code>.ftl` (e.g. `pl.ftl`), translate the text after each `=`, and keep the
keys and `{ $placeholders }` as they are. To try it without building, put a `lang` folder with your file next to
`MonitorGobloon.exe` and pick it in the panel's settings. "Monitor Gobloon" stays untranslated.

## Code

Monitor Gobloon is written in Rust; the panel uses [egui](https://github.com/emilk/egui). The Rust version is
pinned in [`rust-toolchain.toml`](../rust-toolchain.toml); `rustup` installs it on the first build. Windows 10/11
with Visual Studio Build Tools (C++ workload).

```sh
git clone https://github.com/h0useRus/MonitorGobloon
cd MonitorGobloon
git switch dev
cargo build
target\debug\MonitorGobloon.exe
```

Debug builds use their own window and instance names, so they run next to an installed copy. Set
`MONITOR_GOBLOON_DATA` to a folder to keep their settings apart too. `MONITOR_GOBLOON_DEMO=1` opens the panel with
made-up screens, no tray needed.

| Crate | What it does |
| --- | --- |
| `monitor-gobloon` | The tray app (`MonitorGobloon.exe`): owns the screens, sleep timers, hotkeys and the filter |
| `monitor-gobloon-panel` | The panel (`MonitorGobloonPanel.exe`, egui), open only while you use it |
| `mg-app` | What both share: data folder, settings file, languages, icons, log |
| `mg-core` | Plain logic with tests: settings, hotkeys, DDC/CI capabilities, EDID, filter curves, messages |
| `mg-platform` | Every Windows call: displays, DDC/CI, HDR, gamma, black overlays, hotkeys, messages |

Before a pull request: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`. Commits are [Conventional Commits](https://www.conventionalcommits.org/) with the crate
as scope (`feat(mg-platform): …`): the release version is computed from them.
