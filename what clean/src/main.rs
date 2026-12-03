#![windows_subsystem = "windows"]
#![recursion_limit = "256"]

#[cfg(not(windows))]
compile_error!("what se compile sous Windows (moteur WebView2).");

mod audio;
mod backup;
mod clean;
mod defaut;
mod discord;
mod extensions;
mod favs;
mod games;
mod guard;
mod i18n;
mod ident;
mod import;
mod instance;
mod mail;
mod media;
mod procs;
mod settings;
mod setup;
mod stream;
mod themefile;
mod tray;
mod update;
mod util;
mod vault;
mod vis;

use http::{Request, Response};
use serde_json::{json, Value};
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, RwLock,
    },
    time::{Duration, Instant, SystemTime},
};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    window::{Fullscreen, Icon, Theme as WindowTheme, Window, WindowBuilder, WindowId},
};
use util::START_URL;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2BrowserExtension, ICoreWebView2Deferral, ICoreWebView2DownloadOperation,
    ICoreWebView2DownloadStartingEventArgs, ICoreWebView2Profile7, ICoreWebView2Settings9, ICoreWebView2_13,
    ICoreWebView2_4, COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON, COREWEBVIEW2_DOWNLOAD_STATE,
    COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS,
};
use wry::{
    MemoryUsageLevel, NewWindowFeatures, NewWindowResponse, PageLoadEvent, Rect, Theme as WebTheme, WebContext,
    WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows,
};

const UI_HTML: &str = include_str!("ui.html");
const CONTENT_JS: &str = include_str!("content.js");
const CLEAN_JS: &str = include_str!("clean.js");
const SCRUB_JS: &str = include_str!("scrub.js");
const ALERT_HTML: &str = include_str!("alert.html");
const ALERT_URL: &str = "http://what.localhost/alerte";
const LIST_URLS: &[&str] = &[
    "https://malware-filter.gitlab.io/malware-filter/phishing-filter-domains.txt",
    "https://curbengh.github.io/phishing-filter/phishing-filter-domains.txt",
    "https://malware-filter.pages.dev/phishing-filter-domains.txt",
];
const FILL_JS: &str = include_str!("fill.js");
const POPUP_JS: &str = r"(function () {
if (window.top !== window) return;
var post = function (m) {
  var s = typeof m === 'string' ? m : JSON.stringify(m);
  try { if (window.ipc) window.ipc.postMessage(s); else window.chrome.webview.postMessage(s); } catch (e) {}
};
var close = function () { post({ t: 'close' }); };
addEventListener('keydown', function (e) { if (e.key === 'Escape') close(); }, true);
addEventListener('blur', function () { setTimeout(function () { if (!document.hasFocus()) close(); }, 150); });
try { window.close = close; } catch (e) {}

var T = window.__whatTab || { url: '', title: '' };
var c = window.chrome, FAKE = 2147483000, realId = null;
var same = function (a, b) { try { var x = new URL(a), y = new URL(b); x.hash = ''; y.hash = ''; return x.href === y.href; } catch (e) { return a === b; } };
var abs = function (u) { try { return new URL(u, location.href).href; } catch (e) { return String(u || ''); } };
var cbOf = function (a) { var f = a[a.length - 1]; return typeof f === 'function' ? f : null; };
var reply = function (p, cb) { if (!cb) return p; p.then(function (r) { cb(r); }, function () { cb(); }); };
var fake = function () {
  return { id: FAKE, index: 0, windowId: 1, active: true, highlighted: true, selected: true, pinned: false, audible: false,
    discarded: false, autoDiscardable: true, incognito: false, status: 'complete', url: T.url, title: T.title || '',
    favIconUrl: '', groupId: -1, mutedInfo: { muted: false }, width: 1280, height: 800 };
};
if (c && T.url) {
  var tabs = c.tabs || {};
  var oq = typeof tabs.query === 'function' ? tabs.query.bind(tabs) : null;
  var og = typeof tabs.get === 'function' ? tabs.get.bind(tabs) : null;
  var all = function () {
    return new Promise(function (res) {
      if (!oq) return res([]);
      try { oq({}, function (r) { try { void c.runtime.lastError; } catch (e) {} res(r || []); }); } catch (e) { res([]); }
    });
  };
  var current = function () {
    return all().then(function (list) {
      var hit = null;
      for (var i = 0; i < list.length; i++) if (list[i] && list[i].url && same(list[i].url, T.url)) { hit = list[i]; break; }
      if (!hit) return fake();
      realId = hit.id;
      var t = {};
      for (var k in hit) t[k] = hit[k];
      t.active = true; t.highlighted = true; t.url = T.url; t.title = T.title || hit.title;
      return t;
    });
  };
  var api = {
    query: function (info) {
      var cb = cbOf(arguments);
      info = info && typeof info === 'object' ? info : {};
      var mine = !info.url && info.active !== false && (info.active || info.highlighted || info.currentWindow || info.lastFocusedWindow);
      if (!mine && oq) return oq.apply(null, arguments);
      return reply(current().then(function (t) { return [t]; }), cb);
    },
    get: function (id) {
      var cb = cbOf(arguments);
      if (id === FAKE || id === realId || !og) return reply(current(), cb);
      return og.apply(null, arguments);
    },
    reload: function () { post({ t: 'reload' }); return reply(Promise.resolve(), cbOf(arguments)); },
    create: function (p) {
      var u = p && p.url ? abs(p.url) : '';
      if (u) post({ t: 'open', url: u });
      var t = fake(); t.id = FAKE + 1; t.url = u;
      return reply(Promise.resolve(t), cbOf(arguments));
    },
    update: function (a, b) {
      var p = a && typeof a === 'object' ? a : b;
      if (p && p.url) post({ t: 'nav', url: abs(p.url) });
      return reply(current(), cbOf(arguments));
    }
  };
  for (var k in api) {
    try { tabs[k] = api[k]; } catch (e) {}
    if (tabs[k] !== api[k]) { try { Object.defineProperty(tabs, k, { value: api[k], configurable: true, writable: true }); } catch (e) {} }
  }
  if (c.tabs !== tabs || tabs.query !== api.query) {
    try { var nt = Object.create(tabs); for (var j in api) nt[j] = api[j]; Object.defineProperty(c, 'tabs', { value: nt, configurable: true }); } catch (e) {}
  }
  if (c.runtime) {
    try { c.runtime.openOptionsPage = function () { post({ t: 'options' }); var cb = cbOf(arguments); if (cb) cb(); return Promise.resolve(); }; } catch (e) {}
  }
}

var last = '', raf = 0, grow = 0;
var num = function (v) { return parseFloat(v) || 0; };
var measure = function () {
  raf = 0;
  var d = document.documentElement, b = document.body;
  if (!d || !b) return;
  var ow = d.style.getPropertyValue('width'), op = d.style.getPropertyPriority('width');
  d.style.setProperty('width', 'max-content', 'important');
  var w = d.getBoundingClientRect().width;
  if (ow) d.style.setProperty('width', ow, op); else d.style.removeProperty('width');
  var bcs = getComputedStyle(b), br = b.getBoundingClientRect(), y = scrollY, h = 0, kids = 0;
  for (var i = 0; i < b.children.length; i++) {
    var el = b.children[i];
    if (/^(SCRIPT|STYLE|LINK|TEMPLATE|META)$/.test(el.tagName)) continue;
    var cs = getComputedStyle(el);
    if (cs.display === 'none' || cs.position === 'fixed' || cs.position === 'absolute') continue;
    kids++;
    h = Math.max(h, el.getBoundingClientRect().bottom + num(cs.marginBottom));
  }
  h += y + num(bcs.paddingBottom) + num(bcs.borderBottomWidth) + num(bcs.marginBottom);
  if (!kids) h = b.scrollHeight + num(bcs.marginTop) + num(bcs.marginBottom);
  else if (b.scrollHeight > br.height + 1) h = Math.max(h, br.top + y + b.scrollHeight + num(bcs.marginBottom));
  w = Math.ceil(w); h = Math.ceil(h);
  if (h > innerHeight + 1) { if (++grow > 2) return; } else grow = 0;
  var key = w + 'x' + h;
  if (key === last) return;
  last = key;
  post({ t: 'size', w: w, h: h });
};
var later = function () { if (!raf) raf = requestAnimationFrame(measure); };
var start = function () {
  measure();
  try { var ro = new ResizeObserver(later); ro.observe(document.documentElement); ro.observe(document.body); } catch (e) {}
  try {
    new MutationObserver(function (recs) {
      for (var i = 0; i < recs.length; i++) {
        if (!(recs[i].target === document.documentElement && recs[i].attributeName === 'style')) { later(); return; }
      }
    }).observe(document.documentElement, { childList: true, subtree: true, attributes: true, characterData: true });
  } catch (e) {}
  [60, 200, 500, 1200].forEach(function (t) { setTimeout(later, t); });
};
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start();
addEventListener('load', later);
})();";
const ICON_WHITE: &[u8] = include_bytes!("../assets/icon64_white.rgba");
const ICON_BLACK: &[u8] = include_bytes!("../assets/icon64_black.rgba");

const TOP_H: f64 = 78.0;
const HOG_CORE_SHARE: f64 = 0.5;
const HOG_HIDDEN: Duration = Duration::from_secs(30);
const HOG_FOR: Duration = Duration::from_secs(20);
const HOG_POLL: Duration = Duration::from_secs(10);
const SIDE_W: f64 = 52.0;
const SETTINGS_URL: &str = "http://what.localhost/reglages";
const MAILWIN_URL: &str = "http://what.localhost/courrier";
const MUSICWIN_URL: &str = "http://what.localhost/lecteur";
const MUSIC_HTML: &str = include_str!("music.html");
const MUSIC_W: f64 = 380.0;
const MUSIC_H: f64 = 560.0;

enum UserEvent {
    Ui(String),
    Page(u32, String),
    Title(u32, String),
    Load(u32, bool, String),
    Nav(u32, String),
    NewTab(String),
    ExtDone(Result<String, String>, bool),
    ExtFound(String, Result<Vec<extensions::Found>, String>),
    ExtsChanged,
    DlAsk(u32, String, String),
    DlStarted(u32, String, PathBuf),
    DlState(u32),
    FileLink(u32, String),
    DirectProgress(u32, u64, u64),
    DirectDone(u32, Result<u64, String>),
    Popup(u32, String),
    Remote(String),
    Icon(u32, Option<(Vec<u8>, &'static str)>),
    BgCopied(Result<String, String>),
    ThemeSaved(Result<String, String>),
    ThemeLoaded(Result<themefile::Loaded, String>),
    Stream(bool),
    GroupUi(u32, String),
    Tray(bool),
    GameIcon(u32, Option<(Vec<u8>, &'static str)>),
    ExtUpdate(String, Result<Option<String>, String>, bool),
    BackupDone(&'static str, Result<String, String>),
    Audio(Vec<audio::Device>, String),
    Media(Option<media::Now>, Vec<media::Source>),
    Bars(Vec<u8>),
    Mix(audio::MixState),
    Discord(discord::Link),
    FullScreen(u32, bool),
    UpdChecked(Result<Option<update::Found>, String>),
    UpdProgress(u64, u64),
    UpdDone(Result<(), String>),
    MailCreated(Result<mail::Created, mail::Fail>),
    MailInbox(String, Result<mail::Inbox, mail::Fail>),
    MailMessage(String, Result<(mail::Message, String), mail::Fail>),
    MailRender(String, String, Result<String, mail::Fail>),
    AudioAdopt(String),
    NavClean(u32, String),
    NavDone(u32, bool, i32),
    Procs(Option<Vec<(u32, i32, Vec<u32>)>>),
    Phish(u32, String, guard::Verdict),
    DlDanger(u32, String, String, &'static str),
    GuardList(Option<std::collections::HashSet<u64>>, bool),
}

struct Download {
    id: u32,
    url: String,
    path: PathBuf,
    reason: String,
    checking: bool,
    full_since: Option<Instant>,
    size: u64,
    total: u64,
    state: u8,
    cancelled: bool,
    direct: Option<Arc<AtomicBool>>,
    retried: bool,
    tab: Option<u32>,
}

struct DlCom {
    op: ICoreWebView2DownloadOperation,
    wait: Option<(ICoreWebView2DownloadStartingEventArgs, ICoreWebView2Deferral)>,
}

struct Popup {
    seq: u32,
    ext: String,
    view: WebView,
    anchor: Option<f64>,
    size: Option<(f64, f64)>,
    born: Instant,
}

struct ExtHandle {
    obj: ICoreWebView2BrowserExtension,
    id: String,
}

thread_local! {
    static EXTS: RefCell<HashMap<String, ExtHandle>> = RefCell::new(HashMap::new());
    static DLS: RefCell<HashMap<u32, DlCom>> = RefCell::new(HashMap::new());
    static NEXT_DL: Cell<u32> = Cell::new(1);
    static DL_CFG: RefCell<(bool, PathBuf)> = RefCell::new((true, PathBuf::new()));
    static DL_PRESET: RefCell<HashMap<String, PathBuf>> = RefCell::new(HashMap::new());
    static BYPASS: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    static CLEAN_ON: Cell<bool> = const { Cell::new(true) };
    static CLEANED: RefCell<HashMap<String, Instant>> = RefCell::new(HashMap::new());
    static POSTS: RefCell<HashMap<String, Instant>> = RefCell::new(HashMap::new());
    static HTTPS_ON: Cell<bool> = const { Cell::new(true) };
    static HTTP_OK: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    static HTTPS_OK: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    static UPGRADING: RefCell<HashMap<u32, (String, String, Instant)>> = RefCell::new(HashMap::new());
    static LAST_DL: Cell<Option<Instant>> = const { Cell::new(None) };
}

struct Tab {
    id: u32,
    view: WebView,
    title: String,
    url: String,
    loading: bool,
    ghost: bool,
    settings: bool,
    key: String,
    warn: Option<guard::Verdict>,
    alert: Option<String>,
    hidden_at: Option<Instant>,
    asleep: bool,
    hot_since: Option<Instant>,
}

struct App {
    window: Window,
    proxy: EventLoopProxy<UserEvent>,
    ctx: WebContext,
    bar: WebView,
    tabs: Vec<Tab>,
    active: u32,
    next_id: u32,
    detached: Vec<DetachedWin>,
    next_group: u32,
    current_group: u32,
    panel_page: (u32, String),
    prev_web: Option<u32>,
    paths: util::Paths,
    settings: settings::Settings,
    start_html: Arc<RwLock<StartData>>,
    seen: BTreeSet<String>,
    seen_dirty: bool,
    vault: vault::Vault,
    vault_error: Option<String>,
    pending_login: Option<(String, String, String)>,
    pending_save: bool,
    pending_update: bool,
    step_user: Option<(u32, String, String, Instant)>,
    import_note: Option<(String, PathBuf)>,
    ext_busy: bool,
    ext_msg: String,
    ext_query: String,
    ext_found: Option<Result<Vec<extensions::Found>, String>>,
    ext_searching: bool,
    needs_restart: bool,
    last_clean: Option<(usize, Instant)>,
    clean_at: Option<Instant>,
    next_tick: Instant,
    exit_at: Option<Instant>,
    restart: bool,
    downloads: Vec<Download>,
    last_dl_dir: Option<PathBuf>,
    dl_diag: VecDeque<String>,
    started: Instant,
    popup: Option<Popup>,
    popup_seq: u32,
    popup_closed: Option<(String, Instant)>,
    ext_icons: RefCell<HashMap<String, String>>,
    offer_tab: Option<u32>,
    last_dark: Option<bool>,
    favs: favs::Favs,
    is_default: bool,
    spare: Option<Tab>,
    spare_at: Option<Instant>,
    side: Option<WebView>,
    side_cache: RefCell<String>,
    full: Option<u32>,
    exe_path: PathBuf,
    upd: Upd,
    mail: mail::State,
    games: games::Games,
    ext_open: Option<String>,
    ext_detail: Option<Value>,
    ext_updating: bool,
    ext_ready: BTreeMap<String, String>,
    ext_update_err: usize,
    backup_busy: bool,
    backup_cache: RefCell<Option<Value>>,
    restore_after: Option<(PathBuf, bool)>,
    audio_tx: std::sync::mpsc::Sender<audio::Msg>,
    audio_list: Vec<audio::Device>,
    audio_default: String,
    mail_win: Option<Extra>,
    rpc_tx: std::sync::mpsc::Sender<discord::Msg>,
    rpc_link: discord::Link,
    rpc_key: String,
    rpc_since: u64,
    graveyard: Vec<(Instant, Extra)>,
    want: Vec<Want>,
    music: Music,
    ident: Option<ident::Ident>,
    ident_tab: Option<(u32, Instant)>,
    ident_wait: Option<u32>,
    code_pending: Option<(u32, String, Instant)>,
    pw_salt: [u8; 16],
    pw_seen: HashMap<[u8; 32], Vec<String>>,
    pw_warned: HashSet<String>,
    mine_sites: BTreeSet<String>,
    dl_danger: Option<(u32, String, String, &'static str)>,
    list_count: usize,
    list_busy: bool,
    list_next: Instant,
    meter: procs::Meter,
    hog_next: Instant,
    quick: Option<WebView>,
    quick_js: String,
    quick_x: (f64, f64),
}

struct Extra {
    view: WebView,
    window: Window,
}

struct DetachedWin {
    id: u32,
    window: Window,
    bar: WebView,
    tabs: Vec<Tab>,
    active: u32,
    full: Option<u32>,
    side: Option<WebView>,
    spare: Option<Tab>,
    popup: Option<Popup>,
}

#[derive(PartialEq)]
enum Want {
    Mail,
    Music,
    Detach(u32, Option<(i32, i32)>),
    CloseGroup(u32),
}

struct Music {
    tx: std::sync::mpsc::Sender<media::Cmd>,
    mix: std::sync::mpsc::Sender<audio::Mix>,
    vol: Option<audio::MixState>,
    vol_at: Option<Instant>,
    now: Option<media::Now>,
    sources: Vec<media::Source>,
    pop: Option<Extra>,
    want_focus: bool,
    closed: bool,
    save_at: Option<Instant>,
    auto_at: Option<Instant>,
    failed: bool,
    track: String,
    cover_v: u32,
    bars_on: Arc<std::sync::atomic::AtomicBool>,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct RectI {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Default)]
struct MonitorInfo {
    size: u32,
    monitor: RectI,
    work: RectI,
    flags: u32,
}

#[link(name = "user32")]
extern "system" {
    fn MonitorFromWindow(hwnd: isize, flags: u32) -> isize;
    fn MonitorFromPoint(pt: PointI, flags: u32) -> isize;
    fn GetMonitorInfoW(monitor: isize, info: *mut MonitorInfo) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PointI {
    x: i32,
    y: i32,
}

fn on_screen(x: i32, y: i32) -> bool {
    unsafe { MonitorFromPoint(PointI { x, y }, 0) != 0 }
}

fn work_area(hwnd: isize) -> Option<RectI> {
    let mut info = MonitorInfo {
        size: std::mem::size_of::<MonitorInfo>() as u32,
        ..Default::default()
    };
    unsafe {
        let m = MonitorFromWindow(hwnd, 2);
        (m != 0 && GetMonitorInfoW(m, &mut info) != 0).then_some(info.work)
    }
}

fn hwnd_of(w: &Window) -> isize {
    use tao::platform::windows::WindowExtWindows;
    w.hwnd() as isize
}

fn round_corners(w: &Window) {
    let pref: u32 = 2;
    unsafe {
        DwmSetWindowAttribute(hwnd_of(w), 33, &pref as *const u32 as *const _, 4);
    }
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        position: dpi::LogicalPosition::new(x, y).into(),
        size: dpi::LogicalSize::new(w.max(1.0), h.max(1.0)).into(),
    }
}

fn web_theme(dark: bool) -> WebTheme {
    if dark {
        WebTheme::Dark
    } else {
        WebTheme::Light
    }
}

fn window_theme(dark: bool) -> WindowTheme {
    if dark {
        WindowTheme::Dark
    } else {
        WindowTheme::Light
    }
}

enum NavCheck {
    Go,
    Clean(String),
    Block(guard::Verdict),
}

fn guard_url(u: &str) -> Option<guard::Verdict> {
    let host = clean::host_of(u);
    if host.is_empty() {
        return None;
    }
    let site = util::site_of_host(&host);
    guard::GUARD.with(|g| guard::verdict(u, &host, &site, &g.borrow()))
}

fn nav_check(u: &str) -> NavCheck {
    if !(u.starts_with("http://") || u.starts_with("https://")) || !external(u) {
        return NavCheck::Go;
    }
    if CLEAN_ON.with(|c| c.get()) {
        let posted = POSTS.with(|m| m.borrow().get(u).is_some_and(|t| t.elapsed() < Duration::from_secs(10)));
        let again = CLEANED.with(|m| m.borrow().get(u).is_some_and(|t| t.elapsed() < Duration::from_secs(15)));
        if !posted && !again {
            if let Some(c) = clean::nav(u) {
                CLEANED.with(|m| {
                    let mut m = m.borrow_mut();
                    m.retain(|_, t| t.elapsed() < Duration::from_secs(15));
                    m.insert(u.to_string(), Instant::now());
                });
                return NavCheck::Clean(c);
            }
        }
    }
    match guard_url(u) {
        Some(v) if v.block => NavCheck::Block(v),
        _ => NavCheck::Go,
    }
}

const BASE_ARGS: &str =
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --enable-features=WinUseBrowserSpellChecker";
static BROWSER_ARGS: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn browser_args() -> String {
    BROWSER_ARGS.get().cloned().unwrap_or_else(|| BASE_ARGS.to_string())
}

fn set_browser_args(webrtc_guard: bool) {
    let args = if webrtc_guard {
        format!("{BASE_ARGS} --force-webrtc-ip-handling-policy=default_public_interface_only")
    } else {
        BASE_ARGS.to_string()
    };
    let _ = BROWSER_ARGS.set(args);
}

fn local_host(host: &str) -> bool {
    const LOCAL: [&str; 9] = [
        ".localhost",
        ".local",
        ".lan",
        ".home",
        ".internal",
        ".home.arpa",
        ".test",
        ".invalid",
        ".intranet",
    ];
    host.is_empty()
        || host == "localhost"
        || !host.contains('.')
        || host.contains(':')
        || host.parse::<std::net::Ipv4Addr>().is_ok()
        || LOCAL.iter().any(|s| host.ends_with(s))
}

fn https_up(id: u32, u: &str) -> Option<String> {
    if !HTTPS_ON.with(|c| c.get()) || !u.starts_with("http://") {
        return None;
    }
    if POSTS.with(|m| m.borrow().get(u).is_some_and(|t| t.elapsed() < Duration::from_secs(10))) {
        return None;
    }
    let mut x = url::Url::parse(u).ok()?;
    if x.port().is_some() {
        return None;
    }
    let host = x.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if local_host(&host) || HTTP_OK.with(|h| h.borrow().contains(&host)) {
        return None;
    }
    let known = HTTPS_OK.with(|h| h.borrow().contains(&host));
    let back = UPGRADING.with(|m| {
        m.borrow()
            .get(&id)
            .is_some_and(|(h, _, t)| *h == host && t.elapsed() < Duration::from_secs(20))
    });
    if back && !known {
        HTTP_OK.with(|h| h.borrow_mut().insert(host));
        UPGRADING.with(|m| m.borrow_mut().remove(&id));
        return None;
    }
    x.set_scheme("https").ok()?;
    UPGRADING.with(|m| {
        m.borrow_mut().insert(id, (host, u.to_string(), Instant::now()));
    });
    Some(x.to_string())
}

fn https_done(id: u32, ok: bool, status: i32) -> Option<String> {
    UPGRADING.with(|m| {
        let mut m = m.borrow_mut();
        let (host, http, at) = m.get(&id)?.clone();
        if at.elapsed() > Duration::from_secs(60) {
            m.remove(&id);
            return None;
        }
        if ok {
            m.remove(&id);
            HTTPS_OK.with(|h| h.borrow_mut().insert(host));
            return None;
        }
        let dl = LAST_DL
            .with(|t| t.get())
            .is_some_and(|t| t.elapsed() < Duration::from_secs(5));
        if dl || matches!(status, 11 | 13 | 14) {
            return None;
        }
        m.remove(&id);
        HTTP_OK.with(|h| h.borrow_mut().insert(host));
        Some(http)
    })
}

fn content_script(key: &str, cfg: &Value) -> String {
    static BASE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        CONTENT_JS
            .replace(
                "__CLEANJS__",
                &CLEAN_JS.replace("__CLEAN__", &clean::rules().to_string()),
            )
            .replace("__SCRUBJS__", SCRUB_JS)
    });
    base.replace("__WT__", &i18n::content_words())
        .replace("__KEY__", &Value::String(key.to_string()).to_string())
        .replace("__CFG__", &cfg.to_string())
}

fn external(u: &str) -> bool {
    if !(u.starts_with("http://") || u.starts_with("https://")) {
        return false;
    }
    let host = url::Url::parse(u)
        .ok()
        .and_then(|x| x.host_str().map(|h| h.to_string()))
        .unwrap_or_default();
    !(host == "localhost" || host.ends_with(".localhost"))
}

fn cdp(view: &WebView, method: &str, params: &str) {
    use windows_core::HSTRING;
    let core = view.webview();
    let handler = webview2_com::CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
    unsafe {
        let _ = core.CallDevToolsProtocolMethod(&HSTRING::from(method), &HSTRING::from(params), &handler);
    }
}

fn profile7(view: &WebView) -> Option<ICoreWebView2Profile7> {
    use windows_core::Interface;
    let core = view.webview();
    let w13 = core.cast::<ICoreWebView2_13>().ok()?;
    let profile = unsafe { w13.Profile() }.ok()?;
    profile.cast::<ICoreWebView2Profile7>().ok()
}

fn load_extension(view: &WebView, folder: &str, path: &Path, enabled: bool, proxy: &EventLoopProxy<UserEvent>) -> bool {
    use windows_core::HSTRING;
    let Some(p7) = profile7(view) else {
        return false;
    };
    let folder = folder.to_string();
    let proxy = proxy.clone();
    let handler = webview2_com::ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |res, ext| {
        if let (Ok(()), Some(ext)) = (res, ext) {
            let mut raw = windows_core::PWSTR::null();
            let id = if unsafe { ext.Id(&mut raw) }.is_ok() {
                webview2_com::take_pwstr(raw)
            } else {
                String::new()
            };
            if !enabled {
                set_ext_enabled(&ext, false);
            }
            EXTS.with(|m| m.borrow_mut().insert(folder.clone(), ExtHandle { obj: ext, id }));
            let _ = proxy.send_event(UserEvent::ExtsChanged);
        }
        Ok(())
    }));
    unsafe { p7.AddBrowserExtension(&HSTRING::from(path), &handler).is_ok() }
}

fn set_ext_enabled(ext: &ICoreWebView2BrowserExtension, on: bool) {
    let handler = webview2_com::BrowserExtensionEnableCompletedHandler::create(Box::new(|_| Ok(())));
    let _ = unsafe { ext.Enable(on, &handler) };
}

fn remove_ext_live(folder: &str) {
    if let Some(h) = EXTS.with(|m| m.borrow_mut().remove(folder)) {
        let handler = webview2_com::BrowserExtensionRemoveCompletedHandler::create(Box::new(|_| Ok(())));
        let _ = unsafe { h.obj.Remove(&handler) };
    }
}

unsafe fn read_out<T: Default>(f: impl FnOnce(*mut T) -> windows_core::Result<()>) -> T {
    let mut v = T::default();
    let _ = f(&mut v);
    v
}

fn hook_fullscreen(view: &WebView, proxy: &EventLoopProxy<UserEvent>, id: u32) {
    let core = view.webview();
    let p = proxy.clone();
    let handler = webview2_com::ContainsFullScreenElementChangedEventHandler::create(Box::new(move |sender, _| {
        let on = match sender {
            Some(s) => unsafe { read_out(|v| s.ContainsFullScreenElement(v)).as_bool() },
            None => false,
        };
        let _ = p.send_event(UserEvent::FullScreen(id, on));
        Ok(())
    }));
    let mut token = Default::default();
    unsafe {
        let _ = core.add_ContainsFullScreenElementChanged(&handler, &mut token);
    }
}

fn hook_nav_done(view: &WebView, proxy: &EventLoopProxy<UserEvent>, id: u32) {
    let core = view.webview();
    let p = proxy.clone();
    let handler = webview2_com::NavigationCompletedEventHandler::create(Box::new(move |_, args| {
        if let Some(a) = args {
            let ok = unsafe { read_out(|v| a.IsSuccess(v)).as_bool() };
            let status = unsafe { read_out(|v| a.WebErrorStatus(v)).0 };
            let _ = p.send_event(UserEvent::NavDone(id, ok, status));
        }
        Ok(())
    }));
    let mut token = Default::default();
    unsafe {
        let _ = core.add_NavigationCompleted(&handler, &mut token);
    }
}

fn frame_id(view: &WebView) -> Option<u32> {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_20;
    use windows_core::Interface;
    let w20 = view.webview().cast::<ICoreWebView2_20>().ok()?;
    let id = unsafe { read_out(|v| w20.FrameId(v)) };
    (id != 0).then_some(id)
}

fn read_procs(view: &WebView, proxy: &EventLoopProxy<UserEvent>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Environment13, ICoreWebView2FrameInfo2, ICoreWebView2_2,
    };
    use windows_core::Interface;
    let env13 = view
        .webview()
        .cast::<ICoreWebView2_2>()
        .ok()
        .and_then(|w2| unsafe { w2.Environment() }.ok())
        .and_then(|env| env.cast::<ICoreWebView2Environment13>().ok());
    let Some(env13) = env13 else {
        let _ = proxy.send_event(UserEvent::Procs(None));
        return;
    };
    let p = proxy.clone();
    let handler = webview2_com::GetProcessExtendedInfosCompletedHandler::create(Box::new(move |res, list| {
        let mut out: Vec<(u32, i32, Vec<u32>)> = Vec::new();
        if let (Ok(()), Some(list)) = (res, list) {
            unsafe {
                let n = read_out(|v| list.Count(v));
                for i in 0..n {
                    let Ok(info) = list.GetValueAtIndex(i) else {
                        continue;
                    };
                    let Ok(pi) = info.ProcessInfo() else {
                        continue;
                    };
                    let pid = read_out(|v| pi.ProcessId(v));
                    let kind = read_out(|v| pi.Kind(v)).0;
                    let mut frames = Vec::new();
                    let coll = info.AssociatedFrameInfos().ok();
                    if let Some(it) = coll.as_ref().and_then(|f| f.GetIterator().ok()) {
                        let mut guard = 0;
                        while guard < 500 && read_out(|v| it.HasCurrent(v)).as_bool() {
                            guard += 1;
                            if let Ok(f2) = it.GetCurrent().and_then(|f| f.cast::<ICoreWebView2FrameInfo2>()) {
                                frames.push(read_out(|v| f2.FrameId(v)));
                            }
                            if !read_out(|v| it.MoveNext(v)).as_bool() {
                                break;
                            }
                        }
                    }
                    out.push((pid as u32, kind, frames));
                }
            }
        }
        let _ = p.send_event(UserEvent::Procs(Some(out)));
        Ok(())
    }));
    unsafe {
        if env13.GetProcessExtendedInfos(&handler).is_err() {
            let _ = proxy.send_event(UserEvent::Procs(None));
        }
    }
}

fn hook_downloads(view: &WebView, proxy: &EventLoopProxy<UserEvent>) {
    use windows_core::{Interface, HSTRING};
    let Ok(core4) = view.webview().cast::<ICoreWebView2_4>() else {
        return;
    };
    let proxy = proxy.clone();
    let handler = webview2_com::DownloadStartingEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        unsafe {
            let op = args.DownloadOperation()?;
            let mut raw = windows_core::PWSTR::null();
            let url = if op.Uri(&mut raw).is_ok() {
                webview2_com::take_pwstr(raw)
            } else {
                String::new()
            };
            let mut raw = windows_core::PWSTR::null();
            let suggested = if args.ResultFilePath(&mut raw).is_ok() {
                webview2_com::take_pwstr(raw)
            } else {
                String::new()
            };
            let _ = args.SetHandled(true);
            LAST_DL.with(|t| t.set(Some(Instant::now())));
            let id = NEXT_DL.with(|n| {
                let v = n.get();
                n.set(v + 1);
                v
            });
            let p = proxy.clone();
            let changed = webview2_com::StateChangedEventHandler::create(Box::new(move |_, _| {
                let _ = p.send_event(UserEvent::DlState(id));
                Ok(())
            }));
            let mut token = Default::default();
            let _ = op.add_StateChanged(&changed, &mut token);
            let (ask, dir) = DL_CFG.with(|c| c.borrow().clone());
            let name = dl_name(&url, &suggested);
            let risk = guard::file_risk(&name)
                .or_else(|| (guard::exe(&name) && guard_url(&url).is_some_and(|v| v.block)).then_some("site"));
            if let Some(r) = risk {
                if let Ok(deferral) = args.GetDeferral() {
                    DLS.with(|m| {
                        m.borrow_mut().insert(
                            id,
                            DlCom {
                                op,
                                wait: Some((args, deferral)),
                            },
                        )
                    });
                    let _ = proxy.send_event(UserEvent::DlDanger(id, url, suggested, r));
                    return Ok(());
                }
                let _ = args.SetCancel(true);
                return Ok(());
            }
            if let Some(path) = DL_PRESET.with(|m| m.borrow_mut().remove(&url)) {
                let _ = fs::create_dir_all(path.parent().unwrap_or(Path::new(".")));
                let final_path = if args.SetResultFilePath(&HSTRING::from(path.as_path())).is_ok() {
                    path
                } else {
                    PathBuf::from(suggested.clone())
                };
                DLS.with(|m| m.borrow_mut().insert(id, DlCom { op, wait: None }));
                let _ = proxy.send_event(UserEvent::DlStarted(id, url, final_path));
                return Ok(());
            }
            if ask {
                match args.GetDeferral() {
                    Ok(deferral) => {
                        DLS.with(|m| {
                            m.borrow_mut().insert(
                                id,
                                DlCom {
                                    op,
                                    wait: Some((args, deferral)),
                                },
                            )
                        });
                        let _ = proxy.send_event(UserEvent::DlAsk(id, url, suggested));
                        return Ok(());
                    }
                    Err(_) => {
                        DLS.with(|m| m.borrow_mut().insert(id, DlCom { op, wait: None }));
                        let _ = proxy.send_event(UserEvent::DlStarted(id, url, PathBuf::from(suggested)));
                        return Ok(());
                    }
                }
            }
            let dir = if dir.as_os_str().is_empty() {
                util::downloads_dir()
            } else {
                dir
            };
            let _ = fs::create_dir_all(&dir);
            let target = unique_path(&dir.join(dl_name(&url, &suggested)));
            let path = if args.SetResultFilePath(&HSTRING::from(target.as_path())).is_ok() {
                target
            } else {
                PathBuf::from(suggested)
            };
            DLS.with(|m| m.borrow_mut().insert(id, DlCom { op, wait: None }));
            let _ = proxy.send_event(UserEvent::DlStarted(id, url, path));
        }
        Ok(())
    }));
    let mut token = Default::default();
    unsafe {
        let _ = core4.add_DownloadStarting(&handler, &mut token);
    }
}

