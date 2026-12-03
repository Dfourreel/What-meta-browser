use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};

const WM_TRAYICON: u32 = 0x8000 + 1;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const NIF_MESSAGE: u32 = 0x01;
const NIF_ICON: u32 = 0x02;
const NIF_TIP: u32 = 0x04;
const NIM_ADD: u32 = 0x00;
const NIM_DELETE: u32 = 0x02;
const MF_STRING: u32 = 0x0000;
const MF_SEPARATOR: u32 = 0x0800;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_RETURNCMD: u32 = 0x0100;
const ID_SHOW: usize = 1;
const ID_QUIT: usize = 2;

type SubclassProc = unsafe extern "system" fn(isize, u32, usize, isize, usize, usize) -> isize;

#[repr(C)]
struct NotifyIconDataW {
    cb_size: u32,
    hwnd: isize,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: isize,
    sz_tip: [u16; 128],
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *mut NotifyIconDataW) -> i32;
    fn ExtractIconExW(file: *const u16, index: i32, large: *mut isize, small: *mut isize, count: u32) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn GetCursorPos(pt: *mut [i32; 2]) -> i32;
    fn CreatePopupMenu() -> isize;
    fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    fn DestroyMenu(menu: isize) -> i32;
    fn TrackPopupMenu(
        menu: isize,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: isize,
        rect: *const core::ffi::c_void,
    ) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn PostMessageW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> i32;
}

#[link(name = "comctl32")]
extern "system" {
    fn SetWindowSubclass(hwnd: isize, proc: SubclassProc, id: usize, data: usize) -> i32;
    fn DefSubclassProc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
}

static HWND: AtomicIsize = AtomicIsize::new(0);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static NOTIFY: OnceLock<Mutex<Box<dyn Fn(bool) + Send>>> = OnceLock::new();

fn tip() -> [u16; 128] {
    let mut out = [0u16; 128];
    for (i, c) in "what (en arrière-plan)".encode_utf16().take(127).enumerate() {
        out[i] = c;
    }
    out
}

fn icon_handle() -> isize {
    let Ok(exe) = std::env::current_exe() else {
        return 0;
    };
    let wide: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
    let (mut large, mut small): (isize, isize) = (0, 0);
    unsafe {
        ExtractIconExW(wide.as_ptr(), 0, &mut large, &mut small, 1);
    }
    if small != 0 {
        small
    } else {
        large
    }
}

pub fn install(hwnd: isize, on_action: impl Fn(bool) + Send + 'static) {
    HWND.store(hwnd, Ordering::SeqCst);
    let _ = NOTIFY.set(Mutex::new(Box::new(on_action)));
    let mut data = NotifyIconDataW {
        cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
        hwnd,
        u_id: 1,
        u_flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        u_callback_message: WM_TRAYICON,
        h_icon: icon_handle(),
        sz_tip: tip(),
    };
    unsafe {
        Shell_NotifyIconW(NIM_ADD, &mut data);
        SetWindowSubclass(hwnd, proc, 0x5C, 0);
    }
    ACTIVE.store(true, Ordering::SeqCst);
}

pub fn remove() {
    if !ACTIVE.swap(false, Ordering::SeqCst) {
        return;
    }
    let hwnd = HWND.load(Ordering::SeqCst);
    if hwnd == 0 {
        return;
    }
    let mut data = NotifyIconDataW {
        cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
        hwnd,
        u_id: 1,
        u_flags: 0,
        u_callback_message: 0,
        h_icon: 0,
        sz_tip: [0u16; 128],
    };
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &mut data);
    }
}

fn popup(hwnd: isize) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }
        let show: Vec<u16> = crate::i18n::tr("Afficher what").encode_utf16().chain(Some(0)).collect();
        let quit: Vec<u16> = crate::i18n::tr("Quitter what").encode_utf16().chain(Some(0)).collect();
        AppendMenuW(menu, MF_STRING, ID_SHOW, show.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, ID_QUIT, quit.as_ptr());
        let mut pt = [0i32; 2];
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt[0], pt[1], 0, hwnd, std::ptr::null());
        PostMessageW(hwnd, 0, 0, 0);
        DestroyMenu(menu);
        if let Some(n) = NOTIFY.get() {
            if let Ok(f) = n.lock() {
                if cmd as usize == ID_SHOW {
                    f(true);
                } else if cmd as usize == ID_QUIT {
                    f(false);
                }
            }
        }
    }
}

unsafe extern "system" fn proc(hwnd: isize, msg: u32, wp: usize, lp: isize, _id: usize, _data: usize) -> isize {
    if msg == WM_TRAYICON {
        let click = lp as u32;
        if click == WM_LBUTTONUP {
            if let Some(n) = NOTIFY.get() {
                if let Ok(f) = n.lock() {
                    f(true);
                }
            }
        } else if click == WM_RBUTTONUP {
            popup(hwnd);
        }
        return 0;
    }
    DefSubclassProc(hwnd, msg, wp, lp)
}
