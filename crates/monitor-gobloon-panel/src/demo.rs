//! Sample screens for screenshots (MONITOR_GOBLOON_DEMO=1): two ultrawides over DisplayPort, one
//! below its best mode, and a laptop screen without DDC/CI, asleep.

use mg_core::ipc::{Asleep, Choice, Ddc, Encoding, Level, Port, ScreenStatus, Status, Usage};

fn dell(n: u8, primary: bool, hz: u32, bits: u8) -> ScreenStatus {
    ScreenStatus {
        key: format!("demo-{n}"),
        number: n,
        name: "DELL S3422DWG".into(),
        port: Port::DisplayPort,
        width: 3440,
        height: 1440,
        primary,
        hz,
        best_hz: 144,
        bits: Some(bits),
        best_bits: Some(10),
        encoding: Some(Encoding::Rgb),
        hdr_supported: true,
        hdr_on: true,
        ddc: Some(Ddc {
            brightness: Some(Level {
                value: 75,
                max: 100,
            }),
            contrast: Some(Level {
                value: 75,
                max: 100,
            }),
            volume: Some(Level {
                value: 50,
                max: 100,
            }),
            input: Some(Choice {
                value: 0x0F,
                options: vec![0x0F, 0x11, 0x12],
            }),
            preset: Some(Choice {
                value: 0x0B,
                options: vec![0x05, 0x08, 0x0B, 0x0C],
            }),
            standby: true,
        }),
        ddc_read: true,
        asleep: None,
        idle_secs: if primary { 4 } else { 212 },
    }
}

pub fn status() -> Status {
    let laptop = ScreenStatus {
        key: "demo-3".into(),
        number: 3,
        name: String::new(),
        port: Port::Internal,
        width: 2560,
        height: 1600,
        hz: 120,
        best_hz: 120,
        bits: Some(8),
        best_bits: Some(8),
        ddc_read: true,
        asleep: Some(Asleep {
            standby: false,
            secs: 1440,
        }),
        idle_secs: 1840,
        ..Default::default()
    };
    Status {
        screens: vec![dell(1, false, 144, 10), dell(2, true, 100, 8), laptop],
        usage: Usage {
            memory: 2_830_000,
            cpu_tenths: 0,
        },
        update: mg_core::ipc::UpdateState::Available {
            version: "0.2.0".into(),
        },
        ..Default::default()
    }
}
