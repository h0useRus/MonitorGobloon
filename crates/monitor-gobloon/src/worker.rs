//! The `mg-ddc` thread: every DDC/CI call (tens of milliseconds each, the capabilities string up
//! to two seconds), so the tray never waits for a monitor. Writes queued while one runs are
//! merged: a dragged slider sends only its last value.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use mg_core::caps::{self, Caps};
use mg_core::ipc::{Choice, Ddc, Level};
use mg_core::vcp;
use mg_platform::ddc::Monitor;
use mg_platform::looper::Waker;

pub enum Job {
    /// Read the capabilities (once per monitor) and the current values.
    Read {
        key: String,
        hmonitor: isize,
    },
    Set {
        key: String,
        hmonitor: isize,
        code: u8,
        value: u32,
    },
    Quit,
}

/// A finished read: None = no DDC/CI.
pub struct ReadResult {
    pub key: String,
    pub ddc: Option<Ddc>,
}

pub type Results = Arc<Mutex<Vec<ReadResult>>>;

pub fn start(waker: Waker) -> (Sender<Job>, Results) {
    let (tx, rx) = channel();
    let results: Results = Arc::default();
    let out = results.clone();
    let _ = std::thread::Builder::new()
        .name("mg-ddc".into())
        .spawn(move || run(rx, out, waker));
    (tx, results)
}

struct Open {
    hmonitor: isize,
    monitor: Monitor,
}

fn run(rx: Receiver<Job>, results: Results, waker: Waker) {
    let mut open: HashMap<String, Open> = HashMap::new();
    let mut caps_of: HashMap<String, Option<Caps>> = HashMap::new();
    while let Ok(first) = rx.recv() {
        // Everything queued meanwhile: reads in order, the last value per monitor and code.
        let mut reads: Vec<(String, isize)> = Vec::new();
        let mut sets: Vec<(String, isize, u8, u32)> = Vec::new();
        let mut quit = false;
        for job in std::iter::once(first).chain(rx.try_iter()) {
            match job {
                Job::Read { key, hmonitor } => {
                    if !reads.iter().any(|(k, _)| *k == key) {
                        reads.push((key, hmonitor));
                    }
                }
                Job::Set {
                    key,
                    hmonitor,
                    code,
                    value,
                } => {
                    sets.retain(|(k, _, c, _)| !(*k == key && *c == code));
                    sets.push((key, hmonitor, code, value));
                }
                Job::Quit => quit = true,
            }
        }
        for (key, hmonitor, code, value) in sets {
            if let Some(m) = monitor(&mut open, &key, hmonitor)
                && !m.set(code, value)
            {
                log::warn!("DDC/CI write {code:02X} refused by a monitor");
            }
        }
        if quit {
            return;
        }
        let mut done = Vec::new();
        for (key, hmonitor) in reads {
            let caps = caps_of
                .entry(key.clone())
                .or_insert_with(|| {
                    monitor(&mut open, &key, hmonitor)
                        .and_then(|m| m.capabilities())
                        .map(|s| caps::parse(&s))
                })
                .clone();
            let ddc = monitor(&mut open, &key, hmonitor).and_then(|m| read(m, caps.as_ref()));
            if ddc.is_none() {
                // Asked again next time: the monitor may have been busy or asleep.
                caps_of.remove(&key);
            }
            done.push(ReadResult { key, ddc });
        }
        if !done.is_empty() {
            if let Ok(mut r) = results.lock() {
                r.extend(done);
            }
            waker.wake();
        }
    }
}

fn monitor<'a>(
    open: &'a mut HashMap<String, Open>,
    key: &str,
    hmonitor: isize,
) -> Option<&'a Monitor> {
    if open.get(key).is_none_or(|o| o.hmonitor != hmonitor) {
        open.remove(key);
        let monitor = Monitor::open(hmonitor)?;
        open.insert(key.to_string(), Open { hmonitor, monitor });
    }
    open.get(key).map(|o| &o.monitor)
}

fn read(m: &Monitor, caps: Option<&Caps>) -> Option<Ddc> {
    // Without a capabilities string, try the common codes anyway.
    let has = |code: u8| caps.is_none_or(|c| c.has(code));
    let level = |code: u8| {
        has(code)
            .then(|| m.get(code))
            .flatten()
            .filter(|(_, max)| *max > 0)
            .map(|(value, max)| Level { value, max })
    };
    let choice = |code: u8, raw: fn(u32) -> u16| {
        has(code)
            .then(|| m.get(code))
            .flatten()
            .map(|(v, _)| Choice {
                value: raw(v),
                options: caps.map(|c| c.values(code).to_vec()).unwrap_or_default(),
            })
    };
    let ddc = Ddc {
        brightness: level(vcp::BRIGHTNESS),
        contrast: level(vcp::CONTRAST),
        volume: level(vcp::VOLUME),
        input: choice(vcp::INPUT, vcp::input_value),
        preset: choice(vcp::COLOR_PRESET, |v| (v & 0xFFFF) as u16),
        standby: caps.is_some_and(|c| {
            c.has(vcp::POWER)
                && (c.values(vcp::POWER).is_empty() || c.values(vcp::POWER).contains(&4))
        }),
    };
    let nothing =
        ddc.brightness.is_none() && ddc.contrast.is_none() && ddc.input.is_none() && !ddc.standby;
    (!nothing).then_some(ddc)
}
