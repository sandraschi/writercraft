//! Who knows what: interactive editor and validator for facts, scenes, and character knowledge.

use crate::shared::{plural, Shared};
use crate::style;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, ScrollArea, TextEdit};
use std::path::PathBuf;
use writercraft_core::epistemic_matrix::{EpistemicGraph, KnowledgeState, SceneEpistemicEvent};

/// What replaces the story, once its changes are saved or given up.
#[derive(Clone, Copy)]
pub enum Then {
    Open,
    New,
    Sample,
}

pub struct Knowledge {
    pub(crate) graph: EpistemicGraph,
    /// Path of the file read or saved, or None for the built-in sample / new story.
    source: Option<PathBuf>,
    dirty: bool,
    asking: Option<Then>,
    /// "Present" of the scene with this index as it is being typed, with its commas and spaces.
    present: Option<(usize, String)>,
    // New fact form
    new_fact_id: String,
    new_fact_summary: String,
    new_fact_origin: String,
    new_fact_secret: bool,
    // New scene form
    new_scene_id: String,
    new_scene_told: String,
    new_scene_happened: String,
    new_scene_pov: String,
    new_scene_present: String,
    // Planted lie form per selected scene
    lie_fact_id: String,
    lie_belief: String,
}

impl Default for Knowledge {
    fn default() -> Self {
        Self {
            graph: EpistemicGraph::sample(),
            source: None,
            dirty: false,
            asking: None,
            present: None,
            new_fact_id: String::new(),
            new_fact_summary: String::new(),
            new_fact_origin: "SCENE-01".to_string(),
            new_fact_secret: true,
            new_scene_id: String::new(),
            new_scene_told: "4".to_string(),
            new_scene_happened: "110".to_string(),
            new_scene_pov: String::new(),
            new_scene_present: String::new(),
            lie_fact_id: String::new(),
            lie_belief: String::new(),
        }
    }
}

