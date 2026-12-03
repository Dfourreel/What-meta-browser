use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
};

pub struct Popular {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
}

pub const POPULAR: &[Popular] = &[
    Popular {
        id: "ddkjiahejlhfcafbddmgiahcphecmpfh",
        name: "uBlock Origin Lite",
        desc: "bloque pubs et pisteurs",
    },
    Popular {
        id: "mdjildafknihdffpkfmmpnpoiajfjnjd",
        name: "Consent-O-Matic",
        desc: "refuse les bandeaux cookies",
    },
    Popular {
        id: "eimadpbcbfnmbkopoojfekhnkhdbieeh",
        name: "Dark Reader",
        desc: "mode sombre partout",
    },
    Popular {
        id: "mnjggcdmjocbbbhaepdhchncahnbgone",
        name: "SponsorBlock",
        desc: "saute les sponsors YouTube",
    },
    Popular {
        id: "gebbhagfogifgggkldgodflihgfeippi",
        name: "Return YouTube Dislike",
        desc: "remet les dislikes",
    },
];

pub const DEFAULT_ID: &str = "ddkjiahejlhfcafbddmgiahcphecmpfh";

pub fn parse_id(input: &str) -> Option<String> {
    input
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|p| p.len() == 32 && p.chars().all(|c| ('a'..='p').contains(&c)))
        .map(|s| s.to_string())
}

pub struct Installed {
    pub id: String,
    pub name: String,
    pub version: String,
    pub popup: String,
    pub options: String,
    pub path: PathBuf,
}

pub fn installed(dir: &Path) -> Vec<Installed> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let id = e.file_name().to_string_lossy().to_string();
            if !p.is_dir()
                || id.ends_with(".tmp")
                || id.ends_with(".del")
                || id.ends_with(".upd")
                || !p.join("manifest.json").exists()
            {
                continue;
            }
            let m = read_manifest(&p);
            out.push(Installed {
                id,
                name: m.0,
                version: m.1,
                popup: m.2,
                options: m.3,
                path: p,
            });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

pub fn remove(dir: &Path, id: &str) -> Result<(), String> {
    if parse_id(id).as_deref() != Some(id) {
        return Err("ID invalide".into());
    }
    let p = dir.join(id);
    if fs::remove_dir_all(&p).is_err() {
        fs::rename(&p, dir.join(format!("{id}.del"))).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn cleanup_tmp(dir: &Path) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".tmp") || n.ends_with(".del") {
                let _ = fs::remove_dir_all(e.path());
            }
        }
    }
}

pub fn install(id: &str, dir: &Path) -> Result<PathBuf, String> {
    install_as(id, dir, id)
}

fn install_as(id: &str, dir: &Path, folder: &str) -> Result<PathBuf, String> {
    let url = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&prodversion=140.0.0.0&acceptformat=crx2,crx3&x=id%3D{id}%26uc"
    );
    let resp = ureq::get(&url)
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36")
        .call()
        .map_err(|e| format!("téléchargement impossible ({e})"))?;
    let mut data = Vec::new();
    resp.into_reader()
        .take(80 * 1024 * 1024)
        .read_to_end(&mut data)
        .map_err(|e| format!("téléchargement coupé ({e})"))?;

    let zip_start = crx_zip_offset(&data).ok_or("ce n'est pas une extension Chrome valide")?;
    let tmp = dir.join(format!("{id}.tmp"));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let mut archive =
        zip::ZipArchive::new(Cursor::new(&data[zip_start..])).map_err(|e| format!("archive illisible ({e})"))?;
    archive
        .extract(&tmp)
        .map_err(|e| format!("extraction impossible ({e})"))?;
    if let Ok(rd) = fs::read_dir(&tmp) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with('_') && n != "_locales" {
                let _ = fs::remove_dir_all(e.path());
                let _ = fs::remove_file(e.path());
            }
        }
    }
    if !tmp.join("manifest.json").exists() {
        let _ = fs::remove_dir_all(&tmp);
        return Err("manifest.json manquant".into());
    }
    let dest = dir.join(folder);
    let _ = fs::remove_dir_all(&dest);
    fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub fn icon_data_url(dir: &Path) -> Option<String> {
    let manifest: serde_json::Value = fs::read_to_string(dir.join("manifest.json"))
        .ok()
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())?;
    let mut candidates: Vec<(i64, String)> = Vec::new();
    for v in [
        &manifest["action"]["default_icon"],
        &manifest["browser_action"]["default_icon"],
        &manifest["icons"],
    ] {
        if let Some(s) = v.as_str() {
            candidates.push((32, s.to_string()));
        } else if let Some(obj) = v.as_object() {
            for (size, file) in obj {
                if let (Ok(n), Some(f)) = (size.parse::<i64>(), file.as_str()) {
                    candidates.push((n, f.to_string()));
                }
            }
        }
        if !candidates.is_empty() {
            break;
        }
    }
    candidates.sort_by_key(|(n, _)| if *n >= 32 { *n - 32 } else { (32 - *n) * 4 });
    let (_, file) = candidates.into_iter().next()?;
    let path = dir.join(file.trim_start_matches('/'));
    let bytes = fs::read(&path).ok()?;
    let mime = match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "svg" => "image/svg+xml",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "image/png",
    };
    Some(format!("data:{mime};base64,{}", crate::util::b64(&bytes)))
}

