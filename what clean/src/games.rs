use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Known {
    pub key: &'static str,
    pub name: &'static str,
    pub site: &'static str,
    pub scheme: &'static str,
    pub launch: &'static str,
    pub exe: &'static [&'static str],
}

#[rustfmt::skip]
pub const CATALOG: &[Known] = &[
    Known { key: "steam", name: "Steam", site: "https://store.steampowered.com/", scheme: "steam", launch: "steam://open/main",
        exe: &[r"%ProgramFiles(x86)%\Steam\steam.exe", r"%ProgramFiles%\Steam\steam.exe"] },
    Known { key: "discord", name: "Discord", site: "https://discord.com/app", scheme: "discord", launch: "discord://-/",
        exe: &[r"%LOCALAPPDATA%\Discord\app-*\Discord.exe"] },
    Known { key: "epic", name: "Epic Games", site: "https://store.epicgames.com/", scheme: "com.epicgames.launcher", launch: "com.epicgames.launcher://store",
        exe: &[r"%ProgramFiles(x86)%\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe", r"%ProgramFiles(x86)%\Epic Games\Launcher\Portal\Binaries\Win32\EpicGamesLauncher.exe"] },
    Known { key: "battlenet", name: "Battle.net", site: "https://battle.net/", scheme: "battlenet", launch: "battlenet://",
        exe: &[r"%ProgramFiles(x86)%\Battle.net\Battle.net Launcher.exe", r"%ProgramFiles(x86)%\Battle.net\Battle.net.exe"] },
    Known { key: "twitch", name: "Twitch", site: "https://www.twitch.tv/", scheme: "", launch: "", exe: &[] },
    Known { key: "roblox", name: "Roblox", site: "https://www.roblox.com/home", scheme: "", launch: "",
        exe: &[r"%LOCALAPPDATA%\Roblox\Versions\version-*\RobloxPlayerBeta.exe", r"%ProgramFiles(x86)%\Roblox\Versions\version-*\RobloxPlayerBeta.exe", r"%ProgramFiles%\Roblox\Versions\version-*\RobloxPlayerBeta.exe"] },
    Known { key: "riot", name: "Riot Games", site: "https://www.riotgames.com/", scheme: "", launch: "",
        exe: &[r"C:\Riot Games\Riot Client\RiotClientServices.exe", r"%ProgramFiles%\Riot Games\Riot Client\RiotClientServices.exe"] },
    Known { key: "ubisoft", name: "Ubisoft Connect", site: "https://www.ubisoft.com/", scheme: "uplay", launch: "uplay://",
        exe: &[r"%ProgramFiles(x86)%\Ubisoft\Ubisoft Game Launcher\UbisoftConnect.exe"] },
    Known { key: "ea", name: "EA app", site: "https://www.ea.com/", scheme: "", launch: "",
        exe: &[r"%ProgramFiles%\Electronic Arts\EA Desktop\EA Desktop\EALauncher.exe"] },
    Known { key: "gog", name: "GOG Galaxy", site: "https://www.gog.com/", scheme: "goggalaxy", launch: "goggalaxy://openGameView/",
        exe: &[r"%ProgramFiles(x86)%\GOG Galaxy\GalaxyClient.exe"] },
    Known { key: "minecraft", name: "Minecraft", site: "https://www.minecraft.net/", scheme: "", launch: "",
        exe: &[r"%ProgramFiles(x86)%\Minecraft Launcher\MinecraftLauncher.exe"] },
    Known { key: "xbox", name: "Xbox", site: "https://www.xbox.com/", scheme: "xbox", launch: "xbox://", exe: &[] },
    Known { key: "kick", name: "Kick", site: "https://kick.com/", scheme: "", launch: "", exe: &[] },
    Known { key: "youtube", name: "YouTube", site: "https://www.youtube.com/", scheme: "", launch: "", exe: &[] },
    Known { key: "spotify", name: "Spotify", site: "https://open.spotify.com/", scheme: "spotify", launch: "spotify:",
        exe: &[r"%APPDATA%\Spotify\Spotify.exe"] },
];

const DEFAULTS: [&str; 6] = ["steam", "discord", "epic", "battlenet", "twitch", "roblox"];

