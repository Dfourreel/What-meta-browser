use std::ffi::c_void;
use std::path::Path;

const HKCU: isize = 0x8000_0001u32 as i32 as isize;
const KEY_WRITE: u32 = 0x0002_0006;
const REG_SZ: u32 = 1;
const RRF_RT_REG_SZ: u32 = 0x0000_0002;

const APP: &str = "what";
const PROG_URL: &str = "whatURL";
const PROG_HTML: &str = "whatHTML";
const PROG_THEME: &str = "what.theme";
const CLIENT: &str = r"Software\Clients\StartMenuInternet\what";
const FILES: [&str; 7] = [".htm", ".html", ".xhtml", ".shtml", ".svg", ".webp", ".pdf"];

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hkey: isize,
        sub: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        sam: u32,
        sa: *const c_void,
        out: *mut isize,
        disposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(hkey: isize, name: *const u16, reserved: u32, kind: u32, data: *const u8, len: u32) -> i32;
    fn RegCloseKey(hkey: isize) -> i32;
    fn RegDeleteTreeW(hkey: isize, sub: *const u16) -> i32;
    fn RegDeleteKeyValueW(hkey: isize, sub: *const u16, name: *const u16) -> i32;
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

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> isize;
    fn GetProcAddress(module: isize, name: *const u8) -> *const c_void;
}

type AssocQuery = unsafe extern "system" fn(u32, i32, *const u16, *const u16, *mut u16, *mut u32) -> i32;

const ASSOCF_IS_PROTOCOL: u32 = 0x0000_1000;
const ASSOCSTR_PROGID: i32 = 20;