fn u32_at(d: &[u8], i: usize) -> Option<usize> {
    d.get(i..i + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
}

fn crx_zip_offset(d: &[u8]) -> Option<usize> {
    if d.len() > 4 && &d[..2] == b"PK" {
        return Some(0);
    }
    if d.len() < 16 || &d[..4] != b"Cr24" {
        return None;
    }
    let off = match u32_at(d, 4)? {
        3 => 12 + u32_at(d, 8)?,
        2 => 16 + u32_at(d, 8)? + u32_at(d, 12)?,
        _ => return None,
    };
    (off < d.len()).then_some(off)
}

fn read_manifest(dir: &Path) -> (String, String, String, String) {
    let manifest: serde_json::Value = fs::read_to_string(dir.join("manifest.json"))
        .ok()
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    let version = manifest["version"].as_str().unwrap_or("").to_string();
    let popup = manifest["action"]["default_popup"]
        .as_str()
        .or_else(|| manifest["browser_action"]["default_popup"].as_str())
        .unwrap_or("")
        .trim_start_matches('/')
        .to_string();
    let options = manifest["options_ui"]["page"]
        .as_str()
        .or_else(|| manifest["options_page"].as_str())
        .unwrap_or("")
        .trim_start_matches('/')
        .to_string();
    let mut name = manifest["name"].as_str().unwrap_or("Extension").to_string();
    if name.starts_with("__MSG_") && name.ends_with("__") {
        let key = name[6..name.len() - 2].to_lowercase();
        let default = manifest["default_locale"].as_str().unwrap_or("en").to_string();
        for loc in ["fr", default.as_str(), "en"] {
            let file = dir.join("_locales").join(loc).join("messages.json");
            let Ok(text) = fs::read_to_string(file) else { continue };
            let Ok(msgs) = serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}')) else {
                continue;
            };
            if let Some(obj) = msgs.as_object() {
                if let Some((_, v)) = obj.iter().find(|(k, _)| k.to_lowercase() == key) {
                    if let Some(m) = v["message"].as_str() {
                        name = m.to_string();
                        break;
                    }
                }
            }
        }
    }
    (name, version, popup, options)
}

pub struct Found {
    pub id: String,
    pub name: String,
    pub icon: String,
}

fn url_part(s: &str) -> String {
    let mut out = String::new();
    for b in s.trim().bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn pretty_slug(slug: &str) -> String {
    slug.split('-')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn json_text(raw: &str) -> Option<String> {
    let mut end = None;
    let mut esc = false;
    for (i, c) in raw.char_indices() {
        if esc {
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == '"' {
            end = Some(i);
            break;
        }
    }
    serde_json::from_str::<String>(&format!("\"{}\"", &raw[..end?])).ok()
}

pub fn search(query: &str, lang: &str) -> Result<Vec<Found>, String> {
    let url = format!(
        "https://chromewebstore.google.com/search/{}?hl={}",
        url_part(query),
        url_part(lang)
    );
    let html = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(20))
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36")
        .set("Accept-Language", lang)
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    let mut out: Vec<Found> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut rest = html.as_str();
    while let Some(i) = rest.find("detail/") {
        rest = &rest[i + 7..];
        let slug: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '%')
            .collect();
        let Some(after) = rest[slug.len()..].strip_prefix('/') else {
            continue;
        };
        let id: String = after.chars().take(32).collect();
        if id.len() == 32 && id.chars().all(|c| ('a'..='p').contains(&c)) && seen.insert(id.clone()) {
            out.push(Found {
                id,
                name: pretty_slug(&slug),
                icon: String::new(),
            });
        }
        if out.len() >= 20 {
            break;
        }
    }
    for f in out.iter_mut() {
        let key = format!("\"{}\",\"https://lh3.googleusercontent.com/", f.id);
        let Some(i) = html.find(&key) else {
            continue;
        };
        let from = &html[i + f.id.len() + 4..];
        let Some(end) = from.find('"') else {
            continue;
        };
        f.icon = from[..end].replace("\\u003d", "=").replace("\\u0026", "&");
        if let Some(name) = from[end..].strip_prefix("\",\"").and_then(json_text) {
            if !name.trim().is_empty() && name.len() < 120 {
                f.name = name;
            }
        }
    }
    if out.is_empty() {
        return Err("aucun résultat".into());
    }
    Ok(out)
}

const ORIG: &str = "manifest.orig.json";
const LOCAL: &str = ".what-local";

fn manifest_value(dir: &Path, file: &str) -> Option<serde_json::Value> {
    fs::read_to_string(dir.join(file))
        .ok()
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
}

fn original(dir: &Path) -> Option<serde_json::Value> {
    manifest_value(dir, ORIG).or_else(|| manifest_value(dir, "manifest.json"))
}

fn dir_size(dir: &Path) -> u64 {
    let mut total = 0;
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                total += dir_size(&p);
            } else if let Ok(m) = e.metadata() {
                total += m.len();
            }
        }
    }
    total
}