impl Knowledge {
    pub fn unsaved(&self) -> bool {
        self.dirty
    }

    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open story file...").clicked() {
                    self.ask(sh, Then::Open);
                }
                if self.source.is_some() && ui.button("Save").clicked() {
                    self.save(sh);
                }
                if ui.button("Save as...").clicked() {
                    self.save_as(sh);
                }
                if ui.button("New empty story").clicked() {
                    self.ask(sh, Then::New);
                }
                if ui.button("Load sample").clicked() {
                    self.ask(sh, Then::Sample);
                }
                match &self.source {
                    Some(path) => {
                        let mark = if self.dirty { " (unsaved)" } else { "" };
                        ui.label(style::dim(&p, format!("{}{mark}", path.display())))
                    }
                    None => ui.colored_label(
                        p.accent_warn,
                        if self.dirty {
                            "Unsaved story (use Save as...)"
                        } else if self.graph.facts.is_empty() && self.graph.scenes.is_empty() {
                            "New story, nothing in it yet"
                        } else {
                            "Built-in sample, not your story"
                        },
                    ),
                };
            });
            ui.label(style::dim(
                &p,
                "Add facts and scenes below. The check runs in story time (Happened), so a late \
                 flashback is not flagged as a plot hole.",
            ));
            ui.add_space(8.0);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.problems(ui, sh);
                    self.facts_editor(ui, sh);
                    self.scenes_editor(ui, sh);
                    self.timeline(ui, sh);
                    self.table(ui, sh);
                });
        });
        if let Some(then) = self.asking {
            self.ask_window(ui.ctx(), sh, then);
        }
    }

    /// Does `then`, or asks first when the story has changes that are not saved.
    pub fn ask(&mut self, sh: &mut Shared, then: Then) {
        if self.dirty {
            self.asking = Some(then);
        } else {
            self.run(sh, then);
        }
    }

    fn run(&mut self, sh: &mut Shared, then: Then) {
        match then {
            Then::Open => self.open(sh),
            Then::New => self.put(EpistemicGraph::new(), None),
            Then::Sample => self.put(EpistemicGraph::sample(), None),
        }
    }

    /// Another story takes the place of this one.
    fn put(&mut self, graph: EpistemicGraph, source: Option<PathBuf>) {
        self.graph = graph;
        self.source = source;
        self.dirty = false;
        self.present = None;
    }

    fn ask_window(&mut self, ctx: &egui::Context, sh: &mut Shared, then: Then) {
        egui::Modal::new(egui::Id::unique("unsaved_story")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(style::heading(&sh.p, "Unsaved story"));
            ui.label("The story in \"Who knows what\" has changes that are not saved yet.");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Save and go on").clicked() {
                    self.asking = None;
                    self.save(sh);
                    // Still unsaved when the file could not be written or no name was given.
                    if !self.dirty {
                        self.run(sh, then);
                    }
                }
                if ui.button("Discard the changes").clicked() {
                    self.asking = None;
                    self.run(sh, then);
                }
                if ui.button("Cancel").clicked() {
                    self.asking = None;
                }
            });
        });
    }

    fn open(&mut self, sh: &mut Shared) {
        let picked = rfd::FileDialog::new()
            .add_filter("Story file", &["json"])
            .pick_file();
        if let Some(path) = picked {
            self.read(sh, path);
        }
    }

    pub fn read(&mut self, sh: &mut Shared, path: PathBuf) {
        let read = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| EpistemicGraph::from_json(&t).map_err(|e| e.to_string()));
        match read {
            Ok(graph) => self.put(graph, Some(path)),
            Err(e) => sh.warn(format!("{}: {e}", path.display())),
        }
    }

    /// Writes to the file the story came from, or asks for one.
    pub fn save(&mut self, sh: &mut Shared) {
        match self.source.clone() {
            _ if !self.dirty => sh.say("Nothing has changed since the last save"),
            Some(path) => self.write(sh, path),
            None => self.save_as(sh),
        }
    }

    fn save_as(&mut self, sh: &mut Shared) {
        let picked = rfd::FileDialog::new()
            .set_file_name("story.json")
            .add_filter("Story file", &["json"])
            .save_file();
        if let Some(path) = picked {
            self.write(sh, path);
        }
    }

    fn write(&mut self, sh: &mut Shared, path: PathBuf) {
        let written = serde_json::to_string_pretty(&self.graph)
            .map_err(|e| e.to_string())
            .and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string()));
        match written {
            Ok(()) => {
                sh.say(format!("Saved {}", path.display()));
                self.source = Some(path);
                self.dirty = false;
            }
            Err(e) => sh.warn(format!("{}: {e}", path.display())),
        }
    }

    fn facts_editor(&mut self, ui: &mut egui::Ui, sh: &Shared) {
        let p = sh.p;
        egui::CollapsingHeader::new(style::heading(&p, "Facts"))
            .default_open(true)
            .show(ui, |ui| {
                skin_card(ui, &p, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Id");
                        ui.add(
                            TextEdit::singleline(&mut self.new_fact_id)
                                .desired_width(120.0)
                                .hint_text("FACT-04"),
                        )
                        .accessible_name("New fact id");
                        ui.label("Summary");
                        ui.add(
                            TextEdit::singleline(&mut self.new_fact_summary)
                                .desired_width(240.0)
                                .hint_text("What is true"),
                        )
                        .accessible_name("New fact summary");
                        ui.label("Origin");
                        ui.add(
                            TextEdit::singleline(&mut self.new_fact_origin)
                                .desired_width(90.0)
                                .hint_text("SCENE-01"),
                        )
                        .accessible_name("New fact origin scene");
                        ui.checkbox(&mut self.new_fact_secret, "Secret");
                        let id = self.new_fact_id.trim();
                        let taken = self.graph.facts.contains_key(id);
                        if taken {
                            ui.colored_label(p.accent_warn, format!("{id} is taken"));
                        }
                        let ready =
                            !id.is_empty() && !taken && !self.new_fact_summary.trim().is_empty();
                        if ui
                            .add_enabled(ready, egui::Button::new("Add fact"))
                            .clicked()
                        {
                            self.graph.register_fact(
                                self.new_fact_id.trim(),
                                self.new_fact_summary.trim(),
                                self.new_fact_secret,
                                self.new_fact_origin.trim(),
                            );
                            self.new_fact_id.clear();
                            self.new_fact_summary.clear();
                            self.dirty = true;
                        }
                    });
                });
                ui.add_space(4.0);

                let mut fact_ids: Vec<String> = self.graph.facts.keys().cloned().collect();
                fact_ids.sort();
                let mut remove_id: Option<String> = None;
                for fid in fact_ids {
                    if let Some(fact) = self.graph.facts.get_mut(&fid) {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(&fact.fact_id);
                            if ui
                                .add(TextEdit::singleline(&mut fact.summary).desired_width(300.0))
                                .accessible_name(format!("Summary for {}", fact.fact_id))
                                .changed()
                            {
                                self.dirty = true;
                            }
                            if ui.checkbox(&mut fact.is_secret, "Secret").changed() {
                                self.dirty = true;
                            }
                            if ui.small_button("Remove").clicked() {
                                remove_id = Some(fid.clone());
                            }
                        });
                    }
                }
                if let Some(fid) = remove_id {
                    self.graph.facts.remove(&fid);
                    for s in &mut self.graph.scenes {
                        s.revealed_facts.retain(|x| x != &fid);
                        s.action_dependencies.retain(|x| x != &fid);
                        s.planted_lies.retain(|(x, _)| x != &fid);
                    }
                    self.dirty = true;
                }
            });
        ui.add_space(8.0);
    }

    fn scenes_editor(&mut self, ui: &mut egui::Ui, sh: &Shared) {
        let p = sh.p;
        let mut fact_ids: Vec<String> = self.graph.facts.keys().cloned().collect();
        fact_ids.sort();

        egui::CollapsingHeader::new(style::heading(&p, "Scenes"))
            .default_open(true)
            .show(ui, |ui| {
                skin_card(ui, &p, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Scene");
                        ui.add(
                            TextEdit::singleline(&mut self.new_scene_id)
                                .desired_width(95.0)
                                .hint_text("SCENE-04"),
                        )
                        .accessible_name("New scene id");
                        ui.label("Told");
                        ui.add(TextEdit::singleline(&mut self.new_scene_told).desired_width(45.0))
                            .accessible_name("New scene told order");
                        ui.label("Happened");
                        ui.add(
                            TextEdit::singleline(&mut self.new_scene_happened).desired_width(55.0),
                        )
                        .accessible_name("New scene happened time");
                        ui.label("POV");
                        ui.add(
                            TextEdit::singleline(&mut self.new_scene_pov)
                                .desired_width(100.0)
                                .hint_text("Marta"),
                        )
                        .accessible_name("New scene POV character");
                        ui.label("Present");
                        ui.add(
                            TextEdit::singleline(&mut self.new_scene_present)
                                .desired_width(160.0)
                                .hint_text("Marta, Tomas"),
                        )
                        .accessible_name("New scene present characters");
                        let ready = !self.new_scene_id.trim().is_empty()
                            && !self.new_scene_pov.trim().is_empty();
                        if ui
                            .add_enabled(ready, egui::Button::new("Add scene"))
                            .clicked()
                        {
                            let told = self
                                .new_scene_told
                                .trim()
                                .parse::<usize>()
                                .unwrap_or(self.graph.scenes.len() + 1);
                            let happened =
                                self.new_scene_happened.trim().parse::<i64>().unwrap_or(100);
                            let mut present: Vec<String> = self
                                .new_scene_present
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                            let pov = self.new_scene_pov.trim().to_string();
                            if !present.contains(&pov) {
                                present.insert(0, pov.clone());
                            }
                            self.graph.add_scene_event(SceneEpistemicEvent {
                                scene_id: self.new_scene_id.trim().to_string(),
                                syuzhet_order: told,
                                fabula_time: happened,
                                pov_character: pov,
                                present_characters: present,
                                revealed_facts: Vec::new(),
                                planted_lies: Vec::new(),
                                action_dependencies: Vec::new(),
                            });
                            self.new_scene_id.clear();
                            self.new_scene_told = (self.graph.scenes.len() + 1).to_string();
                            self.dirty = true;
                        }
                    });
                });
                ui.add_space(4.0);

                let mut remove_idx: Option<usize> = None;
                let mut resort = false;
                for (idx, scene) in self.graph.scenes.iter_mut().enumerate() {
                    let header = format!(
                        "{} (told {}, happened {}, POV {})",
                        scene.scene_id, scene.syuzhet_order, scene.fabula_time, scene.pov_character
                    );
                    egui::CollapsingHeader::new(header)
                        .id_salt(("scene_edit", idx, &scene.scene_id))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Told");
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut scene.syuzhet_order)
                                            .range(1..=999),
                                    )
                                    .changed()
                                {
                                    resort = true;
                                    self.dirty = true;
                                }
                                ui.label("Happened");
                                if ui
                                    .add(egui::DragValue::new(&mut scene.fabula_time))
                                    .changed()
                                {
                                    self.dirty = true;
                                }
                                ui.label("POV");
                                if ui
                                    .add(
                                        TextEdit::singleline(&mut scene.pov_character)
                                            .desired_width(110.0),
                                    )
                                    .accessible_name(format!("POV for {}", scene.scene_id))
                                    .changed()
                                {
                                    self.dirty = true;
                                }
                                if ui.small_button("Remove scene").clicked() {
                                    remove_idx = Some(idx);
                                }
                            });
                            let typing = self.present.take_if(|(i, _)| *i == idx);
                            let mut present_str = typing.map_or_else(
                                || scene.present_characters.join(", "),
                                |(_, text)| text,
                            );
                            ui.horizontal(|ui| {
                                ui.label("Present");
                                let field = ui
                                    .add(
                                        TextEdit::singleline(&mut present_str).desired_width(260.0),
                                    )
                                    .accessible_name(format!("Present in {}", scene.scene_id));
                                if field.changed() {
                                    scene.present_characters = present_str
                                        .split(',')
                                        .map(|s| s.trim().to_string())
                                        .filter(|s| !s.is_empty())
                                        .collect();
                                    self.dirty = true;
                                }
                                if field.has_focus() {
                                    self.present = Some((idx, present_str));
                                }
                            });
                            if !fact_ids.is_empty() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(style::dim(&p, "Revealed here:"));
                                    for fid in &fact_ids {
                                        let mut has = scene.revealed_facts.contains(fid);
                                        if ui.checkbox(&mut has, fid).changed() {
                                            if has {
                                                scene.revealed_facts.push(fid.clone());
                                            } else {
                                                scene.revealed_facts.retain(|x| x != fid);
                                            }
                                            self.dirty = true;
                                        }
                                    }
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(style::dim(&p, "Must already know:"));
                                    for fid in &fact_ids {
                                        let mut has = scene.action_dependencies.contains(fid);
                                        if ui.checkbox(&mut has, fid).changed() {
                                            if has {
                                                scene.action_dependencies.push(fid.clone());
                                            } else {
                                                scene.action_dependencies.retain(|x| x != fid);
                                            }
                                            self.dirty = true;
                                        }
                                    }
                                });
                            }
                            if !scene.planted_lies.is_empty() {
                                let mut drop_lie: Option<usize> = None;
                                for (li, (fid, belief)) in scene.planted_lies.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(format!("Lie about {fid}: \"{belief}\""));
                                        if ui.small_button("Remove").clicked() {
                                            drop_lie = Some(li);
                                        }
                                    });
                                }
                                if let Some(li) = drop_lie {
                                    scene.planted_lies.remove(li);
                                    self.dirty = true;
                                }
                            }
                            ui.horizontal_wrapped(|ui| {
                                ui.label(style::dim(&p, "Plant lie:"));
                                ui.add(
                                    TextEdit::singleline(&mut self.lie_fact_id)
                                        .desired_width(100.0)
                                        .hint_text("FACT-01"),
                                )
                                .accessible_name(format!("Lie fact id for {}", scene.scene_id));
                                ui.add(
                                    TextEdit::singleline(&mut self.lie_belief)
                                        .desired_width(180.0)
                                        .hint_text("False belief"),
                                )
                                .accessible_name(format!("Lie belief for {}", scene.scene_id));
                                let ready = !self.lie_fact_id.trim().is_empty()
                                    && !self.lie_belief.trim().is_empty();
                                if ui
                                    .add_enabled(ready, egui::Button::new("Add lie"))
                                    .clicked()
                                {
                                    scene.planted_lies.push((
                                        self.lie_fact_id.trim().to_string(),
                                        self.lie_belief.trim().to_string(),
                                    ));
                                    self.lie_fact_id.clear();
                                    self.lie_belief.clear();
                                    self.dirty = true;
                                }
                            });
                        });
                }
                if let Some(idx) = remove_idx {
                    self.graph.scenes.remove(idx);
                    self.present = None;
                    self.dirty = true;
                }
                if resort {
                    self.present = None;
                    self.graph.scenes.sort_by_key(|s| s.syuzhet_order);
                }
            });
        ui.add_space(10.0);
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
