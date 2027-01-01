//! Advice on marked passages in the tab "Revise": a model says why, and offers an edit that the
//! writer takes or refuses. No edit reaches the text without a click.

use super::desk::{editor_id, Desk};
use crate::jobs::{Advised, Task};
use crate::settings::Settings;
use crate::shared::{plural, Shared};
use crate::style;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, RichText, TextEdit};
use std::collections::HashSet;
use writercraft_core::advice::{locate, passages, replaced, Passage};

#[derive(Default)]
pub struct AdvicePane {
    /// Marked passages of the chapter on screen, of the kinds that are switched on.
    passages: Vec<Passage>,
    pub list: Vec<Advised>,
    /// Chapter and words of passages that are dealt with; they are not asked about again.
    closed: HashSet<(String, String)>,
}

enum Click {
    Show(usize),
    Accept(usize),
    Close(usize),
    CloseAll,
}

impl Desk {
    pub(super) fn find_passages(&mut self, settings: &Settings) {
        let shown = self.report.findings.iter();
        let shown = shown.filter(|f| !settings.hidden_kinds.contains(&f.kind));
        self.advice.passages = passages(&self.seen, shown);
    }

    /// Keeps advice that has arrived, unless its passage is gone.
    pub fn advised(&mut self, advised: Advised) {
        let p = &advised.advice.passage;
        let buffer = self.buffers.get(&advised.chapter);
        if buffer.is_some_and(|b| locate(&b.text, &p.text, p.start).is_some()) {
            self.advice.list.push(advised);
        }
    }

    /// Marked passages of this chapter that nobody has been asked about yet.
    fn open_passages(&self) -> Vec<Passage> {
        let Some(chapter) = &self.current else {
            return Vec::new();
        };
        let a = &self.advice;
        let asked = |p: &Passage| {
            a.closed.contains(&(chapter.clone(), p.text.clone()))
                || a.list
                    .iter()
                    .any(|l| &l.chapter == chapter && l.advice.passage.text == p.text)
        };
        a.passages.iter().filter(|p| !asked(p)).cloned().collect()
    }

