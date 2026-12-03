use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionMediaProperties as Props,
};
use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};

const PLAYING: i32 = 4;
const MAX_COVER: u64 = 3 * 1024 * 1024;
const EPOCH_GAP: i64 = 116_444_736_000_000_000;

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, flags: u32) -> i32;
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Source {
    pub key: String,
    pub name: String,
    pub playing: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Now {
    pub key: String,
    pub app: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub pos: u64,
    pub dur: u64,
    pub at: u64,
    pub cover: Vec<u8>,
    pub mime: String,
    pub shuffle: Option<bool>,
    pub repeat: Option<u8>,
}

pub enum Cmd {
    Toggle,
    Next,
    Prev,
    Seek(u64),
    Shuffle(bool),
    Repeat(u8),
    Follow(String),
}

const APPS: [(&str, &str); 22] = [
    ("spotify", "Spotify"),
    ("deezer", "Deezer"),
    ("applemusic", "Apple Music"),
    ("itunes", "iTunes"),
    ("tidal", "TIDAL"),
    ("soundcloud", "SoundCloud"),
    ("amazonmusic", "Amazon Music"),
    ("qobuz", "Qobuz"),
    ("youtubemusic", "YouTube Music"),
    ("zunemusic", "Media Player"),
    ("vlc", "VLC"),
    ("foobar", "foobar2000"),
    ("musicbee", "MusicBee"),
    ("aimp", "AIMP"),
    ("winamp", "Winamp"),
    ("chrome", "Chrome"),
    ("msedge", "Edge"),
    ("firefox", "Firefox"),
    ("brave", "Brave"),
    ("opera", "Opera"),
    ("discord", "Discord"),
    ("whatsapp", "WhatsApp"),
];

pub fn is_music_app(key: &str) -> bool {
    [
        "spotify",
        "deezer",
        "applemusic",
        "itunes",
        "tidal",
        "soundcloud",
        "amazonmusic",
        "qobuz",
        "youtubemusic",
        "zunemusic",
        "vlc",
        "foobar",
        "musicbee",
        "aimp",
        "winamp",
    ]
    .contains(&key)
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn app_of(id: &str, me: &str) -> (String, String) {
    let low: String = id
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '\\' || *c == '/' || *c == '.' || *c == '!')
        .collect();
    if !me.is_empty() && (low.contains(me) || low.contains("msedgewebview2")) {
        return ("what".into(), "what".into());
    }
    for (k, name) in APPS {
        if low.contains(k) {
            return (k.to_string(), name.to_string());
        }
    }
    let tail = id.rsplit(['\\', '/']).next().unwrap_or(id);
    let tail = tail.split('!').next().unwrap_or(tail);
    let tail = tail
        .strip_suffix(".exe")
        .or_else(|| tail.strip_suffix(".EXE"))
        .unwrap_or(tail);
    let tail = tail.rsplit('.').next().unwrap_or(tail);
    let tail = tail.split('_').next().unwrap_or(tail);
    let name: String = tail.chars().filter(|c| !c.is_control()).take(30).collect();
    let key: String = name
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if key.is_empty() {
        ("app".into(), "Appli".into())
    } else if key.len() >= 12 && key.chars().all(|c| c.is_ascii_hexdigit()) {
        ("navigateur".into(), "Navigateur".into())
    } else {
        (key, name)
    }
}

fn sniff(b: &[u8]) -> &'static str {
    if b.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if b.starts_with(&[0xff, 0xd8]) {
        "image/jpeg"
    } else if b.starts_with(b"GIF8") {
        "image/gif"
    } else if b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        "image/webp"
    } else if b.starts_with(b"BM") {
        "image/bmp"
    } else {
        ""
    }
}

fn cover(p: &Props) -> Option<(Vec<u8>, String)> {
    let r = p.Thumbnail().ok()?;
    let st = r.OpenReadAsync().ok()?.join().ok()?;
    let size = st.Size().ok()?;
    if size == 0 || size > MAX_COVER {
        return None;
    }
    let n = size as u32;
    let buf = Buffer::Create(n).ok()?;
    let ib = st.ReadAsync(&buf, n, InputStreamOptions::None).ok()?.join().ok()?;
    let len = ib.Length().ok()? as usize;
    if len == 0 {
        return None;
    }
    let reader = DataReader::FromBuffer(&ib).ok()?;
    let mut bytes = vec![0u8; len];
    reader.ReadBytes(&mut bytes).ok()?;
    let mime = sniff(&bytes);
    if mime.is_empty() {
        return None;
    }
    Some((bytes, mime.to_string()))
}

