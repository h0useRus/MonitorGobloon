//! The DDC/CI capabilities string a monitor reports (MCCS): which VCP codes it supports and,
//! for some, which values (`60(0F 10 11)` = these inputs).

use std::collections::BTreeMap;

/// VCP code -> the values it lists (empty: any value up to its maximum).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Caps {
    pub vcp: BTreeMap<u8, Vec<u16>>,
    pub model: Option<String>,
}

impl Caps {
    pub fn has(&self, code: u8) -> bool {
        self.vcp.contains_key(&code)
    }

    pub fn values(&self, code: u8) -> &[u16] {
        self.vcp.get(&code).map_or(&[], Vec::as_slice)
    }
}

/// The text inside `name(...)` at the top level of the string, if any.
fn section<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth -= 1,
            _ if depth <= 1
                && bytes.len() > i + name.len()
                && bytes[i..i + name.len()].eq_ignore_ascii_case(name.as_bytes()) =>
            {
                let before = if i == 0 { b'(' } else { bytes[i - 1] };
                let after = bytes[i + name.len()];
                if !before.is_ascii_alphanumeric() && after == b'(' {
                    let start = i + name.len() + 1;
                    let mut d = 1;
                    for (j, &b) in bytes[start..].iter().enumerate() {
                        match b {
                            b'(' => d += 1,
                            b')' => {
                                d -= 1;
                                if d == 0 {
                                    return Some(&s[start..start + j]);
                                }
                            }
                            _ => {}
                        }
                    }
                    return Some(&s[start..]);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Parses a capabilities string; unknown parts are skipped, never an error.
pub fn parse(s: &str) -> Caps {
    let mut caps = Caps {
        model: section(s, "model").map(|m| m.trim().to_string()),
        ..Caps::default()
    };
    let Some(vcp) = section(s, "vcp") else {
        return caps;
    };
    let bytes = vcp.as_bytes();
    let mut i = 0;
    let mut last: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_hexdigit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_hexdigit() {
                i += 1;
            }
            if let Ok(code) = u8::from_str_radix(&vcp[start..i], 16) {
                caps.vcp.entry(code).or_default();
                last = Some(code);
            }
            continue;
        }
        if b == b'(' {
            // The values of the code before it, up to the matching ')'.
            let start = i + 1;
            let mut depth = 1;
            i += 1;
            while i < bytes.len() && depth > 0 {
                match bytes[i] {
                    b'(' => depth += 1,
                    b')' => depth -= 1,
                    _ => {}
                }
                i += 1;
            }
            let end = if depth == 0 { i - 1 } else { i };
            let inner = &vcp[start..end];
            if let Some(code) = last {
                let values = inner
                    .split(|c: char| !c.is_ascii_hexdigit())
                    .filter(|t| !t.is_empty())
                    .filter_map(|t| u16::from_str_radix(t, 16).ok())
                    .collect();
                caps.vcp.insert(code, values);
            }
            continue;
        }
        i += 1;
    }
    caps
}

#[cfg(test)]
mod tests {
    use super::*;

    // A Dell S3422DWG-like string.
    const DELL: &str = "(prot(monitor)type(LCD)model(S3422DWG)cmds(01 02 03 07 0C E3 F3)vcp(02 04 05 08 10 12 14(01 04 05 06 08 09 0B 0C) 16 18 1A 52 60( 0F 10 11 12) AA(01 02 FF) AC AE B2 B6 C6 C8 C9 D6(01 04 05) DC(00 03 05) DF E0 E1 E2(00 02 04 0B 0C 0D 0F 10 11 13 14 1B 1D 23 24 27) F0(00 05 06 0C) F1 F2 FD)mswhql(1)asset_eep(40)mccs_ver(2.1))";

    #[test]
    fn reads_codes_and_values() {
        let c = parse(DELL);
        assert_eq!(c.model.as_deref(), Some("S3422DWG"));
        assert!(c.has(0x10) && c.has(0x12) && !c.has(0x62));
        assert_eq!(c.values(0x60), &[0x0F, 0x10, 0x11, 0x12]);
        assert_eq!(c.values(0xD6), &[1, 4, 5]);
        assert_eq!(c.values(0x14), &[1, 4, 5, 6, 8, 9, 0x0B, 0x0C]);
        assert!(c.values(0x10).is_empty());
        assert!(c.has(0xFD));
    }

    #[test]
    fn broken_strings_give_what_they_can() {
        assert_eq!(parse(""), Caps::default());
        let c = parse("vcp(10 12 60(0F 11");
        assert!(c.has(0x10));
        assert_eq!(c.values(0x60), &[0x0F, 0x11]);
        // vcpname(...) is not vcp(...).
        let c = parse("(vcpname(10(Bright))vcp(12))");
        assert!(c.has(0x12) && !c.has(0x10));
    }
}
