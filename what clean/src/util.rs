use std::{
    fs,
    path::{Path, PathBuf},
};

pub const START_URL: &str = "http://what.localhost/start";
pub const DISCORD_URL: &str = "https://discord.gg/whatbrowser";

pub struct Paths {
    pub root: PathBuf,
    pub web: PathBuf,
    pub ext: PathBuf,
    pub settings: PathBuf,
    pub seen: PathBuf,
    pub vault: PathBuf,
}

impl Paths {
    pub fn resolve() -> Paths {
        let mut root = None;
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let p = dir.join("What-data");
                if writable(&p) {
                    root = Some(p);
                }
            }
        }
        let root = root.unwrap_or_else(|| {
            let base = std::env::var("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|_| std::env::temp_dir());
            let p = base.join("What");
            let _ = fs::create_dir_all(&p);
            p
        });
        let ext = root.join("extensions");
        let web = root.join("web");
        let _ = fs::create_dir_all(&ext);
        let _ = fs::create_dir_all(&web);
        Paths {
            settings: root.join("reglages.json"),
            seen: root.join("a-nettoyer.json"),
            vault: root.join("coffre.what"),
            web,
            ext,
            root,
        }
    }
}

fn writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".test");
    let ok = fs::write(&probe, b"ok").is_ok();
    let _ = fs::remove_file(probe);
    ok
}

pub fn scrub_profile(web: &Path) {
    let d = web.join("EBWebView").join("Default");
    for f in [
        "History",
        "History-journal",
        "Visited Links",
        "Top Sites",
        "Top Sites-journal",
        "Web Data",
        "Web Data-journal",
        "Login Data",
        "Login Data-journal",
        "Login Data For Account",
        "Login Data For Account-journal",
        "Shortcuts",
        "Shortcuts-journal",
        "Network Action Predictor",
        "Network Action Predictor-journal",
        "Favicons",
        "Favicons-journal",
        "Current Session",
        "Current Tabs",
        "Last Session",
        "Last Tabs",
    ] {
        let _ = fs::remove_file(d.join(f));
    }
    for dir in [
        "Cache",
        "Code Cache",
        "GPUCache",
        "Session Storage",
        "Sessions",
        "DawnCache",
        "DawnGraphiteCache",
        "DawnWebGPUCache",
    ] {
        let _ = fs::remove_dir_all(d.join(dir));
    }
}

pub fn site_of_host(host: &str) -> String {
    let h = host
        .trim()
        .trim_start_matches('.')
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if h.is_empty() {
        return h;
    }
    match psl::domain_str(&h) {
        Some(d) => d.to_string(),
        None => h,
    }
}

pub fn host_of_url(u: &str) -> Option<String> {
    let parsed = url::Url::parse(u).ok()?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return None;
    }
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host == "what.localhost" {
        return None;
    }
    Some(host)
}

pub fn site_of_url(u: &str) -> String {
    host_of_url(u).map(|h| site_of_host(&h)).unwrap_or_default()
}

pub fn origin_of_url(u: &str) -> Option<String> {
    host_of_url(u)?;
    let parsed = url::Url::parse(u).ok()?;
    Some(parsed.origin().ascii_serialization())
}

pub fn is_start(u: &str) -> bool {
    u.starts_with("http://what.localhost")
        || u.starts_with("https://what.localhost")
        || u.is_empty()
        || u == "about:blank"
}

pub fn resolve_input(text: &str, engine: &str) -> String {
    let t = text.trim();
    if t.is_empty() {
        return START_URL.to_string();
    }
    let lower = t.to_ascii_lowercase();
    for p in ["http://", "https://", "file:", "about:"] {
        if lower.starts_with(p) {
            return t.to_string();
        }
    }
    if !t.contains(char::is_whitespace) {
        let host = lower.split(['/', '?', '#']).next().unwrap_or("");
        let host_only = host.split(':').next().unwrap_or("");
        if host_only == "localhost" || host_only.parse::<std::net::Ipv4Addr>().is_ok() {
            return format!("http://{t}");
        }
        if let Some(tld) = host_only.rsplit('.').next() {
            let looks_like_domain = host_only.contains('.')
                && !host_only.starts_with('.')
                && (2..=24).contains(&tld.len())
                && tld.chars().all(|c| c.is_ascii_alphabetic())
                && host_only
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
            if looks_like_domain {
                return format!("https://{t}");
            }
        }
    }
    let q: String = url::form_urlencoded::byte_serialize(t.as_bytes()).collect();
    format!("{engine}{q}")
}

pub fn fatal(root: &Path, msg: &str) {
    let file = root.join("erreur.txt");
    let text = format!(
        "{}\r\n\r\n{msg}\r\n\r\n{}\r\n(https://go.microsoft.com/fwlink/p/?LinkId=2124703) {}\r\n",
        crate::i18n::tr("what n'a pas pu démarrer."),
        crate::i18n::tr("Si l'erreur parle de WebView2 : installe le \"WebView2 Runtime\" de Microsoft"),
        crate::i18n::tr("puis relance what.exe.")
    );
    let _ = fs::write(&file, text);
    let _ = std::process::Command::new("notepad.exe").arg(&file).spawn();
}

pub fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n =
            (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

pub fn downloads_dir() -> PathBuf {
    std::env::var("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Downloads"))
        .unwrap_or_else(|_| std::env::temp_dir())
}
