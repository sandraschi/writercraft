//! Screenplays in Fountain: scenes, speaking parts, and whether the voices differ.

use crate::shared::{metric, plural, Shared};
use crate::style;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, FontId, ScrollArea, TextEdit};
use std::path::PathBuf;
use writercraft_core::fountain::ScreenplayAnalysis;
use writercraft_core::idiolect::IdiolectAuditReport;

const SAMPLE: &str = "Title: Sample Scene\n\nINT. LAMP ROOM - NIGHT\n\nMARTA climbs the last \
steps. TOMAS stands at the glass and does not turn round.\n\nMARTA\nYou're early.\n\nTOMAS\nThe \
relief boat didn't come. I walked.\n\nMARTA\nFrom the harbour? In this?\n\nTOMAS\n(quietly)\nThere \
is no harbour, Marta. Not since four o'clock.\n\nEXT. NORTH BEACH - NIGHT\n\nA rowing boat, dry \
inside, tied to nothing.\n";

pub struct Script {
    text: String,
    path: Option<PathBuf>,
    changed: bool,
    pov: String,
    report: Option<(ScreenplayAnalysis, IdiolectAuditReport)>,
}

impl Default for Script {
    fn default() -> Self {
        Self {
            text: SAMPLE.into(),
            path: None,
            changed: false,
            pov: String::new(),
            report: None,
        }
    }
}

impl Script {
    pub fn unsaved(&self) -> bool {
        self.changed
    }

    fn open(&mut self, sh: &mut Shared) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Screenplay", &["fountain", "txt"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                self.text = text;
                self.path = Some(path);
                self.changed = false;
                self.report = None;
            }
            Err(e) => sh.warn(format!("{}: {e}", path.display())),
        }
    }

    pub fn save(&mut self, sh: &mut Shared, ask: bool) {
        let path = match (&self.path, ask) {
            (Some(p), false) => Some(p.clone()),
            _ => rfd::FileDialog::new()
                .set_file_name("screenplay.fountain")
                .add_filter("Screenplay", &["fountain"])
                .save_file(),
        };
        let Some(path) = path else { return };
        match std::fs::write(&path, &self.text) {
            Ok(()) => {
                sh.say(format!("Saved {}", path.display()));
                self.path = Some(path);
                self.changed = false;
            }
            Err(e) => sh.warn(format!("{}: {e}", path.display())),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        egui::Panel::top("script_bar").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                // Text typed here would be lost by opening another file, so that asks to save.
                let open = ui.add_enabled(!self.changed, egui::Button::new("Open..."));
                if open
                    .on_disabled_hover_text("Save the text you have first")
                    .clicked()
                {
                    self.open(sh);
                }
                if ui.button("Save").clicked() {
                    self.save(sh, false);
                }
                if ui.button("Save as...").clicked() {
                    self.save(sh, true);
                }
                match &self.path {
                    Some(path) => ui.label(style::dim(&p, path.display().to_string())),
                    None if self.changed => ui.label(style::dim(&p, "Not saved yet")),
                    None => ui.colored_label(p.accent_warn, "Sample scene"),
                };
            });
            ui.add_space(6.0);
        });
        if self.report.is_none() {
            self.report = Some((
                sh.engine.parse_fountain(&self.text),
                sh.engine.audit_script_voices(&self.text, &self.pov),
            ));
        }
        egui::Panel::right("script_report")
            .default_size(400.0)
            .size_range(300.0..=640.0)
            .show(ui, |ui| self.side(ui, sh));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.card_fill))
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(24.0);
                            let edit = ui
                                .add(
                                    TextEdit::multiline(&mut self.text)
                                        .font(FontId::monospace(16.0))
                                        .frame(egui::Frame::NONE)
                                        .desired_width(600.0_f32.min(ui.available_width() - 40.0))
                                        .desired_rows(30),
                                )
                                .accessible_name("Screenplay");
                            if edit.changed() {
                                self.changed = true;
                                self.report = None;
                            }
                        });
                    });
            });
    }

    fn side(&mut self, ui: &mut egui::Ui, sh: &Shared) {
        let p = sh.p;
        let Some((script, voices)) = &self.report else {
            return;
        };
        let mut pov_changed = false;
        ui.add_space(8.0);
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    metric(ui, &p, script.total_scenes.to_string(), "scenes");
                    metric(
                        ui,
                        &p,
                        script.characters.len().to_string(),
                        "speaking parts",
                    );
                    metric(
                        ui,
                        &p,
                        format!("{:.1}", script.estimated_pages),
                        "pages, about",
                    );
                });
                ui.add_space(8.0);
                for s in &script.scenes {
                    ui.label(format!("{}. {}", s.scene_number, s.heading));
                }
                ui.add_space(12.0);
                ui.label(style::heading(&p, "Voices"));
                ui.label(style::dim(
                    &p,
                    "Two people who score alike on every line may sound alike. Below a few \
                     hundred words each, the numbers mean little.",
                ));
                for v in &voices.character_profiles {
                    skin_card(ui, &p, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(style::heading(&p, &v.character).size(16.0));
                        ui.label(format!(
                            "{} in {}, {:.1} per turn",
                            plural(v.total_words, "word"),
                            plural(v.speaking_turns, "turn"),
                            v.mean_turn_length_words
                        ));
                        ui.label(style::dim(
                            &p,
                            format!(
                                "{:.0}% of the words are different ones, {:.0}% are contractions, \
                                 {:.1} words per sentence",
                                v.type_token_ratio * 100.0,
                                v.contraction_ratio * 100.0,
                                v.mean_sentence_length
                            ),
                        ));
                        if !v.distinctive_terms.is_empty() {
                            ui.label(style::dim(
                                &p,
                                format!("Only here: {}", v.distinctive_terms.join(", ")),
                            ));
                        }
                    });
                    ui.add_space(4.0);
                }
                ui.add_space(12.0);
                ui.label(style::heading(&p, "Point of view"));
                ui.horizontal(|ui| {
                    ui.label("Told through");
                    pov_changed = ui
                        .add(TextEdit::singleline(&mut self.pov).desired_width(160.0))
                        .accessible_name("Told through")
                        .changed();
                });
                if self.pov.trim().is_empty() {
                    ui.label(style::dim(
                        &p,
                        "Name the character. Lines that report another one's thoughts are listed.",
                    ));
                } else if voices.head_hopping_alerts.is_empty() {
                    ui.label(style::dim(&p, "No line enters another character's head."));
                }
                for a in &voices.head_hopping_alerts {
                    ui.colored_label(
                        p.accent_warn,
                        format!(
                            "Line {}: {} {}",
                            a.line_number, a.intruding_character, a.cognitive_verb
                        ),
                    );
                    ui.label(style::dim(&p, &a.context_snippet));
                }
            });
        if pov_changed {
            self.report = None;
        }
    }
}
