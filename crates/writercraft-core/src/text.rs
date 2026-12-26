//! Words, sentences and Markdown regions of a manuscript, with byte offsets.
//!
//! Every audit in this crate works on this one reading of the text, so a finding in the style
//! audit, the revision pass and the readability score always refers to the same sentence.

use std::ops::Range;

/// One word with its place in the source text.
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub start: usize,
    pub end: usize,
    /// Lower case, with a typographic apostrophe turned into a straight one.
    pub norm: String,
    pub capitalised: bool,
}

/// One sentence: its byte range and the range of its words in [`Prose::words`].
#[derive(Debug, Clone, PartialEq)]
pub struct Sentence {
    pub start: usize,
    pub end: usize,
    pub words: Range<usize>,
}

impl Sentence {
    pub fn len(&self) -> usize {
        self.words.len()
    }
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

/// The prose of a Markdown text: headings, tables, code, comments and rules are left out.
#[derive(Debug, Clone, Default)]
pub struct Prose {
    pub words: Vec<Word>,
    pub sentences: Vec<Sentence>,
}

const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "st", "vs", "etc", "e.g", "i.e", "cf", "vol", "no", "fig",
    "ca", "approx", "jr", "sr", "gen", "col", "capt", "lt", "sgt", "rev",
];

/// Byte ranges of the paragraphs that are prose. A blank line, a heading, a list item or a
/// table row ends a paragraph.
fn prose_blocks(text: &str) -> Vec<Range<usize>> {
    let mut blocks: Vec<Range<usize>> = Vec::new();
    let mut open: Option<Range<usize>> = None;
    let mut in_code = false;
    let mut in_comment = false;
    let mut in_frontmatter = text.starts_with("---\n") && text[4..].contains("\n---");
    let mut at = 0;
    for (i, raw) in text.split_inclusive('\n').enumerate() {
        let start = at;
        at += raw.len();
        let line = raw.trim();
        let close = |open: &mut Option<Range<usize>>, blocks: &mut Vec<Range<usize>>| {
            if let Some(r) = open.take() {
                blocks.push(r);
            }
        };
        if in_frontmatter {
            in_frontmatter = i == 0 || line != "---";
            continue;
        }
        if line.starts_with("```") || line.starts_with("~~~") {
            in_code = !in_code;
            close(&mut open, &mut blocks);
            continue;
        }
        if in_code {
            continue;
        }
        if in_comment || line.starts_with("<!--") {
            in_comment = !line.contains("-->");
            close(&mut open, &mut blocks);
            continue;
        }
        let rule = line.len() >= 3 && line.chars().all(|c| matches!(c, '-' | '*' | '_' | ' '));
        if line.is_empty() || line.starts_with('#') || line.starts_with('|') || rule {
            close(&mut open, &mut blocks);
            continue;
        }
        let item = line.starts_with("- ")
            || line.starts_with("* ")
            || line
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        if item {
            close(&mut open, &mut blocks);
        }
        open = Some(match open.take() {
            Some(r) => r.start..at,
            None => start..at,
        });
    }
    blocks.extend(open);
    blocks
}

fn is_apostrophe(c: char) -> bool {
    c == '\'' || c == '\u{2019}'
}

/// Appends the words of `text[block]`, skipping inline code and link targets.
fn scan_words(text: &str, block: Range<usize>, out: &mut Vec<Word>) {
    let base = block.start;
    let chars: Vec<(usize, char)> = text[block].char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (_, c) = chars[i];
        if c == '`' {
            // Inline code runs to the next backtick of the same block, if there is one.
            if let Some(n) = chars[i + 1..].iter().position(|(_, c)| *c == '`') {
                i += n + 2;
                continue;
            }
        }
        if c == ']' && chars.get(i + 1).is_some_and(|(_, c)| *c == '(') {
            if let Some(n) = chars[i + 1..].iter().position(|(_, c)| *c == ')') {
                i += n + 2;
                continue;
            }
        }
        if !c.is_alphanumeric() {
            i += 1;
            continue;
        }
        let from = i;
        while i < chars.len() {
            let c = chars[i].1;
            let next_is_letter = chars.get(i + 1).is_some_and(|(_, n)| n.is_alphanumeric());
            // 1,511 and 3.50 are one word each.
            let in_number = matches!(c, ',' | '.')
                && chars[i - 1].1.is_ascii_digit()
                && chars.get(i + 1).is_some_and(|(_, n)| n.is_ascii_digit());
            let joined = (is_apostrophe(c) || c == '-') && next_is_letter;
            if c.is_alphanumeric() || joined || in_number {
                i += 1;
            } else {
                break;
            }
        }
        let start = base + chars[from].0;
        let (last, last_c) = chars[i - 1];
        let end = base + last + last_c.len_utf8();
        out.push(Word {
            start,
            end,
            norm: text[start..end]
                .chars()
                .map(|c| if is_apostrophe(c) { '\'' } else { c })
                .flat_map(char::to_lowercase)
                .collect(),
            capitalised: chars[from].1.is_uppercase(),
        });
    }
}

