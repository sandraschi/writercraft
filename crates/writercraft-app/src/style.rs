//! Fonts, colours of the findings, and the layout of text in the editor.

use crate::settings::ProseFont;
use craft_biz_ui::{skins::SkinPalette, theme};
use eframe::egui::{
    self, text::LayoutJob, Color32, FontData, FontFamily, FontId, RichText, Stroke, TextFormat,
};
use std::ops::Range;
use std::sync::Arc;
use writercraft_core::revision::{Finding, FindingKind};

pub fn prose_family() -> FontFamily {
    FontFamily::Name("prose".into())
}

/// Installs the suite fonts and the chosen book face. A face that is not on this computer falls
/// back to the interface font.
pub fn install_fonts(ctx: &egui::Context, face: ProseFont) {
    let mut fonts = theme::bundled_font_definitions();
    let mut family = Vec::new();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into());
    if let Some(file) = face.file() {
        let path = std::path::Path::new(&windir).join("Fonts").join(file);
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("prose".into(), Arc::new(FontData::from_owned(bytes)));
            family.push("prose".to_string());
        }
    }
    if let Some(fallback) = fonts.families.get(&FontFamily::Proportional) {
        family.extend(fallback.iter().cloned());
    }
    fonts.families.insert(prose_family(), family);
    ctx.set_fonts(fonts);
}

pub fn heading(p: &SkinPalette, text: impl Into<String>) -> RichText {
    RichText::new(text)
        .size(20.0)
        .family(theme::semibold())
        .color(p.text_primary)
}

pub fn dim(p: &SkinPalette, text: impl Into<String>) -> RichText {
    RichText::new(text).size(13.0).color(p.text_secondary)
}

/// Gives buttons a tint of the palette; the shared skins leave them in egui's cold grey.
pub fn buttons(ctx: &egui::Context, p: &SkinPalette) {
    ctx.global_style_mut(|s| {
        let w = &mut s.visuals.widgets;
        w.inactive.weak_bg_fill = p.card_fill.lerp_to_gamma(p.text_secondary, 0.10);
        w.hovered.weak_bg_fill = p.card_fill.lerp_to_gamma(p.accent_a, 0.18);
        w.active.weak_bg_fill = p.card_fill.lerp_to_gamma(p.accent_a, 0.30);
        w.open.weak_bg_fill = w.hovered.weak_bg_fill;
    });
}

