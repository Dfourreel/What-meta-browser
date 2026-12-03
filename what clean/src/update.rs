use serde_json::Value;
use sha2::{Digest, Sha256};
use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> isize;
    fn GetProcAddress(module: isize, name: *const u8) -> *const c_void;
}

type InfoSize = unsafe extern "system" fn(*const u16, *mut u32) -> u32;
type InfoGet = unsafe extern "system" fn(*const u16, u32, u32, *mut c_void) -> i32;
type InfoQuery = unsafe extern "system" fn(*const c_void, *const u16, *mut *mut c_void, *mut u32) -> i32;

pub const SITE: &str = "https://whatbrowser.app/";
const HOST: &str = "whatbrowser.app";
const STAGED: &str = "what-maj.exe";
const PART: &str = "what-maj.part";
const MARK: &str = "what-maj.txt";
const OLD: &str = "what-ancien.exe";
const MAX: u64 = 400 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub version: String,
    pub url: String,
    pub sha256: Option<String>,
    pub size: Option<u64>,
    pub notes: String,
}

pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn label(v: &str) -> String {
    let mut parts: Vec<&str> = v.trim().split('.').collect();
    while parts.len() > 1
        && parts
            .last()
            .map(|p| p.trim_start_matches('0').is_empty())
            .unwrap_or(false)
    {
        parts.pop();
    }
    format!("V{}", parts.join("."))
}

fn nums(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|p| p.trim().parse().unwrap_or(0))
        .collect()
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn file_version(path: &Path) -> Option<Vec<u64>> {
    unsafe {
        let lib = wide("version.dll");
        let m = LoadLibraryW(lib.as_ptr());
        if m == 0 {
            return None;
        }
        let a = GetProcAddress(m, b"GetFileVersionInfoSizeW\0".as_ptr());
        let b = GetProcAddress(m, b"GetFileVersionInfoW\0".as_ptr());
        let c = GetProcAddress(m, b"VerQueryValueW\0".as_ptr());
        if a.is_null() || b.is_null() || c.is_null() {
            return None;
        }
        let size_of = std::mem::transmute::<*const c_void, InfoSize>(a);
        let read = std::mem::transmute::<*const c_void, InfoGet>(b);
        let query = std::mem::transmute::<*const c_void, InfoQuery>(c);
        let p = wide(&path.to_string_lossy());
        let mut handle = 0u32;
        let n = size_of(p.as_ptr(), &mut handle);
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        if read(p.as_ptr(), 0, n, buf.as_mut_ptr() as *mut c_void) == 0 {
            return None;
        }
        let root = wide("\\");
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let mut len = 0u32;
        if query(buf.as_ptr() as *const c_void, root.as_ptr(), &mut ptr, &mut len) == 0 || ptr.is_null() || len < 52 {
            return None;
        }
        let f = std::slice::from_raw_parts(ptr as *const u32, 13);
        if f[0] != 0xFEEF_04BD {
            return None;
        }
        let (hi, lo) = (f[2], f[3]);
        Some(vec![
            u64::from(hi >> 16),
            u64::from(hi & 0xffff),
            u64::from(lo >> 16),
            u64::from(lo & 0xffff),
        ])
    }
}

fn same_nums(a: &[u64], b: &[u64]) -> bool {
    (0..a.len().max(b.len())).all(|i| a.get(i).copied().unwrap_or(0) == b.get(i).copied().unwrap_or(0))
}

pub fn newer(a: &str, b: &str) -> bool {
    let (x, y) = (nums(a), nums(b));
    for i in 0..x.len().max(y.len()) {
        let (p, q) = (x.get(i).copied().unwrap_or(0), y.get(i).copied().unwrap_or(0));
        if p != q {
            return p > q;
        }
    }
    false
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .user_agent(&format!("what/{}", current()))
        .build()
}

fn text(url: &str) -> Result<String, String> {
    let r = agent().get(url).call().map_err(|e| e.to_string())?;
    let mut s = String::new();
    r.into_reader()
        .take(3_000_000)
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())?;
    Ok(s)
}

