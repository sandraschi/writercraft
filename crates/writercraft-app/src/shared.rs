//! What every view can reach: the open project, the settings, the model, the status line.

use crate::jobs::Jobs;
use crate::settings::Settings;
use craft_biz_ui::markdown::MarkdownCache;
use craft_biz_ui::skins::SkinPalette;
use eframe::egui::{self, RichText};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use writercraft_core::desk::Project;
use writercraft_core::WriterEngine;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Desk,
    Board,
    Script,
    Scholar,
    Books,
    Calibre,
    Essays,
}

impl View {
    pub const ALL: [View; 7] = [
        Self::Desk,
        Self::Board,
        Self::Script,
        Self::Scholar,
        Self::Books,
        Self::Calibre,
        Self::Essays,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Desk => "Writing desk",
            Self::Board => "Corkboard",
            Self::Script => "Screenplay",
            Self::Scholar => "Sources",
            Self::Books => "Books",
            Self::Calibre => "Calibre",
            Self::Essays => "Essays",
        }
    }
    /// Name for `--screen` and for menu ids.
    pub fn id(self) -> &'static str {
        match self {
            Self::Desk => "desk",
            Self::Board => "corkboard",
            Self::Script => "screenplay",
            Self::Scholar => "sources",
            Self::Books => "books",
            Self::Calibre => "calibre",
            Self::Essays => "essays",
        }
    }
    pub fn from_id(id: &str) -> Option<View> {
        Self::ALL.into_iter().find(|v| v.id() == id)
    }
}

pub struct Shared {
    pub engine: WriterEngine,
    pub p: SkinPalette,
    pub settings: Settings,
    pub jobs: Jobs,
    pub project: Option<Project>,
    pub md: MarkdownCache,
    /// The status line: text, and whether it is a warning.
    pub status: (String, bool),
    /// Set by a view that wants another one shown.
    pub go: Option<View>,
    /// Set by a view that wants a folder opened on the desk.
    pub open: Option<PathBuf>,
    /// Set by a view that wants a chapter shown at a byte offset.
    pub find: Option<(String, usize)>,
    /// BibTeX entry on its way from Calibre to the Sources view.
    pub bibtex: Option<String>,
}

impl Shared {
    pub fn say(&mut self, text: impl Into<String>) {
        self.status = (text.into(), false);
    }
    pub fn warn(&mut self, text: impl Into<String>) {
        self.status = (text.into(), true);
    }
    /// The scene cards on the board: those of the open project, else the samples.
    pub fn scenes(&self) -> &[writercraft_narrative::SceneCard] {
        match &self.project {
            Some(p) => &p.meta.scenes,
            None => &self.engine.active_scenes,
        }
    }
    pub fn scenes_mut(&mut self) -> &mut Vec<writercraft_narrative::SceneCard> {
        match &mut self.project {
            Some(p) => &mut p.meta.scenes,
            None => &mut self.engine.active_scenes,
        }
    }
    pub fn save_scenes(&mut self) {
        if let Some(Err(e)) = self.project.as_ref().map(Project::save_meta) {
            self.warn(e.to_string());
        }
    }
}

/// Something read on a second thread, so a slow disk never freezes the window.
#[derive(Default)]
pub enum Load<T> {
    #[default]
    Idle,
    Running(Receiver<T>),
    Ready(T),
}

impl<T: Send + 'static> Load<T> {
    pub fn start(&mut self, ctx: &egui::Context, work: impl FnOnce() -> T + Send + 'static) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
        *self = Load::Running(rx);
    }
    pub fn is_idle(&self) -> bool {
        matches!(self, Load::Idle)
    }
    pub fn get(&mut self) -> Option<&T> {
        if let Load::Running(rx) = self {
            if let Ok(value) = rx.try_recv() {
                *self = Load::Ready(value);
            }
        }
        match self {
            Load::Ready(value) => Some(value),
            _ => None,
        }
    }
}

/// A number with its name under it.
pub fn metric(ui: &mut egui::Ui, p: &SkinPalette, value: impl Into<String>, name: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.label(
            RichText::new(value)
                .size(19.0)
                .family(craft_biz_ui::theme::semibold())
                .color(p.text_primary),
        );
        ui.label(RichText::new(name).size(12.0).color(p.text_secondary));
    });
    ui.add_space(10.0);
}

/// 12345 as "12,345".
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// "1 word", "2 words".
pub fn plural(n: usize, one: &str) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{} {one}{s}", thousands(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_well() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_234_567), "1,234,567");
        assert_eq!(plural(1, "word"), "1 word");
        assert_eq!(plural(1200, "word"), "1,200 words");
    }

    #[test]
    fn every_view_can_be_named_on_the_command_line() {
        for v in View::ALL {
            assert_eq!(View::from_id(v.id()), Some(v));
        }
    }
}
