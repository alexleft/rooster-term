> **Language:** English | [简体中文](agent.zh-CN.md)

# Agent Guidelines for Rooster Term

This document defines mandatory repository conventions for AI agents and contributors working on **Rooster Term** (`rooster-term`).

## 1. Bilingual Documentation Standard (Mandatory)

- **Default Language:** All documentation files (`*.md`) use **English** as the default primary file (`<name>.md`).
- **Chinese Twin:** Every documentation file MUST have a synchronized **Simplified Chinese** version (`<name>.zh-CN.md`) in the same directory.
- **Language Switcher Header:**
  - At the very top of `<name>.md`:
    ```markdown
    > **Language:** English | [简体中文](<name>.zh-CN.md)
    ```
  - At the very top of `<name>.zh-CN.md`:
    ```markdown
    > **语言：** [English](<name>.md) | 简体中文
    ```
- **Synchronized Updates:** Whenever any documentation file is created, modified, or updated (including `README.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, `agent.md`, and everything under `docs/` or `crates/**/README.md`), **both** `<name>.md` and `<name>.zh-CN.md` MUST be updated together in the same change. Never leave one language out of date or add a monolingual doc.
- **Cross-References:** In `.md` files, link to `.md` counterparts; in `.zh-CN.md` files, link to `.zh-CN.md` counterparts when they exist.
- **Platform Exception:** `.github/pull_request_template.md` remains a single English file as required by GitHub.

## 2. Versioning & Release Policy

- **Semantic Versioning:** Starting with `v0.7.0`, strictly follow `major.minor.patch` ([SemVer](https://semver.org/)).
- **Version Synchronization:** Keep versions aligned across:
  - `Cargo.toml` (`[workspace.package].version` and internal crate dependencies under `[workspace.dependencies]`)
  - `CHANGELOG.md` and `CHANGELOG.zh-CN.md`
  - `packaging/linux/ee.prica.rooster-term.metainfo.xml`

## 3. Branding, Repository & Heritage

- **Product & Repository:** Product name is **Rooster Term** (`rooster-term` GUI binary, `rooster-cli` CLI binary); primary repository and update endpoint is `https://github.com/alexleft/rooster-term` (`https://api.github.com/repos/alexleft/rooster-term/releases/latest` in `crates/rooster-term/src/update.rs`).
- **No Unintended Legacy Traces:** Do not introduce `rooste-ssh`, `rooste`, or `rooster` (old binary name) traces in code, identifiers, configs, assets, or docs.
- **Intentional Heritage Attribution:** Keep explicit attribution that Rooster Term is developed based on [rooste-ssh](https://github.com/rooste-ssh/rooste-ssh) in:
  - Help → About dialog (`crates/rooster-term/src/dialogs.rs`, with clickable hyperlink on `rooste-ssh`)
  - `README.md` / `README.zh-CN.md` and `CHANGELOG.md` / `CHANGELOG.zh-CN.md`
- **Visual Identity Consistency:** Keep `docs/rooster-term-vi-kit/`, `packaging/icons/`, and `crates/rooster-term/assets/icon-64.rgba` synchronized with the unified cartoon-geometric 3D-faceted rooster mascot.

## 4. Engineering, i18n & Build Rules

- **Safety:** `unsafe_code = "forbid"` across the entire workspace. Never introduce `unsafe`. Zeroize all sensitive secrets (`zeroize`).
- **UI Localization (`crates/rooster-term/assets/locales/`):** Whenever adding or changing any `tr(...)` or `tr_fmt(...)` string in `crates/rooster-term/src/`, update **all 9** locale JSON files (`de.json`, `es.json`, `fr.json`, `ja.json`, `ko.json`, `pt-BR.json`, `ru.json`, `zh-CN.json`, `zh-TW.json`) with matching `{placeholders}` and run `cargo test -p rooster-term i18n`.
- **Windows Icon & Packaging:** `crates/rooster-term/build.rs` embeds `packaging/icons/rooster.ico` and `CARGO_PKG_VERSION` into Windows executables via `rc.exe`. Verify both `cargo build --workspace` and `cargo build --workspace --release` when changing binaries, assets, or resources.
- **Pre-PR Verification:** Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (or `cargo nextest run --workspace`), and `cargo deny check`.