#[derive(Serialize, Deserialize, Clone)]
pub struct Game {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub web: bool,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub tried: bool,
    #[serde(default)]
    pub icon_exe: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Games {
    pub next: u32,
    pub list: Vec<Game>,
}

pub enum Action {
    Uri(String),
    Site(String),
    Program(String),
}

pub fn known(key: &str) -> Option<&'static Known> {
    CATALOG.iter().find(|k| k.key == key)
}

impl Games {
    pub fn load(path: &Path) -> Games {
        if let Some(g) = fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Games>(&s).ok())
        {
            return g;
        }
        let mut g = Games {
            next: 1,
            list: Vec::new(),
        };
        for k in DEFAULTS {
            g.add_known(k);
        }
        g
    }

    pub fn save(&self, path: &Path) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("tmp");
            if fs::write(&tmp, s).is_ok() {
                let _ = fs::rename(&tmp, path);
            }
        }
    }

    fn push(&mut self, mut g: Game) -> u32 {
        let id = self.next.max(1);
        self.next = id + 1;
        g.id = id;
        self.list.push(g);
        id
    }

    pub fn add_known(&mut self, key: &str) -> Option<u32> {
        let k = known(key)?;
        if self.list.iter().any(|g| g.key == key) {
            return None;
        }
        Some(self.push(Game {
            id: 0,
            name: k.name.into(),
            key: key.into(),
            url: k.site.into(),
            path: String::new(),
            web: false,
            icon: String::new(),
            tried: false,
            icon_exe: false,
        }))
    }

    pub fn add_site(&mut self, name: &str, url: &str) -> u32 {
        self.push(Game {
            id: 0,
            name: crate::favs::clean_name(name, url),
            key: String::new(),
            url: url.into(),
            path: String::new(),
            web: true,
            icon: String::new(),
            tried: false,
            icon_exe: false,
        })
    }

    pub fn add_program(&mut self, path: &Path) -> u32 {
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Jeu".into());
        let name: String = name.chars().take(40).collect();
        self.push(Game {
            id: 0,
            name,
            key: String::new(),
            url: String::new(),
            path: path.to_string_lossy().to_string(),
            web: false,
            icon: String::new(),
            tried: false,
            icon_exe: false,
        })
    }

    pub fn get(&self, id: u32) -> Option<&Game> {
        self.list.iter().find(|g| g.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Game> {
        self.list.iter_mut().find(|g| g.id == id)
    }

    pub fn remove(&mut self, id: u32) -> Option<Game> {
        let i = self.list.iter().position(|g| g.id == id)?;
        Some(self.list.remove(i))
    }

    pub fn shift(&mut self, id: u32, dir: i64) {
        let Some(i) = self.list.iter().position(|g| g.id == id) else {
            return;
        };
        let j = i as i64 + dir;
        if j >= 0 && (j as usize) < self.list.len() {
            self.list.swap(i, j as usize);
        }
    }
}

impl Known {
    pub fn app_exe(&self) -> Option<PathBuf> {
        self.exe
            .iter()
            .filter_map(|p| find_glob(p))
            .max_by_key(|p| modified(p))
            .or_else(|| scheme_exe(self.scheme))
    }

    pub fn is_app(&self) -> bool {
        !self.scheme.is_empty() || !self.exe.is_empty()
    }
}

impl Game {
    pub fn kind(&self) -> &'static str {
        if !self.path.is_empty() {
            "prog"
        } else if !self.key.is_empty() && known(&self.key).map(|k| k.is_app()).unwrap_or(false) {
            "app"
        } else {
            "site"
        }
    }

    pub fn resolve(&self) -> Option<PathBuf> {
        if self.path.is_empty() {
            return None;
        }
        let p = PathBuf::from(&self.path);
        newest_version(&p).or_else(|| p.exists().then_some(p))
    }

    pub fn icon_source(&self) -> Option<PathBuf> {
        match self.kind() {
            "prog" => self.resolve(),
            "app" => known(&self.key).and_then(|k| k.app_exe()),
            _ => None,
        }
    }

    pub fn installed(&self) -> bool {
        match self.kind() {
            "prog" => self.resolve().is_some(),
            "app" => known(&self.key)
                .map(|k| has_scheme(k.scheme) || k.app_exe().is_some())
                .unwrap_or(false),
            _ => false,
        }
    }

    pub fn action(&self, force_site: bool) -> Option<Action> {
        if !self.path.is_empty() {
            let p = self.resolve()?;
            return Some(Action::Program(p.to_string_lossy().to_string()));
        }
        if !force_site && !self.web && self.kind() == "app" {
            if let Some(k) = known(&self.key) {
                if has_scheme(k.scheme) && !k.launch.is_empty() {
                    return Some(Action::Uri(k.launch.into()));
                }
                if let Some(exe) = k.app_exe() {
                    return Some(Action::Program(exe.to_string_lossy().to_string()));
                }
            }
        }
        if self.url.is_empty() {
            None
        } else {
            Some(Action::Site(self.url.clone()))
        }
    }
}

