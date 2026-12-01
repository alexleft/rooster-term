//! Renders the terminal widget to `target/screenshots/` for visual review.
//! Needs a wgpu adapter (a software Vulkan driver is fine), so it is not
//! part of the default test run:
//!
//! ```text
//! cargo test -p rooster-term --test screenshot -- --ignored
//! ```

use std::path::PathBuf;

use egui_kittest::Harness;
use rooster_term::terminal_view::TerminalView;
use rooster_terminal::Terminal;

fn demo() -> String {
    let mut s = String::new();
    s.push_str("\x1b[1;32mmartin@server\x1b[0m:\x1b[1;34m~/project\x1b[0m$ ls --color\r\n");
    s.push_str("\x1b[1;34msrc\x1b[0m  \x1b[1;34mtests\x1b[0m  Cargo.toml  \x1b[1;32mbuild.sh\x1b[0m  \x1b[31marchive.tar.gz\x1b[0m\r\n");
    s.push_str("\x1b[1mbold\x1b[0m \x1b[3mitalic\x1b[0m \x1b[4munderline\x1b[0m \x1b[9mstrike\x1b[0m \x1b[7minverse\x1b[0m \x1b[2mdim\x1b[0m\r\n");
    for i in 0..16 {
        s.push_str(&format!("\x1b[48;5;{i}m  "));
    }
    s.push_str("\x1b[0m\r\n");
    for i in 0..48 {
        let v = i * 5;
        s.push_str(&format!("\x1b[48;2;{v};{};{}m ", 120 + i, 255 - v));
    }
    s.push_str("\x1b[0m\r\n");
    s.push_str("╔═══╗ ▁▂▃▄▅▆▇█ ░▒▓ ┏━━┓\r\n║ ║ ║ ▀▄▌▐       ┗━━┛\r\n╚═══╝\r\n");
    s.push_str("┌──────────┬────────┐\r\n│ Unicode  │ õäöü € │\r\n├──────────┼────────┤\r\n│ Wide     │ 日本語 │\r\n└──────────┴────────┘\r\n");
    s.push_str("\x1b[33mwarning:\x1b[0m selection, scrollback and \x1b[38;5;208m256 colors\x1b[0m work\r\n");
    s.push_str("\x1b[1;32mmartin@server\x1b[0m:\x1b[1;34m~/project\x1b[0m$ vim");
    s
}

#[test]
#[ignore = "renders with wgpu; run manually to inspect the output"]
fn render_terminal() {
    let mut terminal = Terminal::new(80, 24);
    terminal.advance(demo().as_bytes());
    let state = (terminal, TerminalView::default());
    let mut harness = Harness::builder().with_size([760.0, 330.0]).build_ui_state(
        |ui, (terminal, view): &mut (Terminal, TerminalView)| {
            view.show(ui, terminal);
        },
        state,
    );
    rooster_term::fonts::install(&harness.ctx);
    harness.run();
    // Re-feed after the widget sized the grid to the window.
    let (terminal, _) = harness.state_mut();
    terminal.advance(b"\x1b[2J\x1b[H");
    terminal.advance(demo().as_bytes());
    terminal.select_start(0, 7, false, rooster_terminal::SelectionKind::Simple);
    terminal.select_update(7, 7, true);
    harness.run();

    let image = harness.render().expect("render with wgpu");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("terminal.png");
    image.save(&path).unwrap();
    println!("saved {}", path.display());
}

#[test]
#[ignore = "renders with wgpu; run manually to inspect the output"]
fn render_box_drawing() {
    let text = "╔═══╦═╗ ┏━┳━┓ ┌─┬─┐\r\n║ A ║B║ ┃x┃y┃ │1│2│\r\n╠═══╬═╣ ┣━╋━┫ ├─┼─┤\r\n╚═══╩═╝ ┗━┻━┛ └─┴─┘\r\n▁▂▃▄▅▆▇█ ▏▎▍▌▋▊▉ ░▒▓ ▀▄";
    let mut view = TerminalView::default();
    view.font_size = 28.0;
    let state = (Terminal::new(40, 6), view);
    let mut harness = Harness::builder().with_size([520.0, 220.0]).build_ui_state(
        |ui, (terminal, view): &mut (Terminal, TerminalView)| {
            view.show(ui, terminal);
        },
        state,
    );
    harness.run();
    harness.state_mut().0.advance(text.as_bytes());
    harness.state_mut().0.advance(b"\x1b[?25l");
    harness.run();
    let image = harness.render().expect("render with wgpu");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
    std::fs::create_dir_all(&dir).unwrap();
    image.save(dir.join("boxes.png")).unwrap();
}

#[test]
#[ignore = "renders with wgpu; run manually to inspect the output"]
fn render_app() {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use rooster_core::{Config, MemoryStore, Profile};
    use rooster_term::RoosterApp;
    use rooster_testkit::{TEST_PASSWORD, TEST_USER, TestServer};

    let net = tokio::runtime::Runtime::new().unwrap();
    let server = net.block_on(TestServer::start());
    let dir = tempfile::tempdir().unwrap();
    let known_hosts = dir.path().join("known_hosts");
    rooster_protocols::ssh::known_hosts::learn(
        &known_hosts,
        "127.0.0.1",
        server.addr.port(),
        &server.host_key,
    )
    .unwrap();
    let p = |name: &str, folder: &str| Profile {
        name: name.into(),
        folder: folder.into(),
        host: format!("{}.example.com", name.to_lowercase().replace(' ', "-")),
        user: "deploy".into(),
        ..Profile::default()
    };
    let live = Profile {
        name: "Test server".into(),
        host: "127.0.0.1".into(),
        port: Some(server.addr.port()),
        user: TEST_USER.into(),
        use_agent: false,
        save_password: true,
        ..Profile::default()
    };
    let config = Config {
        profiles: vec![
            p("Web 1", "Work/Production"),
            p("Web 2", "Work/Production"),
            p("Database", "Work/Production"),
            p("Staging", "Work"),
            p("Raspberry Pi", "Home"),
            live.clone(),
        ],
        ..Config::default()
    };
    let app = RoosterApp::with_config(config, None, Arc::new(MemoryStore::default()))
        .with_known_hosts(known_hosts);
    app.secrets().set(&live.id, TEST_PASSWORD).unwrap();
    let mut harness = Harness::builder()
        .with_size([1000.0, 560.0])
        .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
    rooster_term::fonts::install(&harness.ctx);
    let ctx = harness.ctx.clone();
    harness.state_mut().connect_profile(&ctx, &live.id);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !harness
        .state()
        .tabs()
        .any(|t| t.terminal.screen_text().contains('$'))
    {
        assert!(Instant::now() < deadline);
        harness.step();
        std::thread::sleep(Duration::from_millis(10));
    }
    harness.event(egui::Event::Text("hello from rooster".into()));
    harness.key_press(egui::Key::Enter);
    for _ in 0..20 {
        harness.step();
        std::thread::sleep(Duration::from_millis(10));
    }
    harness.run();
    let image = harness.render().expect("render with wgpu");
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
    std::fs::create_dir_all(&out).unwrap();
    image.save(out.join("app.png")).unwrap();
}

