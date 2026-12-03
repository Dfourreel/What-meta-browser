use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const EXT: &str = "whatbak";
const PENDING: &str = "restaurer.whatbak";
const KEEP_AUTO: usize = 7;

#[derive(Clone)]
pub struct Source {
    pub root: PathBuf,
    pub settings: PathBuf,
    pub files: Vec<String>,
    pub exts: Vec<String>,
    pub vault: Option<PathBuf>,
}

const MAX_FILE: u64 = 40 * 1024 * 1024;

pub struct Info {
    pub name: String,
    pub kind: String,
    pub created: u64,
    pub size: u64,
    pub vault: bool,
    pub exts: usize,
    pub version: String,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn stamp(t: u64) -> String {
    let days = (t / 86400) as i64;
    let secs = t % 86400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}{m:02}{d:02}-{:02}{:02}{:02}",
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    )
}

pub fn dir(root: &Path) -> PathBuf {
    root.join("sauvegardes")
}

fn safe_name(n: &str) -> bool {
    !n.is_empty()
        && !n.contains("..")
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
}

pub fn create(src: &Source, kind: &str) -> Result<PathBuf, String> {
    let d = dir(&src.root);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let t = now();
    let mut path = d.join(format!("what-{kind}-{}.{EXT}", stamp(t)));
    let mut n = 2;
    while path.exists() {
        path = d.join(format!("what-{kind}-{}-{n}.{EXT}", stamp(t)));
        n += 1;
    }
    let tmp = path.with_extension("tmp");
    let file = fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let put = |zip: &mut zip::ZipWriter<fs::File>, name: &str, data: &[u8]| -> Result<(), String> {
        zip.start_file(name, opts.clone()).map_err(|e| e.to_string())?;
        zip.write_all(data).map_err(|e| e.to_string())
    };
    let manifest = json!({
        "app": "what",
        "format": 1,
        "version": env!("CARGO_PKG_VERSION"),
        "created": t,
        "kind": kind,
        "exts": src.exts,
        "vault": src.vault.as_ref().map(|v| v.exists()).unwrap_or(false),
    });
    put(&mut zip, "sauvegarde.json", manifest.to_string().as_bytes())?;
    if let Ok(b) = fs::read(&src.settings) {
        put(&mut zip, "reglages.json", &b)?;
    }
    for f in ["favoris.json", "gaming.json"] {
        if let Ok(b) = fs::read(src.root.join(f)) {
            put(&mut zip, f, &b)?;
        }
    }
    for f in src.files.iter().map(|f| f.as_str()) {
        let p = src.root.join(f);
        let small = fs::metadata(&p).map(|m| m.len() <= MAX_FILE).unwrap_or(false);
        if safe_name(f) && small {
            if let Ok(b) = fs::read(&p) {
                put(&mut zip, &format!("fichiers/{f}"), &b)?;
            }
        }
    }
    if let Ok(rd) = fs::read_dir(src.root.join("icones")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if safe_name(&n) {
                if let Ok(b) = fs::read(e.path()) {
                    put(&mut zip, &format!("icones/{n}"), &b)?;
                }
            }
        }
    }
    if let Some(v) = src.vault.as_ref().filter(|v| v.exists()) {
        if let Ok(b) = fs::read(v) {
            put(&mut zip, "coffre.what", &b)?;
        }
        if let Ok(b) = fs::read(v.with_extension("idx")) {
            put(&mut zip, "coffre.idx", &b)?;
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    if kind == "auto" {
        prune(&src.root);
    }
    Ok(path)
}

fn read_manifest(path: &Path) -> Option<Value> {
    let f = fs::File::open(path).ok()?;
    let mut z = zip::ZipArchive::new(f).ok()?;
    let mut e = z.by_name("sauvegarde.json").ok()?;
    let mut s = String::new();
    e.read_to_string(&mut s).ok()?;
    let v: Value = serde_json::from_str(&s).ok()?;
    (v["app"] == "what").then_some(v)
}

pub fn list(root: &Path) -> Vec<Info> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(dir(root)) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some(EXT) {
            continue;
        }
        let Some(m) = read_manifest(&p) else {
            continue;
        };
        out.push(Info {
            name: e.file_name().to_string_lossy().to_string(),
            kind: m["kind"].as_str().unwrap_or("manuelle").to_string(),
            created: m["created"].as_u64().unwrap_or(0),
            size: e.metadata().map(|m| m.len()).unwrap_or(0),
            vault: m["vault"].as_bool().unwrap_or(false),
            exts: m["exts"].as_array().map(|a| a.len()).unwrap_or(0),
            version: m["version"].as_str().unwrap_or("").to_string(),
        });
    }
    out.sort_by(|a, b| b.created.cmp(&a.created));
    out
}

