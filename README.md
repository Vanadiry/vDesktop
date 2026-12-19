# vDesktop

共享 Tauri 桌面壳。  
为 sidecar 架构的桌面应用提供统一的窗口、生命周期、错误页、菜单与壳层多语言能力。

## 文档

- [使用指南](docs/guide.md)
- [vbuild-go](docs/vbuild-go.md)

## 目录结构

```text
vDesktop/
├── Cargo.toml
├── docs/
└── crates/
    ├── vdesktop/      # 运行时壳
    └── vbuild-go/     # Go 构建辅助
```

使用此壳的示例项目：

- [Serein](https://github.com/Vanadiry/Serein)
- [Seshat](https://github.com/Vanadiry/Seshat)

## 贡献

项目只接受 Bug 修复和文档修正，不接受新功能贡献，详见 [贡献指南](CONTRIBUTING.md)。