fn broad(pattern: &str) -> bool {
    matches!(
        pattern,
        "<all_urls>" | "*://*/*" | "http://*/*" | "https://*/*" | "*://*/" | "http://*/" | "https://*/"
    )
}

fn host_of(pattern: &str) -> Option<&str> {
    let rest = pattern.split("://").nth(1)?;
    let host = rest.split('/').next()?;
    Some(host.trim_start_matches("*.").trim_start_matches('*'))
}

fn is_host_pattern(p: &str) -> bool {
    p == "<all_urls>" || p.contains("://")
}

fn localized(dir: &Path, m: &serde_json::Value, text: &str) -> String {
    if !(text.starts_with("__MSG_") && text.ends_with("__")) {
        return text.to_string();
    }
    let key = text[6..text.len() - 2].to_lowercase();
    let default = m["default_locale"].as_str().unwrap_or("en").to_string();
    let lang = crate::i18n::current();
    for loc in [lang.as_str(), default.as_str(), "en", "fr"] {
        let Some(msgs) = manifest_value(&dir.join("_locales").join(loc), "messages.json") else {
            continue;
        };
        if let Some(obj) = msgs.as_object() {
            if let Some((_, v)) = obj.iter().find(|(k, _)| k.to_lowercase() == key) {
                if let Some(t) = v["message"].as_str() {
                    return t.to_string();
                }
            }
        }
    }
    String::new()
}

pub fn details(dir: &Path) -> serde_json::Value {
    let m = original(dir).unwrap_or_default();
    let mut perms: Vec<String> = Vec::new();
    let mut hosts: Vec<String> = Vec::new();
    for key in ["permissions", "optional_permissions", "host_permissions"] {
        if let Some(a) = m[key].as_array() {
            for p in a.iter().filter_map(|x| x.as_str()) {
                if is_host_pattern(p) {
                    hosts.push(p.to_string());
                } else if !perms.iter().any(|x| x == p) {
                    perms.push(p.to_string());
                }
            }
        }
    }
    if let Some(cs) = m["content_scripts"].as_array() {
        for c in cs {
            if let Some(a) = c["matches"].as_array() {
                hosts.extend(a.iter().filter_map(|x| x.as_str()).map(|x| x.to_string()));
            }
        }
    }
    let all = hosts.iter().any(|h| broad(h));
    let mut sites: Vec<String> = hosts
        .iter()
        .filter(|h| !broad(h))
        .filter_map(|h| host_of(h).map(|x| x.to_string()))
        .filter(|h| !h.is_empty())
        .collect();
    sites.sort();
    sites.dedup();
    sites.truncate(30);
    let desc = localized(dir, &m, m["description"].as_str().unwrap_or(""));
    let local = dir.join(LOCAL).exists();
    serde_json::json!({
        "desc": desc,
        "perms": perms,
        "allSites": all,
        "sites": sites,
        "size": dir_size(dir),
        "changed": dir.join(ORIG).exists(),
        "local": local,
        "mv": m["manifest_version"].as_u64().unwrap_or(2),
    })
}

fn site_patterns(sites: &[String]) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    for s in sites {
        out.push(serde_json::Value::String(format!("*://{s}/*")));
        out.push(serde_json::Value::String(format!("*://*.{s}/*")));
    }
    out
}

fn allowed(pattern: &str, sites: &[String]) -> bool {
    match host_of(pattern) {
        Some(h) => sites.iter().any(|s| h == s || h.ends_with(&format!(".{s}"))),
        None => false,
    }
}

fn restrict(list: &serde_json::Value, sites: &[String], keep_other: bool) -> Option<Vec<serde_json::Value>> {
    let a = list.as_array()?;
    let mut out = Vec::new();
    let mut had_broad = false;
    for v in a {
        let Some(p) = v.as_str() else {
            out.push(v.clone());
            continue;
        };
        if broad(p) {
            had_broad = true;
        } else if !is_host_pattern(p) {
            if keep_other {
                out.push(v.clone());
            }
        } else if allowed(p, sites) {
            out.push(v.clone());
        }
    }
    if had_broad {
        out.extend(site_patterns(sites));
    }
    Some(out)
}

