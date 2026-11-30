> **Language:** English | [简体中文](CONTRIBUTING.zh-CN.md)

# Contributing to Rooster Term

Thanks for helping! Bug reports, ideas and pull requests are all welcome. For bigger changes,
please open an issue first so we can agree on the approach.

## Building and running

Requires Rust 1.95 or newer.

```sh
cargo run -p rooster-term              # desktop app (binary: rooster-term)
cargo run -p rooster-cli -- user@host # command-line client
```

## Tests

```sh
cargo nextest run --workspace     # or: cargo test --workspace
```

The SSH tests run against an in-process test server (`rooster-testkit`), so they need no setup.
The GUI tests drive the real app with `egui_kittest`. Tests against a real OpenSSH server need the
Docker fixture:

```sh
docker build -t rooster-openssh -f crates/rooster-testkit/docker/openssh/Dockerfile crates/rooster-testkit/docker
docker run -d --rm -p 2222:22 --name rooster-openssh rooster-openssh
cargo nextest run --workspace --run-ignored only
```

The screenshot tests render the app to `target/screenshots/` for a visual check (they need a
wgpu adapter; a software Vulkan driver is enough):

```sh
cargo test -p rooster-term --test screenshot -- --ignored
```

## Before opening a pull request

CI runs these on Linux and Windows; running them locally first saves a round trip:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
cargo deny check
```

- Add or update tests with every change: protocol code against the test server, UI changes with a
  GUI test.
- Unsafe code is not allowed (`unsafe_code = "forbid"` for the whole workspace).
- New dependencies must have a license that `deny.toml` allows (MIT, Apache-2.0, BSD and the like).
- Keep commits focused and describe the why in the message.

## Repository layout

| Crate | Purpose |
|---|---|
| `rooster-core` | Session/profile model, config, `ssh_config` and session import |
| `rooster-protocols` | `Transport` trait: SSH, telnet, raw TCP and serial |
| `rooster-terminal` | Terminal emulation (`alacritty_terminal`), input encoding, search |
| `rooster-tmux` | Sans-I/O `tmux -CC` control-mode parser and state machine |
| `rooster-keys` | Key generation, `.ppk` import and export, the built-in agent |
| `rooster-sftp` | SFTP over an SSH connection: listing, transfers with progress |
| `rooster-vault` | SM4-GCM + `Argon2id` + BIP-39 end-to-end encrypted vault |
| `rooster-sync` | GitHub, S3, and WebDAV incremental sync engine and actor |
| `rooster-term` | Desktop application (egui) |
| `rooster-cli` | Command-line client, also used in tests and release smoke tests |
| `rooster-testkit` | Shared test fixtures: SSH, telnet and agent test servers |

[docs/ROADMAP.md](docs/ROADMAP.md) describes the architecture, decisions and plans.
For bilingual documentation rules and engineering conventions, see [agent.md](agent.md).

## License

By contributing, you agree that your contributions are licensed under the [Rooster Term Source-Available Non-Commercial License 1.0](LICENSE) (Copyright (c) 2026 Zhuhai Kapros Trading Co.,Ltd.).
