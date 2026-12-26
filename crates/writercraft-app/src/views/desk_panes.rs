//! The tools on the right of the desk: revision, next chapter, word frequency, versions.

use super::desk::Desk;
use super::desk_find::find_all;
use crate::jobs::{Done, Task};
use crate::shared::{metric, plural, thousands, Shared};
use crate::style;
use craft_biz_ui::markdown;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, vec2, RichText, ScrollArea, TextEdit};
use writercraft_core::companion::{ChapterDraftRequest, ChapterPlan};
use writercraft_core::revision::FindingKind;
use writercraft_core::wordfreq::WordFreqReport;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Revise,
    Draft,
    Words,
    Versions,
}

impl Pane {
    const ALL: [Pane; 4] = [Self::Revise, Self::Draft, Self::Words, Self::Versions];
    fn label(self) -> &'static str {
        match self {
            Self::Revise => "Revise",
            Self::Draft => "Next chapter",
            Self::Words => "Words",
            Self::Versions => "Versions",
        }
    }
    pub fn from_id(id: &str) -> Option<Pane> {
        Some(match id {
            "revise" => Self::Revise,
            "draft" => Self::Draft,
            "words" => Self::Words,
            "versions" => Self::Versions,
            _ => return None,
        })
    }
}

pub struct DraftPane {
    hints: String,
    thesis: String,
    tone: String,
    words: usize,
    plan: Option<ChapterPlan>,
    /// What a model or a search sent back, and what it was.
    answer: Option<(String, String)>,
}

impl Default for DraftPane {
    fn default() -> Self {
        Self {
            hints: String::new(),
            thesis: String::new(),
            tone: String::new(),
            words: 1200,
            plan: None,
            answer: None,
        }
    }
}

pub struct WordsPane {
    pub report: Option<WordFreqReport>,
    ignore_case: bool,
    skip_function_words: bool,
    filter: String,
    /// The word last clicked and how often; clicking again goes to its next place.
    at: (String, usize),
}

impl Default for WordsPane {
    fn default() -> Self {
        Self {
            report: None,
            ignore_case: true,
            skip_function_words: true,
            filter: String::new(),
            at: Default::default(),
        }
    }
}

