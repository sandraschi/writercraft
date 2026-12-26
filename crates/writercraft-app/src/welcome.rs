//! The welcome screen: one line of identity, three starter cards, three readiness pills.
//! Standard: CRAFT_WELCOME_SCREEN_STANDARD (3-3-1).

use crate::style;
use craft_biz_ui::skins::{skin_card, SkinPalette};
use eframe::egui::{self, vec2, Color32, Pos2, RichText, Stroke};
use std::path::PathBuf;
use writercraft_core::desk::data_dir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Go on with the last project, or start one when there is none.
    Write,
    Sample,
    Plan,
    Help,
    Enter,
}

/// What was found on this computer. Each field comes from a real check.
pub struct Ready {
    /// Title of the last project, if its folder still opens.
    pub last: Option<String>,
    pub model: String,
    pub model_ready: Option<bool>,
    /// Calibre libraries found; None while looking.
    pub libraries: Option<usize>,
}

pub struct Welcome {
    pub open: bool,
    on_startup: bool,
}

fn flag() -> PathBuf {
    data_dir().join("welcome_hide.flag")
}

impl Welcome {
    pub fn load() -> Self {
        let on_startup = !flag().exists();
        Self {
            open: on_startup,
            on_startup,
        }
    }

    fn remember(&mut self, show: bool) -> std::io::Result<()> {
        if show {
            std::fs::remove_file(flag())?;
        } else {
            std::fs::create_dir_all(data_dir())?;
            std::fs::write(flag(), b"hide")?;
        }
        self.on_startup = show;
        Ok(())
    }

    pub fn show(&mut self, ctx: &egui::Context, p: &SkinPalette, ready: &Ready) -> Option<Action> {
        if !self.open {
            return None;
        }
        let mut action = ctx
            .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
            .then_some(Action::Enter);
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("welcome_backdrop"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
                let dim = if p.is_light { 90 } else { 160 };
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(dim));
                if resp.clicked() {
                    action = Some(Action::Enter);
                }
            });
        egui::Window::new("Welcome to WriterCraft")
            .title_bar(false)
            .resizable(false)
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .fixed_size(vec2(820.0, 470.0))
            .frame(
                egui::Frame::new()
                    .corner_radius(12.0)
                    .fill(p.canvas)
                    .stroke(Stroke::new(1.0, p.card_border))
                    .inner_margin(30.0),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    emblem(ui, p);
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("WriterCraft")
                                .size(32.0)
                                .family(style::prose_family())
                                .color(p.text_primary),
                        );
                        ui.label(
                            RichText::new(
                                "A desk for long texts: write the chapters, plan the scenes, \
                                 revise line by line.",
                            )
                            .size(15.0)
                            .color(p.text_secondary),
                        );
                    });
                });
                ui.add_space(24.0);
                let write = match &ready.last {
                    Some(title) => (
                        "Go on writing".to_string(),
                        format!("Open {title} where you left it."),
                        "Open project",
                    ),
                    None => (
                        "Start a project".to_string(),
                        "A folder of plain Markdown files, one per chapter. Any editor can open \
                         them."
                            .to_string(),
                        "New project",
                    ),
                };
                let cards = [
                    (write, p.accent_a, Action::Write),
                    (
                        (
                            "See a revision".to_string(),
                            "A short sample chapter with common faults in it. The desk marks \
                             each one and says why."
                                .to_string(),
                            "Open the sample",
                        ),
                        p.accent_b,
                        Action::Sample,
                    ),
                    (
                        (
                            "Plan a story".to_string(),
                            "Scene cards with goal, conflict and outcome, and the curve of \
                             fortune they draw."
                                .to_string(),
                            "Open the corkboard",
                        ),
                        p.accent_ok,
                        Action::Plan,
                    ),
                ];
                ui.columns(3, |cols| {
                    for (col, ((title, text, button), accent, on_click)) in
                        cols.iter_mut().zip(cards)
                    {
                        if card(col, p, &title, &text, button, accent) {
                            action = Some(on_click);
                        }
                    }
                });
                ui.add_space(20.0);
                ui.horizontal_wrapped(|ui| {
                    match &ready.last {
                        Some(title) => pill(ui, p, &format!("Last project: {title}"), Some(true)),
                        None => pill(ui, p, "Last project: none yet", None),
                    }
                    let model = match ready.model_ready {
                        Some(true) => format!("Model: {} answers", ready.model),
                        Some(false) => format!("Model: {} not found", ready.model),
                        None => format!("Model: looking for {}", ready.model),
                    };
                    pill(ui, p, &model, ready.model_ready);
                    match ready.libraries {
                        Some(0) => pill(ui, p, "Calibre: no library found", Some(false)),
                        Some(1) => pill(ui, p, "Calibre: 1 library", Some(true)),
                        Some(n) => pill(ui, p, &format!("Calibre: {n} libraries"), Some(true)),
                        None => pill(ui, p, "Calibre: looking", None),
                    }
                });
                ui.add_space(4.0);
                ui.label(style::dim(
                    p,
                    "Writing and revising need neither a model nor Calibre.",
                ));
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    let mut show = self.on_startup;
                    if ui.checkbox(&mut show, "Show this at startup").changed() {
                        // A choice that cannot be stored stays unticked, so it is visible.
                        let _ = self.remember(show);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Go to the desk").clicked() {
                            action = Some(Action::Enter);
                        }
                        if ui.button("Help").clicked() {
                            action = Some(Action::Help);
                        }
                    });
                });
            });
        if action.is_some() {
            self.open = false;
        }
        action
    }
}

fn card(
    ui: &mut egui::Ui,
    p: &SkinPalette,
    title: &str,
    text: &str,
    button: &str,
    accent: Color32,
) -> bool {
    skin_card(ui, p, |ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(118.0);
            ui.label(style::heading(p, title).color(accent));
            ui.add_space(4.0);
            ui.label(RichText::new(text).size(14.0).color(p.text_primary));
            ui.add_space(12.0);
            ui.button(button).clicked()
        })
        .inner
    })
    .inner
}

fn pill(ui: &mut egui::Ui, p: &SkinPalette, text: &str, ok: Option<bool>) {
    let color = match ok {
        Some(true) => p.accent_ok,
        Some(false) => p.accent_warn,
        None => p.text_secondary,
    };
    egui::Frame::new()
        .fill(p.card_fill)
        .stroke(Stroke::new(1.0, color))
        .corner_radius(11.0)
        .inner_margin(egui::Margin::symmetric(11, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.5).color(color));
        });
}

/// A page of lines, one of them in another ink.
fn emblem(ui: &mut egui::Ui, p: &SkinPalette) {
    let (rect, _) = ui.allocate_exact_size(vec2(62.0, 72.0), egui::Sense::hover());
    let paint = ui.painter_at(rect);
    paint.rect_filled(rect, 5.0, p.card_fill);
    paint.rect_stroke(
        rect,
        5.0,
        Stroke::new(1.5, p.accent_a),
        egui::StrokeKind::Inside,
    );
    for (i, width) in [0.55, 0.70, 0.45, 0.62].into_iter().enumerate() {
        let y = rect.top() + 18.0 + 12.5 * i as f32;
        let from = Pos2::new(rect.left() + 9.0, y);
        let to = Pos2::new(from.x + rect.width() * width, y);
        let (color, weight) = if i == 2 {
            (p.accent_b, 3.5)
        } else {
            (p.text_secondary, 2.0)
        };
        paint.line_segment([from, to], Stroke::new(weight, color));
    }
}
