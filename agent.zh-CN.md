> **语言：** [English](agent.md) | 简体中文

# Rooster Term Agent 开发规范

本文档定义在 **Rooster Term**（`rooster-term`）仓库中开发与维护时，AI Agent 与贡献者必须遵守的工程与文档规范。

## 1. 中英文双语文档规范（强制执行）

- **默认语言：** 所有文档文件（`*.md`）统一以**英文**作为默认主文档（`<name>.md`）。
- **中文对应版本：** 每一份文档都必须在同级目录下配备同步的**简体中文**版本（`<name>.zh-CN.md`）。
- **顶部语言切换栏：**
  - 英文主文档 `<name>.md` 首行必须包含：
    ```markdown
    > **Language:** English | [简体中文](<name>.zh-CN.md)
    ```
  - 简体中文文档 `<name>.zh-CN.md` 首行必须包含：
    ```markdown
    > **语言：** [English](<name>.md) | 简体中文
    ```
- **双语同步更新：** 以后凡是新建、修改或更新任何文档（包括但不限于 `README.md`、`CHANGELOG.md`、`CONTRIBUTING.md`、`SECURITY.md`、`agent.md`，以及 `docs/` 或 `crates/**/README.md` 下的全部文档），**必须同步更新英文版与简体中文版两份文件**，严禁只更新其中一种语言或新增单语文档。
- **内部交叉引用：** 英文文档互相引用对应的 `.md` 文件；简体中文文档优先引用对应的 `.zh-CN.md` 文件。
- **平台例外：** `.github/pull_request_template.md` 因 GitHub 模板机制限制保留单份英文文件。

## 2. 版本号与发布规范

- **语义化版本：** 从 `v0.7.0` 起严格遵循 `major.minor.patch`（[Semantic Versioning](https://semver.org/)）。
- **多处版本同步：** 变更版本号时需同步更新：
  - `Cargo.toml`（`[workspace.package].version` 及 `[workspace.dependencies]` 中所有内部 crate 版本）
  - `CHANGELOG.md` 与 `CHANGELOG.zh-CN.md`
  - `packaging/linux/ee.prica.rooster-term.metainfo.xml`

## 3. 品牌、仓库与项目溯源

- **产品与仓库：** 软件名称为 **Rooster Term**（GUI 二进制 `rooster-term`，命令行客户端 `rooster-cli`）；主仓库及更新检测地址为 `https://github.com/alexleft/rooster-term`（`crates/rooster-term/src/update.rs` 中 `RELEASES_API` 为 `https://api.github.com/repos/alexleft/rooster-term/releases/latest`）。
- **清理旧命名：** 禁止在代码、变量名、配置、资源或普通文档中引入 `rooste-ssh`、`rooste` 或旧二进制名 `rooster` 的痕迹。
- **保留合理溯源：** 仅在以下位置显式说明本软件以 [rooste-ssh](https://github.com/rooste-ssh/rooste-ssh) 为基础发展而来：
  - `Help → About Rooster Term` 对话框（`crates/rooster-term/src/dialogs.rs`，其中 `rooste-ssh` 带浏览器超链接）
  - `README.md` / `README.zh-CN.md` 与 `CHANGELOG.md` / `CHANGELOG.zh-CN.md`
- **视觉规范统一：** `docs/rooster-term-vi-kit/`、`packaging/icons/` 与 `crates/rooster-term/assets/icon-64.rgba` 须与统一后的卡通几何多面体“五彩大公鸡”VI 保持一致。

## 4. 工程安全、国际化与构建规则

- **内存与代码安全：** 全工作区启用 `unsafe_code = "forbid"`，禁止编写 `unsafe` 代码；敏感密钥与密码须使用 `zeroize` 清零。
- **UI 多语言一致性（`crates/rooster-term/assets/locales/`）：** 每当在 `crates/rooster-term/src/` 中新增或修改 `tr(...)` / `tr_fmt(...)` 文案时，必须同步更新全部 9 个语言 JSON 文件（`de.json`、`es.json`、`fr.json`、`ja.json`、`ko.json`、`pt-BR.json`、`ru.json`、`zh-CN.json`、`zh-TW.json`），保持占位符一致，并运行 `cargo test -p rooster-term i18n` 验证通过。
- **Windows 图标与构建：** `crates/rooster-term/build.rs` 会在 Windows 构建时通过 `rc.exe` 自动嵌入 `packaging/icons/rooster.ico` 与 `CARGO_PKG_VERSION` 版本元数据。修改界面、图标或资源后应验证 `cargo build --workspace`（Debug）与 `cargo build --workspace --release`（Release）。
- **提交前检查：** 提交前运行 `cargo fmt --all`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`（或 `cargo nextest run --workspace`）与 `cargo deny check`。
