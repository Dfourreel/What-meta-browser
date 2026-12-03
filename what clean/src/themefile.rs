use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const EXT: &str = "what";
const KIND: &str = "what-theme";
const FORMAT: u64 = 1;
const MANIFEST: &str = "theme.json";
const MAX_MANIFEST: u64 = 64 * 1024;
const MAX_LOGO: u64 = 8 * 1024 * 1024;
const MAX_IMAGE: u64 = 64 * 1024 * 1024;
const MAX_VIDEO: u64 = 1024 * 1024 * 1024;
const MAX_ENTRIES: usize = 16;
const IMAGE_EXTS: [&str; 7] = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "avif"];
const LOGO_EXTS: [&str; 9] = ["png", "jpg", "jpeg", "webp", "gif", "svg", "ico", "bmp", "avif"];

pub struct Pack {
    pub name: String,
    pub bg: String,
    pub accent: String,
    pub text: String,
    pub blur: u32,
    pub dim: u32,
    pub logo_size: u32,
    pub clock: String,
    pub clock_pos: String,
    pub clock_font: String,
    pub clock_size: u32,
    pub clock_sec: bool,
    pub clock_color: String,
    pub fond: Option<PathBuf>,
    pub logo: Option<PathBuf>,
    pub made_with: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub name: String,
    pub bg: String,
    pub accent: String,
    pub text: String,
    pub blur: u32,
    pub dim: u32,
    pub logo_size: u32,
    pub clock: String,
    pub clock_pos: String,
    pub clock_font: String,
    pub clock_size: u32,
    pub clock_sec: bool,
    pub clock_color: String,
    pub fond: String,
    pub logo: String,
}

pub fn is_theme_file(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case(EXT))
        .unwrap_or(false)
}

pub fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_end_matches('.').trim().to_string();
    let upper = clean.to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&upper.as_str())
        || ((upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.len() == 4
            && upper.ends_with(|c: char| c.is_ascii_digit()));
    let stem = if clean.is_empty() {
        "theme".to_string()
    } else if reserved {
        format!("theme-{clean}")
    } else {
        clean
    };
    format!("{stem}.{EXT}")
}

pub fn fresh(root: &Path, stem: &str, ext: &str, from: u64) -> String {
    let mut n = from.max(1);
    loop {
        let name = format!("{stem}-{n}.{ext}");
        if !root.join(&name).exists() && !root.join(format!("{name}.part")).exists() {
            return name;
        }
        n += 1;
    }
}

fn ext_of(p: &Path) -> String {
    p.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn hex(s: &str) -> Option<String> {
    crate::settings::parse_hex(s).map(|(r, g, b)| format!("#{r:02x}{g:02x}{b:02x}"))
}

fn clean_name(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control()).collect();
    s.trim().chars().take(40).collect::<String>().trim().to_string()
}

pub fn export(p: &Pack, dest: &Path) -> Result<(), String> {
    let part = dest.with_file_name(format!(
        "{}.part",
        dest.file_name().and_then(|n| n.to_str()).unwrap_or("theme.what")
    ));
    let r = write_pack(p, &part);
    match r {
        Ok(()) => {
            let _ = fs::remove_file(dest);
            fs::rename(&part, dest).map_err(|e| {
                let _ = fs::remove_file(&part);
                e.to_string()
            })
        }
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(e)
        }
    }
}

