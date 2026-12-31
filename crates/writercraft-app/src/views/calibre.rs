//! Calibre: search the libraries on this computer. They are opened read-only.

use crate::shared::{plural, thousands, Load, Shared, View};
use crate::style;
use craft_biz_ui::skins::skin_card;
use eframe::egui::{self, Key, RichText, ScrollArea, TextEdit};
use std::path::PathBuf;
use writercraft_core::calibre::{CalibreBook, CalibreConnector, CalibreLibraryInfo};
use writercraft_narrative::SceneCard;

const LIMIT: usize = 60;

#[derive(Default)]
pub struct Calibre {
    pub libraries: Load<Vec<CalibreLibraryInfo>>,
    library: usize,
    query: String,
    found: Load<Result<Vec<CalibreBook>, String>>,
    book: usize,
    /// A card for the corkboard, picked up by the app.
    pub card: Option<SceneCard>,
}

/// A BibTeX entry with what Calibre knows. A missing year is left out, never guessed.
fn bibtex(book: &CalibreBook) -> String {
    let key: String = book
        .title
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(16)
        .collect();
    // Calibre writes the year 101 when it does not know the date.
    let year = book
        .pubdate
        .as_deref()
        .and_then(|d| d.get(..4))
        .filter(|y| y.parse::<u32>().is_ok_and(|y| y > 1000))
        .map(|y| format!(",\n  year = {{{y}}}"))
        .unwrap_or_default();
    format!(
        "\n@book{{{key},\n  title = {{{}}},\n  author = {{{}}}{year}\n}}\n",
        book.title,
        book.authors.join(" and ")
    )
}

/// The blurb without its HTML tags.
fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in html.replace("</p>", "\n\n").replace("<br", "\n<br").chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    for (code, text) in [
        ("&nbsp;", " "),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&amp;", "&"),
    ] {
        out = out.replace(code, text);
    }
    out.trim().to_string()
}

impl Calibre {
    pub fn look(&mut self, ctx: &egui::Context) {
        if self.libraries.is_idle() {
            self.libraries
                .start(ctx, CalibreConnector::discover_libraries);
        }
    }

    pub fn count(&mut self) -> Option<usize> {
        self.libraries.get().map(Vec::len)
    }