fn id_of(s: &Session) -> String {
    s.SourceAppUserModelId()
        .map(|h| h.to_string_lossy())
        .unwrap_or_default()
}

fn playing(s: &Session) -> bool {
    s.GetPlaybackInfo()
        .and_then(|i| i.PlaybackStatus())
        .map(|p| p.0 == PLAYING)
        .unwrap_or(false)
}

fn sessions(m: &Manager) -> Vec<Session> {
    let mut out = Vec::new();
    if let Ok(list) = m.GetSessions() {
        let n = list.Size().unwrap_or(0).min(32);
        for i in 0..n {
            if let Ok(s) = list.GetAt(i) {
                out.push(s);
            }
        }
    }
    out
}

fn choose(m: &Manager, all: &[Session], follow: &str, me: &str) -> Option<Session> {
    if !follow.is_empty() {
        let mine: Vec<&Session> = all.iter().filter(|s| app_of(&id_of(s), me).0 == follow).collect();
        return mine
            .iter()
            .find(|s| playing(s))
            .or_else(|| mine.first())
            .map(|s| (*s).clone());
    }
    let cur = m.GetCurrentSession().ok();
    if let Some(c) = cur.as_ref() {
        if playing(c) {
            return cur;
        }
    }
    all.iter().find(|s| playing(s)).cloned().or(cur)
}

fn text(r: windows::core::Result<windows::core::HSTRING>) -> String {
    r.map(|h| h.to_string_lossy())
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(200)
        .collect::<String>()
        .trim()
        .to_string()
}

fn read(s: &Session, me: &str, art: &mut (String, Vec<u8>, String)) -> Option<Now> {
    let (key, app) = app_of(&id_of(s), me);
    let p = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let title = text(p.Title());
    if title.is_empty() {
        return None;
    }
    let artist = text(p.Artist());
    let album = text(p.AlbumTitle());
    let on = playing(s);
    let (mut pos, mut dur, mut upd) = (0i64, 0i64, 0i64);
    if let Ok(t) = s.GetTimelineProperties() {
        let start = t.StartTime().map(|v| v.Duration).unwrap_or(0);
        pos = t.Position().map(|v| v.Duration).unwrap_or(0) - start;
        dur = t.EndTime().map(|v| v.Duration).unwrap_or(0) - start;
        upd = t.LastUpdatedTime().map(|v| v.UniversalTime).unwrap_or(0);
    }
    let now = now_ms();
    let mut pos_ms = (pos.max(0) / 10_000) as u64;
    let dur_ms = (dur.max(0) / 10_000) as u64;
    if on && upd > EPOCH_GAP {
        let upd_ms = ((upd - EPOCH_GAP) / 10_000) as u64;
        if now > upd_ms {
            pos_ms += now - upd_ms;
        }
    }
    if dur_ms > 0 {
        pos_ms = pos_ms.min(dur_ms);
    }
    let info = s.GetPlaybackInfo().ok();
    let ctl = info.as_ref().and_then(|i| i.Controls().ok());
    let shuffle = if ctl.as_ref().and_then(|c| c.IsShuffleEnabled().ok()).unwrap_or(false) {
        Some(
            info.as_ref()
                .and_then(|i| i.IsShuffleActive().ok())
                .and_then(|r| r.Value().ok())
                .unwrap_or(false),
        )
    } else {
        None
    };
    let repeat = if ctl.as_ref().and_then(|c| c.IsRepeatEnabled().ok()).unwrap_or(false) {
        Some(
            info.as_ref()
                .and_then(|i| i.AutoRepeatMode().ok())
                .and_then(|r| r.Value().ok())
                .map(|m| m.0.clamp(0, 2) as u8)
                .unwrap_or(0),
        )
    } else {
        None
    };
    let tag = format!("{key}\n{title}\n{artist}\n{album}");
    if art.0 != tag {
        let (bytes, mime) = cover(&p).unwrap_or_default();
        *art = (tag, bytes, mime);
    }
    Some(Now {
        key,
        app,
        title,
        artist,
        album,
        playing: on,
        pos: pos_ms,
        dur: dur_ms,
        at: now,
        cover: art.1.clone(),
        mime: art.2.clone(),
        shuffle,
        repeat,
    })
}

