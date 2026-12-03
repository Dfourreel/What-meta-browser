use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::io::FromRawHandle;
use std::path::Path;

const PIPE_ACCESS_INBOUND: u32 = 0x0000_0001;
const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;
const ERROR_PIPE_CONNECTED: i32 = 535;
const ERROR_PIPE_BUSY: i32 = 231;

#[link(name = "kernel32")]
extern "system" {
    fn CreateNamedPipeW(
        name: *const u16,
        open_mode: u32,
        pipe_mode: u32,
        max_instances: u32,
        out_size: u32,
        in_size: u32,
        timeout: u32,
        sa: *const c_void,
    ) -> isize;
    fn ConnectNamedPipe(pipe: isize, overlapped: *mut c_void) -> i32;
    fn WaitNamedPipeW(name: *const u16, timeout: u32) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn CloseHandle(handle: isize) -> i32;
}

pub const FOCUS: &str = "what:focus";

pub fn wait_exit(pid: u32, ms: u32) -> bool {
    unsafe {
        let h = OpenProcess(0x0010_0000, 0, pid);
        if h == 0 {
            return true;
        }
        let r = WaitForSingleObject(h, ms);
        CloseHandle(h);
        r == 0
    }
}

#[link(name = "user32")]
extern "system" {
    fn AllowSetForegroundWindow(pid: u32) -> i32;
}

pub fn pipe_name(root: &Path) -> String {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(root.to_string_lossy().to_lowercase().as_bytes());
    let hex: String = h.iter().take(6).map(|b| format!("{b:02x}")).collect();
    format!(r"\\.\pipe\what-{hex}")
}

pub fn send(name: &str, msg: &str) -> bool {
    let w: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    for _ in 0..4 {
        match OpenOptions::new().write(true).open(name) {
            Ok(mut f) => {
                unsafe { AllowSetForegroundWindow(u32::MAX) };
                let _ = f.write_all(msg.as_bytes());
                return true;
            }
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) => unsafe {
                WaitNamedPipeW(w.as_ptr(), 1500);
            },
            Err(_) => return false,
        }
    }
    false
}

pub fn serve(name: String, deliver: impl Fn(String) -> bool + Send + 'static) {
    std::thread::spawn(move || {
        let w: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let mut first = true;
        loop {
            let mode = PIPE_ACCESS_INBOUND | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
            let h = unsafe { CreateNamedPipeW(w.as_ptr(), mode, 0, 255, 0, 64 * 1024, 0, std::ptr::null()) };
            if h == -1 {
                return;
            }
            first = false;
            let connected = unsafe { ConnectNamedPipe(h, std::ptr::null_mut()) } != 0
                || std::io::Error::last_os_error().raw_os_error() == Some(ERROR_PIPE_CONNECTED);
            let mut f = unsafe { File::from_raw_handle(h as *mut c_void) };
            if connected {
                let mut s = String::new();
                let _ = (&mut f).take(64 * 1024).read_to_string(&mut s);
                if !deliver(s) {
                    return;
                }
            }
        }
    });
}