/// The welcome screen and the main dialogs, one image each.
#[test]
#[ignore = "renders with wgpu; run manually to inspect the output"]
fn render_dialogs() {
    use std::sync::Arc;

    use egui_kittest::kittest::Queryable;
    use rooster_core::{Config, MemoryStore, Profile};
    use rooster_term::RoosterApp;

    let p = |name: &str, folder: &str| Profile {
        name: name.into(),
        folder: folder.into(),
        host: format!("{}.example.com", name.to_lowercase().replace(' ', "-")),
        user: "deploy".into(),
        ..Profile::default()
    };
    let config = Config {
        profiles: vec![
            p("Web 1", "Work/Production"),
            p("Database", "Work/Production"),
            p("Staging", "Work"),
            p("Raspberry Pi", "Home"),
        ],
        ..Config::default()
    };
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
    std::fs::create_dir_all(&out).unwrap();
    let shots: [(&str, &[&str]); 6] = [
        ("welcome", &[]),
        ("update-banner", &[]),
        ("welcome-light", &[]),
        ("profile-editor", &["Session", "New session…"]),
        ("settings", &["Edit", "Settings…"]),
        ("key-generator", &["Tools", "Key generator…"]),
    ];
    for (name, clicks) in shots {
        let mut config = config.clone();
        if name.ends_with("-light") {
            config.settings.theme = rooster_core::Theme::Light;
        }
        let mut app = RoosterApp::with_config(config, None, Arc::new(MemoryStore::default()));
        if name == "update-banner" {
            app.update_banner = Some(rooster_term::update::Release {
                version: "0.2.0".into(),
                url: "https://example.com".into(),
                download: "https://example.com".into(),
            });
        }
        let mut harness = Harness::builder()
            .with_size([1000.0, 640.0])
            .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
        rooster_term::fonts::install(&harness.ctx);
        harness.run();
        for label in clicks {
            harness.get_by_label(label).click();
            harness.run();
        }
        let image = harness.render().expect("render with wgpu");
        image.save(out.join(format!("{name}.png"))).unwrap();
    }
}

/// A tab whose login failed with a long error message.
#[test]
#[ignore = "renders with wgpu; run manually to inspect the output"]
fn render_failed_tab() {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use egui_kittest::kittest::Queryable;
    use rooster_core::{Config, MemoryStore};
    use rooster_term::RoosterApp;
    use rooster_testkit::{TEST_USER, TestServer};

    let net = tokio::runtime::Runtime::new().unwrap();
    let server = net.block_on(TestServer::start());
    let dir = tempfile::tempdir().unwrap();
    let known_hosts = dir.path().join("known_hosts");
    rooster_protocols::ssh::known_hosts::learn(
        &known_hosts,
        "127.0.0.1",
        server.addr.port(),
        &server.host_key,
    )
    .unwrap();
    let not_a_key = dir
        .path()
        .join("a-folder-with-a-rather-long-name")
        .join("another-long-folder-name-to-make-this-wrap")
        .join("private_key3.openssh");
    std::fs::create_dir_all(not_a_key.parent().unwrap()).unwrap();
    std::fs::write(&not_a_key, "not a key\n").unwrap();

    let mut app =
        RoosterApp::with_config(Config::default(), None, Arc::new(MemoryStore::default()))
            .with_known_hosts(known_hosts);
    app.quick.host = "127.0.0.1".into();
    app.quick.port = server.addr.port().to_string();
    app.quick.user = TEST_USER.into();
    app.quick.use_agent = false;
    app.quick.key_file = not_a_key.display().to_string();
    let mut harness = Harness::builder()
        .with_size([1000.0, 640.0])
        .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
    rooster_term::fonts::install(&harness.ctx);
    harness.run();
    harness.get_by_label("Connect").hover();
    harness.run();
    harness.get_by_label("Connect").click();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !harness.state().tabs().any(|t| t.has_ended()) {
        assert!(
            Instant::now() < deadline,
            "the login should fail: {:?}",
            (
                harness
                    .state()
                    .tabs()
                    .map(|t| t.status_text())
                    .collect::<Vec<_>>(),
                &harness.state().quick_error
            )
        );
        harness.step();
        std::thread::sleep(Duration::from_millis(10));
    }
    for _ in 0..5 {
        harness.step();
    }
    let image = harness.render().expect("render with wgpu");
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
    std::fs::create_dir_all(&out).unwrap();
    image.save(out.join("failed-tab.png")).unwrap();
}

