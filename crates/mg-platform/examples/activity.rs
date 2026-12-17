//! Prints, every second, what counts as use without keys or the mouse: a program keeping the
//! display on, the windows of programs playing sound (of a browser: those showing the playing
//! media), the media playing in the system's media controls, a gamepad played. Read-only.
//! `cargo run -p mg-platform --example activity [seconds]`

use mg_platform::activity::{self, Gamepads};

fn main() {
    mg_platform::dpi_aware();
    let secs: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    let mut pads = Gamepads::new();
    for _ in 0..secs {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let windows: Vec<String> = activity::playing_windows()
            .iter()
            .map(|r| format!("{}x{} at {},{}", r.w, r.h, r.x, r.y))
            .collect();
        println!(
            "display kept on: {:5}  gamepad played: {:5}  windows with sound: {:?}  media playing: {:?}",
            activity::display_required(),
            pads.moved(),
            windows,
            activity::playing_media()
        );
    }
}