    pub(super) fn advice_buttons(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        ui.add_space(4.0);
        if let Some(title) = sh.jobs.running().map(str::to_string) {
            if title.starts_with("Advice") {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("{title} ..."));
                    if ui.button("Stop").clicked() {
                        sh.jobs.cancel();
                    }
                });
            }
            return;
        }
        let open = self.open_passages();
        if self.advice.passages.is_empty() {
            return;
        }
        let model = sh.jobs.model.clone();
        let ready = model.ready == Some(true);
        let where_to = if model.local {
            "It runs on this computer."
        } else {
            "It is an online service: the paragraphs around each mark are sent to it."
        };
        let selected = self.selected.and_then(|i| self.report.findings.get(i));
        let this = selected.and_then(|f| {
            let holds = |p: &&Passage| p.start <= f.start && f.end <= p.end;
            open.iter().find(holds).cloned()
        });
        let mut ask = None;
        ui.horizontal_wrapped(|ui| {
            let hover = format!(
                "{} says why, and may suggest an edit. {where_to}",
                model.label
            );
            let why = if !ready {
                "The model server does not answer or lacks this model"
            } else if open.is_empty() {
                "Every marked passage has been asked about"
            } else {
                "Click a mark below first"
            };
            if ui
                .add_enabled(
                    ready && this.is_some(),
                    egui::Button::new("Ask about this mark"),
                )
                .on_hover_text(&hover)
                .on_disabled_hover_text(why)
                .clicked()
            {
                ask = this.map(|p| vec![p]);
            }
            let all = format!("Ask about all {}", open.len());
            if ui
                .add_enabled(ready && !open.is_empty(), egui::Button::new(all))
                .on_hover_text(&hover)
                .on_disabled_hover_text(why)
                .clicked()
            {
                ask = Some(open);
            }
            if !ready && ui.button("Look again").clicked() {
                sh.jobs.check_model();
            }
        });
        ui.label(style::dim(
            &sh.p,
            "One passage at a time, once. Models prefer their own repeated rewrites even when \
             readers reject them.",
        ));
        if !model.local {
            ui.label(style::dim(&sh.p, format!("{}. {where_to}", model.label)));
        }
        if let (Some(passages), Some(chapter)) = (ask, self.current.clone()) {
            let task = Task::Advice {
                chapter,
                text: self.seen.clone(),
                passages,
            };
            if let Err(e) = sh.jobs.start(task, ui.ctx()) {
                sh.warn(e);
            }
        }
    }

    pub(super) fn advice_cards(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        let mut click = None;
        let here: Vec<usize> = (0..self.advice.list.len())
            .filter(|i| Some(&self.advice.list[*i].chapter) == self.current.as_ref())
            .collect();
        if here.len() > 1 {
            ui.horizontal(|ui| {
                ui.label(style::dim(&p, plural(here.len(), "answer")));
                if ui
                    .button("Clear them")
                    .on_hover_text("Leaves the text as it is")
                    .clicked()
                {
                    click = Some(Click::CloseAll);
                }
            });
        }
        for i in here {
            let a = &self.advice.list[i].advice;
            let there = locate(self.text(), &a.passage.text, a.passage.start).is_some();
            let prose = |text: &str| {
                RichText::new(text)
                    .size(15.5)
                    .family(style::prose_family())
                    .color(p.text_primary)
            };
            skin_card(ui, &p, |ui| {
                ui.set_width(ui.available_width());
                let mut kinds: Vec<&str> = a.passage.marks.iter().map(|m| m.kind.label()).collect();
                kinds.dedup();
                ui.label(style::dim(&p, kinds.join(", ")));
                let changes = there && a.edit.is_some();
                let old = prose(&a.passage.text);
                ui.label(if changes {
                    old.strikethrough().color(p.text_secondary)
                } else {
                    old
                });
                match a.edit.as_deref() {
                    Some("") => {
                        ui.label("Cut it.");
                    }
                    Some(edit) => {
                        ui.label(prose(edit));
                    }
                    None => {}
                }
                ui.label(&a.reason);
                if !there {
                    ui.label(style::dim(&p, "You have changed this passage since."));
                } else if let Some(why) = &a.refused {
                    ui.label(style::dim(
                        &p,
                        format!("The model's edit is not shown: {why}."),
                    ));
                } else if a.edit.is_none() {
                    ui.label(style::dim(&p, "The model would leave it as it is."));
                }
                ui.horizontal(|ui| {
                    if changes && ui.button("Accept").clicked() {
                        click = Some(Click::Accept(i));
                    }
                    let close = if changes { "Refuse" } else { "Clear" };
                    if ui.button(close).clicked() {
                        click = Some(Click::Close(i));
                    }
                    if there && ui.button("Show").clicked() {
                        click = Some(Click::Show(i));
                    }
                });
            });
            ui.add_space(6.0);
        }
        match click {
            Some(Click::Show(i)) => {
                let a = &self.advice.list[i].advice.passage;
                self.jump = locate(self.text(), &a.text, a.start);
            }
            Some(Click::Accept(i)) => self.accept(ui.ctx(), sh, i),
            Some(Click::Close(i)) => self.close_advice(i),
            Some(Click::CloseAll) => {
                for i in (0..self.advice.list.len()).rev() {
                    if Some(&self.advice.list[i].chapter) == self.current.as_ref() {
                        self.close_advice(i);
                    }
                }
            }
            None => {}
        }
    }

    fn close_advice(&mut self, i: usize) {
        let gone = self.advice.list.remove(i);
        let words = gone.advice.passage.text;
        self.advice.closed.insert((gone.chapter, words));
    }

    /// The editor only remembers what it saw while the cursor was in it, so it is told.
    fn remember_for_undo(&self, ctx: &egui::Context) {
        let Some(id) = self.current.as_deref().map(editor_id) else {
            return;
        };
        let mut state = TextEdit::load_state(ctx, id).unwrap_or_default();
        let mut undoer = state.undoer();
        let cursor = state.cursor.char_range().unwrap_or_default();
        undoer.add_undo(&(cursor, self.text().to_string()));
        state.set_undoer(undoer);
        TextEdit::store_state(ctx, id, state);
    }

    fn accept(&mut self, ctx: &egui::Context, sh: &mut Shared, i: usize) {
        let gone = self.advice.list.remove(i);
        let a = gone.advice;
        let Some(at) = locate(self.text(), &a.passage.text, a.passage.start) else {
            return;
        };
        let edit = a.edit.unwrap_or_default();
        self.remember_for_undo(ctx);
        let text = replaced(self.text(), at.clone(), &edit);
        self.jump = Some(at.start.min(text.len())..(at.start + edit.len()).min(text.len()));
        self.set_text(text);
        // What the edit left marked is the writer's choice now.
        self.advice.closed.insert((gone.chapter, edit));
        sh.say("Edit taken. Ctrl+Z in the text brings the old words back");
    }
}
