> **语言：** [English](README.md) | 简体中文

<p align="center">
  <img src="docs/rooster-term-vi-kit/svg/rooster-term-horizontal-lockup.svg" alt="Rooster Term" width="560">
</p>

# Rooster Term

一款使用 Rust 编写的快速、内存安全的 SSH、`tmux`、Telnet、原始 TCP 与串口终端，支持 Windows、Linux 和 macOS。内置标签页与分屏窗格、可搜索会话管理器、SFTP 文件面板、端口转发、密钥工具与内置 SSH 代理、原生 `tmux -CC` 控制模式，以及基于 SM4-GCM 的多后端端到端加密同步保险库。

![Rooster Term 深色界面预览：上下分屏 SSH 终端、SFTP 文件面板与会话管理器](docs/images/split.png)

## 核心特性

- **会话与终端：** 支持多标签页、水平/垂直分屏以及带文件夹和标签的可搜索会话管理器；支持复制标签页、断线自动重连、向多标签页广播输入以及命令面板驱动全部操作。支持真彩色、Unicode、交互式滚动条、回滚搜索、单标签页缩放、可配置右键模式（*右键菜单*、*智能复制/粘贴*、*经典 PuTTY*）、多行粘贴预览以及可选 `Ctrl+V` 直接粘贴。
- **原生 `tmux` 集成（`tmux -CC`）：** 直接挂载远端 `tmux` 会话并映射为原生 GUI 标签页与分屏窗格，支持同步窗格输入、安全分离/重连与历史回滚捕获。
- **端到端加密保险库与多后端同步：** 内置 **SM4-GCM** 端到端加密保险库（`vault.json`），采用 `Argon2id` 主密码 + 24 词英文 BIP-39 恢复助记词双槽位保护；支持托管 SSH 私钥存储（SHA-256 去重）与基于 DEK 派生的本地凭据存储（`local_secrets.enc`）。可通过 **GitHub**、**S3 兼容对象存储** 或 **WebDAV** 异步三向增量同步加密配置、私钥、密码、脚本与 `known_hosts`（详见 [docs/vault_sync_spec.zh-CN.md](docs/vault_sync_spec.zh-CN.md)）。
- **登录认证与密钥工具：** 支持 OpenSSH Agent、Windows Pageant 或内置 SSH Agent；支持 OpenSSH 与 `.ppk`（v2/v3）密钥；支持系统钥匙串或加密保险库保存密码；支持键盘交互与一次性验证码（2FA）；交互式校验 `~/.ssh/known_hosts`；内置密钥生成器与 `.ppk` ⇄ OpenSSH 转换器；支持一键从 `~/.ssh/config` 与 PuTTY 会话导入。
- **端口转发与 SFTP：** 支持本地、远端和动态（SOCKS）端口转发与预设隧道、`ProxyJump` 跳板机、Agent 转发及 X11 转发。集成 SFTP 文件面板，支持目录浏览、拖拽上传与文件夹递归传输。
- **自动化脚本与会话录制：** 使用 [Rhai](https://rhai.rs) 脚本自动完成登录和命令编排，支持手动触发或连接时自动执行（详见 [docs/scripting.zh-CN.md](docs/scripting.zh-CN.md)）；支持会话文本日志与 asciinema `.cast` 录制回放。
- **多协议与国际化：** 支持 SSH、Telnet、原始 TCP 与串口连接；深色/浅色主题切换；U 盘便携模式；按会话开启旧版 SSH 算法兼容；内置 10 种界面语言（`en`、`zh-CN`、`zh-TW`、`ja`、`ko`、`de`、`fr`、`es`、`ru`、`pt-BR`），自动跟随系统区域设置。

## 核心亮点

### 零知识加密保险库与多后端同步（Vault Syncing）

让您的全部 SSH 会话配置、密码、脚本、`known_hosts` 与私钥在多台设备之间安全漫游，云端存储后端全程无法接触任何明文凭据：

- **本地端到端加密后上传：** `vault.json` 中的每一条记录均在本地使用 **SM4-GCM**（结合规范化 AAD 防篡改校验）加密；128 位随机数据密钥（DEK）由 **`Argon2id` 主密码** 与离线 **24 词英文 BIP-39 恢复助记词** 双槽位独立保护；同步凭据本身亦通过 DEK 派生密钥加密存放于 `local_secrets.enc`。
- **一等公民级托管 SSH 密钥库：** 从磁盘、`~/.ssh` 导入或应用内生成的私钥以 **SHA-256** 去重存储为独立资产，与具体会话解耦（删除会话不会误删私钥），并随保险库自动加密同步至其他设备。
- **自由选择同步后端与三向增量合并：** 支持 **GitHub（私有仓库）**、**S3 兼容对象存储**（AWS S3、Cloudflare R2、MinIO、阿里云 OSS 等）以及 **WebDAV**。通过后台异步线程与三向逻辑版本号合并策略安全解决多端并发编辑冲突（详见 [docs/vault_sync_spec.zh-CN.md](docs/vault_sync_spec.zh-CN.md)）。

### 原生 `tmux` 控制模式集成（`tmux -CC`）

将远端服务器的 `tmux` 会话生命周期与桌面端原生交互体验合二为一，彻底告别前缀快捷键冲突与网络断线中断：

- **协议级无侵入解析：** 基于 Sans-I/O 架构的 `rooster-tmux` 状态机直接解析 `tmux -CC new-session -A -s ...` 控制流协议，不依赖屏幕转义字符抓取。
- **原生标签页、分屏与流控：** 远端 tmux 窗口与分屏拓扑自动映射为客户端原生 `egui_tiles` 标签页与水平/垂直分屏窗格，支持鼠标滚轮滚动、可交互滚动条以及网关旁的 **`+`** 一键新建 tmux 窗口；重连时自动抓取可配置行数的历史回滚（默认 1,000 行），并配合 `pause-after` 流控防止海量日志刷屏阻塞界面。
- **持久化高效运维：** 在会话配置中勾选 **连接时自动附加 tmux (-CC)**，即使合盖休眠或 VPN 切换，远端任务依然持续运行；支持 `tmux: 同步窗格` 广播输入以及 `Ctrl+Shift+W` 无损分离会话。

## 功能演示与界面截图

<table>
  <tr>
    <td width="50%">
      <img src="docs/images/vault-onboarding.png" alt="首次安装启用 SM4-GCM 加密保险库并备份 24 词 BIP-39 恢复助记词">
      <p><b>1. 首次启用加密保险库</b>：设置 <code>Argon2id</code> 主密码并离线备份 24 词 BIP-39 恢复助记词，即使忘记主密码也可安全恢复。</p>
    </td>
    <td width="50%">
      <img src="docs/images/vault-sync.png" alt="配置 GitHub、S3 或 WebDAV 多后端加密保险库同步">
      <p><b>2. 配置多后端保险库同步</b>：绑定私有 <b>GitHub</b> 仓库、<b>S3 对象存储</b>或 <b>WebDAV</b>，实现跨设备端到端加密自动同步。</p>
    </td>
  </tr>
  <tr>
    <td>
      <img src="docs/images/vault-keys.png" alt="保险库内 SHA-256 去重的托管 SSH 私钥库">
      <p><b>3. 托管 SSH 私钥库</b>：导入或生成 Ed25519 私钥并由 SHA-256 去重保管在加密保险库中，统一配置口令与连接安全策略。</p>
    </td>
    <td>
      <img src="docs/images/session-editor.png" alt="创建和编辑配置了跳板机、tmux -CC 自动附加、标签与端口隧道的 SSH 会话">
      <p><b>4. 创建并配置 SSH 会话</b>：一站式配置 <code>ProxyJump</code> 跳板机、本地/SOCKS 端口转发隧道、分组标签以及 <code>tmux -CC</code> 自动附加。</p>
    </td>
  </tr>
  <tr>
    <td>
      <img src="docs/images/tmux-cc.png" alt="tmux -CC 控制模式将远端多个窗格映射为桌面原生分屏与标签">
      <p><b>5. 原生 <code>tmux -CC</code> 控制模式</b>：远端 <code>tmux</code> 窗口和分屏直接映射为原生 GUI 标签页与分屏窗格，支持网关快捷新建窗口与同步输入。</p>
    </td>
    <td>
      <img src="docs/images/sftp.png" alt="终端旁集成的 SFTP 文件浏览与传输面板">
      <p><b>6. 集成 SFTP 文件面板</b>：在 SSH 终端旁直接浏览远端目录、拖拽上传文件或递归传输整个文件夹。</p>
    </td>
  </tr>
  <tr>
    <td colspan="2">
      <img src="docs/images/light.png" alt="浅色主题下的分屏终端与 SFTP 文件面板">
      <p><b>7. 深色 / 浅色主题与 10 种界面语言</b>：可在设置中随时切换外观主题与界面语言（<code>en</code>、<code>zh-CN</code>、<code>zh-TW</code>、<code>ja</code>、<code>ko</code>、<code>de</code>、<code>fr</code>、<code>es</code>、<code>ru</code>、<code>pt-BR</code>）。</p>
    </td>
  </tr>
</table>

## 安装方式

前往 [Releases 发布页](https://github.com/alexleft/rooster-term/releases) 下载对应平台的安装包（每个安装包均已完整内置全部 10 种语言）：

| 平台 | 安装包 | 说明 |
|---|---|---|
| Windows（`x64` / `arm64`） | `rooster-term-*-windows-<arch>-setup.exe` | 10 语言一体 NSIS 安装程序，含应用图标与开始菜单快捷方式 |
| Windows 便携版（`x64` / `arm64`） | `rooster-term-*-windows-<arch>-portable.zip` | 解压即用，配置保存在程序同级目录 |
| Debian / Ubuntu（`x64` / `arm64`） | `rooster-term-*-linux-<arch>.deb` | `sudo apt install ./rooster-term-*-linux-<arch>.deb` |
| Fedora / openSUSE（`x64` / `arm64`） | `rooster-term-*-linux-<arch>.rpm` | `sudo dnf install ./rooster-term-*-linux-<arch>.rpm` |
| 通用 Linux（`x64`） | `rooster-term.flatpak` | `flatpak install --user rooster-term.flatpak` |
| 通用 Linux（`x64`） | `rooster-term-*-linux-x64.AppImage` | 赋予可执行权限后直接运行 |
| 通用 Linux（`x64` / `arm64`） | `rooster-term-*-linux-<arch>.tar.gz` | 包含 `rooster-term` 与 `rooster-cli` 二进制 |
| macOS Apple Silicon（`arm64`） | `rooster-term-*-macos-arm64.dmg` | 将 *Rooster Term* 拖入 Applications |
| macOS Intel（`x64`） | `rooster-term-*-macos-x64.dmg` | 将 *Rooster Term* 拖入 Applications |

### macOS 首次运行安全提示处理（Gatekeeper）

由于当前 macOS `.dmg` 安装包仅使用临时（ad-hoc）签名，尚未通过付费 Apple Developer ID 签名与公证，从浏览器下载后系统会为应用附加 `com.apple.quarantine` 隔离属性，并在首次打开时提示*“Apple 无法验证‘Rooster Term’不包含恶意软件”*或*“无法验证开发者”*。将 `Rooster Term.app` 拖入 `/Applications` 后，只需按以下任一方法处理**一次**即可正常使用：

- **方法一：图形界面放行（推荐普通用户，兼容 macOS 14 / 15 Sequoia+）：**
  1. 在 **应用程序（`/Applications`）** 中双击 `Rooster Term`，弹出提示后点击 **完成（Done）**。
  2. 打开 **系统设置 → 隐私与安全性**，滑到底部的 **安全性** 区域。
  3. 找到 *“已阻止使用‘Rooster Term’”* 提示，点击 **仍要打开（Open Anyway）** 并通过密码或 Touch ID 确认。
- **方法二：终端命令移除隔离标记（推荐开发者）：**
  ```sh
  xattr -cr "/Applications/Rooster Term.app"
  ```
  清除隔离属性后，即可直接双击启动 **Rooster Term**。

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

### 构建 Windows 多语言安装包

```sh
cargo install --locked cargo-packager
cargo install --locked cargo-about --features cli
mkdir -p target/notices
cargo about generate -o target/notices/THIRD-PARTY-LICENSES.html packaging/about.hbs
cargo build --release -p rooster-term -p rooster-cli
cargo packager --release -p rooster-term --formats nsis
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
