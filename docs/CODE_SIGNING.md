# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org)

## What is signed

Final releases of Monitor Gobloon published on the
[Releases page](https://github.com/h0useRus/MonitorGobloon/releases):

- `MonitorGobloon.exe` and `MonitorGobloonPanel.exe` (in the installer and in the portable zip);
- the installer `MonitorGobloon-<version>-setup.exe`.

Pre-release (alpha) builds are not signed.

Every signed file is built from the source code in this repository by GitHub Actions
([release.yml](../.github/workflows/release.yml)) and submitted to SignPath from that workflow;
nothing is built or signed on a personal computer.

SignPath artifact configurations used by the workflow: [app](../.github/signpath/app.xml),
[installer](../.github/signpath/installer.xml).

## Team roles

- Committers and reviewers: [h0use](https://github.com/h0useRus)
- Approvers: [h0use](https://github.com/h0useRus)

Every signing request is approved manually by an approver.

## Privacy policy

This program will not transfer any information to other networked systems unless specifically
requested by the user or the person installing or operating it.

Monitor Gobloon works on the local computer: it talks to the connected monitors (DDC/CI), changes
Windows display settings (HDR, display mode) and stores its settings and log in
`%APPDATA%\MonitorGobloon`. Links in the *About* page open in the web browser only when you click them.

Network access happens only for the **update check**: on startup (unless *Check for a new version on
startup* is switched off in Settings → General) and when you press *Check for updates* in *About*, it asks
`api.github.com` for the latest release of this project and, when there is a newer one, downloads it from
GitHub and installs it (on startup without asking, since that is what the switch is for; from *About* when
you press *Update now*).

No personal data, telemetry or usage statistics are collected or sent.
