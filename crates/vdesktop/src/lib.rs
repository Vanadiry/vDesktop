//! 共享 Tauri 桌面壳

pub use tauri;

mod error_page;
mod i18n;
#[cfg(target_os = "macos")]
mod menu;
mod sidecar;

pub use error_page::show as show_error_page;
pub use i18n::{I18n, LocaleCatalog, LocaleConfig};

use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;

#[derive(Clone, Debug)]
pub struct ShellConfig {
    pub app_name: String,
    pub sidecar_binary: String,
    pub sidecar_env: String,
    pub addr_prefix: String,
    pub error_prefix: String,
    pub window_size: (f64, f64),
    pub min_window_size: (f64, f64),
    pub background_color: (u8, u8, u8, u8),
    pub init_script: Option<String>,
    pub locales: LocaleConfig,
    pub locale_preference_path: Option<PathBuf>,
    pub locale_preference_key: String,
    pub mobile_start: Option<unsafe extern "C" fn() -> i32>,
    pub mobile_stop: Option<unsafe extern "C" fn()>,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            app_name: String::new(),
            sidecar_binary: String::new(),
            sidecar_env: String::new(),
            addr_prefix: String::new(),
            error_prefix: String::new(),
            window_size: (1050.0, 700.0),
            min_window_size: (900.0, 600.0),
            background_color: (29, 29, 29, 255),
            init_script: None,
            locales: LocaleConfig::default(),
            locale_preference_path: None,
            locale_preference_key: "language".to_string(),
            mobile_start: None,
            mobile_stop: None,
        }
    }
}

pub(crate) struct ShellState {
    pub config: ShellConfig,
    pub i18n: Arc<I18n>,
}

pub fn run<R: tauri::Runtime>(context: tauri::Context<R>, config: ShellConfig) {
    let i18n = Arc::new(I18n::resolve(
        &config.locales,
        config.locale_preference_path.as_deref(),
        &config.locale_preference_key,
    ));
    let state = Arc::new(ShellState { config, i18n });
    let setup_state = state.clone();
    let close_state = state.clone();
    let run_state = state;

    tauri::Builder::<R>::new()
        .setup(move |app| {
            #[cfg(any(target_os = "android", target_os = "ios"))]
            if let Some(start) = setup_state.config.mobile_start {
                unsafe {
                    let _ = start();
                }
            }
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            sidecar::setup_desktop(app, setup_state.clone())?;
            #[cfg(target_os = "macos")]
            menu::setup(app, &setup_state)?;
            Ok(())
        })
        .on_window_event(move |win, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                sidecar::graceful_exit(win.app_handle().clone(), &close_state);
            }
        })
        .build(context)
        .expect("error while running tauri application")
        .run(move |handle, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                sidecar::graceful_exit(handle.clone(), &run_state);
            }
        });
}