fn direct_download(id: u32, url: String, path: PathBuf, stop: Arc<AtomicBool>, proxy: EventLoopProxy<UserEvent>) {
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        let r = (|| -> Result<u64, String> {
            let agent = ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(15))
                .timeout_read(Duration::from_secs(60))
                .redirects(10)
                .build();
            let resp = agent
                .get(&url)
                .set(
                    "User-Agent",
                    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36 Edg/140.0.0.0",
                )
                .call()
                .map_err(|e| match e {
                    ureq::Error::Status(401 | 403, _) => "refusé par le site (connexion requise ?)".to_string(),
                    ureq::Error::Status(404, _) => "fichier introuvable sur le site".to_string(),
                    ureq::Error::Status(c, _) => format!("le site a répondu {c}"),
                    ureq::Error::Transport(_) => "connexion impossible".to_string(),
                })?;
            let total: u64 = resp.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(0);
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let mut part = path.clone().into_os_string();
            part.push(".part");
            let part = PathBuf::from(part);
            let mut f = fs::File::create(&part).map_err(|_| "accès refusé au dossier".to_string())?;
            let mut reader = resp.into_reader();
            let mut buf = vec![0u8; 256 * 1024];
            let (mut got, mut last) = (0u64, Instant::now());
            loop {
                if stop.load(Ordering::Relaxed) {
                    drop(f);
                    let _ = fs::remove_file(&part);
                    return Err("annulé".into());
                }
                let n = match reader.read(&mut buf) {
                    Ok(n) => n,
                    Err(_) => {
                        drop(f);
                        let _ = fs::remove_file(&part);
                        return Err("connexion perdue".into());
                    }
                };
                if n == 0 {
                    break;
                }
                if f.write_all(&buf[..n]).is_err() {
                    drop(f);
                    let _ = fs::remove_file(&part);
                    return Err("disque plein ou fichier bloqué".into());
                }
                got += n as u64;
                if last.elapsed() > Duration::from_millis(300) {
                    last = Instant::now();
                    let _ = proxy.send_event(UserEvent::DirectProgress(id, got, total));
                }
            }
            drop(f);
            if total > 0 && got < total {
                let _ = fs::remove_file(&part);
                return Err("connexion perdue".into());
            }
            fs::rename(&part, &path).map_err(|_| "fichier impossible à finaliser".to_string())?;
            Ok(got)
        })();
        let _ = proxy.send_event(UserEvent::DirectDone(id, r));
    });
}

fn looks_like_file(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    [
        ".exe", ".msi", ".msix", ".zip", ".7z", ".rar", ".iso", ".img", ".dmg", ".pkg", ".apk", ".jar", ".torrent",
        ".tar", ".gz", ".xz", ".bz2", ".bin", ".appx",
    ]
    .iter()
    .any(|e| path.ends_with(e))
}

fn file_label(path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    Some(
        Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string()),
    )
}

fn ext_lower(name: &str) -> Option<String> {
    Path::new(name).extension().map(|e| e.to_string_lossy().to_ascii_lowercase())
}

const GENERIC_EXTS: &[&str] = &["txt", "html", "htm", "php", "asp", "aspx", "jsp", "cgi", "download", "bin"];

fn dl_name(url: &str, suggested: &str) -> String {
    let from_url = url
        .rsplit('/')
        .next()
        .unwrap_or("")
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .to_string();
    let from_url = (!from_url.is_empty() && !from_url.contains(':')).then_some(from_url);
    let sugg = Path::new(suggested)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|n| !n.is_empty());
    let name = sugg.clone().or_else(|| from_url.clone()).unwrap_or_else(|| "fichier".into());
    let sugg_ext = ext_lower(&name);
    let looks_wrong = match &sugg_ext {
        Some(e) => GENERIC_EXTS.contains(&e.as_str()),
        None => true,
    };
    if looks_wrong {
        if let Some(url_ext) = from_url.as_deref().and_then(ext_lower) {
            if !GENERIC_EXTS.contains(&url_ext.as_str()) && Some(&url_ext) != sugg_ext.as_ref() {
                let stem = Path::new(&name)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "fichier".into());
                return format!("{stem}.{url_ext}");
            }
        }
    }
    name
}

fn apply_smartscreen(view: &WebView, on: bool) {
    use windows_core::Interface;
    unsafe {
        if let Ok(s) = view.webview().Settings() {
            if let Ok(s9) = s.cast::<ICoreWebView2Settings9>() {
                let _ = s9.SetIsReputationCheckingRequired(on);
            }
        }
    }
}

fn dl_reason(code: i32) -> &'static str {
    match code {
        6 | 8 | 9 => "bloqué par la vérification de Windows",
        2 => "accès refusé au dossier",
        3 => "disque plein",
        4 => "nom de fichier trop long",
        1 | 5 | 7 | 10 | 11 => "problème d'écriture du fichier",
        12..=16 => "connexion perdue",
        20 | 22 => "refusé par le site (connexion requise ?)",
        17..=25 => "le site a refusé",
        26 => "annulé",
        27 => "what a été fermé",
        29 => "le moteur a planté",
        _ => "échec",
    }
}

fn dl_answer(id: u32, path: Option<&Path>) -> Option<PathBuf> {
    use windows_core::HSTRING;
    let wait = DLS.with(|m| m.borrow_mut().get_mut(&id).and_then(|d| d.wait.take()));
    let (args, deferral) = wait?;
    let result = unsafe {
        match path {
            Some(p) => {
                if args.SetResultFilePath(&HSTRING::from(p)).is_ok() {
                    Some(p.to_path_buf())
                } else {
                    let mut raw = windows_core::PWSTR::null();
                    if args.ResultFilePath(&mut raw).is_ok() {
                        Some(PathBuf::from(webview2_com::take_pwstr(raw)))
                    } else {
                        Some(p.to_path_buf())
                    }
                }
            }
            None => {
                let _ = args.SetCancel(true);
                None
            }
        }
    };
    unsafe {
        let _ = deferral.Complete();
    }
    if result.is_none() {
        DLS.with(|m| m.borrow_mut().remove(&id));
    }
    result
}

fn dl_bytes(id: u32) -> Option<(u64, u64)> {
    DLS.with(|m| {
        let m = m.borrow();
        let d = m.get(&id)?;
        let (mut got, mut total) = (0i64, 0i64);
        unsafe {
            let _ = d.op.BytesReceived(&mut got);
            let _ = d.op.TotalBytesToReceive(&mut total);
        }
        Some((got.max(0) as u64, total.max(0) as u64))
    })
}

fn dl_status(id: u32) -> Option<(u8, String, u64, i32)> {
    DLS.with(|m| {
        let m = m.borrow();
        let d = m.get(&id)?;
        let mut st = COREWEBVIEW2_DOWNLOAD_STATE::default();
        let mut reason = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default();
        let mut got = 0i64;
        let mut raw = windows_core::PWSTR::null();
        unsafe {
            let _ = d.op.State(&mut st);
            let _ = d.op.InterruptReason(&mut reason);
            let _ = d.op.BytesReceived(&mut got);
            let path = if d.op.ResultFilePath(&mut raw).is_ok() {
                webview2_com::take_pwstr(raw)
            } else {
                String::new()
            };
            let state = if st == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS {
                0
            } else if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                1
            } else {
                2
            };
            Some((state, path, got.max(0) as u64, reason.0))
        }
    })
}

fn dl_cancel(id: u32) {
    DLS.with(|m| {
        if let Some(d) = m.borrow().get(&id) {
            unsafe {
                let _ = d.op.Cancel();
            }
        }
    });
}

fn unique_path(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = p
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    (1..1000)
        .map(|i| dir.join(format!("{stem} ({i}){ext}")))
        .find(|c| !c.exists())
        .unwrap_or_else(|| p.to_path_buf())
}

fn ext_real_id(folder: &str) -> Option<String> {
    EXTS.with(|m| m.borrow().get(folder).map(|h| h.id.clone()))
        .filter(|id| !id.is_empty())
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const core::ffi::c_void, size: u32) -> i32;
}

fn paint_titlebar(window: &Window, th: &settings::Palette) {
    use tao::platform::windows::WindowExtWindows;
    let hwnd = window.hwnd() as isize;
    let rgb = |c: (u8, u8, u8)| -> u32 { c.0 as u32 | (c.1 as u32) << 8 | (c.2 as u32) << 16 };
    let caption = rgb(th.frame);
    let text = rgb(th.text);
    unsafe {
        DwmSetWindowAttribute(hwnd, 35, &caption as *const u32 as *const _, 4);
        DwmSetWindowAttribute(hwnd, 36, &text as *const u32 as *const _, 4);
        DwmSetWindowAttribute(hwnd, 34, &caption as *const u32 as *const _, 4);
    }
}

fn star_icon(dark: bool) -> Option<Icon> {
    Icon::from_rgba(if dark { ICON_WHITE } else { ICON_BLACK }.to_vec(), 64, 64).ok()
}

fn vars_json(vars: &[(&'static str, String)]) -> Value {
    Value::Object(vars.iter().map(|(k, v)| (k.to_string(), json!(v))).collect())
}

fn copy_text(text: &str, secret: bool) {
    if let Ok(mut cb) = arboard::Clipboard::new() {
        let _ = cb.set_text(text.to_string());
    }
    if secret {
        let t = text.to_string();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(30));
            if let Ok(mut cb) = arboard::Clipboard::new() {
                if cb.get_text().map(|c| c == t).unwrap_or(false) {
                    let _ = cb.set_text(String::new());
                }
            }
        });
    }
}

#[derive(Default)]
struct StartData {
    html: String,
    bg: Option<(PathBuf, Option<Arc<Vec<u8>>>)>,
    bg_key: String,
    logo: Option<(String, Arc<Vec<u8>>)>,
    logo_key: String,
    icons: PathBuf,
    ui_page: String,
    mail_page: String,
    music_page: String,
    alert_page: String,
    mail_html: Option<(Arc<Vec<u8>>, bool)>,
    cover: Option<(String, Arc<Vec<u8>>)>,
    sound_tab: Option<PathBuf>,
    sound_key: Option<PathBuf>,
}

fn not_found() -> Response<Cow<'static, [u8]>> {
    Response::builder().status(404).body(Cow::Owned(Vec::new())).unwrap()
}

const MEDIA_CSP: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'; sandbox";

fn bytes_response(mime: &str, bytes: Vec<u8>) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .header("Content-Type", mime)
        .header("Content-Security-Policy", MEDIA_CSP)
        .header("X-Content-Type-Options", "nosniff")
        .header("Cache-Control", "max-age=31536000, immutable")
        .header("Access-Control-Allow-Origin", "*")
        .body(Cow::Owned(bytes))
        .unwrap()
}

fn range_response(file: &Path, mime: &str, req: &Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    use std::io::{Read, Seek, SeekFrom};
    const CHUNK: u64 = 2 * 1024 * 1024;
    let Ok(mut f) = fs::File::open(file) else {
        return not_found();
    };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let range = req
        .headers()
        .get("range")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().strip_prefix("bytes="))
        .and_then(|v| {
            let (a, b) = v.split_once('-')?;
            let a: u64 = a.trim().parse().ok()?;
            let b: Option<u64> = b.trim().parse().ok();
            Some((a, b))
        });
    if len == 0 {
        return not_found();
    }
    let (from, to) = match range {
        Some((a, b)) => (a, b.unwrap_or(len - 1).min(len - 1)),
        None => (0, len - 1),
    };
    if from >= len || from > to {
        return Response::builder()
            .status(416)
            .header("Content-Range", format!("bytes */{len}"))
            .body(Cow::Owned(Vec::new()))
            .unwrap();
    }
    let to = to.min(from + CHUNK - 1);
    let mut buf = vec![0u8; (to - from + 1) as usize];
    if f.seek(SeekFrom::Start(from)).is_err() || f.read_exact(&mut buf).is_err() {
        return not_found();
    }
    Response::builder()
        .status(206)
        .header("Content-Type", mime)
        .header("Content-Security-Policy", MEDIA_CSP)
        .header("X-Content-Type-Options", "nosniff")
        .header("Accept-Ranges", "bytes")
        .header("Content-Range", format!("bytes {from}-{to}/{len}"))
        .header("Content-Length", buf.len().to_string())
        .header("Access-Control-Allow-Origin", "*")
        .body(Cow::Owned(buf))
        .unwrap()
}

fn start_page(start: &Arc<RwLock<StartData>>, req: &Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let path = req.uri().path();
    let Ok(d) = start.read() else {
        return not_found();
    };
    if path.starts_with("/reglages") {
        Response::builder()
            .header("Content-Type", "text/html; charset=utf-8")
            .header("Cache-Control", "no-store")
            .body(Cow::Owned(d.ui_page.clone().into_bytes()))
            .unwrap()
    } else if path.starts_with("/courrier") {
        Response::builder()
            .header("Content-Type", "text/html; charset=utf-8")
            .header("Cache-Control", "no-store")
            .body(Cow::Owned(d.mail_page.clone().into_bytes()))
            .unwrap()
    } else if path.starts_with("/alerte") {
        Response::builder()
            .header("Content-Type", "text/html; charset=utf-8")
            .header("Cache-Control", "no-store")
            .body(Cow::Owned(d.alert_page.clone().into_bytes()))
            .unwrap()
    } else if path.starts_with("/lecteur") {
        Response::builder()
            .header("Content-Type", "text/html; charset=utf-8")
            .header("Cache-Control", "no-store")
            .body(Cow::Owned(d.music_page.clone().into_bytes()))
            .unwrap()
    } else if path.starts_with("/pochette") {
        match &d.cover {
            Some((mime, b)) => bytes_response(mime, b.to_vec()),
            None => not_found(),
        }
    } else if path == "/" || path.starts_with("/start") {
        Response::builder()
            .header("Content-Type", "text/html; charset=utf-8")
            .header("Cache-Control", "no-store")
            .body(Cow::Owned(d.html.clone().into_bytes()))
            .unwrap()
    } else if path.starts_with("/fond") {
        let Some((file, bytes)) = d.bg.clone() else {
            return not_found();
        };
        drop(d);
        let mime = settings::mime_of(&file.to_string_lossy());
        match bytes {
            Some(b) => bytes_response(mime, b.to_vec()),
            None => range_response(&file, mime, req),
        }
    } else if path.starts_with("/logo") {
        match &d.logo {
            Some((name, b)) => bytes_response(settings::mime_of(name), b.to_vec()),
            None => not_found(),
        }
    } else if path.starts_with("/son/") {
        let file = if path.starts_with("/son/tab") {
            d.sound_tab.clone()
        } else {
            d.sound_key.clone()
        };
        drop(d);
        let Some(file) = file else {
            return not_found();
        };
        let mime = settings::audio_mime_of(&file.to_string_lossy());
        range_response(&file, mime, req)
    } else if path.starts_with("/mailrendu") {
        let Some((html, images)) = d.mail_html.clone() else {
            return not_found();
        };
        drop(d);
        Response::builder()
            .header("Content-Type", "text/html; charset=utf-8")
            .header("Content-Security-Policy", mail::csp(images))
            .header("Referrer-Policy", "no-referrer")
            .header("Cache-Control", "no-store")
            .body(Cow::Owned(html.to_vec()))
            .unwrap()
    } else if let Some(name) = path.strip_prefix("/look/") {
        let ok = (name.starts_with("fond-") || name.starts_with("logo"))
            && !name.contains("..")
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_');
        if !ok || settings::is_video(name) {
            return not_found();
        }
        let Some(root) = d.icons.parent().map(|r| r.to_path_buf()) else {
            return not_found();
        };
        drop(d);
        match fs::read(root.join(name)) {
            Ok(b) => bytes_response(settings::mime_of(name), b),
            Err(_) => not_found(),
        }
    } else if let Some(name) = path.strip_prefix("/ico/") {
        if name.is_empty()
            || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
            || name.contains("..")
        {
            return not_found();
        }
        match fs::read(d.icons.join(name)) {
            Ok(b) => bytes_response(settings::mime_of(name), b),
            Err(_) => not_found(),
        }
    } else {
        not_found()
    }
}

#[allow(clippy::too_many_arguments)]
fn build_ui(
    ctx: &mut WebContext,
    window: &Window,
    mode: &str,
    proxy: &EventLoopProxy<UserEvent>,
    th: &settings::Palette,
    bounds: Rect,
    visible: bool,
    start: &Arc<RwLock<StartData>>,
    group: u32,
) -> wry::Result<WebView> {
    let p = proxy.clone();
    let start = start.clone();
    let html = UI_HTML
        .replace("__MODE__", mode)
        .replace("__THEME__", &th.id)
        .replace("__I18N__", &i18n::script());
    WebViewBuilder::new_with_web_context(ctx)
        .with_html(html)
        .with_bounds(bounds)
        .with_visible(visible)
        .with_focused(mode == "bar")
        .with_devtools(cfg!(debug_assertions))
        .with_background_color(th.frame_rgba())
        .with_custom_protocol("what".into(), move |_id, req| start_page(&start, &req))
        .with_ipc_handler(move |req: Request<String>| {
            let raw = req.into_body();
            let _ = p.send_event(if group == 0 {
                UserEvent::Ui(raw)
            } else {
                UserEvent::GroupUi(group, raw)
            });
        })
        .with_navigation_handler(|u: String| !external(&u))
        .with_new_window_req_handler(|_u: String, _f: NewWindowFeatures| NewWindowResponse::Deny)
        .with_browser_extensions_enabled(true)
        .with_theme(web_theme(th.dark))
        .with_additional_browser_args(browser_args())
        .build_as_child(window)
}

impl App {
    fn size(&self) -> (f64, f64) {
        let s = self.window.inner_size().to_logical::<f64>(self.window.scale_factor());
        (s.width, s.height)
    }

    fn content_rect(&self) -> Rect {
        let (w, h) = self.size();
        if self.full.is_some() {
            return rect(0.0, 0.0, w, h);
        }
        let x = if self.side.is_some() { SIDE_W } else { 0.0 };
        rect(x, TOP_H, w - x, h - TOP_H)
    }

    fn set_full(&mut self, id: u32, on: bool) {
        use tao::platform::windows::WindowExtWindows;
        if on {
            if id != self.active || self.full == Some(id) {
                return;
            }
            self.close_popup();
            self.full = Some(id);
            self.window.set_undecorated_shadow(false);
            self.window.set_fullscreen(Some(Fullscreen::Borderless(None)));
            let _ = self.bar.set_visible(false);
            if let Some(side) = &self.side {
                let _ = side.set_visible(false);
            }
        } else {
            if self.full != Some(id) {
                return;
            }
            self.full = None;
            self.window.set_fullscreen(None);
            self.window.set_undecorated_shadow(!self.settings.frame_native);
            let _ = self.bar.set_visible(true);
            if let Some(side) = &self.side {
                let _ = side.set_visible(true);
            }
        }
        self.layout();
        if let Some(t) = self.tab(id) {
            let _ = t.view.focus();
        }
    }

    fn leave_full(&mut self) {
        let Some(id) = self.full else {
            return;
        };
        if let Some(t) = self.tab(id) {
            let _ = t
                .view
                .evaluate_script("if (document.fullscreenElement) document.exitFullscreen();");
        }
        self.set_full(id, false);
    }

    fn layout(&self) {
        let (w, _) = self.size();
        let _ = self.bar.set_bounds(rect(0.0, 0.0, w, TOP_H));
        if let Some(side) = &self.side {
            let _ = side.set_bounds(self.side_rect());
        }
        for t in self.tabs.iter().chain(self.spare.iter()) {
            let _ = t.view.set_bounds(self.content_rect());
        }
        if let Some(p) = &self.popup {
            let _ = p.view.set_bounds(self.popup_rect(p));
        }
        self.push_win();
        self.push_chrome();
    }

    fn popup_rect(&self, p: &Popup) -> Rect {
        let (w, h) = self.size();
        let (pw, ph) = match p.size {
            Some((pw, ph)) => (
                pw.clamp(80.0, 800.0).min(w - 16.0),
                ph.clamp(32.0, 600.0).min(h - TOP_H - 8.0),
            ),
            None => (340.0_f64.min(w - 16.0), 1.0),
        };
        let right = p.anchor.unwrap_or(w - 8.0).min(w - 8.0);
        rect((right - pw).max(8.0), TOP_H, pw, ph)
    }

    fn apply_memory(&self) {
        let minimized = self.window.is_minimized();
        for t in &self.tabs {
            let level = if !minimized && t.id == self.active {
                MemoryUsageLevel::Normal
            } else {
                MemoryUsageLevel::Low
            };
            let _ = t.view.set_memory_usage_level(level);
        }
        if let Some(s) = &self.spare {
            let _ = s.view.set_memory_usage_level(MemoryUsageLevel::Low);
        }
    }

    fn build_settings_tab(&mut self) -> Option<Tab> {
        let id = self.next_id;
        self.next_id += 1;
        let th = settings::palette(&self.settings);
        let bounds = self.content_rect();
        let start = self.start_html.clone();
        let (p, p_nav, p_new) = (self.proxy.clone(), self.proxy.clone(), self.proxy.clone());
        let built = WebViewBuilder::new_with_web_context(&mut self.ctx)
            .with_url(SETTINGS_URL)
            .with_bounds(bounds)
            .with_visible(false)
            .with_focused(false)
            .with_devtools(cfg!(debug_assertions))
            .with_background_color(th.rgba())
            .with_custom_protocol("what".into(), move |_id, req| start_page(&start, &req))
            .with_ipc_handler(move |req: Request<String>| {
                let _ = p.send_event(UserEvent::Ui(req.into_body()));
            })
            .with_navigation_handler(move |u: String| {
                if u.starts_with(SETTINGS_URL) {
                    return true;
                }
                if u.starts_with("http://") || u.starts_with("https://") {
                    let _ = p_nav.send_event(UserEvent::NewTab(u));
                }
                false
            })
            .with_new_window_req_handler(move |u: String, _f: NewWindowFeatures| {
                let _ = p_new.send_event(UserEvent::NewTab(u));
                NewWindowResponse::Deny
            })
            .with_browser_extensions_enabled(true)
            .with_theme(web_theme(th.dark))
            .with_additional_browser_args(browser_args())
            .build_as_child(&self.window);
        match built {
            Ok(view) => Some(Tab {
                id,
                view,
                title: "Réglages".into(),
                url: SETTINGS_URL.into(),
                loading: false,
                ghost: false,
                settings: true,
                key: String::new(),
                warn: None,
                alert: None,
                hidden_at: None,
                asleep: false,
                hot_since: None,
            }),
            Err(e) => {
                self.toast(&format!("Réglages impossibles à ouvrir : {e}"));
                None
            }
        }
    }