/// The SFTP file panel with a few entries, two of them selected.
#[test]
#[ignore = "renders with wgpu; run manually to inspect the output"]
fn render_files_panel() {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use rooster_core::{Config, MemoryStore, Profile};
    use rooster_term::RoosterApp;
    use rooster_testkit::{TEST_PASSWORD, TEST_USER, TestServer};

    let net = tokio::runtime::Runtime::new().unwrap();
    let server = net.block_on(TestServer::start());
    let root = server.sftp_root().to_owned();
    std::fs::create_dir(root.join("logs")).unwrap();
    for name in ["backup.tar.gz", "notes.txt", "report.pdf"] {
        std::fs::write(root.join(name), name.repeat(100)).unwrap();
    }
    let dir = tempfile::tempdir().unwrap();
    let known_hosts = dir.path().join("known_hosts");
    rooster_protocols::ssh::known_hosts::learn(
        &known_hosts,
        "127.0.0.1",
        server.addr.port(),
        &server.host_key,
    )
    .unwrap();
    let live = Profile {
        name: "Test server".into(),
        host: "127.0.0.1".into(),
        port: Some(server.addr.port()),
        user: TEST_USER.into(),
        use_agent: false,
        save_password: true,
        ..Profile::default()
    };
    let config = Config {
        profiles: vec![live.clone()],
        ..Config::default()
    };
    let app = RoosterApp::with_config(config, None, Arc::new(MemoryStore::default()))
        .with_known_hosts(known_hosts);
    app.secrets().set(&live.id, TEST_PASSWORD).unwrap();
    let mut harness = Harness::builder()
        .with_size([1000.0, 560.0])
        .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
    rooster_term::fonts::install(&harness.ctx);
    let ctx = harness.ctx.clone();
    harness.state_mut().connect_profile(&ctx, &live.id);
    let deadline = Instant::now() + Duration::from_secs(10);
    let listed = |app: &RoosterApp| {
        app.tabs()
            .next()
            .and_then(|t| t.files.as_ref())
            .is_some_and(|f| f.entries.len() == 4)
    };
    while !listed(harness.state()) {
        assert!(Instant::now() < deadline);
        if harness
            .state()
            .tabs()
            .any(|t| t.files.is_none() && t.state == rooster_term::app::TabState::Connected)
        {
            harness
                .state_mut()
                .tabs_mut()
                .next()
                .unwrap()
                .toggle_files();
        }
        harness.step();
        std::thread::sleep(Duration::from_millis(10));
    }
    let files = harness
        .state_mut()
        .tabs_mut()
        .next()
        .unwrap()
        .files
        .as_mut()
        .unwrap();
    files.selected = files.entries[1..3].iter().map(|e| e.path.clone()).collect();
    for _ in 0..5 {
        harness.step();
    }
    let image = harness.render().expect("render with wgpu");
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
    std::fs::create_dir_all(&out).unwrap();
    image.save(out.join("files-panel.png")).unwrap();
}

