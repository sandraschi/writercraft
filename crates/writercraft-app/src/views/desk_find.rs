//! Find and replace in the current chapter.

use super::desk::{editor_id, Desk};
use crate::shared::{plural, Shared};
use crate::style;
use eframe::egui::{self, Frame, Key, Modifiers, TextEdit};
use std::ops::Range;

#[derive(Default)]
pub struct Find {
    pub open: bool,
    query: String,
    with: String,
    pub focus: bool,
}

/// All places where `needle` stands in `text`, whatever its case.
pub fn find_all(text: &str, needle: &str) -> Vec<Range<usize>> {
    let want: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    let mut out = Vec::new();
    let mut from = 0;
    if want.is_empty() {
        return out;
    }
    for (start, _) in text.char_indices() {
        if start < from {
            continue;
        }
        let mut left = want.iter();
        for (i, c) in text[start..].char_indices() {
            if !c.to_lowercase().all(|l| left.next() == Some(&l)) {
                break;
            }
            if left.len() == 0 {
                from = start + i + c.len_utf8();
                out.push(start..from);
                break;
            }
        }
    }
    out
}

impl Desk {
    pub(super) fn find_bar(&mut self, ui: &mut egui::Ui, sh: &mut Shared) {
        if !self.find.open {
            return;
        }
        let hits = find_all(self.text(), &self.find.query);
        let at = self.current.as_deref().and_then(|name| {
            let state = TextEdit::load_state(ui.ctx(), editor_id(name))?;
            let cursor = state.cursor.char_range()?.primary.index.0;
            self.text().char_indices().nth(cursor).map(|(b, _)| b)
        });
        let at = at.unwrap_or(0);
        let mut close = false;
        let mut go = None;
        let mut replace: Option<Vec<Range<usize>>> = None;
        Frame::new()
            .fill(sh.p.card_fill)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Find");
                    let field = ui
                        .add(TextEdit::singleline(&mut self.find.query).desired_width(190.0))
                        .accessible_name("Find");
                    if std::mem::take(&mut self.find.focus) {
                        field.request_focus();
                    }
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    let next = hits.iter().find(|r| r.start >= at).or(hits.first());
                    let previous = hits.iter().rev().find(|r| r.end < at).or(hits.last());
                    if ui.button("Previous").clicked() {
                        go = previous.cloned();
                    }
                    if ui.button("Next").clicked() || enter {
                        go = next.cloned();
                    }
                    ui.label(style::dim(&sh.p, format!("{} found", hits.len())));
                    ui.separator();
                    ui.label("Replace with");
                    ui.add(TextEdit::singleline(&mut self.find.with).desired_width(150.0))
                        .accessible_name("Replace with");
                    let any = !hits.is_empty();
                    // The one just gone to ends at the cursor, or starts there.
                    let here = hits.iter().find(|r| r.start == at || r.end == at);
                    if ui
                        .add_enabled(here.is_some(), egui::Button::new("Replace"))
                        .clicked()
                    {
                        replace = here.map(|r| vec![r.clone()]);
                    }
                    if ui
                        .add_enabled(any, egui::Button::new("Replace all"))
                        .clicked()
                    {
                        replace = Some(hits.clone());
                    }
                    close = ui.button("Close").clicked();
                });
            });
        if let Some(ranges) = replace {
            let mut text = self.text().to_string();
            for r in ranges.iter().rev() {
                text.replace_range(r.clone(), &self.find.with);
            }
            if let [one] = ranges.as_slice() {
                let end = one.start + self.find.with.len();
                self.jump = Some(one.start..end);
            }
            self.set_text(text);
            sh.say(format!("Replaced {}", plural(ranges.len(), "place")));
        }
        if go.is_some() {
            self.jump = go;
        }
        if close || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.find.open = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_ignores_case_and_keeps_byte_positions() {
        let text = "\u{c4}rger, \u{e4}rger. The THE the";
        let hits = find_all(text, "\u{e4}RGER");
        let words: Vec<&str> = hits.iter().map(|r| &text[r.clone()]).collect();
        assert_eq!(words, ["\u{c4}rger", "\u{e4}rger"]);
        assert_eq!(find_all(text, "the").len(), 3);
        assert_eq!(find_all("aaaa", "aa"), [0..2, 2..4]);
        assert!(find_all(text, "").is_empty());
        assert!(find_all("ab", "abc").is_empty());
    }
}
