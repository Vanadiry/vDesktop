//! sidecar 启动、地址探测与退出管理

use crate::ShellState;
use crate::error_page;
use std::io::{BufRead, BufReader};
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

static SIDECAR: Mutex<Option<Arc<Mutex<Child>>>> = Mutex::new(None);
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);

fn show_error<R: Runtime>(
    window: &tauri::WebviewWindow<R>,
    state: &ShellState,
    title: &str,
    message: &str,
) {
    let window_title = state.i18n.t(
        "tauri.error.windowTitle",
        &[("app", &state.config.app_name), ("title", title)],
    );
    error_page::show(window, title, message, state.i18n.locale(), &window_title);
}

fn split_error(raw: &str, state: &ShellState) -> (String, String) {
    let mut title = state.i18n.t("tauri.error.startFailed", &[]);
    let mut body: Vec<&str> = Vec::new();
    for line in raw.lines() {
        if let Some(t) = line.strip_prefix(&state.config.error_prefix) {
            title = t.trim().to_string();
        } else {
            body.push(line);
        }
    }
    let msg = body.join("\n");
    let msg = msg.trim();
    let msg = if msg.is_empty() {
        state.i18n.t("tauri.error.notStarted", &[])
    } else {
        msg.to_string()
    };
    (title, msg)
}

/// 把后端监听地址转成 WebView 可访问的 URL
pub fn navigation_url(addr: &str) -> Option<tauri::Url> {
    let socket: std::net::SocketAddr = addr.trim().parse().ok()?;
    let ip = if socket.ip().is_unspecified() {
        std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    } else {
        socket.ip()
    };
    let target = std::net::SocketAddr::new(ip, socket.port());
    tauri::Url::parse(&format!("http://{}", target)).ok()
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn setup_desktop<R: Runtime>(
    app: &tauri::App<R>,
    state: Arc<ShellState>,
) -> Result<(), Box<dyn std::error::Error>> {
    let bg = state.config.background_color;
    let blank_html = format!(
        "<!doctype html><meta charset=utf-8><style>html,body{{background:rgb({},{},{});margin:0}}</style>",
        bg.0, bg.1, bg.2
    );
    let blank: tauri::Url = error_page::data_url(&blank_html).parse()?;
    let show_ready = Arc::new(AtomicBool::new(false));
    let show_ready_load = show_ready.clone();
    let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(blank))
        .background_color(tauri::window::Color(bg.0, bg.1, bg.2, bg.3))
        .title(&state.config.app_name)
        .inner_size(state.config.window_size.0, state.config.window_size.1)
        .min_inner_size(
            state.config.min_window_size.0,
            state.config.min_window_size.1,
        )
        .center()
        .resizable(true)
        .fullscreen(false)
        .visible(false)
        .on_page_load(move |window, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished)
                && show_ready_load.load(Ordering::Relaxed)
            {
                let _ = window.show();
                let _ = window.set_focus();
            }
        });
    if let Some(script) = &state.config.init_script {
        builder = builder.initialization_script(script);
    }
    let win = builder.build()?;

    let ext = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    };
    let target = std::env::var("TARGET").unwrap_or_default();
    let sidecar = &state.config.sidecar_binary;
    let name_long = format!("{sidecar}-{target}{ext}");
    let name_short = format!("{sidecar}{ext}");

    let bin = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .and_then(|exe_dir| {
            let bundled = exe_dir.join(&name_short);
            if bundled.exists() {
                return Some(bundled);
            }
            let bundled_long = exe_dir.join(&name_long);
            if bundled_long.exists() {
                return Some(bundled_long);
            }
            None
        })
        .or_else(|| {
            let dev = std::env::current_dir()
                .ok()?
                .parent()?
                .join("build")
                .join(&name_long);
            if dev.exists() { Some(dev) } else { None }
        });

    let bin = match bin {
        Some(b) => b,
        None => {
            let title = state.i18n.t("tauri.error.backendMissingTitle", &[]);
            let message = state.i18n.t(
                "tauri.error.backendMissingMessage",
                &[("app", &state.config.app_name)],
            );
            show_error(&win, &state, &title, &message);
            return Ok(());
        }
    };

    let handle = app.handle().clone();
    let thread_state = state.clone();
    let show_ready_thread = show_ready.clone();
    std::thread::spawn(move || {
        let mut crashes: Vec<Instant> = Vec::new();
        loop {
            let now = Instant::now();
            crashes.retain(|t| now.duration_since(*t) < Duration::from_secs(10));
            if crashes.len() >= 3 {
                break;
            }

            let mut cmd = Command::new(&bin);
            cmd.env(&thread_state.config.sidecar_env, "1");
            cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
            #[cfg(target_os = "windows")]
            {
                cmd.creation_flags(0x08000000);
            }

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    if let Some(w) = handle.get_webview_window("main") {
                        let title = thread_state.i18n.t("tauri.error.startFailedTitle", &[]);
                        show_error(&w, &thread_state, &title, &e.to_string());
                    }
                    break;
                }
            };

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            let child = Arc::new(Mutex::new(child));
            *SIDECAR.lock().unwrap() = Some(child.clone());

            if let Some(out) = stdout {
                let h = handle.clone();
                let addr_prefix = thread_state.config.addr_prefix.clone();
                let show_ready_out = show_ready_thread.clone();
                std::thread::spawn(move || {
                    let mut navigated = false;
                    for line in BufReader::new(out).lines().map_while(Result::ok) {
                        if navigated {
                            continue;
                        }
                        if let Some(addr) = line.strip_prefix(&addr_prefix) {
                            if let Some(w) = h.get_webview_window("main") {
                                if let Some(url) = navigation_url(addr) {
                                    show_ready_out.store(true, Ordering::Relaxed);
                                    let _ = w.navigate(url);
                                    let fallback = w.clone();
                                    std::thread::spawn(move || {
                                        std::thread::sleep(Duration::from_secs(3));
                                        let _ = fallback.show();
                                    });
                                }
                            }
                            navigated = true;
                        }
                    }
                });
            }

            let errbuf = Arc::new(Mutex::new(String::new()));
            let stderr_handle = if let Some(err) = stderr {
                let eb = errbuf.clone();
                Some(std::thread::spawn(move || {
                    for line in BufReader::new(err).lines().map_while(Result::ok) {
                        let mut b = eb.lock().unwrap();
                        b.push_str(&line);
                        b.push('\n');
                    }
                }))
            } else {
                None
            };

            loop {
                let exited = child.lock().unwrap().try_wait().ok().flatten().is_some();
                if exited {
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
            }

            if let Some(h) = stderr_handle {
                let _ = h.join();
            }

            if SHUTTING_DOWN.load(Ordering::Relaxed) {
                break;
            }
            crashes.push(Instant::now());

            let raw = errbuf.lock().unwrap().clone();
            let (title, msg) = split_error(&raw, &thread_state);
            if let Some(w) = handle.get_webview_window("main") {
                show_error(&w, &thread_state, &title, &msg);
            }
            if raw.contains(&thread_state.config.error_prefix) {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });

    Ok(())
}