fn modified(p: &Path) -> SystemTime {
    fs::metadata(p).and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH)
}

fn version_prefix(name: &str) -> Option<&str> {
    let (pre, rest) = match name.find(['-', '_']) {
        Some(i) => name.split_at(i + 1),
        None if name.starts_with(['v', 'V']) => name.split_at(1),
        None => name.split_at(0),
    };
    let ok = rest.len() >= 3
        && rest.chars().any(|c| c.is_ascii_digit())
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && (rest.starts_with(|c: char| c.is_ascii_digit()) || rest.len() >= 8)
        && (!pre.is_empty() || rest.chars().all(|c| c.is_ascii_digit() || c == '.'));
    ok.then_some(pre)
}

pub fn newest_version(path: &Path) -> Option<PathBuf> {
    let file = path.file_name()?;
    let parent = path.parent()?;
    let prefix = version_prefix(parent.file_name()?.to_str()?)?;
    let root = parent.parent()?;
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for e in fs::read_dir(root).ok()?.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if version_prefix(&n) != Some(prefix) {
            continue;
        }
        let cand = e.path().join(file);
        if !cand.is_file() {
            continue;
        }
        let t = modified(&cand);
        if best.as_ref().map(|b| t > b.0).unwrap_or(true) {
            best = Some((t, cand));
        }
    }
    best.map(|b| b.1)
}