    fn settings_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.settings)
    }

    fn settings_active(&self) -> bool {
        self.active_tab().map(|t| t.settings).unwrap_or(false)
    }

    fn ctx_tab(&self) -> Option<&Tab> {
        match self.active_tab() {
            Some(t) if t.settings => self.prev_web.and_then(|id| self.tab(id)),
            other => other,
        }
    }

    fn ctx_url(&self) -> String {
        self.ctx_tab().map(|t| t.url.clone()).unwrap_or_default()
    }

    fn internal_page(input: &str) -> Option<&'static str> {
        let t = input.trim().to_lowercase();
        let rest = t
            .strip_prefix("what://")
            .or_else(|| t.strip_prefix("what:"))
            .or_else(|| t.strip_prefix(SETTINGS_URL))?;
        let rest = rest.trim_matches('/');
        Some(match rest {
            "favoris" | "favs" => "favs",
            "extensions" | "ext" => "ext",
            "telechargements" | "téléchargements" | "downloads" | "dl" => "dl",
            "coffre" | "mdp" | "passwords" => "coffre",
            "apparence" | "theme" | "thème" => "look",
            "gaming" | "jeux" | "games" => "gaming",
            "sauvegarde" | "sauvegardes" | "backup" => "backup",
            _ => "menu",
        })
    }

    fn tab(&self, id: u32) -> Option<&Tab> {
        if let Some(t) = self.tabs.iter().find(|t| t.id == id) {
            return Some(t);
        }
        self.detached.iter().find_map(|d| d.tabs.iter().find(|t| t.id == id))
    }

    fn tab_mut(&mut self, id: u32) -> Option<&mut Tab> {
        if self.tabs.iter().any(|t| t.id == id) {
            return self.tabs.iter_mut().find(|t| t.id == id);
        }
        self.detached.iter_mut().find_map(|d| d.tabs.iter_mut().find(|t| t.id == id))
    }

    fn group_of(&self, id: u32) -> u32 {
        if self.tabs.iter().any(|t| t.id == id) {
            return 0;
        }
        self.detached
            .iter()
            .find(|d| d.tabs.iter().any(|t| t.id == id))
            .map(|d| d.id)
            .unwrap_or(0)
    }

    fn with_group<R>(&mut self, group: u32, f: impl FnOnce(&mut App) -> R) -> R {
        if group == 0 {
            return f(self);
        }
        let Some(idx) = self.detached.iter().position(|d| d.id == group) else {
            return f(self);
        };
        std::mem::swap(&mut self.window, &mut self.detached[idx].window);
        std::mem::swap(&mut self.bar, &mut self.detached[idx].bar);
        std::mem::swap(&mut self.tabs, &mut self.detached[idx].tabs);
        std::mem::swap(&mut self.active, &mut self.detached[idx].active);
        std::mem::swap(&mut self.full, &mut self.detached[idx].full);
        std::mem::swap(&mut self.side, &mut self.detached[idx].side);
        std::mem::swap(&mut self.spare, &mut self.detached[idx].spare);
        std::mem::swap(&mut self.popup, &mut self.detached[idx].popup);
        let outer = self.current_group;
        self.current_group = group;
        let r = f(self);
        self.current_group = outer;
        std::mem::swap(&mut self.window, &mut self.detached[idx].window);
        std::mem::swap(&mut self.bar, &mut self.detached[idx].bar);
        std::mem::swap(&mut self.tabs, &mut self.detached[idx].tabs);
        std::mem::swap(&mut self.active, &mut self.detached[idx].active);
        std::mem::swap(&mut self.full, &mut self.detached[idx].full);
        std::mem::swap(&mut self.side, &mut self.detached[idx].side);
        std::mem::swap(&mut self.spare, &mut self.detached[idx].spare);
        std::mem::swap(&mut self.popup, &mut self.detached[idx].popup);
        r
    }

    fn active_tab(&self) -> Option<&Tab> {
        self.tab(self.active)
    }

    fn active_url(&self) -> String {
        self.active_tab().map(|t| t.url.clone()).unwrap_or_default()
    }

    fn active_site(&self) -> String {
        util::site_of_url(&self.active_url())
    }

    fn eval_active(&self, js: &str) {
        if let Some(t) = self.active_tab() {
            let _ = t.view.evaluate_script(js);
        }
    }

    fn open_tab(&mut self, url: &str, ghost: bool) {
        if let Some(page) = Self::internal_page(url) {
            self.set_panel(true, Some(page));
            return;
        }
        self.close_popup();
        let ready = if !ghost && url == START_URL {
            self.spare.take()
        } else {
            None
        };
        let tab = match ready {
            Some(mut t) => {
                let _ = t.view.set_bounds(self.content_rect());
                t.loading = false;
                Some(t)
            }
            None => self.build_tab(url, ghost),
        };
        if let Some(t) = tab {
            let id = t.id;
            let start = util::is_start(&t.url);
            self.tabs.push(t);
            if start {
                self.show_tab(id, false);
                self.focus_url();
            } else {
                self.select(id);
            }
        }
        if self.spare.is_none() {
            self.spare_at = Some(Instant::now() + Duration::from_millis(1200));
        }
    }

    fn make_spare(&mut self) {
        self.spare_at = None;
        if self.spare.is_some() || self.window.is_minimized() || self.exit_at.is_some() {
            return;
        }
        self.spare = self.build_tab(START_URL, false);
        if let Some(s) = &self.spare {
            let _ = s.view.set_memory_usage_level(MemoryUsageLevel::Low);
        }
    }

    fn build_tab(&mut self, url: &str, ghost: bool) -> Option<Tab> {
        let id = self.next_id;
        self.next_id += 1;
        let th = settings::palette(&self.settings);
        let bounds = self.content_rect();
        let start = self.start_html.clone();
        let key = format!("{:016x}{:016x}", rand::random::<u64>(), rand::random::<u64>());
        let content_js = content_script(&key, &self.page_cfg());
        let (p_ipc, p_title, p_load, p_nav, p_new) = (
            self.proxy.clone(),
            self.proxy.clone(),
            self.proxy.clone(),
            self.proxy.clone(),
            self.proxy.clone(),
        );

        let built = WebViewBuilder::new_with_web_context(&mut self.ctx)
            .with_url(url)
            .with_bounds(bounds)
            .with_visible(false)
            .with_focused(false)
            .with_devtools(true)
            .with_hotkeys_zoom(true)
            .with_general_autofill_enabled(false)
            .with_incognito(ghost)
            .with_background_color(th.rgba())
            .with_initialization_script(&content_js)
            .with_custom_protocol("what".into(), move |_id, req| start_page(&start, &req))
            .with_ipc_handler(move |req: Request<String>| {
                let body = req.into_body();
                if body.starts_with("{\"t\":\"post\"") {
                    if let Some(u) = serde_json::from_str::<Value>(&body)
                        .ok()
                        .and_then(|v| v["u"].as_str().map(String::from))
                    {
                        POSTS.with(|m| {
                            let mut m = m.borrow_mut();
                            m.retain(|_, t| t.elapsed() < Duration::from_secs(10));
                            m.insert(u, Instant::now());
                        });
                    }
                    return;
                }
                let _ = p_ipc.send_event(UserEvent::Page(id, body));
            })
            .with_document_title_changed_handler(move |t: String| {
                let _ = p_title.send_event(UserEvent::Title(id, t));
            })
            .with_on_page_load_handler(move |ev: PageLoadEvent, u: String| {
                let started = matches!(ev, PageLoadEvent::Started);
                let _ = p_load.send_event(UserEvent::Load(id, started, u));
            })
            .with_navigation_handler(move |u: String| {
                let passed = BYPASS.with(|b| b.borrow_mut().remove(&u));
                if looks_like_file(&u) && u.starts_with("http") && !passed {
                    let _ = p_nav.send_event(UserEvent::FileLink(id, u));
                    return false;
                }
                if !passed {
                    match nav_check(&u) {
                        NavCheck::Go => {}
                        NavCheck::Clean(c) => {
                            let _ = p_nav.send_event(UserEvent::NavClean(id, c));
                            return false;
                        }
                        NavCheck::Block(v) => {
                            let _ = p_nav.send_event(UserEvent::Phish(id, u, v));
                            return false;
                        }
                    }
                    if let Some(s) = https_up(id, &u) {
                        let _ = p_nav.send_event(UserEvent::NavClean(id, s));
                        return false;
                    }
                }
                let _ = p_nav.send_event(UserEvent::Nav(id, u));
                true
            })
            .with_new_window_req_handler(move |u: String, _f: NewWindowFeatures| {
                let _ = p_new.send_event(UserEvent::NewTab(u));
                NewWindowResponse::Deny
            })
            .with_browser_extensions_enabled(true)
            .with_theme(web_theme(th.dark))
            .with_additional_browser_args(browser_args())
            .build_as_child(&self.window);

        match built {
            Ok(view) => {
                hook_downloads(&view, &self.proxy);
                hook_fullscreen(&view, &self.proxy, id);
                hook_nav_done(&view, &self.proxy, id);
                apply_smartscreen(&view, self.settings.smartscreen);
                Some(Tab {
                    id,
                    view,
                    title: "Nouvel onglet".into(),
                    url: url.to_string(),
                    loading: true,
                    ghost,
                    settings: false,
                    key,
                    warn: None,
                    alert: None,
                    hidden_at: None,
                    asleep: false,
                    hot_since: None,
                })
            }
            Err(e) => {
                self.toast(&format!("Impossible d'ouvrir l'onglet : {e}"));
                None
            }
        }
    }

    fn select(&mut self, id: u32) {
        self.show_tab(id, true);
    }

    fn show_tab(&mut self, id: u32, focus: bool) {
        if self.tab(id).is_none() {
            return;
        }
        if self.full.is_some_and(|f| f != id) {
            self.leave_full();
        }
        self.active = id;
        if !self.tab(id).map(|t| t.settings).unwrap_or(false) {
            self.prev_web = Some(id);
        }
        self.close_popup();
        for t in &mut self.tabs {
            if t.id == id && t.asleep {
                t.asleep = false;
                resume_view(&t.view);
            }
            let _ = t.view.set_visible(t.id == id);
        }
        if focus {
            if let Some(t) = self.tab(id) {
                let _ = t.view.focus();
            }
        }
        self.apply_memory();
        self.sync();
    }

    fn close_tab(&mut self, id: u32) {
        let Some(i) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let was_active = self.tabs[i].id == self.active;
        if self.full == Some(id) {
            self.leave_full();
        }
        drop(self.tabs.remove(i));
        if self.tabs.is_empty() {
            self.open_tab(START_URL, false);
        } else if was_active {
            let j = i.min(self.tabs.len() - 1);
            let nid = self.tabs[j].id;
            self.select(nid);
        } else {
            self.sync_bar();
        }
        self.schedule_clean(Duration::from_secs(8));
    }

    fn take_tab_for_detach(&mut self, id: u32) -> Option<Tab> {
        let i = self.tabs.iter().position(|t| t.id == id)?;
        let was_active = self.tabs[i].id == self.active;
        if self.full == Some(id) {
            self.leave_full();
        }
        let tab = self.tabs.remove(i);
        if self.tabs.is_empty() {
            self.open_tab(START_URL, false);
        } else if was_active {
            let j = i.min(self.tabs.len() - 1);
            let nid = self.tabs[j].id;
            self.select(nid);
        } else {
            self.sync_bar();
        }
        Some(tab)
    }

    fn cycle(&mut self, step: i64) {
        if self.tabs.len() < 2 {
            return;
        }
        let i = self.tabs.iter().position(|t| t.id == self.active).unwrap_or(0) as i64;
        let n = self.tabs.len() as i64;
        let j = ((i + step) % n + n) % n;
        let id = self.tabs[j as usize].id;
        self.select(id);
    }

    fn focus_url(&self) {
        let _ = self.bar.focus();
        let _ = self.bar.evaluate_script("window.focusUrl && focusUrl()");
    }

    fn action(&mut self, a: &str) {
        match a {
            "newtab" => self.open_tab(START_URL, false),
            "ghosttab" => self.open_tab(START_URL, true),
            "closetab" => self.close_tab(self.active),
            "nexttab" => self.cycle(1),
            "prevtab" => self.cycle(-1),
            "focusurl" => self.focus_url(),
            "reload" => self.eval_active("location.reload()"),
            "back" => self.eval_active("history.back()"),
            "forward" => self.eval_active("history.forward()"),
            "panel" => self.toggle_panel(None),
            "fav" => self.toggle_fav(),
            "tasks" => self.set_panel(true, Some("tasks")),
            "quick" => self.quick_start(),
            "fullscreen" => {
                self.eval_active(
                    "if (document.fullscreenElement) document.exitFullscreen(); \
                     else document.documentElement.requestFullscreen().catch(function(){});",
                );
            }
            _ => {}
        }
    }

    fn go_text(&mut self, text: &str) {
        if let Some(page) = Self::internal_page(text) {
            self.set_panel(true, Some(page));
            return;
        }
        let url = util::resolve_input(text, settings::engine(&self.settings.engine).url);
        if self.settings_active() {
            self.open_tab(&url, false);
        } else if let Some(t) = self.active_tab() {
            let _ = t.view.load_url(&url);
            let _ = t.view.focus();
        }
    }

    fn quick_start(&self) {
        let _ = self.bar.focus();
        let _ = self.bar.evaluate_script("window.quickStart && quickStart()");
    }

    fn quick_show(&mut self, mut st: Value, x: f64, w: f64) {
        let (ww, _) = self.size();
        let w = w.clamp(240.0, (ww - x).max(240.0));
        self.quick_x = (x, w);
        st["theme"] = json!(self.settings.theme);
        st["vars"] = vars_json(&settings::palette(&self.settings).vars);
        st["frame"] = self.frame_json(x, TOP_H - 1.0);
        self.quick_js = format!("window.whatQuick && whatQuick({st})");
        if let Some(q) = &self.quick {
            let _ = q.evaluate_script(&self.quick_js);
            return;
        }
        let th = settings::palette(&self.settings);
        let rows = st["items"].as_array().map(|a| a.len()).unwrap_or(0) as f64;
        let h = (rows * 38.0 + 46.0).clamp(60.0, 460.0);
        if let Ok(v) = build_ui(
            &mut self.ctx,
            &self.window,
            "quick",
            &self.proxy,
            &th,
            rect(x, TOP_H - 1.0, w, h),
            true,
            &self.start_html,
            0,
        ) {
            self.quick = Some(v);
        }
    }

    fn calm_hogs(&mut self, rows: &[(u32, Option<u32>)], samples: &HashMap<u32, procs::Sample>) {
        if !self.settings.tab_sleep {
            return;
        }
        let now = Instant::now();
        let active = self.active;
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
        let limit = HOG_CORE_SHARE * 100.0 / cores;
        let active_pid = rows.iter().find(|r| r.0 == active).and_then(|r| r.1);
        for (id, pid) in rows {
            let hot = *id != active
                && pid.is_some()
                && *pid != active_pid
                && pid
                    .and_then(|p| samples.get(&p))
                    .and_then(|s| s.cpu)
                    .is_some_and(|c| c >= limit);
            let Some(t) = self.tabs.iter_mut().find(|t| t.id == *id) else {
                continue;
            };
            if !hot || t.asleep || t.settings || t.loading {
                t.hot_since = None;
                continue;
            }
            let since = *t.hot_since.get_or_insert(now);
            let hidden_long = t.hidden_at.is_some_and(|h| now.duration_since(h) >= HOG_HIDDEN);
            if hidden_long && now.duration_since(since) >= HOG_FOR && !playing_audio(&t.view) {
                t.asleep = suspend_view(&t.view);
                t.hot_since = None;
            }
        }
    }

    fn on_procs(&mut self, list: Option<Vec<(u32, i32, Vec<u32>)>>) {
        let Some(list) = list else {
            if let Some(t) = self.settings_tab() {
                let _ = t
                    .view
                    .evaluate_script("window.whatTasks && whatTasks({\"none\": true})");
            }
            return;
        };
        let mut by_frame: HashMap<u32, u32> = HashMap::new();
        for (pid, kind, frames) in &list {
            if *kind == 1 {
                for f in frames {
                    by_frame.insert(*f, *pid);
                }
            }
        }
        let pids: HashSet<u32> = list.iter().map(|x| x.0).collect();
        let mut samples: HashMap<u32, procs::Sample> = HashMap::new();
        for pid in &pids {
            if let Some(s) = self.meter.read(*pid) {
                samples.insert(*pid, s);
            }
        }
        self.meter.keep(&pids);
        let rows: Vec<(u32, Option<u32>)> = self
            .tabs
            .iter()
            .filter(|t| !t.settings)
            .map(|t| (t.id, frame_id(&t.view).and_then(|f| by_frame.get(&f).copied())))
            .collect();
        self.calm_hogs(&rows, &samples);
        if self.settings_tab().is_none() {
            return;
        }
        let mut share: HashMap<u32, usize> = HashMap::new();
        for (_, pid) in &rows {
            if let Some(p) = pid {
                *share.entry(*p).or_default() += 1;
            }
        }
        let used: HashSet<u32> = rows.iter().filter_map(|r| r.1).collect();
        let mb = |b: u64| (b as f64 / 1048576.0).round() as u64;
        let tabs: Vec<Value> = rows
            .iter()
            .filter_map(|(id, pid)| {
                let t = self.tab(*id)?;
                let s = pid.and_then(|p| samples.get(&p));
                let start = util::is_start(&t.url);
                Some(json!({
                    "id": t.id,
                    "title": if start { "Nouvel onglet" } else { t.title.as_str() },
                    "site": if start { String::new() } else { util::site_of_url(&t.url) },
                    "mem": s.map(|s| mb(s.mem)),
                    "cpu": s.and_then(|s| s.cpu).map(|c| (c * 10.0).round() / 10.0),
                    "shared": pid.and_then(|p| share.get(&p).copied()).unwrap_or(0),
                    "asleep": t.asleep,
                    "ghost": t.ghost,
                    "active": t.id == self.active,
                }))
            })
            .collect();
        let (mut wm, mut wc, mut tm, mut tc) = (0u64, 0f64, 0u64, 0f64);
        for (pid, s) in &samples {
            tm += s.mem;
            tc += s.cpu.unwrap_or(0.0);
            if !used.contains(pid) {
                wm += s.mem;
                wc += s.cpu.unwrap_or(0.0);
            }
        }
        let st = json!({
            "tabs": tabs,
            "what": { "mem": mb(wm), "cpu": (wc * 10.0).round() / 10.0 },
            "total": { "mem": mb(tm), "cpu": (tc * 10.0).round() / 10.0, "procs": samples.len() },
        });
        if let Some(t) = self.settings_tab() {
            let _ = t.view.evaluate_script(&format!("window.whatTasks && whatTasks({st})"));
        }
    }

    fn set_panel(&mut self, open: bool, page: Option<&str>) {
        self.close_popup();
        if !open {
            return;
        }
        if let Some(p) = page {
            self.panel_page = (self.panel_page.0 + 1, p.to_string());
        }
        let id = match self.settings_tab().map(|t| t.id) {
            Some(id) => id,
            None => {
                if page.is_none() {
                    self.panel_page = (self.panel_page.0 + 1, "menu".into());
                }
                let Some(t) = self.build_settings_tab() else {
                    return;
                };
                let id = t.id;
                self.tabs.push(t);
                id
            }
        };
        self.select(id);
    }

    fn toggle_panel(&mut self, page: Option<&str>) {
        if self.settings_active() {
            if let Some(back) = self.prev_web.filter(|id| self.tab(*id).is_some()) {
                self.select(back);
            }
        } else {
            self.set_panel(true, page);
        }
    }

    fn save_settings(&self) {
        self.settings.save(&self.paths.settings);
    }

    fn home_json(&self) -> Value {
        let favs: Vec<Value> = self
            .favs
            .list
            .iter()
            .filter(|f| f.home)
            .map(|f| json!({ "id": f.id, "name": f.name, "url": f.url, "icon": f.icon }))
            .collect();
        json!({
            "favs": favs,
            "dflt": !self.is_default && self.settings.default_ask,
            "discord": self.settings.discord_ask,
            "max": favs::MAX_HOME,
        })
    }

    fn start_views(&self) -> Vec<&WebView> {
        self.tabs
            .iter()
            .chain(self.spare.iter())
            .filter(|t| !t.settings && util::is_start(&t.url))
            .map(|t| &t.view)
            .collect()
    }

    fn refresh_start(&self, reload: bool) {
        let home = self.home_json();
        if let Ok(mut d) = self.start_html.write() {
            d.html = settings::render_start(&self.settings, &home);
            let pack = i18n::script();
            let theme = settings::palette(&self.settings).id;
            let ui = UI_HTML.replace("__THEME__", &theme).replace("__I18N__", &pack);
            d.ui_page = ui.replace("__MODE__", "panel");
            d.mail_page = ui.replace("__MODE__", "mailwin");
            let themes: Vec<&str> = UI_HTML
                .lines()
                .filter(|l| {
                    let t = l.trim_start();
                    (t.starts_with(":root") || t.starts_with("[data-theme=")) && t.contains("--frame")
                })
                .collect();
            let themes = themes.join("\n");
            d.music_page = MUSIC_HTML
                .replace("__THEMES__", &themes)
                .replace("__THEME__", &theme)
                .replace("__I18N__", &pack);
            d.alert_page = ALERT_HTML
                .replace("__THEMES__", &themes)
                .replace("__THEME__", &theme)
                .replace("__I18N__", &pack);
            let bg_key = format!("{}#{}", self.settings.bg_image, self.settings.bg_version);
            if bg_key != d.bg_key {
                d.bg_key = bg_key;
                d.bg = if self.settings.bg_image.is_empty() {
                    None
                } else {
                    let file = self.paths.root.join(&self.settings.bg_image);
                    let bytes = if self.settings.bg_is_video() {
                        None
                    } else {
                        fs::read(&file).ok().map(Arc::new)
                    };
                    Some((file, bytes))
                };
            }
            let logo_key = format!("{}#{}", self.settings.logo_image, self.settings.logo_version);
            if logo_key != d.logo_key {
                d.logo_key = logo_key;
                d.logo = if self.settings.logo_image.is_empty() {
                    None
                } else {
                    fs::read(self.paths.root.join(&self.settings.logo_image))
                        .ok()
                        .map(|b| (self.settings.logo_image.clone(), Arc::new(b)))
                };
            }
            d.sound_tab = (!self.settings.sound_tab.is_empty()).then(|| PathBuf::from(&self.settings.sound_tab));
            d.sound_key = (!self.settings.sound_key.is_empty()).then(|| PathBuf::from(&self.settings.sound_key));
        }
        let mut look = settings::start_look(&self.settings);
        if self.settings.auto_theme {
            let cover = self.cover_url();
            if !cover.is_empty() {
                look["img"] = json!(format!("/pochette?v={}", self.music.cover_v));
                look["video"] = json!(false);
                look["ui"] = json!(self.settings.ui_bg);
                look["blur"] = json!(14);
                look["dim"] = json!(30);
            }
        }
        let js = format!("window.whatLook && whatLook({look}); window.whatHome && whatHome({home})");
        for v in self.start_views() {
            let _ = v.evaluate_script(if reload { "location.reload()" } else { js.as_str() });
        }
    }

    fn favs_path(&self) -> PathBuf {
        self.paths.root.join("favoris.json")
    }

    fn icons_dir(&self) -> PathBuf {
        self.paths.root.join("icones")
    }

    fn save_favs(&mut self) {
        for icon in self.favs.prune() {
            let _ = fs::remove_file(self.icons_dir().join(icon));
        }
        let path = self.favs_path();
        self.favs.save(&path);
        self.refresh_start(false);
        self.sync();
    }

    fn fetch_icon(&mut self, id: u32) {
        let Some(f) = self.favs.get_mut(id) else {
            return;
        };
        f.tried = true;
        let url = f.url.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let _ = proxy.send_event(UserEvent::Icon(id, favs::fetch_icon(&url)));
        });
    }

    fn on_icon(&mut self, id: u32, icon: Option<(Vec<u8>, &'static str)>) {
        let dir = self.icons_dir();
        let Some(f) = self.favs.get_mut(id) else {
            return;
        };
        if let Some((bytes, ext)) = icon {
            let _ = fs::create_dir_all(&dir);
            let name = format!("{id}.{ext}");
            if fs::write(dir.join(&name), bytes).is_ok() {
                if !f.icon.is_empty() && f.icon != name {
                    let _ = fs::remove_file(dir.join(&f.icon));
                }
                f.icon = name;
            }
        }
        self.save_favs();
    }

    fn home_save(&mut self, id: u32, name: &str, url: &str) {
        let Some(url) = favs::normalize_url(url) else {
            self.toast("Adresse pas valide");
            return;
        };
        if id == 0 {
            if self.favs.home_count() >= favs::MAX_HOME {
                self.toast("L'accueil est plein");
                return;
            }
            let existing = self.favs.find_url(&url).map(|f| f.id);
            let id = match existing {
                Some(id) => {
                    if let Some(f) = self.favs.get_mut(id) {
                        f.home = true;
                        if !name.trim().is_empty() {
                            f.name = favs::clean_name(name, &url);
                        }
                    }
                    id
                }
                None => self.favs.add(name, &url, false, true),
            };
            let needs_icon = self.favs.get_mut(id).map(|f| f.icon.is_empty()).unwrap_or(false);
            if needs_icon {
                self.fetch_icon(id);
            }
        } else if let Some(f) = self.favs.get_mut(id) {
            let changed = f.url != url;
            f.name = favs::clean_name(name, &url);
            f.url = url;
            if changed {
                self.fetch_icon(id);
            }
        }
        self.save_favs();
    }

    fn toggle_fav(&mut self) {
        let Some(t) = self.ctx_tab() else {
            return;
        };
        if t.ghost || util::is_start(&t.url) {
            return;
        }
        let (url, title) = (t.url.clone(), t.title.clone());
        let existing = self.favs.find_url(&url).map(|f| (f.id, f.star));
        match existing {
            Some((id, true)) => {
                if let Some(f) = self.favs.get_mut(id) {
                    f.star = false;
                }
                self.toast("Retiré des favoris");
            }
            Some((id, false)) => {
                if let Some(f) = self.favs.get_mut(id) {
                    f.star = true;
                }
                self.toast("Ajouté aux favoris");
            }
            None => {
                let id = self.favs.add(&title, &url, true, false);
                self.fetch_icon(id);
                self.toast("Ajouté aux favoris");
            }
        }
        self.save_favs();
    }

    fn fav_state(&self, tab: Option<&Tab>) -> Value {
        let url = tab.map(|t| t.url.clone()).unwrap_or_default();
        let can = tab.map(|t| !t.ghost).unwrap_or(false) && !util::is_start(&url);
        let on = can && self.favs.find_url(&url).map(|f| f.star).unwrap_or(false);
        json!({ "can": can, "on": on })
    }

    fn set_default(&mut self) {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        if !defaut::register(&exe) {
            self.toast("Windows a refusé l'inscription de what");
        } else if defaut::open_settings() {
            self.toast("Dernier clic : « Définir par défaut » dans Paramètres");
        } else {
            self.toast("Ouvre Paramètres > Applications par défaut > what");
        }
    }

    fn recheck_default(&mut self) {
        let now = defaut::is_default();
        if now != self.is_default {
            self.is_default = now;
            if now {
                self.toast("what est ton navigateur par défaut");
            }
            self.refresh_start(false);
            self.sync_panel();
        }
    }

    fn on_stream(&mut self, on: bool, wanted: bool) {
        self.settings.anti_stream = on;
        self.save_settings();
        self.toast(if on {
            "Stream-proof activé : what est invisible en stream"
        } else if wanted {
            "Stream-proof impossible sur cette version de Windows"
        } else {
            "Stream-proof coupé"
        });
        self.sync_panel();
    }

    fn on_remote(&mut self, msg: &str) {
        if self.exit_at.is_some() {
            return;
        }
        self.window.set_visible(true);
        self.window.set_minimized(false);
        self.window.set_focus();
        let url = msg.trim();
        if url == instance::FOCUS {
            return;
        }
        if let Some(p) = theme_target(url) {
            self.import_theme(p);
            return;
        }
        if url.is_empty() {
            self.open_tab(START_URL, false);
        } else {
            self.open_tab(url, false);
        }
    }

    fn pick_logo(&mut self) {
        let Some(file) = rfd::FileDialog::new()
            .set_title(&i18n::tr("Logo de l'accueil"))
            .set_parent(&self.window)
            .add_filter(
                "Images",
                &["png", "jpg", "jpeg", "webp", "gif", "svg", "ico", "bmp", "avif"],
            )
            .pick_file()
        else {
            return;
        };
        let ext = file
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();
        let name = self.fresh_name("logo", &ext, self.settings.logo_version + 1);
        match fs::copy(&file, self.paths.root.join(&name)) {
            Ok(_) => {
                self.settings.logo_image = name;
                self.settings.logo_version += 1;
                self.save_settings();
                self.gc_looks();
                self.refresh_start(false);
                self.toast("Logo changé");
            }
            Err(e) => self.toast(&format!("Image impossible à copier : {e}")),
        }
        self.sync();
    }

    fn apply_theme(&mut self, save: bool) {
        let th = settings::palette(&self.settings);
        if save {
            self.save_settings();
        }
        let dark_changed = self.last_dark != Some(th.dark);
        self.last_dark = Some(th.dark);
        if dark_changed {
            self.window.set_theme(Some(window_theme(th.dark)));
            self.window.set_window_icon(star_icon(th.dark));
        }
        paint_titlebar(&self.window, &th);
        let mut views: Vec<&WebView> = vec![&self.bar];
        views.extend(self.side.iter());
        views.extend(self.tabs.iter().map(|t| &t.view));
        views.extend(self.spare.iter().map(|t| &t.view));
        for v in views {
            if dark_changed {
                let _ = v.set_theme(web_theme(th.dark));
            }
            let _ = v.set_background_color(th.rgba());
        }
        let _ = self.bar.set_background_color(th.frame_rgba());
        if let Some(side) = &self.side {
            let _ = side.set_background_color(th.frame_rgba());
        }
        if let Some(m) = &self.mail_win {
            if dark_changed {
                m.window.set_theme(Some(window_theme(th.dark)));
                m.window.set_window_icon(star_icon(th.dark));
                let _ = m.view.set_theme(web_theme(th.dark));
            }
            paint_titlebar(&m.window, &th);
            let _ = m.view.set_background_color(th.rgba());
        }
        if let Some(m) = &self.music.pop {
            if dark_changed {
                m.window.set_theme(Some(window_theme(th.dark)));
                m.window.set_window_icon(star_icon(th.dark));
                let _ = m.view.set_theme(web_theme(th.dark));
            }
            paint_titlebar(&m.window, &th);
            let _ = m.view.set_background_color(th.rgba());
        }
        self.refresh_start(false);
        self.sync();
        self.sync_music();
    }

    fn apply_lang(&mut self) {
        i18n::set(&i18n::resolve(&self.settings.lang));
        stream::relabel();
        self.update_presence();
        let th = settings::palette(&self.settings);
        let (w, _) = self.size();
        if let Ok(bar) = build_ui(
            &mut self.ctx,
            &self.window,
            "bar",
            &self.proxy,
            &th,
            rect(0.0, 0.0, w, TOP_H),
            true,
            &self.start_html,
            0,
        ) {
            self.bar = bar;
        }
        if self.side.is_some() {
            self.side = None;
            self.set_side(true);
        }
        self.refresh_start(true);
        if let Some(t) = self.settings_tab() {
            let _ = t.view.evaluate_script("location.reload()");
        }
        if let Some(m) = &self.mail_win {
            let _ = m.view.evaluate_script("location.reload()");
        }
        if let Some(m) = &self.music.pop {
            let _ = m.view.evaluate_script("location.reload()");
            m.window.set_title(&self.music_title());
        }
    }

    fn set_theme(&mut self, id: &str) {
        let mut left = false;
        self.settings.auto_theme = false;
        if settings::is_theme(id) {
            self.settings.theme = id.to_string();
            if self.settings.my_theme != 0 {
                self.settings.my_theme = 0;
                if let Some(b) = self.settings.base_look.take() {
                    self.settings.set_look(&b);
                }
                left = true;
            }
        }
        self.apply_theme(true);
        if left {
            self.gc_looks();
        }
    }

    fn fresh_name(&self, stem: &str, ext: &str, from: u64) -> String {
        let mut n = from.max(1);
        loop {
            let name = format!("{stem}-{n}.{ext}");
            if !self.paths.root.join(&name).exists() {
                return name;
            }
            n += 1;
        }
    }

    fn gc_looks(&self) {
        let keep = self.settings.look_files();
        let Ok(rd) = fs::read_dir(&self.paths.root) else {
            return;
        };
        let recent = SystemTime::now()
            .checked_sub(Duration::from_secs(120))
            .unwrap_or(SystemTime::UNIX_EPOCH);
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let ours = name.starts_with("fond-") || name.starts_with("logo.") || name.starts_with("logo-");
            if !ours || keep.contains(&name) || !e.path().is_file() {
                continue;
            }
            let fresh = e
                .metadata()
                .map(|m| {
                    let c = m.created().unwrap_or(SystemTime::UNIX_EPOCH);
                    let w = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                    c.max(w) > recent
                })
                .unwrap_or(true);
            if !fresh {
                let _ = fs::remove_file(e.path());
            }
        }
    }

    fn pick_background(&mut self) {
        let mut exts: Vec<&str> = vec!["png", "jpg", "jpeg", "webp", "gif", "bmp", "avif"];
        exts.extend(settings::VIDEO_EXTS);
        let Some(file) = rfd::FileDialog::new()
            .set_title(&i18n::tr("Image ou vidéo de fond"))
            .set_parent(&self.window)
            .add_filter(&i18n::tr("Images et vidéos"), &exts)
            .add_filter(&i18n::tr("Vidéos"), &settings::VIDEO_EXTS)
            .pick_file()
        else {
            return;
        };
        let ext = file
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();
        let name = self.fresh_name("fond", &ext, self.settings.bg_version + 1);
        let dest = self.paths.root.join(&name);
        let proxy = self.proxy.clone();
        if settings::is_video(&name) {
            self.toast("Copie de la vidéo…");
        }
        std::thread::spawn(move || {
            let r = fs::copy(&file, &dest).map(|_| name).map_err(|e| e.to_string());
            let _ = proxy.send_event(UserEvent::BgCopied(r));
        });
    }

    fn pick_sound(&mut self, which: &str) {
        let title = if which == "key" {
            i18n::tr("Son pour les touches")
        } else {
            i18n::tr("Son pour les onglets")
        };
        let Some(file) = rfd::FileDialog::new()
            .set_title(&title)
            .set_parent(&self.window)
            .add_filter(&i18n::tr("Sons et vidéos"), &["mp3", "wav", "ogg", "oga", "m4a", "flac", "webm", "mp4"])
            .pick_file()
        else {
            return;
        };
        let path = file.to_string_lossy().to_string();
        if which == "key" {
            self.settings.sound_key = path;
        } else {
            self.settings.sound_tab = path;
        }
        self.settings.sound_version += 1;
        self.save_settings();
        self.refresh_start(false);
        self.toast("Son appliqué");
        self.sync_panel();
    }

    fn on_bg_copied(&mut self, r: Result<String, String>) {
        match r {
            Ok(name) => {
                self.settings.bg_image = name;
                self.settings.bg_version += 1;
                self.save_settings();
                self.gc_looks();
                self.refresh_start(false);
                self.toast(if self.settings.bg_is_video() {
                    "Vidéo de fond appliquée"
                } else {
                    "Image de fond appliquée"
                });
            }
            Err(e) => self.toast(&format!("Fichier impossible à copier : {e}")),
        }
        self.sync();
    }

    fn close_popup(&mut self) {
        if let Some(p) = self.popup.take() {
            self.popup_closed = Some((p.ext, Instant::now()));
            self.sync_bar();
        }
    }

    fn toggle_popup(&mut self, folder: &str, anchor: Option<f64>) {
        if self.popup.as_ref().map(|p| p.ext == folder).unwrap_or(false) {
            self.close_popup();
            return;
        }
        if let Some((ext, at)) = &self.popup_closed {
            if ext == folder && at.elapsed() < Duration::from_millis(400) {
                self.popup_closed = None;
                return;
            }
        }
        self.close_popup();
        if self.settings_active() {
            if let Some(back) = self.prev_web.filter(|id| self.tab(*id).is_some()) {
                self.select(back);
            }
        }
        let list = extensions::installed(&self.paths.ext);
        let Some(e) = list.iter().find(|e| e.id == folder) else {
            return;
        };
        let page = if e.popup.is_empty() { &e.options } else { &e.popup };
        let Some(real) = ext_real_id(folder) else {
            self.toast("Extension pas encore chargée");
            return;
        };
        if page.is_empty() {
            self.toast("Cette extension n'a pas de menu");
            return;
        }
        let (url, title) = match self.active_tab() {
            Some(t) if !util::is_start(&t.url) => (t.url.clone(), t.title.clone()),
            _ => ("chrome://newtab/".to_string(), "Nouvel onglet".to_string()),
        };
        if let Some(t) = self.active_tab() {
            let _ = t.view.focus();
        }
        let init = format!(
            "window.__whatTab={};\n{}",
            json!({ "url": url, "title": title }),
            POPUP_JS
        );
        self.popup_seq += 1;
        let seq = self.popup_seq;
        let th = settings::palette(&self.settings);
        let url = format!("chrome-extension://{real}/{page}");
        let view = match self.build_popup(&url, &init, seq, &th) {
            Ok(v) => v,
            Err(e) => {
                self.toast(&format!("Impossible d'ouvrir l'extension : {e}"));
                return;
            }
        };
        let popup = Popup {
            seq,
            ext: folder.to_string(),
            view,
            anchor,
            size: None,
            born: Instant::now(),
        };
        let _ = popup.view.set_bounds(self.popup_rect(&popup));
        self.popup = Some(popup);
        self.sync_bar();
    }

    fn build_popup(&mut self, url: &str, init: &str, seq: u32, th: &settings::Palette) -> wry::Result<WebView> {
        let (w, _) = self.size();
        let (p, p_new) = (self.proxy.clone(), self.proxy.clone());
        WebViewBuilder::new_with_web_context(&mut self.ctx)
            .with_url(url)
            .with_bounds(rect(w - 348.0, TOP_H, 340.0, 1.0))
            .with_focused(false)
            .with_devtools(true)
            .with_background_color(th.rgba())
            .with_initialization_script(init)
            .with_ipc_handler(move |req: Request<String>| {
                let _ = p.send_event(UserEvent::Popup(seq, req.into_body()));
            })
            .with_new_window_req_handler(move |u: String, _f: NewWindowFeatures| {
                let _ = p_new.send_event(UserEvent::NewTab(u));
                NewWindowResponse::Deny
            })
            .with_browser_extensions_enabled(true)
            .with_theme(web_theme(th.dark))
            .with_additional_browser_args(browser_args())
            .build_as_child(&self.window)
            .inspect(|v| hook_downloads(v, &self.proxy))
    }

    fn on_popup(&mut self, seq: u32, raw: &str) {
        if self.popup.as_ref().map(|p| p.seq != seq).unwrap_or(true) {
            return;
        }
        let v: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
        let t = if raw == "close" {
            "close"
        } else {
            v["t"].as_str().unwrap_or("")
        };
        let url = v["url"].as_str().unwrap_or("").to_string();
        let ok_url =
            url.starts_with("https://") || url.starts_with("http://") || url.starts_with("chrome-extension://");
        match t {
            "close" => self.close_popup(),
            "size" => {
                let (w, h) = (v["w"].as_f64().unwrap_or(0.0), v["h"].as_f64().unwrap_or(0.0));
                if w >= 1.0 && h >= 1.0 {
                    self.set_popup_size(w, h);
                }
            }
            "reload" => self.eval_active("location.reload()"),
            "open" if ok_url => self.open_tab(&url, false),
            "nav" if ok_url => {
                if let Some(tab) = self.active_tab() {
                    let _ = tab.view.load_url(&url);
                }
            }
            "options" => {
                let ext = self.popup.as_ref().map(|p| p.ext.clone()).unwrap_or_default();
                self.close_popup();
                self.open_ext_options(&ext);
            }
            _ => {}
        }
    }

    fn set_popup_size(&mut self, w: f64, h: f64) {
        let Some(p) = self.popup.as_mut() else {
            return;
        };
        let first = p.size.is_none();
        p.size = Some((w, h));
        if let Some(p) = &self.popup {
            let _ = p.view.set_bounds(self.popup_rect(p));
            if first {
                let _ = p.view.focus();
            }
        }
    }

    fn popup_check(&mut self) {
        let late = self
            .popup
            .as_ref()
            .map(|p| p.size.is_none() && p.born.elapsed() >= Duration::from_millis(800))
            .unwrap_or(false);
        if late {
            self.set_popup_size(380.0, 520.0);
        }
    }

    fn open_ext_options(&mut self, id: &str) {
        let list = extensions::installed(&self.paths.ext);
        let Some(e) = list.iter().find(|e| e.id == id) else {
            return;
        };
        let page = if e.options.is_empty() { &e.popup } else { &e.options };
        match ext_real_id(id) {
            Some(real) if !page.is_empty() => {
                let url = format!("chrome-extension://{real}/{page}");
                self.set_panel(false, None);
                self.open_tab(&url, false);
            }
            _ => self.toast("Cette extension n'a pas cette page"),
        }
    }

    fn pinned_state(&self) -> Vec<Value> {
        let installed = extensions::installed(&self.paths.ext);
        let mut icons = self.ext_icons.borrow_mut();
        let mut out = Vec::new();
        for id in &self.settings.pinned_exts {
            let Some(e) = installed.iter().find(|e| &e.id == id) else {
                continue;
            };
            if self.settings.disabled_exts.contains(id) {
                continue;
            }
            let icon = icons
                .entry(id.clone())
                .or_insert_with(|| extensions::icon_data_url(&e.path).unwrap_or_default())
                .clone();
            let open = self.popup.as_ref().map(|p| &p.ext == id).unwrap_or(false);
            out.push(json!({ "id": id, "name": e.name, "icon": icon, "open": open }));
        }
        out
    }

    fn dl_dir(&self) -> PathBuf {
        let d = PathBuf::from(&self.settings.dl_dir);
        if !self.settings.dl_dir.is_empty() && d.is_dir() {
            d
        } else {
            util::downloads_dir()
        }
    }

    fn push_dl_cfg(&self) {
        let cfg = (self.settings.dl_ask, self.dl_dir());
        DL_CFG.with(|c| *c.borrow_mut() = cfg);
    }

    fn on_dl_ask(&mut self, id: u32, url: String, suggested: String) {
        self.diag(format!("moteur #{id} : départ {url} (proposé : {suggested})"));
        let name = dl_name(&url, &suggested);
        let start = self
            .last_dl_dir
            .clone()
            .filter(|d| d.is_dir())
            .unwrap_or_else(|| self.dl_dir());
        let picked = rfd::FileDialog::new()
            .set_title(&i18n::tr("Enregistrer sous"))
            .set_directory(&start)
            .set_file_name(name.as_str())
            .set_parent(&self.window)
            .save_file();
        if let Some(p) = &picked {
            self.last_dl_dir = p.parent().map(|d| d.to_path_buf());
        }
        match dl_answer(id, picked.as_deref()) {
            Some(path) => self.on_dl_started(id, url, path),
            None => self.toast("Téléchargement annulé"),
        }
    }

    fn on_dl_started(&mut self, id: u32, url: String, path: PathBuf) {
        self.diag(format!("moteur #{id} : {url} -> {}", path.display()));
        let shown = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let total = dl_bytes(id).map(|b| b.1).unwrap_or(0);
        self.downloads.retain(|d| d.id != id);
        self.downloads.insert(
            0,
            Download {
                id,
                url,
                path,
                reason: String::new(),
                checking: false,
                full_since: None,
                size: 0,
                total,
                state: 0,
                cancelled: false,
                direct: None,
                retried: false,
                tab: None,
            },
        );
        self.next_tick = self.next_tick.min(Instant::now() + Duration::from_millis(500));
        self.toast(&format!("Téléchargement : {shown}"));
        self.sync();
        self.on_dl_state(id);
    }

    fn diag(&mut self, line: String) {
        let t = self.started.elapsed().as_secs();
        self.dl_diag.push_back(format!("[{:02}:{:02}] {line}", t / 60, t % 60));
        while self.dl_diag.len() > 80 {
            self.dl_diag.pop_front();
        }
    }

    fn on_file_link(&mut self, tab: u32, url: String) {
        self.diag(format!("lien fichier intercepté : {url}"));
        let name = dl_name(&url, "");
        let path = if self.settings.dl_ask {
            let start = self
                .last_dl_dir
                .clone()
                .filter(|d| d.is_dir())
                .unwrap_or_else(|| self.dl_dir());
            let picked = rfd::FileDialog::new()
                .set_title(&i18n::tr("Enregistrer sous"))
                .set_directory(&start)
                .set_file_name(name.as_str())
                .set_parent(&self.window)
                .save_file();
            match picked {
                Some(p) => {
                    self.last_dl_dir = p.parent().map(|d| d.to_path_buf());
                    p
                }
                None => {
                    self.diag("annulé dans « Enregistrer sous »".into());
                    self.toast("Téléchargement annulé");
                    return;
                }
            }
        } else {
            let dir = self.dl_dir();
            let _ = fs::create_dir_all(&dir);
            unique_path(&dir.join(&name))
        };
        let id = NEXT_DL.with(|n| {
            let v = n.get();
            n.set(v + 1);
            v
        });
        self.downloads.insert(
            0,
            Download {
                id,
                url,
                path: path.clone(),
                reason: String::new(),
                checking: false,
                full_since: None,
                size: 0,
                total: 0,
                state: 0,
                cancelled: false,
                direct: None,
                retried: false,
                tab: Some(tab),
            },
        );
        self.toast(&format!(
            "Téléchargement : {}",
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        ));
        self.start_direct(id);
    }

    fn start_direct(&mut self, id: u32) {
        let Some(d) = self.downloads.iter_mut().find(|d| d.id == id) else {
            return;
        };
        if !d.url.starts_with("http") {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        d.direct = Some(stop.clone());
        d.retried = true;
        d.state = 0;
        d.reason.clear();
        d.checking = false;
        d.full_since = None;
        d.cancelled = false;
        d.size = 0;
        let (url, path) = (d.url.clone(), d.path.clone());
        direct_download(id, url.clone(), path.clone(), stop, self.proxy.clone());
        self.diag(format!("direct #{id} : {url} -> {}", path.display()));
        self.sync();
    }

    fn on_direct_progress(&mut self, id: u32, got: u64, total: u64) {
        if let Some(d) = self.downloads.iter_mut().find(|d| d.id == id && d.state == 0) {
            d.size = got;
            d.total = total;
        }
        self.sync();
    }

    fn on_direct_done(&mut self, id: u32, r: Result<u64, String>) {
        self.diag(format!(
            "direct #{id} : {}",
            match &r {
                Ok(n) => format!("fini ({n} octets)"),
                Err(e) => format!("échec : {e}"),
            }
        ));
        let engine = match &r {
            Err(e) if e != "annulé" => self
                .downloads
                .iter()
                .find(|d| d.id == id)
                .and_then(|d| d.tab.map(|t| (t, d.url.clone(), d.path.clone()))),
            _ => None,
        };
        if let Some((tab, url, path)) = engine {
            if let Some(t) = self.tab(tab) {
                DL_PRESET.with(|m| m.borrow_mut().insert(url.clone(), path));
                BYPASS.with(|b| b.borrow_mut().insert(url.clone()));
                let _ = t.view.load_url(&url);
                self.downloads.retain(|d| d.id != id);
                self.diag(format!("repasse par le moteur : {url}"));
                self.sync();
                return;
            }
        }
        let msg = {
            let Some(d) = self.downloads.iter_mut().find(|d| d.id == id) else {
                return;
            };
            d.direct = None;
            let name = d
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            match r {
                Ok(n) => {
                    d.state = 1;
                    d.size = n;
                    d.total = n;
                    format!("Téléchargé : {name}")
                }
                Err(e) if e == "annulé" => {
                    d.state = 3;
                    format!("Annulé : {name}")
                }
                Err(e) => {
                    d.state = 2;
                    d.reason = e;
                    format!("Échec ({}) : {name}", d.reason)
                }
            }
        };
        self.toast(&msg);
        self.sync();
    }

    fn on_dl_state(&mut self, id: u32) {
        let Some((state, path, got, why)) = dl_status(id) else {
            return;
        };
        if state == 0 {
            return;
        }
        self.diag(format!("moteur #{id} : état {state}, raison {why}, {got} octets"));
        if !self.downloads.iter().any(|d| d.id == id) {
            return;
        }
        DLS.with(|m| m.borrow_mut().remove(&id));
        if self.downloads.iter().any(|d| d.id == id && d.direct.is_some()) {
            return;
        }
        let auto = self
            .downloads
            .iter()
            .find(|d| d.id == id)
            .map(|d| {
                state == 2
                    && !d.cancelled
                    && !d.retried
                    && d.url.starts_with("http")
                    && !matches!(why, 20 | 22 | 26 | 27)
            })
            .unwrap_or(false);
        if auto {
            self.toast("Le téléchargement a coincé : what le refait lui-même");
            self.start_direct(id);
            return;
        }
        let msg = {
            let Some(d) = self.downloads.iter_mut().find(|d| d.id == id) else {
                return;
            };
            if !path.is_empty() {
                d.path = PathBuf::from(path);
            }
            d.state = if state == 1 {
                1
            } else if d.cancelled || why == 26 {
                3
            } else {
                2
            };
            d.checking = false;
            d.reason = if d.state == 2 {
                dl_reason(why).to_string()
            } else {
                String::new()
            };
            if d.state == 1 {
                d.size = fs::metadata(&d.path).map(|m| m.len()).unwrap_or(got);
                d.total = d.size;
            }
            let name = d
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            match d.state {
                1 => format!("Téléchargé : {name}"),
                3 => format!("Annulé : {name}"),
                _ => format!("Échec ({}) : {name}", d.reason),
            }
        };
        self.toast(&msg);
        self.sync();
    }

    fn poll_downloads(&mut self) -> bool {
        let mut changed = false;
        let stuck: Vec<u32> = self
            .downloads
            .iter()
            .filter(|d| {
                d.state == 0
                    && d.direct.is_none()
                    && !d.retried
                    && d.full_since
                        .map(|t| t.elapsed() > Duration::from_secs(12))
                        .unwrap_or(false)
            })
            .map(|d| d.id)
            .collect();
        for id in stuck {
            if let Some(d) = self.downloads.iter_mut().find(|d| d.id == id) {
                d.direct = Some(Arc::new(AtomicBool::new(false)));
            }
            dl_cancel(id);
            self.toast("Le téléchargement coince : what le refait lui-même");
            self.start_direct(id);
            changed = true;
        }
        for d in self.downloads.iter_mut().filter(|d| d.state == 0 && d.direct.is_none()) {
            if let Some((got, total)) = dl_bytes(d.id) {
                if got != d.size || total != d.total {
                    d.size = got;
                    d.total = total;
                    changed = true;
                }
                if total > 0 && got >= total {
                    let since = *d.full_since.get_or_insert_with(Instant::now);
                    if !d.checking && since.elapsed() > Duration::from_secs(4) {
                        d.checking = true;
                        changed = true;
                    }
                } else {
                    d.full_since = None;
                }
            }
        }
        changed
    }

    fn dl_summary(&self) -> Value {
        let running: Vec<&Download> = self.downloads.iter().filter(|d| d.state == 0).collect();
        let (got, total) = running.iter().fold((0u64, 0u64), |a, d| (a.0 + d.size, a.1 + d.total));
        let progress = if running.is_empty() || running.iter().any(|d| d.total == 0) {
            -1.0
        } else {
            (got as f64 / total.max(1) as f64).min(1.0)
        };
        json!({ "count": self.downloads.len(), "running": running.len(), "progress": progress })
    }

    fn dl_json(&self) -> Vec<Value> {
        self.downloads
            .iter()
            .map(|d| {
                json!({
                    "id": d.id,
                    "name": d.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                    "size": d.size,
                    "total": d.total,
                    "state": d.state,
                    "reason": d.reason,
                    "checking": d.checking,
                    "retry": d.state >= 2 && d.url.starts_with("http"),
                })
            })
            .collect()
    }

    fn dl_action(&mut self, cmd: &str, id: u32) {
        match cmd {
            "dl.clear" => self.downloads.retain(|d| d.state == 0),
            "dl.diag" => {
                let mut text = format!("what {} — détails des téléchargements\n", env!("CARGO_PKG_VERSION"));
                for l in &self.dl_diag {
                    text.push_str(l);
                    text.push('\n');
                }
                copy_text(&text, false);
                self.toast("Détails copiés : colle-les à d4rp");
            }
            "dl.retry" => {
                if self.downloads.iter().any(|d| d.id == id && d.state >= 2) {
                    self.start_direct(id);
                }
            }
            "dl.cancel" => {
                if let Some(d) = self.downloads.iter_mut().find(|d| d.id == id && d.state == 0) {
                    d.cancelled = true;
                    match &d.direct {
                        Some(stop) => stop.store(true, Ordering::Relaxed),
                        None => dl_cancel(id),
                    }
                }
            }
            "dl.remove" => self.downloads.retain(|d| d.id != id || d.state == 0),
            _ => {
                let Some(d) = self.downloads.iter().find(|d| d.id == id) else {
                    return;
                };
                if cmd == "dl.open" && d.state == 1 {
                    let _ = std::process::Command::new("explorer.exe").arg(&d.path).spawn();
                } else if cmd == "dl.show" {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("explorer.exe")
                        .raw_arg(format!("/select,\"{}\"", d.path.to_string_lossy()))
                        .spawn();
                }
            }
        }
        self.sync();
    }

    fn offer_logins(&mut self, tab_id: u32) {
        let warn = self.login_warn(tab_id);
        let Some(tab) = self.tab(tab_id) else { return };
        let site = util::site_of_url(&tab.view.url().unwrap_or_default());
        let mut list: Vec<Value> = Vec::new();
        let mut locked = false;
        if !tab.ghost && self.vault.exists() && !site.is_empty() {
            if self.vault.unlocked() {
                list = self
                    .vault
                    .entries
                    .iter()
                    .filter(|e| e.site == site)
                    .map(|e| json!({ "id": e.id, "user": e.user }))
                    .collect();
            } else {
                locked = self.vault.knows_site(&site);
            }
        }
        if list.is_empty() && !locked && warn.is_empty() {
            return;
        }
        let js = format!(
            "window.__whatOffer && __whatOffer({}, {locked}, {})",
            Value::Array(list),
            Value::String(warn)
        );
        let _ = tab.view.evaluate_script(&js);
    }

    fn fill_from(&mut self, tab_id: u32, entry: u64) {
        let Some(tab) = self.tab(tab_id) else { return };
        let site = util::site_of_url(&tab.view.url().unwrap_or_default());
        if let Some(e) = self.vault.get(entry) {
            if !site.is_empty() && e.site == site {
                let js = FILL_JS
                    .replace("__USER__", &json!(e.user).to_string())
                    .replace("__PASS__", &json!(e.pass).to_string());
                let _ = tab.view.evaluate_script(&js);
            }
        }
        self.vault.touch();
    }

    fn set_keep(&mut self, site: &str, keep: bool) {
        let site = util::site_of_host(site);
        if site.is_empty() {
            return;
        }
        if keep {
            self.settings.kept.insert(site.clone());
            self.toast(&format!("Tu restes connecté sur {site}"));
        } else {
            self.settings.kept.remove(&site);
            self.toast(&format!("{site} sera effacé quand tu fermeras ses onglets"));
            self.schedule_clean(Duration::from_secs(5));
        }
        self.save_settings();
        self.sync();
    }

    fn open_sites(&self) -> BTreeSet<String> {
        self.tabs
            .iter()
            .filter(|t| !t.ghost)
            .map(|t| util::site_of_url(&t.url))
            .filter(|s| !s.is_empty())
            .collect()
    }

    fn schedule_clean(&mut self, after: Duration) {
        if self.settings.autoclean && self.clean_at.is_none() && self.exit_at.is_none() {
            self.clean_at = Some(Instant::now() + after);
        }
    }

    fn clean(&mut self, everything: bool, only: Option<String>) -> usize {
        let open = if everything || only.is_some() {
            BTreeSet::new()
        } else {
            self.open_sites()
        };
        let kept = if only.is_some() {
            BTreeSet::new()
        } else {
            self.settings.kept.clone()
        };
        let wanted = |site: &str| -> bool {
            match &only {
                Some(o) => site == o,
                None => !open.contains(site) && !kept.contains(site),
            }
        };
        let mut removed: BTreeSet<String> = BTreeSet::new();
        if let Ok(cookies) = self.bar.cookies() {
            for c in cookies.iter() {
                let site = util::site_of_host(c.domain().unwrap_or(""));
                if site.is_empty() || !wanted(&site) {
                    continue;
                }
                if self.bar.delete_cookie(c).is_ok() {
                    removed.insert(site);
                }
            }
        }
        let origins: Vec<String> = self.seen.iter().cloned().collect();
        for o in origins {
            let site = util::site_of_url(&o);
            if site.is_empty() || !wanted(&site) {
                continue;
            }
            cdp(
                &self.bar,
                "Storage.clearDataForOrigin",
                &json!({ "origin": o, "storageTypes": "all" }).to_string(),
            );
            self.seen.remove(&o);
            removed.insert(site);
        }
        if let Some(o) = &only {
            for origin in [
                format!("https://{o}"),
                format!("https://www.{o}"),
                format!("http://{o}"),
            ] {
                cdp(
                    &self.bar,
                    "Storage.clearDataForOrigin",
                    &json!({ "origin": origin, "storageTypes": "all" }).to_string(),
                );
            }
        }
        self.seen_dirty = true;
        removed.len()
    }

    fn save_seen(&mut self) {
        if let Ok(s) = serde_json::to_string(&self.seen) {
            let _ = fs::write(&self.paths.seen, s);
        }
        self.seen_dirty = false;
    }

    fn note_origin(&mut self, id: u32, url: &str) {
        if self.tab(id).map(|t| t.ghost).unwrap_or(true) {
            return;
        }
        if let Some(o) = util::origin_of_url(url) {
            if self.seen.insert(o) {
                self.seen_dirty = true;
            }
        }
    }

    fn hide_to_tray(&mut self) {
        if self.exit_at.is_some() {
            return;
        }
        self.window.set_visible(false);
    }

    fn on_tray(&mut self, show: bool) {
        if show {
            self.window.set_minimized(false);
            self.window.set_visible(true);
            self.window.set_focus();
        } else {
            self.begin_exit(false);
        }
    }

    fn begin_exit(&mut self, restart: bool) {
        if self.exit_at.is_some() {
            return;
        }
        tray::remove();
        if let Some(t) = self.mail.token.take() {
            std::thread::spawn(move || mail::delete(&t));
        }
        if self.upd.phase == Phase::Ready {
            if let Some(f) = self.upd.found.clone() {
                if update::apply(&self.exe_path).is_ok() {
                    self.settings.update_done = f.version;
                    self.save_settings();
                }
            }
        }
        self.restart = restart;
        self.window.set_visible(false);
        self.tabs.clear();
        self.clean_at = None;
        self.clean(true, None);
        cdp(&self.bar, "Network.clearBrowserCache", "{}");
        self.save_seen();
        self.vault.lock();
        let _ = self.audio_tx.send(audio::Msg::Reset);
        self.exit_at = Some(Instant::now() + Duration::from_millis(900));
    }

    fn after_unlock(&mut self, r: Result<(), String>) {
        match r {
            Ok(()) => {
                self.vault_error = None;
                let mut back = None;
                if self.pending_save {
                    self.save_pending_login();
                    back = self.prev_web;
                }
                if let Some(tab) = self.offer_tab.take() {
                    back = Some(tab);
                    if self.settings_active() {
                        self.select(tab);
                    }
                    self.offer_logins(tab);
                }
                if let Some(b) = back {
                    if self.settings_active() && self.tab(b).is_some() {
                        self.select(b);
                    }
                }
            }
            Err(e) => self.vault_error = Some(e),
        }
        self.sync();
    }

    fn save_pending_login(&mut self) {
        self.pending_save = false;
        let update = std::mem::take(&mut self.pending_update);
        if let Some((site, user, pass)) = self.pending_login.take() {
            match self.vault.add(&site, &user, &pass) {
                Ok(()) => {
                    let kept = self.keep_sites(std::slice::from_ref(&site));
                    self.toast(&format!(
                        "{} pour {site}{}",
                        if update {
                            "Mot de passe mis à jour"
                        } else {
                            "Mot de passe enregistré"
                        },
                        if kept > 0 { " · connexion gardée" } else { "" }
                    ));
                }
                Err(e) => self.toast(&e),
            }
        }
        self.sync();
    }

    fn keep_sites(&mut self, sites: &[String]) -> usize {
        let mut n = 0;
        for s in sites {
            if !s.is_empty() && self.settings.kept.insert(s.clone()) {
                n += 1;
            }
        }
        if n > 0 {
            self.save_settings();
        }
        n
    }

    fn export_passwords(&mut self) {
        if !self.vault.unlocked() {
            self.set_panel(true, Some("coffre"));
            return;
        }
        let Some(file) = rfd::FileDialog::new()
            .set_title(&i18n::tr("Exporter les mots de passe"))
            .set_parent(&self.window)
            .set_file_name("what-mots-de-passe.csv")
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            return;
        };
        fn field(s: &str) -> String {
            if s.contains([',', '"', '\n', '\r']) {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.to_string()
            }
        }
        let mut out = String::from("name,url,username,password\r\n");
        for e in &self.vault.entries {
            out.push_str(&field(&e.site));
            out.push(',');
            out.push_str(&field(&format!("https://{}/", e.site)));
            out.push(',');
            out.push_str(&field(&e.user));
            out.push(',');
            out.push_str(&field(&e.pass));
            out.push_str("\r\n");
        }
        match fs::write(&file, out) {
            Ok(()) => {
                self.vault_error = None;
                self.toast(&format!(
                    "{} mot{} de passe exporté{} — fichier en clair, à garder quelque part de sûr",
                    self.vault.entries.len(),
                    plural(self.vault.entries.len()),
                    plural(self.vault.entries.len())
                ));
            }
            Err(e) => self.vault_error = Some(format!("Écriture impossible : {e}")),
        }
        self.vault.touch();
        self.sync();
    }

    fn import_passwords(&mut self) {
        if !self.vault.unlocked() {
            self.set_panel(true, Some("coffre"));
            return;
        }
        let Some(file) = rfd::FileDialog::new()
            .set_title(&i18n::tr("Importer des mots de passe"))
            .set_parent(&self.window)
            .add_filter(&i18n::tr("Mots de passe (CSV, TXT)"), &["csv", "txt", "tsv"])
            .add_filter(&i18n::tr("Tous les fichiers"), &["*"])
            .pick_file()
        else {
            return;
        };
        let bytes = match fs::read(&file) {
            Ok(b) if b.len() <= 20 * 1024 * 1024 => b,
            Ok(_) => {
                self.vault_error = Some("Fichier trop gros (20 Mo maximum).".into());
                self.sync();
                return;
            }
            Err(e) => {
                self.vault_error = Some(format!("Fichier illisible : {e}"));
                self.sync();
                return;
            }
        };
        let text = if bytes.starts_with(&[0xff, 0xfe]) {
            let u: Vec<u16> = bytes[2..]
                .chunks(2)
                .map(|c| u16::from_le_bytes([c[0], *c.get(1).unwrap_or(&0)]))
                .collect();
            String::from_utf16_lossy(&u)
        } else {
            String::from_utf8_lossy(&bytes).into_owned()
        };
        let parsed = import::parse(&text, &site_from_input);
        if parsed.items.is_empty() {
            self.vault_error = Some(
                "Aucun mot de passe trouvé. Il faut un export CSV (Chrome, Firefox, Edge, Bitwarden...) ou un .txt avec une ligne par compte : site ; identifiant ; mot de passe."
                    .into(),
            );
            self.import_note = None;
            self.sync();
            return;
        }
        match self.vault.add_many(&parsed.items) {
            Ok((added, updated)) => {
                self.vault_error = None;
                let mut sites: Vec<String> = parsed.items.iter().map(|i| i.0.clone()).collect();
                sites.sort();
                sites.dedup();
                self.keep_sites(&sites);
                let mut msg = format!("{added} mot{} de passe importé{}", plural(added), plural(added));
                if updated > 0 {
                    msg += &format!(" · {updated} mis à jour");
                }
                let same = parsed.items.len() - added - updated;
                if same > 0 {
                    msg += &format!(" · {same} déjà là");
                }
                if parsed.skipped > 0 {
                    msg += &format!(
                        " · {} ligne{} ignorée{}",
                        parsed.skipped,
                        plural(parsed.skipped),
                        plural(parsed.skipped)
                    );
                }
                msg += &format!(". Connexion gardée sur {} site{}.", sites.len(), plural(sites.len()));
                self.toast(&format!("{} mots de passe dans le coffre", self.vault.entries.len()));
                self.import_note = Some((msg, file));
            }
            Err(e) => self.vault_error = Some(e),
        }
        self.sync();
    }

    fn vault_op(&mut self, v: &Value) {
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let id = v["id"].as_u64().unwrap_or(0);
        match v["cmd"].as_str().unwrap_or("") {
            "vault.create" => {
                let r = self.vault.create(&s("pass"));
                self.after_unlock(r);
            }
            "vault.unlock" => {
                let r = self.vault.unlock(&s("pass"));
                self.after_unlock(r);
            }
            "vault.lock" => {
                self.vault.lock();
                self.sync();
            }
            "vault.change" => {
                match self.vault.change_pass(&s("old"), &s("pass")) {
                    Ok(()) => {
                        self.vault_error = None;
                        self.toast("Mot de passe maître changé");
                    }
                    Err(e) => self.vault_error = Some(e),
                }
                self.sync();
            }
            "vault.bind" => {
                let on = v["on"].as_bool().unwrap_or(false);
                match self.vault.set_bound(&s("pass"), on) {
                    Ok(()) => {
                        self.vault_error = None;
                        self.toast(if on {
                            "Coffre lié à ce PC"
                        } else {
                            "Coffre détaché de ce PC"
                        });
                    }
                    Err(e) => self.vault_error = Some(e),
                }
                self.sync();
            }
            "vault.lockmin" => {
                self.settings.vault_lock_min = v["min"].as_u64().unwrap_or(10).clamp(1, 120) as u32;
                self.save_settings();
                self.sync_panel();
            }
            "vault.lockhidden" => {
                self.settings.vault_lock_hidden = v["on"].as_bool().unwrap_or(false);
                self.save_settings();
                self.sync_panel();
            }
            "vault.add" => {
                let site = site_from_input(&s("site"));
                if site.is_empty() {
                    self.vault_error = Some("Site pas valide (ex : discord.com).".into());
                } else {
                    match self.vault.add(&site, &s("user"), &s("pass")) {
                        Ok(()) => {
                            self.vault_error = None;
                            let kept = self.keep_sites(std::slice::from_ref(&site));
                            self.toast(if kept > 0 {
                                "Enregistré · connexion gardée"
                            } else {
                                "Enregistré"
                            });
                        }
                        Err(e) => self.vault_error = Some(e),
                    }
                }
                self.sync();
            }
            "vault.import" => self.import_passwords(),
            "vault.export" => self.export_passwords(),
            "vault.importdel" => {
                if let Some((_, file)) = self.import_note.take() {
                    match fs::remove_file(&file) {
                        Ok(()) => self.toast("Fichier supprimé"),
                        Err(e) => self.toast(&format!("Suppression impossible : {e}")),
                    }
                }
                self.sync();
            }
            "vault.importok" => {
                self.import_note = None;
                self.sync();
            }
            "vault.del" => {
                if let Err(e) = self.vault.remove(id) {
                    self.vault_error = Some(e);
                }
                self.sync();
            }
            "vault.reveal" => {
                if let Some(e) = self.vault.get(id) {
                    let js = format!("window.whatReveal && whatReveal({id}, {})", json!(e.pass));
                    if let Some(t) = self.settings_tab() {
                        let _ = t.view.evaluate_script(&js);
                    }
                }
                self.vault.touch();
            }
            "vault.copy" => {
                if let Some(e) = self.vault.get(id) {
                    if s("what") == "user" {
                        copy_text(&e.user, false);
                        self.toast("Identifiant copié");
                    } else {
                        copy_text(&e.pass, true);
                        self.toast("Mot de passe copié (effacé dans 30 s)");
                    }
                }
                self.vault.touch();
            }
            "vault.fill" => {
                let target = self.ctx_tab().map(|t| t.id);
                let site = util::site_of_url(&self.ctx_url());
                let mut msg = "Ce mot de passe n'est pas pour ce site".to_string();
                if let (Some(e), Some(tid)) = (self.vault.get(id), target) {
                    if !site.is_empty() && e.site == site {
                        let js = FILL_JS
                            .replace("__USER__", &json!(e.user).to_string())
                            .replace("__PASS__", &json!(e.pass).to_string());
                        if let Some(t) = self.tab(tid) {
                            let _ = t.view.evaluate_script(&js);
                        }
                        msg = "Rempli".to_string();
                    }
                }
                self.vault.touch();
                self.toast(&msg);
                if let Some(tid) = target {
                    if tid != self.active {
                        self.select(tid);
                    } else if let Some(t) = self.tab(tid) {
                        let _ = t.view.focus();
                    }
                }
            }
            "login.save" => {
                if self.vault.unlocked() {
                    self.save_pending_login();
                } else {
                    self.pending_save = true;
                    self.set_panel(true, Some("coffre"));
                }
            }
            "login.dismiss" => {
                self.pending_login = None;
                self.pending_save = false;
                self.sync();
            }
            "login.never" => {
                if let Some((site, _, _)) = self.pending_login.take() {
                    self.settings.never_save.push(site.clone());
                    self.save_settings();
                    self.toast(&format!("what ne proposera plus d'enregistrer sur {site}"));
                }
                self.pending_save = false;
                self.sync();
            }
            "login.neverdel" => {
                let site = s("site");
                self.settings.never_save.retain(|x| *x != site);
                self.save_settings();
                self.sync();
            }
            _ => {}
        }
    }

    fn install_exts(&mut self, ids: Vec<String>) {
        if self.ext_busy || ids.is_empty() {
            return;
        }
        self.ext_busy = true;
        self.ext_msg = "Téléchargement...".into();
        self.sync_panel();
        let dir = self.paths.ext.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let n = ids.len();
            for (i, id) in ids.into_iter().enumerate() {
                let r = extensions::install(&id, &dir).map(|p| p.to_string_lossy().to_string());
                let _ = proxy.send_event(UserEvent::ExtDone(r, i + 1 == n));
            }
        });
    }

    fn on_ext_done(&mut self, r: Result<String, String>, last: bool) {
        match r {
            Ok(path) => {
                let p = Path::new(&path);
                let folder = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.settings.disabled_exts.remove(&folder);
                self.save_settings();
                if let Some(list) = self.settings.ext_sites.get(&folder) {
                    let _ = extensions::set_sites(p, Some(list.as_slice()));
                }
                remove_ext_live(&folder);
                if load_extension(&self.bar, &folder, p, true, &self.proxy) {
                    self.ext_msg = "Extension ajoutée et active. Recharge les pages déjà ouvertes.".into();
                } else {
                    self.ext_msg = "Extension ajoutée. Redémarre what pour l'activer.".into();
                    self.needs_restart = true;
                }
            }
            Err(e) => self.ext_msg = format!("Échec : {e}"),
        }
        if last {
            self.ext_busy = false;
        }
        self.refresh_ext_detail();
        let msg = self.ext_msg.clone();
        self.toast(&msg);
        self.sync_panel();
    }

    fn on_user(&mut self, ev: UserEvent) {
        match ev {
            UserEvent::Ui(raw) => self.on_ui(&raw),
            UserEvent::GroupUi(g, raw) => self.with_group(g, |app| app.on_ui(&raw)),
            UserEvent::Page(id, raw) => {
                let g = self.group_of(id);
                self.with_group(g, |app| app.on_page(id, &raw));
            }
            UserEvent::Title(id, title) => {
                let g = self.group_of(id);
                self.with_group(g, |app| {
                    if let Some(t) = app.tab_mut(id) {
                        t.title = title;
                    }
                    app.sync_bar();
                });
            }
            UserEvent::Load(id, started, url) => {
                self.note_origin(id, &url);
                let g = self.group_of(id);
                self.with_group(g, |app| {
                    if let Some(t) = app.tab_mut(id) {
                        t.loading = started;
                        if started && util::site_of_url(&url) != util::site_of_url(&t.url) {
                            t.warn = None;
                        }
                        if !url.is_empty() {
                            t.url = url;
                        }
                    }
                    if !started {
                        app.code_again(id);
                    }
                    app.sync_bar();
                });
            }
            UserEvent::Nav(id, url) => {
                self.note_origin(id, &url);
                let old = self.tab(id).map(|t| util::site_of_url(&t.url)).unwrap_or_default();
                if !old.is_empty() && util::site_of_url(&url) != old {
                    self.schedule_clean(Duration::from_secs(20));
                }
            }
            UserEvent::NewTab(url) => {
                if looks_like_file(&url) && !self.settings_active() {
                    if let Some(t) = self.active_tab() {
                        let _ = t.view.load_url(&url);
                        return;
                    }
                }
                let ghost = self.active_tab().map(|t| t.ghost).unwrap_or(false);
                self.open_tab(&url, ghost);
            }
            UserEvent::ExtDone(r, last) => self.on_ext_done(r, last),
            UserEvent::GameIcon(id, icon) => self.on_game_icon(id, icon),
            UserEvent::ExtUpdate(id, r, last) => self.on_ext_update(id, r, last),
            UserEvent::BackupDone(kind, r) => self.on_backup_done(kind, r),
            UserEvent::FullScreen(id, on) => {
                let g = self.group_of(id);
                self.with_group(g, |app| app.set_full(id, on));
            }
            UserEvent::UpdChecked(r) => self.on_upd_checked(r),
            UserEvent::UpdProgress(got, total) => {
                let before = self.upd.pct();
                self.upd.got = got;
                self.upd.total = total;
                if self.upd.pct() != before {
                    self.sync();
                }
            }
            UserEvent::UpdDone(r) => self.on_upd_done(r),
            UserEvent::MailCreated(r) => self.on_mail_created(r),
            UserEvent::Media(now, sources) => self.on_media(now, sources),
            UserEvent::Bars(v) => self.on_bars(v),
            UserEvent::Mix(m) => self.on_mix(m),
            UserEvent::Discord(l) => {
                self.rpc_link = l;
                self.sync_panel();
            }
            UserEvent::MailInbox(t, r) => self.on_mail_inbox(t, r),
            UserEvent::MailMessage(t, r) => self.on_mail_message(t, r),
            UserEvent::MailRender(t, id, r) => self.on_mail_render(t, id, r),
            UserEvent::Audio(list, def) => {
                self.audio_list = list;
                self.audio_default = def;
                self.sync_panel();
            }
            UserEvent::AudioAdopt(dev) => {
                self.settings.audio_device = dev;
                self.save_settings();
                self.sync_panel();
            }
            UserEvent::ExtFound(q, r) => {
                if q == self.ext_query {
                    self.ext_searching = false;
                    self.ext_found = Some(r);
                    self.sync_panel();
                }
            }
            UserEvent::ExtsChanged => self.sync(),
            UserEvent::DlAsk(id, url, suggested) => self.on_dl_ask(id, url, suggested),
            UserEvent::DlStarted(id, url, path) => self.on_dl_started(id, url, path),
            UserEvent::FileLink(tab, url) => self.on_file_link(tab, url),
            UserEvent::DirectProgress(id, got, total) => self.on_direct_progress(id, got, total),
            UserEvent::DirectDone(id, r) => self.on_direct_done(id, r),
            UserEvent::DlState(id) => self.on_dl_state(id),
            UserEvent::Popup(seq, msg) => self.on_popup(seq, &msg),
            UserEvent::Remote(msg) => self.on_remote(&msg),
            UserEvent::Icon(id, icon) => self.on_icon(id, icon),
            UserEvent::BgCopied(r) => self.on_bg_copied(r),
            UserEvent::ThemeSaved(r) => self.on_theme_saved(r),
            UserEvent::ThemeLoaded(r) => self.on_theme_loaded(r),
            UserEvent::Stream(on) => self.on_stream(on, true),
            UserEvent::Tray(show) => self.on_tray(show),
            UserEvent::NavClean(id, url) => {
                if let Some(t) = self.tab(id) {
                    let _ = t.view.load_url(&url);
                }
            }
            UserEvent::Procs(list) => self.on_procs(list),
            UserEvent::NavDone(id, ok, status) => {
                if let Some(http) = https_done(id, ok, status) {
                    if let Some(t) = self.tab(id) {
                        BYPASS.with(|b| b.borrow_mut().insert(http.clone()));
                        let _ = t.view.load_url(&http);
                    }
                }
            }
            UserEvent::Phish(id, url, v) => self.on_phish(id, url, v),
            UserEvent::DlDanger(id, url, sug, why) => self.on_dl_danger(id, url, sug, why),
            UserEvent::GuardList(set, done) => self.on_guard_list(set, done),
        }
    }

    fn on_page(&mut self, id: u32, raw: &str) {
        let v: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
        match v["t"].as_str().unwrap_or("") {
            "key" => {
                let a = v["a"].as_str().unwrap_or("").to_string();
                self.action(&a);
            }
            "loginuser" => {
                let Some(tab) = self.tab(id) else { return };
                if tab.ghost {
                    return;
                }
                let site = util::site_of_url(&tab.view.url().unwrap_or_default());
                let user: String = v["user"].as_str().unwrap_or("").trim().chars().take(256).collect();
                if !site.is_empty() && !user.is_empty() {
                    self.step_user = Some((id, site, user, Instant::now()));
                }
            }
            "login" => {
                let Some(tab) = self.tab(id) else { return };
                if tab.ghost {
                    return;
                }
                let site = util::site_of_url(&tab.view.url().unwrap_or_default());
                let mut user: String = v["user"].as_str().unwrap_or("").trim().chars().take(256).collect();
                let pass: String = v["pass"].as_str().unwrap_or("").chars().take(512).collect();
                if site.is_empty() || pass.is_empty() || self.settings.never_save.contains(&site) {
                    return;
                }
                if user.is_empty() {
                    if let Some((t, s2, u, at)) = &self.step_user {
                        if *t == id && *s2 == site && at.elapsed() < Duration::from_secs(600) {
                            user = u.clone();
                        }
                    }
                }
                let status = self.vault.login_status(&site, &user, &pass);
                if status == vault::Login::Known {
                    return;
                }
                self.pending_update = status == vault::Login::Changed;
                self.pending_login = Some((site, user, pass));
                self.sync();
            }
            "suggest" => {
                let from_start = self
                    .tab(id)
                    .map(|t| t.view.url().unwrap_or_default().starts_with("http://what.localhost/"))
                    .unwrap_or(false);
                if !from_start {
                    return;
                }
                let q = v["q"].as_str().unwrap_or("").trim().to_ascii_lowercase();
                if q.is_empty() {
                    if let Some(t) = self.tab(id) {
                        let _ = t.view.evaluate_script("window.whatSuggest && whatSuggest([])");
                    }
                    return;
                }
                let mut out: Vec<Value> = Vec::new();
                for f in self.favs.list.iter().filter(|f| f.star || f.home) {
                    if f.name.to_ascii_lowercase().contains(&q) || f.url.to_ascii_lowercase().contains(&q) {
                        out.push(json!({ "kind": "fav", "name": f.name, "url": f.url, "icon": f.icon }));
                        if out.len() >= 6 {
                            break;
                        }
                    }
                }
                if out.len() < 6 {
                    let all_tabs = self.tabs.iter().chain(self.detached.iter().flat_map(|d| d.tabs.iter()));
                    for t in all_tabs.filter(|t| !t.ghost && !t.settings && t.id != id) {
                        let title = if t.title.is_empty() { &t.url } else { &t.title };
                        if title.to_ascii_lowercase().contains(&q) || t.url.to_ascii_lowercase().contains(&q) {
                            out.push(json!({ "kind": "tab", "name": title, "url": t.url, "id": t.id }));
                            if out.len() >= 6 {
                                break;
                            }
                        }
                    }
                }
                if let Some(t) = self.tab(id) {
                    let _ = t
                        .view
                        .evaluate_script(&format!("window.whatSuggest && whatSuggest({})", Value::Array(out)));
                }
            }
            "home.add" | "home.edit" | "home.remove" | "home.move" | "dflt.yes" | "dflt.no" | "discord.yes"
            | "discord.no" => {
                let from_start = self
                    .tab(id)
                    .map(|t| t.view.url().unwrap_or_default().starts_with("http://what.localhost/"))
                    .unwrap_or(false);
                if !from_start {
                    return;
                }
                let fid = v["id"].as_u64().unwrap_or(0) as u32;
                match v["t"].as_str().unwrap_or("") {
                    "home.add" | "home.edit" => {
                        let name = v["name"].as_str().unwrap_or("").to_string();
                        let url = v["url"].as_str().unwrap_or("").to_string();
                        let fid = if v["t"] == "home.add" { 0 } else { fid };
                        self.home_save(fid, &name, &url);
                    }
                    "home.remove" => {
                        if let Some(f) = self.favs.get_mut(fid) {
                            f.home = false;
                        }
                        self.save_favs();
                    }
                    "home.move" => {
                        let before = v["before"].as_u64().map(|b| b as u32);
                        self.favs.move_before(fid, before);
                        self.save_favs();
                    }
                    "dflt.yes" => {
                        self.settings.default_ask = false;
                        self.save_settings();
                        self.set_default();
                        self.refresh_start(false);
                    }
                    "discord.yes" | "discord.no" => {
                        self.settings.discord_ask = false;
                        self.save_settings();
                        self.refresh_start(false);
                        if v["t"] == "discord.yes" {
                            self.open_tab(util::DISCORD_URL, false);
                        }
                    }
                    _ => {
                        self.settings.default_ask = false;
                        self.save_settings();
                        self.refresh_start(false);
                    }
                }
            }
            "fillreq" => self.offer_logins(id),
            "pw" => {
                let p: String = v["p"].as_str().unwrap_or("").chars().take(512).collect();
                self.pw_check(id, &p);
            }
            "clip" => {
                if v["fake"].as_bool().unwrap_or(false) && self.settings.guard_on {
                    if let Some(t) = self.tab_mut(id) {
                        t.warn = Some(guard::Verdict {
                            block: false,
                            why: "fakecaptcha",
                            like: String::new(),
                            mine: false,
                        });
                    }
                    self.sync_bar();
                }
            }
            "scrub" => {
                let n = v["n"].as_u64().unwrap_or(0);
                let gps = v["gps"].as_bool().unwrap_or(false);
                if n > 0 {
                    self.toast(match (n > 1, gps) {
                        (false, true) => "Photo nettoyée avant l'envoi : position GPS retirée",
                        (false, false) => "Photo nettoyée avant l'envoi",
                        (true, true) => "Photos nettoyées avant l'envoi : position GPS retirée",
                        (true, false) => "Photos nettoyées avant l'envoi",
                    });
                }
            }
            "ident" => {
                let ok = self
                    .tab(id)
                    .map(|t| !t.key.is_empty() && v["k"].as_str() == Some(t.key.as_str()))
                    .unwrap_or(false);
                if ok && self.settings.ident_on {
                    self.ident_go(id);
                }
            }
            "identok" => {
                if self.ident_tab.is_some_and(|(t, _)| t == id) {
                    if v["n"].as_u64().unwrap_or(0) > 0 {
                        self.toast("Identité remplie. Le code se collera tout seul");
                    } else {
                        self.toast("Aucun champ à remplir trouvé sur cette page");
                    }
                }
            }
            "codeok" => {
                if self.code_pending.as_ref().is_some_and(|c| c.0 == id) {
                    self.code_pending = None;
                    self.toast("Code de vérification collé dans la page");
                }
            }
            "guard.go" => self.guard_go(id),
            "fillpick" => self.fill_from(id, v["id"].as_u64().unwrap_or(0)),
            "unlock" => {
                self.offer_tab = Some(id);
                self.set_panel(true, Some("coffre"));
            }
            _ => {}
        }
    }

    fn on_ui(&mut self, raw: &str) {
        let v: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let cmd = s("cmd");
        if cmd.starts_with("vault.") || cmd.starts_with("login.") {
            self.vault_op(&v);
            self.learn_vault();
            return;
        }
        if cmd.starts_with("guard.") {
            self.guard_op(&cmd, &v);
            return;
        }
        if cmd.starts_with("ident.") {
            self.ident_op(&cmd, &v);
            return;
        }
        if cmd.starts_with("games.") {
            self.games_op(&v);
            return;
        }
        if cmd.starts_with("backup.") {
            self.backup_op(&v);
            return;
        }
        if cmd.starts_with("mytheme.") {
            self.theme_op(&v);
            return;
        }
        if cmd == "discord" {
            self.open_tab(util::DISCORD_URL, false);
            return;
        }
        if cmd.starts_with("music.") {
            self.music_op(&cmd, &v);
            return;
        }
        if cmd.starts_with("mail.") {
            self.mail_op(&cmd, &v);
            return;
        }
        if cmd.starts_with("upd.") {
            self.upd_op(&cmd);
            return;
        }
        if cmd.starts_with("audio.") {
            match cmd.as_str() {
                "audio.dev" => self.settings.audio_device = s("id"),
                "audio.vol" => self.settings.audio_volume = v["v"].as_u64().unwrap_or(100).min(100) as u32,
                "audio.mute" => self.settings.audio_mute = v["on"].as_bool().unwrap_or(false),
                _ => {}
            }
            if v["commit"].as_bool().unwrap_or(true) {
                self.save_settings();
            }
            self.push_audio();
            if cmd != "audio.vol" || v["commit"].as_bool().unwrap_or(true) {
                self.sync_panel();
            }
            return;
        }
        match cmd.as_str() {
            "ready" => {
                self.side_cache.borrow_mut().clear();
                self.sync();
            }
            "select" => self.show_tab(
                v["id"].as_u64().unwrap_or(0) as u32,
                v["focus"].as_bool().unwrap_or(true),
            ),
            "tabfocus" => {
                if let Some(t) = self.active_tab() {
                    let _ = t.view.focus();
                }
            }
            "close" => self.close_tab(v["id"].as_u64().unwrap_or(0) as u32),
            "tab.detach" => {
                let id = v["id"].as_u64().unwrap_or(0) as u32;
                if self.tabs.len() > 1 {
                    let x = v["x"].as_i64();
                    let y = v["y"].as_i64();
                    let at = match (x, y) {
                        (Some(x), Some(y)) => Some((x as i32 - 40, (y as i32 - 20).max(0))),
                        _ => None,
                    };
                    self.want.push(Want::Detach(id, at));
                }
            }
            "tabs.order" => {
                let ids: Vec<u32> = v["ids"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|x| x.as_u64()).map(|x| x as u32).collect())
                    .unwrap_or_default();
                let mut rest = std::mem::take(&mut self.tabs);
                for id in ids {
                    if let Some(i) = rest.iter().position(|t| t.id == id) {
                        self.tabs.push(rest.remove(i));
                    }
                }
                self.tabs.append(&mut rest);
                self.sync_bar();
            }
            "key" => self.action(&s("a")),
            "tasks.poll" => read_procs(&self.bar, &self.proxy),
            "tasks.close" => {
                let id = v["id"].as_u64().unwrap_or(0) as u32;
                if self.tab(id).is_some_and(|t| !t.settings) {
                    self.close_tab(id);
                }
            }
            "tasks.go" => {
                let id = v["id"].as_u64().unwrap_or(0) as u32;
                if self.tab(id).is_some() {
                    self.select(id);
                }
            }
            "go" => self.go_text(&s("text")),
            "quick.show" => {
                let x = v["x"].as_f64().unwrap_or(0.0);
                let w = v["w"].as_f64().unwrap_or(400.0);
                let st = json!({ "items": v["items"].clone(), "sel": v["sel"].clone() });
                self.quick_show(st, x, w);
            }
            "quick.ready" => {
                if let Some(q) = &self.quick {
                    let _ = q.evaluate_script(&self.quick_js);
                }
            }
            "quick.size" => {
                let h = v["h"].as_f64().unwrap_or(200.0).clamp(40.0, 460.0);
                if let Some(q) = &self.quick {
                    let _ = q.set_bounds(rect(self.quick_x.0, TOP_H - 1.0, self.quick_x.1, h));
                }
            }
            "quick.hide" => self.quick = None,
            "quick.go" => {
                self.quick = None;
                let _ = self.bar.evaluate_script("window.quickEnd && quickEnd(true)");
                let a = &v["act"];
                match a["k"].as_str().unwrap_or("") {
                    "tab" => {
                        let id = a["id"].as_u64().unwrap_or(0) as u32;
                        if self.tab(id).is_some() {
                            self.select(id);
                            if let Some(t) = self.tab(id) {
                                let _ = t.view.focus();
                            }
                        }
                    }
                    "fav" => {
                        let url = a["url"].as_str().unwrap_or("").to_string();
                        if url.starts_with("http://") || url.starts_with("https://") {
                            let blank = !self.settings_active() && util::is_start(&self.active_url());
                            let mut done = false;
                            if blank {
                                if let Some(t) = self.active_tab() {
                                    let _ = t.view.load_url(&url);
                                    let _ = t.view.focus();
                                    done = true;
                                }
                            }
                            if !done {
                                self.open_tab(&url, false);
                            }
                        }
                    }
                    "page" => {
                        let p = a["p"].as_str().unwrap_or("menu").to_string();
                        self.set_panel(true, Some(&p));
                    }
                    "go" => {
                        let text = a["text"].as_str().unwrap_or("").to_string();
                        if !text.trim().is_empty() {
                            self.go_text(&text);
                        }
                    }
                    _ => {}
                }
            }
            "panel" => {
                let page = v["page"].as_str().map(|p| p.to_string());
                match v["open"].as_bool() {
                    Some(open) => self.set_panel(open, page.as_deref()),
                    None => self.toggle_panel(page.as_deref()),
                }
            }
            "keep" => {
                let site = if v["site"].is_string() {
                    s("site")
                } else {
                    util::site_of_url(&self.ctx_url())
                };
                let site = util::site_of_host(
                    site.trim_start_matches("https://")
                        .trim_start_matches("http://")
                        .split('/')
                        .next()
                        .unwrap_or(""),
                );
                let on = v["on"].as_bool().unwrap_or(!self.settings.kept.contains(&site));
                self.set_keep(&site, on);
            }
            "theme" => self.set_theme(&s("id")),
            "lang" => {
                let id = s("id");
                self.settings.lang = if i18n::supported(&id) { id } else { String::new() };
                self.save_settings();
                self.apply_lang();
            }
            "engine" => {
                self.settings.engine = settings::engine(&s("id")).id.to_string();
                self.save_settings();
                self.refresh_start(true);
                self.sync();
            }
            "autoclean" => {
                self.settings.autoclean = v["on"].as_bool().unwrap_or(true);
                self.save_settings();
                self.sync();
            }
            "cleannow" => {
                let n = self.clean(false, None);
                self.last_clean = Some((n, Instant::now()));
                self.toast(&format!("Ménage fait : {n} site{}", if n > 1 { "s" } else { "" }));
                self.sync();
            }
            "erasesite" => {
                let site = util::site_of_url(&self.ctx_url());
                if !site.is_empty() {
                    self.clean(false, Some(site.clone()));
                    if let Some(t) = self.ctx_tab() {
                        let _ = t.view.evaluate_script("location.reload()");
                    }
                    self.toast(&format!("{site} effacé"));
                }
            }
            "copyclean" => {
                let url = self.ctx_url();
                if !util::is_start(&url) {
                    copy_text(&clean::copy(&url), false);
                    self.toast("Lien propre copié");
                }
            }
            "ext.search" => {
                let q = s("q").trim().to_string();
                if q.is_empty() {
                    self.ext_found = None;
                    self.ext_query.clear();
                    self.sync_panel();
                    return;
                }
                if let Some(id) = extensions::parse_id(&q) {
                    self.install_exts(vec![id]);
                    return;
                }
                self.ext_query = q.clone();
                self.ext_searching = true;
                self.ext_found = None;
                let lang = i18n::store_hl();
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    let r = extensions::search(&q, &lang);
                    let _ = proxy.send_event(UserEvent::ExtFound(q, r));
                });
                self.sync_panel();
            }
            "ext.add" => match extensions::parse_id(&s("input")) {
                Some(id) => self.install_exts(vec![id]),
                None => {
                    self.ext_msg = "Colle un lien du Chrome Web Store (ou l'ID de 32 lettres).".into();
                    self.sync_panel();
                }
            },
            "ext.del" => {
                let id = s("id");
                remove_ext_live(&id);
                match extensions::remove(&self.paths.ext, &id) {
                    Ok(()) => self.ext_msg = "Extension supprimée.".into(),
                    Err(e) => self.ext_msg = format!("Échec : {e}"),
                }
                self.settings.disabled_exts.remove(&id);
                self.settings.ext_sites.remove(&id);
                self.settings.pinned_exts.retain(|x| *x != id);
                self.ext_ready.remove(&id);
                if self.ext_open.as_deref() == Some(id.as_str()) {
                    self.ext_open = None;
                }
                self.refresh_ext_detail();
                self.save_settings();
                self.sync();
            }
            "ext.toggle" => {
                let id = s("id");
                let on = self.settings.disabled_exts.contains(&id);
                if on {
                    self.settings.disabled_exts.remove(&id);
                } else {
                    self.settings.disabled_exts.insert(id.clone());
                }
                self.save_settings();
                EXTS.with(|m| {
                    if let Some(h) = m.borrow().get(&id) {
                        set_ext_enabled(&h.obj, on);
                    }
                });
                self.toast(if on {
                    "Extension activée"
                } else {
                    "Extension désactivée"
                });
                self.sync_panel();
            }
            "ext.open" | "ext.popup" => {
                let id = s("id");
                self.toggle_popup(&id, v["x"].as_f64());
            }
            "ext.pin" => {
                let id = s("id");
                if let Some(i) = self.settings.pinned_exts.iter().position(|x| *x == id) {
                    self.settings.pinned_exts.remove(i);
                } else {
                    self.settings.pinned_exts.push(id);
                }
                self.save_settings();
                self.sync();
            }
            "devtools" => {
                if let Some(t) = self.ctx_tab() {
                    t.view.open_devtools();
                }
            }
            "custom" => {
                let auto = v["auto"].as_bool().unwrap_or(false);
                if !auto {
                    self.settings.auto_theme = false;
                } else {
                    self.settings.custom_text.clear();
                }
                if self.settings.theme != "perso" {
                    let (bg, accent) = settings::base_colors(&self.settings.theme);
                    self.settings.custom_bg = bg;
                    self.settings.custom_accent = accent;
                    self.settings.custom_text.clear();
                    self.settings.my_theme = 0;
                }
                if let Some(c) = v["bg"].as_str().and_then(settings::parse_hex) {
                    self.settings.custom_bg = format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2);
                }
                if let Some(c) = v["accent"].as_str().and_then(settings::parse_hex) {
                    self.settings.custom_accent = format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2);
                }
                if let Some(t) = v["text"].as_str() {
                    self.settings.custom_text = match settings::parse_hex(t) {
                        Some(c) => format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2),
                        None => String::new(),
                    };
                }
                self.settings.theme = "perso".into();
                self.apply_theme(v["commit"].as_bool().unwrap_or(true));
            }
            "bgimage" => self.pick_background(),
            "bgclear" => {
                self.settings.bg_image.clear();
                self.settings.bg_version += 1;
                self.save_settings();
                self.gc_looks();
                self.refresh_start(false);
                self.sync();
            }
            "soundon" => {
                self.settings.sound_on = v["on"].as_bool().unwrap_or(false);
                self.save_settings();
                self.sync_panel();
            }
            "soundpick" => self.pick_sound(v["which"].as_str().unwrap_or("tab")),
            "soundclear" => {
                match v["which"].as_str().unwrap_or("tab") {
                    "key" => self.settings.sound_key.clear(),
                    _ => self.settings.sound_tab.clear(),
                }
                self.settings.sound_version += 1;
                self.save_settings();
                self.refresh_start(false);
                self.sync_panel();
            }
            "soundvol" => {
                if let Some(vol) = v["vol"].as_u64() {
                    self.settings.sound_volume = (vol as u32).min(100);
                    if v["commit"].as_bool().unwrap_or(true) {
                        self.save_settings();
                    }
                    self.sync_panel();
                    self.sync_bar();
                }
            }
            "bgfx" => {
                if let Some(b) = v["blur"].as_u64() {
                    self.settings.bg_blur = b.min(40) as u32;
                }
                if let Some(d) = v["dim"].as_u64() {
                    self.settings.bg_dim = d.min(85) as u32;
                }
                if v["commit"].as_bool().unwrap_or(true) {
                    self.save_settings();
                    self.sync_panel();
                }
                self.refresh_start(false);
                if self.settings.ui_bg {
                    self.sync_bar();
                    self.sync_side();
                }
            }
            "uibg" => {
                self.settings.ui_bg = v["on"].as_bool().unwrap_or(false);
                self.save_settings();
                self.refresh_start(false);
                self.sync();
            }
            "autotheme" => {
                self.settings.auto_theme = v["on"].as_bool().unwrap_or(false);
                self.save_settings();
                self.refresh_start(false);
                self.sync();
            }
            "winframe" => {
                let native = v["native"].as_bool().unwrap_or(false);
                if native != self.settings.frame_native {
                    self.settings.frame_native = native;
                    self.window.set_decorations(native);
                    paint_titlebar(&self.window, &settings::palette(&self.settings));
                    self.save_settings();
                    self.layout();
                    self.sync();
                }
            }
            "win.min" => self.window.set_minimized(true),
            "win.max" => self.window.set_maximized(!self.window.is_maximized()),
            "win.close" => {
                if self.current_group == 0 {
                    self.hide_to_tray();
                } else {
                    self.want.push(Want::CloseGroup(self.current_group));
                }
            }
            "win.drag" => {
                let _ = self.window.drag_window();
            }
            "win.menu" => stream::menu(),
            "win.resize" => {
                use tao::window::ResizeDirection as D;
                let d = match s("dir").as_str() {
                    "n" => Some(D::North),
                    "ne" => Some(D::NorthEast),
                    "nw" => Some(D::NorthWest),
                    _ => None,
                };
                if let Some(d) = d.filter(|_| !self.window.is_maximized()) {
                    let _ = self.window.drag_resize_window(d);
                }
            }
            "sleepmin" => {
                self.settings.sleep_min = settings::sleep_min(v["v"].as_u64().unwrap_or(5) as u32);
                self.save_settings();
                self.sync_panel();
            }
            "dl.open" | "dl.show" | "dl.remove" | "dl.clear" | "dl.cancel" | "dl.retry" | "dl.diag" => {
                self.dl_action(&cmd, v["id"].as_u64().unwrap_or(0) as u32);
            }
            "ext.options" => {
                let id = s("id");
                self.open_ext_options(&id);
            }
            "ext.details" => {
                let id = s("id");
                self.ext_open = if self.ext_open.as_deref() == Some(id.as_str()) {
                    None
                } else {
                    Some(id)
                };
                self.refresh_ext_detail();
                self.sync_panel();
            }
            "ext.sites" => {
                let id = s("id");
                if v["all"].as_bool().unwrap_or(true) {
                    self.settings.ext_sites.remove(&id);
                } else {
                    self.settings.ext_sites.entry(id.clone()).or_default();
                }
                self.apply_ext_sites(&id);
            }
            "ext.siteadd" => {
                let id = s("id");
                let site = site_from_input(&s("site"));
                if site.is_empty() {
                    self.toast("Site pas valide (ex : discord.com).");
                    return;
                }
                let list = self.settings.ext_sites.entry(id.clone()).or_default();
                if !list.contains(&site) {
                    list.push(site);
                    list.sort();
                }
                self.apply_ext_sites(&id);
            }
            "ext.sitedel" => {
                let id = s("id");
                let site = s("site");
                if let Some(list) = self.settings.ext_sites.get_mut(&id) {
                    list.retain(|x| *x != site);
                }
                self.apply_ext_sites(&id);
            }
            "ext.update" => self.update_exts(v["id"].as_str().map(|x| x.to_string())),
            "ext.unpacked" => self.load_unpacked_ext(),
            "ext.folder" => {
                let id = s("id");
                let p = self.paths.ext.join(&id);
                if extensions::parse_id(&id).as_deref() == Some(id.as_str()) && p.is_dir() {
                    let _ = std::process::Command::new("explorer.exe").arg(&p).spawn();
                }
            }
            "ext.store" => {
                let id = s("id");
                if extensions::parse_id(&id).as_deref() == Some(id.as_str()) {
                    self.open_tab(&format!("https://chromewebstore.google.com/detail/{id}"), false);
                }
            }
            "ext.move" => {
                let id = s("id");
                if let Some(i) = self.settings.pinned_exts.iter().position(|x| *x == id) {
                    let j = i as i64 + v["dir"].as_i64().unwrap_or(0);
                    if j >= 0 && (j as usize) < self.settings.pinned_exts.len() {
                        self.settings.pinned_exts.swap(i, j as usize);
                    }
                    self.save_settings();
                    self.sync();
                }
            }
            "fav.toggle" => self.toggle_fav(),
            "fav.open" => {
                let url = self
                    .favs
                    .get_mut(v["id"].as_u64().unwrap_or(0) as u32)
                    .map(|f| f.url.clone());
                if let Some(url) = url {
                    if v["newtab"].as_bool().unwrap_or(false) || self.settings_active() {
                        self.open_tab(&url, false);
                    } else if let Some(t) = self.active_tab() {
                        let _ = t.view.load_url(&url);
                        let _ = t.view.focus();
                    }
                }
            }
            "fav.edit" => {
                let fid = v["id"].as_u64().unwrap_or(0) as u32;
                let name = s("name");
                if let Some(f) = self.favs.get_mut(fid) {
                    let url = f.url.clone();
                    f.name = favs::clean_name(&name, &url);
                }
                self.save_favs();
            }
            "fav.del" => {
                if let Some(f) = self.favs.get_mut(v["id"].as_u64().unwrap_or(0) as u32) {
                    f.star = false;
                }
                self.save_favs();
            }
            "fav.home" => {
                let fid = v["id"].as_u64().unwrap_or(0) as u32;
                let on = v["on"].as_bool().unwrap_or(false);
                if on && self.favs.home_count() >= favs::MAX_HOME {
                    self.toast("L'accueil est plein");
                } else if let Some(f) = self.favs.get_mut(fid) {
                    f.home = on;
                }
                self.save_favs();
            }
            "dflt.set" => self.set_default(),
            "logo.pick" => self.pick_logo(),
            "logo.clear" => {
                self.settings.logo_image.clear();
                self.settings.logo_version += 1;
                self.save_settings();
                self.gc_looks();
                self.refresh_start(false);
                self.sync_panel();
            }
            "stream" => {
                let want = v["on"].as_bool().unwrap_or(false);
                let ok = stream::set(want);
                self.on_stream(ok && want, want);
            }
            "rpc.set" => {
                let on = v["v"].as_bool().unwrap_or(true);
                match s("k").as_str() {
                    "on" => self.settings.discord_rpc = on,
                    "music" => self.settings.discord_music = on,
                    _ => {}
                }
                self.save_settings();
                self.update_presence();
                self.sync_panel();
            }
            "clock.set" => {
                let sv = v["v"].as_str().unwrap_or("").to_string();
                match s("k").as_str() {
                    "mode" => self.settings.clock = settings::clock_mode(&sv),
                    "pos" => self.settings.clock_pos = settings::clock_pos(&sv),
                    "font" => self.settings.clock_font = settings::clock_font(&sv),
                    "sec" => self.settings.clock_sec = v["v"].as_bool().unwrap_or(false),
                    "color" => self.settings.clock_color = settings::clock_color(&sv),
                    "size" => {
                        if let Some(n) = v["v"].as_u64() {
                            self.settings.clock_size = (n as u32).clamp(40, 220);
                        }
                    }
                    _ => {}
                }
                if v["commit"].as_bool().unwrap_or(true) {
                    self.save_settings();
                    self.sync_panel();
                }
                self.refresh_start(false);
            }
            "logo.size" => {
                if let Some(n) = v["v"].as_u64() {
                    self.settings.logo_size = (n as u32).clamp(32, 200);
                }
                if v["commit"].as_bool().unwrap_or(true) {
                    self.save_settings();
                    self.sync_panel();
                }
                self.refresh_start(false);
            }
            "dl.ask" => {
                self.settings.dl_ask = v["on"].as_bool().unwrap_or(true);
                self.save_settings();
                self.push_dl_cfg();
                self.sync_panel();
            }
            "dl.smartscreen" => {
                self.settings.smartscreen = v["on"].as_bool().unwrap_or(false);
                self.save_settings();
                for t in self.tabs.iter().chain(self.spare.iter()).filter(|t| !t.settings) {
                    apply_smartscreen(&t.view, self.settings.smartscreen);
                }
                self.toast(if self.settings.smartscreen {
                    "Vérification SmartScreen activée"
                } else {
                    "Vérification SmartScreen coupée"
                });
                self.sync_panel();
            }
            "dl.dir" => {
                let start = self.dl_dir();
                if let Some(dir) = rfd::FileDialog::new()
                    .set_title(&i18n::tr("Dossier des téléchargements"))
                    .set_directory(&start)
                    .set_parent(&self.window)
                    .pick_folder()
                {
                    self.settings.dl_dir = dir.to_string_lossy().to_string();
                    self.save_settings();
                }
                self.push_dl_cfg();
                self.sync_panel();
            }
            "dl.dirreset" => {
                self.settings.dl_dir.clear();
                self.save_settings();
                self.push_dl_cfg();
                self.sync_panel();
            }
            "restart" => self.begin_exit(true),
            _ => {}
        }
    }

    fn toast_all(&self, msg: &str) {
        self.toast(msg);
        if let Some(m) = &self.mail_win {
            let _ = m
                .view
                .evaluate_script(&format!("window.whatToast && whatToast({})", json!(msg)));
        }
    }

    fn toast(&self, msg: &str) {
        let js = format!("window.whatToast && whatToast({})", json!(msg));
        let _ = self.bar.evaluate_script(&js);
    }

    fn bar_state(&self) -> Value {
        let url = self.active_url();
        let site = self.active_site();
        let tabs: Vec<Value> = self
            .tabs
            .iter()
            .map(|t| {
                let start = util::is_start(&t.url);
                json!({
                    "id": t.id,
                    "title": if t.settings { "Réglages" } else if start { "Nouvel onglet" } else { t.title.as_str() },
                    "url": if start { "" } else { t.url.as_str() },
                    "loading": t.loading,
                    "ghost": t.ghost,
                    "settings": t.settings,
                })
            })
            .collect();
        json!({
            "theme": self.settings.theme,
            "tabs": tabs,
            "active": self.active,
            "url": if self.settings_active() { "what://réglages" } else if util::is_start(&url) { "" } else { url.as_str() },
            "site": site,
            "kept": !site.is_empty() && self.settings.kept.contains(&site),
            "ghost": self.active_tab().map(|t| t.ghost).unwrap_or(false),
            "panel": self.settings_active(),
            "vault": { "exists": self.vault.exists(), "unlocked": self.vault.unlocked() },
            "login": self.pending_login.as_ref().map(|(s, u, _)| json!({ "site": s, "user": u, "update": self.pending_update })),
            "guard": self.guard_bar(),
            "clean": self.settings.clean_links,
            "upd": self.upd_bar(),
            "mail": self.mail_bar(),
            "music": self.music_bar(),
            "vars": vars_json(&settings::palette(&self.settings).vars),
            "autoTheme": self.settings.auto_theme,
            "pinned": self.pinned_state(),
            "dl": self.dl_summary(),
            "fav": self.fav_state(self.active_tab()),
            "favs": self.favs.list.iter().filter(|f| f.star).take(40).map(|f| json!({
                "name": f.name, "url": f.url, "icon": f.icon,
            })).collect::<Vec<_>>(),
            "frame": self.frame_json(0.0, 0.0),
            "win": self.win_json(),
            "sound": {
                "on": self.settings.sound_on,
                "vol": self.settings.sound_volume,
                "tab": !self.settings.sound_tab.is_empty(),
                "key": !self.settings.sound_key.is_empty(),
                "v": self.settings.sound_version,
            },
        })
    }

    fn win_json(&self) -> Value {
        json!({ "own": !self.settings.frame_native, "max": self.window.is_maximized() })
    }

    fn push_chrome(&self) {
        let js = format!("window.whatChrome && whatChrome({})", self.win_json());
        let _ = self.bar.evaluate_script(&js);
    }

    fn active_bg(&self) -> (String, bool, bool, bool) {
        if self.settings.auto_theme {
            let cover = self.cover_url();
            if !cover.is_empty() {
                return (cover, false, true, true);
            }
        }
        (
            format!("http://what.localhost{}", self.settings.bg_url()),
            self.settings.bg_is_video(),
            !self.settings.bg_image.is_empty(),
            false,
        )
    }

    fn frame_json(&self, ox: f64, oy: f64) -> Value {
        let (w, h) = self.size();
        let (url, video, present, is_cover) = self.active_bg();
        json!({
            "on": self.settings.ui_bg && present,
            "url": url,
            "video": video,
            "blur": if is_cover { 14 } else { self.settings.bg_blur.min(40) },
            "dim": if is_cover { 30 } else { self.settings.bg_dim.min(85) },
            "dark": settings::palette(&self.settings).dark,
            "ox": ox,
            "oy": oy,
            "w": w,
            "h": h,
        })
    }

    fn push_win(&self) {
        if !self.settings.ui_bg || self.settings.bg_image.is_empty() {
            return;
        }
        let (w, h) = self.size();
        let js = format!("window.whatWin && whatWin({w}, {h})");
        let _ = self.bar.evaluate_script(&js);
        if let Some(side) = &self.side {
            let _ = side.evaluate_script(&js);
        }
    }

    fn panel_state(&self) -> Value {
        let site = util::site_of_url(&self.ctx_url());
        let installed = extensions::installed(&self.paths.ext);
        let entries: Vec<Value> = if self.vault.unlocked() {
            self.vault
                .entries
                .iter()
                .map(|e| json!({ "id": e.id, "site": e.site, "user": e.user }))
                .collect()
        } else {
            Vec::new()
        };
        let mut out = json!({
            "theme": self.settings.theme,
            "engine": self.settings.engine,
            "themes": settings::THEMES.iter().map(|t| json!({ "id": t.id, "name": t.name })).collect::<Vec<_>>(),
            "engines": settings::ENGINES.iter().map(|e| json!({ "id": e.id, "name": e.name })).collect::<Vec<_>>(),
            "kept": self.settings.kept.iter().collect::<Vec<_>>(),
            "autoclean": self.settings.autoclean,
            "site": site,
            "siteKept": !site.is_empty() && self.settings.kept.contains(&site),
            "lastClean": self.last_clean.map(|(n, t)| json!({ "count": n, "secs": t.elapsed().as_secs() })),
            "page": { "seq": self.panel_page.0, "name": self.panel_page.1 },
            "vars": vars_json(&settings::palette(&self.settings).vars),
            "custom": { "bg": self.settings.custom_bg, "accent": self.settings.custom_accent, "text": self.settings.custom_text },
            "autoTheme": self.settings.auto_theme,
            "bg": {
                "image": !self.settings.bg_image.is_empty(),
                "blur": self.settings.bg_blur,
                "dim": self.settings.bg_dim,
                "video": self.settings.bg_is_video(),
            },
            "sound": {
                "on": self.settings.sound_on,
                "vol": self.settings.sound_volume,
                "tab": file_label(&self.settings.sound_tab),
                "key": file_label(&self.settings.sound_key),
            },
            "dl": self.dl_json(),
            "favs": self.favs.list.iter().filter(|f| f.star).map(|f| json!({
                "id": f.id, "name": f.name, "url": f.url, "icon": f.icon, "home": f.home,
            })).collect::<Vec<_>>(),
            "isDefault": self.is_default,
            "fav": self.fav_state(self.ctx_tab()),
            "stream": self.settings.anti_stream,
            "logo": {
                "custom": !self.settings.logo_image.is_empty(),
                "size": self.settings.logo_size,
                "v": self.settings.logo_version,
            },
            "clock": {
                "mode": settings::clock_mode(&self.settings.clock),
                "pos": settings::clock_pos(&self.settings.clock_pos),
                "font": settings::clock_font(&self.settings.clock_font),
                "size": self.settings.clock_size.clamp(40, 220),
                "sec": self.settings.clock_sec,
                "color": settings::clock_color(&self.settings.clock_color),
            },
            "guard": {
                "on": self.settings.guard_on,
                "list": self.settings.guard_list,
                "count": self.list_count,
                "busy": self.list_busy,
                "clean": self.settings.clean_links,
                "scrub": self.settings.scrub_images,
                "ident": self.settings.ident_on,
                "sleep": self.settings.tab_sleep,
                "sleepMin": settings::sleep_min(self.settings.sleep_min),
                "smartscreen": self.settings.smartscreen,
                "https": self.settings.https_up,
                "webrtc": self.settings.webrtc_guard,
                "webrtcNow": browser_args().contains("webrtc"),
            },
            "ident": self.ident_json(),
            "dlcfg": {
                "smartscreen": self.settings.smartscreen,
                "ask": self.settings.dl_ask,
                "dir": self.dl_dir().to_string_lossy(),
                "custom": !self.settings.dl_dir.is_empty(),
            },
            "vault": {
                "exists": self.vault.exists(),
                "unlocked": self.vault.unlocked(),
                "error": self.vault_error,
                "entries": entries,
                "pendingSave": self.pending_save,
                "import": self.import_note.as_ref().map(|(m, f)| json!({
                    "msg": m,
                    "file": f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                })),
                "never": self.settings.never_save,
            },
            "login": self.pending_login.as_ref().map(|(s, u, _)| json!({ "site": s, "user": u, "update": self.pending_update })),
            "ext": {
                "installed": installed.iter().map(|e| json!({
                    "id": e.id, "name": e.name, "version": e.version,
                    "enabled": !self.settings.disabled_exts.contains(&e.id),
                    "popup": !e.popup.is_empty(), "options": !e.options.is_empty(),
                    "live": ext_real_id(&e.id).is_some(),
                    "pinned": self.settings.pinned_exts.contains(&e.id),
                })).collect::<Vec<_>>(),
                "popular": extensions::POPULAR.iter().map(|p| json!({
                    "id": p.id, "name": p.name, "desc": p.desc,
                    "installed": installed.iter().any(|i| i.id == p.id),
                })).collect::<Vec<_>>(),
                "busy": self.ext_busy,
                "msg": self.ext_msg,
                "query": self.ext_query,
                "searching": self.ext_searching,
                "found": match &self.ext_found {
                    Some(Ok(list)) => json!(list.iter().map(|f| json!({
                        "id": f.id, "name": f.name, "icon": f.icon,
                        "installed": installed.iter().any(|i| i.id == f.id),
                    })).collect::<Vec<_>>()),
                    Some(Err(e)) => json!(e),
                    None => Value::Null,
                },
                "restart": self.needs_restart,
                "open": self.ext_open,
                "detail": self.ext_detail,
                "updating": self.ext_updating,
                "ready": self.ext_ready,
                "local": installed.iter().filter(|e| extensions::is_local(&e.path)).map(|e| e.id.clone()).collect::<Vec<_>>(),
                "pins": self.settings.pinned_exts,
            },
            "dataDir": self.paths.root.to_string_lossy(),
            "lang": self.settings.lang,
            "langs": i18n::langs(),
            "version": update::label(update::current()),
        });
        out["games"] = self.games_state();
        out["myThemes"] = json!(self
            .settings
            .my_themes
            .iter()
            .map(|t| {
                let l = t.look.clone().unwrap_or_default();
                json!({ "id": t.id, "name": t.name, "bg": t.bg, "accent": t.accent, "text": t.text, "img": l.image(), "logo": l.logo_image })
            })
            .collect::<Vec<_>>());
        out["myTheme"] = json!(self.settings.my_theme);
        out["myDirty"] = json!(self.settings.my_dirty());
        out["upd"] = self.upd_panel();
        out["mail"] = self.mail_json();
        out["music"] = self.music_json();
        out["rpc"] = json!({
            "on": self.settings.discord_rpc,
            "music": self.settings.discord_music,
            "link": match self.rpc_link {
                discord::Link::Off => "off",
                discord::Link::NoId => "noid",
                discord::Link::Waiting => "waiting",
                discord::Link::On => "on",
            },
        });
        out["bg"]["url"] = json!(self.settings.bg_url());
        out["bg"]["ui"] = json!(self.settings.ui_bg);
        out["frameNative"] = json!(self.settings.frame_native);
        let ox = if self.side.is_some() { SIDE_W } else { 0.0 };
        out["frame"] = self.frame_json(ox, TOP_H);
        let dev = self.settings.audio_device.clone();
        out["audio"] = json!({
            "devices": self.audio_list.iter().map(|d| json!({ "id": d.id, "name": d.name, "default": d.id.eq_ignore_ascii_case(&self.audio_default) })).collect::<Vec<_>>(),
            "dev": self.audio_list.iter().find(|d| d.id.eq_ignore_ascii_case(&dev)).map(|d| d.id.clone()).unwrap_or(dev),
            "vol": self.settings.audio_volume,
            "mute": self.settings.audio_mute,
        });
        out["backup"] = self.backup_state();
        out["vault"]["bound"] = json!(self.vault.bound());
        out["vault"]["lockMin"] = json!(self.settings.vault_lock_min);
        out["vault"]["lockHidden"] = json!(self.settings.vault_lock_hidden);
        out["vault"]["wait"] = json!(self.vault.wait_secs());
        out
    }

    fn sync_bar(&self) {
        let js = format!("window.whatState && whatState({})", self.bar_state());
        let _ = self.bar.evaluate_script(&js);
    }

    fn sync_panel(&self) {
        if let Some(t) = self.settings_tab() {
            let js = format!("window.whatState && whatState({})", self.panel_state());
            let _ = t.view.evaluate_script(&js);
        }
        if let Some(m) = &self.mail_win {
            let js = format!("window.whatState && whatState({})", self.mailwin_state());
            let _ = m.view.evaluate_script(&js);
        }
    }

    fn sync(&self) {
        self.sync_bar();
        self.sync_side();
        self.sync_panel();
        self.sync_music();
    }

    fn tick(&mut self, now: Instant) {
        self.popup_check();
        if self.spare_at.map(|t| now >= t).unwrap_or(false) {
            self.make_spare();
        }
        if self.mail.token.is_some() {
            if self.mail.until.map(|u| now >= u).unwrap_or(false) {
                self.mail_expired();
            } else if self.mail.next.map(|n| now >= n).unwrap_or(false) {
                self.mail_poll();
            }
        }
        if self.mail.note.as_ref().map(|(_, t)| now >= *t).unwrap_or(false) {
            self.mail.note = None;
            self.sync_bar();
        }
        self.music_tick(now);
        media::FAST.store(self.music.pop.is_some(), Ordering::Relaxed);
        if self.graveyard.iter().any(|(t, _)| now >= *t) {
            self.graveyard.retain(|(t, _)| now < *t);
        }
        if now < self.next_tick {
            return;
        }
        let running = self.downloads.iter().any(|d| d.state == 0);
        let idle = self.window.is_minimized() && self.mail.token.is_none();
        self.next_tick = now
            + Duration::from_millis(if running {
                500
            } else if idle {
                4000
            } else {
                1500
            });
        self.sleep_tabs(now);
        let active = self.active;
        if self.settings.tab_sleep && now >= self.hog_next {
            self.hog_next = now + HOG_POLL;
            let watch = self.tabs.iter().any(|t| {
                t.id != active
                    && !t.settings
                    && !t.asleep
                    && t.hidden_at.is_some_and(|h| now.duration_since(h) >= HOG_POLL)
            });
            if watch {
                read_procs(&self.bar, &self.proxy);
            }
        }
        let mut changed = false;
        let visible = !self.window.is_minimized();
        if let Some(t) = self.tabs.iter_mut().find(|t| visible && t.id == active) {
            if let Ok(u) = t.view.url() {
                if !u.is_empty() && u != t.url {
                    t.url = u;
                    changed = true;
                }
            }
        }
        if changed {
            let url = self.active_url();
            self.note_origin(active, &url);
            self.sync_bar();
        }
        if self.poll_downloads() {
            self.sync();
        }
        let lock_after = Duration::from_secs(u64::from(self.settings.vault_lock_min.clamp(1, 120)) * 60);
        let hidden = self.settings.vault_lock_hidden && self.window.is_minimized();
        if self.vault.unlocked() && (hidden || self.vault.last_use.elapsed() > lock_after) {
            self.vault.lock();
            self.sync();
        }
        if let Some(at) = self.clean_at {
            if now >= at {
                self.clean_at = None;
                if self.settings.autoclean {
                    let n = self.clean(false, None);
                    if n > 0 {
                        self.last_clean = Some((n, Instant::now()));
                        self.sync_panel();
                    }
                }
            }
        }
        if self.seen_dirty {
            self.save_seen();
        }
        if now >= self.list_next {
            self.list_next = now + Duration::from_secs(6 * 3600);
            self.load_list(false);
        }
        if self.settings.update_check
            && matches!(self.upd.phase, Phase::Idle | Phase::Fresh | Phase::Failed)
            && self.upd.next.map(|t| now >= t).unwrap_or(false)
        {
            self.upd_check(false);
        }
    }

    fn next_wake(&self) -> Instant {
        let mut t = self.next_tick;
        if let Some(c) = self.clean_at {
            t = t.min(c);
        }
        if let Some(e) = self.exit_at {
            t = t.min(e);
        }
        if let Some(p) = self.popup.as_ref().filter(|p| p.size.is_none()) {
            t = t.min(p.born + Duration::from_millis(820));
        }
        if let Some(s) = self.spare_at {
            t = t.min(s);
        }
        if self.mail.token.is_some() {
            if let Some(n) = self.mail.next {
                t = t.min(n);
            }
            if let Some(u) = self.mail.until {
                t = t.min(u);
            }
        }
        if let Some((_, n)) = &self.mail.note {
            t = t.min(*n);
        }
        if let Some(h) = self.music.save_at {
            t = t.min(h);
        }
        if let Some(h) = self.music.auto_at {
            t = t.min(h);
        }
        if let Some(h) = self.music.vol_at {
            t = t.min(h);
        }
        for (g, _) in &self.graveyard {
            t = t.min(*g);
        }
        t
    }
}

