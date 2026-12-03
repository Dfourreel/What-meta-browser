use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

type Rgb = (u8, u8, u8);

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub dark: bool,
    pub bg: Rgb,
    pub frame: Rgb,
    pub text: Rgb,
}

#[rustfmt::skip]
pub const THEMES: &[Theme] = &[
    Theme { id: "noir", name: "Noir", dark: true, bg: (0x00, 0x00, 0x00), frame: (0x00, 0x00, 0x00), text: (0xe7, 0xe7, 0xe7) },
    Theme { id: "graphite", name: "Graphite", dark: true, bg: (0x18, 0x19, 0x1b), frame: (0x18, 0x19, 0x1b), text: (0xe2, 0xe2, 0xe2) },
    Theme { id: "minuit", name: "Minuit", dark: true, bg: (0x06, 0x0a, 0x12), frame: (0x06, 0x0a, 0x12), text: (0xdb, 0xe3, 0xf2) },
    Theme { id: "rose", name: "Rose nuit", dark: true, bg: (0x0c, 0x06, 0x09), frame: (0x0c, 0x06, 0x09), text: (0xf4, 0xe1, 0xec) },
    Theme { id: "papier", name: "Papier", dark: false, bg: (0xf5, 0xf4, 0xf0), frame: (0xe7, 0xe6, 0xe2), text: (0x1b, 0x1b, 0x1b) },
];

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct MyTheme {
    pub id: u32,
    pub name: String,
    pub bg: String,
    pub accent: String,
    pub text: String,
    pub look: Option<Look>,
}

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Look {
    pub bg_image: String,
    pub bg_blur: u32,
    pub bg_dim: u32,
    pub logo_image: String,
    pub logo_size: u32,
    pub clock: String,
    pub clock_pos: String,
    pub clock_font: String,
    pub clock_size: u32,
    pub clock_sec: bool,
    pub clock_color: String,
}

pub const CLOCK_MODES: [&str; 3] = ["", "heure", "date"];
pub const CLOCK_POS: [&str; 9] = ["hg", "h", "hd", "g", "c", "d", "bg", "b", "bd"];
pub const CLOCK_FONTS: [&str; 7] = ["fine", "systeme", "bahn", "mono", "serif", "script", "ascii"];

pub fn clock_mode(v: &str) -> String {
    if CLOCK_MODES.contains(&v) { v } else { "" }.to_string()
}

pub fn clock_pos(v: &str) -> String {
    if CLOCK_POS.contains(&v) { v } else { "c" }.to_string()
}

pub fn clock_color(v: &str) -> String {
    parse_hex(v)
        .map(|(r, g, b)| format!("#{r:02x}{g:02x}{b:02x}"))
        .unwrap_or_default()
}

pub const SLEEP_MINS: [u32; 4] = [1, 5, 10, 30];

pub fn sleep_min(v: u32) -> u32 {
    if SLEEP_MINS.contains(&v) {
        v
    } else {
        5
    }
}

pub fn clock_font(v: &str) -> String {
    if CLOCK_FONTS.contains(&v) { v } else { "fine" }.to_string()
}

impl Look {
    pub fn norm(&self) -> Look {
        Look {
            clock: clock_mode(&self.clock),
            clock_pos: clock_pos(&self.clock_pos),
            clock_font: clock_font(&self.clock_font),
            clock_size: if self.clock_size == 0 {
                96
            } else {
                self.clock_size.clamp(40, 220)
            },
            clock_color: clock_color(&self.clock_color),
            ..self.clone()
        }
    }

    fn files(&self, out: &mut BTreeSet<String>) {
        for f in [&self.bg_image, &self.logo_image] {
            if !f.is_empty() {
                out.insert(f.clone());
            }
        }
    }

    pub fn image(&self) -> &str {
        if self.bg_image.is_empty() || is_video(&self.bg_image) {
            ""
        } else {
            &self.bg_image
        }
    }
}

pub fn base_colors(id: &str) -> (String, String) {
    let (bg, accent) = match id {
        "graphite" => ("#18191b", "#e2e2e2"),
        "minuit" => ("#060a12", "#8fb0ff"),
        "rose" => ("#0c0609", "#ff9ccf"),
        "papier" => ("#f5f4f0", "#1b1b1b"),
        _ => ("#000000", "#e7e7e7"),
    };
    (bg.into(), accent.into())
}

pub fn is_theme(id: &str) -> bool {
    id == "perso" || THEMES.iter().any(|t| t.id == id)
}

