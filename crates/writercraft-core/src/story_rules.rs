//! Rules of the revision pass for stories: comparisons in a heap, feelings told by body parts,
//! blended feelings, and endings that explain themselves.
//!
//! Each was measured before it was kept; see `docs/PROSE_RULES.md`.

use crate::compare::starts_comparison;
use crate::revision::FindingKind;
use crate::text::{Prose, Sentence};
use std::ops::Range;

/// A finding as a range of words.
pub(crate) type Mark = (FindingKind, Range<usize>, &'static str);

/// Two comparisons closer than this are a heap.
const COMPARISON_GAP: usize = 60;
/// How much of the end of a text counts as its ending.
const ENDING_WORDS: usize = 120;

/// What bodies do in stock scenes, by part.
const BODY: &[(&[&str], &[&str])] = &[
    (
        &["heart", "pulse"],
        &[
            "pounded",
            "pounding",
            "hammered",
            "hammering",
            "raced",
            "racing",
            "thudded",
            "thudding",
            "thumped",
            "thumping",
            "lurched",
            "skipped",
            "sank",
            "quickened",
            "clenched",
            "stuttered",
            "ached",
        ],
    ),
    (
        &["breath"],
        &[
            "hitched",
            "hitching",
            "caught",
            "quickened",
            "shaky",
            "shuddering",
            "ragged",
        ],
    ),
    (
        &["chest", "throat", "stomach", "gut"],
        &[
            "tightened",
            "tightening",
            "tight",
            "constricted",
            "churned",
            "churning",
            "knotted",
            "lurched",
            "twisted",
            "clenched",
            "heaved",
        ],
    ),
    (
        &["jaw"],
        &["tightened", "tightening", "clenched", "clenching", "tight"],
    ),
    (&["knuckles"], &["white", "whitened", "whitening"]),
    (
        &["hands", "hand", "fingers"],
        &["trembled", "trembling", "shook", "shaking"],
    ),
    (
        &["voice"],
        &[
            "trembled",
            "trembling",
            "cracked",
            "cracking",
            "wavered",
            "shaking",
            "shook",
        ],
    ),
    (
        &["shoulders"],
        &["slumped", "slumping", "sagged", "sagging", "tensed"],
    ),
    (&["eyes"], &["widened", "widening"]),
];

const BLENDS: &[&str] = &[
    "a sense of",
    "a mix of",
    "a mixture of",
    "a wave of",
    "a surge of",
    "a pang of",
    "a flicker of",
    "a hint of",
    "a newfound",
];

const EXPLAINED: &[&str] = &[
    "in the end",
    "more than just",
    "a reminder",
    "a symbol of",
    "for now",
    "was enough",
    "would always",
    "would never forget",
    "would never be the same",
    "learned that",
    "learned the",
    "the importance of",
    "the value of",
    "the meaning of",
    "the power of",
    "proving that",
    "a new sense of",
    "for the first time in",
];

fn body(prose: &Prose, s: &Sentence) -> Option<Range<usize>> {
    let w = &prose.words;
    s.words.clone().find_map(|i| {
        let (_, acts) = BODY
            .iter()
            .find(|(parts, _)| parts.contains(&w[i].norm.as_str()))?;
        let does = |j: &usize| acts.contains(&w[*j].norm.as_str());
        // "her heart was pounding", "clenched his jaw"
        let after = (i + 1..(i + 4).min(s.words.end)).find(does);
        let before = (i.saturating_sub(2).max(s.words.start)..i).find(does);
        after.map(|j| i..j + 1).or(before.map(|j| j..i + 1))
    })
}

pub(crate) fn marks(prose: &Prose) -> Vec<Mark> {
    let mut out: Vec<Mark> = Vec::new();
    let mut last: Option<usize> = None;
    for s in &prose.sentences {
        for i in s.words.clone() {
            if i + 1 < s.words.end && starts_comparison(&prose.words, i) {
                if last.is_some_and(|l| i - l <= COMPARISON_GAP) {
                    out.push((
                        FindingKind::Comparison,
                        i..(i + 5).min(s.words.end),
                        "The second comparison in a few lines. Keep the better one.",
                    ));
                }
                last = Some(i);
            }
        }
        if let Some(r) = body(prose, s) {
            out.push((
                FindingKind::BodyFeeling,
                r,
                "A stock sign of feeling. Name the feeling, or let the person do something only \
                 they would do.",
            ));
        }
    }
    for phrase in BLENDS {
        for r in prose.find_phrase(phrase) {
            let end = (r.end + 1).min(prose.words.len());
            out.push((
                FindingKind::VagueFeeling,
                r.start..end,
                "A measured dose of feeling. Say what it is, or what it makes the person do.",
            ));
        }
    }
    let from = prose.words.len().saturating_sub(ENDING_WORDS);
    for phrase in EXPLAINED {
        for r in prose.find_phrase(phrase) {
            if r.start >= from {
                out.push((
                    FindingKind::ToldMeaning,
                    r,
                    "The ending says what the story meant. Try stopping at the last thing that \
                     happens.",
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::classics::{passages, Place, STORIES};
    use crate::revision::{revise, FindingKind};

    fn found(text: &str, kind: FindingKind) -> Vec<String> {
        revise(text)
            .findings
            .into_iter()
            .filter(|f| f.kind == kind)
            .map(|f| f.text)
            .collect()
    }

    // The examples are from model drafts of 2026-12-29 and 2026-12-30.
    #[test]
    fn a_second_comparison_close_by_is_marked_but_a_lone_one_is_not() {
        let two = "It was a wet, grinding noise, like a saw going through stone. It did not move \
                   like a person. The door stayed shut.";
        assert_eq!(found(two, FindingKind::Comparison), ["like a person"]);
        let two = "The lamp pulsed like a steady heartbeat. He sat as if he had been nailed there.";
        assert_eq!(found(two, FindingKind::Comparison), ["as if he had been"]);
        let far = format!(
            "He sat like a stone. {} She sang like a bird.",
            "The rain went on and the road was empty. ".repeat(8)
        );
        assert!(found(&far, FindingKind::Comparison).is_empty());
        assert!(found("I like a walk. I like a drink.", FindingKind::Comparison).is_empty());
    }

    #[test]
    fn feelings_shown_by_stock_body_parts() {
        let body = |t| found(t, FindingKind::BodyFeeling);
        assert_eq!(body("Her heart was pounding now."), ["heart was pounding"]);
        assert_eq!(body("He clenched his jaw."), ["clenched his jaw"]);
        assert_eq!(
            body("\"It's yours,\" she said, her voice cracking."),
            ["voice cracking"]
        );
        assert!(body("He put his hand on the gate and shook the snow from it.").is_empty());
        assert!(body("She caught the last train. His breath smelled of beer.").is_empty());
    }

    #[test]
    fn blended_feelings() {
        assert_eq!(
            found(
                "Henry boarded the ferry, feeling a mix of gratitude and nostalgia.",
                FindingKind::VagueFeeling
            ),
            ["a mix of gratitude"]
        );
        assert!(found("She sold a mixture for coughs.", FindingKind::VagueFeeling).is_empty());
    }

    #[test]
    fn an_ending_that_explains_itself() {
        let told = |t: &str| found(t, FindingKind::ToldMeaning);
        assert_eq!(
            told("In the end, the box was more than just a box."),
            ["In the end", "more than just"]
        );
        let early = format!(
            "In the end he went. {}",
            "Rain fell on the empty road all night. ".repeat(20)
        );
        assert!(told(&early).is_empty());
    }

    /// The rules must leave good prose mostly alone, or they are worth nothing.
    #[test]
    fn the_classics_are_mostly_left_alone() {
        let words: usize = STORIES
            .iter()
            .map(|s| s.text.split_whitespace().count())
            .sum();
        for (kind, limit) in [
            (FindingKind::Comparison, 6.0),
            (FindingKind::BodyFeeling, 4.0),
            (FindingKind::VagueFeeling, 3.0),
        ] {
            let hits: Vec<String> = STORIES.iter().flat_map(|s| found(s.text, kind)).collect();
            let rate = hits.len() as f64 * 10_000.0 / words as f64;
            println!("{kind:?}: {rate:.1} in 10,000 words");
            assert!(
                rate <= limit,
                "{kind:?}: {rate:.1} in 10,000 words: {hits:?}"
            );
        }
        let endings = passages().into_iter().filter(|p| p.place == Place::Ending);
        let told: Vec<String> = STORIES
            .iter()
            .map(|s| s.text.to_string())
            .chain(endings.map(|p| p.text))
            .flat_map(|t| found(&t, FindingKind::ToldMeaning))
            .collect();
        assert!(told.len() <= 2, "{told:?}");
    }
}
