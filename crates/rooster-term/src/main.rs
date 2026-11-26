//! rooster-term desktop application.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rooster_term::RoosterApp;

/// 64x64 RGBA window icon (generated from `packaging/icons`).
const ICON: &[u8] = include_bytes!("../assets/icon-64.rgba");

fn main() -> eframe::Result {
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("rooster-term {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Rooster Term")
            .with_app_id("ee.prica.rooster-term")
            .with_icon(egui::IconData {
                rgba: ICON.to_vec(),
                width: 64,
                height: 64,
            })
            .with_inner_size([960.0, 620.0])
            .with_min_inner_size([400.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "rooster-term",
        options,
        Box::new(|cc| {
            rooster_term::fonts::install(&cc.egui_ctx);
            Ok(Box::new(
                RoosterApp::new()
                    .with_context(cc.egui_ctx.clone())
                    .with_update_check(),
            ))
        }),
    )
}
