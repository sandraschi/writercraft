//! Readability: Flesch Reading Ease and Flesch-Kincaid grade.
//!
//! Both formulas were made for English. Syllables are estimated from vowel groups, so treat a
//! score as a rough guide and never as a verdict. Headings, tables and code are not counted.

use crate::text::Prose;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReadabilityAudit {
    pub total_words: usize,
    pub total_sentences: usize,
    pub total_syllables: usize,
    pub words_per_sentence: f64,
    pub syllables_per_word: f64,
    pub flesch_reading_ease: f64,
    pub flesch_kincaid_grade: f64,
    pub readability_band: String,
    pub detected_cliches_and_ai_tells: Vec<AiTellMatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AiTellMatch {
    pub phrase: String,
    pub count: usize,
    pub category: String,
}

const STOCK: &str = "Stock phrase";
const SENSORY: &str = "Sensory cliche";
const FORMAL: &str = "Stiff wording";

const PHRASES: &[(&str, &str)] = &[
    ("a testament to", STOCK),
    ("beacon of hope", STOCK),
    ("delve into", STOCK),
    ("delve", STOCK),
    ("tapestry of", STOCK),
    ("ever-evolving", STOCK),
    ("pivotal moment", STOCK),
    ("nexus of", STOCK),
    ("uncharted waters", STOCK),
    ("eyes darkened with", SENSORY),
    ("shivers ran down", SENSORY),
    ("breath he didn't realize", SENSORY),
    ("breath she didn't realize", SENSORY),
    ("in summary", FORMAL),
    ("it is important to remember", FORMAL),
];

pub struct ReadabilityAuditor;

impl ReadabilityAuditor {
    /// Estimates the syllables of an English word from its vowel groups.
    pub fn count_syllables_in_word(raw: &str) -> usize {
        let clean: String = raw
            .chars()
            .filter(|c| c.is_alphabetic())
            .flat_map(char::to_lowercase)
            .collect();
        if clean.chars().count() <= 3 {
            return 1;
        }
        let mut count = 0;
        let mut after_vowel = false;
        for c in clean.chars() {
            let vowel = matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
            if vowel && !after_vowel {
                count += 1;
            }
            after_vowel = vowel;
        }
        if clean.ends_with('e') && !clean.ends_with("le") && count > 1 {
            count -= 1;
        }
        count.max(1)
    }

    pub fn audit(text: &str) -> ReadabilityAudit {
        let prose = Prose::read(text);
        let total_words = prose.words.len();
        let total_sentences = prose.sentences.len();
        let total_syllables: usize = prose
            .words
            .iter()
            .map(|w| Self::count_syllables_in_word(&w.norm))
            .sum();

        let detected = PHRASES
            .iter()
            .filter_map(|(phrase, category)| {
                let count = prose.find_phrase(phrase).len();
                (count > 0).then(|| AiTellMatch {
                    phrase: (*phrase).to_string(),
                    count,
                    category: (*category).to_string(),
                })
            })
            .collect();

        if total_words == 0 {
            return ReadabilityAudit {
                total_words,
                total_sentences,
                total_syllables,
                words_per_sentence: 0.0,
                syllables_per_word: 0.0,
                flesch_reading_ease: 0.0,
                flesch_kincaid_grade: 0.0,
                readability_band: "No prose to score".into(),
                detected_cliches_and_ai_tells: detected,
            };
        }

        let words_per_sentence = total_words as f64 / total_sentences.max(1) as f64;
        let syllables_per_word = total_syllables as f64 / total_words as f64;
        let ease = 206.835 - 1.015 * words_per_sentence - 84.6 * syllables_per_word;
        let grade = 0.39 * words_per_sentence + 11.8 * syllables_per_word - 15.59;
        let band = match ease {
            e if e >= 90.0 => "Very easy",
            e if e >= 70.0 => "Easy, plain English",
            e if e >= 60.0 => "Standard, most fiction",
            e if e >= 40.0 => "Difficult, college level",
            _ => "Very difficult, academic",
        };

        ReadabilityAudit {
            total_words,
            total_sentences,
            total_syllables,
            words_per_sentence,
            syllables_per_word,
            flesch_reading_ease: ease,
            flesch_kincaid_grade: grade,
            readability_band: band.to_string(),
            detected_cliches_and_ai_tells: detected,
        }
    }
}
