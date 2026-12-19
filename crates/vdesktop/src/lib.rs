//! 共享 Tauri 桌面壳

pub use tauri;

#[derive(Clone, Debug, Default)]
pub struct ShellConfig {
    pub app_name: String,
    pub sidecar_binary: String,
    pub sidecar_env: String,
    pub addr_prefix: String,
    pub error_prefix: String,
}
