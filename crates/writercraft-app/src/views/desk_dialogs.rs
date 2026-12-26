//! The questions the desk asks: new project, new chapter, unsaved text, changed files.

use super::desk::{After, Desk};
use crate::shared::{Shared, View};
use crate::style;
use eframe::egui::{self, Key, Modifiers, TextEdit};
use std::path::PathBuf;
use writercraft_core::desk::{data_dir, Project};

#[derive(Default)]
pub enum Dialog {
    #[default]
    None,
    NewProject {
        title: String,
        author: String,
        parent: Option<PathBuf>,
    },
    NewChapter(String),
    Unsaved(After),
    Conflict(String),
}

impl Desk {
    /// Windows that ask something. Drawn whatever view is shown.
    pub fn dialogs(&mut self, ctx: &egui::Context, sh: &mut Shared) {
        if matches!(self.dialog, Dialog::None) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.dialog = Dialog::None;
            return;
        }
        let mut dialog = std::mem::take(&mut self.dialog);
        let title = match &dialog {
            Dialog::None => return,
            Dialog::NewProject { .. } => "New project",
            Dialog::NewChapter(_) => "Add a chapter",
            Dialog::Unsaved(_) => "Unsaved text",
            Dialog::Conflict(_) => "The file has changed",
        };
        let mut keep = true;
        egui::Modal::new(egui::Id::unique("desk_dialog")).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(style::heading(&sh.p, title));
            ui.add_space(8.0);
            keep = self.dialog_body(ui, sh, &mut dialog);
        });
        // A button may have opened the next dialog; that one stays.
        if keep && matches!(self.dialog, Dialog::None) {
            self.dialog = dialog;
        }
    }

    /// Returns whether the dialog stays open.
    fn dialog_body(&mut self, ui: &mut egui::Ui, sh: &mut Shared, dialog: &mut Dialog) -> bool {
        let mut keep = true;
        match dialog {
            Dialog::None => keep = false,
            Dialog::NewProject {
                title,
                author,
                parent,
            } => {
                egui::Grid::new("new_project")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Title");
                        ui.add(TextEdit::singleline(title).desired_width(320.0))
                            .accessible_name("Title");
                        ui.end_row();
                        ui.label("Author");
                        ui.add(TextEdit::singleline(author).desired_width(320.0))
                            .accessible_name("Author");
                        ui.end_row();
                        ui.label("Folder");
                        ui.horizontal(|ui| {
                            if ui.button("Choose...").clicked() {
                                *parent = rfd::FileDialog::new()
                                    .set_title("Where the project folder goes")
                                    .pick_folder()
                                    .or(parent.take());
                            }
                            match parent {
                                Some(dir) => ui.label(dir.display().to_string()),
                                None => ui.label(style::dim(&sh.p, "not chosen yet")),
                            };
                        });
                        ui.end_row();
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let ready = !title.trim().is_empty() && parent.is_some();
                    if ui.add_enabled(ready, egui::Button::new("Create")).clicked() {
                        if let Some(dir) = parent {
                            match Project::create(dir, title, author, &data_dir()) {
                                Ok(p) => {
                                    keep = false;
                                    sh.go = Some(View::Desk);
                                    self.open(sh, &p.dir);
                                }
                                Err(e) => sh.warn(e.to_string()),
                            }
                        }
                    }
                    keep &= !ui.button("Cancel").clicked();
                });
            }
            Dialog::NewChapter(title) => {
                ui.label("Title");
                let field = ui
                    .add(TextEdit::singleline(title).desired_width(f32::INFINITY))
                    .accessible_name("Title");
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if !enter {
                    field.request_focus();
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let ready = !title.trim().is_empty();
                    let add = ui.add_enabled(ready, egui::Button::new("Add")).clicked();
                    if ready && (add || enter) {
                        self.add_chapter(sh, title.trim(), "");
                        keep = false;
                    }
                    keep &= !ui.button("Cancel").clicked();
                });
            }
            Dialog::Unsaved(after) => {
                let names: Vec<&str> = self
                    .buffers
                    .values()
                    .filter(|b| b.is_dirty())
                    .map(|b| b.name.as_str())
                    .collect();
                ui.label(format!("Not saved yet: {}.", names.join(", ")));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Save and go on").clicked() {
                        keep = false;
                        if self.save_all(sh) {
                            self.run(sh, after.clone());
                        }
                    }
                    if ui.button("Discard the changes").clicked() {
                        keep = false;
                        if let Some(p) = &sh.project {
                            for name in self.buffers.keys() {
                                p.drop_stash(name);
                            }
                        }
                        self.buffers.clear();
                        self.run(sh, after.clone());
                    }
                    keep &= !ui.button("Cancel").clicked();
                });
            }
            Dialog::Conflict(name) => {
                ui.label(format!(
                    "Another program changed {name} after you opened it here. Your text was not \
                     written over it."
                ));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Save mine as a new chapter").clicked() {
                        keep = false;
                        self.split_conflict(sh, name);
                    }
                    keep &= !ui.button("Decide later").clicked();
                });
            }
        }
        keep
    }

    /// Keeps both texts: this one goes to a new file, the changed file is read again.
    fn split_conflict(&mut self, sh: &mut Shared, name: &str) {
        let (Some(project), Some(buffer)) = (&mut sh.project, self.buffers.get(name)) else {
            return;
        };
        match project.save_copy(buffer) {
            Ok(copy) => {
                project.drop_stash(name);
                self.buffers.remove(name);
                self.edited = None;
                let words = self.report.words;
                self.counts
                    .insert(copy.clone(), (format!("{} (mine)", self.title()), words));
                self.show_chapter(sh, name);
                self.show_chapter(sh, &copy);
                sh.say(format!(
                    "Your text is in {copy}; {name} is as the other program left it"
                ));
            }
            Err(e) => sh.warn(e.to_string()),
        }
    }
}

const SAMPLE: &str = include_str!("../../assets/sample-chapter.md");

/// The sample project in the data folder; made on first use.
pub fn sample(sh: &mut Shared) -> Option<PathBuf> {
    let parent = data_dir().join("samples");
    let title = "Sample The Lighthouse Ledger";
    let dir = parent.join(writercraft_core::desk::slug(title));
    if dir.is_dir() {
        return Some(dir);
    }
    let made = Project::create(&parent, title, "", &data_dir()).and_then(|mut p| {
        p.meta.title = "The Lighthouse Ledger (sample)".into();
        p.meta.target_words = 2000;
        p.meta.scenes = sh.engine.active_scenes.clone();
        p.save_meta()?;
        let name = p.chapters.first().cloned().unwrap_or_default();
        let mut buffer = p.read(&name)?;
        buffer.text = SAMPLE.replace("\r\n", "\n");
        p.save(&mut buffer)?;
        Ok(p.dir)
    });
    match made {
        Ok(dir) => Some(dir),
        Err(e) => {
            sh.warn(e.to_string());
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use writercraft_core::revision::{revise, FindingKind};

    #[test]
    fn the_sample_shows_every_kind_of_finding_it_promises() {
        let r = revise(SAMPLE);
        for kind in [
            FindingKind::StockPhrase,
            FindingKind::Contrast,
            FindingKind::Triad,
            FindingKind::Hedge,
            FindingKind::FilterWord,
            FindingKind::AdverbTag,
        ] {
            assert!(r.count(kind) > 0, "no {kind:?} in the sample");
        }
    }
}