fn expand(pattern: &str) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('%') {
            Some(j) => {
                let var = &after[..j];
                out.push_str(&std::env::var(var).unwrap_or_default());
                rest = &after[j + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn find_glob(pattern: &str) -> Option<PathBuf> {
    let full = expand(pattern);
    if full.contains("%") || full.starts_with('\\') {
        return None;
    }
    let mut paths = vec![PathBuf::new()];
    for (i, part) in full.split('\\').enumerate() {
        if part.is_empty() {
            continue;
        }
        let mut next = Vec::new();
        for base in &paths {
            if i == 0 {
                next.push(PathBuf::from(format!("{part}\\")));
            } else if let Some((pre, post)) = part.split_once('*') {
                if let Ok(rd) = fs::read_dir(base) {
                    for e in rd.flatten() {
                        let n = e.file_name().to_string_lossy().to_string();
                        if n.len() >= pre.len() + post.len()
                            && n.to_ascii_lowercase().starts_with(&pre.to_ascii_lowercase())
                            && n.to_ascii_lowercase().ends_with(&post.to_ascii_lowercase())
                        {
                            next.push(e.path());
                        }
                    }
                }
            } else {
                next.push(base.join(part));
            }
        }
        paths = next;
        if paths.is_empty() {
            return None;
        }
    }
    paths.into_iter().filter(|p| p.is_file()).max_by_key(|p| modified(p))
}

fn command_exe(cmd: &str) -> Option<PathBuf> {
    let c = cmd.trim();
    let exe = if let Some(rest) = c.strip_prefix('"') {
        rest.split('"').next()?.to_string()
    } else {
        let lower = c.to_ascii_lowercase();
        let end = lower.find(".exe")? + 4;
        c[..end].to_string()
    };
    let p = PathBuf::from(expand(&exe));
    p.is_file().then_some(p)
}

fn reg_string(root: isize, sub: &str) -> Option<String> {
    let sub = wide(sub);
    let mut len: u32 = 0;
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
    let r = unsafe {
        RegGetValueW(
            root,
            sub.as_ptr(),
            std::ptr::null(),
            flags,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut len,
        )
    };
    if r != 0 || len < 2 {
        return None;
    }
    let mut buf = vec![0u16; (len as usize).div_ceil(2) + 1];
    let r = unsafe {
        RegGetValueW(
            root,
            sub.as_ptr(),
            std::ptr::null(),
            flags,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut c_void,
            &mut len,
        )
    };
    if r != 0 {
        return None;
    }
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

pub fn scheme_exe(scheme: &str) -> Option<PathBuf> {
    if scheme.is_empty() {
        return None;
    }
    reg_string(HKCR, &format!(r"{scheme}\shell\open\command"))
        .and_then(|c| command_exe(&c))
        .or_else(|| {
            reg_string(HKCR, &format!(r"{scheme}\DefaultIcon"))
                .and_then(|c| command_exe(c.split(',').next().unwrap_or("")))
        })
}

const HKCR: isize = 0x8000_0000u32 as i32 as isize;
const KEY_READ: u32 = 0x0002_0019;
const RRF_RT_REG_SZ: u32 = 0x0000_0002;
const RRF_RT_REG_EXPAND_SZ: u32 = 0x0000_0004;
const SHGFI_ICON: u32 = 0x100;
const SHGFI_LARGEICON: u32 = 0x0;
const DIB_RGB_COLORS: u32 = 0;

#[repr(C)]
struct FileInfo {
    icon: isize,
    index: i32,
    attrs: u32,
    name: [u16; 260],
    kind: [u16; 80],
}

#[repr(C)]
struct IconInfo {
    is_icon: i32,
    x: u32,
    y: u32,
    mask: isize,
    color: isize,
}

#[repr(C)]
struct BitmapHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    image: u32,
    xppm: i32,
    yppm: i32,
    used: u32,
    important: u32,
}

#[repr(C)]
struct Bitmap {
    kind: i32,
    width: i32,
    height: i32,
    stride: i32,
    planes: u16,
    bits: u16,
    data: *mut c_void,
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(hkey: isize, sub: *const u16, options: u32, sam: u32, out: *mut isize) -> i32;
    fn RegCloseKey(hkey: isize) -> i32;
    fn RegGetValueW(
        hkey: isize,
        sub: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut c_void,
        len: *mut u32,
    ) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        op: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
    fn SHGetFileInfoW(path: *const u16, attrs: u32, info: *mut FileInfo, size: u32, flags: u32) -> usize;
    fn SHDefExtractIconW(
        file: *const u16,
        index: i32,
        flags: u32,
        large: *mut isize,
        small: *mut isize,
        size: u32,
    ) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn GetIconInfo(icon: isize, info: *mut IconInfo) -> i32;
    fn DestroyIcon(icon: isize) -> i32;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, dc: isize) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetDIBits(
        dc: isize,
        bmp: isize,
        start: u32,
        lines: u32,
        bits: *mut c_void,
        info: *mut BitmapHeader,
        usage: u32,
    ) -> i32;
    fn GetObjectW(obj: isize, size: i32, out: *mut c_void) -> i32;
    fn DeleteObject(obj: isize) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn has_scheme(scheme: &str) -> bool {
    if scheme.is_empty() {
        return false;
    }
    let sub = wide(scheme);
    let mut key = 0isize;
    let ok = unsafe { RegOpenKeyExW(HKCR, sub.as_ptr(), 0, KEY_READ, &mut key) } == 0;
    if ok {
        unsafe { RegCloseKey(key) };
    }
    ok
}

pub fn launch(target: &str) -> bool {
    let file = wide(target);
    let op = wide("open");
    let dir = Path::new(target)
        .parent()
        .filter(|p| p.is_dir())
        .map(|p| wide(&p.to_string_lossy()));
    let dir_ptr = dir.as_ref().map(|d| d.as_ptr()).unwrap_or(std::ptr::null());
    let r = unsafe { ShellExecuteW(0, op.as_ptr(), file.as_ptr(), std::ptr::null(), dir_ptr, 1) };
    r > 32
}

fn pixels(dc: isize, bmp: isize, w: i32, h: i32) -> Option<Vec<u8>> {
    let mut head = BitmapHeader {
        size: std::mem::size_of::<BitmapHeader>() as u32,
        width: w,
        height: -h,
        planes: 1,
        bits: 32,
        compression: 0,
        image: 0,
        xppm: 0,
        yppm: 0,
        used: 0,
        important: 0,
    };
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let n = unsafe {
        GetDIBits(
            dc,
            bmp,
            0,
            h as u32,
            buf.as_mut_ptr() as *mut c_void,
            &mut head,
            DIB_RGB_COLORS,
        )
    };
    (n > 0).then_some(buf)
}

pub fn program_icon(path: &Path) -> Option<Vec<u8>> {
    let p = wide(&path.to_string_lossy());
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut icon: isize = 0;
    if ext == "exe" || ext == "dll" || ext == "ico" {
        let r = unsafe { SHDefExtractIconW(p.as_ptr(), 0, 0, &mut icon, std::ptr::null_mut(), 64) };
        if r != 0 {
            icon = 0;
        }
    }
    if icon == 0 {
        let mut info = FileInfo {
            icon: 0,
            index: 0,
            attrs: 0,
            name: [0; 260],
            kind: [0; 80],
        };
        let r = unsafe {
            SHGetFileInfoW(
                p.as_ptr(),
                0,
                &mut info,
                std::mem::size_of::<FileInfo>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            )
        };
        if r == 0 || info.icon == 0 {
            return None;
        }
        icon = info.icon;
    }
    let mut ii = IconInfo {
        is_icon: 0,
        x: 0,
        y: 0,
        mask: 0,
        color: 0,
    };
    let got = unsafe { GetIconInfo(icon, &mut ii) } != 0;
    let mut out = None;
    if got && ii.color != 0 {
        let mut bm = Bitmap {
            kind: 0,
            width: 0,
            height: 0,
            stride: 0,
            planes: 0,
            bits: 0,
            data: std::ptr::null_mut(),
        };
        let ok = unsafe {
            GetObjectW(
                ii.color,
                std::mem::size_of::<Bitmap>() as i32,
                &mut bm as *mut Bitmap as *mut c_void,
            )
        } != 0;
        let (w, h) = (bm.width, bm.height);
        if ok && w > 0 && h > 0 && w <= 256 && h <= 256 {
            let dc = unsafe { GetDC(0) };
            let color = pixels(dc, ii.color, w, h);
            let mask = if ii.mask != 0 { pixels(dc, ii.mask, w, h) } else { None };
            unsafe { ReleaseDC(0, dc) };
            if let Some(mut c) = color {
                if c.chunks(4).all(|px| px[3] == 0) {
                    for (i, px) in c.chunks_mut(4).enumerate() {
                        let clear = mask.as_ref().map(|m| m[i * 4] != 0).unwrap_or(false);
                        px[3] = if clear { 0 } else { 255 };
                    }
                }
                out = Some(ico(&c, w as u32, h as u32));
            }
        }
    }
    unsafe {
        if ii.color != 0 {
            DeleteObject(ii.color);
        }
        if ii.mask != 0 {
            DeleteObject(ii.mask);
        }
        DestroyIcon(icon);
    }
    out
}

fn ico(bgra: &[u8], w: u32, h: u32) -> Vec<u8> {
    let row_mask = w.div_ceil(32) * 4;
    let pix = w * h * 4;
    let body = 40 + pix + row_mask * h;
    let mut o = Vec::with_capacity(22 + body as usize);
    o.extend_from_slice(&[0, 0, 1, 0, 1, 0]);
    o.push(if w >= 256 { 0 } else { w as u8 });
    o.push(if h >= 256 { 0 } else { h as u8 });
    o.extend_from_slice(&[0, 0]);
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&32u16.to_le_bytes());
    o.extend_from_slice(&body.to_le_bytes());
    o.extend_from_slice(&22u32.to_le_bytes());
    o.extend_from_slice(&40u32.to_le_bytes());
    o.extend_from_slice(&(w as i32).to_le_bytes());
    o.extend_from_slice(&((h * 2) as i32).to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&32u16.to_le_bytes());
    o.extend_from_slice(&0u32.to_le_bytes());
    o.extend_from_slice(&(pix + row_mask * h).to_le_bytes());
    o.extend_from_slice(&[0u8; 16]);
    let stride = (w * 4) as usize;
    for y in (0..h as usize).rev() {
        o.extend_from_slice(&bgra[y * stride..(y + 1) * stride]);
    }
    o.extend(std::iter::repeat(0u8).take((row_mask * h) as usize));
    o
}
