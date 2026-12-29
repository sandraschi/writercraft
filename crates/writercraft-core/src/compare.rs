//! How a chapter compares with the classics: a handful of counts, each with the range that
//! nine tenths of the classics' pages keep to.
//!
//! This says "your pages differ from these", never "a machine wrote this". Studies agree that no
//! such count proves who wrote a text, and that careful, formal writers get accused wrongly. The
//! measures are the ones that told human stories from model drafts in our own trial of 2026-12-30;
//! `docs/PROSE_RULES.md` has the numbers and what was dropped.

use crate::classics::{story, STORIES};
use crate::text::{Prose, Word};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::ops::Range;
use std::sync::OnceLock;

/// Counts depend on length, so texts are compared in stretches of about this many words.
const WINDOW: usize = 500;
/// A shorter text says too little.
pub const MIN_WORDS: usize = 300;

/// What human and model stories were found to differ in most, as questions to the writer. The
/// shares are in `docs/PROSE_RULES.md`.
pub const QUESTIONS: [&str; 8] = [
    "Does the story say what it means anywhere? What is lost if that sentence goes?",
    "Does it end with someone at peace with things? What would an open or ugly ending do?",
    "Is there anything beside the main thread: a second worry, a person with plans of their own?",
    "Could you call the main character good without a second thought? What have they done wrong?",
    "Do people talk to win an argument, or also past each other, about nothing, to hide something?",
    "Is a feeling ever simply named, or does it always sit in a throat or a chest?",
    "Where does the story jump: in time, in place, from one thought to another, without a bridge?",
    "What in it could only come from you: a real street, a real job, something somebody said?",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Measure {
    OpeningVariety,
    SubjectFirst,
    SentenceVariation,
    ParagraphVariation,
    Names,
    Comparisons,
    Smells,
    Quiet,
    Dialogue,
}

impl Measure {
    pub const ALL: [Measure; 9] = [
        Self::OpeningVariety,
        Self::SubjectFirst,
        Self::SentenceVariation,
        Self::ParagraphVariation,
        Self::Names,
        Self::Comparisons,
        Self::Smells,
        Self::Quiet,
        Self::Dialogue,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OpeningVariety => "Different first words",
            Self::SubjectFirst => "Sentences starting with the, a or a pronoun",
            Self::SentenceVariation => "Unevenness of sentences",
            Self::ParagraphVariation => "Unevenness of paragraphs",
            Self::Names => "Names",
            Self::Comparisons => "Comparisons (like a, as if)",
            Self::Smells => "Smells",
            Self::Quiet => "Silence and quiet",
            Self::Dialogue => "Direct speech",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Self::OpeningVariety | Self::SubjectFirst => "% of sentences",
            Self::SentenceVariation | Self::ParagraphVariation => "% of the average length",
            Self::Names => "different ones in 1,000 words",
            Self::Comparisons | Self::Smells | Self::Quiet => "in 1,000 words",
            Self::Dialogue => "% of words",
        }
    }

    /// What to try when a chapter lies on this side of the range.
    fn advice(self, place: Standing) -> &'static str {
        match (self, place) {
            (_, Standing::Inside) => "",
            (Self::OpeningVariety, Standing::Below) => {
                "Many sentences begin alike. Start some with a time, a place, a thing or a verb."
            }
            (Self::SubjectFirst, Standing::Above) => {
                "Nearly every sentence begins with who or what. Start some with when, where or And."
            }
            (Self::SentenceVariation, Standing::Below) => {
                "The sentences are close in length. Join two that belong together; cut one short."
            }
            (Self::ParagraphVariation, Standing::Below) => {
                "The paragraphs are close in length. Let one run on, and give a line its own."
            }
            (Self::Names, Standing::Below) => {
                "Few names. Name the street, the ship, the brand of tea, the neighbour."
            }
            (Self::Comparisons, Standing::Above) => {
                "Many comparisons. Keep the one that shows something new and cut the others."
            }
            (Self::Smells, Standing::Above) => {
                "Many smells, a favourite of language models. One in a scene is often enough."
            }
            (Self::Quiet, Standing::Above) => {
                "Much silence. Let something make a noise, or let someone speak."
            }
            (Self::Dialogue, Standing::Below) => "Little speech. Could two people say part of it?",
            _ => "Unlike the classics, which need not be a fault.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Standing {
    Below,
    Inside,
    Above,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub measure: Measure,
    pub label: String,
    pub unit: String,
    pub yours: f64,
    /// The range of the classics, and their middle value.
    pub low: f64,
    pub middle: f64,
    pub high: f64,
    pub standing: Standing,
    pub advice: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Comparison {
    pub words: usize,
    /// What the text was compared with.
    pub reference: String,
    pub rows: Vec<Row>,
}

impl Comparison {
    pub fn outside(&self) -> usize {
        let out = |r: &&Row| r.standing != Standing::Inside;
        self.rows.iter().filter(out).count()
    }
}

type Counts = [f64; Measure::ALL.len()];

const SUBJECTS: &[&str] = &[
    "the", "a", "an", "he", "she", "it", "they", "i", "we", "you", "his", "her", "their", "my",
];
const SMELLS: &[&str] = &[
    "smell", "smells", "smelled", "smelt", "smelling", "scent", "scents", "scented", "odor",
    "odour", "odors", "odours", "stench", "reek", "reeked", "reeking", "stank", "aroma",
];
const QUIET: &[&str] = &[
    "silence",
    "silent",
    "silently",
    "quiet",
    "quietly",
    "stillness",
    "hush",
    "hushed",
    "soundless",
];

/// True where word `i` begins "like a", "as if" or "as though".
pub(crate) fn starts_comparison(words: &[Word], i: usize) -> bool {
    let at = |j: usize| words.get(j).map_or("", |w| w.norm.as_str());
    let next = at(i + 1);
    // "I like a walk", "would you like some tea"
    let verb = i.checked_sub(1).is_some_and(|j| {
        let before = at(j);
        matches!(before, "i" | "you" | "we" | "they" | "would" | "to")
            || before.ends_with("'d")
            || before.ends_with("n't")
    });
    match words[i].norm.as_str() {
        "like" => !verb && matches!(next, "a" | "an" | "some" | "something"),
        "as" => matches!(next, "if" | "though"),
        _ => false,
    }
}

fn percent(part: usize, whole: usize) -> f64 {
    100.0 * part as f64 / whole.max(1) as f64
}

/// Standard deviation as a percentage of the mean.
fn unevenness(lengths: &[usize]) -> f64 {
    let n = lengths.len().max(1) as f64;
    let mean = lengths.iter().sum::<usize>() as f64 / n;
    if mean == 0.0 {
        return 0.0;
    }
    let var = lengths
        .iter()
        .map(|l| (*l as f64 - mean).powi(2))
        .sum::<f64>()
        / n;
    100.0 * var.sqrt() / mean
}

fn count(prose: &Prose, spoken: &[bool], paragraphs: &[Range<usize>]) -> Counts {
    let range = paragraphs[0].start..paragraphs[paragraphs.len() - 1].end;
    let words = &prose.words[range.clone()];
    let per_thousand = |n: usize| 1000.0 * n as f64 / words.len().max(1) as f64;
    let sentences: Vec<_> = prose
        .sentences
        .iter()
        .filter(|s| range.contains(&s.words.start))
        .collect();
    let first: Vec<&str> = sentences
        .iter()
        .map(|s| prose.words[s.words.start].norm.as_str())
        .collect();
    let different: HashSet<&str> = first.iter().copied().collect();
    let small: HashSet<&str> = words
        .iter()
        .filter(|w| !w.capitalised)
        .map(|w| w.norm.as_str())
        .collect();
    let bare = |w: &Word| w.norm.trim_end_matches("'s").to_string();
    // A capital at the start of a sentence says nothing, so those words are left out.
    let starts: HashSet<usize> = sentences.iter().map(|s| s.start).collect();
    let names: HashSet<String> = words
        .iter()
        .filter(|w| w.capitalised && w.norm.len() > 2 && !starts.contains(&w.start))
        .map(bare)
        .filter(|n| !small.contains(n.as_str()) && !n.starts_with("i'"))
        .collect();
    let among = |list: &[&str]| {
        words
            .iter()
            .filter(|w| list.contains(&w.norm.as_str()))
            .count()
    };
    let lengths: Vec<usize> = sentences.iter().map(|s| s.len()).collect();
    let blocks: Vec<usize> = paragraphs.iter().map(|p| p.len()).collect();
    Measure::ALL.map(|m| match m {
        Measure::OpeningVariety => percent(different.len(), first.len()),
        Measure::SubjectFirst => percent(
            first.iter().filter(|w| SUBJECTS.contains(w)).count(),
            first.len(),
        ),
        Measure::SentenceVariation => unevenness(&lengths),
        Measure::ParagraphVariation => unevenness(&blocks),
        Measure::Names => per_thousand(names.len()),
        Measure::Comparisons => per_thousand(
            (0..words.len())
                .filter(|i| starts_comparison(words, *i))
                .count(),
        ),
        Measure::Smells => per_thousand(among(SMELLS)),
        Measure::Quiet => per_thousand(among(QUIET)),
        Measure::Dialogue => percent(
            spoken[range.clone()].iter().filter(|s| **s).count(),
            words.len(),
        ),
    })
}

/// The counts for each stretch of about [`WINDOW`] words, cut between paragraphs.
fn windows(text: &str) -> Vec<Counts> {
    let prose = Prose::read(text);
    let spoken = crate::revision::spoken_words(text, &prose);
    let words = &prose.words;
    let mut out = Vec::new();
    let mut paragraphs: Vec<Range<usize>> = Vec::new();
    let mut from = 0;
    let mut held = 0;
    for i in 0..words.len() {
        let last = i + 1 == words.len();
        let ends = last || text[words[i].end..words[i + 1].start].matches('\n').count() > 1;
        if !ends {
            continue;
        }
        paragraphs.push(from..i + 1);
        held += i + 1 - from;
        from = i + 1;
        if held >= WINDOW || (last && held >= MIN_WORDS) {
            out.push(count(&prose, &spoken, &paragraphs));
            paragraphs.clear();
            held = 0;
        }
    }
    out
}

/// The value below which a share `p` of the values lies.
fn quantile(values: &mut [f64], p: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    let last = values.len().saturating_sub(1);
    values
        .get((p * last as f64).round() as usize)
        .copied()
        .unwrap_or(0.0)
}

fn shelf() -> &'static [Vec<Counts>] {
    static SHELF: OnceLock<Vec<Vec<Counts>>> = OnceLock::new();
    SHELF.get_or_init(|| STORIES.iter().map(|s| windows(s.text)).collect())
}

/// Compares a text with one of the classics, or with all of them. `None` when it is shorter than
/// [`MIN_WORDS`] or when there is no such story.
pub fn compare(text: &str, slug: Option<&str>) -> Option<Comparison> {
    let (reference, theirs): (String, Vec<Counts>) = match slug {
        None => (
            "the classic short stories".into(),
            shelf().iter().flatten().copied().collect(),
        ),
        Some(slug) => {
            let story = story(slug)?;
            let at = STORIES.iter().position(|s| s.slug == slug)?;
            (
                format!("{} by {}", story.title, story.author),
                shelf()[at].clone(),
            )
        }
    };
    beside(text, reference, &theirs)
}

/// Compares a text with another one the writer has at hand, such as an older chapter or a story
/// that may not be shipped with the program. `None` when either is shorter than [`MIN_WORDS`].
pub fn compare_with(text: &str, name: &str, reference: &str) -> Option<Comparison> {
    beside(text, name.into(), &windows(reference))
}

fn beside(text: &str, reference: String, theirs: &[Counts]) -> Option<Comparison> {
    if theirs.is_empty() {
        return None;
    }
    rows(text, theirs).map(|(words, rows)| Comparison {
        words,
        reference,
        rows,
    })
}

fn rows(text: &str, theirs: &[Counts]) -> Option<(usize, Vec<Row>)> {
    let ours = windows(text);
    if ours.is_empty() {
        return None;
    }
    // A single story has only a few stretches: take its whole range.
    let edge = if theirs.len() < 20 { 0.0 } else { 0.05 };
    let rows = Measure::ALL
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let mut a: Vec<f64> = ours.iter().map(|c| c[i]).collect();
            let mut b: Vec<f64> = theirs.iter().map(|c| c[i]).collect();
            let yours = quantile(&mut a, 0.5);
            let (low, high) = (quantile(&mut b, edge), quantile(&mut b, 1.0 - edge));
            let standing = if yours < low {
                Standing::Below
            } else if yours > high {
                Standing::Above
            } else {
                Standing::Inside
            };
            Row {
                measure: *m,
                label: m.label().into(),
                unit: m.unit().into(),
                yours,
                low,
                middle: quantile(&mut b, 0.5),
                high,
                standing,
                advice: m.advice(standing).into(),
            }
        })
        .collect();
    Some((Prose::read(text).words.len(), rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page with the habits of a model draft: every sentence of one length and one opening.
    fn flat_page() -> String {
        "She crossed the room like a ghost in the silence. She smelled the salt in the cold air. \
         She held the lamp as if it were a child. She waited for the sound of the water.\n\n"
            .repeat(12)
    }

    fn standing(c: &Comparison, m: Measure) -> Standing {
        c.rows.iter().find(|r| r.measure == m).unwrap().standing
    }

    #[test]
    fn a_flat_page_lies_outside_the_classics() {
        let c = compare(&flat_page(), None).unwrap();
        for (m, side) in [
            (Measure::OpeningVariety, Standing::Below),
            (Measure::SubjectFirst, Standing::Above),
            (Measure::SentenceVariation, Standing::Below),
            (Measure::ParagraphVariation, Standing::Below),
            (Measure::Comparisons, Standing::Above),
            (Measure::Smells, Standing::Above),
            (Measure::Quiet, Standing::Above),
        ] {
            assert_eq!(standing(&c, m), side, "{m:?}");
        }
        assert!(c
            .rows
            .iter()
            .all(|r| r.advice.is_empty() == (r.standing == Standing::Inside)));
    }

    /// Each classic is held against the others, so the test can fail.
    #[test]
    fn a_classic_lies_mostly_inside_the_range_of_the_others() {
        let mut total = 0;
        for (i, s) in STORIES.iter().enumerate() {
            let others: Vec<Counts> = shelf()
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .flat_map(|(_, w)| w.iter().copied())
                .collect();
            let (_, rows) = rows(s.text, &others).unwrap();
            let outside: Vec<&str> = rows
                .iter()
                .filter(|r| r.standing != Standing::Inside)
                .map(|r| r.label.as_str())
                .collect();
            assert!(outside.len() <= 3, "{}: {outside:?}", s.slug);
            total += outside.len();
        }
        assert!(total <= 14, "{total} in fourteen stories");
    }

    #[test]
    fn one_story_can_be_the_reference() {
        let c = compare(STORIES[0].text, Some(STORIES[0].slug)).unwrap();
        assert_eq!(c.reference, "The Tell-Tale Heart by Edgar Allan Poe");
        assert_eq!(c.outside(), 0);
        assert!(compare(STORIES[0].text, Some("no-such-story")).is_none());
    }

    #[test]
    fn a_text_of_ones_own_can_be_the_reference() {
        let own = STORIES[4].text;
        let c = compare_with(own, "mine.md", own).unwrap();
        assert_eq!((c.reference.as_str(), c.outside()), ("mine.md", 0));
        assert!(compare_with(own, "mine.md", "Too short.").is_none());
        assert!(compare_with("Too short.", "mine.md", own).is_none());
    }

    #[test]
    fn a_short_text_is_not_compared() {
        assert!(compare("", None).is_none());
        assert!(compare("She went out. It rained.", None).is_none());
    }

    #[test]
    fn line_ends_of_windows_make_the_same_paragraphs() {
        let text = STORIES[3].text;
        assert_eq!(
            compare(text, None),
            compare(&text.replace('\n', "\r\n"), None)
        );
    }
}