    fn search(&mut self, ctx: &egui::Context) {
        let at = self.library;
        let Some(dir) = self
            .libraries
            .get()
            .and_then(|l| l.get(at))
            .map(|l| PathBuf::from(&l.path))
        else {
            return;
        };
        let query = self.query.trim().to_string();
        self.book = 0;
        self.found.start(ctx, move || {
            CalibreConnector::search_books(&dir, &query, LIMIT)
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        self.look(ui.ctx());
        let Some(libraries) = self.libraries.get().cloned() else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Looking for Calibre libraries ...");
                });
            });
            return;
        };
        if libraries.is_empty() {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_space(30.0);
                ui.label(style::heading(&p, "No Calibre library found"));
                ui.label(
                    "WriterCraft reads the library list of Calibre itself. Start Calibre once, \
                     then look again.",
                );
                if ui.button("Look again").clicked() {
                    self.libraries = Load::Idle;
                }
            });
            return;
        }
        let mut search = self.found.is_idle();
        egui::Panel::top("calibre_bar").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let name =
                    |l: &CalibreLibraryInfo| format!("{} ({})", l.name, thousands(l.total_books));
                egui::ComboBox::from_id_salt("library")
                    .width(240.0)
                    .selected_text(libraries.get(self.library).map(name).unwrap_or_default())
                    .show_ui(ui, |ui| {
                        for (i, l) in libraries.iter().enumerate() {
                            search |= ui.selectable_value(&mut self.library, i, name(l)).clicked();
                        }
                    })
                    .response
                    .accessible_name("Calibre library");
                let field = ui
                    .add(
                        TextEdit::singleline(&mut self.query)
                            .hint_text("Title, author, tag or series")
                            .desired_width(300.0),
                    )
                    .accessible_name("Search the library");
                search |= field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                search |= ui.button("Search").clicked();
                ui.label(style::dim(&p, "The library is only read, never changed."));
            });
            ui.add_space(6.0);
        });
        if search {
            self.search(ui.ctx());
        }
        let books = match self.found.get() {
            None => {
                egui::CentralPanel::default().show(ui, |ui| ui.spinner());
                return;
            }
            Some(Err(e)) => {
                let e = e.clone();
                egui::CentralPanel::default().show(ui, |ui| ui.colored_label(p.accent_warn, e));
                return;
            }
            Some(Ok(books)) => books,
        };
        let mut card = None;
        egui::Panel::left("found")
            .default_size(420.0)
            .size_range(280.0..=640.0)
            .show(ui, |ui| {
                ui.add_space(6.0);
                let more = if books.len() == LIMIT {
                    "The first 60 books"
                } else {
                    ""
                };
                ui.label(style::dim(
                    &p,
                    if more.is_empty() {
                        plural(books.len(), "book")
                    } else {
                        more.to_string()
                    },
                ));
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (i, b) in books.iter().enumerate() {
                            if ui.selectable_label(self.book == i, &b.title).clicked() {
                                self.book = i;
                            }
                            ui.label(style::dim(
                                &p,
                                format!("{}  [{}]", b.authors.join(", "), b.formats.join(", ")),
                            ));
                        }
                    });
            });
        egui::CentralPanel::default().show(ui, |ui| {
            let Some(b) = books.get(self.book) else {
                ui.label(style::dim(&p, "No book matches."));
                return;
            };
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(&b.title)
                            .size(26.0)
                            .family(style::prose_family())
                            .color(p.text_primary),
                    );
                    ui.label(b.authors.join(", "));
                    if let Some(s) = &b.series {
                        let n = b.series_index.map(|n| format!(", {n}")).unwrap_or_default();
                        ui.label(style::dim(&p, format!("{s}{n}")));
                    }
                    if !b.tags.is_empty() {
                        ui.label(style::dim(&p, b.tags.join(", ")));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Add to the sources").clicked() {
                            sh.bibtex = Some(bibtex(b));
                            sh.go = Some(View::Scholar);
                        }
                        if ui.button("Make a scene card").clicked() {
                            card = Some(SceneCard {
                                scene_id: format!("CALIBRE-{:04}", b.id),
                                act_number: 1,
                                title: format!("After {}", b.title),
                                pov_character: String::new(),
                                dramatic_goal: String::new(),
                                conflict_obstacle: String::new(),
                                outcome_disaster: String::new(),
                                emotional_valence: 0.0,
                                associated_tropes: Vec::new(),
                            });
                            sh.go = Some(View::Board);
                        }
                    });
                    ui.add_space(8.0);
                    if let Some(text) = &b.comments {
                        skin_card(ui, &p, |ui| {
                            ui.set_max_width(680.0);
                            ui.label(
                                RichText::new(plain(text))
                                    .size(16.0)
                                    .family(style::prose_family()),
                            );
                        });
                    }
                });
        });
        if card.is_some() {
            self.card = card;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(pubdate: Option<&str>) -> CalibreBook {
        CalibreBook {
            id: 1,
            title: "Bleak House".into(),
            authors: vec!["Charles Dickens".into()],
            tags: vec![],
            series: None,
            series_index: None,
            formats: vec![],
            comments: None,
            rel_path: String::new(),
            pubdate: pubdate.map(str::to_string),
        }
    }

    #[test]
    fn an_unknown_year_is_left_out() {
        assert!(bibtex(&book(Some("1853-09-01"))).contains("year = {1853}"));
        for d in [None, Some("0101-01-01"), Some("")] {
            assert!(!bibtex(&book(d)).contains("year"), "{d:?}");
        }
    }

    #[test]
    fn blurbs_lose_their_tags() {
        assert_eq!(plain("<p>A &amp; B</p><p>C<br/>D</p>"), "A & B\n\nC\nD");
    }
}
