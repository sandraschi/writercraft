//! The corkboard: scene cards, the curve of fortune they draw, tropes, and who knows what.

use super::knowledge::Knowledge;
use crate::shared::{plural, Shared};
use crate::style;
use craft_biz_ui::skins::{skin_card, SkinPalette};
use eframe::egui::{self, vec2, Align2, FontId, Pos2, RichText, ScrollArea, Stroke, TextEdit};
use writercraft_narrative::SceneCard;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Tab {
    #[default]
    Cards,
    Tropes,
    Knowledge,
}

#[derive(Default)]
pub struct Board {
    tab: Tab,
    selected: Option<usize>,
    changed: bool,
    trope_filter: String,
    pub(crate) knowledge: Knowledge,
    /// Cards just replaced by a beat sheet, for "Bring the old cards back".
    replaced: Option<Vec<SceneCard>>,
}

fn new_card(n: usize) -> SceneCard {
    SceneCard {
        scene_id: format!("SCENE-{n:02}"),
        act_number: 1,
        title: format!("Scene {n}"),
        pov_character: String::new(),
        dramatic_goal: String::new(),
        conflict_obstacle: String::new(),
        outcome_disaster: String::new(),
        emotional_valence: 0.0,
        associated_tropes: Vec::new(),
    }
}

/// First number that no card uses yet.
fn free_number(scenes: &[SceneCard]) -> usize {
    (1..)
        .find(|n| {
            let id = format!("SCENE-{n:02}");
            scenes.iter().all(|s| s.scene_id != id)
        })
        .unwrap_or(1)
}

impl Board {
    pub fn beats(&mut self, sh: &mut Shared, genre: &str) {
        let title = sh
            .project
            .as_ref()
            .map_or("Untitled".to_string(), |p| p.meta.title.clone());
        let hero = sh
            .scenes()
            .iter()
            .map(|s| s.pov_character.trim())
            .find(|n| !n.is_empty() && sh.project.is_some())
            .unwrap_or("The protagonist")
            .to_string();
        let sheet =
            writercraft_narrative::NarrativeModel::generate_beat_sheet(genre, &title, &hero);
        let n = sheet.beats.len();
        let old = std::mem::replace(sh.scenes_mut(), sheet.beats);
        self.replaced = Some(old);
        self.selected = None;
        self.changed = true;
        self.tab = Tab::Cards;
        sh.say(format!(
            "{} beat sheet: {} on the board",
            sheet.genre,
            plural(n, "card")
        ));
    }

    pub fn add(&mut self, sh: &mut Shared, card: SceneCard) {
        sh.scenes_mut().push(card);
        self.selected = Some(sh.scenes().len() - 1);
        self.changed = true;
    }

    /// Whether "Who knows what" is the tab on screen.
    pub fn shows_knowledge(&self) -> bool {
        self.tab == Tab::Knowledge
    }

