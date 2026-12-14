//! The app pictures, drawn from assets/icon/*.svg (tools/icons.mjs, tools/icon.py) and embedded
//! as PNG: the logo for the panel, and the tray goblin whose screen tells the state.

/// What the tray icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Awake,
    /// A screen is asleep.
    Asleep,
    Red,
    Warm,
}

/// Square RGBA pixels.
pub struct Image {
    pub rgba: Vec<u8>,
    pub size: u32,
}

macro_rules! tray_pngs {
    ($state:literal) => {
        [
            (
                16,
                include_bytes!(concat!("../../../assets/icon/tray/", $state, "-16.png")).as_slice(),
            ),
            (
                20,
                include_bytes!(concat!("../../../assets/icon/tray/", $state, "-20.png")).as_slice(),
            ),
            (
                24,
                include_bytes!(concat!("../../../assets/icon/tray/", $state, "-24.png")).as_slice(),
            ),
            (
                32,
                include_bytes!(concat!("../../../assets/icon/tray/", $state, "-32.png")).as_slice(),
            ),
        ]
    };
}

type Set = [(u32, &'static [u8]); 4];
const AWAKE: Set = tray_pngs!("awake");
const AWAKE_WARN: Set = tray_pngs!("awake-warn");
const ASLEEP: Set = tray_pngs!("asleep");
const ASLEEP_WARN: Set = tray_pngs!("asleep-warn");
const RED: Set = tray_pngs!("red");
const RED_WARN: Set = tray_pngs!("red-warn");
const WARM: Set = tray_pngs!("warm");
const WARM_WARN: Set = tray_pngs!("warm-warn");
const LOGO_64: &[u8] = include_bytes!("../../../assets/icon/MonitorGobloon-64.png");
const LOGO_256: &[u8] = include_bytes!("../../../assets/icon/MonitorGobloon-256.png");

fn decode(bytes: &[u8]) -> Image {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().expect("embedded PNG");
    let mut rgba = vec![0; reader.output_buffer_size().expect("PNG size")];
    let info = reader.next_frame(&mut rgba).expect("embedded PNG");
    rgba.truncate(info.buffer_size());
    Image {
        rgba,
        size: info.width,
    }
}

/// The tray goblin: the largest drawn size up to `size` (16, 20, 24 or 32); `warn` adds the
/// signal warning badge.
pub fn tray(look: Look, warn: bool, size: u32) -> Image {
    let set = match (look, warn) {
        (Look::Awake, false) => &AWAKE,
        (Look::Awake, true) => &AWAKE_WARN,
        (Look::Asleep, false) => &ASLEEP,
        (Look::Asleep, true) => &ASLEEP_WARN,
        (Look::Red, false) => &RED,
        (Look::Red, true) => &RED_WARN,
        (Look::Warm, false) => &WARM,
        (Look::Warm, true) => &WARM_WARN,
    };
    let (_, bytes) = set
        .iter()
        .rev()
        .find(|(s, _)| *s <= size)
        .unwrap_or(&set[0]);
    decode(bytes)
}

/// The logo, 64 px (window icon) or 256 px.
pub fn logo(large: bool) -> Image {
    decode(if large { LOGO_256 } else { LOGO_64 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_decode_to_rgba() {
        for look in [Look::Awake, Look::Asleep, Look::Red, Look::Warm] {
            for warn in [false, true] {
                for size in [16, 20, 24, 32] {
                    let img = tray(look, warn, size);
                    assert_eq!(img.size, size);
                    assert_eq!(img.rgba.len(), (size * size * 4) as usize);
                }
            }
        }
        assert_eq!(tray(Look::Awake, false, 48).size, 32);
        assert_eq!(logo(true).rgba.len(), 256 * 256 * 4);
    }
}