impl App {
    fn want_window(&mut self, w: Want) {
        if w == Want::Mail {
            if let Some(m) = &self.mail_win {
                if m.window.is_minimized() {
                    m.window.set_minimized(false);
                } else {
                    m.window.set_focus();
                }
                return;
            }
        }
        if !self.want.contains(&w) {
            self.want.push(w);
        }
    }

    fn make_detach_win(&mut self, target: &EventLoopWindowTarget<UserEvent>, id: u32, at: Option<(i32, i32)>) {
        let group_src = self.group_of(id);
        let Some(tab) = self.with_group(group_src, |app| app.take_tab_for_detach(id)) else {
            return;
        };
        let th = settings::palette(&self.settings);
        use tao::platform::windows::WindowBuilderExtWindows;
        let mut b = WindowBuilder::new()
            .with_title("what")
            .with_inner_size(LogicalSize::new(1280.0, 820.0))
            .with_min_inner_size(LogicalSize::new(640.0, 420.0))
            .with_window_icon(star_icon(th.dark))
            .with_theme(Some(window_theme(th.dark)))
            .with_decorations(self.settings.frame_native)
            .with_undecorated_shadow(true);
        if let Some((x, y)) = at {
            b = b.with_position(PhysicalPosition::new(x, y));
        }
        let window = match b.build(target) {
            Ok(w) => w,
            Err(e) => {
                self.toast(&format!("Impossible d'ouvrir la fenêtre : {e}"));
                self.tabs.push(tab);
                self.sync_bar();
                return;
            }
        };
        paint_titlebar(&window, &th);
        stream::add(hwnd_of(&window));
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        let group = self.next_group;
        let bar = match build_ui(
            &mut self.ctx,
            &window,
            "bar",
            &self.proxy,
            &th,
            rect(0.0, 0.0, size.width, TOP_H),
            true,
            &self.start_html,
            group,
        ) {
            Ok(v) => v,
            Err(e) => {
                self.toast(&format!("Impossible d'ouvrir la barre : {e}"));
                self.tabs.push(tab);
                self.sync_bar();
                return;
            }
        };
        self.next_group += 1;
        let _ = tab.view.reparent(hwnd_of(&window));
        let _ = tab.view.set_bounds(rect(0.0, TOP_H, size.width, size.height - TOP_H));
        let _ = tab.view.set_visible(true);
        let tab_id = tab.id;
        self.detached.push(DetachedWin {
            id: group,
            window,
            bar,
            tabs: vec![tab],
            active: tab_id,
            full: None,
            side: None,
            spare: None,
            popup: None,
        });
        self.with_group(group, |app| {
            let _ = app.active_tab().map(|t| t.view.focus());
            app.sync_bar();
        });
    }

