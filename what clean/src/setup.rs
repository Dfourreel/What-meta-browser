use serde_json::{json, Value};
use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Theme as WindowTheme, WindowBuilder},
};
use wry::{WebContext, WebViewBuilder, WebViewBuilderExtWindows};

const SETUP_HTML: &str = include_str!("setup.html");
const NO_WINDOW: u32 = 0x0800_0000;
const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\what";
pub const AUTHOR: &str = "d4rp";

pub enum Mode {
    Install,
    Uninstall,
}

enum Ev {
    Ipc(String),
    Progress(u32, String),
    Done(Result<Value, String>),
}

pub fn needs_install() -> bool {
    match std::env::current_exe() {
        Ok(exe) => exe.parent().map(|d| !d.join("What-data").exists()).unwrap_or(false),
        Err(_) => false,
    }
}

fn default_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    base.join("Programs").join("what")
}

fn exe_size_mb() -> f64 {
    std::env::current_exe()
        .ok()
        .and_then(|p| fs::metadata(p).ok())
        .map(|m| (m.len() as f64 / 1_048_576.0 * 10.0).round() / 10.0)
        .unwrap_or(0.0)
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

fn powershell(script: &str) -> Result<(), String> {
    let utf16: Vec<u8> = script.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    let status = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &crate::util::b64(&utf16),
        ])
        .creation_flags(NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("PowerShell a renvoyé une erreur".into())
    }
}

fn ps_quote(p: &Path) -> String {
    format!("'{}'", p.to_string_lossy().replace('\'', "''"))
}

fn close_running(exe: &Path) -> bool {
    let script = format!(
        "$p = Get-Process -Name what -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -eq {exe} -and $_.Id -ne {me} }}\n\
         if ($p) {{ $p | Stop-Process -Force; exit 0 }} else {{ exit 1 }}",
        exe = ps_quote(exe),
        me = std::process::id()
    );
    powershell(&script).is_ok()
}

fn make_shortcuts(exe: &Path, dir: &Path, desktop: bool, menu: bool) -> Result<(), String> {
    if !desktop && !menu {
        return Ok(());
    }
    let script = format!(
        r"$ErrorActionPreference = 'Stop'
$ws = New-Object -ComObject WScript.Shell
function L($path, $arguments, $desc) {{
  $s = $ws.CreateShortcut($path)
  $s.TargetPath = {exe}
  $s.Arguments = $arguments
  $s.WorkingDirectory = {dir}
  $s.IconLocation = {exe} + ',0'
  $s.Description = $desc
  $s.Save()
}}
if (${desktop}) {{ L ([IO.Path]::Combine([Environment]::GetFolderPath('Desktop'), 'what.lnk')) '' 'what' }}
if (${menu}) {{
  $d = [IO.Path]::Combine([Environment]::GetFolderPath('Programs'), 'what')
  New-Item -ItemType Directory -Force -Path $d | Out-Null
  L ([IO.Path]::Combine($d, 'what.lnk')) '' 'what'
  L ([IO.Path]::Combine($d, 'Désinstaller what.lnk')) '--uninstall' 'Désinstaller what'
}}
",
        exe = ps_quote(exe),
        dir = ps_quote(dir),
        desktop = desktop,
        menu = menu,
    );
    powershell(&script)
}

fn remove_shortcuts() {
    let _ = powershell(
        r"$d = [IO.Path]::Combine([Environment]::GetFolderPath('Desktop'), 'what.lnk')
if (Test-Path $d) { Remove-Item $d -Force }
$m = [IO.Path]::Combine([Environment]::GetFolderPath('Programs'), 'what')
if (Test-Path $m) { Remove-Item $m -Recurse -Force }
",
    );
}

