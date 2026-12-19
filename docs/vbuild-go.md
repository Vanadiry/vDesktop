# vbuild-go

[English](vbuild-go-EN.md)

`vbuild-go` 是 Go 项目的可选构建辅助，`vdesktop` 运行时不依赖它。  
其他后端语言可以不使用这个 crate。

## 引入

```toml
[build-dependencies]
vbuild-go = { git = "https://github.com/Vanadiry/vDesktop", branch = "main" }
```

```rust
fn main() {
    let config = vbuild_go::Config::new("myapp_server", None);
    vbuild_go::build_desktop(&config);
    tauri_build::build();
    vbuild_go::build_mobile(&config);
}
```

## 行为

- `build_desktop` 构建桌面端 Go sidecar，输出到 `build/{sidecar}-{target}{ext}`
- `build_mobile` 为 Android 和 iOS 构建 FFI 静态库并输出链接参数
- 不需要移动端的项目把 `mobile_lib` 设为 `None`
- 桌面目标不会执行移动端静态库构建

移动端配置示例：

```rust
let config = vbuild_go::Config::new("seshat_server", Some("seshat"));
```