    fn make_windows(&mut self, target: &EventLoopWindowTarget<UserEvent>) {
        for w in std::mem::take(&mut self.want) {
            match w {
                Want::Mail => self.make_mail_win(target),
                Want::Music => self.make_music(target),
                Want::Detach(id, at) => self.make_detach_win(target, id, at),
                Want::CloseGroup(group) => {
                    if let Some(idx) = self.detached.iter().position(|d| d.id == group) {
                        stream::remove(hwnd_of(&self.detached[idx].window));
                        self.detached.remove(idx);
                    }
                }
            }
        }
    }

    fn mail_win_pos(&self, w: f64, h: f64) -> Option<PhysicalPosition<i32>> {
        let scale = self.window.scale_factor();
        let pos = self.window.outer_position().ok()?;
        let size = self.window.outer_size();
        let area = work_area(hwnd_of(&self.window))?;
        let (pw, ph) = ((w * scale) as i32, (h * scale) as i32);
        let gap = (8.0 * scale) as i32;
        let mut x = pos.x + size.width as i32 + gap;
        if x + pw > area.right {
            x = (pos.x - pw - gap).max(area.left);
            if x + pw > area.right || x < area.left {
                x = area.right - pw - gap;
            }
        }
        let y = pos.y.clamp(area.top, (area.bottom - ph).max(area.top));
        Some(PhysicalPosition::new(x.max(area.left), y))
    }

