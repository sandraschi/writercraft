//! Word frequency analysis for WriterCraft.
//!
//! Ported from the `wordstat` reference implementation and keeps its
//! semantics: a word is a run of Unicode letters (plus combining marks, so a
//! decomposed accent stays inside its token), optionally joined by an
//! apostrophe (straight `'` or typographic `\u{2019}`). Digits, underscores and
//! punctuation separate tokens and are never part of one. Ties are broken
//! alphabetically by code point, matching the reference implementation.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Common English function words. Filtering these is the difference between a
/// useful list and "the, and, of, a".
pub const STOPWORDS_EN: &[&str] = &[
    "a",
    "about",
    "after",
    "again",
    "all",
    "also",
    "am",
    "an",
    "and",
    "any",
    "are",
    "as",
    "at",
    "be",
    "because",
    "been",
    "before",
    "being",
    "both",
    "but",
    "by",
    "can",
    "could",
    "did",
    "do",
    "does",
    "doing",
    "done",
    "down",
    "during",
    "each",
    "even",
    "few",
    "for",
    "from",
    "further",
    "had",
    "has",
    "have",
    "having",
    "he",
    "her",
    "here",
    "hers",
    "herself",
    "him",
    "himself",
    "his",
    "how",
    "i",
    "if",
    "in",
    "into",
    "is",
    "it",
    "its",
    "itself",
    "just",
    "me",
    "more",
    "most",
    "my",
    "myself",
    "no",
    "nor",
    "not",
    "now",
    "of",
    "off",
    "on",
    "once",
    "only",
    "or",
    "other",
    "our",
    "ours",
    "ourselves",
    "out",
    "over",
    "own",
    "same",
    "she",
    "should",
    "so",
    "some",
    "such",
    "than",
    "that",
    "the",
    "their",
    "theirs",
    "them",
    "themselves",
    "then",
    "there",
    "these",
    "they",
    "this",
    "those",
    "through",
    "to",
    "too",
    "under",
    "until",
    "up",
    "very",
    "was",
    "we",
    "were",
    "what",
    "when",
    "where",
    "which",
    "while",
    "who",
    "whom",
    "why",
    "will",
    "with",
    "would",
    "you",
    "your",
    "yours",
    "yourself",
    "yourselves",
];

/// One row of a frequency table.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WordFrequency {
    pub word: String,
    pub count: usize,
}

/// Result of analysing a text.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WordFreqReport {
    /// Every token found, before stopword filtering.
    pub total_tokens: usize,
    /// Tokens left after stopword filtering.
    pub counted_tokens: usize,
    /// Tokens dropped because they were stopwords.
    pub stopped_tokens: usize,
    /// Distinct words left after filtering.
    pub unique_words: usize,
    /// The requested top-N slice.
    pub top: Vec<WordFrequency>,
}

/// Analyze `text` and return its most frequent words.
///
/// `top` is clamped to the number of distinct words; `0` yields an empty list.
/// `stopwords` are matched case-insensitively regardless of `ignore_case`.
pub fn analyze(
    text: &str,
    top: usize,
    ignore_case: bool,
    stopwords: Option<&[String]>,
) -> WordFreqReport {
    let (counts, report) = count_words(&[text], ignore_case, stopwords);
    let mut report = report;
    report.top = top_words(&counts, top);
    report
}

/// Count words across `texts`.
///
/// Returns the frequency table plus a report with the `top` field left empty,
/// so callers can ask for whatever slice they need without counting twice.
pub fn count_words(
    texts: &[&str],
    ignore_case: bool,
    stopwords: Option<&[String]>,
) -> (BTreeMap<String, usize>, WordFreqReport) {
    let stop: Vec<String> = stopwords
        .map(|words| words.iter().map(|w| w.to_lowercase()).collect())
        .unwrap_or_default();

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_tokens = 0usize;
    let mut stopped_tokens = 0usize;

    for text in texts {
        for token in tokenize(text, ignore_case) {
            total_tokens += 1;
            if !stop.is_empty() && stop.iter().any(|s| s == &token.to_lowercase()) {
                stopped_tokens += 1;
                continue;
            }
            *counts.entry(token).or_insert(0) += 1;
        }
    }

    let report = WordFreqReport {
        total_tokens,
        counted_tokens: total_tokens - stopped_tokens,
        stopped_tokens,
        unique_words: counts.len(),
        top: Vec::new(),
    };
    (counts, report)
}

/// The `n` most frequent words: count descending, ties alphabetically.
pub fn top_words(counts: &BTreeMap<String, usize>, n: usize) -> Vec<WordFrequency> {
    if n == 0 {
        return Vec::new();
    }
    let mut rows: Vec<WordFrequency> = counts
        .iter()
        .map(|(word, count)| WordFrequency {
            word: word.clone(),
            count: *count,
        })
        .collect();
    rows.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(&b.word)));
    rows.truncate(n);
    rows
}