pub fn set_sites(dir: &Path, sites: Option<&[String]>) -> Result<(), String> {
    let orig_path = dir.join(ORIG);
    let Some(sites) = sites else {
        if orig_path.exists() {
            fs::copy(&orig_path, dir.join("manifest.json")).map_err(|e| e.to_string())?;
            let _ = fs::remove_file(&orig_path);
        }
        return Ok(());
    };
    if !orig_path.exists() {
        fs::copy(dir.join("manifest.json"), &orig_path).map_err(|e| e.to_string())?;
    }
    let mut m = manifest_value(dir, ORIG).ok_or("manifest.json manquant")?;
    for key in ["permissions", "optional_permissions"] {
        if let Some(v) = restrict(&m[key], sites, true) {
            m[key] = serde_json::Value::Array(v);
        }
    }
    if let Some(v) = restrict(&m["host_permissions"], sites, true) {
        m["host_permissions"] = serde_json::Value::Array(v);
    }
    if let Some(cs) = m["content_scripts"].as_array().cloned() {
        let mut kept = Vec::new();
        for mut c in cs {
            if let Some(v) = restrict(&c["matches"], sites, false) {
                if v.is_empty() {
                    continue;
                }
                c["matches"] = serde_json::Value::Array(v);
            }
            kept.push(c);
        }
        m["content_scripts"] = serde_json::Value::Array(kept);
    }
    let text = serde_json::to_string_pretty(&m).map_err(|e| e.to_string())?;
    fs::write(dir.join("manifest.json"), text).map_err(|e| e.to_string())
}

fn newer(a: &str, b: &str) -> bool {
    let parse = |v: &str| v.split('.').map(|x| x.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    parse(a) > parse(b)
}

pub fn check_update(id: &str, dir: &Path, version: &str) -> Result<Option<String>, String> {
    let url = format!(
        "https://clients2.google.com/service/update2/crx?prodversion=140.0.0.0&acceptformat=crx3&x=id%3D{id}%26v%3D{}%26uc",
        url_part(version)
    );
    let xml = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(20))
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36")
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    let Some(i) = xml.find("<updatecheck") else {
        return Ok(None);
    };
    let tag = &xml[i..xml[i..].find('>').map(|j| i + j).unwrap_or(xml.len())];
    let Some(v) = tag.split("version=\"").nth(1).and_then(|r| r.split('"').next()) else {
        return Ok(None);
    };
    if !newer(v, version) {
        return Ok(None);
    }
    install_as(id, dir, &format!("{id}.upd"))?;
    Ok(Some(v.to_string()))
}

pub fn apply_updates(dir: &Path, sites: &std::collections::BTreeMap<String, Vec<String>>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        let Some(id) = n.strip_suffix(".upd") else {
            continue;
        };
        let dest = dir.join(id);
        let old = dir.join(format!("{id}.del"));
        let _ = fs::remove_dir_all(&old);
        if dest.exists() && fs::rename(&dest, &old).is_err() {
            continue;
        }
        if fs::rename(e.path(), &dest).is_ok() {
            let _ = fs::remove_dir_all(&old);
            if let Some(list) = sites.get(id) {
                let _ = set_sites(&dest, Some(list.as_slice()));
            }
        } else if old.exists() {
            let _ = fs::rename(&old, &dest);
        }
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)?.flatten() {
        let p = e.path();
        let t = to.join(e.file_name());
        if p.is_dir() {
            copy_dir(&p, &t)?;
        } else {
            fs::copy(&p, &t)?;
        }
    }
    Ok(())
}

pub fn load_unpacked(src: &Path, dir: &Path) -> Result<PathBuf, String> {
    if !src.join("manifest.json").exists() {
        return Err("Ce dossier n'a pas de manifest.json.".into());
    }
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    h.update(src.to_string_lossy().as_bytes());
    let digest = h.finalize();
    let id: String = digest
        .iter()
        .take(16)
        .flat_map(|b| [b >> 4, b & 15])
        .map(|n| (b'a' + n) as char)
        .collect();
    let dest = dir.join(&id);
    let tmp = dir.join(format!("{id}.tmp"));
    let _ = fs::remove_dir_all(&tmp);
    copy_dir(src, &tmp).map_err(|e| e.to_string())?;
    let _ = fs::write(tmp.join(LOCAL), src.to_string_lossy().as_bytes());
    let _ = fs::remove_dir_all(&dest);
    fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub fn is_local(dir: &Path) -> bool {
    dir.join(LOCAL).exists()
}
