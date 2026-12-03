use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone)]
pub struct Fav {
    pub id: u32,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub star: bool,
    #[serde(default)]
    pub home: bool,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub tried: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Favs {
    pub next: u32,
    pub list: Vec<Fav>,
}

const DEFAULTS: [(&str, &str); 3] = [
    ("YouTube", "https://www.youtube.com/"),
    ("Discord", "https://discord.com/app"),
    ("GitHub", "https://github.com/"),
];

pub const MAX_HOME: usize = 24;

impl Favs {
    pub fn load(path: &Path) -> Favs {
        if let Some(f) = fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Favs>(&s).ok())
        {
            return f;
        }
        let mut f = Favs {
            next: 1,
            list: Vec::new(),
        };
        for (name, url) in DEFAULTS {
            f.add(name, url, false, true);
        }
        f
    }

    pub fn save(&self, path: &Path) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("tmp");
            if fs::write(&tmp, s).is_ok() {
                let _ = fs::rename(&tmp, path);
            }
        }
    }

    pub fn add(&mut self, name: &str, url: &str, star: bool, home: bool) -> u32 {
        let id = self.next.max(1);
        self.next = id + 1;
        self.list.push(Fav {
            id,
            name: clean_name(name, url),
            url: url.to_string(),
            star,
            home,
            icon: String::new(),
            tried: false,
        });
        id
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Fav> {
        self.list.iter_mut().find(|f| f.id == id)
    }

    pub fn find_url(&self, url: &str) -> Option<&Fav> {
        let k = key(url);
        self.list.iter().find(|f| key(&f.url) == k)
    }

    pub fn prune(&mut self) -> Vec<String> {
        let gone: Vec<String> = self
            .list
            .iter()
            .filter(|f| !f.star && !f.home && !f.icon.is_empty())
            .map(|f| f.icon.clone())
            .collect();
        self.list.retain(|f| f.star || f.home);
        gone
    }

    pub fn move_before(&mut self, id: u32, before: Option<u32>) {
        let Some(i) = self.list.iter().position(|f| f.id == id) else {
            return;
        };
        let item = self.list.remove(i);
        let j = before
            .and_then(|b| self.list.iter().position(|f| f.id == b))
            .unwrap_or(self.list.len());
        self.list.insert(j, item);
    }

    pub fn home_count(&self) -> usize {
        self.list.iter().filter(|f| f.home).count()
    }
}

fn key(url: &str) -> String {
    let u = url.split('#').next().unwrap_or("");
    u.trim_end_matches('/').to_ascii_lowercase()
}

pub fn clean_name(name: &str, url: &str) -> String {
    let n: String = name.trim().chars().take(60).collect();
    if !n.is_empty() {
        return n;
    }
    let host = url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_string()))
        .unwrap_or_default();
    let host = host.trim_start_matches("www.");
    let first = host.split('.').next().unwrap_or(host);
    let mut c = first.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => "Site".into(),
    }
}

pub fn normalize_url(input: &str) -> Option<String> {
    let t = input.trim();
    if t.is_empty() || t.contains(char::is_whitespace) {
        return None;
    }
    let full = if t.contains("://") {
        t.to_string()
    } else {
        format!("https://{t}")
    };
    let u = url::Url::parse(&full).ok()?;
    match u.scheme() {
        "http" | "https" => {}
        _ => return None,
    }
    let host = u.host_str()?;
    if !host.contains('.') && host != "localhost" {
        return None;
    }
    Some(u.to_string())
}

pub fn fetch_icon(url: &str) -> Option<(Vec<u8>, &'static str)> {
    fetch_icon_from(url, false)
}

pub fn fetch_icon_hd(url: &str) -> Option<(Vec<u8>, &'static str)> {
    fetch_icon_from(url, true)
}

fn fetch_icon_from(url: &str, hd: bool) -> Option<(Vec<u8>, &'static str)> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str()?.to_string();
    let bare = host.trim_start_matches("www.").to_string();
    let mut tries = Vec::new();
    if hd {
        tries.push(format!("https://www.google.com/s2/favicons?domain={bare}&sz=128"));
    }
    tries.push(format!("{}://{}/apple-touch-icon.png", u.scheme(), host));
    tries.push(format!("https://{bare}/apple-touch-icon.png"));
    tries.push(format!("https://icons.duckduckgo.com/ip3/{bare}.ico"));
    for t in tries {
        let Ok(resp) = ureq::get(&t)
            .timeout(Duration::from_secs(6))
            .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36")
            .call()
        else {
            continue;
        };
        let mut buf = Vec::new();
        if resp.into_reader().take(600_000).read_to_end(&mut buf).is_ok() && buf.len() > 64 {
            if let Some(ext) = image_kind(&buf) {
                return Some((buf, ext));
            }
        }
    }
    None
}

pub fn image_kind(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG") {
        Some("png")
    } else if b.starts_with(&[0, 0, 1, 0]) {
        Some("ico")
    } else if b.starts_with(&[0xff, 0xd8]) {
        Some("jpg")
    } else if b.starts_with(b"GIF8") {
        Some("gif")
    } else if b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}
