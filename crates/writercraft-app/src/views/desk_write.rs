//! The "Write" tab of the desk: what should happen, in what mood, and help from a model.

use super::desk::Desk;
use super::desk_panes::Pane;
use crate::jobs::{Done, Task};
use crate::shared::Shared;
use crate::style;
use craft_biz_ui::markdown;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, ScrollArea, TextEdit};
use std::time::{Duration, Instant};
use writercraft_core::companion::{
    drafting_prompt, ending, ideas_prompt, read_ideas, ChapterDraftRequest, ChapterPlan,
};
use writercraft_core::desk::ChapterNotes;
use writercraft_narrative::SceneCard;

/// How much of the text before it a model gets to read.
const CONTEXT_WORDS: usize = 700;

const EVENTS: [&str; 8] = [
    "A vengeful ghost appears",
    "Somebody lies and is believed",
    "A stranger knows a name they should not know",
    "Something that was lost comes back",
    "A promise has to be broken",
    "The way out is cut off",
    "A message arrives too late",
    "Two people want the same thing",
];

const MOODS: [&str; 8] = [
    "deadly threat",
    "slow dread",
    "calm before something breaks",
    "suspicion between friends",
    "grief nobody mentions",
    "comic panic",
    "tenderness",
    "wonder",
];

/// Notes are written to the project after this pause in typing.
const PAUSE: Duration = Duration::from_millis(800);

fn blank_notes() -> ChapterNotes {
    ChapterNotes {
        words: 1200,
        ..Default::default()
    }
}

pub struct DraftPane {
    /// Notes on the chapter that is shown; kept in the project file.
    notes: ChapterNotes,
    /// When they were last changed, until they are written.
    noted: Option<Instant>,
    /// Go on with a chapter that has text already, instead of planning the one after it.
    go_on: bool,
    plan: Option<ChapterPlan>,
    ideas: Vec<String>,
    /// What a model or a search sent back, and what it was.
    answer: Option<(String, String)>,
    /// What was done to that text on the way.
    answer_note: String,
    /// Something has just arrived below the buttons: bring it into view.
    fresh: bool,
}

impl Default for DraftPane {
    fn default() -> Self {
        Self {
            notes: blank_notes(),
            noted: None,
            go_on: false,
            plan: None,
            ideas: Vec::new(),
            answer: None,
            answer_note: String::new(),
            fresh: false,
        }
    }
}

/// A scene card as one line for a model.
fn card_line(card: &SceneCard) -> String {
    [
        ("", &card.title),
        ("whose scene: ", &card.pov_character),
        ("wants: ", &card.dramatic_goal),
        ("in the way: ", &card.conflict_obstacle),
        ("ends with: ", &card.outcome_disaster),
    ]
    .into_iter()
    .filter(|(_, text)| !text.trim().is_empty())
    .map(|(name, text)| format!("{name}{}", text.trim()))
    .collect::<Vec<_>>()
    .join("; ")
}

