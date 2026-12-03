use std::collections::{HashMap, HashSet};
use std::time::Instant;

#[repr(C)]
#[derive(Default)]
struct FileTime {
    lo: u32,
    hi: u32,
}

#[repr(C)]
#[derive(Default)]
struct MemCounters {
    cb: u32,
    faults: u32,
    peak_ws: usize,
    ws: usize,
    peak_paged: usize,
    paged: usize,
    peak_nonpaged: usize,
    nonpaged: usize,
    pagefile: usize,
    peak_pagefile: usize,
    private: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn CloseHandle(h: isize) -> i32;
    fn GetProcessTimes(h: isize, c: *mut FileTime, e: *mut FileTime, k: *mut FileTime, u: *mut FileTime) -> i32;
    fn K32GetProcessMemoryInfo(h: isize, m: *mut MemCounters, cb: u32) -> i32;
}

const QUERY_LIMITED: u32 = 0x1000;
const VM_READ: u32 = 0x0010;

pub struct Sample {
    pub mem: u64,
    pub cpu: Option<f64>,
}

#[derive(Default)]
pub struct Meter {
    last: HashMap<u32, (u64, Instant)>,
}

fn ticks(t: &FileTime) -> u64 {
    ((t.hi as u64) << 32) | t.lo as u64
}

impl Meter {
    pub fn read(&mut self, pid: u32) -> Option<Sample> {
        let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
        let (mem, busy) = unsafe {
            let h = OpenProcess(QUERY_LIMITED | VM_READ, 0, pid);
            if h == 0 {
                return None;
            }
            let mut m = MemCounters {
                cb: std::mem::size_of::<MemCounters>() as u32,
                ..Default::default()
            };
            let mem = if K32GetProcessMemoryInfo(h, &mut m, m.cb) != 0 {
                m.private as u64
            } else {
                0
            };
            let (mut c, mut e, mut k, mut u) = (
                FileTime::default(),
                FileTime::default(),
                FileTime::default(),
                FileTime::default(),
            );
            let busy = (GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) != 0).then(|| ticks(&k) + ticks(&u));
            CloseHandle(h);
            (mem, busy)
        };
        let now = Instant::now();
        let cpu = busy.and_then(|b| {
            let prev = self.last.insert(pid, (b, now));
            prev.map(|(b0, t0)| {
                let secs = now.duration_since(t0).as_secs_f64();
                if secs <= 0.0 {
                    0.0
                } else {
                    (b.saturating_sub(b0) as f64 / 1e7 / secs / cpus * 100.0).clamp(0.0, 100.0)
                }
            })
        });
        Some(Sample { mem, cpu })
    }

    pub fn keep(&mut self, pids: &HashSet<u32>) {
        self.last.retain(|p, _| pids.contains(p));
    }
}
