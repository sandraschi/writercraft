//! Who knows what: finds scenes where someone acts on a fact they have not learned yet.

use crate::shared::{plural, Shared};
use crate::style;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, ScrollArea};
use writercraft_core::epistemic_matrix::{EpistemicGraph, KnowledgeState};

pub struct Knowledge {
    graph: EpistemicGraph,
    /// Name of the file read, or None for the built-in sample.
    source: Option<String>,
}

impl Default for Knowledge {
    fn default() -> Self {
        Self {
            graph: EpistemicGraph::sample(),
            source: None,
        }
    }
}

impl Knowledge {
    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open a story file...").clicked() {
                    self.open(sh);
                }
                if ui.button("Save the sample as a pattern...").clicked() {
                    self.save_sample(sh);
                }
                match &self.source {
                    Some(name) => ui.label(style::dim(&p, name)),
                    None => ui.colored_label(p.accent_warn, "Built-in sample, not your story"),
                };
            });
            ui.label(style::dim(
                &p,
                "A story file is JSON: the facts, and for each scene when it happens, who is \
                 there, what they learn and what they must already know. There is no editor for it \
                 here yet.",
            ));
            ui.add_space(8.0);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.problems(ui, sh);
                    self.timeline(ui, sh);
                    self.table(ui, sh);
                });
        });
    }

    fn open(&mut self, sh: &mut Shared) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Story file", &["json"])
            .pick_file()
        else {
            return;
        };
        let read = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| EpistemicGraph::from_json(&t).map_err(|e| e.to_string()));
        match read {
            Ok(graph) => {
                self.graph = graph;
                self.source = Some(path.display().to_string());
            }
            Err(e) => sh.warn(format!("{}: {e}", path.display())),
        }
    }

    fn save_sample(&self, sh: &mut Shared) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("story.json")
            .add_filter("Story file", &["json"])
            .save_file()
        else {
            return;
        };
        let written = serde_json::to_string_pretty(&EpistemicGraph::sample())
            .map_err(|e| e.to_string())
            .and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string()));
        match written {
            Ok(()) => sh.say(format!("Written to {}", path.display())),
            Err(e) => sh.warn(e),
        }
    }

    fn problems(&self, ui: &mut egui::Ui, sh: &Shared) {
        let p = sh.p;
        let found = self.graph.validate();
        skin_card(ui, &p, |ui| {
            ui.set_width(ui.available_width());
            if found.is_empty() {
                ui.colored_label(p.accent_ok, "Nobody acts on something they cannot know.");
            }
            for a in &found {
                ui.colored_label(p.accent_warn, format!("{}, {}", a.scene_id, a.character));
                ui.label(&a.explanation);
                ui.add_space(4.0);
            }
        });
        ui.add_space(10.0);
    }

    fn timeline(&self, ui: &mut egui::Ui, sh: &Shared) {
        let p = sh.p;
        ui.label(style::heading(&p, "As told, and as it happened"));
        egui::Grid::new("timeline")
            .striped(true)
            .spacing([22.0, 6.0])
            .show(ui, |ui| {
                for h in ["Scene", "Told", "Happened", "Seen by", ""] {
                    ui.label(style::dim(&p, h));
                }
                ui.end_row();
                for b in self.graph.build_timeline() {
                    ui.label(&b.scene_id);
                    ui.label(b.narrative_index.to_string());
                    ui.label(b.chronological_order.to_string());
                    ui.label(&b.pov);
                    ui.label(if b.is_flashback { "flashback" } else { "" });
                    ui.end_row();
                }
            });
        ui.add_space(12.0);
    }

    fn table(&self, ui: &mut egui::Ui, sh: &Shared) {
        let p = sh.p;
        ui.label(style::heading(&p, "At the end"));
        let known = self.graph.snapshot_knowledge();
        let mut people: Vec<&String> = known.keys().collect();
        people.sort();
        let mut facts: Vec<_> = self.graph.facts.values().collect();
        facts.sort_by(|a, b| a.fact_id.cmp(&b.fact_id));
        ui.label(style::dim(
            &p,
            format!(
                "{}, {}",
                plural(facts.len(), "fact"),
                plural(people.len(), "character")
            ),
        ));
        for f in facts {
            skin_card(ui, &p, |ui| {
                ui.set_width(ui.available_width());
                ui.label(if f.is_secret {
                    format!("{} (secret)", f.summary)
                } else {
                    f.summary.clone()
                });
                let who: Vec<String> = people
                    .iter()
                    .filter_map(|name| {
                        let state = known.get(*name)?.get(&f.fact_id)?;
                        match state {
                            KnowledgeState::Ignorant => None,
                            KnowledgeState::Suspected => Some(format!("{name} suspects it")),
                            KnowledgeState::Known => Some(format!("{name} knows")),
                            KnowledgeState::Misinformed { belief } => {
                                Some(format!("{name} believes \"{belief}\""))
                            }
                        }
                    })
                    .collect();
                ui.label(style::dim(
                    &p,
                    if who.is_empty() {
                        "nobody knows".to_string()
                    } else {
                        who.join(", ")
                    },
                ));
            });
            ui.add_space(4.0);
        }
    }
}