/// A menu of suggestions. Returns the one that was clicked.
fn suggest(ui: &mut egui::Ui, name: &str, list: &[&'static str]) -> Option<&'static str> {
    let mut picked = None;
    ui.menu_button(name, |ui| {
        for text in list {
            if ui.button(*text).clicked() {
                picked = Some(*text);
                ui.close();
            }
        }
    });
    picked
}

fn add_to(field: &mut String, between: &str, text: &str) {
    let kept = field.trim_end().len();
    field.truncate(kept);
    if !field.is_empty() {
        field.push_str(between);
    }
    field.push_str(text);
}

impl Desk {
    /// The chapter on screen has a heading at most.
    pub(super) fn is_blank(&self) -> bool {
        self.current.is_some() && self.report.words == 0
    }

    /// Writes changed notes to the project file.
    pub(super) fn keep_notes(&mut self, sh: &mut Shared) {
        if self.draft.noted.take().is_none() {
            return;
        }
        let (Some(project), Some(name)) = (&mut sh.project, &self.current) else {
            return;
        };
        if self.draft.notes == blank_notes() {
            project.meta.notes.remove(name);
        } else {
            let notes = self.draft.notes.clone();
            project.meta.notes.insert(name.clone(), notes);
        }
        if let Err(e) = project.save_meta() {
            sh.warn(format!("The notes were not saved: {e}"));
        }
    }

    pub(super) fn keep_notes_after_pause(&mut self, ctx: &egui::Context, sh: &mut Shared) {
        if let Some(noted) = self.draft.noted {
            let rest = PAUSE.saturating_sub(noted.elapsed());
            if rest.is_zero() {
                self.keep_notes(sh);
            } else {
                ctx.request_repaint_after(rest);
            }
        }
    }

    /// Brings the notes of the current chapter into the "Write" tab.
    pub(super) fn load_notes(&mut self, sh: &Shared) {
        let saved = self.current.as_ref().zip(sh.project.as_ref());
        let saved = saved.and_then(|(name, p)| p.meta.notes.get(name));
        self.draft.notes = saved.cloned().unwrap_or_else(blank_notes);
    }

    /// Notes on "the chapter after this" move to that chapter once it is added.
    pub(super) fn take_notes_for_next(&mut self, sh: &Shared) -> Option<ChapterNotes> {
        let last = sh.project.as_ref()?.chapters.last() == self.current.as_ref();
        let planned = last && !self.is_blank() && !self.draft.go_on;
        if !planned || self.draft.notes == blank_notes() {
            return None;
        }
        self.draft.noted = Some(Instant::now());
        Some(std::mem::replace(&mut self.draft.notes, blank_notes()))
    }

    pub(super) fn set_notes(&mut self, notes: ChapterNotes) {
        self.draft.notes = notes;
        self.draft.noted = Some(Instant::now());
    }

    /// The nearest chapter before this one that has text: its title and the text.
    fn chapter_before(&self, sh: &Shared) -> Option<(String, String)> {
        let project = sh.project.as_ref()?;
        let current = self.current.as_ref()?;
        let at = project.chapters.iter().position(|c| c == current)?;
        project.chapters[..at].iter().rev().find_map(|name| {
            let text = match self.buffers.get(name) {
                Some(b) => b.text.clone(),
                None => project.read(name).ok()?.text,
            };
            let title = writercraft_core::desk::chapter_title(name, &text);
            (!ending(&text, 1).is_empty()).then_some((title, text))
        })
    }

    /// `words`: how much of the text before to quote; 1 is its last paragraph.
    fn request(&self, sh: &Shared, words: usize) -> ChapterDraftRequest {
        let this_one = self.is_blank() || self.draft.go_on;
        let (before, text) = if this_one {
            self.chapter_before(sh).unwrap_or_default()
        } else {
            (self.title(), self.text().to_string())
        };
        let claims = sh.engine.audit_claims(&before, &text);
        ChapterDraftRequest {
            book_title: sh
                .project
                .as_ref()
                .map(|p| p.meta.title.clone())
                .unwrap_or_default(),
            ending_excerpt: ending(&text, words),
            preceding_chapter_title: before,
            writer_hints: self.draft.notes.events.clone(),
            thesis: self.draft.notes.point.clone(),
            tone: self.draft.notes.mood.clone(),
            target_word_count: self.draft.notes.words,
            open_claims: claims.into_iter().map(|c| c.claim_text).collect(),
            chapter_title: if this_one {
                self.title()
            } else {
                String::new()
            },
            written_so_far: if this_one {
                ending(self.text(), words)
            } else {
                String::new()
            },
            scene_cards: sh
                .project
                .iter()
                .flat_map(|p| p.meta.scenes.iter().map(card_line))
                .collect(),
        }
    }

    /// What a model is sent for a draft.
    pub fn prompt(&self, sh: &Shared) -> String {
        drafting_prompt(&self.request(sh, CONTEXT_WORDS))
    }

    /// A job has ended: show its text here, or say why there is none.
    pub fn take(&mut self, done: Done, sh: &mut Shared) {
        match done.result {
            Ok(text) if done.title.starts_with("Advice") => {
                sh.say(format!("{}: {text}", done.title));
            }
            Ok(text) => {
                sh.say(format!("{} is ready", done.title));
                self.pane = Pane::Draft;
                self.draft.fresh = true;
                if done.title.starts_with("Ideas") {
                    let ideas = read_ideas(&text);
                    if !ideas.is_empty() {
                        self.draft.ideas = ideas;
                        return;
                    }
                }
                self.draft.answer = Some((done.title, text));
                self.draft.answer_note = done.note;
            }
            Err(e) => sh.warn(format!("{}: {e}", done.title)),
        }
    }

    pub(super) fn draft_pane(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        let title = self.title();
        if self.is_blank() {
            ui.label(style::dim(
                &p,
                format!("\"{title}\" is empty. Note what you know, or ask for ideas."),
            ));
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.draft.go_on, false, "The chapter after this");
                ui.selectable_value(&mut self.draft.go_on, true, "Go on with this one");
            });
        }
        ui.add_space(4.0);
        let before = self.draft.notes.clone();
        let d = &mut self.draft.notes;
        ui.horizontal(|ui| {
            ui.label("What happens or what is argued");
            if let Some(event) = suggest(ui, "Suggest events", &EVENTS) {
                add_to(&mut d.events, "\n", event);
            }
        });
        ui.add(
            TextEdit::multiline(&mut d.events)
                .desired_rows(4)
                .hint_text("One note per line, for example:\nA vengeful ghost appears")
                .desired_width(f32::INFINITY),
        )
        .accessible_name("What happens or what is argued");
        ui.horizontal(|ui| {
            ui.label("Mood and tone");
            if let Some(mood) = suggest(ui, "Suggest moods", &MOODS) {
                add_to(&mut d.mood, ", ", mood);
            }
        });
        ui.add(
            TextEdit::singleline(&mut d.mood)
                .hint_text("For example: an atmosphere of deadly threat")
                .desired_width(f32::INFINITY),
        )
        .accessible_name("Mood and tone");
        ui.label("The point of the chapter, in one sentence");
        ui.add(TextEdit::singleline(&mut d.point).desired_width(f32::INFINITY))
            .accessible_name("The point of the chapter");
        ui.horizontal(|ui| {
            ui.label("Length");
            ui.add(
                egui::DragValue::new(&mut d.words)
                    .range(100..=6000)
                    .speed(20.0)
                    .suffix(" words"),
            );
        });
        ui.add_space(6.0);
        ui.separator();
        self.model_buttons(ui, sh);
        if self.draft.notes != before {
            self.draft.noted = Some(Instant::now());
        }
        let arrived = !self.draft.ideas.is_empty() || self.draft.answer.is_some();
        if std::mem::take(&mut self.draft.fresh) && arrived {
            ui.scroll_to_cursor(Some(egui::Align::Min));
        }
        self.show_answer(ui, sh);
        self.show_ideas(ui, sh);
        self.show_plan(ui, sh);
    }

    fn model_buttons(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        if let Some(title) = sh.jobs.running() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("{title} ..."));
            });
            // Only the model can be stopped; a search has no such switch.
            let model = title.starts_with("Draft") || title.starts_with("Ideas");
            if model && ui.button("Stop").clicked() {
                sh.jobs.cancel();
            }
            return;
        }
        let model = sh.jobs.model.clone();
        ui.label(style::heading(&p, "Ask a machine").size(16.0));
        let where_to = if model.local {
            "runs on this computer"
        } else {
            "is an online service: the end of the text before, your scene cards and your notes \
             are sent to it"
        };
        ui.label(style::dim(&p, format!("{} {where_to}.", model.label)));
        let mut task = None;
        ui.horizontal_wrapped(|ui| {
            let ready = model.ready == Some(true);
            let why = match model.ready {
                None => "Still asking the model server",
                _ => "The model server does not answer or lacks this model",
            };
            if ui
                .add_enabled(ready, egui::Button::new("Give me three ideas"))
                .on_hover_text("Things that could happen, from your book and your notes")
                .on_disabled_hover_text(why)
                .clicked()
            {
                task = Some(Task::Ideas {
                    prompt: ideas_prompt(&self.request(sh, CONTEXT_WORDS)),
                });
            }
            if ui
                .add_enabled(ready, egui::Button::new("Write a rough draft"))
                .on_disabled_hover_text(why)
                .clicked()
            {
                task = Some(Task::Draft {
                    prompt: self.prompt(sh),
                });
            }
            if !ready && ui.button("Look again").clicked() {
                sh.jobs.check_model();
            }
            if ui.button("Copy the prompt").clicked() {
                ui.ctx().copy_text(self.prompt(sh));
                sh.say("Prompt copied");
            }
        });
        ui.add_space(6.0);
        ui.label(style::heading(&p, "Without a model").size(16.0));
        if ui
            .button("Make a plan")
            .on_hover_text("Turns your notes into a chapter outline with questions. No model.")
            .clicked()
        {
            self.draft.plan = Some(sh.engine.plan_next_chapter(&self.request(sh, 1)));
        }
        ui.add_space(6.0);
        ui.label(style::heading(&p, "Research").size(16.0));
        ui.label(style::dim(
            &p,
            "DeepSeek is an online service and costs a little. It gets your notes and the end of \
             the text before, or the file you pick.",
        ));
        ui.horizontal_wrapped(|ui| {
            if ui.button("Search the web and cite").clicked() {
                task = Some(Task::Research {
                    notes: self.draft.notes.events.clone(),
                    excerpt: self.request(sh, 1).ending_excerpt,
                });
            }
            if ui.button("Read a scan...").clicked() {
                task = rfd::FileDialog::new()
                    .set_title("Page to read. It will be sent to DeepSeek.")
                    .add_filter(
                        "Scans and documents",
                        &["pdf", "png", "jpg", "jpeg", "docx", "pptx"],
                    )
                    .pick_file()
                    .map(|path| Task::Ocr { path });
            }
        });
        if let Some(task) = task {
            if let Err(e) = sh.jobs.start(task, ui.ctx()) {
                sh.warn(e);
            }
        }
    }

    fn show_ideas(&mut self, ui: &mut egui::Ui, sh: &Shared) {
        if self.draft.ideas.is_empty() {
            return;
        }
        let mut used = None;
        ui.add_space(10.0);
        skin_card(ui, &sh.p, |ui| {
            ui.label(style::heading(&sh.p, "Three ideas").size(16.0));
            ui.label(style::dim(
                &sh.p,
                "\"Use this\" puts one into your notes, where you can change it.",
            ));
            for (i, idea) in self.draft.ideas.iter().enumerate() {
                ui.add_space(4.0);
                ui.label(idea);
                if ui.button("Use this").clicked() {
                    used = Some(i);
                }
            }
            ui.separator();
            if ui.button("Clear the ideas").clicked() {
                self.draft.ideas.clear();
            }
        });
        if let Some(i) = used {
            let idea = self.draft.ideas.remove(i);
            add_to(&mut self.draft.notes.events, "\n", &idea);
            self.draft.noted = Some(Instant::now());
        }
    }

    /// Adds text to the end of the chapter, without a second title.
    fn append(&mut self, text: &str) {
        let text = text.trim();
        let body = match text.split_once('\n') {
            Some((first, rest)) if first.starts_with("# ") && self.text().starts_with("# ") => rest,
            _ => text,
        };
        self.set_text(format!("{}\n\n{}\n", self.text().trim_end(), body.trim()));
    }

    fn show_plan(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let Some(plan) = self.draft.plan.clone() else {
            return;
        };
        ui.add_space(10.0);
        skin_card(ui, &sh.p.clone(), |ui| {
            markdown::show(ui, &mut sh.md, &plan.plan_markdown, 600.0);
            for gap in &plan.missing {
                ui.colored_label(sh.p.accent_warn, gap);
            }
            ui.horizontal(|ui| {
                if self.is_blank() {
                    if ui.button("Put the plan in this chapter").clicked() {
                        self.append(&plan.plan_markdown);
                        self.draft.plan = None;
                    }
                } else if ui.button("Start a chapter from it").clicked() {
                    // The plan has its own heading; the new file makes one from the title.
                    let body: Vec<&str> = plan
                        .plan_markdown
                        .lines()
                        .filter(|l| !l.starts_with("# "))
                        .collect();
                    self.add_chapter(sh, "Next chapter", &body.join("\n"));
                }
                if ui.button("Clear").clicked() {
                    self.draft.plan = None;
                }
            });
        });
    }

    fn show_answer(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let Some((title, mut text)) = self.draft.answer.take() else {
            return;
        };
        let mut keep = true;
        ui.add_space(10.0);
        skin_card(ui, &sh.p.clone(), |ui| {
            ui.label(style::heading(&sh.p, &title).size(16.0));
            ui.label(style::dim(
                &sh.p,
                "Machine text. Check every fact and name before you keep it.",
            ));
            if !self.draft.answer_note.is_empty() {
                ui.label(style::dim(&sh.p, &self.draft.answer_note));
            }
            ScrollArea::vertical()
                .id_salt("answer")
                .max_height(320.0)
                .show(ui, |ui| {
                    ui.add(
                        TextEdit::multiline(&mut text)
                            .font(egui::FontId::new(15.5, style::prose_family()))
                            .desired_width(f32::INFINITY),
                    )
                    .accessible_name("The answer");
                });
            ui.horizontal_wrapped(|ui| {
                if self.is_blank() || self.draft.go_on {
                    if ui.button("Put it in this chapter").clicked() {
                        self.append(&text);
                        keep = false;
                    }
                } else if ui.button("Append here").clicked() {
                    self.append(&text);
                }
                if ui.button("Add as a new chapter").clicked() {
                    self.add_chapter(sh, "Machine draft", &text);
                }
                if ui.button("Copy").clicked() {
                    ui.ctx().copy_text(text.clone());
                }
                if ui.button("Throw away").clicked() {
                    keep = false;
                }
            });
        });
        // Opening a chapter keeps the pane; the text stays until it is thrown away.
        if keep {
            self.draft.answer = Some((title, text));
        }
    }
}
