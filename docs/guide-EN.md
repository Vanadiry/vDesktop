# Usage Guide

> This document is machine-translated from the Chinese version and may contain inaccuracies.

[简体中文](guide.md)

`vdesktop` is responsible for windows, sidecar lifecycle, startup error pages, macOS menus, and shell-level i18n (independent of the backend).  
Applications keep their own Tauri identity and packaging configuration.

## Quick Start

The application must depend on `tauri` directly for `tauri::generate_context!()`, `tauri::Wry`, and mobile entry attributes.

```toml
[dependencies]
tauri = { version = "2.13.1", features = ["webview-data-url"] }
vdesktop = { git = "https://github.com/Vanadiry/vDesktop", branch = "main" }
```

```rust
fn main() {
    let config = vdesktop::ShellConfig {
        app_name: "MyApp".to_string(),
        sidecar_binary: "myapp_server".to_string(),
        sidecar_env: "MYAPP_SIDECAR".to_string(),
        addr_prefix: "MYAPP_ADDR=".to_string(),
        error_prefix: "MYAPP_ERROR=".to_string(),
        ..Default::default()
    };
    vdesktop::run::<tauri::Wry>(tauri::generate_context!(), config);
}
```

## ShellConfig

| Field | Default | Description |
| --- | --- | --- |
| `app_name` | Empty | Product name used in window titles, menus, and the `{app}` placeholder in error pages |
| `sidecar_binary` | Empty | Base filename of the sidecar |
| `sidecar_env` | Empty | Environment variable name set to `1` when starting the sidecar |
| `addr_prefix` | Empty | Listening address prefix in sidecar stdout |
| `error_prefix` | Empty | Error title prefix in sidecar stderr |
| `window_size` | `(1050.0, 700.0)` | Initial window size |
| `min_window_size` | `(900.0, 600.0)` | Minimum window size |
| `background_color` | `(29, 29, 29, 255)` | Background color of the window and initial blank page |
| `init_script` | `None` | Script injected into the WebView before page load |
| `mobile_start` | `None` | Mobile start callback |
| `mobile_stop` | `None` | Mobile stop callback |

## Lifecycle

1. Create a hidden Tauri window and load a blank page with the configured background color
2. Start the sidecar executable
3. Read stdout and navigate to the address once `{addr_prefix}{host}:{port}` is received
4. Show and focus the window after the WebView page finishes loading
5. Send `SIGTERM` to the sidecar when the window closes; on Unix, force-kill after waiting up to 5 seconds
6. Show a self-contained error page if the sidecar exits unexpectedly

## Sidecar Lookup Order

1. `{sidecar_binary}` in the same directory as the executable
2. `{sidecar_binary}-{target}` in the same directory as the executable
3. `../build/{sidecar_binary}-{target}` in development mode

## Sidecar Protocol

- Environment variable: `{sidecar_env}=1`
- Listening address: stdout outputs `{addr_prefix}{host}:{port}`
- Startup error title: stderr outputs `{error_prefix}{title}`; remaining lines are used as the error body
- Stop restarting and show the error page after 3 consecutive crashes within a short period
- Do not keep restarting when an error title prefix is present

## Startup Error Page

The error page uses a self-contained `data:` page and does not depend on local frontend assets. The page title and exit prompt come from shell translations, while the backend error body remains untranslated.

## Internationalization

The shell bundles `zh-CN` and `en-US` translations in `../crates/vdesktop/locales/`, covering:

- macOS application menu, edit menu, and window menu
- Window titles
- Startup failure error page
- Exit prompts

The language only follows the system setting:

- Use `zh-CN` when the system language is Chinese
- Fall back to `en-US` for other languages or when reading fails

The shell does not read application configuration and does not depend on application language files. Application language files should only contain business text; do not add `tauri.*` keys.

## Initialization Script

`init_script` is injected before the WebView page loads. For example:

```js
window.__MYAPP_DESKTOP__ = true;
```

The frontend can use this to distinguish the desktop shell from a browser environment. Applications that do not need this capability should keep it as `None`.

## Application-Side Files

- `src-tauri/tauri.conf.json`
- `src-tauri/build.rs`
- `src-tauri/icons/`
- `src-tauri/capabilities/`
- `src-tauri/Info.plist`
- `src-tauri/src/main.rs` or `lib.rs`

These files belong to the application's own Tauri identity and packaging configuration and are not stored in vDesktop.

## Build Helper

Go projects can use the separate `vbuild-go` crate. See [vbuild-go](vbuild-go-EN.md).