/// Screenshots for the README, written to `target/screenshots/readme-*.png`:
/// two sessions one above the other, the file panel, the session editor,
/// search, the command palette, the key generator, and the light theme.
///
/// The sessions connect to real servers and run real commands, so all
/// terminal output and files are genuine. Start three containers from
/// `crates/rooster-testkit/docker/screenshot` with the hostnames `web-1`,
/// `db-primary` and `staging`, then set `ROOSTER_SCREENSHOT_SERVERS` to their
/// SSH ports (`web-1=2241,db-primary=2242,staging=2243`) and
/// `ROOSTER_SCREENSHOT_KNOWN_HOSTS` to a known_hosts file with their host keys
/// (relative to the workspace).
#[test]
#[ignore = "needs the screenshot servers (see the comment)"]
fn render_readme() {
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use egui_kittest::kittest::Queryable;
    use rooster_core::{Config, MemoryStore, Profile, Theme, Tunnel, TunnelKind};
    use rooster_term::RoosterApp;
    use rooster_term::app::TabState;

    /// Typed into each session before the screenshot.
    const WEB_COMMANDS: &[&str] = &[
        "curl -sI localhost | head -n 3",
        "ls -l",
        "tail -n 3 logs/access.log",
    ];
    const DB_COMMANDS: &[&str] = &["df -h /", "free -h", "uptime"];

    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ports: HashMap<String, u16> = std::env::var("ROOSTER_SCREENSHOT_SERVERS")
        .expect("ROOSTER_SCREENSHOT_SERVERS is not set (see the comment)")
        .split(',')
        .map(|server| {
            let (name, port) = server.split_once('=').unwrap();
            (name.to_owned(), port.parse().unwrap())
        })
        .collect();
    let known_hosts_file = workspace.join(std::env::var("ROOSTER_SCREENSHOT_KNOWN_HOSTS").unwrap());
    let key = workspace.join("crates/rooster-testkit/keys/id_ed25519");
    let server = |name: &str, folder: &str| Profile {
        name: name.into(),
        folder: folder.into(),
        host: "127.0.0.1".into(),
        port: Some(ports[name]),
        user: "deploy".into(),
        key_file: Some(key.clone()),
        use_agent: false,
        ..Profile::default()
    };
    let web1 = server("web-1", "Production");
    let db = server("db-primary", "Production");
    let staging = server("staging", "Staging");
    // Only listed (and web-2 shown in the session editor), never connected.
    let listed = |name: &str, folder: &str| Profile {
        name: name.into(),
        folder: folder.into(),
        host: format!("{}.example.com", name.to_lowercase().replace(' ', "-")),
        user: "deploy".into(),
        ..Profile::default()
    };
    let web2 = Profile {
        proxy_jump: Some("bastion.example.com".into()),
        tags: vec!["nginx".into(), "eu-west".into()],
        tunnels: vec![
            Tunnel {
                kind: TunnelKind::Local,
                listen: "5432".into(),
                target: "db.internal:5432".into(),
            },
            Tunnel {
                kind: TunnelKind::Dynamic,
                listen: "1080".into(),
                target: String::new(),
            },
        ],
        ..listed("web-2", "Production")
    };
    let out = workspace.join("target/screenshots");
    std::fs::create_dir_all(&out).unwrap();

    fn wait(harness: &mut Harness<'_, RoosterApp>, done: impl Fn(&RoosterApp) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !done(harness.state()) {
            assert!(
                Instant::now() < deadline,
                "timed out: {:?}",
                harness
                    .state()
                    .tabs()
                    .map(|t| (
                        t.name.clone(),
                        format!("{:?}", t.state),
                        t.terminal.screen_text(),
                        t.files.as_ref().map(|f| (f.entries.len(), f.error.clone()))
                    ))
                    .collect::<Vec<_>>()
            );
            harness.step();
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    /// Type `commands` into the session named `name`, each after the previous
    /// one has finished (its prompt is back).
    fn run(harness: &mut Harness<'_, RoosterApp>, name: &str, commands: &[&str]) {
        let prompt = format!("deploy@{name}:~$");
        let prompts = |app: &RoosterApp| {
            app.tabs()
                .find(|t| t.name == name)
                .map_or(0, |t| t.terminal.screen_text().matches(&prompt).count())
        };
        wait(harness, |app| prompts(app) >= 1);
        for command in commands {
            let before = prompts(harness.state());
            let tab = harness
                .state_mut()
                .tabs_mut()
                .find(|t| t.name == name)
                .unwrap();
            tab.send_input(format!("{command}\r").into_bytes());
            wait(harness, |app| prompts(app) > before);
        }
    }
    fn select_backup(tab: &mut rooster_term::tab::SessionTab) {
        let files = tab.files.as_mut().unwrap();
        let backup = files
            .entries
            .iter()
            .find(|e| e.name.starts_with("backup-"))
            .unwrap();
        files.selected = vec![backup.path.clone()];
    }
    fn open_files(harness: &mut Harness<'_, RoosterApp>) {
        let tab = harness
            .state_mut()
            .tabs_mut()
            .find(|t| t.name == "web-1")
            .unwrap();
        tab.toggle_files();
        wait(harness, |app| {
            app.tabs()
                .filter_map(|t| t.files.as_ref())
                .any(|f| f.entries.iter().any(|e| e.name == "deploy.sh"))
        });
        let tab = harness
            .state_mut()
            .tabs_mut()
            .find(|t| t.name == "web-1")
            .unwrap();
        select_backup(tab);
    }

    // A window connected to web-1, which has run its commands, with `setup`
    // run before rendering.
    let shot =
        |name: &str, theme: Theme, height: f32, setup: &dyn Fn(&mut Harness<'_, RoosterApp>)| {
            // Shots with the file panel need more room than the others.
            let width = if matches!(name, "split" | "light" | "files") {
                1600.0
            } else {
                1280.0
            };
            let dir = tempfile::tempdir().unwrap();
            let known_hosts = dir.path().join("known_hosts");
            std::fs::copy(&known_hosts_file, &known_hosts).unwrap();
            let mut config = Config {
                profiles: vec![
                    web1.clone(),
                    web2.clone(),
                    db.clone(),
                    staging.clone(),
                    listed("Raspberry Pi", "Home"),
                    listed("NAS", "Home"),
                ],
                ..Config::default()
            };
            config.settings.theme = theme;
            config.settings.download_dir = "/home/deploy/Downloads".into();
            let app = RoosterApp::with_config(config, None, Arc::new(MemoryStore::default()))
                .with_known_hosts(known_hosts);
            let mut harness = Harness::builder()
                .with_size([width, height])
                .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
            rooster_term::fonts::install(&harness.ctx);
            let ctx = harness.ctx.clone();
            harness.state_mut().connect_profile(&ctx, &web1.id);
            wait(&mut harness, |app| {
                app.tabs().any(|t| t.state == TabState::Connected)
            });
            run(&mut harness, "web-1", WEB_COMMANDS);
            setup(&mut harness);
            // Keep the mouse pointer out of the picture.
            harness.event(egui::Event::PointerGone);
            for _ in 0..8 {
                harness.step();
            }
            harness
                .render()
                .expect("render with wgpu")
                .save(out.join(format!("readme-{name}.png")))
                .unwrap();
        };
    // web-1 on top with its file panel; db-primary below, with staging as a
    // background tab beside it.
    let split = |harness: &mut Harness<'_, RoosterApp>| {
        let ctx = harness.ctx.clone();
        harness.state_mut().connect_profile(&ctx, &db.id);
        harness.state_mut().connect_profile(&ctx, &staging.id);
        wait(harness, |app| {
            app.tabs()
                .filter(|t| t.state == TabState::Connected)
                .count()
                == 3
        });
        let app = harness.state_mut();
        let tile_of = |app: &RoosterApp, name: &str| {
            app.tree
                .tiles
                .iter()
                .find_map(|(tile_id, tile)| {
                    matches!(tile, egui_tiles::Tile::Pane(tab) if tab.name == name)
                        .then_some(*tile_id)
                })
                .unwrap()
        };
        let [web_tile, db_tile, staging_tile] =
            ["web-1", "db-primary", "staging"].map(|name| tile_of(app, name));
        let top = app.tree.tiles.parent_of(web_tile).unwrap();
        let bottom = app.tree.tiles.insert_tab_tile(vec![]);
        let split = app.tree.tiles.insert_vertical_tile(vec![top, bottom]);
        app.tree.root = Some(split);
        app.tree.move_tile_to_container(db_tile, bottom, 0, false);
        app.tree
            .move_tile_to_container(staging_tile, bottom, 1, false);
        for (group, tile) in [(top, web_tile), (bottom, db_tile)] {
            if let Some(egui_tiles::Tile::Container(egui_tiles::Container::Tabs(tabs))) =
                app.tree.tiles.get_mut(group)
            {
                tabs.set_active(tile);
            }
        }
        // web-1 (top) gets a bit more room than db-primary (bottom).
        if let Some(egui_tiles::Tile::Container(egui_tiles::Container::Linear(linear))) =
            app.tree.tiles.get_mut(split)
        {
            linear.shares.set_share(top, 1.25);
            linear.shares.set_share(bottom, 1.0);
        }
        for _ in 0..5 {
            harness.step();
        }
        run(harness, "db-primary", DB_COMMANDS);
        open_files(harness);
    };

    shot("split", Theme::Dark, 860.0, &split);
    shot("light", Theme::Light, 860.0, &split);
    shot("files", Theme::Dark, 720.0, &open_files);
    shot("search", Theme::Dark, 720.0, &|harness| {
        let tab = harness.state_mut().tabs_mut().next().unwrap();
        tab.open_find();
        let find = tab.find.as_mut().unwrap();
        find.query = "HTTP/1.1".into();
        find.found = Some(
            tab.terminal
                .find("HTTP/1.1", rooster_terminal::SearchDirection::Up),
        );
    });
    shot("editor", Theme::Dark, 960.0, &|harness| {
        harness.get_by_label("web-2").hover();
        harness.step();
        harness.get_by_label("web-2").click_secondary();
        harness.step();
        harness.step();
        harness.get_by_label("Edit…").click();
        harness.step();
    });
    shot("palette", Theme::Dark, 720.0, &|harness| {
        harness.key_press_modifiers(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::P,
        );
        harness.step();
        harness.event(egui::Event::Text("split".into()));
        harness.step();
    });
    shot("keygen", Theme::Dark, 720.0, &|harness| {
        harness.get_by_label("Tools").click();
        for _ in 0..3 {
            harness.step();
        }
        harness.get_by_label("Key generator…").click();
        for _ in 0..3 {
            harness.step();
        }
        if let Some(rooster_term::app::Dialog::KeyGenerator(generator)) =
            &mut harness.state_mut().dialog
        {
            generator.comment = "deploy@laptop".into();
            generator.path = "~/.ssh/id_ed25519".into();
        }
    });
}

