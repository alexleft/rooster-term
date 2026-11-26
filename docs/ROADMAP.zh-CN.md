> **语言：** [English](ROADMAP.md) | 简体中文

# Rooster Term 开发路线图

## 目标

使用 Rust 编写一款内存安全、跨平台（Linux、Windows 与 macOS）的 **GUI** SSH 客户端，将日常远程运维所需的能力集成在同一款轻量级应用中。

### 核心特性

- 标签页与分屏窗格
- 带文件夹与标签的可搜索会话管理器；简洁 TOML 配置并支持便携模式
- 兼容现有 OpenSSH 配置：支持读取 `~/.ssh/config` 与 `known_hosts`
- 内置 SFTP 文件浏览器、密钥生成器与 SSH Agent
- 端口转发界面与预设隧道、`ProxyJump` 跳板机、Agent 转发及 X11 转发
- 现代渲染管线：真彩色、HiDPI、字体回退、单标签页缩放
- 心跳保活、断线自动重连、复制会话
- 向多个会话广播输入、命令面板

### 互操作性

方便从其他终端迁移的用户：支持从 PuTTY（Windows 注册表、`~/.putty/sessions`）导入会话、直接使用或转换 `.ppk` 密钥，并支持使用 Pageant 中托管的密钥登录（内置 Agent 使用 OpenSSH Agent 协议）。

## 关键决策

