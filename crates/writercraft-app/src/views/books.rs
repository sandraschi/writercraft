//! Books on this computer: every folder with a `book.toml`, read side by side.

use crate::shared::{metric, plural, thousands, Load, Shared, View};
use crate::style;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, ScrollArea};
use std::path::{Path, PathBuf};
use writercraft_core::continuation::{ChapterDeepAnalysis, ContinuationScaffold};
use writercraft_core::fleet_book::{books_dir, FleetBookAuditor, FleetBookInspection};
use writercraft_core::fleet_harmonizer::{FleetHarmonizationReport, FleetHarmonizer};
use writercraft_core::WriterEngine;

struct Shelf {
    dir: PathBuf,
    books: Vec<FleetBookInspection>,
    corpus: FleetHarmonizationReport,
}

#[derive(Default)]
pub struct Books {
    shelf: Load<Option<Shelf>>,
    book: usize,
    /// None shows all books together.
    chapter: Option<usize>,
    all: bool,
    analysis: Option<(ChapterDeepAnalysis, ContinuationScaffold)>,
}

impl Books {
    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        if self.shelf.is_idle() {
            self.shelf.start(ui.ctx(), || {
                let dir = books_dir()?;
                Some(Shelf {
                    books: FleetBookAuditor::scan_fleet_books(&dir),
                    corpus: FleetHarmonizer::audit_fleet_corpus(&dir),
                    dir,
                })
            });
            self.analysis = None;
        }
        let mut again = false;
        let Some(shelf) = self.shelf.get() else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Reading the books ...");
                });
            });
            return;
        };
        let shelf = match shelf {
            Some(s) if !s.books.is_empty() => s,
            _ => {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add_space(30.0);
                    ui.label(style::heading(&p, "No books found"));
                    ui.label(
                        "A book here is a folder with a book.toml and a chapters folder. \
                         WriterCraft looks in the folders above the program. Set the \
                         environment variable WRITERCRAFT_BOOKS to name another place.",
                    );
                    again = ui.button("Look again").clicked();
                });
                if again {
                    self.shelf = Load::Idle;
                }
                return;
            }
        };
        let mut pick = None;
        egui::Panel::left("shelf")
            .default_size(300.0)
            .size_range(220.0..=460.0)
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.selectable_label(self.all, "All books").clicked() {
                        self.all = true;
                    }
                    again = ui.button("Read again").clicked();
                });
                ui.label(style::dim(&p, shelf.dir.display().to_string()));
                ui.separator();
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (b, book) in shelf.books.iter().enumerate() {
                            let open = b == self.book && !self.all;
                            let name = format!(
                                "{} ({})",
                                book.manifest.title,
                                thousands(book.total_words)
                            );
                            if ui.selectable_label(open, name).clicked() {
                                self.book = b;
                                self.all = false;
                                pick = Some(0);
                            }
                            if !open {
                                continue;
                            }
                            ui.indent(b, |ui| {
                                for (c, ch) in book.chapters.iter().enumerate() {
                                    let on = self.chapter == Some(c);
                                    let row = ui.add(
                                        egui::Button::selectable(on, ch.file_name.as_str())
                                            .right_text(style::dim(&p, thousands(ch.word_count)))
                                            .truncate()
                                            .min_size(egui::vec2(ui.available_width(), 24.0)),
                                    );
                                    if row.clicked() {
                                        pick = Some(c);
                                    }
                                }
                                for name in &book.missing_chapters {
                                    ui.colored_label(p.accent_warn, format!("{name} is missing"));
                                }
                            });
                        }
                    });
            });
        if !self.all && self.chapter.is_none() {
            pick = Some(0);
        }
        if let (Some(c), Some(book)) = (pick, shelf.books.get(self.book)) {
            self.chapter = Some(c);
            self.analysis = analyse(&sh.engine, book, c);
        }
        egui::CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if self.all {
                        corpus(ui, sh, &shelf.corpus);
                    } else if let (Some(book), Some((a, s))) =
                        (shelf.books.get(self.book), &self.analysis)
                    {
                        chapter(ui, sh, book, a, s);
                    }
                });
        });
        if again {
            self.shelf = Load::Idle;
            self.chapter = None;
        }
    }
}

fn analyse(
    engine: &WriterEngine,
    book: &FleetBookInspection,
    at: usize,
) -> Option<(ChapterDeepAnalysis, ContinuationScaffold)> {
    let name = &book.chapters.get(at)?.file_name;
    let text = engine
        .read_chapter_content(Path::new(&book.book_dir), name)
        .ok()?;
    let a = engine.analyze_chapter_deep(name, &text);
    let next = book.chapters.get(at + 1).map(|c| c.file_name.as_str());
    let s = engine.synthesize_continuation(&book.manifest.slug, &a, next);
    Some((a, s))
}

