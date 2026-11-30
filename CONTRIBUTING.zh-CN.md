> **语言：** [English](CONTRIBUTING.md) | 简体中文

# 参与贡献 Rooster Term

欢迎提交问题反馈、功能建议与 Pull Request！如涉及较大架构调整，建议先发起 Issue 讨论方案。

## 构建与运行

需要 Rust 1.95 或更高版本。

```sh
cargo run -p rooster-term              # 桌面应用（可执行文件：rooster-term）
cargo run -p rooster-cli -- user@host # 命令行客户端
```

## 运行测试

```sh
cargo nextest run --workspace     # 或：cargo test --workspace
```

SSH 相关测试默认运行在进程内测试服务器（`rooster-testkit`）上，无需额外环境；GUI 测试使用 `egui_kittest` 驱动真实应用界面。针对真实 OpenSSH 服务的测试需要使用 Docker 夹具：

```sh
docker build -t rooster-openssh -f crates/rooster-testkit/docker/openssh/Dockerfile crates/rooster-testkit/docker
docker run -d --rm -p 2222:22 --name rooster-openssh rooster-openssh
cargo nextest run --workspace --run-ignored only
```

截图测试会将渲染结果输出到 `target/screenshots/`（需要 wgpu 适配器，软件 Vulkan 驱动即可）：

```sh
cargo test -p rooster-term --test screenshot -- --ignored
```

## 提交 PR 前检查

CI 会在 Linux 与 Windows 上执行以下检查，建议本地先行运行：

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
cargo deny check
```

- 每次代码改动都应补充或更新对应测试（协议层对比测试服务器，UI 层补充 GUI 测试）。
- 禁止编写 `unsafe` 代码（全工作区设置 `unsafe_code = "forbid"`）。
- 新增依赖须满足 `deny.toml` 允许的开源协议（如 MIT、Apache-2.0、BSD 等）。
- 任何文档变更须遵守 [agent.zh-CN.md](agent.zh-CN.md)，同时维护英文与简体中文版本。

## 仓库结构

| Crate | 用途 |
|---|---|
| `rooster-core` | 会话/配置模型、TOML 配置、`ssh_config` 与 PuTTY 会话导入 |
| `rooster-protocols` | `Transport` 抽象：SSH、Telnet、原始 TCP 与串口 |
| `rooster-terminal` | 终端仿真（`alacritty_terminal`）、输入编码与搜索 |
| `rooster-tmux` | Sans-I/O `tmux -CC` 控制模式解析器与状态机 |
| `rooster-keys` | 密钥生成、`.ppk` 导入导出、内置 SSH Agent |
| `rooster-sftp` | 基于 SSH 的 SFTP 文件浏览与进度传输 |
| `rooster-vault` | SM4-GCM + `Argon2id` + BIP-39 端到端加密保险库 |
| `rooster-sync` | GitHub、S3 与 WebDAV 三方增量同步引擎与异步 Actor |
| `rooster-term` | 桌面应用（`egui`） |
| `rooster-cli` | 命令行客户端，亦用于集成测试与发布冒烟测试 |
| `rooster-testkit` | 共享测试夹具：SSH、Telnet 与 Agent 测试服务器 |

架构设计、技术选型与规划请参阅 [docs/ROADMAP.zh-CN.md](docs/ROADMAP.zh-CN.md)，双语文档规范与工程约定请参阅 [agent.zh-CN.md](agent.zh-CN.md)。

## 许可协议

提交贡献即表示您同意您的代码采用 [Rooster Term 源码可用非商用许可协议 1.0](LICENSE)（[中文参考译文](LICENSE.zh-CN.md)，版权方：Zhuhai Kapros Trading Co.,Ltd.）授权。