pub struct Palette {
    pub id: String,
    pub dark: bool,
    pub bg: Rgb,
    pub frame: Rgb,
    pub text: Rgb,
    pub vars: Vec<(&'static str, String)>,
    pub start_vars: Vec<(&'static str, String)>,
}

impl Palette {
    pub fn rgba(&self) -> (u8, u8, u8, u8) {
        (self.bg.0, self.bg.1, self.bg.2, 255)
    }
    pub fn frame_rgba(&self) -> (u8, u8, u8, u8) {
        (self.frame.0, self.frame.1, self.frame.2, 255)
    }
}

pub fn parse_hex(s: &str) -> Option<Rgb> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn lum(c: Rgb) -> f32 {
    let f = |x: u8| {
        let v = x as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
}

fn rgba(c: Rgb, a: f32) -> String {
    format!("rgba({},{},{},{a})", c.0, c.1, c.2)
}

pub fn palette(s: &Settings) -> Palette {
    if s.theme == "perso" {
        let bg = parse_hex(&s.custom_bg).unwrap_or((0x10, 0x10, 0x14));
        let accent = parse_hex(&s.custom_accent).unwrap_or((0x8f, 0xb0, 0xff));
        let dark = lum(bg) < 0.22;
        let (black, white) = ((0, 0, 0), (255, 255, 255));
        let text = parse_hex(&s.custom_text).unwrap_or(if dark {
            mix((0xf2, 0xf2, 0xf2), accent, 0.06)
        } else {
            mix((0x16, 0x16, 0x16), accent, 0.06)
        });
        let frame = if dark {
            mix(bg, black, 0.22)
        } else {
            mix(bg, black, 0.06)
        };
        let tab = mix(bg, text, 0.10);
        let field = if dark {
            mix(bg, black, 0.12)
        } else {
            mix(bg, white, 0.6)
        };
        let fieldf = mix(field, text, 0.05);
        let muted = mix(text, bg, 0.45);
        let border = mix(bg, text, 0.15);
        let panel = if dark {
            mix(bg, black, 0.10)
        } else {
            mix(bg, white, 0.35)
        };
        let ontext = if lum(accent) > 0.4 { (0, 0, 0) } else { (255, 255, 255) };
        let vars = vec![
            ("--frame", hex(frame)),
            ("--bar", hex(bg)),
            ("--tab", hex(tab)),
            ("--field", hex(field)),
            ("--fieldf", hex(fieldf)),
            ("--text", hex(text)),
            ("--muted", hex(muted)),
            ("--accent", hex(accent)),
            ("--border", hex(border)),
            ("--panel", hex(panel)),
            ("--hover", rgba(text, 0.07)),
            ("--active", rgba(text, 0.12)),
            ("--on", hex(accent)),
            ("--ontext", hex(ontext)),
            ("--star", hex(accent)),
        ];
        let start_vars = vec![
            ("--bg", hex(bg)),
            ("--field", hex(field)),
            ("--field-focus", hex(fieldf)),
            ("--fg", hex(text)),
            ("--muted", hex(muted)),
            ("--border", hex(border)),
            ("--star", hex(accent)),
        ];
        return Palette {
            id: "perso".into(),
            dark,
            bg,
            frame,
            text,
            vars,
            start_vars,
        };
    }
    let t = THEMES.iter().find(|t| t.id == s.theme).unwrap_or(&THEMES[0]);
    Palette {
        id: t.id.into(),
        dark: t.dark,
        bg: t.bg,
        frame: t.frame,
        text: t.text,
        vars: Vec::new(),
        start_vars: Vec::new(),
    }
}

pub struct Engine {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
}

#[rustfmt::skip]
pub const ENGINES: &[Engine] = &[
    Engine { id: "ddg", name: "DuckDuckGo", url: "https://duckduckgo.com/?q=" },
    Engine { id: "startpage", name: "Startpage", url: "https://www.startpage.com/do/search?q=" },
    Engine { id: "brave", name: "Brave Search", url: "https://search.brave.com/search?q=" },
    Engine { id: "qwant", name: "Qwant", url: "https://www.qwant.com/?q=" },
    Engine { id: "google", name: "Google", url: "https://www.google.com/search?q=" },
];

pub fn engine(id: &str) -> &'static Engine {
    ENGINES.iter().find(|e| e.id == id).unwrap_or(&ENGINES[0])
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub engine: String,
    pub kept: BTreeSet<String>,
    pub autoclean: bool,
    pub disabled_exts: BTreeSet<String>,
    pub pinned_exts: Vec<String>,
    pub custom_bg: String,
    pub custom_accent: String,
    pub bg_image: String,
    pub bg_blur: u32,
    pub bg_dim: u32,
    pub bg_version: u64,
    pub ui_bg: bool,
    pub auto_theme: bool,
    pub logo_image: String,
    pub logo_version: u64,
    pub logo_size: u32,
    pub clock: String,
    pub clock_pos: String,
    pub clock_font: String,
    pub clock_size: u32,
    pub clock_sec: bool,
    pub clock_color: String,
    pub anti_stream: bool,
    pub never_save: Vec<String>,
    pub default_ask: bool,
    pub discord_ask: bool,
    pub discord_rpc: bool,
    pub discord_music: bool,
    pub music_on: bool,
    pub music_bars: bool,
    pub music_follow: String,
    pub music_pos: Option<(i32, i32)>,
    pub music_size: Option<(u32, u32)>,
    pub music_top: bool,
    pub music_asked: bool,
    pub dl_ask: bool,
    pub dl_dir: String,
    pub smartscreen: bool,
    pub guard_on: bool,
    pub guard_list: bool,
    pub clean_links: bool,
    pub scrub_images: bool,
    pub ident_on: bool,
    pub tab_sleep: bool,
    pub sleep_min: u32,
    pub frame_native: bool,
    pub https_up: bool,
    pub webrtc_guard: bool,
    pub lang: String,
    pub update_check: bool,
    pub update_bg: bool,
    pub update_done: String,
    pub games_side: bool,
    pub ext_sites: BTreeMap<String, Vec<String>>,
    pub vault_lock_min: u32,
    pub vault_lock_hidden: bool,
    pub backup_auto: bool,
    pub custom_text: String,
    pub my_themes: Vec<MyTheme>,
    pub my_theme: u32,
    pub my_next: u32,
    pub base_look: Option<Look>,
    pub audio_device: String,
    pub audio_volume: u32,
    pub audio_mute: bool,
    pub first_run_done: bool,
    pub sound_on: bool,
    pub sound_tab: String,
    pub sound_key: String,
    pub sound_volume: u32,
    pub sound_version: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: "noir".into(),
            engine: "ddg".into(),
            kept: ["discord.com", "google.com", "youtube.com", "github.com"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            autoclean: true,
            disabled_exts: BTreeSet::new(),
            pinned_exts: Vec::new(),
            custom_bg: "#101014".into(),
            custom_accent: "#8fb0ff".into(),
            bg_image: String::new(),
            bg_blur: 0,
            bg_dim: 25,
            bg_version: 0,
            ui_bg: false,
            auto_theme: false,
            logo_image: String::new(),
            logo_version: 0,
            logo_size: 84,
            clock: String::new(),
            clock_pos: "c".into(),
            clock_font: "fine".into(),
            clock_size: 96,
            clock_sec: false,
            clock_color: String::new(),
            anti_stream: false,
            never_save: Vec::new(),
            default_ask: true,
            discord_ask: true,
            discord_rpc: true,
            discord_music: true,
            music_on: true,
            music_bars: true,
            music_follow: String::new(),
            music_pos: None,
            music_size: None,
            music_top: false,
            music_asked: false,
            dl_ask: true,
            dl_dir: String::new(),
            smartscreen: false,
            guard_on: true,
            guard_list: true,
            clean_links: true,
            scrub_images: true,
            ident_on: true,
            tab_sleep: true,
            sleep_min: 5,
            frame_native: false,
            https_up: true,
            webrtc_guard: true,
            lang: String::new(),
            update_check: true,
            update_bg: false,
            update_done: String::new(),
            games_side: true,
            ext_sites: BTreeMap::new(),
            vault_lock_min: 10,
            vault_lock_hidden: false,
            backup_auto: true,
            custom_text: String::new(),
            my_themes: Vec::new(),
            my_theme: 0,
            my_next: 1,
            base_look: None,
            audio_device: String::new(),
            audio_volume: 100,
            audio_mute: false,
            first_run_done: false,
            sound_on: false,
            sound_tab: String::new(),
            sound_key: String::new(),
            sound_volume: 60,
            sound_version: 0,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Settings {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, s);
        }
    }

    pub fn bg_url(&self) -> String {
        if self.bg_image.is_empty() {
            String::new()
        } else {
            format!("/fond?v={}", self.bg_version)
        }
    }

    pub fn bg_is_video(&self) -> bool {
        is_video(&self.bg_image)
    }

    pub fn logo_url(&self) -> String {
        if self.logo_image.is_empty() {
            String::new()
        } else {
            format!("/logo?v={}", self.logo_version)
        }
    }

    pub fn look(&self) -> Look {
        Look {
            bg_image: self.bg_image.clone(),
            bg_blur: self.bg_blur,
            bg_dim: self.bg_dim,
            logo_image: self.logo_image.clone(),
            logo_size: self.logo_size,
            clock: self.clock.clone(),
            clock_pos: self.clock_pos.clone(),
            clock_font: self.clock_font.clone(),
            clock_size: self.clock_size,
            clock_sec: self.clock_sec,
            clock_color: self.clock_color.clone(),
        }
    }

    pub fn set_look(&mut self, l: &Look) {
        if self.bg_image != l.bg_image {
            self.bg_image = l.bg_image.clone();
            self.bg_version += 1;
        }
        if self.logo_image != l.logo_image {
            self.logo_image = l.logo_image.clone();
            self.logo_version += 1;
        }
        self.bg_blur = l.bg_blur.min(40);
        self.bg_dim = l.bg_dim.min(85);
        self.logo_size = l.logo_size.clamp(32, 200);
        self.clock = clock_mode(&l.clock);
        self.clock_pos = clock_pos(&l.clock_pos);
        self.clock_font = clock_font(&l.clock_font);
        self.clock_size = if l.clock_size == 0 {
            96
        } else {
            l.clock_size.clamp(40, 220)
        };
        self.clock_sec = l.clock_sec;
        self.clock_color = clock_color(&l.clock_color);
    }

    pub fn look_files(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        self.look().files(&mut out);
        if let Some(b) = &self.base_look {
            b.files(&mut out);
        }
        for t in &self.my_themes {
            if let Some(l) = &t.look {
                l.files(&mut out);
            }
        }
        out
    }

    pub fn my_dirty(&self) -> bool {
        if self.theme != "perso" || self.my_theme == 0 {
            return false;
        }
        let Some(t) = self.my_themes.iter().find(|t| t.id == self.my_theme) else {
            return false;
        };
        let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
        !same(&t.bg, &self.custom_bg)
            || !same(&t.accent, &self.custom_accent)
            || !same(&t.text, &self.custom_text)
            || t.look.as_ref().map(|l| l.norm() != self.look().norm()).unwrap_or(false)
    }
}

const START_TEMPLATE: &str = include_str!("start.html");

pub fn start_look(s: &Settings) -> serde_json::Value {
    let p = palette(s);
    serde_json::json!({
        "theme": p.id,
        "vars": p.start_vars.iter().map(|(k, v)| (k.to_string(), v.clone())).collect::<std::collections::BTreeMap<_, _>>(),
        "img": s.bg_url(),
        "video": s.bg_is_video(),
        "blur": s.bg_blur.min(40),
        "dim": s.bg_dim.min(85),
        "ui": s.ui_bg && !s.bg_image.is_empty(),
        "ox": if s.games_side { crate::SIDE_W } else { 0.0 },
        "oy": crate::TOP_H,
        "logo": s.logo_url(),
        "logoSize": s.logo_size.clamp(32, 200),
        "clock": clock_mode(&s.clock),
        "clockPos": clock_pos(&s.clock_pos),
        "clockFont": clock_font(&s.clock_font),
        "clockSize": s.clock_size.clamp(40, 220),
        "clockSec": s.clock_sec,
        "clockColor": clock_color(&s.clock_color),
    })
}

pub const VIDEO_EXTS: [&str; 6] = ["mp4", "m4v", "webm", "mov", "ogv", "mkv"];

pub fn is_video(file: &str) -> bool {
    let ext = file.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    VIDEO_EXTS.contains(&ext.as_str())
}

pub fn mime_of(file: &str) -> &'static str {
    match file.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "mp4" | "m4v" | "mov" => "video/mp4",
        "webm" | "mkv" => "video/webm",
        "ogv" => "video/ogg",
        _ => "image/png",
    }
}

pub fn audio_mime_of(file: &str) -> &'static str {
    match file.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "wav" => "audio/wav",
        "ogg" | "oga" => "audio/ogg",
        "m4a" | "aac" => "audio/mp4",
        "flac" => "audio/flac",
        "webm" => "audio/webm",
        _ => "audio/mpeg",
    }
}

pub fn render_start(s: &Settings, home: &serde_json::Value) -> String {
    let e = engine(&s.engine);
    START_TEMPLATE
        .replace("{{HOME}}", &home.to_string())
        .replace("{{LOOK}}", &start_look(s).to_string())
        .replace("{{THEME}}", &palette(s).id)
        .replace("{{ENGINE_URL}}", e.url)
        .replace("{{ENGINE_NAME}}", e.name)
        .replace("__I18N__", &crate::i18n::script())
}
