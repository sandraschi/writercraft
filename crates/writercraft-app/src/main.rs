#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! WriterCraft, the window. The command line tool is `writercraft-cli`.

mod app;
mod help_center;
mod jobs;
mod menus;
mod settings;
mod shared;
mod style;
mod views;
mod welcome;

use clap::Parser;
use craft_biz_ui::skins::SkinId;
use eframe::egui;
use shared::View;
use std::path::PathBuf;
use std::process::ExitCode;
use writercraft_core::revision::revise;

#[derive(Parser)]
#[command(name = "writercraft", version, about = "A desk for long texts")]
struct Args {
    /// Project folder to open
    project: Option<PathBuf>,
    /// Check the program without opening a window, print JSON, and leave
    #[arg(long)]
    smoke: bool,
    /// Start in a view: desk, corkboard, screenplay, sources, books, calibre or essays
    #[arg(long, value_parser = view)]
    screen: Option<View>,
    /// Start in the light or the dark theme, without changing the saved choice
    #[arg(long, value_parser = ["light", "dark"])]
    theme: Option<String>,
}

fn view(id: &str) -> Result<View, String> {
    View::from_id(id).ok_or_else(|| {
        let names: Vec<&str> = View::ALL.iter().map(|v| v.id()).collect();
        format!("the views are {}", names.join(", "))
    })
}

/// Checks what a build can get wrong: help, essays, and the revision pass itself.
fn smoke() -> ExitCode {
    let missing = craft_biz_ui::help::missing_sections(help_center::HELP_MD);
    let essays = writercraft_core::delectation::all_essays().len();
    let findings = revise("She delved in. It was not a house; it was a verdict.")
        .findings
        .len();
    let ok = missing.is_empty() && essays == 5 && findings > 0;
    let report = serde_json::json!({
        "app": "writercraft",
        "version": env!("CARGO_PKG_VERSION"),
        "success": ok,
        "help_sections_missing": missing,
        "essays": essays,
        "views": View::ALL.iter().map(|v| v.id()).collect::<Vec<_>>(),
        "revision_findings_in_test_text": findings,
    });
    println!("{report}");
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// A page with ruled lines, for the title bar and the taskbar.
fn icon() -> egui::IconData {
    const N: usize = 64;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let page = (10..54).contains(&x) && (4..60).contains(&y);
            let line = (17..47).contains(&x) && (14..52).contains(&y) && (y - 14) % 10 < 3;
            rgba.extend_from_slice(match (page, line, y) {
                (true, true, 34..=36) => &[181, 71, 38, 255],
                (true, true, _) => &[92, 78, 62, 255],
                (true, false, _) => &[250, 243, 228, 255],
                _ => &[0, 0, 0, 0],
            });
        }
    }
    egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}

fn main() -> ExitCode {
    let args = Args::parse();
    if args.smoke {
        return smoke();
    }
    let start = app::Start {
        project: args.project,
        view: args.screen,
        skin: args.theme.map(|t| match t.as_str() {
            "dark" => SkinId::ArchivePaperNight,
            _ => SkinId::ArchivePaper,
        }),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 560.0])
            .with_icon(icon())
            .with_title("WriterCraft"),
        ..Default::default()
    };
    let run = eframe::run_native(
        "WriterCraft",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx, start)))),
    );
    match run {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("WriterCraft could not open its window: {e}");
            ExitCode::FAILURE
        }
    }
}
