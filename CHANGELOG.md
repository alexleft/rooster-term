> **Language:** English | [简体中文](CHANGELOG.zh-CN.md)

# Changelog

All notable changes to **Rooster Term** are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and release versions strictly follow `major.minor.patch` ([Semantic Versioning](https://semver.org/)).

## [0.7.3] - 2026-12-17

### Added

- **Connected Tab `tmux` Submenu:** Added a `tmux` submenu (`tmux -CC` and `tmux -CC attach`) to the right-click context menu of active SSH/terminal tabs, localized across all 10 supported languages.
- **Updated Documentation & Visual Assets:** Refreshed bilingual README screenshots covering Vault onboarding, session management, `tmux -CC`, and SFTP, highlighted Vault Sync and `tmux` Control Mode, added macOS Gatekeeper quarantine guidance, and added a `1280×640` GitHub social preview asset.

### Changed

- **Dependencies & Compatibility:** Upgraded UI, SSH, and TLS dependencies (`egui` / `eframe` / `egui_kittest` `0.38.1`, `egui_tiles` `0.19.0`, `russh` `0.66.2` with explicit KEX/cipher/key-encryption features, `rustls` `0.23.49`, `serde` `1.0.230`, `serde_json` `1.0.157`), resolved yanked/advisory lockfile entries, and updated `rooster-testkit` Docker base images to `alpine:3.25`.

## [0.7.2] - 2026-12-01

### Added

- **About Dialog Copyright & License Link:** Added `Copyright (c) 2026 Zhuhai Kapros Trading Co.,Ltd.` and a clickable link to the **Rooster Term Source-Available Non-Commercial License 1.0** in `Help → About Rooster Term`.
- **License & Notice Files:** Added Simplified Chinese reference translation (`LICENSE.zh-CN.md`) and `NOTICE` preserving upstream `rooste-ssh` MIT copyright and license text.

### Changed

- **Licensing & Attribution:** Switched project licensing from MIT to **Rooster Term Source-Available Non-Commercial License 1.0** (`Copyright (c) 2026 Zhuhai Kapros Trading Co.,Ltd.`) across `LICENSE`, Cargo manifests, Windows `LICENSE.rtf` / executable version metadata, Linux/Snap/Winget packaging, and bilingual documentation.
- **Dependencies & Security:** Upgraded `russh-sftp` to `4.0.0` (adapted `rooster-testkit` `SftpHandle`), `curve25519-dalek` to `5.1.0` (`RUSTSEC-2026-0620`), and `sha2` to `0.11.3`.

## [0.7.1] - 2026-11-27

### Added

- **VI-Branded & Localized Windows Installers:** Added VI-themed WiX banner/dialog bitmaps (`wix-banner.bmp`, `wix-dialog.bmp`), localized WiX `.wxl` files (`en-US` and `zh-CN`) with codepage-safe `LICENSE.rtf`, desktop shortcut icon binding, and an 8-language NSIS installer configuration (`nsis-header.bmp`, `nsis-sidebar.bmp`).

### Fixed

- **Headless CI & Non-English Locale Tests:** Guarded optional `wgpu` screenshot rendering in `crates/rooster-term/tests/vault_e2e.rs` behind `ROOSTER_SAVE_SCREENSHOTS`, forced `Language::En` for deterministic test assertions, and normalized workspace formatting (`cargo fmt --all`).

## [0.7.0] - 2026-11-27

The first **Rooster Term** (`rooster-term`) release iterated from [rooste-ssh](https://github.com/rooste-ssh/rooste-ssh).

### Added

- **Native `tmux` Control Mode (`tmux -CC`):** Integrated `rooster-tmux` for attaching to remote `tmux` sessions with native GUI tabs, split panes, synchronized pane input, clean detach/reattach, and scrollback capture.
- **End-to-End Encrypted Vault & Multi-Backend Sync:** Added `rooster-vault` (SM4-GCM + `Argon2id` master password + 24-word BIP-39 recovery mnemonic, deduplicated SSH key storage, and `local_secrets.enc`) and `rooster-sync` (asynchronous 3-way incremental sync across GitHub, S3-compatible storage, and WebDAV).
- **Multi-Language UI (10 Locales):** Added localization support (`en`, `zh-CN`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`, `ru`, `pt-BR`) with automatic system-locale detection.
- **Help → About Dialog:** Displays software name, `v0.7.0` version, and a clickable attribution link to [rooste-ssh](https://github.com/rooste-ssh/rooste-ssh).
- **Windows Resource Embedding:** Added `crates/rooster-term/build.rs` to embed the application icon and `0.7.0` version metadata into compiled Windows binaries and the `rooster-term-0.7.0-x64.msi` installer.
- **Bilingual Documentation Standard:** Established `agent.md` / `agent.zh-CN.md` and synchronized English/Simplified Chinese documentation across the repository.

### Changed

- **Rebrand & Cleanup:** Renamed and unified the project as **Rooster Term** (`rooster-term` / `rooster-cli`), eliminated legacy `rooste-ssh` traces across code, assets, and test fixtures (`TEST_KEY_PASSPHRASE` regenerated as `"rooster"`), and pointed update checks and repository links to `https://github.com/alexleft/rooster-term`.
- **Unified Visual Identity:** Designed the cartoon-geometric 3D-faceted colorful rooster mascot across the VI system board, vector SVGs, multi-size PNGs, `.ico`, and `icon-64.rgba`.
- **Versioning Policy:** Bumped workspace version to `0.7.0` and standardized on `major.minor.patch` Semantic Versioning.

[0.7.3]: https://github.com/alexleft/rooster-term/releases/tag/v0.7.3
[0.7.2]: https://github.com/alexleft/rooster-term/releases/tag/v0.7.2
[0.7.1]: https://github.com/alexleft/rooster-term/releases/tag/v0.7.1
[0.7.0]: https://github.com/alexleft/rooster-term/releases/tag/v0.7.0