    /// Writes changed cards to the project. Called when typing has stopped, and before quitting.
    pub fn save(&mut self, sh: &mut Shared) {
        if std::mem::take(&mut self.changed) {
            sh.save_scenes();
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        egui::Panel::top("board_bar").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (tab, label) in [
                    (Tab::Cards, "Scene cards"),
                    (Tab::Tropes, "Tropes"),
                    (Tab::Knowledge, "Who knows what"),
                ] {
                    ui.selectable_value(&mut self.tab, tab, label);
                }
                ui.separator();
                match &sh.project {
                    Some(project) => ui.label(style::dim(
                        &p,
                        format!("Cards of {}, saved with the project", project.meta.title),
                    )),
                    None => ui.colored_label(
                        p.accent_warn,
                        "Sample cards. Open a project to keep your own.",
                    ),
                };
            });
            ui.add_space(6.0);
        });
        match self.tab {
            Tab::Cards => self.cards(ui, sh),
            Tab::Tropes => self.tropes(ui, sh),
            Tab::Knowledge => self.knowledge.show(ui, sh),
        }
        if self.changed
            && ui.memory(|m| m.focused().is_none())
            && !ui.input(|i| i.pointer.any_down())
        {
            self.save(sh);
        }
    }

    fn cards(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        if self.selected.is_some_and(|i| i >= sh.scenes().len()) {
            self.selected = None;
        }
        egui::Panel::right("card_editor")
            .default_size(340.0)
            .size_range(280.0..=560.0)
            .show(ui, |ui| self.edit_card(ui, sh));
        egui::CentralPanel::default().show(ui, |ui| {
            let mut sheet = None;
            ui.horizontal_wrapped(|ui| {
                if ui.button("Add a card").clicked() {
                    let card = new_card(free_number(sh.scenes()));
                    self.add(sh, card);
                }
                ui.menu_button("Beat sheet", |ui| {
                    ui.label(style::dim(&p, "Replaces the cards on the board"));
                    for (label, id) in [
                        ("Romance", "romance"),
                        ("Thriller", "thriller"),
                        ("Action", "action"),
                        ("Science fiction", "scifi"),
                        ("All tropes at once", "frankenstein"),
                    ] {
                        if ui.button(label).clicked() {
                            sheet = Some(id);
                            ui.close();
                        }
                    }
                });
                if self.replaced.is_some() && ui.button("Bring the old cards back").clicked() {
                    if let Some(old) = self.replaced.take() {
                        *sh.scenes_mut() = old;
                        self.selected = None;
                        self.changed = true;
                    }
                }
                ui.label(style::dim(&p, plural(sh.scenes().len(), "card")));
            });
            if let Some(id) = sheet {
                self.beats(sh, id);
            }
            ui.add_space(8.0);
            if let Some(i) = curve(ui, &p, sh.scenes(), self.selected) {
                self.selected = Some(i);
            }
            ui.add_space(10.0);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| self.grid(ui, &p, sh.scenes()));
        });
    }

    fn grid(&mut self, ui: &mut egui::Ui, p: &SkinPalette, scenes: &[SceneCard]) {
        let columns = ((ui.available_width() / 270.0) as usize).max(1);
        let mut act = 0;
        let mut start = 0;
        while start < scenes.len() {
            if scenes[start].act_number != act {
                act = scenes[start].act_number;
                ui.label(style::heading(p, format!("Act {act}")).size(16.0));
                ui.add_space(4.0);
            }
            let end = (start..scenes.len())
                .take(columns)
                .take_while(|i| scenes[*i].act_number == act)
                .last()
                .map_or(start + 1, |i| i + 1);
            ui.columns(columns, |cols| {
                for (col, i) in cols.iter_mut().zip(start..end) {
                    let s = &scenes[i];
                    let on = self.selected == Some(i);
                    let fill = if on {
                        p.accent_a.gamma_multiply(0.18)
                    } else {
                        p.card_fill
                    };
                    let r = egui::Frame::new()
                        .fill(fill)
                        .stroke(Stroke::new(
                            if on { 2.0 } else { 1.0 },
                            if on { p.accent_a } else { p.card_border },
                        ))
                        .corner_radius(6.0)
                        .inner_margin(12.0)
                        .show(col, |ui| {
                            ui.set_width(ui.available_width());
                            card_text(ui, p, s);
                        })
                        .response
                        .interact(egui::Sense::click());
                    if r.clicked() {
                        self.selected = Some(i);
                    }
                }
            });
            ui.add_space(8.0);
            start = end;
        }
        if scenes.is_empty() {
            ui.add_space(20.0);
            ui.label(style::dim(
                p,
                "No cards yet. Add one, or start from a beat sheet.",
            ));
        }
    }

    fn edit_card(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        ui.add_space(8.0);
        let count = sh.scenes().len();
        let Some(i) = self.selected else {
            ui.label(style::heading(&p, "Card"));
            ui.label(style::dim(&p, "Click a card to change it."));
            return;
        };
        let mut moved = None;
        let mut delete = false;
        let Some(s) = sh.scenes_mut().get_mut(i) else {
            return;
        };
        let mut changed = false;
        ScrollArea::vertical().show(ui, |ui| {
            ui.label(style::heading(&p, &s.scene_id));
            let mut line = |ui: &mut egui::Ui, label: &str, text: &mut String, rows: usize| {
                ui.label(style::dim(&p, label));
                changed |= ui
                    .add(
                        TextEdit::multiline(text)
                            .desired_rows(rows)
                            .desired_width(f32::INFINITY),
                    )
                    .accessible_name(label)
                    .changed();
                ui.add_space(4.0);
            };
            line(ui, "Title", &mut s.title, 1);
            line(ui, "Whose eyes we see it through", &mut s.pov_character, 1);
            line(ui, "What this person wants here", &mut s.dramatic_goal, 2);
            line(ui, "What stands in the way", &mut s.conflict_obstacle, 2);
            line(ui, "How it ends", &mut s.outcome_disaster, 2);
            ui.horizontal(|ui| {
                ui.label(style::dim(&p, "Act"));
                changed |= ui
                    .add(egui::DragValue::new(&mut s.act_number).range(1..=9))
                    .changed();
            });
            ui.label(style::dim(&p, "Fortune at the end: ruin to triumph"));
            changed |= ui
                .add(egui::Slider::new(&mut s.emotional_valence, -1.0..=1.0).step_by(0.05))
                .changed();
            if !s.associated_tropes.is_empty() {
                ui.label(style::dim(&p, "Tropes, click to remove"));
                let mut drop = None;
                ui.horizontal_wrapped(|ui| {
                    for (n, t) in s.associated_tropes.iter().enumerate() {
                        if ui.button(t).clicked() {
                            drop = Some(n);
                        }
                    }
                });
                if let Some(n) = drop {
                    s.associated_tropes.remove(n);
                    changed = true;
                }
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(i > 0, egui::Button::new("Earlier"))
                    .clicked()
                {
                    moved = Some(i - 1);
                }
                if ui
                    .add_enabled(i + 1 < count, egui::Button::new("Later"))
                    .clicked()
                {
                    moved = Some(i + 1);
                }
                delete = ui.button("Delete card").clicked();
            });
        });
        if let Some(to) = moved {
            sh.scenes_mut().swap(i, to);
            self.selected = Some(to);
        }
        if delete {
            self.replaced = Some(sh.scenes().to_vec());
            sh.scenes_mut().remove(i);
            self.selected = None;
        }
        self.changed |= changed || moved.is_some() || delete;
    }

    fn tropes(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Find");
                ui.add(TextEdit::singleline(&mut self.trope_filter).desired_width(220.0))
                    .accessible_name("Find a trope");
                let to = self
                    .selected
                    .and_then(|i| sh.scenes().get(i))
                    .map(|s| s.title.clone());
                ui.label(match to {
                    Some(t) => style::dim(&p, format!("\"Use\" adds a trope to {t}")),
                    None => style::dim(&p, "Select a card first to add tropes to it"),
                });
            });
            ui.add_space(6.0);
            let needle = self.trope_filter.to_lowercase();
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for t in sh.engine.get_tropes() {
                        let hay = format!("{} {} {}", t.name, t.category, t.description);
                        if !hay.to_lowercase().contains(&needle) {
                            continue;
                        }
                        skin_card(ui, &p, |ui| {
                            ui.horizontal(|ui| {
                                let on = self.selected.is_some();
                                if ui.add_enabled(on, egui::Button::new("Use")).clicked() {
                                    let card =
                                        self.selected.and_then(|i| sh.scenes_mut().get_mut(i));
                                    if let Some(s) = card {
                                        if !s.associated_tropes.contains(&t.name) {
                                            s.associated_tropes.push(t.name.clone());
                                            self.changed = true;
                                        }
                                    }
                                }
                                ui.vertical(|ui| {
                                    ui.label(style::heading(&p, &t.name).size(16.0));
                                    ui.label(style::dim(&p, &t.category));
                                    ui.label(&t.description);
                                });
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
        });
    }
}

/// Columns stretch their text to both edges; a card reads better ragged.
fn card_text(ui: &mut egui::Ui, p: &SkinPalette, s: &SceneCard) {
    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
        ui.set_min_height(112.0);
        ui.label(
            RichText::new(&s.title)
                .size(16.5)
                .family(style::prose_family())
                .color(p.text_primary),
        );
        if !s.pov_character.is_empty() {
            ui.label(style::dim(p, &s.pov_character));
        }
        for (name, text) in [
            ("wants", &s.dramatic_goal),
            ("but", &s.conflict_obstacle),
            ("so", &s.outcome_disaster),
        ] {
            if !text.is_empty() {
                ui.label(
                    RichText::new(format!("{name}: {text}"))
                        .size(13.0)
                        .color(p.text_primary),
                );
            }
        }
    });
}

