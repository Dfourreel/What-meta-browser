use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};

const WM_SYSCOMMAND: u32 = 0x0112;
const ID: usize = 0x5A10;
const MF_STRING: u32 = 0x0000;
const MF_BYCOMMAND: u32 = 0x0000;
const MF_SEPARATOR: u32 = 0x0800;
const MF_CHECKED: u32 = 0x0008;
const MF_UNCHECKED: u32 = 0x0000;
const WDA_NONE: u32 = 0x00;
const WDA_MONITOR: u32 = 0x01;
const WDA_EXCLUDEFROMCAPTURE: u32 = 0x11;

type SubclassProc = unsafe extern "system" fn(isize, u32, usize, isize, usize, usize) -> isize;

#[link(name = "user32")]
extern "system" {
    fn GetSystemMenu(hwnd: isize, revert: i32) -> isize;
    fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    fn ModifyMenuW(menu: isize, pos: u32, flags: u32, id: usize, text: *const u16) -> i32;
    fn CheckMenuItem(menu: isize, id: u32, check: u32) -> u32;
    fn SetWindowDisplayAffinity(hwnd: isize, affinity: u32) -> i32;
    fn EnableMenuItem(menu: isize, id: u32, flags: u32) -> i32;
    fn TrackPopupMenu(menu: isize, flags: u32, x: i32, y: i32, reserved: i32, hwnd: isize, rect: *const core::ffi::c_void) -> i32;
    fn GetCursorPos(pt: *mut [i32; 2]) -> i32;
    fn PostMessageW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> i32;
    fn IsZoomed(hwnd: isize) -> i32;
}

const MF_GRAYED: u32 = 0x0001;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_RETURNCMD: u32 = 0x0100;
const SC_SIZE: u32 = 0xF000;
const SC_MOVE: u32 = 0xF010;
const SC_MINIMIZE: u32 = 0xF020;
const SC_MAXIMIZE: u32 = 0xF030;
const SC_RESTORE: u32 = 0xF120;
const SC_CLOSE: u32 = 0xF060;

pub fn menu() {
    let hwnd = HWND.load(Ordering::SeqCst);
    if hwnd == 0 {
        return;
    }
    unsafe {
        let menu = GetSystemMenu(hwnd, 0);
        if menu == 0 {
            return;
        }
        let max = IsZoomed(hwnd) != 0;
        for (id, on) in [
            (SC_RESTORE, max),
            (SC_MOVE, !max),
            (SC_SIZE, !max),
            (SC_MINIMIZE, true),
            (SC_MAXIMIZE, !max),
            (SC_CLOSE, true),
        ] {
            EnableMenuItem(menu, id, MF_BYCOMMAND | if on { 0 } else { MF_GRAYED });
        }
        let mut pt = [0i32; 2];
        GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt[0], pt[1], 0, hwnd, std::ptr::null());
        if cmd != 0 {
            PostMessageW(hwnd, WM_SYSCOMMAND, cmd as usize, 0);
        }
    }
}

#[link(name = "comctl32")]
extern "system" {
    fn SetWindowSubclass(hwnd: isize, proc: SubclassProc, id: usize, data: usize) -> i32;
    fn DefSubclassProc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
}

static ON: AtomicBool = AtomicBool::new(false);
static HWND: AtomicIsize = AtomicIsize::new(0);
static NOTIFY: OnceLock<Mutex<Box<dyn Fn(bool) + Send>>> = OnceLock::new();
static EXTRA: Mutex<Vec<isize>> = Mutex::new(Vec::new());

fn affinity(hwnd: isize, on: bool) -> bool {
    unsafe {
        if on {
            SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) != 0
                || SetWindowDisplayAffinity(hwnd, WDA_MONITOR) != 0
        } else {
            SetWindowDisplayAffinity(hwnd, WDA_NONE) != 0
        }
    }
}

pub fn add(hwnd: isize) {
    if let Ok(mut v) = EXTRA.lock() {
        if !v.contains(&hwnd) {
            v.push(hwnd);
        }
    }
    if ON.load(Ordering::SeqCst) {
        affinity(hwnd, true);
    }
}

pub fn remove(hwnd: isize) {
    if let Ok(mut v) = EXTRA.lock() {
        v.retain(|h| *h != hwnd);
    }
}

pub fn install(hwnd: isize, on: bool, notify: impl Fn(bool) + Send + 'static) {
    HWND.store(hwnd, Ordering::SeqCst);
    let _ = NOTIFY.set(Mutex::new(Box::new(notify)));
    unsafe {
        let menu = GetSystemMenu(hwnd, 0);
        if menu != 0 {
            let text = label();
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            AppendMenuW(menu, MF_STRING, ID, text.as_ptr());
        }
        SetWindowSubclass(hwnd, proc, 0x5A, 0);
    }
    set(on);
}

fn label() -> Vec<u16> {
    crate::i18n::tr("Stream-proof (invisible en partage d'écran)")
        .encode_utf16()
        .chain(Some(0))
        .collect()
}

pub fn relabel() {
    let hwnd = HWND.load(Ordering::SeqCst);
    if hwnd == 0 {
        return;
    }
    unsafe {
        let menu = GetSystemMenu(hwnd, 0);
        if menu != 0 {
            let text = label();
            let check = if ON.load(Ordering::SeqCst) {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
            ModifyMenuW(menu, ID as u32, MF_BYCOMMAND | MF_STRING | check, ID, text.as_ptr());
        }
    }
}

pub fn set(on: bool) -> bool {
    let hwnd = HWND.load(Ordering::SeqCst);
    if hwnd == 0 {
        return false;
    }
    let ok = affinity(hwnd, on);
    let now = if ok { on } else { ON.load(Ordering::SeqCst) && on };
    ON.store(now, Ordering::SeqCst);
    if let Ok(v) = EXTRA.lock() {
        for h in v.iter() {
            affinity(*h, now);
        }
    }
    unsafe {
        let menu = GetSystemMenu(hwnd, 0);
        if menu != 0 {
            CheckMenuItem(menu, ID as u32, if now { MF_CHECKED } else { MF_UNCHECKED });
        }
    }
    ok
}

unsafe extern "system" fn proc(hwnd: isize, msg: u32, wp: usize, lp: isize, _id: usize, _data: usize) -> isize {
    if msg == WM_SYSCOMMAND && (wp & 0xFFF0) == ID {
        let on = !ON.load(Ordering::SeqCst);
        let ok = set(on);
        if let Some(n) = NOTIFY.get() {
            if let Ok(f) = n.lock() {
                f(ok && on);
            }
        }
        return 0;
    }
    DefSubclassProc(hwnd, msg, wp, lp)
}
