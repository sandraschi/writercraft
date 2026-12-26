//! Help: the shared dialogs of craft-biz-ui, filled with this app's documents.

use craft_biz_ui::help::{self, AppInfo, Dialog, Doc, HelpState, HelpTab, ShortcutRow};
use craft_biz_ui::menu::{self, Menu};
use eframe::egui;
use std::path::PathBuf;

pub const HELP_MD: &str = include_str!("../../../HELP.md");

const DOCS: [(&str, &str); 8] = [
    ("HELP.md", HELP_MD),
    ("README.md", include_str!("../../../README.md")),
    ("CHANGELOG.md", include_str!("../../../CHANGELOG.md")),
    ("docs/gaps.md", include_str!("../../../docs/gaps.md")),
    ("docs/TOOLS.md", include_str!("../../../docs/TOOLS.md")),
    ("docs/PRD.md", include_str!("../../../docs/PRD.md")),
    (
        "docs/TIERED_PLAN.md",
        include_str!("../../../docs/TIERED_PLAN.md"),
    ),
    (
        "docs/DEVELOPMENT.md",
        include_str!("../../../docs/DEVELOPMENT.md"),
    ),
];

pub fn docs() -> Vec<Doc> {
    DOCS.iter()
        .map(|(path, text)| Doc::embedded(path, PathBuf::from(path), text))
        .collect()
}

pub fn info() -> AppInfo {
    // Versions as locked in Cargo.lock; the test below compares them.
    let lib = |name: &str, version: &str, license: &str| {
        (name.to_string(), version.to_string(), license.to_string())
    };
    AppInfo {
        name: "WriterCraft".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        description: "A desk for long texts: chapters, scene cards, revision and export.".into(),
        license: env!("CARGO_PKG_LICENSE").into(),
        repository: "https://github.com/sandraschi/writercraft".into(),
        commit: env!("WRITERCRAFT_GIT_SHA").into(),
        built: env!("WRITERCRAFT_BUILD_DATE").into(),
        safety: "WriterCraft's own code has no unsafe blocks; the compiler refuses them.".into(),
        third_party: LIBRARIES.iter().map(|(n, v, l)| lib(n, v, l)).collect(),
    }
}

const LIBRARIES: [(&str, &str, &str); 6] = [
    ("eframe", "0.37.0", "MIT OR Apache-2.0"),
    ("craft-biz-ui", "0.3.11", "MIT OR Apache-2.0"),
    ("craft-ai-core", "0.1.0", "MIT OR Apache-2.0"),
    ("rusqlite", "0.43.0", "MIT"),
    ("rfd", "0.17.2", "MIT"),
    ("clap", "4.6.7", "MIT OR Apache-2.0"),
];

/// The shortcut sheet, read off the menus so the two cannot disagree.
fn shortcuts(ctx: &egui::Context, menus: &[Menu]) -> Vec<ShortcutRow> {
    let mut rows = Vec::new();
    for m in menus {
        for item in menu::leaves(std::slice::from_ref(m)) {
            let keys = item
                .shortcut
                .map(|k| ctx.format_shortcut(&k))
                .or_else(|| item.shortcut_text.clone());
            if let Some(keys) = keys {
                rows.push((m.title.clone(), keys, item.label.clone()));
            }
        }
    }
    rows.push((
        "View".into(),
        "Ctrl+mouse wheel".into(),
        "Zoom the whole window".into(),
    ));
    rows
}

/// Handles the `help.*` actions that open a dialog. False for any other id.
pub fn open(state: &mut HelpState, id: &str) -> bool {
    match id {
        "help.shortcuts" => state.open(Dialog::Shortcuts),
        "help.licenses" => state.open(Dialog::Licenses),
        "help.about" => state.open(Dialog::About),
        "help.start" => state.open_tab(HelpTab::GetStarted),
        "help.usage" => state.open_tab(HelpTab::Usage),
        "help.tips" => state.open_tab(HelpTab::TipsTricks),
        "help.pitfalls" => state.open_tab(HelpTab::PitfallsSafety),
        "help.planned" => state.open_tab(HelpTab::PlannedExtensions),
        "help.docs" => state.open_tab(HelpTab::Docs),
        _ => return false,
    }
    true
}

pub fn show(
    ctx: &egui::Context,
    state: &mut HelpState,
    menus: &[Menu],
    dark: bool,
    zoom: f32,
) -> help::PrefsChange {
    if !state.is_open() {
        return help::PrefsChange::default();
    }
    help::show_center(
        ctx,
        state,
        &info(),
        &shortcuts(ctx, menus),
        &docs(),
        &[],
        Some(HELP_MD),
        false,
        dark,
        zoom,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_has_every_section_the_help_center_shows() {
        let missing = help::missing_sections(HELP_MD);
        assert!(missing.is_empty(), "HELP.md lacks {missing:?}");
    }

    #[test]
    fn the_license_list_matches_the_lock_file() {
        let lock = include_str!("../../../Cargo.lock").replace("\r\n", "\n");
        for (name, version, _) in LIBRARIES {
            let entry = format!("name = \"{name}\"\nversion = \"{version}\"");
            assert!(
                lock.contains(&entry),
                "{name} {version} is not what is locked"
            );
        }
    }
}
