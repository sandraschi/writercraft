//! The writing desk: chapters on the left, the text in the middle, one tool on the right.

use super::desk_advice::AdvicePane;
use super::desk_compare::ComparePane;
use super::desk_dialogs::{sample, Dialog};
use super::desk_find::Find;
use super::desk_panes::{Pane, WordsPane};
use super::desk_write::DraftPane;
use crate::settings::Settings;
use crate::shared::{plural, thousands, Shared};
use crate::style::{self, Mark};
use craft_biz_ui::skins::skin_card;
use eframe::egui::{
    self,
    text::{CCursor, CCursorRange},
    Align, Frame, RichText, TextBuffer, TextEdit,
};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use writercraft_core::desk::{chapter_title, data_dir, Buffer, DeskError, Project, Version};
use writercraft_core::readability::{ReadabilityAudit, ReadabilityAuditor};
use writercraft_core::revision::{revise, FindingKind, RevisionReport};

/// Pause after the last key before the text is read again.
const REREAD: Duration = Duration::from_millis(400);

/// What to do once unsaved text has been dealt with.
#[derive(Debug, Clone, PartialEq)]
pub enum After {
    Open(PathBuf),
    New,
    Close,
    Quit,
}

#[derive(Default)]
pub struct Desk {
    /// Every chapter opened since the project was opened, saved or not.
    pub(super) buffers: BTreeMap<String, Buffer>,
    pub current: Option<String>,
    /// Title and word count of each chapter.
    pub counts: BTreeMap<String, (String, usize)>,
    words_at_start: usize,
    pub report: RevisionReport,
    pub readability: Option<ReadabilityAudit>,
    pub marks: Vec<Mark>,
    /// The text the marks belong to.
    pub(super) seen: String,
    pub(super) edited: Option<Instant>,
    pub selected: Option<usize>,
    pub(super) jump: Option<Range<usize>>,
    /// Text of the current chapter found in the crash store.
    recovered: Option<String>,
    pub pane: Pane,
    pub draft: DraftPane,
    pub words: WordsPane,
    pub compare: ComparePane,
    pub advice: AdvicePane,
    pub versions: Vec<Version>,
    pub preview: Option<(Version, String)>,
    pub only_text: bool,
    pub(super) dialog: Dialog,
    pub(super) find: Find,
    /// Set when the window may close.
    pub quit: bool,
}

pub fn editor_id(name: &str) -> egui::Id {
    egui::Id::unique(("editor", name))
}

impl Desk {
    pub fn unsaved(&self) -> bool {
        self.buffers.values().any(Buffer::is_dirty)
    }

    pub fn buffer(&self) -> Option<&Buffer> {
        self.buffers.get(self.current.as_ref()?)
    }

    pub fn text(&self) -> &str {
        self.buffer().map_or("", |b| b.text.as_str())
    }

    pub fn title(&self) -> String {
        self.buffer()
            .map(|b| chapter_title(&b.name, &b.text))
            .unwrap_or_default()
    }

    pub fn total_words(&self) -> usize {
        self.counts.values().map(|(_, n)| n).sum()
    }

    /// Does `after`, or asks first when text is unsaved.
    pub fn ask(&mut self, sh: &mut Shared, after: After) {
        if self.unsaved() {
            self.dialog = Dialog::Unsaved(after);
        } else {
            self.run(sh, after);
        }
    }

    pub(super) fn run(&mut self, sh: &mut Shared, after: After) {
        self.keep_notes(sh);
        match after {
            After::Open(dir) => self.open(sh, &dir),
            After::New => {
                self.dialog = Dialog::NewProject {
                    title: String::new(),
                    author: sh
                        .project
                        .as_ref()
                        .map(|p| p.meta.author.clone())
                        .unwrap_or_default(),
                    parent: None,
                }
            }
            After::Close => {
                self.forget();
                sh.project = None;
                sh.say("Project closed");
            }
            After::Quit => {
                self.buffers.clear();
                self.quit = true;
            }
        }
    }

    fn forget(&mut self) {
        *self = Desk {
            pane: self.pane,
            only_text: self.only_text,
            words: std::mem::take(&mut self.words),
            ..Default::default()
        };
    }

