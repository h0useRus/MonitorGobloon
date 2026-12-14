//! The colour filters as channel gains, a gamma ramp per screen (SetDeviceGammaRamp) and a
//! colour matrix for the whole desktop (the magnifier's full-screen colour effect, used where
//! Windows refuses the ramp).

use crate::settings::Filter;

/// Red, green and blue gains for `filter` at `strength` (0..=1); 1.0 = unchanged.
pub fn gains(filter: Filter, strength: f32) -> [f32; 3] {
    let s = strength.clamp(0.0, 1.0);
    // At full strength: red keeps only red; warm is about a 3400 K lamp.
    let target = match filter {
        Filter::Off => return [1.0; 3],
        Filter::Red => [1.0, 0.0, 0.0],
        Filter::Warm => [1.0, 0.74, 0.47],
    };
    target.map(|t| 1.0 - s * (1.0 - t))
}

/// A gamma ramp: 256 values per channel, red, green, blue, as SetDeviceGammaRamp takes it.
pub fn ramp(gains: [f32; 3]) -> [[u16; 256]; 3] {
    let mut r = [[0u16; 256]; 3];
    for (channel, g) in r.iter_mut().zip(gains) {
        for (i, v) in channel.iter_mut().enumerate() {
            *v = (i as f32 * 257.0 * g).round().clamp(0.0, 65535.0) as u16;
        }
    }
    r
}

/// A 5x5 colour matrix (row-major, as MAGCOLOREFFECT) that scales each channel.
pub fn matrix(gains: [f32; 3]) -> [f32; 25] {
    let mut m = [0.0f32; 25];
    m[0] = gains[0];
    m[6] = gains[1];
    m[12] = gains[2];
    m[18] = 1.0;
    m[24] = 1.0;
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_is_identity() {
        let r = ramp(gains(Filter::Off, 1.0));
        assert_eq!(r[1][0], 0);
        assert_eq!(r[1][255], 65535);
        assert_eq!(r[2][128], 128 * 257);
    }

    #[test]
    fn red_drops_green_and_blue() {
        assert_eq!(gains(Filter::Red, 1.0), [1.0, 0.0, 0.0]);
        let g = gains(Filter::Red, 0.5);
        assert!((g[1] - 0.5).abs() < 1e-6);
        let w = gains(Filter::Warm, 1.0);
        assert!(w[0] > w[1] && w[1] > w[2]);
        assert_eq!(matrix(g)[6], g[1]);
    }
}