    fn make_mail_win(&mut self, target: &EventLoopWindowTarget<UserEvent>) {
        if self.mail_win.is_some() {
            return;
        }
        let th = settings::palette(&self.settings);
        let (_, main_h) = self.size();
        let (w, h) = (460.0, (main_h + 40.0).clamp(520.0, 820.0));
        let mut b = WindowBuilder::new()
            .with_title(format!("{} · what", i18n::tr("Mail jetable")))
            .with_inner_size(LogicalSize::new(w, h))
            .with_min_inner_size(LogicalSize::new(360.0, 420.0))
            .with_window_icon(star_icon(th.dark))
            .with_theme(Some(window_theme(th.dark)));
        if let Some(p) = self.mail_win_pos(w, h) {
            b = b.with_position(p);
        }
        let window = match b.build(target) {
            Ok(w) => w,
            Err(e) => {
                self.toast(&format!("Impossible d'ouvrir la fenêtre du mail : {e}"));
                return;
            }
        };
        paint_titlebar(&window, &th);
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        let start = self.start_html.clone();
        let (p, p_nav, p_new) = (self.proxy.clone(), self.proxy.clone(), self.proxy.clone());
        let built = WebViewBuilder::new_with_web_context(&mut self.ctx)
            .with_url(MAILWIN_URL)
            .with_bounds(rect(0.0, 0.0, size.width, size.height))
            .with_devtools(cfg!(debug_assertions))
            .with_background_color(th.rgba())
            .with_theme(web_theme(th.dark))
            .with_additional_browser_args(browser_args())
            .with_custom_protocol("what".into(), move |_id, req| start_page(&start, &req))
            .with_ipc_handler(move |req: Request<String>| {
                let _ = p.send_event(UserEvent::Ui(req.into_body()));
            })
            .with_navigation_handler(move |u: String| {
                if u.starts_with(MAILWIN_URL) {
                    return true;
                }
                if u.starts_with("http://") || u.starts_with("https://") {
                    let _ = p_nav.send_event(UserEvent::NewTab(u));
                }
                false
            })
            .with_new_window_req_handler(move |u: String, _f: NewWindowFeatures| {
                if u.starts_with("http://") || u.starts_with("https://") {
                    let _ = p_new.send_event(UserEvent::NewTab(u));
                }
                NewWindowResponse::Deny
            })
            .with_browser_extensions_enabled(true)
            .build_as_child(&window);
        let view = match built {
            Ok(v) => v,
            Err(e) => {
                self.toast(&format!("Impossible d'ouvrir la fenêtre du mail : {e}"));
                return;
            }
        };
        stream::add(hwnd_of(&window));
        self.mail_win = Some(Extra { view, window });
    }

    fn layout_mail_win(&self) {
        if let Some(m) = &self.mail_win {
            let s = m.window.inner_size().to_logical::<f64>(m.window.scale_factor());
            let _ = m.view.set_bounds(rect(0.0, 0.0, s.width, s.height));
        }
    }

    fn mailwin_state(&self) -> Value {
        json!({
            "theme": self.settings.theme,
            "vars": vars_json(&settings::palette(&self.settings).vars),
            "bg": {
                "image": !self.settings.bg_image.is_empty(),
                "blur": self.settings.bg_blur,
                "dim": self.settings.bg_dim,
                "video": self.settings.bg_is_video(),
                "url": self.settings.bg_url(),
            },
            "mail": self.mail_json(),
            "ident": self.ident_json(),
            "identOn": self.settings.ident_on,
            "version": update::label(update::current()),
        })
    }

    fn on_extra(&mut self, id: WindowId, ev: WindowEvent) {
        if self.mail_win.as_ref().map(|m| m.window.id()) == Some(id) {
            match ev {
                WindowEvent::CloseRequested => {
                    if let Some(m) = self.mail_win.take() {
                        self.bury(m);
                    }
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => self.layout_mail_win(),
                _ => {}
            }
        } else if self.music.pop.as_ref().map(|m| m.window.id()) == Some(id) {
            match ev {
                WindowEvent::Moved(p) => {
                    let minimized = self.music.pop.as_ref().map(|m| m.window.is_minimized()).unwrap_or(true);
                    if !minimized && p.x > -10_000 && p.y > -10_000 {
                        self.settings.music_pos = Some((p.x, p.y));
                        self.music.save_at = Some(Instant::now() + Duration::from_secs(1));
                    }
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => self.layout_music(),
                WindowEvent::CloseRequested => {
                    self.music.closed = true;
                    self.close_music();
                }
                _ => {}
            }
        } else if let Some(idx) = self.detached.iter().position(|d| d.window.id() == id) {
            match ev {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    let group = self.detached[idx].id;
                    self.layout_group(group);
                }
                WindowEvent::CloseRequested => {
                    stream::remove(hwnd_of(&self.detached[idx].window));
                    self.detached.remove(idx);
                }
                _ => {}
            }
        }
    }

    fn layout_group(&mut self, group: u32) {
        self.with_group(group, |app| {
            let (w, h) = app.size();
            let _ = app.bar.set_bounds(rect(0.0, 0.0, w, TOP_H));
            for t in &app.tabs {
                let _ = t.view.set_bounds(rect(0.0, TOP_H, w, h - TOP_H));
            }
        });
    }

    fn music_pos(&self, w: f64, h: f64) -> Option<PhysicalPosition<i32>> {
        let scale = self.window.scale_factor();
        let (pw, ph) = ((w * scale) as i32, (h * scale) as i32);
        if let Some((x, y)) = self.settings.music_pos {
            if on_screen(x + pw / 2, y + 20) {
                return Some(PhysicalPosition::new(x, y));
            }
        }
        let pos = self.window.outer_position().ok()?;
        let size = self.window.outer_size();
        let area = work_area(hwnd_of(&self.window))?;
        let gap = (8.0 * scale) as i32;
        let mut x = pos.x + size.width as i32 + gap;
        if x + pw > area.right {
            x = pos.x - pw - gap;
            if x < area.left {
                x = area.right - pw - gap;
            }
        }
        let y = (pos.y + size.height as i32 - ph).clamp(area.top, (area.bottom - ph).max(area.top));
        Some(PhysicalPosition::new(x.max(area.left), y))
    }

    fn make_music(&mut self, target: &EventLoopWindowTarget<UserEvent>) {
        if self.music.pop.is_some() {
            return;
        }
        let focus = std::mem::take(&mut self.music.want_focus);
        let th = settings::palette(&self.settings);
        let (w, h) = self
            .settings
            .music_size
            .map(|(w, h)| (w as f64, h as f64))
            .unwrap_or((MUSIC_W, MUSIC_H));
        use tao::platform::windows::WindowBuilderExtWindows;
        let mut b = WindowBuilder::new()
            .with_title(self.music_title())
            .with_decorations(false)
            .with_undecorated_shadow(true)
            .with_inner_size(LogicalSize::new(w, h))
            .with_min_inner_size(LogicalSize::new(300.0, 240.0))
            .with_window_icon(star_icon(th.dark))
            .with_theme(Some(window_theme(th.dark)))
            .with_always_on_top(self.settings.music_top)
            .with_focused(focus);
        if let Some(p) = self.music_pos(w, h) {
            b = b.with_position(p);
        }
        let window = match b.build(target) {
            Ok(w) => w,
            Err(e) => {
                self.music_failed(focus, &e.to_string());
                return;
            }
        };
        round_corners(&window);
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        let start = self.start_html.clone();
        let (p, p_nav, p_new) = (self.proxy.clone(), self.proxy.clone(), self.proxy.clone());
        let built = WebViewBuilder::new_with_web_context(&mut self.ctx)
            .with_url(MUSICWIN_URL)
            .with_bounds(rect(0.0, 0.0, size.width, size.height))
            .with_focused(focus)
            .with_devtools(cfg!(debug_assertions))
            .with_background_color(th.rgba())
            .with_theme(web_theme(th.dark))
            .with_additional_browser_args(browser_args())
            .with_custom_protocol("what".into(), move |_id, req| start_page(&start, &req))
            .with_ipc_handler(move |req: Request<String>| {
                let _ = p.send_event(UserEvent::Ui(req.into_body()));
            })
            .with_navigation_handler(move |u: String| {
                if u.starts_with(MUSICWIN_URL) {
                    return true;
                }
                if u.starts_with("http://") || u.starts_with("https://") {
                    let _ = p_nav.send_event(UserEvent::NewTab(u));
                }
                false
            })
            .with_new_window_req_handler(move |u: String, _f: NewWindowFeatures| {
                if u.starts_with("http://") || u.starts_with("https://") {
                    let _ = p_new.send_event(UserEvent::NewTab(u));
                }
                NewWindowResponse::Deny
            })
            .with_browser_extensions_enabled(true)
            .build_as_child(&window);
        let view = match built {
            Ok(v) => v,
            Err(e) => {
                self.music_failed(focus, &e.to_string());
                return;
            }
        };
        stream::add(hwnd_of(&window));
        if !focus {
            window.set_always_on_top(true);
            if !self.settings.music_top {
                window.set_always_on_top(false);
            }
        }
        self.music.pop = Some(Extra { view, window });
        self.update_bars();
        self.sync_bar();
        self.sync_panel();
    }

    fn music_failed(&mut self, manual: bool, e: &str) {
        self.music.closed = true;
        if manual || !self.music.failed {
            self.music.failed = true;
            self.toast(&format!("Impossible d'ouvrir le lecteur : {e}"));
        }
    }

    fn music_title(&self) -> String {
        match &self.music.now {
            Some(n) if !n.artist.is_empty() => format!("{} — {} · what", n.title, n.artist),
            Some(n) => format!("{} · what", n.title),
            None => format!("{} · what", i18n::tr("Musique")),
        }
    }

    fn open_music(&mut self, focus: bool) {
        if self.exit_at.is_some() {
            return;
        }
        if let Some(m) = &self.music.pop {
            if focus {
                if m.window.is_minimized() {
                    m.window.set_minimized(false);
                } else {
                    m.window.set_focus();
                }
            }
            return;
        }
        self.music.want_focus = self.music.want_focus || focus;
        self.want_window(Want::Music);
    }

    fn bury(&mut self, e: Extra) {
        let _ = e.view.set_visible(false);
        e.window.set_visible(false);
        stream::remove(hwnd_of(&e.window));
        self.graveyard.push((Instant::now() + Duration::from_millis(1500), e));
    }

    fn close_music(&mut self) {
        if let Some(m) = self.music.pop.take() {
            self.bury(m);
        }
        self.update_bars();
        self.sync_bar();
        self.sync_panel();
    }

    fn layout_music(&mut self) {
        if let Some(m) = &self.music.pop {
            let s = m.window.inner_size().to_logical::<f64>(m.window.scale_factor());
            let _ = m.view.set_bounds(rect(0.0, 0.0, s.width, s.height));
            if !m.window.is_minimized() && s.width >= 1.0 && s.height >= 1.0 {
                self.settings.music_size = Some((s.width.round() as u32, s.height.round() as u32));
                self.music.save_at = Some(Instant::now() + Duration::from_secs(1));
            }
        }
    }

    fn update_bars(&self) {
        let on = self.music.pop.is_some()
            && self.settings.music_bars
            && self.music.now.as_ref().map(|n| n.playing).unwrap_or(false);
        self.music.bars_on.store(on, std::sync::atomic::Ordering::Relaxed);
    }

    fn cover_url(&self) -> String {
        match &self.music.now {
            Some(n) if !n.cover.is_empty() => format!("http://what.localhost/pochette?v={}", self.music.cover_v),
            _ => String::new(),
        }
    }

    fn now_json(&self) -> Value {
        match &self.music.now {
            Some(n) => json!({
                "app": n.app, "key": n.key, "title": n.title, "artist": n.artist, "album": n.album,
                "playing": n.playing, "pos": n.pos, "dur": n.dur, "at": n.at, "cover": self.cover_url(),
                "shuffle": n.shuffle, "repeat": n.repeat,
            }),
            None => Value::Null,
        }
    }

    fn music_key(&self) -> String {
        self.music.now.as_ref().map(|n| n.key.clone()).unwrap_or_default()
    }

    fn vol_json(&self) -> Value {
        let key = self.music_key();
        if key.is_empty() {
            return Value::Null;
        }
        if key == "what" {
            return json!({ "pc": false, "volume": self.settings.audio_volume.min(100), "mute": self.settings.audio_mute });
        }
        match &self.music.vol {
            Some(m) if m.app == key => json!({ "pc": m.pc, "volume": m.volume, "mute": m.mute }),
            _ => Value::Null,
        }
    }

    fn refresh_vol(&mut self) {
        let key = self.music_key();
        if !key.is_empty() && key != "what" && self.music.pop.is_some() {
            let _ = self.music.mix.send(audio::Mix::Get(key));
        }
        self.music.vol_at = self.music.pop.as_ref().map(|_| Instant::now() + Duration::from_secs(3));
    }

    fn on_mix(&mut self, m: audio::MixState) {
        if m.app == self.music_key() && self.music.vol.as_ref() != Some(&m) {
            self.music.vol = Some(m);
            self.sync_music();
        }
    }

    fn music_json(&self) -> Value {
        json!({
            "on": self.settings.music_on,
            "bars": self.settings.music_bars,
            "top": self.settings.music_top,
            "follow": self.settings.music_follow,
            "open": self.music.pop.is_some(),
            "now": self.now_json(),
            "sources": self.music.sources.iter().map(|s| json!({ "key": s.key, "name": s.name, "playing": s.playing })).collect::<Vec<_>>(),
        })
    }

    fn music_bar(&self) -> Value {
        match &self.music.now {
            Some(n) => json!({
                "playing": n.playing, "title": n.title, "artist": n.artist, "app": n.app, "open": self.music.pop.is_some(),
                "cover": self.cover_url(),
            }),
            None if self.music.pop.is_some() => {
                json!({ "playing": false, "title": "", "artist": "", "app": "", "open": true })
            }
            None => Value::Null,
        }
    }

    fn sync_music(&self) {
        let Some(pop) = self.music.pop.as_ref() else {
            return;
        };
        let st = json!({
            "theme": self.settings.theme,
            "vars": vars_json(&settings::palette(&self.settings).vars),
            "now": self.now_json(),
            "bars": self.settings.music_bars,
            "top": self.settings.music_top,
            "ask": !self.settings.music_asked,
            "vol": self.vol_json(),
            "bg": {
                "image": !self.settings.bg_image.is_empty(),
                "video": self.settings.bg_is_video(),
                "url": self.settings.bg_url(),
                "blur": self.settings.bg_blur,
                "dim": self.settings.bg_dim,
            },
            "idle": i18n::tr("Rien en lecture"),
            "hint": i18n::tr("Lance une musique, elle s'affiche ici."),
        });
        let _ = pop
            .view
            .evaluate_script(&format!("window.whatMusic && whatMusic({st})"));
    }

    fn on_media(&mut self, now: Option<media::Now>, sources: Vec<media::Source>) {
        let cover_before = self.cover_url();
        if let Some(n) = now.as_ref() {
            let same_cover = self
                .music
                .now
                .as_ref()
                .map(|o| o.cover.len() == n.cover.len() && o.cover == n.cover)
                .unwrap_or(false);
            if !same_cover && !n.cover.is_empty() {
                self.music.cover_v += 1;
                if let Ok(mut d) = self.start_html.write() {
                    d.cover = Some((n.mime.clone(), Arc::new(n.cover.clone())));
                }
            }
        }
        let track = now
            .as_ref()
            .map(|n| format!("{}\n{}\n{}", n.key, n.title, n.artist))
            .unwrap_or_default();
        let playing = now
            .as_ref()
            .map(|n| n.playing && media::is_music_app(&n.key))
            .unwrap_or(false);
        let fresh = track != self.music.track;
        self.music.track = track;
        self.music.now = now;
        self.music.sources = sources;
        if fresh {
            if let Some(m) = &self.music.pop {
                m.window.set_title(&self.music_title());
            }
            self.refresh_vol();
        }
        if self.settings.music_on && playing && !self.music.closed && self.music.pop.is_none() {
            if self.started.elapsed() >= Duration::from_secs(4) {
                self.open_music(false);
            } else {
                self.music.auto_at = Some(self.started + Duration::from_secs(4));
            }
        }
        if self.settings.auto_theme && self.cover_url() != cover_before {
            self.refresh_start(false);
        }
        self.update_bars();
        self.sync_music();
        self.sync_bar();
        self.sync_panel();
        self.update_presence();
    }

    fn presence(&self) -> (String, Option<Value>) {
        if !self.settings.discord_rpc {
            return ("off".into(), None);
        }
        let buttons = json!([
            { "label": discord::clip(&i18n::tr("Rejoindre le Discord"), 32), "url": util::DISCORD_URL },
            { "label": discord::clip(&i18n::tr("Télécharger what"), 32), "url": "https://whatbrowser.app" },
        ]);
        let song =
            self.music.now.as_ref().filter(|n| {
                self.settings.discord_music && n.playing && !n.title.is_empty() && media::is_music_app(&n.key)
            });
        if let Some(n) = song {
            let now = media::now_ms() / 1000;
            let start = now.saturating_sub(n.pos / 1000);
            let mut ts = json!({ "start": start });
            if n.dur > 0 {
                ts["end"] = json!(start + n.dur / 1000);
            }
            let state = if n.artist.is_empty() {
                format!("{} {}", i18n::tr("sur"), n.app)
            } else {
                format!("{} {}", i18n::tr("par"), n.artist)
            };
            let key = format!(
                "music\n{}\n{}\n{}\n{}\n{}",
                n.key,
                n.title,
                n.artist,
                start / 5,
                i18n::current()
            );
            let act = json!({
                "type": 2,
                "details": discord::clip(&n.title, 128),
                "state": discord::clip(&state, 128),
                "timestamps": ts,
                "assets": {
                    "large_image": "what",
                    "large_text": discord::clip(if n.album.is_empty() { "what browser" } else { &n.album }, 128),
                },
                "buttons": buttons,
            });
            return (key, Some(act));
        }
        let version = update::label(update::current());
        let act = json!({
            "type": 0,
            "details": discord::clip(&i18n::tr("Navigue sur what"), 128),
            "state": discord::clip(&format!("what {version}"), 128),
            "timestamps": { "start": self.rpc_since },
            "assets": { "large_image": "what", "large_text": "what browser · fait par d4rp" },
            "buttons": buttons,
        });
        (format!("browse\n{version}\n{}", i18n::current()), Some(act))
    }

    fn update_presence(&mut self) {
        let (key, act) = self.presence();
        if key != self.rpc_key {
            self.rpc_key = key;
            let _ = self.rpc_tx.send(discord::Msg::Set(act));
        }
    }

    fn on_bars(&self, v: Vec<u8>) {
        if let Some(pop) = self.music.pop.as_ref() {
            let _ = pop
                .view
                .evaluate_script(&format!("window.whatBars && whatBars({})", json!(v)));
        }
    }

    fn music_tick(&mut self, now: Instant) {
        if self.music.vol_at.map(|t| now >= t).unwrap_or(false) {
            self.refresh_vol();
        }
        if self.music.auto_at.map(|t| now >= t).unwrap_or(false) {
            self.music.auto_at = None;
            let playing = self
                .music
                .now
                .as_ref()
                .map(|n| n.playing && media::is_music_app(&n.key))
                .unwrap_or(false);
            if self.settings.music_on && playing && !self.music.closed && self.music.pop.is_none() {
                self.open_music(false);
            }
        }
        if self.music.save_at.map(|h| now >= h).unwrap_or(false) {
            self.music.save_at = None;
            self.save_settings();
        }
    }

    fn music_op(&mut self, cmd: &str, v: &Value) {
        let sv = |k: &str| v[k].as_str().unwrap_or("").to_string();
        match cmd {
            "music.ready" => {
                self.refresh_vol();
                self.sync_music();
            }
            "music.vol" | "music.mute" => {
                let key = self.music_key();
                let commit = v["commit"].as_bool().unwrap_or(true);
                let level = v["v"].as_u64().map(|n| n.min(100) as u32);
                let mute = v["on"].as_bool();
                if key == "what" {
                    if let Some(l) = level {
                        self.settings.audio_volume = l;
                        if l > 0 {
                            self.settings.audio_mute = false;
                        }
                    }
                    if let Some(m) = mute {
                        self.settings.audio_mute = m;
                    }
                    self.push_audio();
                    if commit {
                        self.save_settings();
                        self.sync_panel();
                    }
                    self.sync_music();
                } else if !key.is_empty() {
                    if let Some(st) = self.music.vol.as_mut().filter(|m| m.app == key) {
                        if let Some(l) = level {
                            st.volume = l;
                        }
                        if let Some(m) = mute {
                            st.mute = m;
                        }
                    }
                    let unmute = if level.map(|l| l > 0).unwrap_or(false) && mute.is_none() {
                        Some(false)
                    } else {
                        mute
                    };
                    let _ = self.music.mix.send(audio::Mix::Set(key, level, unmute));
                }
            }
            "music.shuffle" => {
                let _ = self
                    .music
                    .tx
                    .send(media::Cmd::Shuffle(v["on"].as_bool().unwrap_or(false)));
            }
            "music.repeat" => {
                let n = v["v"].as_u64().unwrap_or(0).min(2) as u8;
                let _ = self.music.tx.send(media::Cmd::Repeat(n));
            }
            "music.copy" => {
                if let Some(n) = &self.music.now {
                    let text = if n.artist.is_empty() {
                        n.title.clone()
                    } else {
                        format!("{} — {}", n.artist, n.title)
                    };
                    copy_text(&text, false);
                }
            }
            "music.lyrics" => {
                if let Some(n) = self.music.now.clone() {
                    let q = format!("{} {} {}", n.artist, n.title, i18n::tr("paroles"));
                    let url = util::resolve_input(q.trim(), settings::engine(&self.settings.engine).url);
                    self.open_tab(&url, false);
                    self.window.set_visible(true);
                    self.window.set_minimized(false);
                    self.window.set_focus();
                }
            }
            "music.toggle" => {
                let _ = self.music.tx.send(media::Cmd::Toggle);
            }
            "music.next" => {
                let _ = self.music.tx.send(media::Cmd::Next);
            }
            "music.prev" => {
                let _ = self.music.tx.send(media::Cmd::Prev);
            }
            "music.seek" => {
                if let Some(ms) = v["ms"].as_u64() {
                    let _ = self.music.tx.send(media::Cmd::Seek(ms));
                }
            }
            "music.show" => {
                self.music.closed = false;
                self.open_music(true);
            }
            "music.close" => {
                self.music.closed = true;
                self.close_music();
            }
            "music.min" => {
                if let Some(m) = &self.music.pop {
                    m.window.set_minimized(true);
                }
            }
            "music.drag" => {
                if let Some(m) = &self.music.pop {
                    let _ = m.window.drag_window();
                }
            }
            "music.resize" => {
                use tao::window::ResizeDirection as D;
                let d = match sv("dir").as_str() {
                    "n" => Some(D::North),
                    "s" => Some(D::South),
                    "e" => Some(D::East),
                    "w" => Some(D::West),
                    "ne" => Some(D::NorthEast),
                    "nw" => Some(D::NorthWest),
                    "se" => Some(D::SouthEast),
                    "sw" => Some(D::SouthWest),
                    _ => None,
                };
                if let (Some(d), Some(m)) = (d, &self.music.pop) {
                    let _ = m.window.drag_resize_window(d);
                }
            }
            "music.top" => {
                let on = v["on"].as_bool().unwrap_or(false);
                self.settings.music_top = on;
                self.settings.music_asked = true;
                if let Some(m) = &self.music.pop {
                    m.window.set_always_on_top(on);
                }
                self.save_settings();
                self.sync_music();
                self.sync_panel();
            }
            "music.open" => {
                if sv("app") == "spotify" {
                    let _ = std::process::Command::new("explorer.exe").arg("spotify:").spawn();
                }
            }
            "music.set" => {
                match sv("k").as_str() {
                    "on" => self.settings.music_on = v["v"].as_bool().unwrap_or(true),
                    "top" => {
                        let on = v["v"].as_bool().unwrap_or(false);
                        self.settings.music_top = on;
                        self.settings.music_asked = true;
                        if let Some(m) = &self.music.pop {
                            m.window.set_always_on_top(on);
                        }
                        self.sync_music();
                    }
                    "bars" => {
                        self.settings.music_bars = v["v"].as_bool().unwrap_or(true);
                        self.update_bars();
                        self.sync_music();
                    }
                    "follow" => {
                        let f: String = sv("v").chars().filter(|c| c.is_ascii_alphanumeric()).take(40).collect();
                        self.settings.music_follow = f.clone();
                        let _ = self.music.tx.send(media::Cmd::Follow(f));
                    }
                    _ => {}
                }
                self.save_settings();
                self.sync_panel();
                self.sync_bar();
            }
            _ => {}
        }
    }

    fn mail_go(&mut self) {
        self.want_window(Want::Mail);
        if self.mail.token.is_none() && !self.mail.busy {
            self.mail_new();
        }
    }

    fn mail_new(&mut self) {
        if self.mail.busy {
            return;
        }
        if self.mail.wait_until.map(|w| w > Instant::now()).unwrap_or(false) {
            self.sync_panel();
            return;
        }
        if let Some(t) = self.mail.token.take() {
            std::thread::spawn(move || mail::delete(&t));
        }
        self.mail.clear();
        self.set_mail_html(None);
        self.mail.busy = true;
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            let _ = p.send_event(UserEvent::MailCreated(mail::create()));
        });
        self.sync();
    }

    fn mail_drop(&mut self) {
        if let Some(t) = self.mail.token.take() {
            std::thread::spawn(move || mail::delete(&t));
        }
        self.mail.clear();
        self.set_mail_html(None);
        self.sync();
    }

    fn on_mail_created(&mut self, r: Result<mail::Created, mail::Fail>) {
        self.mail.busy = false;
        match r {
            Ok(c) => {
                let now = Instant::now();
                self.mail.err = None;
                self.mail.wait_until = None;
                self.mail.until = Some(now + Duration::from_secs(c.left));
                self.mail.next = Some(now + mail::POLL);
                self.mail.address = c.address;
                self.mail.token = Some(c.token);
                if let Some(t) = self.ident_wait.take() {
                    self.ident_fill(t);
                } else {
                    copy_text(&self.mail.address, false);
                    self.toast_all("Adresse jetable copiée");
                }
            }
            Err(e) => {
                if let mail::Fail::Wait(s) = e {
                    self.mail.wait_until = Some(Instant::now() + Duration::from_secs(s));
                }
                self.mail.err = Some(e);
                if self.ident_wait.take().is_some() {
                    self.toast("Le mail jetable ne répond pas, réessaie dans un instant");
                }
            }
        }
        self.sync();
    }

    fn mail_poll(&mut self) {
        let Some(token) = self.mail.token.clone() else {
            return;
        };
        if self.mail.polling {
            return;
        }
        self.mail.polling = true;
        self.mail.next = Some(Instant::now() + mail::POLL);
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            let r = mail::inbox(&token);
            let _ = p.send_event(UserEvent::MailInbox(token, r));
        });
    }

    fn mail_expired(&mut self) {
        self.mail.token = None;
        self.mail.clear();
        self.set_mail_html(None);
        self.toast("Ton adresse jetable a expiré");
        self.sync();
    }

    fn on_mail_inbox(&mut self, token: String, r: Result<mail::Inbox, mail::Fail>) {
        self.mail.polling = false;
        if self.mail.token.as_deref() != Some(token.as_str()) {
            return;
        }
        match r {
            Ok(b) => {
                self.mail.until = Some(Instant::now() + Duration::from_secs(b.left));
                let fresh: Vec<mail::Item> = b
                    .items
                    .iter()
                    .filter(|i| !self.mail.known.contains(&i.id))
                    .cloned()
                    .collect();
                for i in &fresh {
                    self.mail.known.insert(i.id.clone());
                }
                if let Some(code) = fresh.iter().rev().find_map(|i| i.code.clone()) {
                    self.push_code(&code);
                }
                let changed = b.items != self.mail.items;
                self.mail.items = b.items;
                if let Some(top) = fresh.into_iter().next() {
                    self.mail.note = Some((top, Instant::now() + Duration::from_secs(20)));
                }
                if changed {
                    self.sync();
                }
            }
            Err(mail::Fail::Expired) => self.mail_expired(),
            Err(_) => {}
        }
    }

    fn mail_open(&mut self, id: &str) {
        let Some(token) = self.mail.token.clone() else {
            return;
        };
        if !self.mail.items.iter().any(|i| i.id == id) {
            return;
        }
        self.mail.read.insert(id.to_string());
        self.mail.open = Some(id.to_string());
        self.mail.msg = None;
        self.mail.msg_err = false;
        self.mail.images = false;
        if self.mail.note.as_ref().map(|(n, _)| n.id == id).unwrap_or(false) {
            self.mail.note = None;
        }
        self.set_mail_html(None);
        let id = id.to_string();
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            let r = mail::message(&token, &id).and_then(|m| mail::render(&token, &id, false).map(|h| (m, h)));
            let _ = p.send_event(UserEvent::MailMessage(token, r));
        });
        self.sync();
    }

    fn on_mail_message(&mut self, token: String, r: Result<(mail::Message, String), mail::Fail>) {
        if self.mail.token.as_deref() != Some(token.as_str()) {
            return;
        }
        match r {
            Ok((m, html)) => {
                if self.mail.open.as_deref() == Some(m.id.as_str()) {
                    self.mail.msg = Some(m);
                    self.set_mail_html(Some((html, false)));
                }
            }
            Err(mail::Fail::Expired) => return self.mail_expired(),
            Err(_) => self.mail.msg_err = true,
        }
        self.sync_panel();
    }

    fn mail_images(&mut self) {
        let (Some(token), Some(id)) = (self.mail.token.clone(), self.mail.open.clone()) else {
            return;
        };
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            let r = mail::render(&token, &id, true);
            let _ = p.send_event(UserEvent::MailRender(token, id, r));
        });
    }

    fn on_mail_render(&mut self, token: String, id: String, r: Result<String, mail::Fail>) {
        if self.mail.token.as_deref() != Some(token.as_str()) || self.mail.open.as_deref() != Some(id.as_str()) {
            return;
        }
        match r {
            Ok(html) => {
                self.mail.images = true;
                self.set_mail_html(Some((html, true)));
                self.sync_panel();
            }
            Err(mail::Fail::Expired) => self.mail_expired(),
            Err(_) => self.toast("Impossible d'afficher les images"),
        }
    }

    fn set_mail_html(&mut self, html: Option<(String, bool)>) {
        self.mail.view += 1;
        if let Ok(mut d) = self.start_html.write() {
            d.mail_html = html.map(|(h, i)| (Arc::new(h.into_bytes()), i));
        }
    }

    fn mail_op(&mut self, cmd: &str, v: &Value) {
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        match cmd {
            "mail.go" => self.mail_go(),
            "mail.new" => self.mail_new(),
            "mail.drop" => self.mail_drop(),
            "mail.copy" => {
                if !self.mail.address.is_empty() {
                    copy_text(&self.mail.address, false);
                    self.toast_all("Adresse jetable copiée");
                }
            }
            "mail.code" => {
                let code = s("code");
                if !code.is_empty() && code.chars().all(|c| c.is_ascii_digit()) {
                    copy_text(&code, false);
                    self.toast_all("Code copié");
                }
            }
            "mail.open" => {
                let id = s("id");
                if v["win"].as_bool().unwrap_or(false) {
                    self.want_window(Want::Mail);
                }
                self.mail_open(&id);
            }
            "mail.win" => self.want_window(Want::Mail),
            "mail.back" => {
                self.mail.open = None;
                self.mail.msg = None;
                self.set_mail_html(None);
                self.sync_panel();
            }
            "mail.images" => self.mail_images(),
            "mail.note" => {
                self.mail.note = None;
                self.sync_bar();
            }
            _ => {}
        }
    }

    fn mail_item_json(&self, i: &mail::Item) -> Value {
        json!({
            "id": i.id,
            "from": i.from,
            "name": i.name,
            "subject": i.subject,
            "at": i.at,
            "preview": i.preview,
            "parts": i.parts,
            "code": i.code,
            "read": self.mail.read.contains(&i.id),
        })
    }

    fn mail_json(&self) -> Value {
        let m = &self.mail;
        let wait = m
            .wait_until
            .map(|w| w.saturating_duration_since(Instant::now()).as_secs())
            .unwrap_or(0);
        let err = match &m.err {
            Some(mail::Fail::Wait(_)) if wait > 0 => json!({ "kind": "wait", "secs": wait }),
            Some(mail::Fail::Wait(_)) | None => Value::Null,
            Some(mail::Fail::Full) => json!({ "kind": "full" }),
            Some(_) => json!({ "kind": "net" }),
        };
        let msg = m.msg.as_ref().map(|x| {
            json!({
                "id": x.id,
                "from": x.from,
                "name": x.name,
                "subject": x.subject,
                "at": x.at,
                "code": x.code,
                "parts": x.parts.iter().map(|p| json!({ "name": p.name, "kind": p.kind, "size": p.size })).collect::<Vec<_>>(),
            })
        });
        json!({
            "address": m.address,
            "active": m.token.is_some(),
            "left": m.left_ms(),
            "total": 300000,
            "busy": m.busy,
            "err": err,
            "items": m.items.iter().map(|i| self.mail_item_json(i)).collect::<Vec<_>>(),
            "open": m.open,
            "msg": msg,
            "msgErr": m.msg_err,
            "images": m.images,
            "frame": format!("/mailrendu?v={}", m.view),
            "unread": m.unread(),
        })
    }

    fn mail_bar(&self) -> Value {
        let m = &self.mail;
        let note = m.note.as_ref().map(|(i, _)| self.mail_item_json(i));
        json!({
            "active": m.token.is_some(),
            "busy": m.busy,
            "left": m.left_ms(),
            "unread": m.unread(),
            "address": m.address,
            "note": note,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Phase {
    #[default]
    Idle,
    Checking,
    Fresh,
    Ask,
    Down,
    Ready,
    Failed,
}

#[derive(Default)]
struct Upd {
    phase: Phase,
    found: Option<update::Found>,
    got: u64,
    total: u64,
    bg: bool,
    then_restart: bool,
    manual: bool,
    hidden: bool,
    err: String,
    next: Option<Instant>,
}

impl Upd {
    fn pct(&self) -> Option<u64> {
        (self.total > 0).then(|| (self.got * 100 / self.total).min(100))
    }

    fn phase_name(&self) -> &'static str {
        match self.phase {
            Phase::Idle => "",
            Phase::Checking => "check",
            Phase::Fresh => "fresh",
            Phase::Ask => "ask",
            Phase::Down => "down",
            Phase::Ready => "ready",
            Phase::Failed => "fail",
        }
    }
}

impl App {
    fn upd_dir(&self) -> PathBuf {
        self.exe_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| self.paths.root.clone())
    }

    fn upd_startup(&mut self) {
        let dir = self.upd_dir();
        update::cleanup(&dir);
        if let Some(v) = update::staged(&dir) {
            self.upd.found = Some(update::Found {
                version: v,
                url: String::new(),
                sha256: None,
                size: None,
                notes: String::new(),
            });
            self.upd.phase = Phase::Ready;
        }
        self.upd.next = Some(Instant::now() + Duration::from_secs(8));
    }

    fn upd_skip(&self, f: &update::Found) -> bool {
        let done = &self.settings.update_done;
        !done.is_empty() && !update::newer(&f.version, done)
    }

    fn upd_check(&mut self, manual: bool) {
        if matches!(self.upd.phase, Phase::Checking | Phase::Down) {
            return;
        }
        if self.upd.phase == Phase::Ready {
            if manual {
                self.upd.hidden = false;
                self.sync();
            }
            return;
        }
        self.upd.phase = Phase::Checking;
        self.upd.manual = manual;
        self.upd.next = Some(Instant::now() + Duration::from_secs(6 * 3600));
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            let _ = p.send_event(UserEvent::UpdChecked(update::check()));
        });
        self.sync_panel();
    }

    fn on_upd_checked(&mut self, r: Result<Option<update::Found>, String>) {
        let manual = std::mem::take(&mut self.upd.manual);
        match r {
            Ok(Some(f)) if !self.upd_skip(&f) => {
                self.upd.found = Some(f);
                self.upd.err.clear();
                self.upd.phase = Phase::Ask;
                if self.settings.update_bg {
                    self.upd_download(true);
                    return;
                }
                self.upd.hidden = false;
            }
            Ok(_) => {
                self.upd.phase = Phase::Fresh;
                if manual {
                    self.toast("what est à jour");
                }
            }
            Err(e) => {
                self.upd.err = e;
                self.upd.phase = if manual { Phase::Failed } else { Phase::Idle };
                self.upd.hidden = true;
                if manual {
                    self.toast("Impossible de joindre whatbrowser.app");
                }
            }
        }
        self.sync();
    }

    fn upd_download(&mut self, bg: bool) {
        let Some(f) = self.upd.found.clone() else {
            return;
        };
        match self.upd.phase {
            Phase::Down => {
                self.upd.bg = bg;
                self.upd.hidden = bg;
                self.upd.then_restart = !bg;
                self.sync();
                return;
            }
            Phase::Ready => {
                if bg {
                    self.upd.hidden = true;
                    self.sync();
                } else {
                    self.upd_restart();
                }
                return;
            }
            _ => {}
        }
        self.upd.phase = Phase::Down;
        self.upd.bg = bg;
        self.upd.hidden = bg;
        self.upd.then_restart = !bg;
        self.upd.got = 0;
        self.upd.total = 0;
        self.upd.err.clear();
        let dir = self.upd_dir();
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            let tick = p.clone();
            let r = update::download(&f, &dir, &move |got: u64, total: u64| {
                let _ = tick.send_event(UserEvent::UpdProgress(got, total));
            });
            let _ = p.send_event(UserEvent::UpdDone(r.map(|_| ())));
        });
        if bg {
            self.toast("La mise à jour se télécharge en arrière-plan");
        }
        self.sync();
    }

    fn on_upd_done(&mut self, r: Result<(), String>) {
        match r {
            Ok(()) => {
                self.upd.phase = Phase::Ready;
                if std::mem::take(&mut self.upd.then_restart) {
                    self.upd_restart();
                    return;
                }
                self.upd.hidden = false;
                self.toast("Mise à jour prête : elle s'installera quand tu fermeras what");
            }
            Err(e) => {
                self.upd.phase = Phase::Failed;
                self.upd.err = e;
                self.upd.hidden = false;
                self.upd.then_restart = false;
            }
        }
        self.sync();
    }

    fn upd_restart(&mut self) {
        let Some(f) = self.upd.found.clone() else {
            return;
        };
        match update::apply(&self.exe_path) {
            Ok(()) => {
                self.settings.update_done = f.version;
                self.save_settings();
                self.upd.phase = Phase::Idle;
                self.begin_exit(true);
            }
            Err(e) => {
                self.upd.phase = Phase::Failed;
                self.upd.err = e;
                self.upd.hidden = false;
                self.sync();
            }
        }
    }

    fn upd_op(&mut self, cmd: &str) {
        match cmd {
            "upd.now" => self.upd_download(false),
            "upd.bg" => self.upd_download(true),
            "upd.later" => {
                self.upd.hidden = true;
                self.sync();
            }
            "upd.restart" => self.upd_restart(),
            "upd.retry" => {
                if self.upd.found.as_ref().map(|f| !f.url.is_empty()).unwrap_or(false) {
                    self.upd.phase = Phase::Ask;
                    self.upd_download(self.upd.bg);
                } else {
                    self.upd.phase = Phase::Idle;
                    self.upd.found = None;
                    self.upd_check(true);
                }
            }
            "upd.check" => self.upd_check(true),
            "upd.auto" => {
                self.settings.update_check = !self.settings.update_check;
                self.save_settings();
                self.sync_panel();
            }
            "upd.mode" => {
                self.settings.update_bg = !self.settings.update_bg;
                self.save_settings();
                self.sync_panel();
            }
            _ => {}
        }
    }

    fn upd_info(&self) -> Value {
        let ver = self
            .upd
            .found
            .as_ref()
            .map(|f| update::label(&f.version))
            .unwrap_or_default();
        json!({
            "phase": self.upd.phase_name(),
            "ver": ver,
            "pct": self.upd.pct(),
            "err": self.upd.err,
            "notes": self.upd.found.as_ref().map(|f| f.notes.clone()).unwrap_or_default(),
        })
    }

    fn upd_bar(&self) -> Value {
        let show =
            !self.upd.hidden && matches!(self.upd.phase, Phase::Ask | Phase::Down | Phase::Ready | Phase::Failed);
        if show {
            self.upd_info()
        } else {
            Value::Null
        }
    }

    fn upd_panel(&self) -> Value {
        let mut v = self.upd_info();
        v["cur"] = json!(update::label(update::current()));
        v["auto"] = json!(self.settings.update_check);
        v["bg"] = json!(self.settings.update_bg);
        v
    }
}