    /// Opens a project folder. Text of the project open before must be dealt with already.
    pub fn open(&mut self, sh: &mut Shared, dir: &Path) {
        self.keep_notes(sh);
        let project = match Project::open(dir, &data_dir()) {
            Ok(p) => p,
            Err(e) => return sh.warn(e.to_string()),
        };
        self.forget();
        for name in &project.chapters {
            if let Ok(b) = project.read(name) {
                let words = writercraft_core::text::Prose::read(&b.text).words.len();
                self.counts
                    .insert(name.clone(), (chapter_title(name, &b.text), words));
            }
        }
        self.words_at_start = self.total_words();
        sh.settings.remember(dir);
        let first = project.chapters.first().cloned();
        sh.say(format!(
            "{}: {}, {}",
            project.meta.title,
            plural(project.chapters.len(), "chapter"),
            plural(self.words_at_start, "word")
        ));
        sh.project = Some(project);
        if let Some(name) = first {
            self.show_chapter(sh, &name);
        }
    }

    pub fn show_chapter(&mut self, sh: &mut Shared, name: &str) {
        self.settle(sh);
        self.keep_notes(sh);
        let Some(project) = &sh.project else { return };
        if !self.buffers.contains_key(name) {
            match project.read(name) {
                Ok(b) => {
                    self.recovered = project.stashed(&b);
                    self.buffers.insert(name.to_string(), b);
                }
                Err(e) => return sh.warn(e.to_string()),
            }
        }
        self.current = Some(name.to_string());
        self.preview = None;
        self.load_notes(sh);
        self.reread(sh);
        // There is nothing to revise in an empty chapter.
        if self.is_blank() && self.pane == Pane::Revise {
            self.pane = Pane::Draft;
        }
        self.list_versions(sh);
    }

    /// Goes to a stretch of the current text and selects it.
    pub fn go_to(&mut self, range: Range<usize>) {
        self.jump = Some(range);
    }

    pub fn select(&mut self, sh: &Shared, index: usize) {
        if let Some(f) = self.report.findings.get(index) {
            self.selected = Some(index);
            self.jump = Some(f.start..f.end);
            self.remark(&sh.settings);
        }
    }

    /// The next or previous finding among the kinds that are switched on.
    pub fn step(&mut self, sh: &mut Shared, forward: bool) {
        let hidden = &sh.settings.hidden_kinds;
        let shown: Vec<usize> = (0..self.report.findings.len())
            .filter(|i| !hidden.contains(&self.report.findings[*i].kind))
            .collect();
        let at = self
            .selected
            .and_then(|s| shown.iter().position(|i| *i == s));
        let next = match (at, forward) {
            (None, true) => 0,
            (None, false) => shown.len().saturating_sub(1),
            (Some(i), true) => (i + 1) % shown.len().max(1),
            (Some(i), false) => (i + shown.len() - 1) % shown.len().max(1),
        };
        match shown.get(next) {
            Some(i) => self.select(sh, *i),
            None => sh.say("Nothing is marked in this chapter"),
        }
    }

    pub fn remark(&mut self, settings: &Settings) {
        let hidden: &[FindingKind] = if settings.marks {
            &settings.hidden_kinds
        } else {
            &FindingKind::ALL
        };
        self.marks = style::marks(&self.report.findings, hidden, self.selected);
        self.find_passages(settings);
    }

    fn reread(&mut self, sh: &Shared) {
        let Some(b) = self.current.as_ref().and_then(|n| self.buffers.get(n)) else {
            return;
        };
        self.report = revise(&b.text);
        self.readability = Some(ReadabilityAuditor::audit(&b.text));
        self.seen = b.text.clone();
        self.counts.insert(
            b.name.clone(),
            (chapter_title(&b.name, &b.text), self.report.words),
        );
        self.selected = None;
        self.edited = None;
        self.words.report = None;
        self.compare.result = None;
        self.remark(&sh.settings);
    }

    /// Reads the text again after a pause in typing and puts it aside against a crash.
    pub(super) fn settle(&mut self, sh: &mut Shared) {
        if self.edited.take().is_none() {
            return;
        }
        self.reread(sh);
        let stashed = match (&sh.project, self.buffer()) {
            (Some(p), Some(b)) if b.is_dirty() => p.stash(b),
            _ => Ok(()),
        };
        if let Err(e) = stashed {
            sh.warn(format!("The safety copy was not written: {e}"));
        }
    }

    /// Puts text into the current chapter as an edit. It is not saved.
    pub fn set_text(&mut self, text: String) {
        if let Some(b) = self
            .current
            .as_ref()
            .and_then(|name| self.buffers.get_mut(name))
        {
            b.text = text;
            self.edited = Some(Instant::now());
        }
    }

    fn list_versions(&mut self, sh: &Shared) {
        self.versions = match (&sh.project, &self.current) {
            (Some(p), Some(name)) => p.versions(name),
            _ => Vec::new(),
        };
    }

