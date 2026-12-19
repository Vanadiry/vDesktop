//! 自包含启动错误页

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub(crate) fn data_url(html: &str) -> String {
    let mut out = String::with_capacity(html.len() * 2);
    for b in html.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    format!("data:text/html;charset=utf-8,{out}")
}

/// 用自包含的 data 页面展示错误信息
pub fn show<R: tauri::Runtime>(
    window: &tauri::WebviewWindow<R>,
    title: &str,
    message: &str,
    lang: &str,
    window_title: &str,
) {
    let _ = window.set_title(window_title);
    let html = format!(
        "<!doctype html><html lang=\"{lang}\"><head><meta charset=utf-8><title>{t}</title><style>body{{font-family:system-ui;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;background:#1d1d1d;color:rgba(255,255,255,.88)}}h2{{color:#ef5350;margin:0 0 8px}}p{{color:rgba(255,255,255,.52);margin:0;white-space:pre-wrap}}</style></head><body><div style=text-align:center;max-width:400px><h2>{t}</h2><p>{m}</p></div></body></html>",
        lang = esc(lang),
        t = esc(title),
        m = esc(message)
    );
    if let Ok(u) = tauri::Url::parse(&data_url(&html)) {
        let _ = window.navigate(u);
    }
    let _ = window.show();
    let _ = window.set_focus();
}