fn ours(url: &str) -> bool {
    url::Url::parse(url)
        .map(|u| {
            u.scheme() == "https"
                && u.host_str()
                    .map(|h| h == HOST || h.ends_with(".whatbrowser.app"))
                    .unwrap_or(false)
        })
        .unwrap_or(false)
}

fn absolute(href: &str) -> Option<String> {
    let base = url::Url::parse(SITE).ok()?;
    let href = href.trim().replace("&amp;", "&");
    let u = if href.contains('/') {
        base.join(&href).ok()?
    } else {
        base.join(&format!("dl/{href}")).ok()?
    };
    Some(u.to_string())
}

fn version_of(name: &str) -> Option<String> {
    let low = name.to_ascii_lowercase();
    let rest = low.strip_prefix("what")?.strip_suffix(".exe")?;
    let rest = rest.trim_start_matches(['-', '_', ' ', '.']);
    let rest = rest.strip_prefix('v').unwrap_or(rest);
    let ok = rest.starts_with(|c: char| c.is_ascii_digit())
        && rest.chars().all(|c| c.is_ascii_digit() || c == '.')
        && !rest.ends_with('.');
    ok.then(|| rest.to_string())
}

fn scan(html: &str) -> Vec<(String, String, bool)> {
    let mut out = Vec::new();
    let low = html.to_ascii_lowercase();
    let bytes = low.as_bytes();
    let mut from = 0;
    while let Some(i) = low[from..].find(".exe") {
        let end = from + i + 4;
        let mut start = from + i;
        while start > 0 {
            let c = bytes[start - 1];
            if c.is_ascii_alphanumeric() || b"._-/:%~+".contains(&c) {
                start -= 1;
            } else {
                break;
            }
        }
        let token = &html[start..end];
        let name = token.rsplit('/').next().unwrap_or(token);
        if let (Some(v), Some(u)) = (version_of(name), absolute(token)) {
            out.push((v, u, token.contains('/')));
        }
        from = end;
    }
    out
}

pub fn check() -> Result<Option<Found>, String> {
    let mut best: Option<Found> = None;
    if let Ok(txt) = text(&format!("{SITE}version.json")) {
        if let Ok(v) = serde_json::from_str::<Value>(&txt) {
            if let (Some(ver), Some(u)) = (v["version"].as_str(), v["url"].as_str()) {
                if let Some(url) = absolute(u) {
                    best = Some(Found {
                        version: ver.trim().trim_start_matches(['v', 'V']).to_string(),
                        url,
                        sha256: v["sha256"]
                            .as_str()
                            .map(|s| s.trim().to_ascii_lowercase())
                            .filter(|s| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())),
                        size: v["octets"].as_u64().or_else(|| v["size"].as_u64()).filter(|n| *n > 0),
                        notes: v["notes"]
                            .as_str()
                            .map(|n| {
                                n.chars()
                                    .filter(|c| !c.is_control() || *c == '\n')
                                    .take(400)
                                    .collect::<String>()
                                    .trim()
                                    .to_string()
                            })
                            .unwrap_or_default(),
                    });
                }
            }
        }
    }
    if best.is_none() {
        let html = text(SITE)?;
        let mut list = scan(&html);
        list.retain(|(_, u, _)| ours(u));
        let mut top: Option<(String, String, bool)> = None;
        for c in list {
            let better = match &top {
                None => true,
                Some(t) => newer(&c.0, &t.0) || (!newer(&t.0, &c.0) && c.2 && !t.2),
            };
            if better {
                top = Some(c);
            }
        }
        best = top.map(|(version, url, _)| Found {
            version,
            url,
            sha256: None,
            size: None,
            notes: String::new(),
        });
    }
    Ok(best.filter(|f| ours(&f.url) && newer(&f.version, current())))
}

fn sidecar(url: &str) -> Option<String> {
    let t = text(&format!("{url}.sha256")).ok()?;
    let h: String = t
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_lowercase();
    (h.len() == 64).then_some(h)
}