    fn save_one(&mut self, sh: &mut Shared, name: &str) -> bool {
        let (Some(project), Some(buffer)) = (&sh.project, self.buffers.get_mut(name)) else {
            return false;
        };
        if !buffer.is_dirty() {
            return true;
        }
        match project.save(buffer) {
            Ok(()) => {
                sh.say(format!("Saved {name}"));
                true
            }
            Err(DeskError::Conflict(_)) => {
                self.dialog = Dialog::Conflict(name.to_string());
                false
            }
            Err(e) => {
                sh.warn(e.to_string());
                false
            }
        }
    }

    pub fn save(&mut self, sh: &mut Shared) {
        self.settle(sh);
        let Some(name) = self.current.clone() else {
            return;
        };
        if self.buffer().is_some_and(|b| !b.is_dirty()) {
            return sh.say("Nothing has changed since the last save");
        }
        self.save_one(sh, &name);
        self.list_versions(sh);
    }

    /// Saves every changed chapter. False when one could not be saved.
    pub fn save_all(&mut self, sh: &mut Shared) -> bool {
        self.settle(sh);
        let names: Vec<String> = self.buffers.keys().cloned().collect();
        let mut saved = 0;
        for name in names {
            let dirty = self.buffers.get(&name).is_some_and(Buffer::is_dirty);
            if dirty && !self.save_one(sh, &name) {
                return false;
            }
            saved += usize::from(dirty);
        }
        self.list_versions(sh);
        sh.say(format!("Saved {}", plural(saved, "chapter")));
        true
    }

    pub fn new_chapter(&mut self, title: &str) {
        self.dialog = Dialog::NewChapter(title.to_string());
    }

    /// Adds a chapter with this text under its heading. The text is not saved yet.
    pub fn add_chapter(&mut self, sh: &mut Shared, title: &str, text: &str) {
        let notes = self.take_notes_for_next(sh);
        let Some(project) = &mut sh.project else {
            return;
        };
        match project.add_chapter(title) {
            Ok(name) => {
                self.counts.insert(name.clone(), (title.to_string(), 0));
                self.show_chapter(sh, &name);
                if let Some(notes) = notes {
                    self.set_notes(notes);
                }
                if !text.is_empty() {
                    self.set_text(format!("{}{}\n", self.text(), text.trim()));
                }
            }
            Err(e) => {
                if let Some(notes) = notes {
                    self.set_notes(notes);
                }
                sh.warn(e.to_string());
            }
        }
    }

    /// Text of the whole book as it stands on the desk, saved or not.
    pub fn whole_book(&self, sh: &Shared) -> Vec<(String, String)> {
        let Some(project) = &sh.project else {
            return Vec::new();
        };
        let text = |name: &String| match self.buffers.get(name) {
            Some(b) => Some(b.text.clone()),
            None => project.read(name).ok().map(|b| b.text),
        };
        project
            .chapters
            .iter()
            .filter_map(|n| Some((n.clone(), text(n)?)))
            .collect()
    }

    pub fn open_find(&mut self) {
        self.find.open = true;
        self.find.focus = true;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        if let Some(edited) = self.edited {
            let rest = REREAD.saturating_sub(edited.elapsed());
            if rest.is_zero() {
                self.settle(sh);
            } else {
                ui.ctx().request_repaint_after(rest);
            }
        }
        self.keep_notes_after_pause(ui.ctx(), sh);
        if sh.project.is_none() {
            return self.start_page(ui, sh);
        }
        if !self.only_text {
            egui::Panel::left("chapters")
                .default_size(250.0)
                .size_range(190.0..=420.0)
                .show(ui, |ui| self.chapter_list(ui, sh));
            egui::Panel::right("desk_pane")
                .default_size(370.0)
                .size_range(300.0..=620.0)
                .show(ui, |ui| self.pane_ui(ui, sh));
            egui::Panel::bottom("rhythm")
                .exact_size(64.0)
                .show(ui, |ui| self.rhythm(ui, sh));
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(sh.p.card_fill))
            .show(ui, |ui| {
                self.find_bar(ui, sh);
                self.recovery(ui, sh);
                self.editor(ui, sh);
            });
    }

    fn start_page(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.16);
                ui.label(
                    RichText::new("No project is open")
                        .size(30.0)
                        .family(style::prose_family())
                        .color(p.text_primary),
                );
                ui.add_space(8.0);
                ui.label(style::dim(
                    &p,
                    "A project is a folder of Markdown files, one per chapter.",
                ));
                ui.add_space(18.0);

