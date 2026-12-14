<p align="center"><img src="assets/icon/MonitorGobloon-256.png" width="128" alt="Monitor Gobloon"></p>

# Monitor Gobloon

Windows only turns all screens off at once, and disconnecting one moves and resizes your windows. Monitor Gobloon
is a small tray app that sleeps one monitor and keeps the others on.

- Sleep a screen by hand, or automatically after a set time without use. Great if you have an OLED, to help
  prevent burn-in.
- The black screen stays connected, so windows don't move. Or let the monitor go to standby.
- Real brightness, contrast and volume per screen, plus its input (DisplayPort, HDMI, USB-C) and colour preset,
  over DDC/CI.
- HDR on/off per screen.
- Signal check: warns when a screen runs below its best refresh rate or bit depth, or sends
  subsampled colour (YCbCr 4:2:2 or 4:2:0) instead of RGB.
- Hotkeys you can change for sleep/wake, HDR and brightness.
- Updates itself from GitHub releases (final releases, or alpha builds too); the About page has
  the version, links and a way to support development.
- No account, no telemetry: the update check is the only network access, and it can be turned off.

Everything is in one panel: click the goblin in the tray.

**Website:** https://h0userus.github.io/monitor-gobloon/ ·
**Download:** [latest release](https://github.com/h0useRus/MonitorGobloon/releases/latest) (installer or portable zip) ·
**Discord:** https://discord.gg/8cd9APqwG4

<p align="center"><img src="site/img/panel.png" width="320" alt="The Monitor Gobloon panel"></p>

## Building

Windows 10/11, Visual Studio Build Tools (C++ workload); the Rust version is pinned in `rust-toolchain.toml`.

```sh
cargo build --release
target\release\MonitorGobloon.exe
```

See [.github/CONTRIBUTING.md](.github/CONTRIBUTING.md) for the crates and how to help.

## License

MIT, see [LICENSE](LICENSE).