pub fn download(f: &Found, dir: &Path, progress: &dyn Fn(u64, u64)) -> Result<PathBuf, String> {
    if !ours(&f.url) {
        return Err("Adresse de téléchargement refusée".into());
    }
    let resp = agent().get(&f.url).call().map_err(|e| e.to_string())?;
    let total: u64 = resp
        .header("Content-Length")
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    if total > MAX || f.size.map(|n| n > MAX).unwrap_or(false) {
        return Err("Fichier trop gros".into());
    }
    let part = dir.join(PART);
    let fail = |m: &str| -> Result<PathBuf, String> {
        let _ = fs::remove_file(&part);
        Err(m.to_string())
    };
    let mut out = File::create(&part).map_err(|e| e.to_string())?;
    let mut reader = resp.into_reader().take(MAX);
    let mut buf = vec![0u8; 1 << 16];
    let mut got = 0u64;
    let mut hash = Sha256::new();
    let mut last = Instant::now();
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                drop(out);
                return fail(&e.to_string());
            }
        };
        if n == 0 {
            break;
        }
        if out.write_all(&buf[..n]).is_err() {
            drop(out);
            return fail("Écriture impossible sur le disque");
        }
        hash.update(&buf[..n]);
        got += n as u64;
        if last.elapsed() >= Duration::from_millis(250) {
            progress(got, total);
            last = Instant::now();
        }
    }
    let _ = out.flush();
    drop(out);
    progress(got, total);
    if total > 0 && got != total {
        return fail("Téléchargement incomplet");
    }
    if f.size.map(|n| n != got).unwrap_or(false) {
        return fail("La taille du fichier ne correspond pas à celle du site");
    }
    if got < 500_000 {
        return fail("Fichier reçu trop petit");
    }
    let mut head = [0u8; 2];
    let read_head = File::open(&part).and_then(|mut h| h.read_exact(&mut head));
    if read_head.is_err() || &head != b"MZ" {
        return fail("Le fichier reçu n'est pas un programme Windows");
    }
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if let Some(want) = f.sha256.clone().or_else(|| sidecar(&f.url)) {
        if want != digest {
            return fail("L'empreinte du fichier ne correspond pas à celle du site");
        }
    }
    if let Some(inside) = file_version(&part) {
        if !same_nums(&inside, &nums(&f.version)) {
            return fail("La version du fichier ne correspond pas à celle annoncée par le site");
        }
    }
    let staged = dir.join(STAGED);
    let _ = fs::remove_file(&staged);
    if let Err(e) = fs::rename(&part, &staged) {
        return fail(&e.to_string());
    }
    let _ = fs::write(dir.join(MARK), &f.version);
    Ok(staged)
}

pub fn staged(dir: &Path) -> Option<String> {
    let file = dir.join(STAGED);
    if !file.exists() {
        let _ = fs::remove_file(dir.join(MARK));
        return None;
    }
    let v = fs::read_to_string(dir.join(MARK))
        .unwrap_or_default()
        .trim()
        .to_string();
    if !v.is_empty() && newer(&v, current()) {
        return Some(v);
    }
    let _ = fs::remove_file(&file);
    let _ = fs::remove_file(dir.join(MARK));
    None
}

pub fn apply(exe: &Path) -> Result<(), String> {
    let dir = exe.parent().ok_or("Dossier de what introuvable")?;
    let staged = dir.join(STAGED);
    if !staged.exists() {
        return Err("Aucune mise à jour prête".into());
    }
    let old = dir.join(OLD);
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old).map_err(|_| "Impossible de remplacer what.exe dans ce dossier".to_string())?;
    if fs::rename(&staged, exe).is_err() {
        let _ = fs::rename(&old, exe);
        return Err("Impossible de remplacer what.exe dans ce dossier".into());
    }
    let _ = fs::remove_file(dir.join(MARK));
    Ok(())
}

pub fn cleanup(dir: &Path) {
    let _ = fs::remove_file(dir.join(OLD));
    let _ = fs::remove_file(dir.join(PART));
}
