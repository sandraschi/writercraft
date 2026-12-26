//! Style audit: one grade and a list of findings for a whole text.
//!
//! The finding of patterns is done by [`crate::revision`]; this module holds the word lists,
//! picks the findings that mark machine-like prose and turns them into a grade.

use crate::revision::{revise, FindingKind};
use crate::text::{line_of, Prose};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ViolationKind {
    Claudeism,
    ReflexiveTriad,
    ContrastFrame,
    MoralizingWrapup,
    HedgingPileup,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StyleViolation {
    pub kind: ViolationKind,
    pub line_number: usize,
    pub matched_text: String,
    pub explanation: String,
    pub remedy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StyleAudit {
    pub total_violations: usize,
    pub claude_tells_count: usize,
    pub triads_count: usize,
    pub contrast_frames_count: usize,
    /// Standard deviation of sentence length divided by the mean; 0 for a single sentence.
    pub cadence_score: f64,
    pub rhetorical_grade: String,
    pub violations: Vec<StyleViolation>,
    pub cribsheet_recommendations: Vec<String>,
}

/// Other forms of a listed word, so "delved" is found as well as "delve".
pub(crate) const TELL_FORMS: &[(&str, &[&str])] = &[
    ("delve", &["delves", "delved", "delving"]),
    ("tapestry", &["tapestries"]),
    ("symphony", &["symphonies"]),
    ("beacon", &["beacons"]),
    ("game-changer", &["game-changers", "game-changing"]),
    ("paradigm shift", &["paradigm shifts"]),
    ("resonate", &["resonates", "resonated", "resonating"]),
    ("synergy", &["synergies"]),
    (
        "underscore",
        &["underscores", "underscored", "underscoring"],
    ),
    ("showcase", &["showcases", "showcased", "showcasing"]),
    ("testament to", &["testaments to"]),
];

/// Fewer sentences than this say nothing about rhythm.
const RHYTHM_MIN: usize = 5;

pub struct StyleLinter;

impl StyleLinter {
    /// Stock phrases of language models, and of people in a hurry, with a way out of each.
    pub const CLAUDE_TELLS: &'static [(&'static str, &'static str)] = &[
        ("loadbearing", "Say what depends on it."),
        ("load-bearing", "Say what depends on it."),
        (
            "delve",
            "Try \"look at\", \"read\" or \"dig\", or start with what was found.",
        ),
        ("tapestry", "Name the threads instead."),
        ("testament to", "Give the evidence and stop there."),
        ("nuanced", "State the distinction you have in mind."),
        ("multifaceted", "Name the sides that matter."),
        ("interplay", "Say who acts on whom."),
        ("dance of", "Say what the two sides do."),
        ("symphony", "Name the parts, or cut it."),
        ("pivotal", "Show what turned."),
        ("crucial", "Say what fails without it."),
        ("beacon", "Name the guide or the example."),
        ("game-changer", "Say what is different now."),
        ("paradigm shift", "Describe the change."),
        ("ever-evolving", "Say what changed, and when."),
        ("fast-paced world", "Cut it."),
        ("in today's", "Start with the subject."),
        ("in essence", "Cut it and keep the rest of the sentence."),
        ("at the end of the day", "Cut it, unless it is evening."),
        ("make no mistake", "Cut it. The statement can stand alone."),
        ("let's be clear", "Cut it and be clear."),
        ("buckle up", "Cut it."),
        ("here's the thing", "Cut it and say the thing."),
        ("resonate", "Say who was moved, and to do what."),
        ("holistic", "Name what is included."),
        (
            "sovereign",
            "For software, say \"local\" or \"offline\". Kings may keep it.",
        ),
        ("synergy", "Say what each side gains."),
        ("seamlessly", "Cut it, or describe the joint."),
        ("seamless", "Cut it, or describe the joint."),
        ("meticulously", "Show one careful act."),
        ("underscore", "Try \"show\", or let the fact speak."),
        ("showcase", "Try \"show\"."),
        ("whispers of", "Say who whispers, or what the sound was."),
        (
            "shivers down",
            "Find the reaction only this character would have.",
        ),
        (
            "eyes darkened with",
            "Describe what the face or the hand does.",
        ),
        ("breath he didn't realize", "Cut it. Everyone has read it."),
        ("breath she didn't realize", "Cut it. Everyone has read it."),
    ];

    pub const HEDGES: &'static [&'static str] = &[
        "it is important to note",
        "it's important to note",
        "it is worth noting",
        "worth noting that",
        "it could be argued",
        "arguably",
        "perhaps",
        "in a sense",
        "to some extent",
        "may potentially",
        "might possibly",
    ];

    const WRAPUPS: &'static [&'static str] = &["in conclusion", "ultimately", "as we look to"];

    pub fn lint(text: &str) -> StyleAudit {
        let report = revise(text);
        let prose = Prose::read(text);
        let mut violations: Vec<StyleViolation> = report
            .findings
            .into_iter()
            .filter_map(|f| {
                let kind = match f.kind {
                    FindingKind::StockPhrase => ViolationKind::Claudeism,
                    FindingKind::Hedge => ViolationKind::HedgingPileup,
                    FindingKind::Contrast => ViolationKind::ContrastFrame,
                    FindingKind::Triad => ViolationKind::ReflexiveTriad,
                    _ => return None,
                };
                Some(StyleViolation {
                    kind,
                    line_number: f.line,
                    matched_text: f.text,
                    explanation: f.kind.about().to_string(),
                    remedy: f.note,
                })
            })
            .collect();

        // A closing sermon: one of the last three sentences opens with a summing-up phrase.
        let from = prose.sentences.len().saturating_sub(3);
        for s in &prose.sentences[from..] {
            let opening = prose.words[s.words.clone()]
                .iter()
                .take(4)
                .map(|w| w.norm.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            if Self::WRAPUPS.iter().any(|w| opening.starts_with(w)) {
                violations.push(StyleViolation {
                    kind: ViolationKind::MoralizingWrapup,
                    line_number: line_of(text, s.start),
                    matched_text: text[s.start..s.end].chars().take(60).collect(),
                    explanation: "The ending explains what the text already said.".into(),
                    remedy: "Stop at the last thing that happens.".into(),
                });
            }
        }

        let count = |k: ViolationKind| violations.iter().filter(|v| v.kind == k).count();
        let claude_tells_count = count(ViolationKind::Claudeism);
        let triads_count = count(ViolationKind::ReflexiveTriad);
        let contrast_frames_count = count(ViolationKind::ContrastFrame);
        let cadence_score = if report.mean_sentence > 0.0 {
            report.sentence_spread / report.mean_sentence
        } else {
            0.0
        };
        let monotone = report.sentences >= RHYTHM_MIN && cadence_score < 0.35;

        // Findings per thousand words, so a long chapter is not punished for its length. Very
        // short texts are treated as 250 words.
        let total_violations = violations.len();
        let density = total_violations as f64 * 1000.0 / report.words.max(250) as f64;
        let rhetorical_grade = if report.words == 0 {
            "none (no prose to grade)"
        } else if total_violations == 0 && !monotone {
            "A+ (no findings)"
        } else if density <= 2.0 && !monotone {
            "A (a few findings)"
        } else if density <= 5.0 {
            "B (some habits showing)"
        } else if density <= 12.0 {
            "C (many stock patterns)"
        } else {
            "D (reads as machine-made)"
        }
        .to_string();

        let mut advice = Vec::new();
        if claude_tells_count > 0 {
            advice.push(format!(
                "Replace or cut the {claude_tells_count} stock phrases first; they are the quickest to fix."
            ));
        }
        if contrast_frames_count > 0 {
            advice.push(
                "Read each \"not X, but Y\" without its first half. Keep the half that is needed."
                    .to_string(),
            );
        }
        if triads_count > 1 {
            advice.push(format!(
                "{triads_count} lists of three. Cut the weakest item in every second one."
            ));
        }
        if monotone {
            advice.push(
                "The sentences are nearly all the same length. Join two, and break one.".into(),
            );
        }

        StyleAudit {
            total_violations,
            claude_tells_count,
            triads_count,
            contrast_frames_count,
            cadence_score,
            rhetorical_grade,
            violations,
            cribsheet_recommendations: advice,
        }
    }
}