#[link(name = "shell32")]
extern "system" {
    fn SHChangeNotify(event: i32, flags: u32, a: *const c_void, b: *const c_void);
    fn ShellExecuteW(
        hwnd: isize,
        op: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn set(path: &str, name: Option<&str>, value: &str) -> bool {
    let p = wide(path);
    let mut key: isize = 0;
    let mut disp = 0u32;
    let ok = unsafe {
        RegCreateKeyExW(
            HKCU,
            p.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_WRITE,
            std::ptr::null(),
            &mut key,
            &mut disp,
        )
    } == 0;
    if !ok {
        return false;
    }
    let n = name.map(wide);
    let v = wide(value);
    let r = unsafe {
        RegSetValueExW(
            key,
            n.as_ref().map(|n| n.as_ptr()).unwrap_or(std::ptr::null()),
            0,
            REG_SZ,
            v.as_ptr() as *const u8,
            (v.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(key) };
    r == 0
}

fn get(path: &str, name: Option<&str>) -> Option<String> {
    let p = wide(path);
    let n = name.map(wide);
    let mut buf = vec![0u16; 2048];
    let mut len = (buf.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(
            HKCU,
            p.as_ptr(),
            n.as_ref().map(|n| n.as_ptr()).unwrap_or(std::ptr::null()),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut c_void,
            &mut len,
        )
    };
    if r != 0 {
        return None;
    }
    let chars = (len as usize / 2).min(buf.len());
    let s = String::from_utf16_lossy(&buf[..chars]);
    Some(s.trim_end_matches('\0').to_string())
}

fn assoc_progid(scheme: &str) -> Option<String> {
    unsafe {
        let lib = wide("shlwapi.dll");
        let m = LoadLibraryW(lib.as_ptr());
        if m == 0 {
            return None;
        }
        let f = GetProcAddress(m, b"AssocQueryStringW\0".as_ptr());
        if f.is_null() {
            return None;
        }
        let f = std::mem::transmute::<*const c_void, AssocQuery>(f);
        let s = wide(scheme);
        let mut buf = vec![0u16; 512];
        let mut len = buf.len() as u32;
        if f(
            ASSOCF_IS_PROTOCOL,
            ASSOCSTR_PROGID,
            s.as_ptr(),
            std::ptr::null(),
            buf.as_mut_ptr(),
            &mut len,
        ) != 0
        {
            return None;
        }
        let n = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        let id = String::from_utf16_lossy(&buf[..n]);
        (!id.is_empty()).then_some(id)
    }
}

pub fn is_default() -> bool {
    if let Some(id) = assoc_progid("https") {
        return id.eq_ignore_ascii_case(PROG_URL);
    }
    let base = r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https";
    for key in [
        format!(r"{base}\UserChoiceLatest\ProgId"),
        format!(r"{base}\UserChoiceLatest"),
        format!(r"{base}\UserChoice"),
    ] {
        if let Some(id) = get(&key, Some("ProgId")) {
            return id.eq_ignore_ascii_case(PROG_URL);
        }
    }
    false
}

pub fn register(exe: &Path) -> bool {
    let exe = exe.to_string_lossy();
    let icon = format!("\"{exe}\",0");
    let open = format!("\"{exe}\" \"%1\"");
    let mut ok = true;
    for (prog, label) in [(PROG_URL, "Adresse web (what)"), (PROG_HTML, "Page web (what)")] {
        let label = crate::i18n::tr(label);
        let base = format!(r"Software\Classes\{prog}");
        ok &= set(&base, None, &label);
        ok &= set(&base, Some("FriendlyTypeName"), &label);
        if prog == PROG_URL {
            ok &= set(&base, Some("URL Protocol"), "");
        }
        ok &= set(&format!(r"{base}\DefaultIcon"), None, &icon);
        ok &= set(&format!(r"{base}\shell\open\command"), None, &open);
        ok &= set(&format!(r"{base}\Application"), Some("ApplicationName"), APP);
        ok &= set(&format!(r"{base}\Application"), Some("ApplicationIcon"), &icon);
        ok &= set(&format!(r"{base}\Application"), Some("ApplicationCompany"), "d4rp");
    }
    ok &= set(CLIENT, None, APP);
    ok &= set(&format!(r"{CLIENT}\DefaultIcon"), None, &icon);
    ok &= set(&format!(r"{CLIENT}\shell\open\command"), None, &format!("\"{exe}\""));
    let caps = format!(r"{CLIENT}\Capabilities");
    ok &= set(&caps, Some("ApplicationName"), APP);
    ok &= set(
        &caps,
        Some("ApplicationDescription"),
        &crate::i18n::tr("Navigateur sobre et léger, fait par d4rp"),
    );
    ok &= set(&caps, Some("ApplicationIcon"), &icon);
    ok &= set(&format!(r"{caps}\StartMenu"), Some("StartMenuInternet"), APP);
    for scheme in ["http", "https"] {
        ok &= set(&format!(r"{caps}\URLAssociations"), Some(scheme), PROG_URL);
    }
    for ext in FILES {
        ok &= set(&format!(r"{caps}\FileAssociations"), Some(ext), PROG_HTML);
    }
    ok &= set(r"Software\RegisteredApplications", Some(APP), &caps);
    unsafe { SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null()) };
    ok
}

pub fn refresh(exe: &Path) {
    let cmd = get(&format!(r"Software\Classes\{PROG_URL}\shell\open\command"), None);
    if let Some(cmd) = cmd {
        if !cmd
            .to_ascii_lowercase()
            .contains(&exe.to_string_lossy().to_ascii_lowercase())
        {
            register(exe);
        }
    }
}

pub fn themes(exe: &Path) {
    let exe = exe.to_string_lossy();
    let open = format!("\"{exe}\" \"%1\"");
    let base = format!(r"Software\Classes\{PROG_THEME}");
    let same = get(&format!(r"{base}\shell\open\command"), None).as_deref() == Some(open.as_str())
        && get(r"Software\Classes\.what", None).as_deref() == Some(PROG_THEME);
    if same {
        return;
    }
    let label = crate::i18n::tr("Thème what");
    set(&base, None, &label);
    set(&base, Some("FriendlyTypeName"), &label);
    set(&format!(r"{base}\DefaultIcon"), None, &format!("\"{exe}\",0"));
    set(&format!(r"{base}\shell\open\command"), None, &open);
    set(r"Software\Classes\.what", None, PROG_THEME);
    set(
        r"Software\Classes\.what",
        Some("Content Type"),
        "application/x-what-theme",
    );
    set(r"Software\Classes\.what\OpenWithProgids", Some(PROG_THEME), "");
    unsafe { SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null()) };
}

pub fn open_settings() -> bool {
    let open = wide("open");
    for uri in [
        format!("ms-settings:defaultapps?registeredAppUser={APP}"),
        "ms-settings:defaultapps".to_string(),
    ] {
        let u = wide(&uri);
        let r = unsafe { ShellExecuteW(0, open.as_ptr(), u.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
        if r > 32 {
            return true;
        }
    }
    false
}

pub fn unregister() {
    for k in [
        format!(r"Software\Classes\{PROG_URL}"),
        format!(r"Software\Classes\{PROG_HTML}"),
        format!(r"Software\Classes\{PROG_THEME}"),
        CLIENT.to_string(),
    ] {
        let w = wide(&k);
        unsafe { RegDeleteTreeW(HKCU, w.as_ptr()) };
    }
    if get(r"Software\Classes\.what", None).as_deref() == Some(PROG_THEME) {
        let w = wide(r"Software\Classes\.what");
        unsafe { RegDeleteTreeW(HKCU, w.as_ptr()) };
    }
    let (k, n) = (wide(r"Software\RegisteredApplications"), wide(APP));
    unsafe {
        RegDeleteKeyValueW(HKCU, k.as_ptr(), n.as_ptr());
        SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null());
    }
}