| 主题 | 决策 |
|---|---|
| 应用形态 | 桌面 GUI 应用（`egui`）。`rooster-cli` 兼具命令行客户端与集成测试用途 |
| 协议支持 | 以 SSH 为先，通过统一的 `Transport` trait 扩展串口、Telnet 与原始 TCP；不计划支持 rlogin |
| 旧版算法 | 默认采用现代安全算法集；小范围旧版算法仅支持**按会话单独启用**（见 [安全性](#安全性)） |
| 支持平台 | Linux 与 Windows；自 0.2.0 起提供实验性 macOS 构建 |
| 开源协议 | MIT |
| 最低 Rust 版本 | Rust 1.95（2024 Edition，由 `eframe` 要求） |

## 技术栈

| 模块 | 选型 | 原因 |
|---|---|---|
| SSH | `russh`（`ring` 加密后端） | 纯 Rust 异步实现；`ring` 在 Windows 下易于构建 |
| 异步运行时 | `tokio` | `russh` 所需异步运行时 |
| 终端仿真 | `alacritty_terminal` | 经过充分验证的 VT 解析器与网格状态机 |
| GUI | `egui`/`eframe` + 自定义终端控件 | 构建迅速、跨平台体验一致、基于 `wgpu` GPU 加速 |
| SFTP | `russh-sftp` | 与 `russh` 配合紧密 |
| 密钥格式 | `ssh-key` + 自研 `.ppk` 解析/导出 | 密钥生成/转换与 `.ppk` 直接导入 |
| SSH Agent | `ssh-agent-lib` | Linux Unix Socket；Windows OpenSSH 命名管道 |
| 密钥/保险库 | `keyring` / `rooster-vault` (`SM4-GCM`) | 支持系统凭据库，并新增无 OS Keyring 依赖的端到端加密保险库 |
| 串口 | `serial2` | 宽松开源协议（BSD-2-Clause/Apache-2.0） |
| 配置 | `serde` + `toml` | 简洁易读的配置文件 |

## 架构概览

```text
crates/
├─ rooster-core/       会话/配置模型、TOML 配置、ssh_config 与 PuTTY 导入
├─ rooster-protocols/  Transport trait：SSH (russh)、串口、Telnet、原始 TCP
├─ rooster-terminal/   alacritty_terminal 封装：输入编码、选区、回滚搜索
├─ rooster-tmux/       Sans-I/O tmux -CC 控制模式解析与状态机
├─ rooster-keys/       密钥生成、.ppk 导入导出、内置 SSH Agent
├─ rooster-sftp/       SFTP 操作与传输队列
├─ rooster-vault/      SM4-GCM + Argon2id + BIP-39 端到端加密保险库
├─ rooster-sync/       GitHub / S3 / WebDAV 增量同步引擎与异步 Actor
├─ rooster-term/       egui 桌面主程序（rooster-term）
├─ rooster-cli/        无头命令行客户端（rooster-cli）
└─ rooster-testkit/    共享测试夹具与进程内测试服务器
```

- GUI 与各会话之间通过消息通道通信，慢速网络绝不会阻塞界面渲染。
- 终端控件、标签页、日志与输入广播统一基于 `Transport`（[crates/rooster-protocols/src/lib.rs](../crates/rooster-protocols/src/lib.rs)）。
- 每个会话配置均携带 `protocol` 字段（`ssh`、`serial`、`telnet`、`raw`）。

## 里程碑

每个里程碑均需在 **Linux 与 Windows** CI 上通过全部测试方可完成。

### M0 — 基础设施 ✅
- Cargo 工作区、`rustfmt`、`clippy`、`cargo-deny`、MIT 许可、README。
- `ci.yml`：代码风格检查、Linux + Windows × stable + MSRV 测试矩阵、OpenSSH Docker 集成测试、`cargo-deny`、覆盖率。
- `rooster-testkit` 框架与 OpenSSH Docker 夹具；Dependabot。

### M1 — 命令行客户端 (`rooster-cli`) ✅
- 密码、私钥文件与 Agent 认证。
- 基于 `known_hosts` 的主机密钥校验。
- 原始模式终端下的交互式 PTY 与窗口尺寸调整。
- 进程内 `russh` 测试服务器与 Windows OpenSSH Server CI 任务。

### M2 — 终端控件 ✅
- 在 `egui` 中渲染 `alacritty_terminal` 网格。
- 完善键盘映射（含 Windows AltGr 与 IME）、鼠标事件上报、选区与剪贴板、回滚缓冲、尺寸同步。
- 制表符与块字符采用矢量绘制确保跨单元格无缝衔接；加载系统 CJK 与符号回退字体。
- 测试覆盖：`insta` 网格快照测试、`vttest`/`esctest` 回归测试、`egui_kittest` UI 测试与截图对比测试。

### M3 — 首个可用桌面版 (MVP) ✅
- 带已保存配置的会话管理器。
- 从 `~/.ssh/config` 与 PuTTY 导入配置。
- 标签页、设置窗口、未知主机密钥确认窗口、OS 凭据库密码保存与便携模式。

### M4 — 进阶能力 ✅
- 分屏窗格；本地、远端与动态（SOCKS）端口转发；`ProxyJump`；Agent 转发；断线自动重连；广播输入；命令面板（`Ctrl+Shift+P`）。
- 按会话开启“允许旧版算法”并在标签页显示 `⚠` 提示；`rooster-cli` 同步支持 `-J`、`-L`、`-R`、`-D`、`-A`、`-N`。

### M5 — 内置工具 ✅
- 支持拖拽上传、进度取消、批量与文件夹传输的 SFTP 面板。
- 密钥生成器（Ed25519、ECDSA P-256、RSA 3072/4096）、PuTTY ⇄ OpenSSH 密钥转换器与跨平台内置 SSH Agent。

### M5b — 多协议扩展 ✅
- **原始 TCP：** 基于 `tokio` 的纯 TCP 流。
- **Telnet：** 内置轻量 Telnet 协商（ECHO、SGA、NAWS、TTYPE）。
- **串口：** 基于 `serial2`，支持波特率、数据位、校验位、停止位、流控与串口自动枚举。

### M6 — 打包分发 ✅
- Windows：MSI（WiX）、winget 清单、便携 zip、签名预留。
- Linux：`.deb`、`.rpm`、AppImage、Flatpak。
- 自动化发布工作流 `release.yml` 与启动更新检查。

### 0.1 之后的演进

首个版本之后陆续新增：

- 键盘交互式登录（支持一次性验证码）、X11 转发（随机认证 Cookie）。
- 回滚输出搜索（`Ctrl+Shift+F`）、单标签页缩放、标签与会话右键菜单、版本更新横幅。
- 会话文本日志与 asciinema `.cast` 录制回放、Rhai 自动化脚本（[docs/scripting.zh-CN.md](scripting.zh-CN.md)）。
- 实验性 macOS `.dmg` 构建与 crates.io 发布支持。
- 原生 `tmux -CC` 控制模式、SM4-GCM 端到端加密保险库与 GitHub / S3 / WebDAV 多后端增量同步（[docs/vault_sync_spec.zh-CN.md](vault_sync_spec.zh-CN.md)）。

### 暂不计划的功能

- **在 Windows 上由内置 Agent 提供 Pageant 协议服务：** 需要依赖窗口消息与共享内存等 `unsafe` 操作（本工作区全局禁止 `unsafe`）。Rooster Term 已可直接*消费*运行中 Pageant 持有的密钥。
- **FIDO2 / 硬件安全密钥（`sk-ed25519`）：** 需要 USB HID 通信与实体硬件测试；目前可通过转发 OpenSSH Agent 使用。
- **脚本之外的二进制插件系统：** Rhai 脚本已覆盖绝大多数会话自动化场景。

## 测试策略

| 层级 | 覆盖范围 | 工具 |
|---|---|---|
| 单元测试 | 配置解析、导入、`.ppk`、按键转义编码 | `cargo test` / `cargo-nextest` |
| 属性测试 | 解析器永不 panic；导入导出往返一致性 | `proptest` |
| 快照测试 | 转义序列处理后的终端网格状态 | `insta` |
| 集成测试 (SSH) | 认证方式、主机密钥、PTY、转发、SFTP、Agent | 进程内 `russh` 服务器 + Docker OpenSSH |
| 互操作测试 | 多版本 OpenSSH、Dropbear、旧版算法服务器 | Docker 镜像 |
| GUI 测试 | 会话管理器、标签页、对话框、终端控件 | `egui_kittest` |
| 端到端测试 | 通过 `rooster-cli` 运行脚本化会话 | `expectrl` |
| 模糊测试 | 终端输入、`.ppk`、配置、SFTP 协议 | `cargo-fuzz` |
| 基准测试 | 终端吞吐量、渲染帧耗时 | `criterion` |

### GitHub 工作流

- **`ci.yml`**：每次推送与 PR 触发，执行格式、Clippy、文档警告检查、多系统测试矩阵、`cargo-deny` 与覆盖率统计。
- **`nightly.yml`**：每日定时触发模糊测试、全互操作矩阵、Beta/Nightly 工具链验证与性能基准对比。
- **`release.yml`**：打 `v*` 标签后触发，完成构建、打包、安装冒烟测试、校验和生成与发布。

## 安全性

| 级别 | 算法集 | 行为 |
|---|---|---|
| 默认 | `mlkem768x25519`（后量子混合）、`curve25519`、ECDH NIST P-256/384/521、DH group 14–18 与 SHA-2 KEX；Ed25519、ECDSA、RSA-SHA2 密钥；ChaCha20-Poly1305、AES-GCM、AES-CTR；HMAC-SHA2（含 ETM） | 始终启用 |
| 旧版（单会话可选） | DH group 14、group 1 与 SHA-1 group-exchange；`ssh-rsa` SHA-1 签名；AES-CBC；HMAC-SHA1（含 ETM） | 默认关闭；严禁全局开启；标签页显示 `⚠` |
| 永不支持 | SSH-1、DSA、DES/3DES、RC4 | 未实现且编译期禁用 |

- 全工作区启用 `unsafe_code = "forbid"`，密钥材料存储在可自动清零的 `zeroize` 内存中。
- 已知上游问题：`rsa` crate 受 Marvin 时序侧信道（RUSTSEC-2023-0071）影响且暂无修复版，因客户端仅在登录时本地低频签名，故在 `deny.toml` 中作显式豁免；日常推荐优先使用 Ed25519 密钥。
- 算法策略实现位于 [crates/rooster-protocols/src/ssh/algorithms.rs](../crates/rooster-protocols/src/ssh/algorithms.rs)。