impl Desk {
    pub(super) fn pane_ui(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for pane in Pane::ALL {
                if ui
                    .selectable_label(self.pane == pane, pane.label())
                    .clicked()
                {
                    self.pane = pane;
                }
            }
        });
        ui.separator();
        match self.pane {
            Pane::Revise => self.revise_pane(ui, sh),
            Pane::Draft => {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.draft_pane(ui, sh));
            }
            Pane::Words => self.words_pane(ui, sh),
            Pane::Versions => self.versions_pane(ui, sh),
        }
    }

    fn revise_pane(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        if let Some(r) = &self.readability {
            ui.horizontal_wrapped(|ui| {
                metric(
                    ui,
                    &p,
                    format!("{:.0}", r.flesch_reading_ease),
                    "reading ease",
                );
                metric(
                    ui,
                    &p,
                    format!("{:.1}", r.flesch_kincaid_grade),
                    "school grade",
                );
                metric(ui, &p, self.report.findings.len().to_string(), "findings");
            })
            .response
            .on_hover_text(
                "Reading ease (Flesch): 60 to 70 is plain English, lower is harder. School grade \
                 (Flesch-Kincaid): years of American schooling needed. Both were made for \
                 English and count only sentence and word length.",
            );
        }
        ui.label(style::dim(
            &p,
            "A mark is a question, not a mistake. Tick the kinds you want to see.",
        ));
        ui.add_space(4.0);
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            for kind in FindingKind::ALL {
                let n = self.report.count(kind);
                let hidden = sh.settings.hidden_kinds.contains(&kind);
                let mut on = !hidden;
                let color = if n == 0 {
                    p.text_secondary
                } else {
                    style::kind_color(&p, kind)
                };
                let text = RichText::new(format!("{} {n}", kind.label()))
                    .size(13.0)
                    .color(color);
                if ui
                    .checkbox(&mut on, text)
                    .on_hover_text(kind.about())
                    .changed()
                {
                    changed = true;
                    if on {
                        sh.settings.hidden_kinds.retain(|k| *k != kind);
                    } else {
                        sh.settings.hidden_kinds.push(kind);
                    }
                }
            }
        });
        if changed {
            self.remark(&sh.settings);
        }
        ui.separator();
        let mut pick = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut shown = 0;
                for (i, f) in self.report.findings.iter().enumerate() {
                    if sh.settings.hidden_kinds.contains(&f.kind) {
                        continue;
                    }
                    shown += 1;
                    let on = self.selected == Some(i);
                    let color = style::kind_color(&p, f.kind);
                    let quote: String = f.text.chars().take(90).collect();
                    let row = egui::Frame::new()
                        .fill(if on {
                            color.gamma_multiply(0.18)
                        } else {
                            egui::Color32::TRANSPARENT
                        })
                        .corner_radius(5.0)
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(
                                RichText::new(quote)
                                    .size(15.5)
                                    .family(style::prose_family())
                                    .color(p.text_primary),
                            );
                            ui.label(
                                RichText::new(format!("{}, line {}", f.kind.label(), f.line))
                                    .size(12.0)
                                    .color(color),
                            );
                            ui.label(style::dim(&p, &f.note));
                        })
                        .response
                        .interact(egui::Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if row.clicked() {
                        pick = Some(i);
                    }
                }
                if shown == 0 {
                    ui.add_space(20.0);
                    ui.label(style::dim(&p, "Nothing marked in this chapter."));
                }
            });
        if let Some(i) = pick {
            self.select(sh, i);
        }
    }

    fn request(&self, sh: &Shared) -> ChapterDraftRequest {
        let name = self.current.as_deref().unwrap_or_default();
        let chapter = sh.engine.analyze_chapter_deep(name, self.text());
        ChapterDraftRequest {
            book_title: sh
                .project
                .as_ref()
                .map(|p| p.meta.title.clone())
                .unwrap_or_default(),
            preceding_chapter_title: chapter.title,
            ending_excerpt: chapter.closing_excerpt,
            writer_hints: self.draft.hints.clone(),
            thesis: self.draft.thesis.clone(),
            tone: self.draft.tone.clone(),
            target_word_count: self.draft.words,
            open_claims: chapter.claims.into_iter().map(|c| c.claim_text).collect(),
        }
    }

    /// A job has ended: show its text here, or say why there is none.
    pub fn take(&mut self, done: Done, sh: &mut Shared) {
        match done.result {
            Ok(text) => {
                sh.say(format!("{} is ready", done.title));
                self.draft.answer = Some((done.title, text));
                self.pane = Pane::Draft;
            }
            Err(e) => sh.warn(format!("{}: {e}", done.title)),
        }
    }

    fn draft_pane(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        ui.label(style::dim(
            &p,
            format!("Follows \"{}\". One note per line.", self.title()),
        ));
        ui.add_space(4.0);
        let d = &mut self.draft;
        ui.label("What happens or what is argued");
        ui.add(
            TextEdit::multiline(&mut d.hints)
                .desired_rows(5)
                .desired_width(f32::INFINITY),
        )
        .accessible_name("What happens or what is argued");
        ui.label("The point of the chapter, in one sentence");
        ui.add(TextEdit::singleline(&mut d.thesis).desired_width(f32::INFINITY))
            .accessible_name("The point of the chapter");
        ui.horizontal(|ui| {
            ui.label("Tone");
            ui.add(TextEdit::singleline(&mut d.tone).desired_width(150.0))
                .accessible_name("Tone");
            ui.add(
                egui::DragValue::new(&mut d.words)
                    .range(100..=6000)
                    .speed(20.0)
                    .suffix(" words"),
            );
        });
        ui.add_space(6.0);
        if ui
            .button("Make a plan")
            .on_hover_text("Turns your notes into a chapter outline with questions. No model.")
            .clicked()
        {
            let plan = sh.engine.plan_next_chapter(&self.request(sh));
            self.draft.plan = Some(plan);
        }
        ui.add_space(10.0);
        ui.separator();
        self.model_buttons(ui, sh);
        self.show_plan(ui, sh);
        self.show_answer(ui, sh);
    }

    fn model_buttons(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        if let Some(title) = sh.jobs.running() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("{title} ..."));
            });
            // Only the draft can be stopped; a search has no such switch.
            if title.starts_with("Draft") && ui.button("Stop").clicked() {
                sh.jobs.cancel();
            }
            return;
        }
        let model = sh.jobs.model.clone();
        ui.label(style::heading(&p, "Ask a machine").size(16.0));
        let where_to = if model.local {
            "runs on this computer".to_string()
        } else {
            "is an online service: the end of this chapter and your notes are sent to it"
                .to_string()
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
                .add_enabled(ready, egui::Button::new("Write a rough draft"))
                .on_disabled_hover_text(why)
                .clicked()
            {
                task = Some(Task::Draft {
                    prompt: writercraft_core::companion::drafting_prompt(&self.request(sh)),
                });
            }
            if !ready && ui.button("Look again").clicked() {
                sh.jobs.check_model();
            }
            if ui.button("Copy the prompt").clicked() {
                ui.ctx()
                    .copy_text(writercraft_core::companion::drafting_prompt(
                        &self.request(sh),
                    ));
                sh.say("Prompt copied");
            }
        });
        ui.add_space(6.0);
        ui.label(style::dim(
            &p,
            "DeepSeek is an online service and costs a little. It gets your notes and the end of \
             the chapter, or the file you pick.",
        ));
        ui.horizontal_wrapped(|ui| {
            if ui.button("Search the web and cite").clicked() {
                task = Some(Task::Research {
                    notes: self.draft.hints.clone(),
                    excerpt: self.request(sh).ending_excerpt,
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
                if ui.button("Start a chapter from it").clicked() {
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
                if ui.button("Add as a new chapter").clicked() {
                    self.add_chapter(sh, "Machine draft", &text);
                }
                if ui.button("Append here").clicked() {
                    self.set_text(format!("{}\n\n{}\n", self.text().trim_end(), text.trim()));
                }
                if ui.button("Copy").clicked() {
                    ui.ctx().copy_text(text.clone());
                }
                keep = !ui.button("Throw away").clicked();
            });
        });
        // Opening a chapter keeps the pane; the text stays until it is thrown away.
        if keep {
            self.draft.answer = Some((title, text));
        }
    }

    fn words_pane(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        let w = &mut self.words;
        let a = ui.checkbox(&mut w.ignore_case, "Ignore case").changed();
        let b = ui
            .checkbox(&mut w.skip_function_words, "Leave out function words")
            .changed();
        if a || b {
            w.report = None;
        }
        if w.report.is_none() {
            let (case, skip) = (w.ignore_case, w.skip_function_words);
            let report = sh.engine.word_frequency(self.text(), 400, case, skip, None);
            self.words.report = Some(report);
        }
        ui.horizontal(|ui| {
            ui.label("Filter");
            ui.add(TextEdit::singleline(&mut self.words.filter).desired_width(160.0))
                .accessible_name("Filter the words");
        });
        let Some(report) = &self.words.report else {
            return;
        };
        ui.label(style::dim(
            &p,
            format!(
                "{} in all, {} counted, {} different",
                plural(report.total_tokens, "word"),
                thousands(report.counted_tokens),
                thousands(report.unique_words)
            ),
        ));
        ui.separator();
        let needle = self.words.filter.trim().to_lowercase();
        let most = report.top.first().map_or(1, |r| r.count.max(1)) as f32;
        let rows: Vec<_> = report
            .top
            .iter()
            .filter(|r| r.word.to_lowercase().contains(&needle))
            .collect();
        let mut pick = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, 24.0, rows.len(), |ui, range| {
                for row in &rows[range] {
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized([130.0, 22.0], egui::Button::new(&row.word).truncate())
                            .on_hover_text("Go to the next place it stands")
                            .clicked()
                        {
                            pick = Some(row.word.clone());
                        }
                        let (rect, _) = ui.allocate_exact_size(
                            vec2((ui.available_width() - 60.0).max(20.0), 10.0),
                            egui::Sense::hover(),
                        );
                        let mut bar = rect;
                        bar.set_width((rect.width() * row.count as f32 / most).max(2.0));
                        ui.painter().rect_filled(rect, 3.0, p.canvas);
                        ui.painter().rect_filled(bar, 3.0, p.accent_a);
                        ui.label(row.count.to_string());
                    });
                }
            });
        if let Some(word) = pick {
            let text = self.text();
            let part = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            let places: Vec<_> = find_all(text, &word)
                .into_iter()
                .filter(|r| {
                    !part(text[..r.start].chars().next_back())
                        && !part(text[r.end..].chars().next())
                })
                .collect();
            let n = if self.words.at.0 == word {
                self.words.at.1 + 1
            } else {
                0
            };
            if let Some(r) = places.get(n % places.len().max(1)) {
                self.go_to(r.clone());
            }
            self.words.at = (word, n);
        }
    }

    fn versions_pane(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        ui.label(style::dim(
            &p,
            "Each save keeps the text it replaces, up to 100 per chapter.",
        ));
        if self.versions.is_empty() {
            ui.add_space(16.0);
            ui.label(style::dim(&p, "No earlier version of this chapter yet."));
            return;
        }
        ui.separator();
        let height = if self.preview.is_some() {
            150.0
        } else {
            f32::INFINITY
        };
        let mut pick = None;
        ScrollArea::vertical()
            .id_salt("versions")
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for v in &self.versions {
                    let on = self.preview.as_ref().is_some_and(|(s, _)| s.path == v.path);
                    if ui.selectable_label(on, &v.when).clicked() {
                        pick = Some(v.clone());
                    }
                }
            });
        if let (Some(v), Some(project)) = (pick, &sh.project) {
            match project.read_version(&v) {
                Ok(text) => self.preview = Some((v, text)),
                Err(e) => sh.warn(e.to_string()),
            }
        }
        let Some((version, text)) = self.preview.clone() else {
            return;
        };
        ui.separator();
        let now = self.report.words as i64;
        let then = writercraft_core::text::Prose::read(&text).words.len();
        ui.label(style::dim(
            &p,
            format!(
                "{}, {:+} against the text now",
                plural(then, "word"),
                then as i64 - now
            ),
        ));
        if ui.button("Put this version back").clicked() {
            self.set_text(text.clone());
            sh.say(format!(
                "Text of {} is back on the desk. Save to keep it.",
                version.when
            ));
        }
        ScrollArea::vertical()
            .id_salt("version_text")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(
                    RichText::new(text)
                        .size(15.0)
                        .family(style::prose_family())
                        .color(p.text_primary),
                );
            });
    }
}
