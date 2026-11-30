> **Language:** English | [简体中文](README.zh-CN.md)

<p align="center">
  <img src="docs/rooster-term-vi-kit/svg/rooster-term-horizontal-lockup.svg" alt="Rooster Term" width="560">
</p>

# Rooster Term

A fast, memory-safe SSH, `tmux`, telnet, raw TCP, and serial terminal for Windows, Linux, and macOS, written in Rust. Features tabs and split panes, a searchable session manager, an SFTP file panel, port forwarding, built-in key tools and SSH agent, native `tmux -CC` control mode, and an SM4-GCM encrypted multi-backend sync vault.

![Rooster Term with two sessions, one above the other, an SFTP panel and the session manager](docs/images/split.png)

## Features

- **Sessions & Terminal:** Tabs, horizontal/vertical split panes, and a searchable session manager with folders and tags. Duplicate tabs, reconnect automatically when a connection drops, broadcast input across tabs, and drive every action from the command palette. True color, Unicode, interactive scrollbar, scrollback search, per-tab zoom, configurable right-click modes (*Context menu*, *Smart copy/paste*, *Classic PuTTY*), multi-line paste preview, and optional `Ctrl+V` direct paste.
- **Native `tmux` Control Mode (`tmux -CC`):** Attach directly to remote `tmux` sessions with native GUI tabs and split panes, synchronized pane input, clean detach/reattach, and scrollback capture.
- **End-to-End Encrypted Vault & Multi-Backend Sync:** Built-in **SM4-GCM** encrypted vault (`vault.json`) protected by an `Argon2id` master password and a 24-word English BIP-39 recovery mnemonic, with managed SSH private key storage (SHA-256 deduplication) and DEK-derived local secrets (`local_secrets.enc`). Sync encrypted profiles, keys, passwords, scripts, and known hosts asynchronously via **GitHub**, **S3-compatible object storage**, or **WebDAV** using three-way logical-revision merging (see [docs/vault_sync_spec.md](docs/vault_sync_spec.md)).
- **Logins & Key Tools:** OpenSSH agent, Pageant on Windows, or the built-in SSH agent; OpenSSH and `.ppk` (v2/v3) keys; passwords in the system keyring or encrypted vault; keyboard-interactive login with one-time codes; interactive `~/.ssh/known_hosts` verification; built-in key generator and `.ppk` ⇄ OpenSSH converter; plus one-click import from `~/.ssh/config` and PuTTY sessions.
- **Forwarding & SFTP:** Local, remote, and dynamic (SOCKS) port forwarding with saved tunnels, jump hosts (`ProxyJump`), and agent and X11 forwarding. Integrated SFTP panel with directory browsing, drag-and-drop uploads, and recursive folder transfers.
- **Scripts & Recording:** Automate logins and command sequences with [Rhai](https://rhai.rs) scripts triggered manually or on connect (see [docs/scripting.md](docs/scripting.md)). Log session output to text files or record asciinema `.cast` replays.
- **Multi-Protocol & Localization:** SSH, telnet, raw TCP, and serial port connections; Light and Dark themes; portable mode; opt-in per-session legacy SSH algorithm support; and 10 UI languages (`en`, `zh-CN`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`, `ru`, `pt-BR`) with automatic system-locale detection.

## Screenshots

<table>
  <tr>
    <td width="50%">
      <img src="docs/images/files.png" alt="The SFTP file panel next to a terminal">
      <p><b>SFTP file panel</b>: browse the server, download or upload files and folders.</p>
    </td>
    <td width="50%">
      <img src="docs/images/editor.png" alt="The session editor with a jump host and two tunnels">
      <p><b>Saved sessions</b>: jump hosts, tags and tunnels that start with the session.</p>
    </td>
  </tr>
  <tr>
    <td>
      <img src="docs/images/search.png" alt="Searching the terminal output">
      <p><b>Search</b> through everything a session printed (Ctrl+Shift+F).</p>
    </td>
    <td>
      <img src="docs/images/palette.png" alt="The command palette filtered to split commands">
      <p><b>Command palette</b>: every action a few keystrokes away (Ctrl+Shift+P).</p>
    </td>
  </tr>
  <tr>
    <td>
      <img src="docs/images/keygen.png" alt="The key generator">
      <p><b>Key tools</b>: generate keys, convert <code>.ppk</code> keys, run a built-in agent.</p>
    </td>
    <td>
      <img src="docs/images/light.png" alt="Rooster Term in the light theme">
      <p><b>Light theme</b>, or dark, in Settings.</p>
    </td>
  </tr>
</table>

## Installing

Download pre-built binaries or installers from the [releases page](https://github.com/alexleft/rooster-term/releases):

| Platform | Package | Notes |
|---|---|---|
| Windows | `rooster-term-*-x64.msi` | Windows installer with embedded icon and Start menu entry |
| Windows (portable) | `rooster-term-*-windows-x64-portable.zip` | Unzip and run; settings stay in the folder |
| Debian / Ubuntu | `rooster-term-*-amd64.deb` | `sudo apt install ./rooster-term-*-amd64.deb` |
| Fedora / openSUSE | `rooster-term-*.x86_64.rpm` | `sudo dnf install ./rooster-term-*.x86_64.rpm` |
| Any Linux | `rooster-term.flatpak` | `flatpak install --user rooster-term.flatpak` |
| Any Linux | `rooster-term-*-x86_64.AppImage` | Make executable and run |
| Any Linux | `rooster-term-*-linux-x86_64.tar.gz` | Plain `rooster-term` + `rooster-cli` binaries |
| macOS, Apple Silicon (experimental) | `rooster-term-*-macos-arm64.dmg` | Drag *Rooster Term* to Applications |
| macOS, Intel (experimental) | `rooster-term-*-macos-x64.dmg` | Drag *Rooster Term* to Applications |

**macOS builds are not notarized by Apple.** On first launch, open **System Settings → Privacy & Security** and choose **Open Anyway**.

## Using it

Start **Rooster Term**, then use Quick Connect or add a saved session with **➕**. Double-click a saved session to connect, or right-click a session, tab, or terminal pane for additional actions.

| Shortcut | Action |
|---|---|
| `Ctrl+,` / `⌘,` | Open Settings |
| `Ctrl+N` / `⌘N` | New saved session |
| `Ctrl+Shift+T` | Quick connect |
| `Ctrl+Shift+P` | Command palette |
| `Ctrl+Shift+F` | Find in terminal output |
| `Ctrl+Shift+W` | Close active tab |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Zoom in, out, reset (`Ctrl + mouse wheel` also works) |
| `Ctrl+Shift+C` / `Ctrl+Shift+V` | Copy / paste (optionally `Ctrl+V` in Settings; `⌘C` / `⌘V` on macOS) |

### X11 forwarding

Enable **Forward X11** in a session to display remote X11 applications locally. Linux desktops work out of the box; on Windows, run an X server such as VcXsrv or X410 first; on macOS, use XQuartz. Only a randomized authentication cookie is ever forwarded to the remote server.

### Command line (`rooster-cli`)

```sh
rooster-cli user@host                              # interactive shell
rooster-cli user@host ls                           # run a command
rooster-cli -J bastion -L 5432:db:5432 -N user@host   # jump host + port forward
```

`rooster-cli` checks the SSH agent, `~/.ssh/id_ed25519`, `id_ecdsa`, and `id_rsa` (or keys specified with `-i`), and prompts interactively for passwords or one-time codes. Run `rooster-cli --help` for all options.

## Configuration & Vault

Settings and saved sessions are stored in `config.toml` inside the platform config directory:

- **Linux:** `~/.config/rooster-term/`
- **Windows:** `%APPDATA%\rooster-term\`
- **macOS:** `~/Library/Application Support/rooster-term/`

To run in **portable mode** (for example, from a USB drive), place an empty file named `portable` next to `rooster-term.exe`; configuration is then stored in `rooster-term.toml` beside the executable.

Passwords are stored in the OS keyring by default, or inside the SM4-GCM encrypted vault (`vault.json` + `local_secrets.enc`) when the vault is initialized.

## Workspace Architecture

| Crate | Purpose |
|---|---|
| `rooster-term` | Desktop GUI application (`egui` / `eframe` + `wgpu`), i18n, vault UI, and Windows resource embedding |
| `rooster-cli` | Command-line SSH client (`rooster-cli`) |
| `rooster-core` | Profiles, TOML config, portable mode, PuTTY / `~/.ssh/config` importers |
| `rooster-protocols` | `Transport` abstraction, async SSH (`russh`), agent/X11/port forwarding, telnet, raw TCP, serial |
| `rooster-terminal` | `alacritty_terminal` grid integration, input encoding, selection, scrollback search |
| `rooster-tmux` | Sans-I/O `tmux -CC` control-mode parser and window/pane state machine |
| `rooster-keys` | Key generation, PuTTY `.ppk` (v2/v3) import/export, built-in SSH agent server |
| `rooster-sftp` | Async SFTP client and recursive transfer helpers |
| `rooster-vault` | SM4-GCM + `Argon2id` + BIP-39 encrypted vault storage |
| `rooster-sync` | GitHub, S3, and WebDAV incremental sync engine and background actor |
| `rooster-testkit` | In-process SSH/SFTP/telnet/agent test servers and key fixtures |

## Building from source

Requires **Rust 1.95 or newer** (Edition 2024). On Windows, building `rooster-term` with an embedded icon uses `rc.exe` from the Windows 10 SDK automatically via [crates/rooster-term/build.rs](crates/rooster-term/build.rs).

```sh
cargo build --workspace                 # debug build
cargo build --workspace --release       # release build
cargo run -p rooster-term               # launch desktop app
cargo run -p rooster-cli -- user@host   # run CLI client
```

### Building the Windows MSI installer

```sh
cargo install --locked cargo-packager
cargo install --locked cargo-about --features cli
mkdir -p target/notices
cargo about generate -o target/notices/THIRD-PARTY-LICENSES.html packaging/about.hbs
cargo build --release -p rooster-term -p rooster-cli
cargo packager --release -p rooster-term --formats wix
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for testing details and [docs/ROADMAP.md](docs/ROADMAP.md) for architectural notes.

## Versioning

Starting with **`v0.7.0`**, Rooster Term follows strict `major.minor.patch` ([Semantic Versioning](https://semver.org/)). See [CHANGELOG.md](CHANGELOG.md) for release history.

## Privacy & Security

Rooster Term collects no analytics and has no telemetry. It connects only to the hosts you open sessions or vault sync to, and—when *Check for updates at startup* is enabled—queries GitHub's Releases API (`https://api.github.com/repos/alexleft/rooster-term/releases/latest`) once per launch.

Please report security vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## Acknowledgments & License

Rooster Term is developed based on [rooste-ssh](https://github.com/rooste-ssh/rooste-ssh). The original MIT copyright notice (`Copyright (c) 2026 Martin Vooremäe`) and license text are preserved in [NOTICE](NOTICE).

Copyright (c) 2026 Zhuhai Kapros Trading Co.,Ltd.

Rooster Term is licensed under the **[Rooster Term Source-Available Non-Commercial License 1.0](LICENSE)** ([简体中文参考译文](LICENSE.zh-CN.md)):
- **Free for non-commercial use** by individuals, teachers and students of public educational institutions (for teaching, learning, and academic research), and registered non-profit/charitable organizations.
- **Source code study & personal builds:** Individuals may study, modify, and build from the source code **strictly for their own personal non-commercial use only**; redistribution, republication, or sale of original or modified versions is prohibited without prior written authorization.
- **Commercial & institutional use:** Any commercial use by individuals, and any use by enterprises, government agencies, or other non-exempt organizations requires prior written authorization from Zhuhai Kapros Trading Co.,Ltd. (`alex@kapros.cn`).
