//! 共享 Tauri 桌面壳

pub use tauri;

mod error_page;
mod i18n;
#[cfg(target_os = "macos")]
mod menu;
mod sidecar;

pub use error_page::show as show_error_page;
pub(crate) use i18n::I18n;

use std::sync::Arc;
use tauri::Manager;

/// 壳配置
#[derive(Clone, Debug)]
pub struct ShellConfig {
    /// 产品名，用于窗口标题、菜单和错误页的 app 占位符
    pub app_name: String,
    /// sidecar 基础文件名，实际查找时会拼接平台目标后缀
    pub sidecar_binary: String,
    /// 启动 sidecar 时设置的环境变量名，值为 1
    pub sidecar_env: String,
    /// sidecar stdout 中的地址前缀
    pub addr_prefix: String,
    /// sidecar stderr 中的错误标题前缀
    pub error_prefix: String,
    /// 初始窗口尺寸
    pub window_size: (f64, f64),
    /// 最小窗口尺寸
    pub min_window_size: (f64, f64),
    /// 窗口和初始空白页背景色，格式为 rgba
    pub background_color: (u8, u8, u8, u8),
    /// 页面加载前注入 WebView 的初始化脚本
    pub init_script: Option<String>,
    /// 移动端启动回调
    pub mobile_start: Option<unsafe extern "C" fn() -> i32>,
    /// 移动端停止回调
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
    let i18n = Arc::new(I18n::resolve());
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