impl App {
    fn games_path(&self) -> PathBuf {
        self.paths.root.join("gaming.json")
    }

    fn side_rect(&self) -> Rect {
        let (_, h) = self.size();
        rect(0.0, TOP_H, SIDE_W, h - TOP_H)
    }

    fn set_side(&mut self, on: bool) {
        if on && self.side.is_none() {
            let th = settings::palette(&self.settings);
            let r = self.side_rect();
            if let Ok(v) = build_ui(
                &mut self.ctx,
                &self.window,
                "side",
                &self.proxy,
                &th,
                r,
                true,
                &self.start_html,
                0,
            ) {
                self.side = Some(v);
            }
        } else if !on {
            self.side = None;
        }
        self.side_cache.borrow_mut().clear();
        self.layout();
    }

    fn side_state(&self) -> String {
        let site = self.active_site();
        let list: Vec<Value> = self
            .games
            .list
            .iter()
            .map(|g| {
                let host = util::site_of_url(&g.url);
                json!({
                    "id": g.id,
                    "name": g.name,
                    "icon": g.icon,
                    "kind": g.kind(),
                    "on": !host.is_empty() && host == site && !self.settings_active(),
                })
            })
            .collect();
        json!({
            "theme": self.settings.theme,
            "vars": vars_json(&settings::palette(&self.settings).vars),
            "games": list,
            "frame": self.frame_json(0.0, TOP_H),
        })
        .to_string()
    }

    fn sync_side(&self) {
        let Some(side) = &self.side else {
            return;
        };
        let st = self.side_state();
        let mut cache = self.side_cache.borrow_mut();
        if *cache == st {
            return;
        }
        let _ = side.evaluate_script(&format!("window.whatState && whatState({st})"));
        *cache = st;
    }

    fn save_games(&mut self) {
        let p = self.games_path();
        self.games.save(&p);
        self.sync_side();
        self.sync_panel();
    }

    fn games_state(&self) -> Value {
        let list: Vec<Value> = self
            .games
            .list
            .iter()
            .map(|g| {
                json!({
                    "id": g.id, "name": g.name, "icon": g.icon, "kind": g.kind(),
                    "installed": g.installed(), "web": g.web, "url": g.url, "path": g.path,
                })
            })
            .collect();
        let catalog: Vec<Value> = games::CATALOG
            .iter()
            .filter(|k| !self.games.list.iter().any(|g| g.key == k.key))
            .map(|k| json!({ "key": k.key, "name": k.name, "app": !k.scheme.is_empty() }))
            .collect();
        json!({ "side": self.settings.games_side, "list": list, "catalog": catalog })
    }

    fn games_op(&mut self, v: &Value) {
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        let id = v["id"].as_u64().unwrap_or(0) as u32;
        match v["cmd"].as_str().unwrap_or("") {
            "games.open" => self.open_game(id, v["site"].as_bool().unwrap_or(false)),
            "games.add" => {
                if let Some(nid) = self.games.add_known(&s("key")) {
                    self.fetch_game_icon(nid);
                }
                self.save_games();
            }
            "games.addsite" => {
                let Some(url) = favs::normalize_url(&s("url")) else {
                    self.toast("Adresse pas valide (ex : twitch.tv)");
                    return;
                };
                let nid = self.games.add_site(&s("name"), &url);
                self.fetch_game_icon(nid);
                self.save_games();
            }
            "games.addprog" => self.pick_game_program(),
            "games.del" => {
                if let Some(g) = self.games.remove(id) {
                    if !g.icon.is_empty() {
                        let _ = fs::remove_file(self.icons_dir().join(&g.icon));
                    }
                }
                self.save_games();
            }
            "games.move" => {
                self.games.shift(id, v["dir"].as_i64().unwrap_or(0));
                self.save_games();
            }
            "games.web" => {
                if let Some(g) = self.games.get_mut(id) {
                    g.web = v["on"].as_bool().unwrap_or(false);
                }
                self.save_games();
            }
            "games.rename" => {
                let name: String = s("name").trim().chars().take(40).collect();
                if let Some(g) = self.games.get_mut(id) {
                    if !name.is_empty() {
                        g.name = name;
                    }
                }
                self.save_games();
            }
            "games.side" => {
                self.settings.games_side = v["on"].as_bool().unwrap_or(true);
                self.save_settings();
                let on = self.settings.games_side;
                self.set_side(on);
                self.refresh_start(false);
                self.sync_panel();
            }
            _ => {}
        }
    }

    fn open_game(&mut self, id: u32, force_site: bool) {
        let mut moved = false;
        if let Some(g) = self.games.get_mut(id) {
            if let Some(p) = g.resolve() {
                let p = p.to_string_lossy().to_string();
                if p != g.path {
                    g.path = p;
                    g.icon_exe = false;
                    moved = true;
                }
            }
        }
        if moved {
            self.fetch_game_icon(id);
        }
        let Some(action) = self.games.get(id).and_then(|g| g.action(force_site)) else {
            if self.games.get(id).map(|g| !g.path.is_empty()).unwrap_or(false) {
                self.toast("Impossible de lancer ce jeu : introuvable");
            }
            return;
        };
        match action {
            games::Action::Uri(u) | games::Action::Program(u) => {
                if !games::launch(&u) {
                    self.toast("Impossible de lancer ce raccourci");
                }
            }
            games::Action::Site(url) => {
                let host = util::site_of_url(&url);
                let found = self
                    .tabs
                    .iter()
                    .find(|t| !t.settings && !host.is_empty() && util::site_of_url(&t.url) == host)
                    .map(|t| t.id);
                match found {
                    Some(tid) if !force_site => self.select(tid),
                    _ => self.open_tab(&url, false),
                }
            }
        }
    }