/// The scenes as a line between ruin and triumph. Returns the scene that was clicked.
fn curve(
    ui: &mut egui::Ui,
    p: &SkinPalette,
    scenes: &[SceneCard],
    selected: Option<usize>,
) -> Option<usize> {
    let (resp, paint) =
        ui.allocate_painter(vec2(ui.available_width(), 150.0), egui::Sense::click());
    let rect = resp.rect;
    paint.rect_filled(rect, 6.0, p.card_fill);
    let inner = rect.shrink2(vec2(74.0, 20.0));
    let small = FontId::proportional(12.0);
    for (value, name) in [(1.0, "triumph"), (0.0, "even"), (-1.0, "ruin")] {
        let y = inner.center().y - value * inner.height() / 2.0;
        paint.line_segment(
            [Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)],
            Stroke::new(1.0, p.card_border),
        );
        paint.text(
            Pos2::new(rect.left() + 12.0, y),
            Align2::LEFT_CENTER,
            name,
            small.clone(),
            p.text_secondary,
        );
    }
    let step = inner.width() / scenes.len().saturating_sub(1).max(1) as f32;
    let points: Vec<Pos2> = scenes
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let v = s.emotional_valence.clamp(-1.0, 1.0) as f32;
            Pos2::new(
                inner.left() + step * i as f32,
                inner.center().y - v * inner.height() / 2.0,
            )
        })
        .collect();
    for w in points.windows(2) {
        paint.line_segment([w[0], w[1]], Stroke::new(2.0, p.accent_a));
    }
    let near = |pos: Pos2| {
        (0..points.len())
            .min_by(|a, b| {
                let d = |i: &usize| (points[*i].x - pos.x).abs();
                d(a).total_cmp(&d(b))
            })
            .filter(|i| (points[*i].x - pos.x).abs() < 40.0)
    };
    let hover = resp.hover_pos().and_then(near);
    for (i, pt) in points.iter().enumerate() {
        let on = selected == Some(i) || hover == Some(i);
        let color = if on { p.accent_b } else { p.accent_a };
        paint.circle_filled(*pt, if on { 7.0 } else { 5.0 }, color);
    }
    let picked = resp
        .clicked()
        .then(|| resp.interact_pointer_pos().and_then(near))
        .flatten();
    if let Some(s) = hover.and_then(|i| scenes.get(i)) {
        resp.on_hover_text(format!("{} ({:+.2})", s.title, s.emotional_valence));
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_card_never_takes_a_used_number() {
        let mut cards = vec![new_card(1), new_card(3)];
        assert_eq!(free_number(&cards), 2);
        cards.push(new_card(2));
        assert_eq!(free_number(&cards), 4);
    }
}
