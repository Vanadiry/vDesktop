# Contributing Guide

> This document is machine-translated from the Chinese version and may contain inaccuracies.

[简体中文](CONTRIBUTING.md)

vDesktop only maintains the stable implementation of the shared desktop shell and does not accept new feature contributions.  
Ideas involving new features or architectural changes can be discussed by opening an Issue first.

The following contributions are welcome:

- Bug Issues encountered during use
- PRs fixing existing problems
- Documentation corrections
- Security-related issues

Before submitting, please confirm:

- Bug descriptions include reproduction steps, system environment, Tauri, and Rust versions
- A PR addresses only one clear issue and avoids unrelated refactoring
- No new public API or new features that have not been discussed
- Run at least `cargo check` and `cargo test` after changes
