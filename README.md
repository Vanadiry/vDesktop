# vDesktop

[English](README-EN.md)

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

## 贡献和许可

本项目只接受 Bug 修复和文档修正，不接受新功能贡献，请阅读[贡献指南](CONTRIBUTING.md)。  
本仓库内容使用 [GNU Affero General Public License v3.0](LICENSE) 许可（AGPL-3.0-only），为 vDesktop 提交的贡献内容默认以相同协议发布。

Copyright © 2026-2027 Vanadiry
