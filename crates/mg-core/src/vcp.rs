//! VCP codes Monitor Gobloon uses (MCCS 2.2) and the names of their values.

pub const BRIGHTNESS: u8 = 0x10;
pub const CONTRAST: u8 = 0x12;
pub const COLOR_PRESET: u8 = 0x14;
pub const INPUT: u8 = 0x60;
pub const VOLUME: u8 = 0x62;
pub const POWER: u8 = 0xD6;

/// POWER values: on, and the standby the monitor wakes from by DDC/CI or a signal.
pub const POWER_ON: u32 = 0x01;
pub const POWER_STANDBY: u32 = 0x04;

/// The i18n key and number of an input source (`input-dp` with n = 1); None for codes without
/// a common meaning (shown as their number).
pub fn input_name(value: u16) -> Option<(&'static str, u16)> {
    Some(match value {
        0x01 => ("input-vga", 1),
        0x02 => ("input-vga", 2),
        0x03 => ("input-dvi", 1),
        0x04 => ("input-dvi", 2),
        0x05 => ("input-composite", 1),
        0x06 => ("input-composite", 2),
        0x07 => ("input-svideo", 1),
        0x08 => ("input-svideo", 2),
        0x0C => ("input-component", 1),
        0x0D => ("input-component", 2),
        0x0F => ("input-dp", 1),
        0x10 => ("input-dp", 2),
        0x11 => ("input-hdmi", 1),
        0x12 => ("input-hdmi", 2),
        0x13 => ("input-hdmi", 3),
        0x1B => ("input-usbc", 1),
        0x1C => ("input-usbc", 2),
        _ => return None,
    })
}

/// The i18n key and colour temperature (0 = none) of a colour preset value.
pub fn preset_name(value: u16) -> Option<(&'static str, u16)> {
    Some(match value {
        0x01 => ("preset-srgb", 0),
        0x02 => ("preset-native", 0),
        0x03 => ("preset-kelvin", 4000),
        0x04 => ("preset-kelvin", 5000),
        0x05 => ("preset-kelvin", 6500),
        0x06 => ("preset-kelvin", 7500),
        0x07 => ("preset-kelvin", 8200),
        0x08 => ("preset-kelvin", 9300),
        0x09 => ("preset-kelvin", 10000),
        0x0A => ("preset-kelvin", 11500),
        0x0B => ("preset-user", 1),
        0x0C => ("preset-user", 2),
        0x0D => ("preset-user", 3),
        _ => return None,
    })
}

/// Inputs are often read back with extra bits set (`0x0F0F`): the low byte is the input.
pub fn input_value(raw: u32) -> u16 {
    (raw & 0xFF) as u16
}

#[cfg(test)]
mod tests {
    #[test]
    fn names() {
        assert_eq!(super::input_name(0x0F), Some(("input-dp", 1)));
        assert_eq!(super::input_value(0x0F0F), 0x0F);
        assert_eq!(super::preset_name(0x05), Some(("preset-kelvin", 6500)));
        assert_eq!(super::preset_name(0x55), None);
    }
}
