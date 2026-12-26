//! The essays on craft, built into the program so that they can be read offline.
//!
//! The texts live in `docs/essays/`. Length and reading time are counted from the text.

use serde::{Deserialize, Serialize};

/// Words a minute for an unhurried reader.
const READING_SPEED: usize = 220;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CraftEssayInfo {
    pub slug: String,
    pub title: String,
    pub subtitle: String,
    pub category: String,
    pub reading_time_mins: usize,
    pub word_count: usize,
    pub abstract_text: String,
}

#[derive(Debug, Clone, Copy)]
pub struct CraftEssay {
    pub slug: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub category: &'static str,
    pub reading_time_mins: usize,
    pub word_count: usize,
    pub abstract_text: &'static str,
    pub content_markdown: &'static str,
}

impl CraftEssay {
    pub fn to_info(&self) -> CraftEssayInfo {
        CraftEssayInfo {
            slug: self.slug.to_string(),
            title: self.title.to_string(),
            subtitle: self.subtitle.to_string(),
            category: self.category.to_string(),
            reading_time_mins: self.reading_time_mins,
            word_count: self.word_count,
            abstract_text: self.abstract_text.to_string(),
        }
    }
}

fn essay(
    slug: &'static str,
    title: &'static str,
    subtitle: &'static str,
    category: &'static str,
    abstract_text: &'static str,
    content_markdown: &'static str,
) -> CraftEssay {
    let word_count = content_markdown.split_whitespace().count();
    CraftEssay {
        slug,
        title,
        subtitle,
        category,
        reading_time_mins: word_count.div_ceil(READING_SPEED),
        word_count,
        abstract_text,
        content_markdown,
    }
}

pub fn all_essays() -> Vec<CraftEssay> {
    vec![
        essay(
            "dialectic",
            "Writing with a machine in the room",
            "Where the gulls come from, and twenty things to look for",
            "Working with models",
            "Why a language model writes the likely sentence, how to see that in your own pages, \
             and which jobs you can still hand over.",
            include_str!("../../../docs/essays/writing-with-a-machine.md"),
        ),
        essay(
            "canon",
            "Why some books last",
            "Dostoevsky, Dickens and the Brontë sisters at work",
            "Reading the classics",
            "They wrote fast and for money, like their forgotten rivals. What they did \
             differently, what was luck, and four things to try.",
            include_str!("../../../docs/essays/why-some-books-last.md"),
        ),
        essay(
            "frontier",
            "Writing minds larger than ours",
            "Gibson, Stephenson, Egan, Banks, and the novel nobody has written",
            "Science fiction",
            "You cannot think a better thought than you can think. The ways round this that have \
             worked, and where a novel of self-improvement could find its second act.",
            include_str!("../../../docs/essays/minds-larger-than-ours.md"),
        ),
        essay(
            "tropes",
            "A field guide to clichés",
            "One bed, two wires and a dead gull",
            "Tropes and satire",
            "Four genres teased, with a note on what each device is for, and all of them bolted \
             together into one terrible book.",
            include_str!("../../../docs/essays/a-field-guide-to-cliches.md"),
        ),
        essay(
            "publishing",
            "Ways to publish",
            "And one to think twice about",
            "Publishing",
            "Amazon, going wide, serials, scholarly presses: what each asks and gives, what you \
             must disclose, and some arithmetic on two hundred novels a year.",
            include_str!("../../../docs/essays/ways-to-publish.md"),
        ),
    ]
}

pub fn get_essay(slug: &str) -> Option<CraftEssay> {
    all_essays().into_iter().find(|e| {
        e.slug.eq_ignore_ascii_case(slug)
            || (e.slug == "frontier" && slug.eq_ignore_ascii_case("scifi"))
    })
}

pub fn list_essay_infos() -> Vec<CraftEssayInfo> {
    all_essays().into_iter().map(|e| e.to_info()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::revision::{revise, FindingKind};

    /// The essays warn against stock phrases, so outside examples they should have none.
    #[test]
    fn the_essays_follow_their_own_advice() {
        for e in all_essays() {
            assert!(
                !e.content_markdown
                    .contains(['\u{2013}', '\u{2014}', '\u{201C}', '\u{2019}']),
                "{}: typographic dash or quote",
                e.slug
            );
            if e.slug == "dialectic" {
                continue; // It quotes them.
            }
            let stock = revise(e.content_markdown)
                .findings
                .iter()
                .filter(|f| {
                    f.kind == FindingKind::StockPhrase && f.text.to_lowercase() != "sovereign"
                })
                .count();
            assert_eq!(stock, 0, "{}", e.slug);
        }
    }
}
