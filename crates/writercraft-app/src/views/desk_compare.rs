//! The tab "Compare": the chapter beside the classics, and questions no program can answer.

use super::desk::Desk;
use crate::shared::Shared;
use crate::style;
use eframe::egui::{self, vec2, RichText, ScrollArea};
use writercraft_core::classics::{passages, story, Passage, Place, STORIES};
use writercraft_core::compare::{
    compare, compare_with, Comparison, Row, Standing, MIN_WORDS, QUESTIONS,
};

#[derive(Default)]
pub struct ComparePane {
    /// One story to compare with; without it, all of them.
    pub with: Option<&'static str>,
    /// A text of the writer's own to compare with instead: its name and its words.
    pub own: Option<(String, String)>,
    /// Outer `None`: to be worked out. Inner `None`: the chapter is too short.
    pub result: Option<Option<Comparison>>,
    passages: Vec<Passage>,
}

/// The range of the classics as a bar, with a tick where the chapter lies.
fn range_bar(ui: &mut egui::Ui, sh: &Shared, r: &Row) {
    let p = &sh.p;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 12.0), egui::Sense::hover());
    let top = r.high.max(r.yours).max(1.0) * 1.1;
    let x = |v: f64| rect.left() + rect.width() * (v / top) as f32;
    ui.painter().rect_filled(rect, 3.0, p.canvas);
    let mut span = rect;
    span.set_left(x(r.low));
    span.set_right(x(r.high).max(x(r.low) + 2.0));
    ui.painter()
        .rect_filled(span, 3.0, p.accent_ok.gamma_multiply(0.45));
    let color = if r.standing == Standing::Inside {
        p.text_primary
    } else {
        p.accent_warn
    };
    let mut tick = rect.expand2(vec2(0.0, 2.0));
    tick.set_left(x(r.yours) - 1.5);
    tick.set_right(x(r.yours) + 1.5);
    ui.painter().rect_filled(tick, 1.0, color);
}

impl Desk {
    pub(super) fn compare_pane(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        let pane = &mut self.compare;
        let before = pane.with;
        let name = |s: &writercraft_core::classics::Story| format!("{}, {}", s.title, s.author);
        let shown = match (&pane.own, pane.with.and_then(story)) {
            (Some((file, _)), _) => file.clone(),
            (None, Some(s)) => name(s),
            (None, None) => "All the classics".to_string(),
        };
        let had_own = pane.own.is_some();
        let mut choice = if had_own { Some("") } else { pane.with };
        ui.horizontal(|ui| {
            ui.label("Beside");
            egui::ComboBox::from_id_salt("beside")
                .selected_text(shown)
                .width(260.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut choice, None, "All the classics");
                    for s in &STORIES {
                        ui.selectable_value(&mut choice, Some(s.slug), name(s));
                    }
                })
                .response
                .accessible_name("Story to compare with");
        });
        if choice != Some("") {
            pane.with = choice;
            pane.own = None;
        }
        if ui
            .button("A text of your own...")
            .on_hover_text("An older chapter, or a story you admire. It stays on this computer.")
            .clicked()
        {
            let picked = rfd::FileDialog::new()
                .add_filter("Text", &["md", "txt"])
                .pick_file();
            if let Some(path) = picked {
                let file = path.file_name().unwrap_or_default().to_string_lossy();
                match std::fs::read_to_string(&path) {
                    Ok(text) => {
                        pane.own = Some((file.into_owned(), text));
                        pane.result = None;
                    }
                    Err(e) => sh.warn(format!("{}: {e}", path.display())),
                }
            }
        }
        if pane.with != before || had_own != pane.own.is_some() {
            pane.result = None;
        }
        let with = pane.with.filter(|_| pane.own.is_none());
        if self.compare.result.is_none() {
            let result = match &self.compare.own {
                Some((file, text)) => compare_with(self.text(), file, text),
                None => compare(self.text(), with),
            };
            self.compare.result = Some(result);
        }
        ui.label(style::dim(
            &p,
            "The green bar is where the other text or texts lie, the tick is this chapter. The \
             classics are about a hundred years old: a difference is a question, not a fault, and it never shows who or what \
             wrote a text.",
        ));
        ui.separator();
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                match self.compare.result.as_ref().and_then(Option::as_ref) {
                    None => {
                        ui.label(style::dim(
                            &p,
                            format!("A comparison needs at least {MIN_WORDS} words of prose on both sides."),
                        ));
                    }
                    Some(c) => {
                        for r in &c.rows {
                            ui.label(
                                RichText::new(&r.label)
                                    .family(craft_biz_ui::theme::semibold())
                                    .color(p.text_primary),
                            );
                            range_bar(ui, sh, r);
                            ui.label(style::dim(
                                &p,
                                format!(
                                    "{:.0} here, {:.0} to {:.0} there ({})",
                                    r.yours, r.low, r.high, r.unit
                                ),
                            ));
                            if !r.advice.is_empty() {
                                ui.label(&r.advice);
                            }
                            ui.add_space(8.0);
                        }
                    }
                }
                ui.add_space(6.0);
                egui::CollapsingHeader::new("Questions for you").show(ui, |ui| {
                    ui.label(style::dim(
                        &p,
                        "Model stories differ from human ones in these more than in their \
                         wording. A program cannot judge them.",
                    ));
                    for q in QUESTIONS {
                        ui.label(format!("\u{2022} {q}"));
                    }
                });
                if self.compare.passages.is_empty() {
                    self.compare.passages = passages();
                }
                for (title, place) in [
                    ("Famous openings", Place::Opening),
                    ("Famous endings", Place::Ending),
                ] {
                    egui::CollapsingHeader::new(title).show(ui, |ui| {
                        for x in self.compare.passages.iter().filter(|x| x.place == place) {
                            ui.label(
                                RichText::new(&x.text)
                                    .size(15.5)
                                    .family(style::prose_family())
                                    .color(p.text_primary),
                            );
                            ui.label(style::dim(
                                &p,
                                format!("{}, {}, {}", x.author, x.work, x.year),
                            ));
                            ui.add_space(8.0);
                        }
                    });
                }
                if let Some(s) = with.and_then(story) {
                    egui::CollapsingHeader::new(format!("Read {}", s.title))
                        .id_salt(s.slug)
                        .show(ui, |ui| {
                            for paragraph in s.text.split("\n\n") {
                                ui.label(
                                    RichText::new(paragraph.trim_start_matches("## "))
                                        .size(15.5)
                                        .family(style::prose_family())
                                        .color(p.text_primary),
                                );
                                ui.add_space(4.0);
                            }
                        });
                }
            });
    }
}