fn chapter(
    ui: &mut egui::Ui,
    sh: &mut Shared,
    book: &FleetBookInspection,
    a: &ChapterDeepAnalysis,
    s: &ContinuationScaffold,
) {
    let p = sh.p;
    ui.add_space(4.0);
    ui.label(style::heading(&p, &a.title));
    ui.label(style::dim(
        &p,
        format!("{}, {}", book.manifest.title, a.file_name),
    ));
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        metric(ui, &p, thousands(a.word_count), "words");
        metric(
            ui,
            &p,
            format!("{:.0}", a.readability.flesch_reading_ease),
            "reading ease",
        );
        metric(
            ui,
            &p,
            format!("{:.0} +/- {:.0}", a.mean_sentence_words, a.sentence_spread),
            "words per sentence",
        );
        metric(ui, &p, a.revision_findings.to_string(), "revision findings");
        metric(ui, &p, a.claims.len().to_string(), "open claims");
    });
    ui.add_space(6.0);
    if ui.button("Open this book on the desk").clicked() {
        sh.open = Some(PathBuf::from(&book.book_dir));
        sh.go = Some(View::Desk);
    }
    ui.add_space(12.0);
    if !a.claims.is_empty() {
        ui.label(style::heading(&p, "Open claims").size(16.0));
        for c in &a.claims {
            ui.label(format!("Line {}: {}", c.line_number, c.claim_text));
        }
        ui.add_space(12.0);
    }
    ui.label(style::heading(&p, "How it ends").size(16.0));
    skin_card(ui, &p, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            egui::RichText::new(&a.closing_excerpt)
                .size(16.0)
                .family(style::prose_family()),
        );
    });
    ui.add_space(12.0);
    ui.label(style::heading(&p, "Going on from here").size(16.0));
    if let Some(next) = &s.next_chapter_file {
        ui.label(style::dim(&p, format!("The next chapter is {next}.")));
    }
    for b in &s.beats {
        ui.label(format!("{}. {}", b.beat_number, b.title));
        ui.label(style::dim(&p, &b.objective));
    }
    if ui.button("Copy a drafting prompt").clicked() {
        ui.ctx().copy_text(s.multi_model_drafting_prompt.clone());
        sh.say("Prompt copied");
    }
}

fn corpus(ui: &mut egui::Ui, sh: &Shared, r: &FleetHarmonizationReport) {
    let p = sh.p;
    ui.label(style::heading(&p, "All books together"));
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        metric(ui, &p, r.total_books.to_string(), "books");
        metric(ui, &p, r.total_chapters.to_string(), "chapters");
        metric(ui, &p, thousands(r.total_word_count), "words");
        metric(ui, &p, thousands(r.total_open_claims), "open claims");
    });
    ui.add_space(12.0);
    ui.label(style::heading(&p, "Terms spelled more than one way").size(16.0));
    if r.term_variants.is_empty() {
        ui.label(style::dim(&p, "None found."));
    }
    egui::Grid::new("variants")
        .striped(true)
        .spacing([24.0, 5.0])
        .show(ui, |ui| {
            for v in r.term_variants.iter().take(40) {
                let open = v.hyphenated.replace('-', " ");
                let closed = v.hyphenated.replace('-', "");
                for (word, n) in [
                    (v.hyphenated.clone(), v.hyphenated_count),
                    (open, v.open_count),
                    (closed, v.closed_count),
                ] {
                    ui.label(if n == 0 {
                        String::new()
                    } else {
                        format!("{word} {n}")
                    });
                }
                ui.end_row();
            }
        });
    ui.add_space(14.0);
    ui.label(style::heading(&p, "Autonomy levels, as the books name them").size(16.0));
    for rung in &r.autonomy_ladder {
        let said: Vec<String> = rung
            .mentions
            .iter()
            .filter(|m| m.count > 0)
            .map(|m| format!("{} {}", m.book, m.count))
            .collect();
        ui.label(format!("L{}: {}", rung.level, rung.description));
        ui.label(style::dim(
            &p,
            if said.is_empty() {
                "not mentioned".to_string()
            } else {
                said.join(", ")
            },
        ));
    }
    ui.add_space(14.0);
    ui.label(style::heading(&p, "Open claims by book").size(16.0));
    for b in r.open_claims.iter().filter(|b| !b.claims.is_empty()) {
        ui.collapsing(
            format!("{}: {}", b.book, plural(b.claims.len(), "claim")),
            |ui| {
                for c in &b.claims {
                    ui.label(c);
                }
            },
        );
    }
}
