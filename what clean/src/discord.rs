use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

pub const APP_ID: &str = "1569771526520053780";
const MIN_GAP: Duration = Duration::from_secs(4);
const RETRY: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Link {
    Off,
    NoId,
    Waiting,
    On,
}

pub enum Msg {
    Set(Option<Value>),
}

fn frame(op: u32, v: &Value) -> Vec<u8> {
    let body = v.to_string().into_bytes();
    let mut out = Vec::with_capacity(body.len() + 8);
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

fn read_frame(f: &mut File) -> std::io::Result<(u32, Value)> {
    let mut head = [0u8; 8];
    f.read_exact(&mut head)?;
    let op = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
    let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
    if len > 1 << 20 {
        return Err(std::io::Error::other("frame"));
    }
    let mut body = vec![0u8; len];
    f.read_exact(&mut body)?;
    Ok((op, serde_json::from_slice(&body).unwrap_or(Value::Null)))
}

fn connect() -> Option<File> {
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{i}");
        let Ok(mut f) = std::fs::OpenOptions::new().read(true).write(true).open(&path) else {
            continue;
        };
        if f.write_all(&frame(0, &json!({ "v": 1, "client_id": APP_ID }))).is_err() {
            continue;
        }
        match read_frame(&mut f) {
            Ok((1, v)) if v["evt"] == "READY" => return Some(f),
            _ => continue,
        }
    }
    None
}

pub fn clip(s: &str, max: usize) -> String {
    let t: String = s.chars().filter(|c| !c.is_control()).collect();
    let t = t.trim();
    let mut out: String = t.chars().take(max).collect();
    while out.chars().count() < 2 {
        out.push('\u{2800}');
    }
    out
}

pub fn start(out: impl Fn(Link) + Send + 'static) -> Sender<Msg> {
    let (tx, rx) = channel::<Msg>();
    std::thread::spawn(move || {
        let pid = std::process::id();
        let mut pipe: Option<File> = None;
        let mut want: Option<Value> = None;
        let mut sent: Option<Option<Value>> = None;
        let mut last_send: Option<Instant> = None;
        let mut retry_at = Instant::now();
        let mut link = Link::Off;
        let mut nonce = 0u64;
        let report = |l: Link, cur: &mut Link| {
            if *cur != l {
                *cur = l;
                out(l);
            }
        };
        loop {
            match rx.recv_timeout(Duration::from_secs(1)) {
                Ok(Msg::Set(v)) => want = v,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if APP_ID.is_empty() {
                report(if want.is_some() { Link::NoId } else { Link::Off }, &mut link);
                continue;
            }
            if sent.as_ref() == Some(&want) {
                continue;
            }
            let now = Instant::now();
            if pipe.is_none() {
                if want.is_none() {
                    sent = Some(None);
                    report(Link::Off, &mut link);
                    continue;
                }
                if now < retry_at {
                    continue;
                }
                pipe = connect();
                if pipe.is_none() {
                    retry_at = now + RETRY;
                    report(Link::Waiting, &mut link);
                    continue;
                }
                sent = None;
            }
            if last_send.map(|t| now < t + MIN_GAP).unwrap_or(false) {
                continue;
            }
            nonce += 1;
            let payload = json!({
                "cmd": "SET_ACTIVITY",
                "args": { "pid": pid, "activity": want.clone().unwrap_or(Value::Null) },
                "nonce": format!("what-{pid}-{nonce}"),
            });
            let ok = match pipe.as_mut() {
                Some(f) => f.write_all(&frame(1, &payload)).is_ok() && read_frame(f).is_ok(),
                None => false,
            };
            if !ok {
                pipe = None;
                sent = None;
                retry_at = now + Duration::from_secs(5);
                report(Link::Waiting, &mut link);
                continue;
            }
            sent = Some(want.clone());
            last_send = Some(now);
            report(if want.is_some() { Link::On } else { Link::Off }, &mut link);
        }
    });
    tx
}
