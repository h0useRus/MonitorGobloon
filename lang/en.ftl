# Monitor Gobloon, English (the default language). Another language is one file: copy this
# one to lang/<code>.ftl, translate the right-hand sides and put it next to the app.
language-name = English

# Tray
tray-sleep-others = Sleep other screens
tray-wake-all = Wake all screens
tray-settings = Settings
tray-exit = Quit
tray-tooltip = { $on ->
    [one] 1 screen on
   *[other] { $on } screens on
}{ $asleep ->
    [0] {""}
   *[other] , { $asleep } asleep
}
toast-signal = Screen { $n } ({ $name }) runs below its best
signal-hz = Runs at { $now } Hz, { $best } Hz is available
signal-bits = { $now }-bit colour, { $best }-bit is available
signal-subsampled = Colour sent as { $format }: text looks soft. RGB needs more bandwidth: a lower refresh rate or a better cable

# Ports, inputs, presets
port-dp = DisplayPort
port-hdmi = HDMI
port-dvi = DVI
port-vga = VGA
port-usbc = USB-C
port-internal = Built-in
port-other = Other
screen-builtin = Built-in display
input-vga = VGA { $n }
input-dvi = DVI { $n }
input-composite = Composite { $n }
input-svideo = S-Video { $n }
input-component = Component { $n }
input-dp = DisplayPort { $n }
input-hdmi = HDMI { $n }
input-usbc = USB-C { $n }
input-other = Input { $code }
preset-srgb = sRGB
preset-native = Native
preset-kelvin = { $n } K
preset-user = User { $n }
preset-other = Preset { $code }

# Panel
panel-sleep-others = Sleep other screens
panel-wake-all = Wake all screens
panel-settings = Settings
panel-back = Back
panel-close = Close
panel-no-screens = No screens found.
panel-no-tray = Monitor Gobloon is not running. Start it to control your screens.
panel-start = Start Monitor Gobloon
panel-usage = Monitor Gobloon: { $mem } MB · CPU { $cpu } %
panel-usage-tip = What the tray app uses (memory, and CPU over the last second). This panel uses { $panel } MB while open, and nothing once closed.
screen-main = Main
screen-sleep = Sleep
screen-wake = Wake
screen-awake = Awake
screen-idle = idle { $time }
screen-idle-of = idle { $time } of { $limit }
screen-asleep-black = Asleep · black screen
screen-asleep-standby = Asleep · standby
screen-standby-in = standby in { $time }
screen-hdr = HDR
screen-sdr = SDR
screen-sdr-tip = This screen has no HDR
screen-best = Switch to best
screen-reading = Reading the monitor's controls…
screen-no-ddc = No DDC/CI on this screen: brightness, contrast, volume and input are not available.
screen-brightness = Brightness
screen-contrast = Contrast
screen-volume = Volume
screen-input = Input
screen-color = Colour
screen-sleep-options = Sleep options
screen-when-asleep = When asleep
screen-standby = Standby
screen-standby-tip = The monitor's own power saving over DDC/CI. Some monitors then disconnect, and Windows moves their windows.
screen-standby-none = This monitor cannot go to standby over DDC/CI.
screen-black = Black-screen
screen-black-tip = A black screen: it stays connected, windows never move.
screen-auto-sleep = Auto-sleep after
screen-black-to-standby = Black-screen after
duration-off = Off
duration-min = { $n } min
duration-h = { $n } h

# Settings
settings-hotkeys = Hotkeys
settings-general = General
settings-press = Press keys…
settings-none = None
settings-hotkeys-help = Click a key and press the new combination. Esc cancels, Backspace clears.
settings-taken = Another program uses these keys.
hotkey-sleep = Sleep or wake screen { $n }
hotkey-sleep-others = Sleep all other screens
hotkey-wake-all = Wake all screens
hotkey-hdr = HDR on/off, screen under the pointer
hotkey-brighter = Brighter, screen under the pointer
hotkey-dimmer = Dimmer, screen under the pointer
settings-autostart = Start with Windows
settings-click-wakes = Wake a black screen on click
settings-hide-cursor = Hide the pointer on a black screen
settings-fullscreen = A full-screen game or video counts as use
settings-playing = A video in a window or a gamepad counts as use
settings-signal = Check the signal of each screen
settings-signal-toast = Notify when a screen runs below its best
settings-theme = Theme
theme-system = System
theme-light = Light
theme-dark = Dark
settings-language = Language
settings-accent = Accent colour
settings-accent-reset = Back to the Gobloon green
settings-language-system = Windows' language
settings-version = Version { $version }

## About and updates
settings-about = About
settings-check-updates = Check for a new version on startup and install it
about-text = Sleeps one screen while the others stay on, and sets each screen's brightness, volume and input.
about-alpha = alpha build
about-created = Created by { $name }
about-support = Support development
about-support-tip = Contribute via PayPal
about-site = Website
about-source = Source code
about-issues = Report a problem
about-releases = Releases
about-license = Free and open source under the MIT license.
star-title = Do you like Monitor Gobloon?
star-text = A star on GitHub helps other people find it. The Star button is at the top right of the page.
star-open = Star on GitHub
star-later = Next time
update-check = Check for updates
update-channel-release = Releases only
update-channel-release-tip = Updates bring final releases only, as tested as they get.
update-channel-alpha = Alpha builds too
update-channel-alpha-tip = Updates bring the newest build: alpha builds with the latest changes as soon as they are out, and final releases.
update-channel-tip = Which builds update Monitor Gobloon
update-checking = Looking for a new version…
update-latest = You have the latest version
update-available = Version { $version } is available
update-install = Update now
update-downloading = Downloading version { $version }…
update-error = Could not check for updates
update-debug = Debug builds do not update themselves
update-install-error = Could not install the update: { $error }