/// Built-in English stopword list as owned strings.
pub fn default_stopwords() -> Vec<String> {
    STOPWORDS_EN.iter().map(|w| (*w).to_string()).collect()
}

/// Load a stopword file: one word per line, blanks skipped, lowercased.
///
/// A leading UTF-8 BOM is tolerated; unreadable files yield an empty list
/// rather than an error, because a missing optional list should not break a
/// chapter analysis.
pub fn load_stopwords_file(path: &std::path::Path) -> Vec<String> {
    let raw = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => return Vec::new(),
    };
    raw.trim_start_matches('\u{feff}')
        .lines()
        .map(|line| line.trim().to_lowercase())
        .filter(|line| !line.is_empty())
        .collect()
}

/// Split `text` into unicode-aware word tokens.
pub fn tokenize(text: &str, ignore_case: bool) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        let joins_word = is_letter(c)
            || (is_mark(c) && !current.is_empty())
            || (is_apostrophe(c)
                && !current.is_empty()
                && chars.peek().is_some_and(|next| is_letter(*next)));
        if joins_word {
            current.push(c);
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }

    if ignore_case {
        for token in &mut tokens {
            *token = token.to_lowercase();
        }
    }
    tokens
}

fn is_letter(c: char) -> bool {
    c.is_alphabetic()
}

/// Combining marks that must stay attached to their base letter.
fn is_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

fn is_apostrophe(c: char) -> bool {
    c == '\'' || c == '\u{2019}'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        tokenize(text, false)
    }

    #[test]
    fn apostrophes_join_words() {
        assert_eq!(
            words("Don't stop, it's fine"),
            ["Don't", "stop", "it's", "fine"]
        );
        assert_eq!(words("don\u{2019}t stop"), ["don\u{2019}t", "stop"]);
    }

    #[test]
    fn bare_and_edge_apostrophes_are_separators() {
        assert_eq!(words("'quoted' -- ' both"), ["quoted", "both"]);
        assert_eq!(words("rock 'n' roll"), ["rock", "n", "roll"]);
    }

    #[test]
    fn digits_and_underscores_separate_tokens() {
        assert_eq!(words("abc123def _x_ 3.14"), ["abc", "def", "x"]);
    }

    #[test]
    fn unicode_letters_are_one_token_each() {
        let text = "Grüße aus Wien: Oméga, Привет, 日本語, café";
        assert_eq!(
            words(text),
            ["Grüße", "aus", "Wien", "Oméga", "Привет", "日本語", "café"]
        );
    }

    #[test]
    fn decomposed_accent_stays_in_its_token() {
        assert_eq!(words("cafe\u{301} au lait"), ["cafe\u{301}", "au", "lait"]);
    }

    #[test]
    fn ignore_case_folds_tokens() {
        assert_eq!(tokenize("The THE the", true), ["the", "the", "the"]);
        assert_eq!(tokenize("The THE", false), ["The", "THE"]);
    }

    #[test]
    fn counting_is_case_sensitive_by_default() {
        let (counts, report) = count_words(&["the The the"], false, None);
        assert_eq!(counts.get("the"), Some(&2));
        assert_eq!(counts.get("The"), Some(&1));
        assert_eq!(report.total_tokens, 3);
    }

    #[test]
    fn ignore_case_counts_fold_together() {
        let (counts, _) = count_words(&["the The the"], true, None);
        assert_eq!(counts.get("the"), Some(&3));
    }

    #[test]
    fn stopwords_are_case_insensitive() {
        let stops = vec!["the".to_string(), "and".to_string()];
        let (counts, report) = count_words(&["The cat and the dog"], false, Some(&stops));
        assert_eq!(counts.len(), 2);
        assert_eq!(report.stopped_tokens, 3);
        assert_eq!(report.counted_tokens, 2);
    }

    #[test]
    fn ties_break_alphabetically() {
        let (counts, _) = count_words(&["b a c c"], false, None);
        let rows = top_words(&counts, 10);
        assert_eq!(
            rows,
            vec![
                WordFrequency {
                    word: "c".into(),
                    count: 2
                },
                WordFrequency {
                    word: "a".into(),
                    count: 1
                },
                WordFrequency {
                    word: "b".into(),
                    count: 1
                },
            ]
        );
    }

    #[test]
    fn top_truncates_and_zero_is_empty() {
        let (counts, _) = count_words(&["a a b c"], false, None);
        assert_eq!(top_words(&counts, 2).len(), 2);
        assert!(top_words(&counts, 0).is_empty());
    }

    #[test]
    fn empty_text_reports_zeroes() {
        let report = analyze("", 10, true, None);
        assert_eq!(report.total_tokens, 0);
        assert_eq!(report.unique_words, 0);
        assert!(report.top.is_empty());
    }

    #[test]
    fn default_stopwords_all_lowercase_ascii() {
        for word in default_stopwords() {
            assert_eq!(word, word.to_lowercase());
            assert!(word.is_ascii());
        }
    }
}
