//! Sources: the bibliography, and the claims in the book that still need one.

use super::desk::Desk;
use crate::shared::{plural, Shared, View};
use crate::style;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, FontId, ScrollArea, TextEdit};
use std::path::PathBuf;
use writercraft_core::scholar::{BibEntry, ConstructionClaim};

const SAMPLE: &str = "@book{strunk1918,\n  title = {The Elements of Style},\n  author = {William \
Strunk Jr.},\n  year = {1918},\n  publisher = {Privately printed}\n}\n";

pub struct Scholar {
    bib: String,
    path: Option<PathBuf>,
    changed: bool,
    entries: Option<Vec<BibEntry>>,
    claims: Vec<ConstructionClaim>,
    /// Set when the view is entered, so the claims are read afresh.
    pub stale: bool,
}

impl Default for Scholar {
    fn default() -> Self {
        Self {
            bib: SAMPLE.into(),
            path: None,
            changed: false,
            entries: None,
            claims: Vec::new(),
            stale: true,
        }
    }
}

impl Scholar {
    pub fn unsaved(&self) -> bool {
        self.changed
    }

    fn open(&mut self, sh: &mut Shared) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("BibTeX", &["bib"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.bib = text;
                self.path = Some(path);
                self.changed = false;
                self.entries = None;
            }
            Err(e) => sh.warn(format!("{}: {e}", path.display())),
        }
    }

    pub fn save(&mut self, sh: &mut Shared) {
        let path = self.path.clone().or_else(|| {
            rfd::FileDialog::new()
                .set_file_name("references.bib")
                .add_filter("BibTeX", &["bib"])
                .save_file()
        });
        let Some(path) = path else { return };
        match std::fs::write(&path, &self.bib) {
            Ok(()) => {
                sh.say(format!("Saved {}", path.display()));
                self.path = Some(path);
                self.changed = false;
            }
            Err(e) => sh.warn(format!("{}: {e}", path.display())),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared, desk: &Desk) {
        let p = sh.p;
        if let Some(entry) = sh.bibtex.take() {
            if self.path.is_none() && !self.changed {
                self.bib.clear();
            }
            self.bib.push_str(&entry);
            self.changed = true;
            self.entries = None;
        }
        if std::mem::take(&mut self.stale) {
            self.claims = desk
                .whole_book(sh)
                .iter()
                .flat_map(|(name, text)| sh.engine.audit_claims(name, text))
                .collect();
        }
        if self.entries.is_none() {
            self.entries = Some(sh.engine.parse_bibtex(&self.bib));
        }
        egui::Panel::right("claims")
            .default_size(420.0)
            .size_range(300.0..=700.0)
            .show(ui, |ui| self.claims_ui(ui, sh, desk));
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let open = ui.add_enabled(!self.changed, egui::Button::new("Open .bib..."));
                if open
                    .on_disabled_hover_text("Save the entries you have first")
                    .clicked()
                {
                    self.open(sh);
                }
                if ui.button("Save").clicked() {
                    self.save(sh);
                }
                match &self.path {
                    Some(path) => ui.label(style::dim(&p, path.display().to_string())),
                    None if self.changed => ui.label(style::dim(&p, "Not saved yet")),
                    None => ui.colored_label(p.accent_warn, "Sample entry"),
                };
            });
            ui.add_space(8.0);
            let entries = self.entries.as_deref().unwrap_or_default();
            ui.label(style::heading(&p, plural(entries.len(), "source")));
            let half = ui.available_height() * 0.5;
            ScrollArea::vertical()
                .id_salt("entries")
                .max_height(half)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for e in entries {
                        skin_card(ui, &p, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(style::heading(&p, &e.title).size(16.0));
                            let mut line = e.author.clone();
                            for part in [&e.journal_or_publisher, &e.year].into_iter().flatten() {
                                line.push_str(", ");
                                line.push_str(part);
                            }
                            ui.label(line);
                            ui.label(style::dim(&p, format!("@{}, {}", e.cite_key, e.entry_type)));
                        });
                        ui.add_space(4.0);
                    }
                });
            ui.add_space(8.0);
            ui.label(style::dim(&p, "BibTeX"));
            ScrollArea::vertical()
                .id_salt("bib")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let edit = ui
                        .add(
                            TextEdit::multiline(&mut self.bib)
                                .font(FontId::monospace(14.0))
                                .desired_rows(10)
                                .desired_width(f32::INFINITY),
                        )
                        .accessible_name("BibTeX");
                    if edit.changed() {
                        self.changed = true;
                        self.entries = None;
                    }
                });
        });
    }

    fn claims_ui(&self, ui: &mut egui::Ui, sh: &mut Shared, desk: &Desk) {
        let p = sh.p;
        ui.add_space(8.0);
        ui.label(style::heading(&p, "Open claims"));
        ui.label(style::dim(
            &p,
            "Write [construction: what to check] where a fact still needs a source. Every such \
             note in the book is listed here.",
        ));
        ui.separator();
        if sh.project.is_none() {
            ui.label(style::dim(&p, "Open a project to see its open claims."));
            return;
        }
        if self.claims.is_empty() {
            ui.colored_label(p.accent_ok, "No claim is waiting for a source.");
        }
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for c in &self.claims {
                    let chapter = desk
                        .counts
                        .get(&c.file_name)
                        .map_or(c.file_name.as_str(), |(title, _)| title);
                    let row = ui.link(&c.claim_text);
                    ui.label(style::dim(&p, format!("{chapter}, line {}", c.line_number)));
                    ui.add_space(6.0);
                    if row.clicked() {
                        sh.find = Some((c.file_name.clone(), c.line_number));
                        sh.go = Some(View::Desk);
                    }
                }
            });
    }
}
