//! One look across all the books: how often each uses the shared autonomy levels, which terms
//! are spelled more than one way, and which claims are still open.

use crate::fleet_book::FleetBookAuditor;
use crate::scholar::ScholarAuditor;
use crate::text::Prose;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BookMentions {
    pub book: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AutonomyLadderRung {
    pub level: u8,
    pub description: String,
    /// Counted in the chapters: "L3" and "Level 3".
    pub mentions: Vec<BookMentions>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BookClaims {
    pub book: String,
    /// `file:line: claim`.
    pub claims: Vec<String>,
}

/// A compound that the books write in more than one way.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TermVariants {
    pub hyphenated: String,
    pub hyphenated_count: usize,
    pub open_count: usize,
    pub closed_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FleetHarmonizationReport {
    pub total_books: usize,
    pub total_chapters: usize,
    pub total_word_count: usize,
    pub total_open_claims: usize,
    pub autonomy_ladder: Vec<AutonomyLadderRung>,
    pub open_claims: Vec<BookClaims>,
    pub term_variants: Vec<TermVariants>,
}

/// The levels as "On Hypercraft" defines them in chapter IX, `09-metacraft.md`.
pub const AUTONOMY_LEVELS: [&str; 5] = [
    "Humans write the code",
    "Agents write code against specs and checkers made by humans",
    "Agents write the specification by examining the incumbent, and choose targets from demand",
    "Agents build the checkers themselves",
    "The foundry improves its own method, rules and pipeline",
];

/// Compounds written both with a hyphen and without one, most frequent first.
pub fn term_variants(texts: &[String]) -> Vec<TermVariants> {
    let mut words: HashMap<String, usize> = HashMap::new();
    let mut pairs: HashMap<(String, String), usize> = HashMap::new();
    for text in texts {
        let prose = Prose::read(text);
        for s in &prose.sentences {
            let w = &prose.words[s.words.clone()];
            for x in w {
                *words.entry(x.norm.clone()).or_default() += 1;
            }
            for (a, b) in w.iter().zip(w.iter().skip(1)) {
                // Only a space between them, so "clean. Room" is no compound.
                if text[a.end..b.start].trim().is_empty() {
                    *pairs.entry((a.norm.clone(), b.norm.clone())).or_default() += 1;
                }
            }
        }
    }
    let mut out: Vec<TermVariants> = words
        .iter()
        .filter_map(|(word, n)| {
            let (a, b) = word.split_once('-')?;
            if b.contains('-') || a.len() < 3 || b.len() < 3 {
                return None;
            }
            let open = pairs
                .get(&(a.to_string(), b.to_string()))
                .copied()
                .unwrap_or(0);
            let closed = words.get(&format!("{a}{b}")).copied().unwrap_or(0);
            (open + closed > 0).then(|| TermVariants {
                hyphenated: word.clone(),
                hyphenated_count: *n,
                open_count: open,
                closed_count: closed,
            })
        })
        .collect();
    out.sort_by(|a, b| {
        let total = |t: &TermVariants| t.hyphenated_count + t.open_count + t.closed_count;
        total(b)
            .cmp(&total(a))
            .then_with(|| a.hyphenated.cmp(&b.hyphenated))
    });
    out
}

/// How often a text names each level, as "L3" or as "Level 3".
fn level_mentions(text: &str) -> [usize; 5] {
    let mut out = [0; 5];
    let mut previous = "";
    for token in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
    {
        let digit = match token.strip_prefix('L') {
            Some(d) => Some(d),
            None if previous.eq_ignore_ascii_case("level") => Some(token),
            None => None,
        };
        if let Some(n) = digit.and_then(|d| d.parse::<usize>().ok()) {
            if n < out.len() {
                out[n] += 1;
            }
        }
        previous = token;
    }
    out
}

pub struct FleetHarmonizer;

impl FleetHarmonizer {
    pub fn audit_fleet_corpus(repos_dir: &Path) -> FleetHarmonizationReport {
        let books = FleetBookAuditor::scan_fleet_books(repos_dir);
        let mut mentions: BTreeMap<usize, Vec<BookMentions>> = BTreeMap::new();
        let mut open_claims = Vec::new();
        let mut texts = Vec::new();

        for book in &books {
            let slug = &book.manifest.slug;
            let mut levels = [0; 5];
            let mut claims = Vec::new();
            for ch in &book.chapters {
                let path = Path::new(&book.book_dir)
                    .join("chapters")
                    .join(&ch.file_name);
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for (total, n) in levels.iter_mut().zip(level_mentions(&text)) {
                    *total += n;
                }
                claims.extend(
                    ScholarAuditor::extract_claims(&ch.file_name, &text)
                        .into_iter()
                        .map(|c| format!("{}:{}: {}", c.file_name, c.line_number, c.claim_text)),
                );
                texts.push(text);
            }
            for (level, count) in levels.into_iter().enumerate().filter(|(_, n)| *n > 0) {
                mentions.entry(level).or_default().push(BookMentions {
                    book: slug.clone(),
                    count,
                });
            }
            if !claims.is_empty() {
                open_claims.push(BookClaims {
                    book: slug.clone(),
                    claims,
                });
            }
        }

        FleetHarmonizationReport {
            total_books: books.len(),
            total_chapters: books.iter().map(|b| b.total_chapters).sum(),
            total_word_count: books.iter().map(|b| b.total_words).sum(),
            total_open_claims: open_claims.iter().map(|b| b.claims.len()).sum(),
            autonomy_ladder: AUTONOMY_LEVELS
                .iter()
                .enumerate()
                .map(|(level, text)| AutonomyLadderRung {
                    level: level as u8,
                    description: (*text).to_string(),
                    mentions: mentions.remove(&level).unwrap_or_default(),
                })
                .collect(),
            open_claims,
            term_variants: term_variants(&texts),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_counted_in_both_spellings() {
        assert_eq!(
            level_mentions("From L1/L2 to Level 3. Then L3, not L30 or HTML5 or level nine."),
            [0, 1, 1, 2, 0]
        );
    }

    #[test]
    fn variants_need_two_spellings() {
        let v = term_variants(&[
            "A clean-room team. The clean room held. Well-known facts.".to_string(),
            "They built a cleanroom. It was clean. Room was short.".to_string(),
        ]);
        assert_eq!(v.len(), 1);
        assert_eq!(
            (v[0].hyphenated_count, v[0].open_count, v[0].closed_count),
            (1, 1, 1)
        );
    }
}
