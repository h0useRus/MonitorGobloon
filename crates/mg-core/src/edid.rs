//! What a monitor's EDID says about its best signal: colour depth (EDID 1.4) and its native
//! resolution (the first detailed timing).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EdidInfo {
    /// Bits per colour the monitor takes at most, when it says (EDID 1.4, digital input).
    pub max_bits: Option<u8>,
    /// Native resolution.
    pub native: Option<(u32, u32)>,
}

pub fn parse(edid: &[u8]) -> EdidInfo {
    let mut info = EdidInfo::default();
    if edid.len() < 128 || edid[..8] != [0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0] {
        return info;
    }
    let input = edid[20];
    if edid[18] == 1 && edid[19] >= 4 && input & 0x80 != 0 {
        info.max_bits = match (input >> 4) & 0x07 {
            1 => Some(6),
            2 => Some(8),
            3 => Some(10),
            4 => Some(12),
            5 => Some(14),
            6 => Some(16),
            _ => None,
        };
    }
    let d = &edid[54..72];
    if d[0] != 0 || d[1] != 0 {
        let w = u32::from(d[2]) | (u32::from(d[4]) & 0xF0) << 4;
        let h = u32::from(d[5]) | (u32::from(d[7]) & 0xF0) << 4;
        if w > 0 && h > 0 {
            info.native = Some((w, h));
        }
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(bits: u8) -> Vec<u8> {
        let mut e = vec![0u8; 128];
        e[..8].copy_from_slice(&[0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0]);
        e[18] = 1;
        e[19] = 4;
        e[20] = 0x80 | (bits << 4) | 0x05;
        // 3440x1440: active 0xD70 x 0x5A0.
        e[54] = 0x01;
        e[55] = 0x1D;
        e[56] = 0x70;
        e[58] = 0xD0;
        e[59] = 0xA0;
        e[61] = 0x50;
        e
    }

    #[test]
    fn reads_depth_and_native_mode() {
        let i = parse(&sample(3));
        assert_eq!(i.max_bits, Some(10));
        assert_eq!(i.native, Some((3440, 1440)));
        assert_eq!(parse(&sample(2)).max_bits, Some(8));
        let mut old = sample(3);
        old[19] = 3;
        assert_eq!(parse(&old).max_bits, None);
        assert_eq!(parse(&[0; 10]), EdidInfo::default());
    }
}
