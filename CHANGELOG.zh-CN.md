> **语言：** [English](CHANGELOG.md) | 简体中文

# 更新日志

本文件记录 **Rooster Term** 的所有重要变更。格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号自 `v0.7.0` 起严格遵循 `major.minor.patch`（[语义化版本规范](https://semver.org/lang/zh-CN/)）。

## [0.7.3] - 2026-12-17

### 新增

- **已连接标签页右键 `tmux` 子菜单：** 为已连接终端/SSH 标签页的右键菜单新增 `tmux` 子菜单（包含 `tmux -CC` 与 `tmux -CC attach`），并同步覆盖全部 10 种界面语言。
- **文档截图与视觉资源更新：** 重绘双语 README 中的最新截图（保险库启用、会话创建与连接、`tmux -CC`、SFTP 面板等），突出介绍保险库同步与 `tmux` 控制模式亮点，补充 macOS 门禁（Gatekeeper）安全提示处理说明，并新增 `1280×640` GitHub 社交预览图。

### 变更

- **依赖升级与兼容性适配：** 升级 UI、SSH 与 TLS 核心依赖（`egui` / `eframe` / `egui_kittest` 至 `0.38.1`、`egui_tiles` 至 `0.19.0`、`russh` 至 `0.66.2` 并显式启用算法与密钥加密特性、`rustls` 至 `0.23.49`、`serde` 至 `1.0.230`、`serde_json` 至 `1.0.157`），修复被撤回/安全告警依赖锁定，并将 `rooster-testkit` 测试镜像基础环境升级至 `alpine:3.25`。

## [0.7.2] - 2026-12-01

### 新增

- **About 对话框版权与许可链接：** 在 `Help → About Rooster Term` 中新增 `Copyright (c) 2026 Zhuhai Kapros Trading Co.,Ltd.` 版权声明及 **Rooster Term Source-Available Non-Commercial License 1.0** 可点击超链接。
- **双语协议与声明文件：** 新增简体中文参考译文 [LICENSE.zh-CN.md](LICENSE.zh-CN.md) 与 [NOTICE](NOTICE)，完整保留上游 `rooste-ssh` 的 MIT 版权及许可文本。

### 变更

- **许可协议与版权信息：** 将项目授权从 MIT 变更为 **Rooster Term Source-Available Non-Commercial License 1.0**（版权方：`Zhuhai Kapros Trading Co.,Ltd.`），同步更新 `LICENSE`、Cargo 清单、Windows `LICENSE.rtf` 与可执行文件版本资源、Linux/Snap/Winget 打包配置及中英文双语文档。
- **依赖与安全更新：** 升级 `russh-sftp` 至 `4.0.0`（同步适配 `rooster-testkit` `SftpHandle`）、升级 `curve25519-dalek` 至 `5.1.0`（修复 `RUSTSEC-2026-0620`），并升级 `sha2` 至 `0.11.3`。

## [0.7.1] - 2026-11-27

### 新增

- **VI 品牌化与多语言 Windows 安装包：** 新增符合统一视觉规范的 WiX 横幅/对话框侧边栏位图（`wix-banner.bmp`、`wix-dialog.bmp`）、中英文 WiX 本地化文件（`en-US.wxl`、`zh-CN.wxl`）及兼容代码页 `936` 的 `LICENSE.rtf`，补充桌面快捷方式图标绑定与 8 语言 NSIS 安装器配置（`nsis-header.bmp`、`nsis-sidebar.bmp`）。

### 修复

- **无头 CI 与非英语系统测试兼容性：** 将 `crates/rooster-term/tests/vault_e2e.rs` 中的 `wgpu` 截图渲染改为由 `ROOSTER_SAVE_SCREENSHOTS` 按需触发，显式固定测试语言为 `Language::En`，并统一全工作区 `cargo fmt --all` 代码格式。

## [0.7.0] - 2026-11-27

基于 [rooste-ssh](https://github.com/rooste-ssh/rooste-ssh) 迭代发展而来的首个 **Rooster Term**（`rooster-term`）版本。

### 新增

- **原生 `tmux` 控制模式（`tmux -CC`）：** 集成 `rooster-tmux`，支持将远端 `tmux` 会话映射为原生标签页与分屏窗格、同步窗格输入、安全分离/重连与历史回滚捕获。
- **端到端加密保险库与多后端同步：** 新增 `rooster-vault`（SM4-GCM + `Argon2id` 主密码 + 24 词 BIP-39 恢复助记词、SHA-256 去重 SSH 密钥资产及 `local_secrets.enc`）与 `rooster-sync`（支持 GitHub、S3 兼容存储与 WebDAV 的全异步三向增量同步）。
- **多语言界面（10 种语言）：** 支持 `en`、`zh-CN`、`zh-TW`、`ja`、`ko`、`de`、`fr`、`es`、`ru`、`pt-BR` 及系统语言自动识别。
- **Help → About 对话框：** 展示软件名称、版本号，并在底部以小字超链接标明本软件以 [rooste-ssh](https://github.com/rooste-ssh/rooste-ssh) 为基础发展而来。
- **Windows 图标与版本信息嵌入：** 新增 `crates/rooster-term/build.rs`，为编译生成的 Windows 可执行文件及 `rooster-term-0.7.0-x64.msi` 安装包内嵌应用图标与 `0.7.0` 版本元数据。
- **中英文双语文档规范：** 新增 `agent.md` / `agent.zh-CN.md`，并完成全仓库默认英文与简体中文双语文档同步。

### 变更

- **品牌重塑与清理：** 统一项目名称为 **Rooster Term**（`rooster-term` / `rooster-cli`），彻底清理代码、资产及测试密钥夹具中的 `rooste-ssh` 残留痕迹（测试口令统一重生成为 `rooster`），并将版本更新检测与项目主页迁移至 `https://github.com/alexleft/rooster-term`。
- **统一视觉识别系统：** 将 VI 规范展示板、矢量 SVG、全尺寸透明 PNG、`.ico` 与 `icon-64.rgba` 统一为卡通几何多面体“五彩大公鸡”形象。
- **版本管理规范：** 工作区版本号升级至 `0.7.0`，正式执行 `major.minor.patch` 语义化版本管理。

[0.7.3]: https://github.com/alexleft/rooster-term/releases/tag/v0.7.3
[0.7.2]: https://github.com/alexleft/rooster-term/releases/tag/v0.7.2
[0.7.1]: https://github.com/alexleft/rooster-term/releases/tag/v0.7.1
[0.7.0]: https://github.com/alexleft/rooster-term/releases/tag/v0.7.0