                skin_card(ui, &p, |ui| {
                    ui.set_width(520.0);
                    ui.horizontal(|ui| {
                        if ui.button("New project").clicked() {
                            self.ask(sh, After::New);
                        }
                        if ui.button("Open a folder").clicked() {
                            self.pick_folder(sh);
                        }
                        if ui.button("Open the sample").clicked() {
                            sh.open = sample(sh);
                        }
                    });
                    if !sh.settings.recent.is_empty() {
                        ui.add_space(10.0);
                        ui.label(style::dim(&p, "Opened before"));
                        for dir in sh.settings.recent.clone() {
                            if ui.link(dir.display().to_string()).clicked() {
                                sh.open = Some(dir);
                            }
                        }
                    }
                });
            });
        });
    }

    pub fn pick_folder(&mut self, sh: &mut Shared) {
        if let Some(dir) = rfd::FileDialog::new()
            .set_title("Open a folder of Markdown chapters")
            .pick_folder()
        {
            self.ask(sh, After::Open(dir));
        }
    }

    fn chapter_list(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        let total = self.total_words();
        let Some(project) = &mut sh.project else {
            return;
        };
        ui.add_space(8.0);
        ui.label(
            RichText::new(&project.meta.title)
                .size(21.0)
                .family(style::prose_family())
                .color(p.text_primary),
        );
        if !project.meta.author.is_empty() {
            ui.label(style::dim(&p, format!("by {}", project.meta.author)));
        }
        ui.add_space(6.0);
        let target = project.meta.target_words;
        if target > 0 {
            ui.add(
                egui::ProgressBar::new(total as f32 / target as f32)
                    .desired_height(6.0)
                    .fill(p.accent_a),
            );
        }
        let mut meta_failed = None;
        ui.horizontal(|ui| {
            ui.label(style::dim(&p, format!("{} of", thousands(total))));
            let mut goal = target;
            let drag = ui
                .add(
                    egui::DragValue::new(&mut goal)
                        .speed(500.0)
                        .range(0..=2_000_000)
                        .custom_formatter(|n, _| match n as usize {
                            0 => "no target".into(),
                            n => plural(n, "word"),
                        }),
                )
                .on_hover_text("Words the finished book should have. Drag, or click and type.");
            if drag.changed() {
                project.meta.target_words = goal;
            }
            if drag.drag_stopped() || drag.lost_focus() {
                meta_failed = project.save_meta().err();
            }
        });
        ui.add_space(8.0);
        ui.separator();
        let chapters = project.chapters.clone();
        if let Some(e) = meta_failed {
            sh.warn(e.to_string());
        }
        let mut show = None;
        let mut shift = None;
        let footer = 38.0;
        egui::ScrollArea::vertical()
            .max_height((ui.available_height() - footer).max(60.0))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (i, name) in chapters.iter().enumerate() {
                    let (title, words) = self.counts.get(name).cloned().unwrap_or_default();
                    let dirty = self.buffers.get(name).is_some_and(Buffer::is_dirty);
                    let on = self.current.as_deref() == Some(name);
                    let label = if dirty { format!("{title} *") } else { title };
                    let row = ui.add(
                        egui::Button::selectable(on, RichText::new(label).size(15.0))
                            .right_text(style::dim(&p, thousands(words)))
                            .truncate()
                            .min_size(egui::vec2(ui.available_width(), 30.0)),
                    );
                    if row.clicked() {
                        show = Some(name.clone());
                    }
                    let tip = if dirty {
                        format!("{name}, not saved yet")
                    } else {
                        name.clone()
                    };
                    row.on_hover_text(tip).context_menu(|ui| {
                        if ui.button("Move up").clicked() {
                            shift = Some((i, false));
                            ui.close();
                        }
                        if ui.button("Move down").clicked() {
                            shift = Some((i, true));
                            ui.close();
                        }
                    });
                }
            });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button("Add chapter").clicked() {
                self.new_chapter("");
            }
            let at = chapters
                .iter()
                .position(|n| Some(n) == self.current.as_ref());
            if let Some(at) = at {
                if ui
                    .add_enabled(at > 0, egui::Button::new("Up"))
                    .on_hover_text("Move this chapter one place up")
                    .clicked()
                {
                    shift = Some((at, false));
                }
                if ui
                    .add_enabled(at + 1 < chapters.len(), egui::Button::new("Down"))
                    .on_hover_text("Move this chapter one place down")
                    .clicked()
                {
                    shift = Some((at, true));
                }
            }
        });
        if let Some((i, down)) = shift {
            let moved = sh.project.as_mut().map(|p| p.move_chapter(i, down));
            if let Some(Err(e)) = moved {
                sh.warn(e.to_string());
            }
        }
        if let Some(name) = show {
            self.show_chapter(sh, &name);
        }
    }

    fn rhythm(&mut self, ui: &mut egui::Ui, sh: &Shared) {
        let r = &self.report;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.label(style::dim(&sh.p, plural(r.words, "word")));
            ui.label(style::dim(&sh.p, plural(r.sentences, "sentence")));
            if r.sentences > 1 {
                ui.label(style::dim(
                    &sh.p,
                    format!(
                        "{:.0} words each on average, give or take {:.0}",
                        r.mean_sentence, r.sentence_spread
                    ),
                ));
                ui.label(style::dim(
                    &sh.p,
                    format!("{:.0}% in quotation marks", r.dialogue_share * 100.0),
                ));
            }
        });
        if let Some(at) = style::rhythm_strip(ui, &sh.p, &r.rhythm, 34.0) {
            self.jump = Some(at..at);
        }
    }

    fn recovery(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let Some(text) = self.recovered.clone() else {
            return;
        };
        let p = sh.p;
        ui.add_space(8.0);
        skin_card(ui, &p, |ui| {
            ui.colored_label(
                p.accent_warn,
                "WriterCraft stopped before this chapter was saved. The unsaved text is still here.",
            );
            ui.horizontal(|ui| {
                if ui.button("Bring the unsaved text back").clicked() {
                    self.set_text(text);
                    self.recovered = None;
                }
                if ui.button("Keep the saved text").clicked() {
                    if let (Some(p), Some(name)) = (&sh.project, &self.current) {
                        p.drop_stash(name);
                    }
                    self.recovered = None;
                }
            });
        });
    }

    fn editor(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let Some(name) = self.current.clone() else {
            return;
        };
        let Some(buffer) = self.buffers.get_mut(&name) else {
            return;
        };
        let (p, size) = (sh.p, sh.settings.prose_size);
        let (marks, seen) = (&self.marks, &self.seen);
        let mut layouter = |ui: &egui::Ui, buf: &dyn TextBuffer, wrap: f32| {
            let text = buf.as_str();
            let job = if text == seen {
                style::editor_job(text, marks, &p, size, wrap)
            } else {
                let moved = style::shift_marks(marks, seen, text);
                style::editor_job(text, &moved, &p, size, wrap)
            };
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let jump = self.jump.take();
        let column = (size * 34.0).min(ui.available_width() - 48.0).max(200.0);
        let changed = egui::ScrollArea::vertical()
            .id_salt(("page", &name))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(28.0);
                    let out = TextEdit::multiline(&mut buffer.text)
                        .id(editor_id(&name))
                        .frame(Frame::NONE)
                        .desired_width(column)
                        .desired_rows(20)
                        .hint_text("Write here")
                        .interactive(self.recovered.is_none())
                        .layouter(&mut layouter)
                        .show(ui);
                    out.response
                        .response
                        .clone()
                        .accessible_name("Chapter text");
                    ui.add_space(160.0);
                    if let Some(range) = jump {
                        let chars =
                            |at: usize| buffer.text.get(..at).map_or(0, |t| t.chars().count());
                        let (a, b) = (
                            CCursor::new(chars(range.start)),
                            CCursor::new(chars(range.end)),
                        );
                        let spot = out.galley.pos_from_cursor(a);
                        ui.scroll_to_rect(
                            spot.translate(out.galley_pos.to_vec2()),
                            Some(Align::Center),
                        );
                        let mut state = out.state;
                        state.cursor.set_char_range(Some(CCursorRange::two(a, b)));
                        state.store(ui.ctx(), editor_id(&name));
                        ui.memory_mut(|m| m.request_focus(editor_id(&name)));
                    }
                    out.response.response.changed()
                })
                .inner
            })
            .inner;
        if changed {
            self.marks = style::shift_marks(&self.marks, &self.seen, &buffer.text);
            self.seen = buffer.text.clone();
            self.selected = None;
            self.edited = Some(Instant::now());
        }
    }

    pub fn status(&self) -> Option<String> {
        let b = self.buffer()?;
        let state = if b.is_dirty() { "not saved" } else { "saved" };
        let today = self.total_words() as i64 - self.words_at_start as i64;
        Some(format!(
            "{} | {state} | {} in the book | {today:+} since opening",
            b.name,
            plural(self.total_words(), "word")
        ))
    }
}