pub fn path_of(root: &Path, name: &str) -> Option<PathBuf> {
    let p = dir(root).join(name);
    (safe_name(name) && name.ends_with(EXT) && p.exists()).then_some(p)
}

fn prune(root: &Path) {
    let autos: Vec<Info> = list(root).into_iter().filter(|i| i.kind == "auto").collect();
    for i in autos.iter().skip(KEEP_AUTO) {
        let _ = fs::remove_file(dir(root).join(&i.name));
    }
}

pub fn auto_due(root: &Path) -> bool {
    let last = list(root)
        .into_iter()
        .filter(|i| i.kind == "auto")
        .map(|i| i.created)
        .max()
        .unwrap_or(0);
    now().saturating_sub(last) > 20 * 3600
}

pub fn import(root: &Path, from: &Path) -> Result<PathBuf, String> {
    let m = read_manifest(from).ok_or("Ce fichier n'est pas une sauvegarde de what.")?;
    let d = dir(root);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let t = m["created"].as_u64().unwrap_or_else(now);
    let mut path = d.join(format!("what-importee-{}.{EXT}", stamp(t)));
    let mut n = 2;
    while path.exists() {
        path = d.join(format!("what-importee-{}-{n}.{EXT}", stamp(t)));
        n += 1;
    }
    fs::copy(from, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn stage(root: &Path, file: &Path, with_vault: bool) -> Result<(), String> {
    fs::copy(file, root.join(PENDING)).map_err(|e| e.to_string())?;
    fs::write(root.join("restaurer.coffre"), if with_vault { "1" } else { "0" }).map_err(|e| e.to_string())
}

pub fn apply_pending(root: &Path, settings: &Path, vault: &Path) -> Option<Vec<String>> {
    let pending = root.join(PENDING);
    if !pending.exists() {
        return None;
    }
    let with_vault = fs::read_to_string(root.join("restaurer.coffre"))
        .map(|s| s.trim() == "1")
        .unwrap_or(false);
    let _ = fs::remove_file(root.join("restaurer.coffre"));
    let mut exts = Vec::new();
    let f = fs::File::open(&pending).ok()?;
    let Ok(mut z) = zip::ZipArchive::new(f) else {
        let _ = fs::remove_file(&pending);
        return None;
    };
    if let Some(m) = read_manifest(&pending) {
        exts = m["exts"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
    }
    let icons = root.join("icones");
    let mut cleared_icons = false;
    for i in 0..z.len() {
        let Ok(mut e) = z.by_index(i) else {
            continue;
        };
        if e.is_dir() {
            continue;
        }
        let name = e.name().to_string();
        let dest = if name == "reglages.json" {
            settings.to_path_buf()
        } else if name == "favoris.json" || name == "gaming.json" {
            root.join(&name)
        } else if name == "coffre.what" && with_vault {
            vault.to_path_buf()
        } else if name == "coffre.idx" && with_vault {
            vault.with_extension("idx")
        } else if let Some(n) = name.strip_prefix("icones/").filter(|n| safe_name(n)) {
            if !cleared_icons {
                let _ = fs::remove_dir_all(&icons);
                cleared_icons = true;
            }
            let _ = fs::create_dir_all(&icons);
            icons.join(n)
        } else if let Some(n) = name.strip_prefix("fichiers/").filter(|n| safe_name(n)) {
            root.join(n)
        } else {
            continue;
        };
        let mut data = Vec::new();
        if e.read_to_end(&mut data).is_ok() {
            let tmp = dest.with_extension("restore-tmp");
            if fs::write(&tmp, &data).is_ok() {
                let _ = fs::rename(&tmp, &dest);
            }
        }
    }
    drop(z);
    let _ = fs::remove_file(&pending);
    Some(exts)
}