fn control(s: &Session, c: &Cmd) {
    let r = match c {
        Cmd::Toggle => s.TryTogglePlayPauseAsync().and_then(|op| op.join()),
        Cmd::Next => s.TrySkipNextAsync().and_then(|op| op.join()),
        Cmd::Prev => s.TrySkipPreviousAsync().and_then(|op| op.join()),
        Cmd::Shuffle(on) => s.TryChangeShuffleActiveAsync(*on).and_then(|op| op.join()),
        Cmd::Repeat(n) => s
            .TryChangeAutoRepeatModeAsync(windows::Media::MediaPlaybackAutoRepeatMode((*n).min(2) as i32))
            .and_then(|op| op.join()),
        Cmd::Seek(ms) => {
            let start = s
                .GetTimelineProperties()
                .and_then(|t| t.StartTime())
                .map(|v| v.Duration)
                .unwrap_or(0);
            s.TryChangePlaybackPositionAsync(start + (*ms as i64) * 10_000)
                .and_then(|op| op.join())
        }
        Cmd::Follow(_) => Ok(true),
    };
    let _ = r;
}

pub fn changed(a: &Option<Now>, b: &Option<Now>) -> bool {
    match (a, b) {
        (None, None) => false,
        (Some(a), Some(b)) => {
            let expected = if a.playing {
                a.pos + b.at.saturating_sub(a.at)
            } else {
                a.pos
            };
            a.key != b.key
                || a.title != b.title
                || a.artist != b.artist
                || a.album != b.album
                || a.playing != b.playing
                || a.dur != b.dur
                || a.cover.len() != b.cover.len()
                || a.shuffle != b.shuffle
                || a.repeat != b.repeat
                || expected.abs_diff(b.pos) > 2500
        }
        _ => true,
    }
}

pub static FAST: AtomicBool = AtomicBool::new(true);

pub fn start(follow: String, out: impl Fn(Option<Now>, Vec<Source>) + Send + 'static) -> Sender<Cmd> {
    let (tx, rx) = channel::<Cmd>();
    std::thread::spawn(move || {
        unsafe {
            CoInitializeEx(std::ptr::null_mut(), 0);
        }
        let me = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()))
            .unwrap_or_default();
        let mut follow = follow;
        let mut mgr: Option<Manager> = None;
        let mut retry = 0u32;
        let mut last: Option<Now> = None;
        let mut last_src: Vec<Source> = Vec::new();
        let mut art = (String::new(), Vec::new(), String::new());
        let mut first = true;
        loop {
            let wait = if mgr.is_none() && retry > 0 {
                5000
            } else if FAST.load(Ordering::Relaxed) {
                900
            } else {
                1800
            };
            let cmd = match rx.recv_timeout(Duration::from_millis(if first { 50 } else { wait })) {
                Ok(c) => Some(c),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            first = false;
            if mgr.is_none() {
                mgr = Manager::RequestAsync().and_then(|op| op.join()).ok();
                if mgr.is_none() {
                    retry += 1;
                    continue;
                }
            }
            let Some(m) = mgr.as_ref() else {
                continue;
            };
            if let Some(Cmd::Follow(f)) = &cmd {
                follow = f.clone();
            }
            let all = sessions(m);
            let pick = choose(m, &all, &follow, &me);
            if let (Some(c), Some(s)) = (cmd.as_ref(), pick.as_ref()) {
                if !matches!(c, Cmd::Follow(_)) {
                    control(s, c);
                    std::thread::sleep(Duration::from_millis(250));
                }
            }
            let pick = if cmd.is_some() {
                choose(m, &all, &follow, &me)
            } else {
                pick
            };
            let now = pick.as_ref().and_then(|s| read(s, &me, &mut art));
            let mut src: Vec<Source> = Vec::new();
            for s in &all {
                let (key, name) = app_of(&id_of(s), &me);
                let on = playing(s);
                match src.iter_mut().find(|x| x.key == key) {
                    Some(x) => x.playing |= on,
                    None => src.push(Source { key, name, playing: on }),
                }
            }
            if changed(&last, &now) || src != last_src || cmd.is_some() {
                out(now.clone(), src.clone());
                last = now;
                last_src = src;
            }
        }
    });
    tx
}