    fn fetch_game_icon(&mut self, id: u32) {
        let Some(g) = self.games.get_mut(id) else {
            return;
        };
        g.tried = true;
        if let Some(src) = g.icon_source() {
            if let Some(b) = games::program_icon(&src) {
                g.icon_exe = true;
                self.on_game_icon(id, Some((b, "ico")));
                return;
            }
        }
        if !g.path.is_empty() {
            self.on_game_icon(id, None);
            return;
        }
        let url = g.url.clone();
        if url.is_empty() {
            return;
        }
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let _ = proxy.send_event(UserEvent::GameIcon(id, favs::fetch_icon_hd(&url)));
        });
    }

    fn refresh_games(&mut self) {
        let mut changed = false;
        for g in self.games.list.iter_mut() {
            if g.path.is_empty() {
                continue;
            }
            if let Some(p) = g.resolve() {
                let p = p.to_string_lossy().to_string();
                if p != g.path {
                    g.path = p;
                    g.icon_exe = false;
                    changed = true;
                }
            }
        }
        let ids: Vec<u32> = self
            .games
            .list
            .iter()
            .filter(|g| !g.tried || (!g.icon_exe && g.icon_source().is_some()))
            .map(|g| g.id)
            .collect();
        for id in ids {
            self.fetch_game_icon(id);
        }
        if changed {
            self.save_games();
        }
    }

    fn push_audio(&self) {
        let _ = self.audio_tx.send(audio::Msg::Config {
            device: self.settings.audio_device.clone(),
            volume: self.settings.audio_volume,
            mute: self.settings.audio_mute,
        });
    }

    fn store_my_theme(&mut self) {
        let id = self.settings.my_theme;
        let (bg, accent, text) = (
            self.settings.custom_bg.clone(),
            self.settings.custom_accent.clone(),
            self.settings.custom_text.clone(),
        );
        let look = self.settings.look();
        if let Some(t) = self.settings.my_themes.iter_mut().find(|t| t.id == id) {
            t.bg = bg;
            t.accent = accent;
            t.text = text;
            t.look = Some(look);
        }
    }

    fn theme_op(&mut self, v: &Value) {
        let id = v["id"].as_u64().unwrap_or(0) as u32;
        let name: String = v["name"].as_str().unwrap_or("").trim().chars().take(40).collect();
        match v["cmd"].as_str().unwrap_or("") {
            "mytheme.save" => {
                self.settings.auto_theme = false;
                let (bg, accent, text) = if self.settings.theme == "perso" {
                    (
                        self.settings.custom_bg.clone(),
                        self.settings.custom_accent.clone(),
                        self.settings.custom_text.clone(),
                    )
                } else {
                    let (b, a) = settings::base_colors(&self.settings.theme);
                    (b, a, String::new())
                };
                let nid = self.settings.my_next.max(1);
                self.settings.my_next = nid + 1;
                let name = if name.is_empty() {
                    format!("{} {nid}", i18n::tr("Thème"))
                } else {
                    name
                };
                let look = self.settings.look();
                if self.settings.my_theme == 0 {
                    self.settings.base_look = Some(look.clone());
                }
                self.settings.my_themes.push(settings::MyTheme {
                    id: nid,
                    name,
                    bg: bg.clone(),
                    accent: accent.clone(),
                    text: text.clone(),
                    look: Some(look),
                });
                self.settings.custom_bg = bg;
                self.settings.custom_accent = accent;
                self.settings.custom_text = text;
                self.settings.my_theme = nid;
                self.settings.theme = "perso".into();
                self.apply_theme(true);
            }
            "mytheme.apply" => {
                let Some(t) = self.settings.my_themes.iter().find(|t| t.id == id).cloned() else {
                    return;
                };
                self.settings.auto_theme = false;
                if self.settings.my_theme == 0 {
                    self.settings.base_look = Some(self.settings.look());
                }
                let look = t
                    .look
                    .clone()
                    .or_else(|| self.settings.base_look.clone())
                    .unwrap_or_else(|| self.settings.look());
                if t.look.is_none() {
                    if let Some(m) = self.settings.my_themes.iter_mut().find(|m| m.id == id) {
                        m.look = Some(look.clone());
                    }
                }
                self.settings.custom_bg = t.bg;
                self.settings.custom_accent = t.accent;
                self.settings.custom_text = t.text;
                self.settings.set_look(&look);
                self.settings.my_theme = id;
                self.settings.theme = "perso".into();
                self.apply_theme(true);
                self.gc_looks();
            }
            "mytheme.update" => {
                if self.settings.theme == "perso" && self.settings.my_theme == id {
                    self.store_my_theme();
                    self.save_settings();
                    self.gc_looks();
                    self.sync_panel();
                }
            }
            "mytheme.rename" => {
                if let Some(t) = self.settings.my_themes.iter_mut().find(|t| t.id == id) {
                    if !name.is_empty() {
                        t.name = name;
                    }
                }
                self.save_settings();
                self.sync_panel();
            }
            "mytheme.dup" => {
                let Some(mut t) = self.settings.my_themes.iter().find(|t| t.id == id).cloned() else {
                    return;
                };
                let nid = self.settings.my_next.max(1);
                self.settings.my_next = nid + 1;
                t.id = nid;
                t.name = format!("{} 2", t.name).chars().take(40).collect();
                self.settings.my_themes.push(t);
                self.save_settings();
                self.sync_panel();
            }
            "mytheme.export" => self.export_theme(id),
            "mytheme.import" => {
                let Some(p) = rfd::FileDialog::new()
                    .set_title(&i18n::tr("Importer un thème"))
                    .set_parent(&self.window)
                    .add_filter(&i18n::tr("Thème what"), &[themefile::EXT])
                    .pick_file()
                else {
                    return;
                };
                self.import_theme(p);
            }
            "mytheme.del" => {
                self.settings.my_themes.retain(|t| t.id != id);
                if self.settings.my_theme == id {
                    self.settings.my_theme = 0;
                    self.settings.base_look = None;
                }
                self.save_settings();
                self.gc_looks();
                self.sync_panel();
            }
            _ => {}
        }
    }

    fn theme_pack(&self, id: u32) -> Option<themefile::Pack> {
        let s = &self.settings;
        let (name, bg, accent, text, look) = if id == 0 {
            let (bg, accent, text) = if s.theme == "perso" {
                (s.custom_bg.clone(), s.custom_accent.clone(), s.custom_text.clone())
            } else {
                let (b, a) = settings::base_colors(&s.theme);
                (b, a, String::new())
            };
            let name = if s.theme == "perso" {
                s.my_themes
                    .iter()
                    .find(|t| t.id == s.my_theme)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| i18n::tr("Mon thème"))
            } else {
                settings::THEMES
                    .iter()
                    .find(|t| t.id == s.theme)
                    .map(|t| t.name.to_string())
                    .unwrap_or_else(|| i18n::tr("Mon thème"))
            };
            (name, bg, accent, text, s.look())
        } else {
            let t = s.my_themes.iter().find(|t| t.id == id)?;
            let look = t
                .look
                .clone()
                .or_else(|| s.base_look.clone())
                .unwrap_or_else(|| s.look());
            (t.name.clone(), t.bg.clone(), t.accent.clone(), t.text.clone(), look)
        };
        let file = |n: &str| Some(self.paths.root.join(n)).filter(|p| !n.is_empty() && p.is_file());
        Some(themefile::Pack {
            name,
            bg,
            accent,
            text,
            blur: look.bg_blur,
            dim: look.bg_dim,
            logo_size: look.logo_size,
            clock: look.clock.clone(),
            clock_pos: look.clock_pos.clone(),
            clock_font: look.clock_font.clone(),
            clock_size: look.clock_size,
            clock_sec: look.clock_sec,
            clock_color: look.clock_color.clone(),
            fond: file(&look.bg_image),
            logo: file(&look.logo_image),
            made_with: format!("what {}", update::label(update::current())),
        })
    }

    fn export_theme(&mut self, id: u32) {
        let Some(pack) = self.theme_pack(id) else {
            return;
        };
        let Some(picked) = rfd::FileDialog::new()
            .set_title(&i18n::tr("Exporter le thème"))
            .set_parent(&self.window)
            .set_file_name(themefile::file_name(&pack.name))
            .add_filter(&i18n::tr("Thème what"), &[themefile::EXT])
            .save_file()
        else {
            return;
        };
        let dest = if themefile::is_theme_file(&picked) {
            picked
        } else {
            let mut s = picked.into_os_string();
            s.push(".");
            s.push(themefile::EXT);
            PathBuf::from(s)
        };
        let big = pack
            .fond
            .as_ref()
            .map(|f| settings::is_video(&f.to_string_lossy()))
            .unwrap_or(false);
        if big {
            self.toast("Export du thème…");
        }
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let r = themefile::export(&pack, &dest).map(|_| {
                dest.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default()
            });
            let _ = proxy.send_event(UserEvent::ThemeSaved(r));
        });
    }

    fn on_theme_saved(&mut self, r: Result<String, String>) {
        match r {
            Ok(name) => self.toast(&format!("Thème exporté : {name}")),
            Err(e) => self.toast(&format!("Export impossible : {e}")),
        }
    }

    fn import_theme(&mut self, file: PathBuf) {
        let root = self.paths.root.clone();
        let from = self.settings.bg_version.max(self.settings.logo_version) + 1;
        let big = fs::metadata(&file).map(|m| m.len() > 8 * 1024 * 1024).unwrap_or(false);
        if big {
            self.toast("Import du thème…");
        }
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let r = themefile::import(&file, &root, from);
            let _ = proxy.send_event(UserEvent::ThemeLoaded(r));
        });
    }

    fn on_theme_loaded(&mut self, r: Result<themefile::Loaded, String>) {
        let t = match r {
            Ok(t) => t,
            Err(e) => {
                self.toast(&format!("Import impossible : {e}"));
                return;
            }
        };
        let nid = self.settings.my_next.max(1);
        self.settings.my_next = nid + 1;
        let taken = |n: &str| self.settings.my_themes.iter().any(|m| m.name == n);
        let mut name = t.name.clone();
        let mut k = 2;
        while taken(&name) {
            name = format!("{} {k}", t.name).chars().take(40).collect();
            k += 1;
        }
        self.settings.my_themes.push(settings::MyTheme {
            id: nid,
            name: name.clone(),
            bg: t.bg,
            accent: t.accent,
            text: t.text,
            look: Some(settings::Look {
                bg_image: t.fond,
                bg_blur: t.blur,
                bg_dim: t.dim,
                logo_image: t.logo,
                logo_size: t.logo_size,
                clock: t.clock,
                clock_pos: t.clock_pos,
                clock_font: t.clock_font,
                clock_size: t.clock_size,
                clock_sec: t.clock_sec,
                clock_color: t.clock_color,
            }),
        });
        self.theme_op(&json!({ "cmd": "mytheme.apply", "id": nid }));
        self.set_panel(true, Some("look"));
        self.toast(&format!("Thème importé : {name}"));
    }

    fn on_game_icon(&mut self, id: u32, icon: Option<(Vec<u8>, &'static str)>) {
        let dir = self.icons_dir();
        let Some(g) = self.games.get_mut(id) else {
            return;
        };
        if let Some((bytes, ext)) = icon {
            let _ = fs::create_dir_all(&dir);
            let name = format!("g{id}.{ext}");
            if fs::write(dir.join(&name), bytes).is_ok() {
                if !g.icon.is_empty() && g.icon != name {
                    let _ = fs::remove_file(dir.join(&g.icon));
                }
                g.icon = name;
            }
        }
        self.save_games();
    }

    fn pick_game_program(&mut self) {
        let Some(p) = rfd::FileDialog::new()
            .set_parent(&self.window)
            .set_title(&i18n::tr("Choisir un jeu ou un programme"))
            .add_filter(&i18n::tr("Jeux et programmes"), &["exe", "lnk", "url", "bat"])
            .pick_file()
        else {
            return;
        };
        let id = self.games.add_program(&p);
        self.fetch_game_icon(id);
        self.save_games();
    }

    fn refresh_ext_detail(&mut self) {
        self.ext_detail = self.ext_open.as_ref().and_then(|id| {
            let dir = self.paths.ext.join(id);
            if !dir.join("manifest.json").exists() {
                return None;
            }
            let mut d = extensions::details(&dir);
            d["custom"] = match self.settings.ext_sites.get(id) {
                Some(list) => json!(list),
                None => Value::Null,
            };
            Some(d)
        });
    }

    fn apply_ext_sites(&mut self, id: &str) {
        let dir = self.paths.ext.join(id);
        let r = extensions::set_sites(&dir, self.settings.ext_sites.get(id).map(|l| l.as_slice()));
        self.save_settings();
        match r {
            Ok(()) => {
                self.needs_restart = true;
                self.ext_msg = "Accès aux sites changé : redémarre what pour l'appliquer.".into();
            }
            Err(e) => self.ext_msg = format!("Échec : {e}"),
        }
        self.refresh_ext_detail();
        self.sync_panel();
    }

    fn update_exts(&mut self, only: Option<String>) {
        if self.ext_updating {
            return;
        }
        let list: Vec<(String, String)> = extensions::installed(&self.paths.ext)
            .into_iter()
            .filter(|e| !extensions::is_local(&e.path))
            .filter(|e| only.as_ref().map(|o| *o == e.id).unwrap_or(true))
            .map(|e| (e.id, e.version))
            .collect();
        if list.is_empty() {
            return;
        }
        self.ext_updating = true;
        self.ext_update_err = 0;
        self.ext_msg = "Recherche de mises à jour…".into();
        self.sync_panel();
        let dir = self.paths.ext.clone();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let n = list.len();
            for (i, (id, ver)) in list.into_iter().enumerate() {
                let r = extensions::check_update(&id, &dir, &ver);
                let _ = proxy.send_event(UserEvent::ExtUpdate(id, r, i + 1 == n));
            }
        });
    }

    fn on_ext_update(&mut self, id: String, r: Result<Option<String>, String>, last: bool) {
        match r {
            Ok(Some(v)) => {
                self.ext_ready.insert(id, v);
                self.needs_restart = true;
            }
            Ok(None) => {}
            Err(_) => self.ext_update_err += 1,
        }
        if last {
            self.ext_updating = false;
            self.ext_msg = if !self.ext_ready.is_empty() {
                "Mises à jour prêtes : redémarre what pour les installer.".into()
            } else if self.ext_update_err > 0 {
                "Vérification impossible pour certaines extensions.".into()
            } else {
                "Tout est à jour.".into()
            };
            let m = self.ext_msg.clone();
            self.toast(&m);
        }
        self.sync_panel();
    }

    fn load_unpacked_ext(&mut self) {
        let Some(dir) = rfd::FileDialog::new()
            .set_parent(&self.window)
            .set_title(&i18n::tr("Dossier de l'extension (avec manifest.json)"))
            .pick_folder()
        else {
            return;
        };
        match extensions::load_unpacked(&dir, &self.paths.ext) {
            Ok(path) => self.on_ext_done(Ok(path.to_string_lossy().to_string()), true),
            Err(e) => {
                self.ext_msg = format!("Échec : {e}");
                self.sync_panel();
            }
        }
    }

    fn backup_source(&self, with_vault: bool) -> backup::Source {
        backup::Source {
            root: self.paths.root.clone(),
            settings: self.paths.settings.clone(),
            files: self.settings.look_files().into_iter().collect(),
            exts: extensions::installed(&self.paths.ext)
                .into_iter()
                .filter(|e| !extensions::is_local(&e.path))
                .map(|e| e.id)
                .collect(),
            vault: with_vault.then(|| self.paths.vault.clone()),
        }
    }

    fn start_backup(&mut self, kind: &'static str, with_vault: bool) {
        if self.backup_busy {
            return;
        }
        self.save_settings();
        let fp = self.favs_path();
        self.favs.save(&fp);
        let gp = self.games_path();
        self.games.save(&gp);
        self.backup_busy = true;
        self.sync_panel();
        let src = self.backup_source(with_vault);
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let r = backup::create(&src, kind).map(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default()
            });
            let _ = proxy.send_event(UserEvent::BackupDone(kind, r));
        });
    }

    fn on_backup_done(&mut self, kind: &str, r: Result<String, String>) {
        self.backup_busy = false;
        self.backup_cache.borrow_mut().take();
        if let Some((file, with_vault)) = self.restore_after.take() {
            match backup::stage(&self.paths.root, &file, with_vault) {
                Ok(()) => {
                    self.toast("Restauration : what redémarre…");
                    self.begin_exit(true);
                    return;
                }
                Err(e) => self.toast(&format!("Échec : {e}")),
            }
        } else if kind == "manuelle" {
            match &r {
                Ok(_) => self.toast("Sauvegarde créée"),
                Err(e) => self.toast(&format!("Échec : {e}")),
            }
        }
        self.sync_panel();
    }

    fn backup_state(&self) -> Value {
        if let Some(v) = self.backup_cache.borrow().as_ref() {
            let mut v = v.clone();
            v["busy"] = json!(self.backup_busy || self.restore_after.is_some());
            v["auto"] = json!(self.settings.backup_auto);
            return v;
        }
        let list: Vec<Value> = backup::list(&self.paths.root)
            .iter()
            .map(|b| {
                json!({
                    "name": b.name, "kind": b.kind, "created": b.created, "size": b.size,
                    "vault": b.vault, "exts": b.exts, "version": b.version,
                })
            })
            .collect();
        let v = json!({
            "list": list,
            "dir": backup::dir(&self.paths.root).to_string_lossy(),
            "busy": self.backup_busy || self.restore_after.is_some(),
            "auto": self.settings.backup_auto,
        });
        *self.backup_cache.borrow_mut() = Some(v.clone());
        v
    }

    fn backup_op(&mut self, v: &Value) {
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        match v["cmd"].as_str().unwrap_or("") {
            "backup.create" => self.start_backup("manuelle", v["vault"].as_bool().unwrap_or(true)),
            "backup.auto" => {
                self.settings.backup_auto = v["on"].as_bool().unwrap_or(true);
                self.save_settings();
                self.sync_panel();
            }
            "backup.restore" => {
                let Some(p) = backup::path_of(&self.paths.root, &s("name")) else {
                    return;
                };
                if self.backup_busy {
                    return;
                }
                self.restore_after = Some((p, v["vault"].as_bool().unwrap_or(false)));
                self.start_backup("avant", true);
            }
            "backup.delete" => {
                if let Some(p) = backup::path_of(&self.paths.root, &s("name")) {
                    let _ = fs::remove_file(p);
                }
                self.backup_cache.borrow_mut().take();
                self.sync_panel();
            }
            "backup.folder" => {
                let d = backup::dir(&self.paths.root);
                let _ = fs::create_dir_all(&d);
                let _ = std::process::Command::new("explorer.exe").arg(&d).spawn();
            }
            "backup.export" => {
                let name = s("name");
                let Some(p) = backup::path_of(&self.paths.root, &name) else {
                    return;
                };
                if let Some(dest) = rfd::FileDialog::new()
                    .set_parent(&self.window)
                    .set_title(&i18n::tr("Exporter la sauvegarde"))
                    .set_file_name(&name)
                    .add_filter("what", &[backup::EXT])
                    .save_file()
                {
                    match fs::copy(&p, &dest) {
                        Ok(_) => self.toast("Sauvegarde exportée"),
                        Err(e) => self.toast(&format!("Échec : {e}")),
                    }
                }
            }
            "backup.import" => {
                if let Some(f) = rfd::FileDialog::new()
                    .set_parent(&self.window)
                    .set_title(&i18n::tr("Importer une sauvegarde"))
                    .add_filter("what", &[backup::EXT])
                    .pick_file()
                {
                    match backup::import(&self.paths.root, &f) {
                        Ok(_) => self.toast("Sauvegarde importée"),
                        Err(e) => self.toast(&e),
                    }
                    self.backup_cache.borrow_mut().take();
                    self.sync_panel();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--uninstall") {
        setup::run(setup::Mode::Uninstall);
        return;
    }
    let target = args.iter().find(|a| !a.starts_with("--")).map(|a| launch_target(a));
    if target.is_none() && setup::needs_install() {
        setup::run(setup::Mode::Install);
        return;
    }
    let paths = util::Paths::resolve();
    let pipe = instance::pipe_name(&paths.root);
    let old = args
        .iter()
        .find_map(|a| a.strip_prefix("--restart="))
        .and_then(|p| p.parse::<u32>().ok());
    if let Some(pid) = old {
        if instance::wait_exit(pid, 15_000) {
            std::thread::sleep(Duration::from_millis(300));
            if instance::send(&pipe, instance::FOCUS) {
                return;
            }
        }
    } else if args.iter().any(|a| a == "--restart") {
        std::thread::sleep(Duration::from_millis(700));
    } else if instance::send(&pipe, target.as_deref().unwrap_or("")) {
        return;
    }
    let discord = if args.iter().any(|a| a == "--discord") {
        Some(true)
    } else if args.iter().any(|a| a == "--no-discord") {
        Some(false)
    } else {
        None
    };
    run_browser(paths, pipe, target, discord);
}

fn plural(n: usize) -> &'static str {
    if n > 1 {
        "s"
    } else {
        ""
    }
}

fn site_from_input(s: &str) -> String {
    let s = s.trim();
    if let Some(i) = s.find("://") {
        let scheme = s[..i].to_ascii_lowercase();
        if scheme != "http" && scheme != "https" {
            return String::new();
        }
        return util::site_of_url(s);
    }
    let host = s.split(['/', ':', '?', '#']).next().unwrap_or("");
    if !host.contains('.') || host.contains(char::is_whitespace) {
        return String::new();
    }
    util::site_of_host(host)
}

fn launch_target(arg: &str) -> String {
    let a = arg.trim().trim_matches('"');
    let lower = a.to_ascii_lowercase();
    if ["http://", "https://", "file:", "about:", "ftp://"]
        .iter()
        .any(|p| lower.starts_with(p))
    {
        return a.to_string();
    }
    let p = Path::new(a);
    if p.exists() {
        let full = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let s = full.to_string_lossy().trim_start_matches(r"\\?\").to_string();
        if let Ok(u) = url::Url::from_file_path(&s) {
            return u.to_string();
        }
    }
    util::resolve_input(a, settings::engine("ddg").url)
}

fn theme_target(t: &str) -> Option<PathBuf> {
    let t = t.trim();
    if !t.to_ascii_lowercase().starts_with("file:") {
        return None;
    }
    let p = url::Url::parse(t).ok()?.to_file_path().ok()?;
    (themefile::is_theme_file(&p) && p.is_file()).then_some(p)
}

fn run_browser(paths: util::Paths, pipe: String, target: Option<String>, discord: Option<bool>) {
    util::scrub_profile(&paths.web);
    extensions::cleanup_tmp(&paths.ext);
    let restored = backup::apply_pending(&paths.root, &paths.settings, &paths.vault);
    let settings = settings::Settings::load(&paths.settings);
    i18n::set(&i18n::resolve(&settings.lang));
    extensions::apply_updates(&paths.ext, &settings.ext_sites);
    let th = settings::palette(&settings);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    use tao::platform::windows::WindowBuilderExtWindows;
    let window = match WindowBuilder::new()
        .with_title("what")
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 420.0))
        .with_window_icon(star_icon(th.dark))
        .with_theme(Some(window_theme(th.dark)))
        .with_decorations(settings.frame_native)
        .with_undecorated_shadow(true)
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(e) => {
            util::fatal(&paths.root, &e.to_string());
            return;
        }
    };
    paint_titlebar(&window, &th);
    {
        use tao::platform::windows::WindowExtWindows;
        let p = proxy.clone();
        stream::install(window.hwnd() as isize, settings.anti_stream, move |on| {
            let _ = p.send_event(UserEvent::Stream(on));
        });
        let p = proxy.clone();
        tray::install(window.hwnd() as isize, move |show| {
            let _ = p.send_event(UserEvent::Tray(show));
        });
    }

    let favs = favs::Favs::load(&paths.root.join("favoris.json"));
    let games = games::Games::load(&paths.root.join("gaming.json"));
    let (p_audio, p_adopt) = (proxy.clone(), proxy.clone());
    let audio_tx = audio::start(
        settings.audio_device.clone(),
        settings.audio_volume,
        settings.audio_mute,
        move |list, def| {
            let _ = p_audio.send_event(UserEvent::Audio(list, def));
        },
        move |dev| {
            let _ = p_adopt.send_event(UserEvent::AudioAdopt(dev));
        },
    );
    let p_media = proxy.clone();
    let music_tx = media::start(settings.music_follow.clone(), move |now, sources| {
        let _ = p_media.send_event(UserEvent::Media(now, sources));
    });
    let bars_on = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let p_bars = proxy.clone();
    audio::bars(bars_on.clone(), move |v| {
        let _ = p_bars.send_event(UserEvent::Bars(v));
    });
    let p_rpc = proxy.clone();
    let rpc_tx = discord::start(move |l| {
        let _ = p_rpc.send_event(UserEvent::Discord(l));
    });
    let p_mix = proxy.clone();
    let mix_tx = audio::mixer(move |m| {
        let _ = p_mix.send_event(UserEvent::Mix(m));
    });
    let music = Music {
        tx: music_tx,
        mix: mix_tx,
        vol: None,
        vol_at: None,
        now: None,
        sources: Vec::new(),
        pop: None,
        want_focus: false,
        closed: false,
        save_at: None,
        auto_at: None,
        failed: false,
        track: String::new(),
        cover_v: 0,
        bars_on,
    };
    let start_html = Arc::new(RwLock::new(StartData {
        html: String::new(),
        bg: None,
        bg_key: String::new(),
        logo: None,
        logo_key: String::new(),
        icons: paths.root.join("icones"),
        ui_page: String::new(),
        mail_page: String::new(),
        alert_page: String::new(),
        music_page: String::new(),
        mail_html: None,
        cover: None,
        sound_tab: None,
        sound_key: None,
    }));

    set_browser_args(settings.webrtc_guard);
    let mut ctx = WebContext::new(Some(paths.web.clone()));
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    let bar = match build_ui(
        &mut ctx,
        &window,
        "bar",
        &proxy,
        &th,
        rect(0.0, 0.0, size.width, TOP_H),
        true,
        &start_html,
        0,
    ) {
        Ok(v) => v,
        Err(e) => {
            util::fatal(&paths.root, &e.to_string());
            return;
        }
    };

    for e in extensions::installed(&paths.ext) {
        let enabled = !settings.disabled_exts.contains(&e.id);
        load_extension(&bar, &e.id, &e.path, enabled, &proxy);
    }

    let seen: BTreeSet<String> = fs::read_to_string(&paths.seen)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let vault = vault::Vault::new(paths.vault.clone());

    let mut app = App {
        window,
        proxy,
        ctx,
        bar,
        tabs: Vec::new(),
        active: 0,
        next_id: 1,
        detached: Vec::new(),
        next_group: 1,
        current_group: 0,
        panel_page: (0, String::new()),
        prev_web: None,
        paths,
        settings,
        start_html,
        seen,
        seen_dirty: false,
        vault,
        vault_error: None,
        pending_login: None,
        pending_save: false,
        pending_update: false,
        step_user: None,
        import_note: None,
        ext_busy: false,
        ext_msg: String::new(),
        ext_query: String::new(),
        ext_found: None,
        ext_searching: false,
        needs_restart: false,
        last_clean: None,
        clean_at: None,
        next_tick: Instant::now(),
        exit_at: None,
        restart: false,
        downloads: Vec::new(),
        last_dl_dir: None,
        dl_diag: VecDeque::new(),
        started: Instant::now(),
        popup: None,
        popup_seq: 0,
        popup_closed: None,
        ext_icons: RefCell::new(HashMap::new()),
        offer_tab: None,
        last_dark: None,
        favs,
        is_default: defaut::is_default(),
        spare: None,
        spare_at: Some(Instant::now() + Duration::from_millis(2500)),
        side: None,
        side_cache: RefCell::new(String::new()),
        full: None,
        exe_path: std::env::current_exe().unwrap_or_default(),
        upd: Upd::default(),
        mail: mail::State::default(),
        games,
        ext_open: None,
        ext_detail: None,
        ext_updating: false,
        ext_ready: BTreeMap::new(),
        ext_update_err: 0,
        backup_busy: false,
        backup_cache: RefCell::new(None),
        restore_after: None,
        audio_tx,
        audio_list: Vec::new(),
        audio_default: String::new(),
        mail_win: None,
        rpc_tx,
        rpc_link: discord::Link::Off,
        rpc_key: String::new(),
        rpc_since: media::now_ms() / 1000,
        graveyard: Vec::new(),
        want: Vec::new(),
        music,
        ident: None,
        ident_tab: None,
        ident_wait: None,
        code_pending: None,
        pw_salt: rand::random(),
        pw_seen: HashMap::new(),
        pw_warned: HashSet::new(),
        mine_sites: BTreeSet::new(),
        dl_danger: None,
        list_count: 0,
        list_busy: false,
        list_next: Instant::now() + Duration::from_secs(6 * 3600),
        meter: procs::Meter::default(),
        hog_next: Instant::now() + Duration::from_secs(30),
        quick: None,
        quick_js: String::new(),
        quick_x: (0.0, 1.0),
    };
    app.sync_guard();
    app.load_list(false);
    if app.settings.games_side {
        app.set_side(true);
    }

    app.clean(true, None);
    app.refresh_start(false);
    app.push_dl_cfg();
    let theme_file = target.as_deref().and_then(theme_target);
    if theme_file.is_some() {
        app.open_tab(START_URL, false);
    } else {
        app.open_tab(target.as_deref().unwrap_or(START_URL), false);
    }

    let p_remote = app.proxy.clone();
    instance::serve(pipe, move |msg| p_remote.send_event(UserEvent::Remote(msg)).is_ok());
    if let Ok(exe) = std::env::current_exe() {
        defaut::refresh(&exe);
        defaut::themes(&exe);
    }
    if let Some(p) = theme_file {
        app.import_theme(p);
    }
    if let Some(join) = discord {
        if app.settings.discord_ask {
            app.settings.discord_ask = false;
            app.save_settings();
            app.refresh_start(false);
            if join {
                app.open_tab(util::DISCORD_URL, false);
            }
        }
    }
    app.upd_startup();
    let missing: Vec<u32> = app.favs.list.iter().filter(|f| !f.tried).map(|f| f.id).collect();
    for id in missing {
        app.fetch_icon(id);
    }
    app.refresh_games();
    if let Some(ids) = restored {
        let have: BTreeSet<String> = extensions::installed(&app.paths.ext)
            .into_iter()
            .map(|e| e.id)
            .collect();
        let want: Vec<String> = ids
            .into_iter()
            .filter(|id| extensions::parse_id(id).as_deref() == Some(id.as_str()) && !have.contains(id))
            .collect();
        app.install_exts(want);
        app.toast("Sauvegarde restaurée");
    } else if app.settings.backup_auto && backup::auto_due(&app.paths.root) {
        app.start_backup("auto", true);
    }

    app.update_presence();
    if !app.settings.first_run_done {
        app.settings.first_run_done = true;
        app.save_settings();
        app.install_exts(vec![
            extensions::DEFAULT_ID.to_string(),
            extensions::POPULAR[1].id.to_string(),
        ]);
    }

    event_loop.run(move |event, target, control_flow| {
        match event {
            Event::WindowEvent { window_id, event, .. } if window_id != app.window.id() => {
                app.on_extra(window_id, event)
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => app.hide_to_tray(),
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                app.layout();
                app.apply_memory();
            }
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { .. },
                ..
            } => app.layout(),
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => app.recheck_default(),
            Event::UserEvent(ev) => app.on_user(ev),
            _ => {}
        }
        if !app.want.is_empty() && app.exit_at.is_none() {
            app.make_windows(target);
        }
        let now = Instant::now();
        if let Some(at) = app.exit_at {
            if now >= at {
                if std::mem::take(&mut app.restart) {
                    let _ = std::process::Command::new(&app.exe_path)
                        .arg(format!("--restart={}", std::process::id()))
                        .spawn();
                }
                *control_flow = ControlFlow::Exit;
                return;
            }
        }
        app.tick(now);
        *control_flow = ControlFlow::WaitUntil(app.next_wake());
    });
}

impl App {
    fn page_cfg(&self) -> Value {
        json!({
            "clean": self.settings.clean_links,
            "scrub": self.settings.scrub_images,
            "clip": self.settings.guard_on,
            "ident": self.settings.ident_on,
            "https": self.settings.https_up,
        })
    }

    fn push_page_cfg(&self) {
        let cfg = self.page_cfg().to_string();
        for t in self.tabs.iter().chain(self.spare.iter()) {
            if !t.key.is_empty() {
                let k = Value::String(t.key.clone());
                let _ = t
                    .view
                    .evaluate_script(&format!("window.__whatCfg && __whatCfg({k}, {cfg})"));
            }
        }
    }

    fn sync_guard(&self) {
        CLEAN_ON.with(|c| c.set(self.settings.clean_links));
        HTTPS_ON.with(|c| c.set(self.settings.https_up));
        guard::GUARD.with(|g| {
            let mut g = g.borrow_mut();
            g.on = self.settings.guard_on;
            g.mine = self.mine_sites.iter().cloned().collect();
        });
    }

    fn pw_hash(&self, pass: &str) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        Sha256::new()
            .chain_update(self.pw_salt)
            .chain_update(pass.as_bytes())
            .finalize()
            .into()
    }

    fn learn_vault(&mut self) {
        if !self.vault.unlocked() {
            return;
        }
        let mut seen: HashMap<[u8; 32], Vec<String>> = HashMap::new();
        let mut sites = Vec::new();
        for e in &self.vault.entries {
            if !e.site.is_empty() {
                sites.push(e.site.clone());
            }
            if e.pass.chars().count() >= 6 {
                seen.entry(self.pw_hash(&e.pass)).or_default().push(e.site.clone());
            }
        }
        self.mine_sites.extend(sites);
        self.pw_seen = seen;
        self.sync_guard();
    }

    fn pw_check(&mut self, id: u32, pass: &str) {
        if !self.settings.guard_on || pass.chars().count() < 6 || self.pw_seen.is_empty() {
            return;
        }
        let Some(tab) = self.tab(id) else { return };
        let url = tab.view.url().unwrap_or_default();
        let site = util::site_of_url(&url);
        if site.is_empty() {
            return;
        }
        let h = self.pw_hash(pass);
        let Some(sites) = self.pw_seen.get(&h) else { return };
        if sites.iter().any(|s| *s == site || guard::same_owner(s, &site)) {
            return;
        }
        let other = sites[0].clone();
        let host = clean::host_of(&url);
        let sus = guard_url(&url).is_some() || guard::is_ip(&host) || url.starts_with("http://");
        let key = format!("{site}\n{other}");
        if !sus && self.pw_warned.contains(&key) {
            return;
        }
        self.pw_warned.insert(key);
        if let Some(t) = self.tab_mut(id) {
            t.warn = Some(guard::Verdict {
                block: false,
                why: if sus { "pwreuse" } else { "pwsame" },
                like: other,
                mine: true,
            });
        }
        self.sync_bar();
    }

    fn login_warn(&mut self, id: u32) -> String {
        if !self.settings.guard_on {
            return String::new();
        }
        let Some(t) = self.tab(id) else {
            return String::new();
        };
        let url = t.view.url().unwrap_or_default();
        let host = clean::host_of(&url);
        if host.is_empty() || host == "localhost" || host.ends_with(".localhost") {
            return String::new();
        }
        let why = if let Some(v) = &t.warn {
            Some(v.why)
        } else if guard::is_ip(&host) {
            Some("ip")
        } else if url.starts_with("http://") {
            Some("http")
        } else {
            None
        };
        let Some(why) = why else {
            return String::new();
        };
        let like = t.warn.as_ref().map(|v| v.like.clone()).unwrap_or_default();
        if t.warn.is_none() {
            if let Some(t) = self.tab_mut(id) {
                t.warn = Some(guard::Verdict {
                    block: false,
                    why,
                    like: like.clone(),
                    mine: false,
                });
            }
            self.sync_bar();
        }
        let msg = match why {
            "ip" => i18n::tr("Page de connexion sans nom de site, seulement une adresse IP."),
            "http" => i18n::tr("Page non chiffrée : ce que tu tapes ici peut être lu sur le réseau."),
            "fakecaptcha" => i18n::tr("Ce site a voulu te faire coller une commande dans Windows. Ne tape rien ici."),
            "mixed" => {
                i18n::tr("L'adresse de ce site mélange plusieurs alphabets, comme les sites qui en imitent d'autres.")
            }
            "pwreuse" => i18n::tr("Attention : ce site n'est pas {0}.").replace("{0}", &like),
            _ => String::new(),
        };
        msg
    }

    fn on_phish(&mut self, id: u32, url: String, v: guard::Verdict) {
        let host = clean::host_of(&url);
        let site = util::site_of_host(&host);
        let enc = |s: &str| url::form_urlencoded::byte_serialize(s.as_bytes()).collect::<String>();
        let target = format!(
            "{ALERT_URL}?w={}&l={}&s={}&h={}&p={}&m={}",
            v.why,
            enc(&v.like),
            enc(&guard::unicode_host(&site)),
            enc(&guard::unicode_host(&host)),
            enc(&host),
            u8::from(v.mine)
        );
        if let Some(t) = self.tab_mut(id) {
            t.alert = Some(url);
            t.warn = None;
            let _ = t.view.load_url(&target);
        }
    }

    fn guard_go(&mut self, id: u32) {
        let Some(t) = self.tab_mut(id) else { return };
        if !t.view.url().unwrap_or_default().starts_with(ALERT_URL) {
            return;
        }
        let Some(url) = t.alert.take() else { return };
        let site = util::site_of_host(&clean::host_of(&url));
        guard::GUARD.with(|g| {
            g.borrow_mut().allow.insert(site);
        });
        BYPASS.with(|b| b.borrow_mut().insert(url.clone()));
        let _ = t.view.load_url(&url);
    }

    fn guard_bar(&self) -> Value {
        if let Some((_, url, sug, r)) = &self.dl_danger {
            return json!({ "kind": "file", "why": r, "name": dl_name(url, sug) });
        }
        if self.settings_active() {
            return Value::Null;
        }
        match self.active_tab().and_then(|t| t.warn.as_ref().map(|v| (t, v))) {
            Some((t, v)) => json!({
                "kind": "page",
                "why": v.why,
                "like": v.like,
                "site": util::site_of_url(&t.url),
            }),
            None => Value::Null,
        }
    }

    fn guard_op(&mut self, cmd: &str, v: &Value) {
        match cmd {
            "guard.leave" => {
                let id = self.active;
                if let Some(t) = self.tab_mut(id) {
                    t.warn = None;
                    let _ = t.view.evaluate_script(&format!(
                        "history.length > 1 ? history.back() : location.replace({:?})",
                        START_URL
                    ));
                }
            }
            "guard.ignore" => {
                let id = self.active;
                if let Some(t) = self.tab_mut(id) {
                    t.warn = None;
                    let site = util::site_of_url(&t.url);
                    if !site.is_empty() {
                        guard::GUARD.with(|g| {
                            g.borrow_mut().allow.insert(site);
                        });
                    }
                }
            }
            "guard.dlno" => {
                if let Some((id, ..)) = self.dl_danger.take() {
                    let _ = dl_answer(id, None);
                    self.toast("Téléchargement annulé");
                }
            }
            "guard.dlgo" => {
                if let Some((id, url, sug, _)) = self.dl_danger.take() {
                    if self.settings.dl_ask {
                        self.on_dl_ask(id, url, sug);
                    } else {
                        let dir = self.dl_dir();
                        let _ = fs::create_dir_all(&dir);
                        let target = unique_path(&dir.join(dl_name(&url, &sug)));
                        if let Some(path) = dl_answer(id, Some(&target)) {
                            self.on_dl_started(id, url, path);
                        }
                    }
                }
            }
            "guard.set" => {
                let on = v["v"].as_bool().unwrap_or(false);
                match v["k"].as_str().unwrap_or("") {
                    "guard" => self.settings.guard_on = on,
                    "list" => {
                        self.settings.guard_list = on;
                        if on {
                            self.load_list(true);
                        } else {
                            guard::GUARD.with(|g| g.borrow_mut().list.clear());
                            self.list_count = 0;
                        }
                    }
                    "clean" => self.settings.clean_links = on,
                    "scrub" => self.settings.scrub_images = on,
                    "ident" => self.settings.ident_on = on,
                    "sleep" => self.settings.tab_sleep = on,
                    "https" => self.settings.https_up = on,
                    "webrtc" => self.settings.webrtc_guard = on,
                    _ => return,
                }
                self.save_settings();
                self.sync_guard();
                self.push_page_cfg();
            }
            "guard.update" => self.load_list(true),
            _ => return,
        }
        self.sync();
    }

    fn on_dl_danger(&mut self, id: u32, url: String, suggested: String, why: &'static str) {
        if let Some((old, ..)) = self.dl_danger.take() {
            let _ = dl_answer(old, None);
        }
        self.diag(format!("moteur #{id} : bloqué ({why}) {url}"));
        self.dl_danger = Some((id, url, suggested, why));
        self.sync_bar();
    }

    fn load_list(&mut self, force: bool) {
        if !self.settings.guard_list || self.list_busy {
            return;
        }
        self.list_busy = true;
        let file = self.paths.root.join("phishing.txt");
        let age = fs::metadata(&file)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .map(|d| d.as_secs())
            .unwrap_or(u64::MAX);
        let fetch = force || age > 20 * 3600;
        let have = self.list_count > 0;
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            if !fetch || !have {
                if let Ok(t) = fs::read_to_string(&file) {
                    let set = guard::parse_list(&t);
                    if !set.is_empty() {
                        let _ = p.send_event(UserEvent::GuardList(Some(set), false));
                    }
                }
            }
            if !fetch {
                let _ = p.send_event(UserEvent::GuardList(None, true));
                return;
            }
            if !force {
                std::thread::sleep(Duration::from_secs(25));
            }
            let agent = ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(10))
                .timeout_read(Duration::from_secs(40))
                .build();
            for u in LIST_URLS {
                let Ok(resp) = agent.get(u).call() else { continue };
                let mut body = String::new();
                use std::io::Read;
                if resp
                    .into_reader()
                    .take(40 * 1024 * 1024)
                    .read_to_string(&mut body)
                    .is_err()
                {
                    continue;
                }
                let set = guard::parse_list(&body);
                if set.len() < 50 {
                    continue;
                }
                let tmp = file.with_extension("tmp");
                if fs::write(&tmp, body.as_bytes()).is_ok() {
                    let _ = fs::rename(&tmp, &file);
                }
                let _ = p.send_event(UserEvent::GuardList(Some(set), true));
                return;
            }
            let _ = p.send_event(UserEvent::GuardList(None, true));
        });
    }

    fn on_guard_list(&mut self, set: Option<HashSet<u64>>, done: bool) {
        if let Some(set) = set {
            if self.settings.guard_list {
                self.list_count = set.len();
                guard::GUARD.with(|g| g.borrow_mut().list = set);
            }
        }
        if done {
            self.list_busy = false;
        }
        self.sync_panel();
    }

    fn ident_go(&mut self, id: u32) {
        if self.ident.is_none() {
            self.ident = Some(ident::make(&i18n::current()));
        }
        if self.mail.token.is_some() && self.mail.left_ms() > 90_000 {
            self.ident_fill(id);
        } else if self.mail.wait_until.map(|w| w > Instant::now()).unwrap_or(false) {
            self.toast("Trop d'adresses jetables créées d'affilée, réessaie dans un instant");
        } else {
            self.ident_wait = Some(id);
            if !self.mail.busy {
                self.mail_new();
            }
        }
        self.sync();
    }

    fn ident_fill(&mut self, id: u32) {
        let Some(i) = &self.ident else { return };
        let Some(t) = self.tab(id) else { return };
        if t.key.is_empty() || self.mail.address.is_empty() {
            return;
        }
        let js = format!(
            "window.__whatIdent && __whatIdent({}, {})",
            Value::String(t.key.clone()),
            i.json(&self.mail.address)
        );
        let _ = t.view.evaluate_script(&js);
        self.ident_tab = Some((id, Instant::now()));
    }

    fn ident_json(&self) -> Value {
        match &self.ident {
            Some(i) => {
                let mut v = i.json(&self.mail.address);
                v["used"] = json!(self.ident_tab.is_some());
                v
            }
            None => Value::Null,
        }
    }

    fn ident_op(&mut self, cmd: &str, v: &Value) {
        match cmd {
            "ident.new" => {
                self.ident = Some(ident::make(&i18n::current()));
                self.ident_tab = None;
            }
            "ident.fill" => {
                let id = self.prev_web.filter(|_| self.settings_active()).unwrap_or(self.active);
                if self.tab(id).is_some_and(|t| !t.settings) {
                    self.ident_go(id);
                }
            }
            "ident.copy" => {
                let Some(i) = &self.ident else { return };
                let text = match v["k"].as_str().unwrap_or("") {
                    "name" => format!("{} {}", i.first, i.last),
                    "user" => i.user.clone(),
                    "pass" => i.pass.clone(),
                    "birth" => format!("{:02}/{:02}/{}", i.d, i.m, i.y),
                    _ => return,
                };
                copy_text(&text, false);
                self.toast_all("Copié");
            }
            "ident.forget" => {
                self.ident = None;
                self.ident_tab = None;
                self.code_pending = None;
            }
            _ => {}
        }
        self.sync();
    }

    fn push_code(&mut self, code: &str) {
        let Some((id, at)) = self.ident_tab else { return };
        if at.elapsed() > Duration::from_secs(20 * 60) || !code.chars().all(|c| c.is_ascii_digit()) {
            return;
        }
        let Some(t) = self.tab(id) else { return };
        let js = format!(
            "window.__whatCode && __whatCode({}, {:?})",
            Value::String(t.key.clone()),
            code
        );
        let _ = t.view.evaluate_script(&js);
        self.code_pending = Some((id, code.to_string(), Instant::now()));
    }

    fn code_again(&mut self, id: u32) {
        let Some((tid, code, at)) = self.code_pending.clone() else {
            return;
        };
        if tid != id {
            return;
        }
        if at.elapsed() > Duration::from_secs(150) {
            self.code_pending = None;
            return;
        }
        if let Some(t) = self.tab(id) {
            let js = format!(
                "window.__whatCode && __whatCode({}, {:?})",
                Value::String(t.key.clone()),
                code
            );
            let _ = t.view.evaluate_script(&js);
        }
    }

    fn sleep_tabs(&mut self, now: Instant) {
        let minimized = self.window.is_minimized();
        let active = self.active;
        let on = self.settings.tab_sleep;
        let delay = Duration::from_secs(u64::from(settings::sleep_min(self.settings.sleep_min)) * 60);
        for t in &mut self.tabs {
            let shown = t.id == active && !minimized;
            if shown {
                t.hidden_at = None;
                if t.asleep {
                    t.asleep = false;
                    resume_view(&t.view);
                }
                continue;
            }
            let since = *t.hidden_at.get_or_insert(now);
            if on
                && !t.asleep
                && !t.settings
                && !t.loading
                && now.duration_since(since) > delay
                && !playing_audio(&t.view)
            {
                t.asleep = suspend_view(&t.view);
            }
        }
    }
}

fn suspend_view(view: &WebView) -> bool {
    use windows_core::Interface;
    let Ok(c3) = view
        .webview()
        .cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3>()
    else {
        return false;
    };
    let handler = webview2_com::TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
    unsafe { c3.TrySuspend(&handler).is_ok() }
}

fn resume_view(view: &WebView) {
    use windows_core::Interface;
    if let Ok(c3) = view
        .webview()
        .cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3>()
    {
        unsafe {
            let _ = c3.Resume();
        }
    }
}

fn playing_audio(view: &WebView) -> bool {
    use windows_core::Interface;
    let Ok(c8) = view
        .webview()
        .cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8>()
    else {
        return false;
    };
    unsafe { read_out(|v| c8.IsDocumentPlayingAudio(v)).as_bool() }
}