fn write_pack(p: &Pack, out: &Path) -> Result<(), String> {
    let file = fs::File::create(out).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let packed = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let stored = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .large_file(true);
    let add = |zip: &mut zip::ZipWriter<fs::File>, src: &Path, stem: &str| -> Result<String, String> {
        let ext = ext_of(src);
        let name = format!("{stem}.{ext}");
        let mut f = fs::File::open(src).map_err(|e| e.to_string())?;
        let opts = if crate::settings::is_video(&name) {
            stored.clone()
        } else {
            packed.clone()
        };
        zip.start_file(name.as_str(), opts).map_err(|e| e.to_string())?;
        std::io::copy(&mut f, zip).map_err(|e| e.to_string())?;
        Ok(name)
    };
    let fond = match &p.fond {
        Some(src) => Some(add(&mut zip, src, "fond")?),
        None => None,
    };
    let logo = match &p.logo {
        Some(src) => Some(add(&mut zip, src, "logo")?),
        None => None,
    };
    let manifest = json!({
        "type": KIND,
        "format": FORMAT,
        "name": p.name,
        "colors": { "bg": p.bg, "accent": p.accent, "text": p.text },
        "fond": fond.map(|f| json!({ "file": f, "blur": p.blur, "dim": p.dim })),
        "logo": logo.map(|f| json!({ "file": f, "size": p.logo_size })),
        "clock": {
            "mode": crate::settings::clock_mode(&p.clock),
            "pos": crate::settings::clock_pos(&p.clock_pos),
            "font": crate::settings::clock_font(&p.clock_font),
            "size": p.clock_size,
            "seconds": p.clock_sec,
            "color": crate::settings::clock_color(&p.clock_color),
        },
        "made_with": p.made_with,
    });
    let text = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    zip.start_file(MANIFEST, packed).map_err(|e| e.to_string())?;
    zip.write_all(&text).map_err(|e| e.to_string())?;
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn sniff(ext: &str, head: &[u8]) -> bool {
    let at = |i: usize, s: &[u8]| head.len() >= i + s.len() && &head[i..i + s.len()] == s;
    match ext {
        "png" => at(0, b"\x89PNG"),
        "jpg" | "jpeg" => at(0, &[0xff, 0xd8]),
        "gif" => at(0, b"GIF8"),
        "webp" => at(0, b"RIFF") && at(8, b"WEBP"),
        "bmp" => at(0, b"BM"),
        "ico" => at(0, &[0, 0, 1, 0]),
        "avif" | "mp4" | "m4v" | "mov" => at(4, b"ftyp") || at(4, b"moov") || at(4, b"wide") || at(4, b"mdat"),
        "webm" | "mkv" => at(0, &[0x1a, 0x45, 0xdf, 0xa3]),
        "ogv" => at(0, b"OggS"),
        "svg" => {
            let t = String::from_utf8_lossy(head);
            let t = t.trim_start_matches('\u{feff}').trim_start();
            t.starts_with('<')
        }
        _ => false,
    }
}

fn pick<R: Read + std::io::Seek>(
    z: &mut zip::ZipArchive<R>,
    entry: &Value,
    stem: &str,
    root: &Path,
    from: u64,
) -> Result<String, String> {
    let Some(file) = entry["file"].as_str() else {
        return Ok(String::new());
    };
    let Some((s, ext)) = file.rsplit_once('.') else {
        return Err(bad());
    };
    let ext = ext.to_ascii_lowercase();
    let video = crate::settings::VIDEO_EXTS.contains(&ext.as_str());
    let allowed = if stem == "logo" {
        LOGO_EXTS.contains(&ext.as_str())
    } else {
        IMAGE_EXTS.contains(&ext.as_str()) || video
    };
    if s != stem || !allowed {
        return Err(bad());
    }
    let limit = if stem == "logo" {
        MAX_LOGO
    } else if video {
        MAX_VIDEO
    } else {
        MAX_IMAGE
    };
    let mut f = z.by_name(file).map_err(|_| bad())?;
    if f.size() > limit {
        return Err(crate::i18n::tr("Un fichier du thème est trop gros"));
    }
    let mut head = vec![0u8; 64];
    let mut got = 0;
    while got < head.len() {
        let n = f.read(&mut head[got..]).map_err(|_| bad())?;
        if n == 0 {
            break;
        }
        got += n;
    }
    head.truncate(got);
    if !sniff(&ext, &head) {
        return Err(crate::i18n::tr("Une image du thème est abîmée"));
    }
    let name = fresh(root, stem, &ext, from);
    let part = root.join(format!("{name}.part"));
    let res = (|| -> Result<u64, String> {
        let mut out = fs::File::create(&part).map_err(|e| e.to_string())?;
        out.write_all(&head).map_err(|e| e.to_string())?;
        let n = std::io::copy(&mut (&mut f).take(limit + 1 - head.len() as u64), &mut out).map_err(|_| bad())?;
        out.flush().map_err(|e| e.to_string())?;
        Ok(n + head.len() as u64)
    })();
    match res {
        Ok(n) if n <= limit => fs::rename(&part, root.join(&name)).map(|_| name).map_err(|e| {
            let _ = fs::remove_file(&part);
            e.to_string()
        }),
        Ok(_) => {
            let _ = fs::remove_file(&part);
            Err(crate::i18n::tr("Un fichier du thème est trop gros"))
        }
        Err(e) => {
            let _ = fs::remove_file(&part);
            Err(e)
        }
    }
}

fn bad() -> String {
    crate::i18n::tr("Ce fichier n'est pas un thème what valide")
}

pub fn import(file: &Path, root: &Path, from: u64) -> Result<Loaded, String> {
    let f = fs::File::open(file).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(std::io::BufReader::new(f)).map_err(|_| bad())?;
    if z.len() > MAX_ENTRIES {
        return Err(bad());
    }
    let manifest: Value = {
        let m = z.by_name(MANIFEST).map_err(|_| bad())?;
        if m.size() > MAX_MANIFEST {
            return Err(bad());
        }
        let mut buf = Vec::new();
        m.take(MAX_MANIFEST + 1).read_to_end(&mut buf).map_err(|_| bad())?;
        serde_json::from_slice(&buf).map_err(|_| bad())?
    };
    if manifest["type"].as_str() != Some(KIND) {
        return Err(bad());
    }
    if manifest["format"].as_u64().unwrap_or(1) > FORMAT {
        return Err(crate::i18n::tr("Ce thème vient d'une version plus récente de what"));
    }
    let c = &manifest["colors"];
    let (Some(bg), Some(accent)) = (
        hex(c["bg"].as_str().unwrap_or("")),
        hex(c["accent"].as_str().unwrap_or("")),
    ) else {
        return Err(bad());
    };
    let text = hex(c["text"].as_str().unwrap_or("")).unwrap_or_default();
    let stem = file
        .file_stem()
        .and_then(|s| s.to_str())
        .map(clean_name)
        .unwrap_or_default();
    let mut name = clean_name(manifest["name"].as_str().unwrap_or(""));
    if name.is_empty() {
        name = stem;
    }
    let fond = pick(&mut z, &manifest["fond"], "fond", root, from)?;
    let logo = match pick(&mut z, &manifest["logo"], "logo", root, from) {
        Ok(l) => l,
        Err(e) => {
            if !fond.is_empty() {
                let _ = fs::remove_file(root.join(&fond));
            }
            return Err(e);
        }
    };
    let num = |v: &Value, d: u64| v.as_u64().unwrap_or(d) as u32;
    Ok(Loaded {
        name,
        bg,
        accent,
        text,
        blur: num(&manifest["fond"]["blur"], 0).min(40),
        dim: num(&manifest["fond"]["dim"], 0).min(85),
        logo_size: num(&manifest["logo"]["size"], 96).clamp(32, 200),
        clock: crate::settings::clock_mode(manifest["clock"]["mode"].as_str().unwrap_or("")),
        clock_pos: crate::settings::clock_pos(manifest["clock"]["pos"].as_str().unwrap_or("")),
        clock_font: crate::settings::clock_font(manifest["clock"]["font"].as_str().unwrap_or("")),
        clock_size: num(&manifest["clock"]["size"], 96).clamp(40, 220),
        clock_sec: manifest["clock"]["seconds"].as_bool().unwrap_or(false),
        clock_color: crate::settings::clock_color(manifest["clock"]["color"].as_str().unwrap_or("")),
        fond,
        logo,
    })
}
