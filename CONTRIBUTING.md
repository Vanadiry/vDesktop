# 贡献指南

[English](CONTRIBUTING-EN.md)

vDesktop 只维护共享桌面壳的稳定实现，不接受新功能贡献。  
涉及新功能或架构调整的想法可以先开 Issue 讨论。

欢迎提交以下内容：

- 使用过程中遇到的 Bug Issue
- 修复已有问题的 PR
- 文档错误修正
- 安全相关问题

提交前请确认：

- Bug 描述包含复现步骤、系统环境、Tauri 与 Rust 版本
- PR 只解决一个明确问题，避免混入无关重构
- 不新增未讨论过的公开 API 或新功能
- 修改后至少执行 `cargo check` 和 `cargo test`
