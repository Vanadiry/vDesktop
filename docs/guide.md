# 使用指南

[English](guide-EN.md)

`vdesktop` 负责窗口、sidecar 生命周期、启动错误页、macOS 菜单和壳层多语言（与后端无关）。  
应用保留自己的 Tauri 身份配置和打包配置。

## 快速开始

应用侧需要直接依赖 `tauri`，用于 `tauri::generate_context!()`、`tauri::Wry` 和移动端入口属性。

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

| 字段 | 默认值 | 说明 |
| --- | --- | --- |
| `app_name` | 空 | 产品名，用于窗口标题、菜单和错误页的 `{app}` 占位符 |
| `sidecar_binary` | 空 | sidecar 基础文件名 |
| `sidecar_env` | 空 | 启动 sidecar 时设置的环境变量名，值为 `1` |
| `addr_prefix` | 空 | sidecar stdout 中的监听地址前缀 |
| `error_prefix` | 空 | sidecar stderr 中的错误标题前缀 |
| `window_size` | `(1050.0, 700.0)` | 初始窗口尺寸 |
| `min_window_size` | `(900.0, 600.0)` | 最小窗口尺寸 |
| `background_color` | `(29, 29, 29, 255)` | 窗口与初始空白页背景色 |
| `init_script` | `None` | 页面加载前注入 WebView 的脚本 |
| `mobile_start` | `None` | 移动端启动回调 |
| `mobile_stop` | `None` | 移动端停止回调 |

## 生命周期

1. 创建隐藏的 Tauri 窗口，先加载配置背景色的空白页
2. 启动 sidecar 可执行文件
3. 读取 stdout，收到 `{addr_prefix}{host}:{port}` 后导航到对应地址
4. WebView 页面加载完成后显示窗口并聚焦
5. 关闭窗口时向 sidecar 发送 `SIGTERM`，Unix 最多等待 5 秒后强杀
6. sidecar 异常退出时显示自包含错误页

## sidecar 查找顺序

1. 可执行文件同目录的 `{sidecar_binary}`
2. 可执行文件同目录的 `{sidecar_binary}-{target}`
3. 开发模式下的 `../build/{sidecar_binary}-{target}`

## sidecar 协议

- 环境变量：`{sidecar_env}=1`
- 监听地址：stdout 输出 `{addr_prefix}{host}:{port}`
- 启动错误标题：stderr 输出 `{error_prefix}{标题}`，其余行作为错误正文
- 短时间连续崩溃 3 次后停止重启并显示错误页
- 有错误标题前缀时不再继续重启

## 启动错误页

错误页使用自包含 `data:` 页面，不依赖本地前端资源。页面标题和退出提示由壳文案提供，后端错误正文保持原始内容。

## 多语言

壳内置 `zh-CN` 和 `en-US` 文案，位于 `../crates/vdesktop/locales/`，负责：

- macOS 应用菜单、编辑菜单、窗口菜单
- 窗口标题
- 启动失败错误页
- 退出提示

语言只跟随系统设置：

- 系统语言为中文时使用 `zh-CN`
- 其他语言或读取失败时回退 `en-US`

壳不读取应用配置，也不依赖应用语言文件。应用语言文件只放业务文案，不要再添加 `tauri.*` key。

## 初始化脚本

`init_script` 会在 WebView 页面加载前注入。例如：

```js
window.__MYAPP_DESKTOP__ = true;
```

前端可据此区分桌面壳与浏览器环境。不需要该能力的应用保持 `None`。

## 应用侧保留内容

- `src-tauri/tauri.conf.json`
- `src-tauri/build.rs`
- `src-tauri/icons/`
- `src-tauri/capabilities/`
- `src-tauri/Info.plist`
- `src-tauri/src/main.rs` 或 `lib.rs`

这些内容属于应用自己的 Tauri 身份和打包配置，不放在 vDesktop 中。

## 构建辅助

Go 项目可以使用单独的 `vbuild-go` crate，详见 [vbuild-go](vbuild-go.md)。
