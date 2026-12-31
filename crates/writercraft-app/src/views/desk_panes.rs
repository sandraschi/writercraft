//! The tools on the right of the desk: revision, writing (see `desk_write`), word frequency, versions.

use super::desk::Desk;
use super::desk_find::find_all;
use crate::shared::{metric, plural, thousands, Shared};
use crate::style;
use eframe::egui::{self, vec2, RichText, ScrollArea, TextEdit};
use writercraft_core::revision::FindingKind;
use writercraft_core::wordfreq::WordFreqReport;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Revise,
    Draft,
    Compare,
    Words,
    Versions,
}

impl Pane {
    const ALL: [Pane; 5] = [
        Self::Revise,
        Self::Draft,
        Self::Compare,
        Self::Words,
        Self::Versions,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Revise => "Revise",
            Self::Draft => "Write",
            Self::Compare => "Compare",
            Self::Words => "Words",
            Self::Versions => "Versions",
        }
    }
    pub fn from_id(id: &str) -> Option<Pane> {
        Some(match id {
            "revise" => Self::Revise,
            "draft" => Self::Draft,
            "compare" => Self::Compare,
            "words" => Self::Words,
            "versions" => Self::Versions,
            _ => return None,
        })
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
            Pane::Compare => self.compare_pane(ui, sh),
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
        self.advice_buttons(ui, sh);
        ui.separator();
        let mut pick = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.advice_cards(ui, sh);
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