fn reg(args: &[&str]) -> bool {
    Command::new("reg.exe")
        .args(args)
        .creation_flags(NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn register_uninstall(exe: &Path, dir: &Path) {
    let exe_s = exe.to_string_lossy().to_string();
    let uninstall = format!("\"{exe_s}\" --uninstall");
    let size_kb = fs::metadata(exe).map(|m| m.len() / 1024).unwrap_or(0).to_string();
    let k = UNINSTALL_KEY;
    reg(&["add", k, "/v", "DisplayName", "/t", "REG_SZ", "/d", "what", "/f"]);
    reg(&[
        "add",
        k,
        "/v",
        "DisplayVersion",
        "/t",
        "REG_SZ",
        "/d",
        env!("CARGO_PKG_VERSION"),
        "/f",
    ]);
    reg(&["add", k, "/v", "Publisher", "/t", "REG_SZ", "/d", AUTHOR, "/f"]);
    reg(&["add", k, "/v", "DisplayIcon", "/t", "REG_SZ", "/d", &exe_s, "/f"]);
    reg(&[
        "add",
        k,
        "/v",
        "InstallLocation",
        "/t",
        "REG_SZ",
        "/d",
        &dir.to_string_lossy(),
        "/f",
    ]);
    reg(&[
        "add",
        k,
        "/v",
        "UninstallString",
        "/t",
        "REG_SZ",
        "/d",
        &uninstall,
        "/f",
    ]);
    reg(&["add", k, "/v", "EstimatedSize", "/t", "REG_DWORD", "/d", &size_kb, "/f"]);
    reg(&["add", k, "/v", "NoModify", "/t", "REG_DWORD", "/d", "1", "/f"]);
    reg(&["add", k, "/v", "NoRepair", "/t", "REG_DWORD", "/d", "1", "/f"]);
}

fn step(p: &EventLoopProxy<Ev>, pct: u32, label: &str) {
    let _ = p.send_event(Ev::Progress(pct, label.to_string()));
    thread::sleep(Duration::from_millis(220));
}

fn do_install(p: &EventLoopProxy<Ev>, dir: PathBuf, desktop: bool, menu: bool) -> Result<Value, String> {
    step(p, 8, "Préparation du dossier");
    fs::create_dir_all(dir.join("What-data"))
        .map_err(|e| format!("Impossible de créer le dossier ({e}). Choisis un dossier où tu as les droits."))?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let target = dir.join("what.exe");
    if !same_file(&me, &target) {
        if target.exists() {
            step(p, 22, "Fermeture de what");
            if close_running(&target) {
                thread::sleep(Duration::from_millis(1200));
            }
        }
        step(p, 40, "Copie des fichiers");
        let mut tries = 0;
        loop {
            match fs::copy(&me, &target) {
                Ok(_) => break,
                Err(e) if tries < 4 => {
                    tries += 1;
                    let _ = e;
                    thread::sleep(Duration::from_millis(600));
                }
                Err(e) => return Err(format!("Copie impossible ({e}). Ferme what puis réessaie.")),
            }
        }
    }
    let mut warn = String::new();
    if desktop || menu {
        step(p, 68, "Création des raccourcis");
        if let Err(e) = make_shortcuts(&target, &dir, desktop, menu) {
            warn = format!("Les raccourcis n'ont pas pu être créés ({e}).");
        }
    }
    step(p, 88, "Enregistrement dans Windows");
    register_uninstall(&target, &dir);
    step(p, 100, "Terminé");
    Ok(json!({ "exe": target.to_string_lossy(), "dir": dir.to_string_lossy(), "warn": warn }))
}

fn do_uninstall(p: &EventLoopProxy<Ev>, remove_data: bool) -> Result<Value, String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = me.parent().ok_or("dossier introuvable")?.to_path_buf();
    let data = dir.join("What-data");

    step(p, 10, "Fermeture de what");
    if close_running(&me) {
        thread::sleep(Duration::from_millis(1500));
    }
    step(p, 35, "Suppression des raccourcis");
    remove_shortcuts();
    step(p, 58, "Retrait de « Applications installées »");
    reg(&["delete", UNINSTALL_KEY, "/f"]);
    crate::defaut::unregister();

    let mut data_left = false;
    if remove_data && data.exists() {
        step(p, 80, "Suppression de tes données");
        let mut ok = false;
        for _ in 0..6 {
            if fs::remove_dir_all(&data).is_ok() || !data.exists() {
                ok = true;
                break;
            }
            thread::sleep(Duration::from_millis(700));
        }
        data_left = !ok;
    }
    step(p, 100, "Terminé");

    let mut script = format!("/c timeout /t 2 /nobreak >nul & del /f /q \"{}\"", me.to_string_lossy());
    if remove_data {
        script.push_str(&format!(" & rmdir /s /q \"{}\"", data.to_string_lossy()));
    }
    script.push_str(&format!(" & rmdir \"{}\"", dir.to_string_lossy()));
    let kept = if remove_data || data_left {
        String::new()
    } else {
        data.to_string_lossy().to_string()
    };
    Ok(json!({ "kept": kept, "script": script }))
}

pub fn run(mode: Mode) {
    let event_loop = EventLoopBuilder::<Ev>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let (w, h) = (700.0, 470.0);
    let lang = match mode {
        Mode::Uninstall => crate::settings::Settings::load(&crate::util::Paths::resolve().settings).lang,
        Mode::Install => String::new(),
    };
    crate::i18n::set(&crate::i18n::resolve(&lang));
    let mut builder = WindowBuilder::new()
        .with_title(crate::i18n::tr(match mode {
            Mode::Install => "Installation de what",
            Mode::Uninstall => "Désinstallation de what",
        }))
        .with_inner_size(LogicalSize::new(w, h))
        .with_resizable(false)
        .with_maximizable(false)
        .with_theme(Some(WindowTheme::Dark))
        .with_window_icon(crate::star_icon(true));
    if let Some(m) = event_loop.primary_monitor() {
        let s = m.size().to_logical::<f64>(m.scale_factor());
        builder = builder.with_position(LogicalPosition::new(
            ((s.width - w) / 2.0).max(0.0),
            ((s.height - h) / 2.0).max(0.0),
        ));
    }
    let window = match builder.build(&event_loop) {
        Ok(w) => w,
        Err(_) => return,
    };
    crate::paint_titlebar(&window, &crate::settings::palette(&Default::default()));

    let mut ctx = WebContext::new(Some(std::env::temp_dir().join("what-setup")));
    let p = proxy.clone();
    let mode_name = match mode {
        Mode::Install => "install",
        Mode::Uninstall => "uninstall",
    };
    let view = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_html(SETUP_HTML.replace("__I18N__", &crate::i18n::script()))
        .with_devtools(false)
        .with_background_color((0, 0, 0, 255))
        .with_ipc_handler(move |req: http::Request<String>| {
            let _ = p.send_event(Ev::Ipc(req.into_body()));
        })
        .with_navigation_handler(|u: String| !(u.starts_with("http://") || u.starts_with("https://")))
        .with_theme(wry::Theme::Dark)
        .build(&window);
    let view = match view {
        Ok(v) => v,
        Err(e) => {
            crate::util::fatal(&std::env::temp_dir(), &e.to_string());
            return;
        }
    };

    let mut dir = match mode {
        Mode::Install => default_dir(),
        Mode::Uninstall => std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(default_dir),
    };
    let mut installed_exe: Option<PathBuf> = None;
    let mut launch_after: Option<PathBuf> = None;
    let mut launch_arg: Option<&'static str> = None;
    let mut open_invite = false;
    let mut cleanup_cmd: Option<String> = None;
    let mut busy = false;
    let send = |view: &wry::WebView, f: &str, v: Value| {
        let _ = view.evaluate_script(&format!("window.{f} && {f}({v})"));
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if !busy {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(Ev::Progress(pct, label)) => {
                send(&view, "setupProgress", json!({ "pct": pct, "label": label }));
            }
            Event::UserEvent(Ev::Done(r)) => {
                busy = false;
                let v = match r {
                    Ok(mut v) => {
                        if let Some(exe) = v["exe"].as_str() {
                            installed_exe = Some(PathBuf::from(exe));
                        }
                        if let Some(script) = v.as_object_mut().and_then(|o| o.remove("script")) {
                            cleanup_cmd = script.as_str().map(|s| s.to_string());
                        }
                        v["ok"] = json!(true);
                        v
                    }
                    Err(e) => json!({ "ok": false, "msg": e }),
                };
                send(&view, "setupDone", v);
            }
            Event::UserEvent(Ev::Ipc(raw)) => {
                let v: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
                match v["cmd"].as_str().unwrap_or("") {
                    "ready" => {
                        send(
                            &view,
                            "setupState",
                            json!({
                                "mode": mode_name,
                                "version": env!("CARGO_PKG_VERSION"),
                                "author": AUTHOR,
                                "dir": dir.to_string_lossy(),
                                "existing": dir.join("what.exe").exists(),
                                "hasData": dir.join("What-data").exists(),
                                "size": exe_size_mb(),
                            }),
                        );
                    }
                    "browse" => {
                        let start = dir.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| dir.clone());
                        if let Some(picked) = rfd::FileDialog::new().set_directory(&start).pick_folder() {
                            let name = picked
                                .file_name()
                                .map(|n| n.to_string_lossy().to_lowercase())
                                .unwrap_or_default();
                            dir = if name == "what" { picked } else { picked.join("what") };
                            send(
                                &view,
                                "setupDir",
                                json!({ "dir": dir.to_string_lossy(), "existing": dir.join("what.exe").exists() }),
                            );
                        }
                    }
                    "install" if !busy => {
                        busy = true;
                        let (d, desk, menu) = (
                            dir.clone(),
                            v["desktop"].as_bool().unwrap_or(true),
                            v["menu"].as_bool().unwrap_or(true),
                        );
                        let p = proxy.clone();
                        thread::spawn(move || {
                            let r = do_install(&p, d, desk, menu);
                            let _ = p.send_event(Ev::Done(r));
                        });
                    }
                    "uninstall" if !busy => {
                        busy = true;
                        let remove_data = v["data"].as_bool().unwrap_or(false);
                        let p = proxy.clone();
                        thread::spawn(move || {
                            let r = do_uninstall(&p, remove_data);
                            let _ = p.send_event(Ev::Done(r));
                        });
                    }
                    "portable" => {
                        if let Ok(me) = std::env::current_exe() {
                            if let Some(d) = me.parent() {
                                if fs::create_dir_all(d.join("What-data")).is_ok() {
                                    launch_after = Some(me.clone());
                                    *control_flow = ControlFlow::Exit;
                                }
                            }
                        }
                    }
                    "finish" => {
                        let discord = v["discord"].as_bool();
                        if v["launch"].as_bool().unwrap_or(false) {
                            launch_after = installed_exe.clone();
                            launch_arg = discord.map(|d| if d { "--discord" } else { "--no-discord" });
                        } else {
                            open_invite = discord == Some(true);
                        }
                        *control_flow = ControlFlow::Exit;
                    }
                    _ => {}
                }
            }
            Event::LoopDestroyed => {
                if let Some(exe) = launch_after.take() {
                    let mut cmd = Command::new(exe);
                    if let Some(a) = launch_arg.take() {
                        cmd.arg(a);
                    }
                    let _ = cmd.spawn();
                } else if std::mem::take(&mut open_invite) {
                    let _ = Command::new("explorer.exe").arg(crate::util::DISCORD_URL).spawn();
                }
                if let Some(script) = cleanup_cmd.take() {
                    let _ = Command::new("cmd.exe")
                        .raw_arg(script)
                        .creation_flags(NO_WINDOW)
                        .spawn();
                }
            }
            _ => {}
        }
    });
}