#[test]
#[ignore = "renders v0.7.2 README screenshots with wgpu"]
fn render_readme_v07() {
    use std::collections::VecDeque;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use egui_kittest::kittest::Queryable;
    use rooster_core::{
        Config, ConfigLocation, Language, MemoryStore, Profile, SyncBackendKind, Theme, Tunnel,
        TunnelKind,
    };
    use rooster_keys::{KeyType, generate, to_openssh_pem};
    use rooster_term::RoosterApp;
    use rooster_term::app::TabState;
    use rooster_term::tab::{SessionTab, TmuxRole};
    use rooster_term::vault_ui::{OnboardingState, OnboardingStep, VaultModal};
    use rooster_testkit::{TEST_PASSWORD, TEST_USER, TestServer};
    use rooster_tmux::{TmuxPaneId, TmuxSessionId, TmuxWindowId};
    use rooster_vault::Argon2Params;
    use zeroize::Zeroizing;

    let net = tokio::runtime::Runtime::new().unwrap();
    let server = net.block_on(TestServer::start());

    // Populate real SFTP files and directories inside the in-process server root.
    let sftp_root = server.sftp_root();
    std::fs::create_dir_all(sftp_root.join("releases")).unwrap();
    std::fs::create_dir_all(sftp_root.join("logs")).unwrap();
    std::fs::write(
        sftp_root.join("deploy.sh"),
        "#!/usr/bin/env bash\nset -euo pipefail\n",
    )
    .unwrap();
    std::fs::write(
        sftp_root.join("nginx.conf"),
        "server { listen 443 ssl http2; }\n",
    )
    .unwrap();
    std::fs::write(
        sftp_root.join("docker-compose.yml"),
        "services:\n  api:\n    image: ghcr.io/kapros/api:latest\n",
    )
    .unwrap();
    std::fs::write(sftp_root.join("backup-2026-12-01.tar.gz"), vec![0u8; 8_240]).unwrap();

    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = workspace.join("docs/images");
    std::fs::create_dir_all(&out).unwrap();

    let host_dir = tempfile::tempdir().unwrap();
    let known_hosts_template = host_dir.path().join("known_hosts");
    rooster_protocols::ssh::known_hosts::learn(
        &known_hosts_template,
        "127.0.0.1",
        server.addr.port(),
        &server.host_key,
    )
    .unwrap();

    let live_profile = |name: &str, folder: &str| Profile {
        name: name.into(),
        folder: folder.into(),
        host: "127.0.0.1".into(),
        port: Some(server.addr.port()),
        user: TEST_USER.into(),
        use_agent: false,
        save_password: true,
        ..Profile::default()
    };
    let listed_profile = |name: &str, folder: &str| Profile {
        name: name.into(),
        folder: folder.into(),
        host: format!("{}.kapros.internal", name.to_lowercase().replace(' ', "-")),
        user: "deploy".into(),
        ..Profile::default()
    };

    let web1 = live_profile("web-1", "Production");
    let db = live_profile("db-primary", "Production");
    let staging = live_profile("staging", "Staging");
    let prod_web_edit = Profile {
        host: "10.20.4.18".into(),
        port: Some(22),
        user: "deploy".into(),
        proxy_jump: Some("bastion.kapros.internal".into()),
        forward_agent: true,
        tmux_auto_attach: true,
        tmux_session_name: "ops".into(),
        tags: vec!["nginx".into(), "eu-west".into(), "tmux".into()],
        tunnels: vec![
            Tunnel {
                kind: TunnelKind::Local,
                listen: "5432".into(),
                target: "db.internal:5432".into(),
            },
            Tunnel {
                kind: TunnelKind::Dynamic,
                listen: "1080".into(),
                target: String::new(),
            },
        ],
        ..listed_profile("prod-web-01", "Production")
    };

    let make_profiles = || {
        vec![
            web1.clone(),
            prod_web_edit.clone(),
            db.clone(),
            staging.clone(),
            listed_profile("edge-gw", "Staging"),
            listed_profile("nas-backup", "Home"),
        ]
    };

    let wait_until = |harness: &mut Harness<'_, RoosterApp>, done: &dyn Fn(&RoosterApp) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !done(harness.state()) {
            assert!(Instant::now() < deadline, "timed out waiting for app state");
            harness.step();
            std::thread::sleep(Duration::from_millis(10));
        }
    };

    let build_app = |theme: Theme, with_unlocked_vault: bool| {
        let dir = tempfile::tempdir().unwrap();
        let known_hosts = dir.path().join("known_hosts");
        std::fs::copy(&known_hosts_template, &known_hosts).unwrap();

        let loc = ConfigLocation::for_root(dir.path().to_path_buf(), true);
        if with_unlocked_vault {
            let mut store = rooster_vault::VaultStore::open(loc.clone())
                .unwrap()
                .with_kdf_params(Argon2Params::fast_for_tests());
            store.initialize("Master-Vault-Pass-1!").unwrap();
        }

        let mut config = Config {
            profiles: make_profiles(),
            ..Config::default()
        };
        config.settings.theme = theme;
        config.settings.language = Language::En;
        config.settings.download_dir = "/home/deploy/Downloads".into();

        let app = RoosterApp::with_config(
            config,
            Some(loc.path.clone()),
            Arc::new(MemoryStore::default()),
        )
        .with_known_hosts(known_hosts)
        .with_vault(loc);

        (app, dir)
    };

    let unlock_vault = |harness: &mut Harness<'_, RoosterApp>| {
        for _ in 0..4 {
            harness.step();
        }
        harness.event(egui::Event::Text("Master-Vault-Pass-1!".into()));
        harness.key_press(egui::Key::Enter);
        for _ in 0..4 {
            harness.step();
        }
        assert!(harness.state().vault.as_ref().unwrap().unlocked);
        // Populate profiles & secrets after vault unlock so all sidebar entries and
        // live SSH connections are present in both Vault mode and screenshots.
        harness.state_mut().config.profiles = make_profiles();
        for p in [&web1, &db, &staging] {
            harness.state().secrets().set(&p.id, TEST_PASSWORD).unwrap();
        }
        for _ in 0..4 {
            harness.step();
        }
    };

    let connect_and_open_sftp = |harness: &mut Harness<'_, RoosterApp>, tab_name: &str| {
        let tab = harness
            .state_mut()
            .tabs_mut()
            .find(|t| t.name == tab_name)
            .unwrap();
        tab.toggle_files();
        wait_until(harness, &|app| {
            app.tabs()
                .filter_map(|t| t.files.as_ref())
                .any(|f| f.entries.iter().any(|e| e.name == "deploy.sh"))
        });
        let tab = harness
            .state_mut()
            .tabs_mut()
            .find(|t| t.name == tab_name)
            .unwrap();
        if let Some(files) = tab.files.as_mut()
            && let Some(item) = files.entries.iter().find(|e| e.name.starts_with("backup-"))
        {
            files.selected = vec![item.path.clone()];
        }
    };

    let feed_screen = |harness: &mut Harness<'_, RoosterApp>, tab_name: &str, text: &str| {
        if let Some(tab) = harness.state_mut().tabs_mut().find(|t| t.name == tab_name) {
            tab.terminal.advance(b"\x1b[2J\x1b[H");
            tab.terminal.advance(text.as_bytes());
        }
    };

    let save_shot = |harness: &mut Harness<'_, RoosterApp>, filename: &str| {
        harness.event(egui::Event::PointerGone);
        for _ in 0..8 {
            harness.step();
        }
        harness
            .render()
            .expect("render with wgpu")
            .save(out.join(filename))
            .unwrap();
        println!("saved {}", out.join(filename).display());
    };

    let web_output = concat!(
        "\x1b[1;32mdeploy@web-1\x1b[0m:\x1b[1;34m~/app\x1b[0m$ curl -sI https://localhost | head -n 4\r\n",
        "HTTP/2 200\r\n",
        "server: nginx/1.27.3\r\n",
        "content-type: text/html; charset=utf-8\r\n",
        "x-upstream: 127.0.0.1:8080 (healthy)\r\n\r\n",
        "\x1b[1;32mdeploy@web-1\x1b[0m:\x1b[1;34m~/app\x1b[0m$ systemctl status edge-gateway --no-pager | head -n 5\r\n",
        "\x1b[1;32m●\x1b[0m edge-gateway.service - Edge TLS Reverse Proxy\r\n",
        "   Active: \x1b[1;32mactive (running)\x1b[0m since Mon 2026-11-30 09:14:22 UTC; 16h ago\r\n",
        "   Memory: 42.8M (max: 512.0M)  CPU: 1.4%\r\n",
        "\x1b[1;32mdeploy@web-1\x1b[0m:\x1b[1;34m~/app\x1b[0m$ "
    );

    let db_output = concat!(
        "\x1b[1;32mdeploy@db-primary\x1b[0m:\x1b[1;34m~\x1b[0m$ df -h /var/lib/postgresql\r\n",
        "Filesystem      Size  Used Avail Use% Mounted on\r\n",
        "/dev/nvme0n1p1  500G  148G  352G  30% /var/lib/postgresql\r\n\r\n",
        "\x1b[1;32mdeploy@db-primary\x1b[0m:\x1b[1;34m~\x1b[0m$ pg_isready -h 127.0.0.1 -p 5432\r\n",
        "127.0.0.1:5432 - \x1b[1;32maccepting connections\x1b[0m\r\n",
        "\x1b[1;32mdeploy@db-primary\x1b[0m:\x1b[1;34m~\x1b[0m$ "
    );

    // 1 & 2. Hero Split Workspace (Dark + Light) with SFTP open.
    for (filename, theme) in [("split.png", Theme::Dark), ("light.png", Theme::Light)] {
        let (app, _dir) = build_app(theme, true);
        let mut harness = Harness::builder()
            .with_size([1440.0, 860.0])
            .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
        rooster_term::fonts::install(&harness.ctx);
        unlock_vault(&mut harness);
        let ctx = harness.ctx.clone();
        harness.state_mut().connect_profile(&ctx, &web1.id);
        harness.state_mut().connect_profile(&ctx, &db.id);
        harness.state_mut().connect_profile(&ctx, &staging.id);
        wait_until(&mut harness, &|app| {
            app.tabs()
                .filter(|t| t.state == TabState::Connected)
                .count()
                == 3
        });
        {
            let app = harness.state_mut();
            let tile_of = |app: &RoosterApp, name: &str| {
                app.tree
                    .tiles
                    .iter()
                    .find_map(|(tile_id, tile)| {
                        matches!(tile, egui_tiles::Tile::Pane(tab) if tab.name == name)
                            .then_some(*tile_id)
                    })
                    .unwrap()
            };
            let [web_tile, db_tile, staging_tile] =
                ["web-1", "db-primary", "staging"].map(|name| tile_of(app, name));
            let top = app.tree.tiles.parent_of(web_tile).unwrap();
            let bottom = app.tree.tiles.insert_tab_tile(vec![]);
            let split_id = app.tree.tiles.insert_vertical_tile(vec![top, bottom]);
            app.tree.root = Some(split_id);
            app.tree.move_tile_to_container(db_tile, bottom, 0, false);
            app.tree
                .move_tile_to_container(staging_tile, bottom, 1, false);
            for (group, tile) in [(top, web_tile), (bottom, db_tile)] {
                if let Some(egui_tiles::Tile::Container(egui_tiles::Container::Tabs(tabs))) =
                    app.tree.tiles.get_mut(group)
                {
                    tabs.set_active(tile);
                }
            }
            if let Some(egui_tiles::Tile::Container(egui_tiles::Container::Linear(linear))) =
                app.tree.tiles.get_mut(split_id)
            {
                linear.shares.set_share(top, 1.25);
                linear.shares.set_share(bottom, 1.0);
            }
        }
        for _ in 0..6 {
            harness.step();
        }
        connect_and_open_sftp(&mut harness, "web-1");
        feed_screen(&mut harness, "web-1", web_output);
        feed_screen(&mut harness, "db-primary", db_output);
        save_shot(&mut harness, filename);
    }

    // 3. Dedicated SFTP panel screenshot.
    {
        let (app, _dir) = build_app(Theme::Dark, true);
        let mut harness = Harness::builder()
            .with_size([1440.0, 760.0])
            .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
        rooster_term::fonts::install(&harness.ctx);
        unlock_vault(&mut harness);
        let ctx = harness.ctx.clone();
        harness.state_mut().connect_profile(&ctx, &web1.id);
        wait_until(&mut harness, &|app| {
            app.tabs().any(|t| t.state == TabState::Connected)
        });
        for _ in 0..4 {
            harness.step();
        }
        connect_and_open_sftp(&mut harness, "web-1");
        feed_screen(&mut harness, "web-1", web_output);
        save_shot(&mut harness, "sftp.png");
    }

    // 4. First-run Vault Onboarding (24-word BIP-39 Recovery Mnemonic).
    {
        let mnemonic_dir = tempfile::tempdir().unwrap();
        let mnemonic_loc = ConfigLocation::for_root(mnemonic_dir.path().to_path_buf(), true);
        let mut temp_store = rooster_vault::VaultStore::open(mnemonic_loc)
            .unwrap()
            .with_kdf_params(Argon2Params::fast_for_tests());
        let init = temp_store.initialize("Master-Vault-Pass-1!").unwrap();

        let (app, _dir) = build_app(Theme::Dark, false);
        let mut harness = Harness::builder()
            .with_size([1280.0, 780.0])
            .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
        rooster_term::fonts::install(&harness.ctx);
        for _ in 0..4 {
            harness.step();
        }
        let mut ob = OnboardingState::new(false);
        ob.step = OnboardingStep::ShowMnemonic {
            mnemonic: init.mnemonic,
            revealed: true,
            copied_at: None,
        };
        harness.state_mut().vault.as_mut().unwrap().modal = Some(VaultModal::Onboarding(ob));
        save_shot(&mut harness, "vault-onboarding.png");
    }

    // 5. Vault Multi-Backend Sync Settings.
    {
        let (app, _dir) = build_app(Theme::Dark, true);
        let mut harness = Harness::builder()
            .with_size([1280.0, 780.0])
            .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
        rooster_term::fonts::install(&harness.ctx);
        unlock_vault(&mut harness);
        let vault = harness.state_mut().vault.as_mut().unwrap();
        vault.open_sync_settings();
        if let Some(VaultModal::SyncSettings(ref mut s)) = vault.modal {
            s.form.backend = SyncBackendKind::GitHub;
            s.form.endpoint = "alexleft/rooster-vault-sync".into();
            s.form.branch = "main".into();
            s.form.prefix = "workstation/".into();
            s.form.github_pat = Zeroizing::new("ghp_kapros_demo_vault_sync_token".into());
            s.form.auto_sync_interval_secs = 300;
            s.form.auto_lock_timeout_secs = 1800;
            s.test_result = Some(Ok(
                "Connected to alexleft/rooster-vault-sync (branch: main, manifest rev #14)".into(),
            ));
        }
        save_shot(&mut harness, "vault-sync.png");
    }

    // 6. Vault Managed SSH Keys (2 real keys imported & generated).
    {
        let (app, dir) = build_app(Theme::Dark, true);
        let disk_key = generate(KeyType::Ed25519, "alex@kapros-workstation").unwrap();
        let disk_pem = to_openssh_pem(&disk_key, None).unwrap();
        let disk_key_path = dir.path().join("prod_cluster_ed25519");
        std::fs::write(&disk_key_path, disk_pem.as_str()).unwrap();

        let mut harness = Harness::builder()
            .with_size([1280.0, 860.0])
            .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
        rooster_term::fonts::install(&harness.ctx);
        unlock_vault(&mut harness);

        harness.get_by_label("Vault").click();
        for _ in 0..4 {
            harness.step();
        }
        harness.get_by_label_contains("Managed SSH Keys…").click();
        for _ in 0..4 {
            harness.step();
        }
        harness.state_mut().picker.fake_answer = Some(disk_key_path);
        harness.get_all_by_label("Browse…").last().unwrap().click();
        for _ in 0..4 {
            harness.step();
        }
        harness
            .get_by_label("Import & Deduplicate into Vault")
            .click();
        for _ in 0..4 {
            harness.step();
        }
        harness.get_by_label("+ Generate").click();
        for _ in 0..4 {
            harness.step();
        }
        if let Some(VaultModal::KeysManager(ref mut km)) =
            harness.state_mut().vault.as_mut().unwrap().modal
        {
            km.gen_label = "bastion-ops-ed25519".into();
            *km.gen_passphrase = "vault-key-pass".into();
            *km.gen_confirm_passphrase = "vault-key-pass".into();
            km.gen_require_prompt = true;
        }
        for _ in 0..4 {
            harness.step();
        }
        harness.get_by_label("✨ Generate & Save to Vault").click();
        for _ in 0..4 {
            harness.step();
        }
        save_shot(&mut harness, "vault-keys.png");
    }

    // 7. Session Editor (Jump host, tags, tunnels, and tmux -CC auto-attach).
    {
        let (app, _dir) = build_app(Theme::Dark, true);
        let mut harness = Harness::builder()
            .with_size([1280.0, 860.0])
            .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
        rooster_term::fonts::install(&harness.ctx);
        unlock_vault(&mut harness);
        harness.get_by_label("prod-web-01").hover();
        harness.step();
        harness.get_by_label("prod-web-01").click_secondary();
        for _ in 0..3 {
            harness.step();
        }
        harness.get_by_label("Edit…").click();
        save_shot(&mut harness, "session-editor.png");
    }

    // 8. Native tmux -CC Integration (Gateway + 3 synchronized native GUI panes).
    {
        let (app, _dir) = build_app(Theme::Dark, true);
        let mut harness = Harness::builder()
            .with_size([1440.0, 820.0])
            .build_ui_state(|ui, app: &mut RoosterApp| app.show(ui), app);
        rooster_term::fonts::install(&harness.ctx);
        unlock_vault(&mut harness);
        let ctx = harness.ctx.clone();
        harness.state_mut().connect_profile(&ctx, &web1.id);
        wait_until(&mut harness, &|app| {
            app.tabs().any(|t| t.state == TabState::Connected)
        });

        let (gateway_id, sender, request, settings) = {
            let gw = harness.state_mut().tabs_mut().next().unwrap();
            gw.name = "[tmux:ops] gateway".into();
            gw.tmux_role = TmuxRole::Gateway {
                session_id: Some(TmuxSessionId(0)),
                session_name: "ops".into(),
                protocol_log: VecDeque::from([
                    "%begin 1733075200 1 0".into(),
                    "%window-add @0".into(),
                    "%layout-change @0 c1a2,140x42,0,0{...}".into(),
                    "%end 1733075200 1 0".into(),
                ]),
                show_log: false,
                custom_command: String::new(),
            };
            (
                gw.id,
                gw.session_sender().unwrap(),
                gw.request.clone(),
                harness.state().config.settings.clone(),
            )
        };

        let pane0 = SessionTab::open_tmux_pane(
            net.handle(),
            &ctx,
            gateway_id,
            sender.clone(),
            TmuxSessionId(0),
            "ops",
            TmuxWindowId(0),
            "deploy".into(),
            TmuxPaneId(0),
            120,
            24,
            "deploy — rolling release".into(),
            "/srv/rooster".into(),
            request.clone(),
            Some(web1.id.clone()),
            &settings,
        );
        let pane1 = SessionTab::open_tmux_pane(
            net.handle(),
            &ctx,
            gateway_id,
            sender.clone(),
            TmuxSessionId(0),
            "ops",
            TmuxWindowId(0),
            "logs".into(),
            TmuxPaneId(1),
            60,
            20,
            "logs — nginx access".into(),
            "/var/log/nginx".into(),
            request.clone(),
            Some(web1.id.clone()),
            &settings,
        );
        let pane2 = SessionTab::open_tmux_pane(
            net.handle(),
            &ctx,
            gateway_id,
            sender,
            TmuxSessionId(0),
            "ops",
            TmuxWindowId(0),
            "metrics".into(),
            TmuxPaneId(2),
            60,
            20,
            "metrics — cluster".into(),
            "/srv/rooster".into(),
            request,
            Some(web1.id.clone()),
            &settings,
        );

        {
            let app = harness.state_mut();
            let gw_tile = app
                .tree
                .tiles
                .iter()
                .find_map(|(id, tile)| {
                    matches!(tile, egui_tiles::Tile::Pane(t) if t.id == gateway_id).then_some(*id)
                })
                .unwrap();
            let p0_tile = app.tree.tiles.insert_pane(pane0);
            let p1_tile = app.tree.tiles.insert_pane(pane1);
            let p2_tile = app.tree.tiles.insert_pane(pane2);

            let top_tabs = app.tree.tiles.insert_tab_tile(vec![gw_tile, p0_tile]);
            if let Some(egui_tiles::Tile::Container(egui_tiles::Container::Tabs(tabs))) =
                app.tree.tiles.get_mut(top_tabs)
            {
                tabs.set_active(p0_tile);
            }
            let left_bottom = app.tree.tiles.insert_tab_tile(vec![p1_tile]);
            let right_bottom = app.tree.tiles.insert_tab_tile(vec![p2_tile]);
            let bottom_row = app
                .tree
                .tiles
                .insert_horizontal_tile(vec![left_bottom, right_bottom]);
            let root_split = app
                .tree
                .tiles
                .insert_vertical_tile(vec![top_tabs, bottom_row]);
            if let Some(egui_tiles::Tile::Container(egui_tiles::Container::Linear(linear))) =
                app.tree.tiles.get_mut(root_split)
            {
                linear.shares.set_share(top_tabs, 1.1);
                linear.shares.set_share(bottom_row, 1.0);
            }
            app.tree.root = Some(root_split);
        }

        // Step once so each pane sizes its grid before feeding ANSI content.
        for _ in 0..6 {
            harness.step();
        }
        feed_screen(
            &mut harness,
            "[tmux:ops] deploy (%0)",
            concat!(
                "\x1b[1;33m[tmux -CC attached: session 'ops' ($0) · scrollback 1000 lines]\x1b[0m\r\n",
                "\x1b[1;32mdeploy@prod-web-01\x1b[0m:\x1b[1;34m/srv/rooster\x1b[0m$ ./deploy.sh --canary 20%\r\n",
                "  [1/3] Pulling image ghcr.io/kapros/edge-proxy:v0.7.2 ... \x1b[1;32mdone\x1b[0m\r\n",
                "  [2/3] Draining eu-west-1a nodes (0 dropped requests) ... \x1b[1;32mok\x1b[0m\r\n",
                "  [3/3] Health check https://prod-web-01/healthz -> \x1b[1;32m200 OK\x1b[0m\r\n",
                "\x1b[1;32mdeploy@prod-web-01\x1b[0m:\x1b[1;34m/srv/rooster\x1b[0m$ "
            ),
        );
        feed_screen(
            &mut harness,
            "[tmux:ops] logs (%1)",
            concat!(
                "\x1b[1;32mdeploy@prod-web-01\x1b[0m:\x1b[1;34m/var/log/nginx\x1b[0m$ tail -f access.log\r\n",
                "10.20.4.12 - \"GET /api/v1/vault/manifest HTTP/2\" \x1b[32m200\x1b[0m 4ms\r\n",
                "10.20.4.19 - \"PUT /api/v1/vault/blob HTTP/2\"     \x1b[32m200\x1b[0m 11ms\r\n",
                "10.20.4.08 - \"GET /healthz HTTP/2\"               \x1b[32m200\x1b[0m 1ms\r\n"
            ),
        );
        feed_screen(
            &mut harness,
            "[tmux:ops] metrics (%2)",
            concat!(
                "\x1b[1;32mdeploy@prod-web-01\x1b[0m:\x1b[1;34m/srv/rooster\x1b[0m$ free -h && uptime\r\n",
                "               total    used    free  shared  buff/cache\r\n",
                "Mem:            16Gi   3.1Gi    12Gi   128Mi       3.5Gi\r\n",
                " 01:55:12 up 48 days, 12:14,  load avg: 0.18, 0.22, 0.19\r\n",
                "\x1b[1;36m[tmux: Synchronize panes · Ctrl+Shift+W detaches cleanly]\x1b[0m\r\n"
            ),
        );
        save_shot(&mut harness, "tmux-cc.png");
    }
}
