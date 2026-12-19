//! Go sidecar 构建辅助

use std::path::PathBuf;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct Config {
    pub sidecar: String,
    pub mobile_lib: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            sidecar: String::new(),
            mobile_lib: None,
        }
    }
}

impl Config {
    pub fn new(sidecar: impl Into<String>, mobile_lib: Option<&str>) -> Self {
        Self {
            sidecar: sidecar.into(),
            mobile_lib: mobile_lib.map(String::from),
        }
    }
}

fn go_root() -> PathBuf {
    std::env::current_dir()
        .expect("failed to get current dir")
        .parent()
        .expect("src-tauri has no parent")
        .to_path_buf()
}

fn out_dir(go_root: &PathBuf) -> PathBuf {
    let dir = go_root.join("build");
    std::fs::create_dir_all(&dir).ok();
    dir
}

fn is_mobile_target() -> bool {
    let target = std::env::var("TARGET").unwrap_or_default();
    target.contains("android") || target.contains("ios")
}

/// 构建桌面端 Go sidecar，移动端目标不执行任何操作
pub fn build_desktop(config: &Config) {
    if is_mobile_target() {
        return;
    }
    let go_root = go_root();
    let out_dir = out_dir(&go_root);
    let target = std::env::var("TARGET").unwrap_or_default();
    let ext = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    };
    let bin_name = format!("{}-{}{}", config.sidecar, target, ext);
    let out = out_dir.join(&bin_name);
    let status = Command::new("go")
        .args(["build", "-ldflags=-s -w", "-o", out.to_str().unwrap(), "."])
        .current_dir(&go_root)
        .status()
        .expect("failed to run go build");
    if !status.success() {
        panic!("go build failed for sidecar");
    }
}

/// 为移动端目标构建 Go FFI 静态库并输出链接参数
pub fn build_mobile(config: &Config) {
    if !is_mobile_target() {
        return;
    }
    let Some(lib) = config.mobile_lib.as_deref() else {
        return;
    };
    let go_root = go_root();
    let out_dir = out_dir(&go_root);
    let target = std::env::var("TARGET").unwrap_or_default();
    let lib_name = if target.contains("windows") {
        format!("{lib}.lib")
    } else {
        format!("lib{lib}.a")
    };
    let out = out_dir.join(&lib_name);
    let goos = if target.contains("linux") {
        "linux"
    } else if target.contains("darwin") || target.contains("ios") {
        "darwin"
    } else {
        "windows"
    };
    let goarch = if target.contains("aarch64") || target.contains("arm64") {
        "arm64"
    } else {
        "amd64"
    };

    let status = Command::new("go")
        .args([
            "build",
            "-tags",
            "ffi",
            "-buildmode=c-archive",
            "-o",
            out.to_str().unwrap(),
            ".",
        ])
        .env("CGO_ENABLED", "1")
        .env("GOOS", goos)
        .env("GOARCH", goarch)
        .current_dir(&go_root)
        .status()
        .expect("failed to run go build");

    if !status.success() {
        panic!("go build failed for {goos}/{goarch}");
    }

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static={lib}");
    if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-lib=framework=CoreFoundation");
        println!("cargo:rustc-link-lib=framework=Security");
    }
}
