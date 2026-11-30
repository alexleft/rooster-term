> **语言：** [English](README.md) | 简体中文

<p align="center">
  <img src="docs/rooster-term-vi-kit/svg/rooster-term-horizontal-lockup.svg" alt="Rooster Term" width="560">
</p>

# Rooster Term

一款使用 Rust 编写的快速、内存安全的 SSH、`tmux`、Telnet、原始 TCP 与串口终端，支持 Windows、Linux 和 macOS。内置标签页与分屏窗格、可搜索会话管理器、SFTP 文件面板、端口转发、密钥工具与内置 SSH 代理、原生 `tmux -CC` 控制模式，以及基于 SM4-GCM 的多后端端到端加密同步保险库。

![Rooster Term 界面预览：上下分屏会话、SFTP 文件面板与会话管理器](docs/images/split.png)

## 核心特性

- **会话与终端：** 支持多标签页、水平/垂直分屏以及带文件夹和标签的可搜索会话管理器；支持复制标签页、断线自动重连、向多标签页广播输入以及命令面板驱动全部操作。支持真彩色、Unicode、交互式滚动条、回滚搜索、单标签页缩放、可配置右键模式（*右键菜单*、*智能复制/粘贴*、*经典 PuTTY*）、多行粘贴预览以及可选 `Ctrl+V` 直接粘贴。
- **原生 `tmux` 控制模式（`tmux -CC`）：** 直接挂载远端 `tmux` 会话并映射为原生 GUI 标签页与分屏窗格，支持同步窗格输入、安全分离/重连与历史回滚捕获。
- **端到端加密保险库与多后端同步：** 内置 **SM4-GCM** 端到端加密保险库（`vault.json`），采用 `Argon2id` 主密码 + 24 词英文 BIP-39 恢复助记词双槽位保护；支持托管 SSH 私钥存储（SHA-256 去重）与基于 DEK 派生的本地凭据存储（`local_secrets.enc`）。可通过 **GitHub**、**S3 兼容对象存储** 或 **WebDAV** 异步三向增量同步加密配置、私钥、密码、脚本与 `known_hosts`（详见 [docs/vault_sync_spec.zh-CN.md](docs/vault_sync_spec.zh-CN.md)）。
- **登录认证与密钥工具：** 支持 OpenSSH Agent、Windows Pageant 或内置 SSH Agent；支持 OpenSSH 与 `.ppk`（v2/v3）密钥；支持系统钥匙串或加密保险库保存密码；支持键盘交互与一次性验证码（2FA）；交互式校验 `~/.ssh/known_hosts`；内置密钥生成器与 `.ppk` ⇄ OpenSSH 转换器；支持一键从 `~/.ssh/config` 与 PuTTY 会话导入。
- **端口转发与 SFTP：** 支持本地、远端和动态（SOCKS）端口转发与预设隧道、`ProxyJump` 跳板机、Agent 转发及 X11 转发。集成 SFTP 文件面板，支持目录浏览、拖拽上传与文件夹递归传输。
- **自动化脚本与会话录制：** 使用 [Rhai](https://rhai.rs) 脚本自动完成登录和命令编排，支持手动触发或连接时自动执行（详见 [docs/scripting.zh-CN.md](docs/scripting.zh-CN.md)）；支持会话文本日志与 asciinema `.cast` 录制回放。
- **多协议与国际化：** 支持 SSH、Telnet、原始 TCP 与串口连接；深色/浅色主题切换；U 盘便携模式；按会话开启旧版 SSH 算法兼容；内置 10 种界面语言（`en`、`zh-CN`、`zh-TW`、`ja`、`ko`、`de`、`fr`、`es`、`ru`、`pt-BR`），自动跟随系统区域设置。

## 界面截图

<table>
  <tr>
    <td width="50%">
      <img src="docs/images/files.png" alt="终端旁的 SFTP 文件面板">
      <p><b>SFTP 文件面板</b>：浏览远端目录，上传或下载文件与文件夹。</p>
    </td>
    <td width="50%">
      <img src="docs/images/editor.png" alt="配置了跳板机和两条隧道的会话编辑器">
      <p><b>已保存会话</b>：支持跳板机、标签以及随会话自动启动的端口隧道。</p>
    </td>
  </tr>
  <tr>
    <td>
      <img src="docs/images/search.png" alt="搜索终端输出">
      <p><b>输出搜索</b>：检索会话打印的全部内容（Ctrl+Shift+F）。</p>
    </td>
    <td>
      <img src="docs/images/palette.png" alt="按 split 过滤的命令面板">
      <p><b>命令面板</b>：所有操作一键直达（Ctrl+Shift+P）。</p>
    </td>
  </tr>
  <tr>
    <td>
      <img src="docs/images/keygen.png" alt="密钥生成器">
      <p><b>密钥工具</b>：生成密钥、转换 <code>.ppk</code> 文件、运行内置 SSH 代理。</p>
    </td>
    <td>
      <img src="docs/images/light.png" alt="浅色主题下的 Rooster Term">
      <p><b>浅色主题</b>：可在设置中切换深色或浅色外观。</p>
    </td>
  </tr>
</table>

## 安装方式

前往 [Releases 发布页](https://github.com/alexleft/rooster-term/releases) 下载对应平台的安装包或二进制文件：

| 平台 | 安装包 | 说明 |
|---|---|---|
| Windows | `rooster-term-*-x64.msi` | Windows 安装程序，带内嵌应用图标与开始菜单快捷方式 |
| Windows（便携版） | `rooster-term-*-windows-x64-portable.zip` | 解压即用，配置保存在程序同级目录 |
| Debian / Ubuntu | `rooster-term-*-amd64.deb` | `sudo apt install ./rooster-term-*-amd64.deb` |
| Fedora / openSUSE | `rooster-term-*.x86_64.rpm` | `sudo dnf install ./rooster-term-*.x86_64.rpm` |
| 通用 Linux | `rooster-term.flatpak` | `flatpak install --user rooster-term.flatpak` |
| 通用 Linux | `rooster-term-*-x86_64.AppImage` | 赋予可执行权限后直接运行 |
| 通用 Linux | `rooster-term-*-linux-x86_64.tar.gz` | 包含 `rooster-term` 与 `rooster-cli` 二进制 |
| macOS Apple Silicon（实验性） | `rooster-term-*-macos-arm64.dmg` | 将 *Rooster Term* 拖入 Applications |
| macOS Intel（实验性） | `rooster-term-*-macos-x64.dmg` | 将 *Rooster Term* 拖入 Applications |

**macOS 构建尚未经过 Apple 公证。** 首次打开时，请在 **系统设置 → 隐私与安全性** 中选择 **仍要打开**。

## 使用说明

启动 **Rooster Term** 后，可使用快速连接或点击 **➕** 新建已保存会话；双击会话即可连接，右键会话、标签页或终端区域可打开更多操作菜单。

| 快捷键 | 功能 |
|---|---|
| `Ctrl+,` / `⌘,` | 打开设置 |
| `Ctrl+N` / `⌘N` | 新建保存的会话 |
| `Ctrl+Shift+T` | 快速连接 |
| `Ctrl+Shift+P` | 打开命令面板 |
| `Ctrl+Shift+F` | 在终端输出中查找 |
| `Ctrl+Shift+W` | 关闭当前标签页 |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | 放大、缩小、重置缩放（亦支持 `Ctrl + 鼠标滚轮`） |
| `Ctrl+Shift+C` / `Ctrl+Shift+V` | 复制 / 粘贴（可在设置中开启 `Ctrl+V` 直接粘贴；macOS 使用 `⌘C` / `⌘V`） |

### X11 转发

在会话中启用 **Forward X11** 即可将远端图形程序显示在本地桌面。Linux 可直接使用；Windows 需先启动 VcXsrv 或 X410 等 X Server；macOS 需运行 XQuartz。系统只会将随机生成的认证 Cookie 发送给远端服务器，不会暴露本地真实显示 Cookie。

### 命令行客户端（`rooster-cli`）

```sh
rooster-cli user@host                              # 启动交互式 Shell
rooster-cli user@host ls                           # 执行单条远端命令
rooster-cli -J bastion -L 5432:db:5432 -N user@host   # 跳板机 + 端口转发
```

`rooster-cli` 会依次尝试 SSH Agent、`~/.ssh/id_ed25519`、`id_ecdsa` 与 `id_rsa`（或通过 `-i` 指定的私钥），并交互式响应密码或一次性验证码提示。运行 `rooster-cli --help` 查看全部参数。

## 配置与保险库存储

设置与已保存会话默认存储在各平台配置目录下的 `config.toml`：

- **Linux：** `~/.config/rooster-term/`
- **Windows：** `%APPDATA%\rooster-term\`
- **macOS：** `~/Library/Application Support/rooster-term/`

如需启用**便携模式**（例如放在 U 盘上运行），只需在 `rooster-term.exe` 同级目录放置一个名为 `portable` 的空文件，配置将改为保存在程序旁的 `rooster-term.toml` 中。

密码默认保存在操作系统钥匙串中；初始化加密保险库后，可全量转入 SM4-GCM 加密保险库（`vault.json` + `local_secrets.enc`）。

## 工作区架构

| Crate | 职责 |
|---|---|
| `rooster-term` | 桌面 GUI 主程序（`egui` / `eframe` + `wgpu`）、i18n 多语言、保险库界面与 Windows 资源嵌入 |
| `rooster-cli` | 命令行 SSH 客户端（`rooster-cli`） |
| `rooster-core` | 会话模型、TOML 配置、便携模式、PuTTY / `~/.ssh/config` 导入器 |
| `rooster-protocols` | `Transport` 抽象层、异步 SSH（`russh`）、Agent/X11/端口转发、Telnet、原始 TCP、串口 |
| `rooster-terminal` | `alacritty_terminal` 终端网格封装、输入编码、选区与回滚搜索 |
| `rooster-tmux` | Sans-I/O `tmux -CC` 控制模式解析器与窗口/窗格状态机 |
| `rooster-keys` | 密钥生成、PuTTY `.ppk`（v2/v3）导入导出、内置 SSH Agent 服务端 |
| `rooster-sftp` | 异步 SFTP 客户端与递归文件传输逻辑 |
| `rooster-vault` | SM4-GCM + `Argon2id` + BIP-39 加密保险库存储引擎 |
| `rooster-sync` | GitHub、S3 与 WebDAV 三方增量同步引擎及异步后台 Actor |
| `rooster-testkit` | 进程内 SSH/SFTP/Telnet/Agent 测试服务器与密钥夹具 |

## 从源码构建

需要 **Rust 1.95 或更高版本**（Edition 2024）。在 Windows 上构建 `rooster-term` 时，[crates/rooster-term/build.rs](crates/rooster-term/build.rs) 会自动调用 Windows 10 SDK 的 `rc.exe` 嵌入应用图标与版本元数据。

```sh
cargo build --workspace                 # Debug 构建
cargo build --workspace --release       # Release 构建
cargo run -p rooster-term               # 启动桌面应用
cargo run -p rooster-cli -- user@host   # 运行 CLI 客户端
```

### 构建 Windows MSI 安装包

```sh
cargo install --locked cargo-packager
cargo install --locked cargo-about --features cli
mkdir -p target/notices
cargo about generate -o target/notices/THIRD-PARTY-LICENSES.html packaging/about.hbs
cargo build --release -p rooster-term -p rooster-cli
cargo packager --release -p rooster-term --formats wix
```

测试与代码规范详见 [CONTRIBUTING.zh-CN.md](CONTRIBUTING.zh-CN.md)，架构设计详见 [docs/ROADMAP.zh-CN.md](docs/ROADMAP.zh-CN.md)。

## 版本管理规范

自 **`v0.7.0`** 起，Rooster Term 严格遵循 `major.minor.patch`（[语义化版本 2.0.0](https://semver.org/lang/zh-CN/)）。更新历史请参阅 [CHANGELOG.zh-CN.md](CHANGELOG.zh-CN.md)。

## 隐私与安全

Rooster Term 不收集任何遥测数据。除您主动连接的远程主机与保险库同步后端外，仅在开启“启动时检查更新”时，每次启动向 GitHub Releases API（`https://api.github.com/repos/alexleft/rooster-term/releases/latest`）发起一次版本查询请求。

如发现安全漏洞，请按 [SECURITY.zh-CN.md](SECURITY.zh-CN.md) 中的私密渠道报告。

## 致谢与许可协议

Rooster Term 基于 [rooste-ssh](https://github.com/rooste-ssh/rooste-ssh) 发展而来，原始 MIT 版权声明（`Copyright (c) 2026 Martin Vooremäe`）与许可文本完整保留于 [NOTICE](NOTICE)。

Copyright (c) 2026 Zhuhai Kapros Trading Co.,Ltd.

本项目采用 **[Rooster Term 源码可用非商用许可协议 1.0](LICENSE)**（[中文参考译文](LICENSE.zh-CN.md)，法律效力以英文原版为准）：
- **免费非商用：** 个人非商用、公立学校师生（用于非商用教学、学习与科研）、注册慈善及非营利组织（用于非商用公益活动）可免费使用官方发布版本。
- **源码研究与个人自用修改：** 个人可阅读、研究、修改及自行编译源代码，但**仅限修改者本人个人非商用使用**；未经书面授权，禁止向第三方分发、再发布或销售任何原始或衍生版本。
- **商业及机构授权：** 个人商用，以及企业、政府机构等非豁免组织的任何使用，均须事先向 Zhuhai Kapros Trading Co.,Ltd.（`alex@kapros.cn`）取得书面商业授权。