pub fn graceful_exit<R: Runtime>(handle: tauri::AppHandle<R>, state: &ShellState) {
    SHUTTING_DOWN.store(true, Ordering::Relaxed);
    if let Some(w) = handle.get_webview_window("main") {
        let title = state.i18n.t("tauri.error.exitingTitle", &[]);
        let message = state.i18n.t("tauri.error.exitingMessage", &[]);
        show_error(&w, state, &title, &message);
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(child) = SIDECAR.lock().unwrap().take() {
        #[cfg(unix)]
        {
            let pid = child.lock().unwrap().id().to_string();
            let _ = Command::new("kill").arg("-TERM").arg(pid).status();
        }
        #[cfg(not(unix))]
        {
            let _ = child.lock().unwrap().kill();
        }
        std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                {
                    let mut c = child.lock().unwrap();
                    if c.try_wait().ok().flatten().is_some() {
                        break;
                    }
                    if Instant::now() >= deadline {
                        let _ = c.kill();
                        let _ = c.wait();
                        break;
                    }
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            handle.exit(0);
        });
    } else {
        handle.exit(0);
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        if let Some(stop) = state.config.mobile_stop {
            unsafe { stop() };
        }
        handle.exit(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unspecified_address() {
        let url = navigation_url("0.0.0.0:12510").unwrap();
        assert_eq!(url.as_str(), "http://127.0.0.1:12510/");
    }
}
