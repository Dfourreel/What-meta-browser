use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::Duration;

type Hr = i32;
type Ptr = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid(u32, u16, u16, [u8; 8]);

#[repr(C)]
struct PropKey {
    fmtid: Guid,
    pid: u32,
}

#[repr(C)]
struct PropVariant {
    vt: u16,
    r1: u16,
    r2: u16,
    r3: u16,
    data: [u64; 2],
}

#[repr(C)]
struct ProcessEntry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    prio: i32,
    flags: u32,
    exe: [u16; 260],
}

const CLSID_ENUMERATOR: Guid = Guid(
    0xbcde0395,
    0xe52f,
    0x467c,
    [0x8e, 0x3d, 0xc4, 0x57, 0x92, 0x91, 0x69, 0x2e],
);
const IID_ENUMERATOR: Guid = Guid(
    0xa95664d2,
    0x9614,
    0x4f35,
    [0xa7, 0x46, 0xde, 0x8d, 0xb6, 0x36, 0x17, 0xe6],
);
const IID_MANAGER2: Guid = Guid(
    0x77aa99a0,
    0x1bd6,
    0x484f,
    [0x8b, 0xc7, 0x2c, 0x65, 0x4c, 0x9a, 0x9b, 0x6f],
);
const IID_CONTROL2: Guid = Guid(
    0xbfb7ff88,
    0x7239,
    0x4fc9,
    [0x8f, 0xa2, 0x07, 0xc9, 0x50, 0xbe, 0x9c, 0x6d],
);
const IID_VOLUME: Guid = Guid(
    0x87ce5498,
    0x68d6,
    0x44e5,
    [0x92, 0x15, 0x6d, 0xa4, 0x7e, 0xf8, 0x83, 0xd8],
);
const IID_POLICY: Guid = Guid(
    0xab3d4648,
    0xe242,
    0x459f,
    [0xb0, 0x2f, 0x54, 0x1c, 0x70, 0x30, 0x63, 0x24],
);
const IID_POLICY_OLD: Guid = Guid(
    0x2a59116d,
    0x6c4f,
    0x45e0,
    [0xa7, 0x4f, 0x70, 0x7e, 0x3f, 0xef, 0x92, 0x58],
);
const CLSID_POLICY_CLIENT: Guid = Guid(
    0x870af99c,
    0x171d,
    0x4f9e,
    [0xaf, 0x0d, 0xe6, 0x3d, 0xf4, 0x0c, 0x2b, 0xc9],
);
const IID_POLICY_CONFIG: Guid = Guid(
    0xf8679f50,
    0x850a,
    0x41cf,
    [0x9c, 0x72, 0x43, 0x0f, 0x29, 0x02, 0x90, 0xc8],
);
const GROUP: Guid = Guid(
    0x77686174,
    0x2d61,
    0x7564,
    [0x69, 0x6f, 0x2d, 0x64, 0x34, 0x72, 0x70, 0x21],
);
const PKEY_NAME: PropKey = PropKey {
    fmtid: Guid(
        0xa45c254e,
        0xdf1c,
        0x4efd,
        [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0],
    ),
    pid: 14,
};
const CLSCTX_ALL: u32 = 0x17;
const RENDER: i32 = 0;
const CONSOLE: i32 = 0;
const MULTIMEDIA: i32 = 1;
const COMMUNICATIONS: i32 = 2;
const ACTIVE: u32 = 1;
const PLAYING: i32 = 1;
const STGM_READ: u32 = 0;
const VT_LPWSTR: u16 = 31;
const ENDPOINT_TAIL: &str = "{e6327cad-dcec-4949-ae8a-991e976a79d2}";

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: Ptr, flags: u32) -> Hr;
    fn CoUninitialize();
    fn CoCreateInstance(clsid: *const Guid, outer: Ptr, ctx: u32, iid: *const Guid, out: *mut Ptr) -> Hr;
    fn CoTaskMemFree(p: Ptr);
    fn PropVariantClear(p: *mut PropVariant) -> Hr;
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
    fn Process32FirstW(snap: isize, entry: *mut ProcessEntry) -> i32;
    fn Process32NextW(snap: isize, entry: *mut ProcessEntry) -> i32;
    fn CloseHandle(h: isize) -> i32;
    fn GetCurrentProcessId() -> u32;
    fn LoadLibraryW(name: *const u16) -> isize;
    fn GetProcAddress(module: isize, name: *const u8) -> *const c_void;
}

type GetFactory = unsafe extern "system" fn(Ptr, *const Guid, *mut Ptr) -> Hr;
type CreateString = unsafe extern "system" fn(*const u16, u32, *mut Ptr) -> Hr;
type DeleteString = unsafe extern "system" fn(Ptr) -> Hr;
type RawBuffer = unsafe extern "system" fn(Ptr, *mut u32) -> *const u16;

#[derive(Clone, PartialEq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

pub enum Msg {
    Config { device: String, volume: u32, mute: bool },
    Reset,
}

struct Com(Ptr);

impl Drop for Com {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let f: unsafe extern "system" fn(Ptr) -> u32 = std::mem::transmute(slot(self.0, 2));
                f(self.0);
            }
        }
    }
}