/// True when the text between two words of one paragraph ends a sentence.
fn ends_sentence(gap: &str, before: &Word, after: &Word) -> bool {
    let Some(stop) = gap.find(['.', '!', '?', '\u{2026}']) else {
        return false;
    };
    let mark = gap[stop..].chars().next().unwrap_or('.');
    if !gap[stop..].contains(char::is_whitespace) {
        return false;
    }
    if mark == '.' {
        let initial = before.norm.chars().count() == 1 && before.capitalised && before.norm != "i";
        if initial || ABBREVIATIONS.contains(&before.norm.as_str()) {
            return false;
        }
    }
    // "What?" she said: a question inside quotes goes on when a small letter follows.
    after.capitalised || after.norm.starts_with(|c: char| c.is_ascii_digit())
}

impl Prose {
    pub fn read(text: &str) -> Prose {
        let mut words = Vec::new();
        let mut sentences = Vec::new();
        for block in prose_blocks(text) {
            let first = words.len();
            scan_words(text, block, &mut words);
            let mut from = first;
            for i in first..words.len() {
                let last = i + 1 == words.len();
                if last
                    || ends_sentence(
                        &text[words[i].end..words[i + 1].start],
                        &words[i],
                        &words[i + 1],
                    )
                {
                    sentences.push(Sentence {
                        start: words[from].start,
                        end: words[i].end,
                        words: from..i + 1,
                    });
                    from = i + 1;
                }
            }
        }
        Prose { words, sentences }
    }

    /// Word index where the words of `phrase` start, for every occurrence.
    pub fn find_phrase(&self, phrase: &str) -> Vec<Range<usize>> {
        let want: Vec<&str> = phrase.split_whitespace().collect();
        if want.is_empty() || self.words.len() < want.len() {
            return Vec::new();
        }
        self.words
            .windows(want.len())
            .enumerate()
            .filter(|(_, w)| w.iter().zip(&want).all(|(a, b)| a.norm == *b))
            .map(|(i, _)| i..i + want.len())
            .collect()
    }

    /// Mean sentence length and its standard deviation, in words.
    pub fn rhythm(&self) -> (f64, f64) {
        if self.sentences.is_empty() {
            return (0.0, 0.0);
        }
        let n = self.sentences.len() as f64;
        let mean = self.sentences.iter().map(|s| s.len() as f64).sum::<f64>() / n;
        let var = self
            .sentences
            .iter()
            .map(|s| (s.len() as f64 - mean).powi(2))
            .sum::<f64>()
            / n;
        (mean, var.sqrt())
    }
}

/// 1-based line number of a byte offset.
pub fn line_of(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset.min(text.len())]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentences(text: &str) -> Vec<&str> {
        Prose::read(text)
            .sentences
            .iter()
            .map(|s| &text[s.start..s.end])
            .collect()
    }

    #[test]
    fn sentences_survive_abbreviations_decimals_and_initials() {
        assert_eq!(
            sentences("Dr. Vance paid 3.50 to J. Smith. He left. It rained"),
            ["Dr. Vance paid 3.50 to J. Smith", "He left", "It rained"]
        );
    }

    #[test]
    fn a_question_inside_dialogue_does_not_end_the_sentence() {
        assert_eq!(sentences("\"What?\" she said. \"Go.\" He went.").len(), 3);
    }

    #[test]
    fn markdown_structure_is_not_prose() {
        let md = "---\ntitle: x\n---\n# A Heading\n\nReal words here.\n\n```\nlet code = 1;\n```\n\n| a | b |\n\n- item one\n- item two\n";
        assert_eq!(sentences(md), ["Real words here", "item one", "item two"]);
    }

    #[test]
    fn offsets_hold_with_multibyte_text() {
        let t = "Caf\u{e9} \u{2014} she didn\u{2019}t go.";
        let p = Prose::read(t);
        assert_eq!(p.words[2].norm, "didn't");
        assert_eq!(&t[p.words[2].start..p.words[2].end], "didn\u{2019}t");
    }

    #[test]
    fn code_and_link_targets_are_skipped() {
        let p = Prose::read("See `delve()` and [the page](https://example.org/delve) now.");
        let w: Vec<_> = p.words.iter().map(|w| w.norm.as_str()).collect();
        assert_eq!(w, ["see", "and", "the", "page", "now"]);
    }

    #[test]
    fn hostile_input_does_not_panic() {
        for t in [
            "", "`", "](", "---\n", "...", "\u{2019}", "```", "a](b", "- ",
        ] {
            let _ = Prose::read(t);
        }
        assert_eq!(line_of("a\nb\nc", 4), 3);
    }
}
