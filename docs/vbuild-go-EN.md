# vbuild-go

> This document is machine-translated from the Chinese version and may contain inaccuracies.

[简体中文](vbuild-go.md)

`vbuild-go` is an optional build helper for Go projects; the `vdesktop` runtime does not depend on it.  
Projects using other backend languages can ignore this crate.

## Installation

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

## Behavior

- `build_desktop` builds the desktop Go sidecar and outputs it to `build/{sidecar}-{target}{ext}`
- `build_mobile` builds FFI static libraries for Android and iOS and emits link parameters
- Projects that do not need mobile support should set `mobile_lib` to `None`
- Desktop targets do not run the mobile static library build

Mobile configuration example:

```rust
let config = vbuild_go::Config::new("seshat_server", Some("seshat"));
```