/// Three families of findings share three colours: wording, sentence shape, rhythm.
pub fn kind_color(p: &SkinPalette, kind: FindingKind) -> Color32 {
    match kind {
        FindingKind::StockPhrase | FindingKind::Hedge | FindingKind::Contrast => p.accent_warn,
        FindingKind::Triad
        | FindingKind::FilterWord
        | FindingKind::AdverbTag
        | FindingKind::Passive
        | FindingKind::Comparison
        | FindingKind::BodyFeeling
        | FindingKind::VagueFeeling
        | FindingKind::ToldMeaning => p.accent_a,
        FindingKind::Echo
        | FindingKind::LongSentence
        | FindingKind::SameOpening
        | FindingKind::EvenRhythm
        | FindingKind::Staccato => p.accent_ok,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub range: Range<usize>,
    pub kind: FindingKind,
    pub selected: bool,
}

/// Findings cut into pieces that do not overlap; where two cover the same words, the shorter one
/// is shown.
pub fn marks(findings: &[Finding], hidden: &[FindingKind], selected: Option<usize>) -> Vec<Mark> {
    let shown: Vec<(usize, &Finding)> = findings
        .iter()
        .enumerate()
        .filter(|(i, f)| Some(*i) == selected || !hidden.contains(&f.kind))
        .collect();
    let mut cuts: Vec<usize> = shown.iter().flat_map(|(_, f)| [f.start, f.end]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut out: Vec<Mark> = Vec::new();
    for w in cuts.windows(2) {
        let covering = shown
            .iter()
            .filter(|(_, f)| f.start <= w[0] && f.end >= w[1]);
        let Some((i, f)) = covering.min_by_key(|(i, f)| (Some(*i) != selected, f.end - f.start))
        else {
            continue;
        };
        out.push(Mark {
            range: w[0]..w[1],
            kind: f.kind,
            selected: Some(*i) == selected,
        });
    }
    out
}

/// Moves marks along with an edit, so they do not flicker between a key press and the next
/// reading of the text. Marks that the edit touches are dropped.
pub fn shift_marks(marks: &[Mark], old: &str, new: &str) -> Vec<Mark> {
    let same = |a: &mut dyn Iterator<Item = u8>, b: &mut dyn Iterator<Item = u8>| {
        a.zip(b).take_while(|(x, y)| x == y).count()
    };
    let head = same(&mut old.bytes(), &mut new.bytes());
    let room = old.len().min(new.len()) - head;
    let tail = same(&mut old.bytes().rev(), &mut new.bytes().rev()).min(room);
    marks
        .iter()
        .filter_map(|m| {
            let r = &m.range;
            let range = if r.end <= head {
                r.clone()
            } else if r.start >= old.len() - tail {
                r.start + new.len() - old.len()..r.end + new.len() - old.len()
            } else {
                return None;
            };
            new.get(range.clone()).map(|_| Mark { range, ..m.clone() })
        })
        .collect()
}

/// The text of a chapter with its headings and marks, ready for the editor.
pub fn editor_job(text: &str, marks: &[Mark], p: &SkinPalette, size: f32, wrap: f32) -> LayoutJob {
    let base = TextFormat {
        font_id: FontId::new(size, prose_family()),
        color: p.text_primary,
        line_height: Some(size * 1.6),
        ..Default::default()
    };
    let title = TextFormat {
        font_id: FontId::new(size * 1.3, prose_family()),
        color: p.accent_a,
        line_height: Some(size * 2.0),
        ..Default::default()
    };
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap;
    let mut at = 0;
    let mut next = marks.iter().peekable();
    for line in text.split_inclusive('\n') {
        let end = at + line.len();
        let plain = if line.starts_with('#') { &title } else { &base };
        while at < end {
            while next.peek().is_some_and(|m| m.range.end <= at) {
                next.next();
            }
            let (stop, format) = match next.peek() {
                Some(m) if m.range.start <= at => {
                    let color = kind_color(p, m.kind);
                    let mut f = plain.clone();
                    f.underline = Stroke::new(if m.selected { 2.5 } else { 1.5 }, color);
                    if m.selected {
                        f.background = color.gamma_multiply(0.28);
                    }
                    (m.range.end.min(end), f)
                }
                Some(m) => (m.range.start.min(end), plain.clone()),
                None => (end, plain.clone()),
            };
            job.append(&text[at..stop], 0.0, format);
            at = stop;
        }
    }
    if text.is_empty() {
        job.append("", 0.0, base);
    }
    job
}

/// A row of bars, one per sentence. Returns the byte offset of the sentence that was clicked.
pub fn rhythm_strip(
    ui: &mut egui::Ui,
    p: &SkinPalette,
    rhythm: &[(usize, usize)],
    height: f32,
) -> Option<usize> {
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    let paint = ui.painter_at(rect);
    paint.rect_filled(rect, 4.0, p.canvas);
    if rhythm.is_empty() {
        return None;
    }
    let step = (rect.width() / rhythm.len() as f32).min(9.0);
    let longest = rhythm.iter().map(|(n, _)| *n).max().unwrap_or(1).max(30) as f32;
    let at = |pos: egui::Pos2| {
        let i = ((pos.x - rect.left()) / step) as usize;
        rhythm.get(i).map(|s| (i, *s))
    };
    let hovered = resp.hover_pos().and_then(at);
    for (i, (words, _)) in rhythm.iter().enumerate() {
        let h = (*words as f32 / longest * (height - 6.0)).max(1.5);
        let x = rect.left() + step * i as f32;
        let bar = egui::Rect::from_min_max(
            egui::pos2(x, rect.bottom() - 3.0 - h),
            egui::pos2(x + (step - 1.0).max(0.6), rect.bottom() - 3.0),
        );
        let on = hovered.is_some_and(|(j, _)| j == i);
        paint.rect_filled(bar, 0.0, if on { p.accent_b } else { p.accent_a });
    }
    let clicked = resp
        .clicked()
        .then(|| resp.interact_pointer_pos().and_then(at))
        .flatten()
        .map(|(_, (_, start))| start);
    if let Some((i, (words, _))) = hovered {
        resp.on_hover_text(format!(
            "Sentence {}: {words} words. Click to go there.",
            i + 1
        ));
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft_biz_ui::skins::{CardDecorStyle, SkinId};
    use writercraft_core::revision::revise;

    const TEXT: &str = "# Title\n\nHe began to delve. It was not a house; it was a verdict.\n\nPerhaps the caf\u{e9} burned.";

    fn all_marks() -> Vec<Mark> {
        marks(&revise(TEXT).findings, &[], None)
    }

    #[test]
    fn the_editor_shows_every_character_once() {
        let p = SkinId::ArchivePaper.palette(CardDecorStyle::DropShadow);
        for m in [all_marks(), Vec::new()] {
            assert_eq!(editor_job(TEXT, &m, &p, 18.0, 600.0).text, TEXT);
        }
        assert_eq!(editor_job("", &[], &p, 18.0, 600.0).text, "");
    }

    #[test]
    fn marks_never_overlap() {
        let m = all_marks();
        assert!(m.len() >= 3);
        assert!(m.windows(2).all(|w| w[0].range.end <= w[1].range.start));
    }

    #[test]
    fn a_hidden_kind_shows_only_when_selected() {
        let f = revise(TEXT).findings;
        assert!(marks(&f, &FindingKind::ALL, None).is_empty());
        let one = marks(&f, &FindingKind::ALL, Some(0));
        assert!(one.iter().all(|m| m.selected) && !one.is_empty());
    }

    #[test]
    fn marks_follow_an_edit() {
        let m = all_marks();
        let words = |t: &str, m: &[Mark]| -> Vec<String> {
            m.iter().map(|m| t[m.range.clone()].to_string()).collect()
        };
        let longer = TEXT.replace("It was", "Then it was");
        let moved = shift_marks(&m, TEXT, &longer);
        assert!(words(&longer, &moved).contains(&"delve".to_string()));
        assert!(words(&longer, &moved).contains(&"Perhaps".to_string()));
        // Edits that cut through letters, and texts that repeat, must not panic.
        for new in ["", "#", "caf\u{e9}", &TEXT.repeat(2), &TEXT[..20]] {
            let _ = shift_marks(&m, TEXT, new);
        }
    }
}
