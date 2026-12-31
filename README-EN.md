# vDesktop

> This document is machine-translated from the Chinese version and may contain inaccuracies.

[简体中文](README.md)

A shared Tauri desktop shell.  
Provides unified window, lifecycle, error page, menu, and shell-level i18n capabilities for sidecar-based desktop applications.

## Documentation

- [Usage Guide](docs/guide-EN.md)
- [vbuild-go](docs/vbuild-go-EN.md)

## Directory Structure

```text
vDesktop/
├── Cargo.toml
├── docs/
└── crates/
    ├── vdesktop/      # Runtime shell
    └── vbuild-go/     # Go build helper
```

Example projects using this shell:

- [Serein](https://github.com/Vanadiry/Serein)
- [Seshat](https://github.com/Vanadiry/Seshat)

## Contributing and License

This project only accepts bug fixes and documentation corrections; new feature contributions are not accepted. Please read the [Contributing Guide](CONTRIBUTING-EN.md).  
This repository is licensed under the [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only). Contributions submitted to vDesktop are released under the same license by default.

Copyright © 2026-2027 Vanadiry
