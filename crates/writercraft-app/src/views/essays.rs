//! The five essays that come with the app.

use crate::shared::Shared;
use crate::style;
use craft_biz_ui::markdown;
use eframe::egui::{self, RichText, ScrollArea};
use writercraft_core::delectation::{all_essays, CraftEssay};

pub struct Essays {
    essays: Vec<CraftEssay>,
    at: usize,
}

impl Default for Essays {
    fn default() -> Self {
        Self {
            essays: all_essays(),
            at: 0,
        }
    }
}

impl Essays {
    pub fn show(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        let p = sh.p;
        egui::Panel::left("essays")
            .default_size(320.0)
            .size_range(240.0..=460.0)
            .show(ui, |ui| {
                ui.add_space(10.0);
                ScrollArea::vertical().show(ui, |ui| {
                    for (i, e) in self.essays.iter().enumerate() {
                        let on = i == self.at;
                        let row = egui::Frame::new()
                            .fill(if on {
                                p.accent_a.gamma_multiply(0.18)
                            } else {
                                egui::Color32::TRANSPARENT
                            })
                            .corner_radius(6.0)
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(e.title)
                                        .size(17.0)
                                        .family(style::prose_family())
                                        .color(p.text_primary),
                                );
                                ui.label(style::dim(&p, e.abstract_text));
                                ui.label(style::dim(
                                    &p,
                                    format!("{} minutes", e.reading_time_mins),
                                ));
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if row.clicked() {
                            self.at = i;
                        }
                    }
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.card_fill).inner_margin(24.0))
            .show(ui, |ui| {
                let Some(e) = self.essays.get(self.at) else {
                    return;
                };
                ScrollArea::vertical()
                    .id_salt(e.slug)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let side = ((ui.available_width() - 700.0) / 2.0).max(0.0);
                        ui.horizontal_top(|ui| {
                            ui.add_space(side);
                            ui.vertical(|ui| {
                                ui.set_max_width(700.0);
                                markdown::show(ui, &mut sh.md, e.content_markdown, 700.0);
                                ui.add_space(60.0);
                            });
                        });
                    });
            });
    }
}