unsafe fn slot(obj: Ptr, i: usize) -> *const c_void {
    let vt = *(obj as *const *const *const c_void);
    *vt.add(i)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn bare(full: &str) -> String {
    match full.to_ascii_lowercase().find("mmdevapi#") {
        Some(i) => full[i + 9..].split('#').next().unwrap_or("").to_string(),
        None => full.to_string(),
    }
}

unsafe fn take(p: *mut u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1;
    }
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
    CoTaskMemFree(p as Ptr);
    s
}

unsafe fn query(obj: &Com, iid: &Guid) -> Option<Com> {
    let f: unsafe extern "system" fn(Ptr, *const Guid, *mut Ptr) -> Hr = std::mem::transmute(slot(obj.0, 0));
    let mut out: Ptr = std::ptr::null_mut();
    (f(obj.0, iid, &mut out) >= 0 && !out.is_null()).then_some(Com(out))
}

unsafe fn get_obj(obj: &Com, i: usize) -> Option<Com> {
    let f: unsafe extern "system" fn(Ptr, *mut Ptr) -> Hr = std::mem::transmute(slot(obj.0, i));
    let mut out: Ptr = std::ptr::null_mut();
    (f(obj.0, &mut out) >= 0 && !out.is_null()).then_some(Com(out))
}

unsafe fn get_u32(obj: &Com, i: usize) -> Option<u32> {
    let f: unsafe extern "system" fn(Ptr, *mut u32) -> Hr = std::mem::transmute(slot(obj.0, i));
    let mut out = 0u32;
    (f(obj.0, &mut out) >= 0).then_some(out)
}

unsafe fn get_str(obj: &Com, i: usize) -> String {
    let f: unsafe extern "system" fn(Ptr, *mut *mut u16) -> Hr = std::mem::transmute(slot(obj.0, i));
    let mut out: *mut u16 = std::ptr::null_mut();
    if f(obj.0, &mut out) < 0 {
        return String::new();
    }
    take(out)
}

unsafe fn item(obj: &Com, i: usize, index: u32) -> Option<Com> {
    let f: unsafe extern "system" fn(Ptr, u32, *mut Ptr) -> Hr = std::mem::transmute(slot(obj.0, i));
    let mut out: Ptr = std::ptr::null_mut();
    (f(obj.0, index, &mut out) >= 0 && !out.is_null()).then_some(Com(out))
}

unsafe fn friendly(dev: &Com) -> String {
    let open: unsafe extern "system" fn(Ptr, u32, *mut Ptr) -> Hr = std::mem::transmute(slot(dev.0, 4));
    let mut store: Ptr = std::ptr::null_mut();
    if open(dev.0, STGM_READ, &mut store) < 0 || store.is_null() {
        return String::new();
    }
    let store = Com(store);
    let get: unsafe extern "system" fn(Ptr, *const PropKey, *mut PropVariant) -> Hr =
        std::mem::transmute(slot(store.0, 5));
    let mut pv = PropVariant {
        vt: 0,
        r1: 0,
        r2: 0,
        r3: 0,
        data: [0; 2],
    };
    let mut name = String::new();
    if get(store.0, &PKEY_NAME, &mut pv) >= 0 && pv.vt == VT_LPWSTR && pv.data[0] != 0 {
        let p = pv.data[0] as usize as *const u16;
        let mut k = 0;
        while *p.add(k) != 0 {
            k += 1;
        }
        name = String::from_utf16_lossy(std::slice::from_raw_parts(p, k));
    }
    PropVariantClear(&mut pv);
    name
}

unsafe fn devices(en: &Com) -> Vec<(Device, Com)> {
    let mut out = Vec::new();
    let f: unsafe extern "system" fn(Ptr, i32, u32, *mut Ptr) -> Hr = std::mem::transmute(slot(en.0, 3));
    let mut coll: Ptr = std::ptr::null_mut();
    if f(en.0, RENDER, ACTIVE, &mut coll) < 0 || coll.is_null() {
        return out;
    }
    let coll = Com(coll);
    let n = get_u32(&coll, 3).unwrap_or(0);
    for i in 0..n {
        let Some(dev) = item(&coll, 4, i) else {
            continue;
        };
        let id = get_str(&dev, 5);
        if id.is_empty() {
            continue;
        }
        let name = friendly(&dev);
        out.push((Device { id, name }, dev));
    }
    out
}

unsafe fn default_role(en: &Com, role: i32) -> String {
    let f: unsafe extern "system" fn(Ptr, i32, i32, *mut Ptr) -> Hr = std::mem::transmute(slot(en.0, 4));
    let mut dev: Ptr = std::ptr::null_mut();
    if f(en.0, RENDER, role, &mut dev) < 0 || dev.is_null() {
        return String::new();
    }
    let dev = Com(dev);
    get_str(&dev, 5)
}

fn ours() -> HashSet<u32> {
    let me = unsafe { GetCurrentProcessId() };
    let mut parent: HashMap<u32, u32> = HashMap::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap != -1 && snap != 0 {
            let mut e = ProcessEntry {
                size: std::mem::size_of::<ProcessEntry>() as u32,
                usage: 0,
                pid: 0,
                heap: 0,
                module: 0,
                threads: 0,
                parent: 0,
                prio: 0,
                flags: 0,
                exe: [0; 260],
            };
            if Process32FirstW(snap, &mut e) != 0 {
                loop {
                    parent.insert(e.pid, e.parent);
                    if Process32NextW(snap, &mut e) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
    }
    let mut set = HashSet::new();
    set.insert(me);
    for _ in 0..4 {
        let more: Vec<u32> = parent
            .iter()
            .filter(|(pid, par)| set.contains(*par) && !set.contains(*pid) && **pid != 0)
            .map(|(pid, _)| *pid)
            .collect();
        if more.is_empty() {
            break;
        }
        set.extend(more);
    }
    set
}

struct WinRt {
    factory: GetFactory,
    create: CreateString,
    delete: DeleteString,
    raw: RawBuffer,
}

unsafe fn winrt() -> Option<WinRt> {
    let name = wide("combase.dll");
    let m = LoadLibraryW(name.as_ptr());
    if m == 0 {
        return None;
    }
    let a = GetProcAddress(m, b"RoGetActivationFactory\0".as_ptr());
    let b = GetProcAddress(m, b"WindowsCreateString\0".as_ptr());
    let c = GetProcAddress(m, b"WindowsDeleteString\0".as_ptr());
    let d = GetProcAddress(m, b"WindowsGetStringRawBuffer\0".as_ptr());
    if a.is_null() || b.is_null() || c.is_null() || d.is_null() {
        return None;
    }
    Some(WinRt {
        factory: std::mem::transmute::<*const c_void, GetFactory>(a),
        create: std::mem::transmute::<*const c_void, CreateString>(b),
        delete: std::mem::transmute::<*const c_void, DeleteString>(c),
        raw: std::mem::transmute::<*const c_void, RawBuffer>(d),
    })
}

struct AppRoute {
    rt: WinRt,
    obj: Com,
}

impl AppRoute {
    unsafe fn new() -> Option<AppRoute> {
        let rt = winrt()?;
        let name = wide("Windows.Media.Internal.AudioPolicyConfig");
        let mut hs: Ptr = std::ptr::null_mut();
        if (rt.create)(name.as_ptr(), (name.len() - 1) as u32, &mut hs) < 0 {
            return None;
        }
        let mut f: Ptr = std::ptr::null_mut();
        let mut hr = (rt.factory)(hs, &IID_POLICY, &mut f);
        if hr < 0 || f.is_null() {
            f = std::ptr::null_mut();
            hr = (rt.factory)(hs, &IID_POLICY_OLD, &mut f);
        }
        (rt.delete)(hs);
        (hr >= 0 && !f.is_null()).then(|| AppRoute { rt, obj: Com(f) })
    }

    unsafe fn get(&self, pid: u32) -> Option<String> {
        let f: unsafe extern "system" fn(Ptr, u32, i32, i32, *mut Ptr) -> Hr =
            std::mem::transmute(slot(self.obj.0, 26));
        let mut hs: Ptr = std::ptr::null_mut();
        if f(self.obj.0, pid, RENDER, CONSOLE, &mut hs) < 0 {
            return None;
        }
        if hs.is_null() {
            return Some(String::new());
        }
        let mut n = 0u32;
        let p = (self.rt.raw)(hs, &mut n);
        let s = if p.is_null() {
            String::new()
        } else {
            String::from_utf16_lossy(std::slice::from_raw_parts(p, n as usize))
        };
        (self.rt.delete)(hs);
        Some(bare(&s))
    }

    unsafe fn set(&self, pid: u32, device: &str) -> bool {
        let mut hs: Ptr = std::ptr::null_mut();
        if !device.is_empty() {
            let full = format!(r"\\?\SWD#MMDEVAPI#{device}#{ENDPOINT_TAIL}");
            let w = wide(&full);
            if (self.rt.create)(w.as_ptr(), (w.len() - 1) as u32, &mut hs) < 0 {
                return false;
            }
        }
        let f: unsafe extern "system" fn(Ptr, u32, i32, i32, Ptr) -> Hr = std::mem::transmute(slot(self.obj.0, 25));
        let a = f(self.obj.0, pid, RENDER, CONSOLE, hs);
        let b = f(self.obj.0, pid, RENDER, MULTIMEDIA, hs);
        if !hs.is_null() {
            (self.rt.delete)(hs);
        }
        a >= 0 && b >= 0
    }
}

unsafe fn policy_config() -> Option<Com> {
    let mut out: Ptr = std::ptr::null_mut();
    let hr = CoCreateInstance(
        &CLSID_POLICY_CLIENT,
        std::ptr::null_mut(),
        CLSCTX_ALL,
        &IID_POLICY_CONFIG,
        &mut out,
    );
    (hr >= 0 && !out.is_null()).then_some(Com(out))
}

unsafe fn set_default(cfg: &Com, id: &str, role: i32) -> bool {
    let f: unsafe extern "system" fn(Ptr, *const u16, i32) -> Hr = std::mem::transmute(slot(cfg.0, 13));
    let w = wide(id);
    f(cfg.0, w.as_ptr(), role) >= 0
}

unsafe fn wake(en: &Com, cfg: &Com, devs: &[Device], target: &str, hard: bool) {
    let orig = default_role(en, COMMUNICATIONS);
    if orig.is_empty() {
        return;
    }
    if !hard {
        set_default(cfg, &orig, COMMUNICATIONS);
        return;
    }
    let other = if !same(target, &orig) && devs.iter().any(|d| same(&d.id, target)) {
        target.to_string()
    } else {
        match devs.iter().find(|d| !same(&d.id, &orig)) {
            Some(d) => d.id.clone(),
            None => return,
        }
    };
    if !set_default(cfg, &other, COMMUNICATIONS) {
        return;
    }
    std::thread::sleep(Duration::from_millis(120));
    for _ in 0..5 {
        set_default(cfg, &orig, COMMUNICATIONS);
        if same(&default_role(en, COMMUNICATIONS), &orig) {
            break;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
}

struct Session {
    pid: u32,
    device: String,
    playing: bool,
}

struct State {
    device: String,
    volume: u32,
    mute: bool,
    named: HashSet<String>,
    foreign: HashSet<String>,
    leveled: HashSet<String>,
    applied: HashMap<u32, String>,
    wrong: HashMap<u32, u32>,
    tries: HashMap<u32, u32>,
    list: Vec<Device>,
    default: String,
}

unsafe fn scan(en: &Com, st: &mut State, icon: &[u16], label: &[u16]) -> (Vec<Session>, Vec<Device>) {
    let devs = devices(en);
    let mut out = Vec::new();
    let mut mine: Option<HashSet<u32>> = None;
    for (d, dev) in &devs {
        let act: unsafe extern "system" fn(Ptr, *const Guid, u32, Ptr, *mut Ptr) -> Hr =
            std::mem::transmute(slot(dev.0, 3));
        let mut mgr: Ptr = std::ptr::null_mut();
        if act(dev.0, &IID_MANAGER2, CLSCTX_ALL, std::ptr::null_mut(), &mut mgr) < 0 || mgr.is_null() {
            continue;
        }
        let mgr = Com(mgr);
        let Some(list) = get_obj(&mgr, 5) else {
            continue;
        };
        let count: unsafe extern "system" fn(Ptr, *mut i32) -> Hr = std::mem::transmute(slot(list.0, 3));
        let mut n = 0i32;
        if count(list.0, &mut n) < 0 {
            continue;
        }
        for i in 0..n.max(0) {
            let Some(ctl) = item(&list, 4, i as u32) else {
                continue;
            };
            let Some(ctl2) = query(&ctl, &IID_CONTROL2) else {
                continue;
            };
            let sid = get_str(&ctl2, 13);
            if sid.is_empty() || st.foreign.contains(&sid) {
                continue;
            }
            let pid = get_u32(&ctl2, 14).unwrap_or(0);
            if !st.named.contains(&sid) {
                let set = mine.get_or_insert_with(ours);
                if pid == 0 || !set.contains(&pid) {
                    if st.foreign.len() > 4000 {
                        st.foreign.clear();
                    }
                    st.foreign.insert(sid);
                    continue;
                }
                let set_name: unsafe extern "system" fn(Ptr, *const u16, *const Guid) -> Hr =
                    std::mem::transmute(slot(ctl.0, 5));
                let set_icon: unsafe extern "system" fn(Ptr, *const u16, *const Guid) -> Hr =
                    std::mem::transmute(slot(ctl.0, 7));
                let set_group: unsafe extern "system" fn(Ptr, *const Guid, *const Guid) -> Hr =
                    std::mem::transmute(slot(ctl.0, 9));
                set_name(ctl.0, label.as_ptr(), std::ptr::null());
                if icon.len() > 1 {
                    set_icon(ctl.0, icon.as_ptr(), std::ptr::null());
                }
                set_group(ctl.0, &GROUP, std::ptr::null());
                st.named.insert(sid.clone());
            }
            if !st.leveled.contains(&sid) {
                if let Some(vol) = query(&ctl, &IID_VOLUME) {
                    let set_vol: unsafe extern "system" fn(Ptr, f32, *const Guid) -> Hr =
                        std::mem::transmute(slot(vol.0, 3));
                    let set_mute: unsafe extern "system" fn(Ptr, i32, *const Guid) -> Hr =
                        std::mem::transmute(slot(vol.0, 5));
                    set_vol(vol.0, st.volume.min(100) as f32 / 100.0, std::ptr::null());
                    set_mute(vol.0, i32::from(st.mute), std::ptr::null());
                }
                st.leveled.insert(sid.clone());
            }
            let state: unsafe extern "system" fn(Ptr, *mut i32) -> Hr = std::mem::transmute(slot(ctl.0, 3));
            let mut s = 0i32;
            let playing = state(ctl.0, &mut s) >= 0 && s == PLAYING;
            out.push(Session {
                pid,
                device: d.id.clone(),
                playing,
            });
        }
    }
    (out, devs.into_iter().map(|(d, _)| d).collect())
}

unsafe fn route(
    en: &Com,
    app: &AppRoute,
    cfg: Option<&Com>,
    st: &mut State,
    list: &[Session],
    devs: &[Device],
    adopt: &dyn Fn(String),
) {
    let pids: HashSet<u32> = list.iter().map(|s| s.pid).filter(|p| *p != 0).collect();
    st.applied.retain(|p, _| pids.contains(p));
    st.wrong.retain(|p, _| pids.contains(p));
    st.tries.retain(|p, _| pids.contains(p));
    for &pid in &pids {
        if let (Some(mine), Some(now)) = (st.applied.get(&pid), app.get(pid)) {
            if !same(mine, &now) {
                st.device = now.clone();
                st.applied.clear();
                st.tries.clear();
                adopt(now);
                break;
            }
        }
    }
    for &pid in &pids {
        if !st.applied.get(&pid).map(|a| same(a, &st.device)).unwrap_or(false) {
            app.set(pid, &st.device);
            let now = app.get(pid).unwrap_or_else(|| st.device.clone());
            st.applied.insert(pid, now);
            st.wrong.insert(pid, 1);
        }
    }
    let target = if st.device.is_empty() {
        default_role(en, CONSOLE)
    } else {
        st.device.clone()
    };
    if target.is_empty() || !devs.iter().any(|d| same(&d.id, &target)) {
        return;
    }
    let mut kick: Option<bool> = None;
    for &pid in &pids {
        let off = list
            .iter()
            .any(|s| s.pid == pid && s.playing && !same(&s.device, &target));
        let on = list
            .iter()
            .any(|s| s.pid == pid && s.playing && same(&s.device, &target));
        if !off || on {
            st.wrong.remove(&pid);
            continue;
        }
        let n = st.wrong.entry(pid).or_insert(0);
        *n += 1;
        let tries = st.tries.entry(pid).or_insert(0);
        if *n >= 2 && *tries < 3 {
            *n = 0;
            *tries += 1;
            app.set(pid, &st.device);
            let hard = *tries > 1;
            kick = Some(kick.unwrap_or(false) || hard);
        }
    }
    if let (Some(hard), Some(cfg)) = (kick, cfg) {
        wake(en, cfg, devs, &target, hard);
    }
}

pub fn start(
    device: String,
    volume: u32,
    mute: bool,
    notify: impl Fn(Vec<Device>, String) + Send + 'static,
    adopt: impl Fn(String) + Send + 'static,
) -> Sender<Msg> {
    let (tx, rx) = channel::<Msg>();
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(std::ptr::null_mut(), 0) < 0 {
            return;
        }
        let mut en: Ptr = std::ptr::null_mut();
        if CoCreateInstance(
            &CLSID_ENUMERATOR,
            std::ptr::null_mut(),
            CLSCTX_ALL,
            &IID_ENUMERATOR,
            &mut en,
        ) < 0
            || en.is_null()
        {
            CoUninitialize();
            return;
        }
        let en = Com(en);
        let app = AppRoute::new();
        let cfg = policy_config();
        let icon = std::env::current_exe()
            .map(|p| wide(&format!("{},0", p.to_string_lossy())))
            .unwrap_or_default();
        let label = wide("what");
        let mut st = State {
            device,
            volume,
            mute,
            named: HashSet::new(),
            foreign: HashSet::new(),
            leveled: HashSet::new(),
            applied: HashMap::new(),
            wrong: HashMap::new(),
            tries: HashMap::new(),
            list: Vec::new(),
            default: String::new(),
        };
        loop {
            let (list, devs) = scan(&en, &mut st, &icon, &label);
            let def = default_role(&en, CONSOLE);
            if devs != st.list || !same(&def, &st.default) {
                st.list = devs.clone();
                st.default = def.clone();
                notify(devs.clone(), def);
            }
            if let Some(app) = app.as_ref() {
                route(&en, app, cfg.as_ref(), &mut st, &list, &devs, &adopt);
            }
            match rx.recv_timeout(Duration::from_millis(800)) {
                Ok(Msg::Config { device, volume, mute }) => {
                    if volume != st.volume || mute != st.mute {
                        st.leveled.clear();
                    }
                    if !same(&device, &st.device) {
                        st.tries.clear();
                    }
                    st.device = device;
                    st.volume = volume;
                    st.mute = mute;
                }
                Ok(Msg::Reset) | Err(RecvTimeoutError::Disconnected) => {
                    if let Some(app) = app.as_ref() {
                        for (pid, dev) in st.applied.iter() {
                            if !dev.is_empty() {
                                app.set(*pid, "");
                            }
                        }
                    }
                    break;
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
        drop(cfg);
        drop(app);
        drop(en);
        CoUninitialize();
    });
    tx
}

const IID_AUDIO_CLIENT: Guid = Guid(
    0x1cb9ad4c,
    0xdbfa,
    0x4c32,
    [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2],
);
const IID_CAPTURE: Guid = Guid(
    0xc8adbd64,
    0xe71e,
    0x48a0,
    [0xa4, 0xde, 0x18, 0x5c, 0x39, 0x5c, 0xd3, 0x17],
);
const LOOPBACK: u32 = 0x0002_0000;
const BUFFER_SILENT: u32 = 0x2;

#[derive(Clone, Copy, PartialEq)]
enum Sample {
    F32,
    I16,
    I32,
}

struct Loop {
    client: Com,
    capture: Com,
    channels: usize,
    rate: u32,
    kind: Sample,
    dev: String,
}

impl Drop for Loop {
    fn drop(&mut self) {
        unsafe {
            let stop: unsafe extern "system" fn(Ptr) -> Hr = std::mem::transmute(slot(self.client.0, 11));
            stop(self.client.0);
        }
    }
}

unsafe fn open_loop(en: &Com) -> Option<Loop> {
    let f: unsafe extern "system" fn(Ptr, i32, i32, *mut Ptr) -> Hr = std::mem::transmute(slot(en.0, 4));
    let mut dev: Ptr = std::ptr::null_mut();
    if f(en.0, RENDER, MULTIMEDIA, &mut dev) < 0 || dev.is_null() {
        return None;
    }
    let dev = Com(dev);
    let id = get_str(&dev, 5);
    let activate: unsafe extern "system" fn(Ptr, *const Guid, u32, Ptr, *mut Ptr) -> Hr =
        std::mem::transmute(slot(dev.0, 3));
    let mut cl: Ptr = std::ptr::null_mut();
    if activate(dev.0, &IID_AUDIO_CLIENT, CLSCTX_ALL, std::ptr::null_mut(), &mut cl) < 0 || cl.is_null() {
        return None;
    }
    let client = Com(cl);
    let mix: unsafe extern "system" fn(Ptr, *mut *mut u8) -> Hr = std::mem::transmute(slot(client.0, 8));
    let mut wf: *mut u8 = std::ptr::null_mut();
    if mix(client.0, &mut wf) < 0 || wf.is_null() {
        return None;
    }
    let tag = std::ptr::read_unaligned(wf as *const u16);
    let channels = std::ptr::read_unaligned(wf.add(2) as *const u16) as usize;
    let rate = std::ptr::read_unaligned(wf.add(4) as *const u32);
    let bits = std::ptr::read_unaligned(wf.add(14) as *const u16);
    let extra = std::ptr::read_unaligned(wf.add(16) as *const u16);
    let sub = if tag == 0xfffe && extra >= 22 {
        std::ptr::read_unaligned(wf.add(24) as *const u32)
    } else {
        tag as u32
    };
    let kind = match (sub, bits) {
        (3, 32) => Some(Sample::F32),
        (1, 16) => Some(Sample::I16),
        (1, 32) => Some(Sample::I32),
        _ => None,
    };
    let init: unsafe extern "system" fn(Ptr, i32, u32, i64, i64, *const u8, *const Guid) -> Hr =
        std::mem::transmute(slot(client.0, 3));
    let hr = init(client.0, 0, LOOPBACK, 2_000_000, 0, wf, std::ptr::null());
    CoTaskMemFree(wf as Ptr);
    let kind = kind?;
    if hr < 0 || channels == 0 || rate == 0 {
        return None;
    }
    let service: unsafe extern "system" fn(Ptr, *const Guid, *mut Ptr) -> Hr = std::mem::transmute(slot(client.0, 14));
    let mut cap: Ptr = std::ptr::null_mut();
    if service(client.0, &IID_CAPTURE, &mut cap) < 0 || cap.is_null() {
        return None;
    }
    let capture = Com(cap);
    let start: unsafe extern "system" fn(Ptr) -> Hr = std::mem::transmute(slot(client.0, 10));
    if start(client.0) < 0 {
        return None;
    }
    Some(Loop {
        client,
        capture,
        channels,
        rate,
        kind,
        dev: id,
    })
}

unsafe fn pull(lp: &Loop, ring: &mut std::collections::VecDeque<f32>) -> Option<usize> {
    let next: unsafe extern "system" fn(Ptr, *mut u32) -> Hr = std::mem::transmute(slot(lp.capture.0, 5));
    let get: unsafe extern "system" fn(Ptr, *mut *mut u8, *mut u32, *mut u32, *mut u64, *mut u64) -> Hr =
        std::mem::transmute(slot(lp.capture.0, 3));
    let release: unsafe extern "system" fn(Ptr, u32) -> Hr = std::mem::transmute(slot(lp.capture.0, 4));
    let mut got = 0usize;
    for _ in 0..64 {
        let mut n = 0u32;
        if next(lp.capture.0, &mut n) < 0 {
            return None;
        }
        if n == 0 {
            break;
        }
        let mut data: *mut u8 = std::ptr::null_mut();
        let (mut frames, mut flags) = (0u32, 0u32);
        if get(
            lp.capture.0,
            &mut data,
            &mut frames,
            &mut flags,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        ) < 0
        {
            return None;
        }
        got += frames as usize;
        let ch = lp.channels;
        for f in 0..frames as usize {
            let mut sum = 0f32;
            if flags & BUFFER_SILENT == 0 && !data.is_null() {
                for c in 0..ch {
                    let i = f * ch + c;
                    sum += match lp.kind {
                        Sample::F32 => std::ptr::read_unaligned((data as *const f32).add(i)),
                        Sample::I16 => std::ptr::read_unaligned((data as *const i16).add(i)) as f32 / 32768.0,
                        Sample::I32 => std::ptr::read_unaligned((data as *const i32).add(i)) as f32 / 2_147_483_648.0,
                    };
                }
            }
            ring.push_back(sum / ch as f32);
        }
        while ring.len() > crate::vis::SIZE * 2 {
            ring.pop_front();
        }
        release(lp.capture.0, frames);
    }
    Some(got)
}

pub fn bars(active: std::sync::Arc<std::sync::atomic::AtomicBool>, out: impl Fn(Vec<u8>) + Send + 'static) {
    use std::sync::atomic::Ordering;
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(std::ptr::null_mut(), 0) < 0 {
            return;
        }
        let mut en: Ptr = std::ptr::null_mut();
        if CoCreateInstance(
            &CLSID_ENUMERATOR,
            std::ptr::null_mut(),
            CLSCTX_ALL,
            &IID_ENUMERATOR,
            &mut en,
        ) < 0
            || en.is_null()
        {
            CoUninitialize();
            return;
        }
        let en = Com(en);
        let mut lp: Option<Loop> = None;
        let mut ring = std::collections::VecDeque::with_capacity(crate::vis::SIZE * 2);
        let mut prev = [0f32; crate::vis::BANDS];
        let mut sent_zero = true;
        let mut checked = std::time::Instant::now();
        let mut retry_at = std::time::Instant::now();
        loop {
            if !active.load(Ordering::Relaxed) {
                if lp.take().is_some() {
                    ring.clear();
                    prev = [0f32; crate::vis::BANDS];
                    if !sent_zero {
                        out(vec![0; crate::vis::BANDS]);
                        sent_zero = true;
                    }
                }
                std::thread::sleep(Duration::from_millis(150));
                continue;
            }
            let now = std::time::Instant::now();
            if lp.is_none() && now >= retry_at {
                lp = open_loop(&en);
                if lp.is_none() {
                    retry_at = now + Duration::from_secs(3);
                }
                checked = now;
            }
            if let Some(l) = lp.as_ref() {
                if now.duration_since(checked) > Duration::from_secs(2) {
                    checked = now;
                    if !same(&default_role(&en, MULTIMEDIA), &l.dev) {
                        lp = None;
                        continue;
                    }
                }
            }
            let rate = lp.as_ref().map(|l| l.rate).unwrap_or(48_000);
            let got = match lp.as_ref().map(|l| pull(l, &mut ring)) {
                Some(Some(n)) => n,
                Some(None) => {
                    lp = None;
                    retry_at = now + Duration::from_millis(500);
                    0
                }
                None => 0,
            };
            if got == 0 {
                for _ in 0..(rate as usize / 30) {
                    ring.push_back(0.0);
                }
                while ring.len() > crate::vis::SIZE * 2 {
                    ring.pop_front();
                }
            }
            let samples: Vec<f32> = ring.iter().copied().collect();
            let lv = crate::vis::levels(&samples, rate);
            let v = crate::vis::smooth(&mut prev, &lv);
            let zero = v.iter().all(|x| *x == 0);
            if !(zero && sent_zero) {
                out(v);
                sent_zero = zero;
            }
            std::thread::sleep(Duration::from_millis(33));
        }
    });
}

const IID_ENDPOINT_VOLUME: Guid = Guid(
    0x5cdf2c82,
    0x841e,
    0x4546,
    [0x97, 0x22, 0x0c, 0xf7, 0x40, 0x78, 0x22, 0x9a],
);

pub enum Mix {
    Get(String),
    Set(String, Option<u32>, Option<bool>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MixState {
    pub app: String,
    pub pc: bool,
    pub volume: u32,
    pub mute: bool,
}

fn exe_names() -> HashMap<u32, String> {
    let mut out = HashMap::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap != -1 && snap != 0 {
            let mut e = ProcessEntry {
                size: std::mem::size_of::<ProcessEntry>() as u32,
                usage: 0,
                pid: 0,
                heap: 0,
                module: 0,
                threads: 0,
                parent: 0,
                prio: 0,
                flags: 0,
                exe: [0; 260],
            };
            if Process32FirstW(snap, &mut e) != 0 {
                loop {
                    let len = e.exe.iter().position(|c| *c == 0).unwrap_or(e.exe.len());
                    out.insert(e.pid, String::from_utf16_lossy(&e.exe[..len]).to_ascii_lowercase());
                    if Process32NextW(snap, &mut e) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
    }
    out
}

pub fn exe_matches(key: &str, exe: &str) -> bool {
    let stem: String = exe
        .trim_end_matches(".exe")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if key.is_empty() || stem.is_empty() {
        return false;
    }
    match key {
        "zunemusic" => stem.contains("mediaplayer") || stem.contains("zunemusic"),
        "msedge" => stem == "msedge",
        "applemusic" => stem.contains("applemusic"),
        "amazonmusic" => stem.contains("amazonmusic"),
        "youtubemusic" => stem.contains("youtubemusic") || stem.contains("ytmdesktop"),
        "foobar" => stem.contains("foobar"),
        _ => stem.contains(key) || (stem.len() >= 4 && key.contains(&stem)),
    }
}

unsafe fn app_volumes(en: &Com, key: &str) -> Vec<Com> {
    let exes = exe_names();
    let mut out = Vec::new();
    for (_, dev) in devices(en) {
        let act: unsafe extern "system" fn(Ptr, *const Guid, u32, Ptr, *mut Ptr) -> Hr =
            std::mem::transmute(slot(dev.0, 3));
        let mut mgr: Ptr = std::ptr::null_mut();
        if act(dev.0, &IID_MANAGER2, CLSCTX_ALL, std::ptr::null_mut(), &mut mgr) < 0 || mgr.is_null() {
            continue;
        }
        let mgr = Com(mgr);
        let Some(list) = get_obj(&mgr, 5) else {
            continue;
        };
        let count: unsafe extern "system" fn(Ptr, *mut i32) -> Hr = std::mem::transmute(slot(list.0, 3));
        let mut n = 0i32;
        if count(list.0, &mut n) < 0 {
            continue;
        }
        for i in 0..n.clamp(0, 256) {
            let Some(ctl) = item(&list, 4, i as u32) else {
                continue;
            };
            let Some(ctl2) = query(&ctl, &IID_CONTROL2) else {
                continue;
            };
            let pid = get_u32(&ctl2, 14).unwrap_or(0);
            let ok = exes.get(&pid).map(|e| exe_matches(key, e)).unwrap_or(false);
            if ok {
                if let Some(vol) = query(&ctl, &IID_VOLUME) {
                    out.push(vol);
                }
            }
        }
    }
    out
}

unsafe fn endpoint_volume(en: &Com) -> Option<Com> {
    let f: unsafe extern "system" fn(Ptr, i32, i32, *mut Ptr) -> Hr = std::mem::transmute(slot(en.0, 4));
    let mut dev: Ptr = std::ptr::null_mut();
    if f(en.0, RENDER, MULTIMEDIA, &mut dev) < 0 || dev.is_null() {
        return None;
    }
    let dev = Com(dev);
    let act: unsafe extern "system" fn(Ptr, *const Guid, u32, Ptr, *mut Ptr) -> Hr =
        std::mem::transmute(slot(dev.0, 3));
    let mut ep: Ptr = std::ptr::null_mut();
    if act(dev.0, &IID_ENDPOINT_VOLUME, CLSCTX_ALL, std::ptr::null_mut(), &mut ep) < 0 || ep.is_null() {
        return None;
    }
    Some(Com(ep))
}

unsafe fn mix_apply(en: &Com, app: &str, volume: Option<u32>, mute: Option<bool>) -> Option<MixState> {
    let vols = app_volumes(en, app);
    if let Some(first) = vols.first() {
        for v in &vols {
            if let Some(level) = volume {
                let set: unsafe extern "system" fn(Ptr, f32, *const Guid) -> Hr = std::mem::transmute(slot(v.0, 3));
                set(v.0, level.min(100) as f32 / 100.0, std::ptr::null());
            }
            if let Some(m) = mute {
                let set: unsafe extern "system" fn(Ptr, i32, *const Guid) -> Hr = std::mem::transmute(slot(v.0, 5));
                set(v.0, i32::from(m), std::ptr::null());
            }
        }
        let get: unsafe extern "system" fn(Ptr, *mut f32) -> Hr = std::mem::transmute(slot(first.0, 4));
        let get_mute: unsafe extern "system" fn(Ptr, *mut i32) -> Hr = std::mem::transmute(slot(first.0, 6));
        let (mut level, mut muted) = (1f32, 0i32);
        get(first.0, &mut level);
        get_mute(first.0, &mut muted);
        return Some(MixState {
            app: app.to_string(),
            pc: false,
            volume: (level * 100.0).round().clamp(0.0, 100.0) as u32,
            mute: muted != 0,
        });
    }
    let ep = endpoint_volume(en)?;
    if let Some(level) = volume {
        let set: unsafe extern "system" fn(Ptr, f32, *const Guid) -> Hr = std::mem::transmute(slot(ep.0, 7));
        set(ep.0, level.min(100) as f32 / 100.0, std::ptr::null());
    }
    if let Some(m) = mute {
        let set: unsafe extern "system" fn(Ptr, i32, *const Guid) -> Hr = std::mem::transmute(slot(ep.0, 14));
        set(ep.0, i32::from(m), std::ptr::null());
    }
    let get: unsafe extern "system" fn(Ptr, *mut f32) -> Hr = std::mem::transmute(slot(ep.0, 9));
    let get_mute: unsafe extern "system" fn(Ptr, *mut i32) -> Hr = std::mem::transmute(slot(ep.0, 15));
    let (mut level, mut muted) = (1f32, 0i32);
    get(ep.0, &mut level);
    get_mute(ep.0, &mut muted);
    Some(MixState {
        app: app.to_string(),
        pc: true,
        volume: (level * 100.0).round().clamp(0.0, 100.0) as u32,
        mute: muted != 0,
    })
}

pub fn mixer(out: impl Fn(MixState) + Send + 'static) -> Sender<Mix> {
    let (tx, rx) = channel::<Mix>();
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(std::ptr::null_mut(), 0) < 0 {
            return;
        }
        let mut en: Ptr = std::ptr::null_mut();
        if CoCreateInstance(
            &CLSID_ENUMERATOR,
            std::ptr::null_mut(),
            CLSCTX_ALL,
            &IID_ENUMERATOR,
            &mut en,
        ) < 0
            || en.is_null()
        {
            CoUninitialize();
            return;
        }
        let en = Com(en);
        while let Ok(first) = rx.recv() {
            let mut queue = vec![first];
            while let Ok(next) = rx.try_recv() {
                queue.push(next);
            }
            let mut merged: Vec<Mix> = Vec::new();
            for c in queue {
                if let (Some(Mix::Set(a, v1, m1)), Mix::Set(b, v2, m2)) = (merged.last_mut(), &c) {
                    if a == b {
                        *v1 = v2.or(*v1);
                        *m1 = m2.or(*m1);
                        continue;
                    }
                }
                merged.push(c);
            }
            let mut last: Option<MixState> = None;
            for c in merged {
                let st = match c {
                    Mix::Get(app) => mix_apply(&en, &app, None, None),
                    Mix::Set(app, v, m) => mix_apply(&en, &app, v, m),
                };
                if st.is_some() {
                    last = st;
                }
            }
            if let Some(s) = last {
                out(s);
            }
        }
    });
    tx
}
