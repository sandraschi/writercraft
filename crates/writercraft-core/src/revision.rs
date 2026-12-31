//! The revision pass: places in a draft worth a second look, each with its exact position.
//!
//! These are rules and word lists. They find habits, not mistakes: a passive may be the right
//! choice and an echo may be deliberate. Nothing here changes the text.

use crate::style_guide::{StyleLinter, TELL_FORMS};
use crate::text::{line_of, Prose, Word};
use crate::wordfreq::default_stopwords;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FindingKind {
    StockPhrase,
    Contrast,
    Triad,
    Hedge,
    FilterWord,
    AdverbTag,
    Passive,
    Echo,
    LongSentence,
    SameOpening,
    EvenRhythm,
    Staccato,
    Comparison,
    BodyFeeling,
    VagueFeeling,
    ToldMeaning,
}

impl FindingKind {
    pub const ALL: [FindingKind; 16] = [
        Self::StockPhrase,
        Self::Contrast,
        Self::Triad,
        Self::Hedge,
        Self::FilterWord,
        Self::AdverbTag,
        Self::Passive,
        Self::Echo,
        Self::LongSentence,
        Self::SameOpening,
        Self::EvenRhythm,
        Self::Staccato,
        Self::Comparison,
        Self::BodyFeeling,
        Self::VagueFeeling,
        Self::ToldMeaning,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::StockPhrase => "Stock phrases",
            Self::Contrast => "Not X, but Y",
            Self::Triad => "Lists of three",
            Self::Hedge => "Hedges",
            Self::FilterWord => "Filter verbs",
            Self::AdverbTag => "Adverbs on dialogue",
            Self::Passive => "Passive voice",
            Self::Echo => "Echoes",
            Self::LongSentence => "Long sentences",
            Self::SameOpening => "Same opening",
            Self::EvenRhythm => "Even rhythm",
            Self::Staccato => "Staccato",
            Self::Comparison => "Heaped comparisons",
            Self::BodyFeeling => "Feelings by body part",
            Self::VagueFeeling => "Blended feelings",
            Self::ToldMeaning => "Explained ending",
        }
    }

    /// What the rule looks for and why a writer might care.
    pub fn about(self) -> &'static str {
        match self {
            Self::StockPhrase => "Phrases that language models and tired writers reach for first.",
            Self::Contrast => "Denying one thing to assert another. Often the denial can go.",
            Self::Triad => "Three items by reflex. Ask whether the third one earns its place.",
            Self::Hedge => "Words that soften a claim. Keep the ones you mean.",
            Self::FilterWord => {
                "\"She saw the door open\" puts the character between reader and door."
            }
            Self::AdverbTag => "The line of dialogue should usually carry the tone by itself.",
            Self::Passive => "The person who acts is missing or comes last.",
            Self::Echo => "The same uncommon word again within thirty words.",
            Self::LongSentence => "More than forty-five words. Read it aloud once.",
            Self::SameOpening => "Three or more sentences in a row start with the same word.",
            Self::EvenRhythm => "Five sentences in a row of nearly the same length.",
            Self::Staccato => "Three or more short sentences in a row, outside dialogue.",
            Self::Comparison => "Two comparisons (like a, as if) within sixty words.",
            Self::BodyFeeling => {
                "Pounding hearts, tight jaws, white knuckles: the stock signs of feeling."
            }
            Self::VagueFeeling => {
                "A mix of this and that, a sense of something, a wave of something else."
            }
            Self::ToldMeaning => "The last hundred words say what the story meant.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub kind: FindingKind,
    /// Byte offsets into the text that was read.
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub text: String,
    pub note: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RevisionReport {
    pub words: usize,
    pub sentences: usize,
    pub mean_sentence: f64,
    pub sentence_spread: f64,
    /// Share of words inside double quotes, 0 to 1.
    pub dialogue_share: f64,
    /// Words in each sentence, with the byte offset where it starts.
    pub rhythm: Vec<(usize, usize)>,
    pub findings: Vec<Finding>,
}

impl RevisionReport {
    pub fn count(&self, kind: FindingKind) -> usize {
        self.findings.iter().filter(|f| f.kind == kind).count()
    }
}

const PRONOUNS: &[&str] = &["i", "he", "she", "they", "we", "you", "it"];
const FILTER_VERBS: &[&str] = &[
    "saw",
    "heard",
    "felt",
    "noticed",
    "watched",
    "realized",
    "realised",
    "wondered",
    "seemed",
    "thought",
    "knew",
    "decided",
    "remembered",
    "observed",
    "sensed",
];
const SAID: &[&str] = &[
    "said",
    "asked",
    "replied",
    "whispered",
    "shouted",
    "muttered",
    "answered",
    "cried",
    "murmured",
    "snapped",
    "added",
    "called",
    "yelled",
];
const BE: &[&str] = &["is", "are", "was", "were", "be", "been", "being"];
const IRREGULAR: &[&str] = &[
    "made",
    "done",
    "given",
    "taken",
    "written",
    "seen",
    "known",
    "held",
    "kept",
    "left",
    "told",
    "found",
    "brought",
    "built",
    "sent",
    "shown",
    "broken",
    "chosen",
    "driven",
    "drawn",
    "hidden",
    "lost",
    "sold",
    "thrown",
    "worn",
    "caught",
    "taught",
    "bought",
    "paid",
    "led",
    "forgotten",
    "eaten",
    "beaten",
    "bitten",
    "stolen",
    "torn",
    "shot",
    "struck",
];
/// Words in -ed that are mostly plain adjectives after "be".
const NOT_PASSIVE: &[&str] = &[
    "tired",
    "bored",
    "excited",
    "interested",
    "supposed",
    "used",
    "scared",
    "worried",
    "pleased",
    "red",
    "naked",
    "sacred",
    "wicked",
    "surprised",
    "married",
    "need",
    "indeed",
    "hundred",
    "convinced",
    "ashamed",
    "delighted",
    "bed",
    "shed",
];
const NOT_ADVERB: &[&str] = &[
    "only", "family", "reply", "early", "holy", "ugly", "lovely", "emily",
];
const CONTRAST_STARTS: &[&str] = &["it", "this", "that", "they", "he", "she", "these", "those"];
const ARTICLES: &[&str] = &["the", "a", "an"];
const IRREGULAR_PAST: &[(&str, &str)] = &[
    ("feel", "felt"),
    ("go", "went"),
    ("make", "made"),
    ("take", "took"),
    ("come", "came"),
    ("become", "became"),
    ("give", "gave"),
    ("see", "saw"),
    ("know", "knew"),
    ("think", "thought"),
    ("say", "said"),
    ("tell", "told"),
    ("find", "found"),
    ("keep", "kept"),
    ("leave", "left"),
    ("lose", "lost"),
    ("bring", "brought"),
    ("build", "built"),
    ("hold", "held"),
    ("mean", "meant"),
    ("write", "wrote"),
    ("speak", "spoke"),
    ("stand", "stood"),
    ("run", "ran"),
];

const ECHO_WINDOW: usize = 30;
const LONG_SENTENCE: usize = 45;
const STACCATO_WORDS: usize = 5;
/// One sentence of a staccato run may be this long.
const STACCATO_LONGEST: usize = 8;

/// True when `past` is the past tense of `verb`: carry and carried, stop and stopped.
fn is_past_of(past: &str, verb: &str) -> bool {
    if IRREGULAR_PAST.contains(&(verb, past)) {
        return true;
    }
    let Some(stem) = past.strip_suffix("ed") else {
        return false;
    };
    let doubled = |s: &str| s.strip_prefix(verb).is_some_and(|x| verb.ends_with(x));
    stem == verb
        || verb.strip_suffix('e') == Some(stem)
        || verb
            .strip_suffix('y')
            .is_some_and(|v| stem.strip_suffix('i') == Some(v))
        || (stem.len() == verb.len() + 1 && doubled(stem))
}

struct Pass<'a> {
    text: &'a str,
    prose: &'a Prose,
    out: Vec<Finding>,
}

impl Pass<'_> {
    fn add(&mut self, kind: FindingKind, start: usize, end: usize, note: String) {
        self.out.push(Finding {
            kind,
            start,
            end,
            line: line_of(self.text, start),
            text: self.text[start..end]
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
            note,
        });
    }
    fn words(&self) -> &[Word] {
        &self.prose.words
    }
    fn gap(&self, i: usize) -> &str {
        &self.text[self.words()[i].end..self.words()[i + 1].start]
    }

    fn phrases(&mut self) {
        let prose = self.prose;
        for (tell, remedy) in StyleLinter::CLAUDE_TELLS {
            let forms = TELL_FORMS
                .iter()
                .filter(|(base, _)| base == tell)
                .flat_map(|(_, forms)| forms.iter().copied());
            for phrase in std::iter::once(*tell).chain(forms) {
                for r in prose.find_phrase(phrase) {
                    let (a, b) = (prose.words[r.start].start, prose.words[r.end - 1].end);
                    self.add(FindingKind::StockPhrase, a, b, (*remedy).to_string());
                }
            }
        }
        for hedge in StyleLinter::HEDGES {
            for r in prose.find_phrase(hedge) {
                let (a, b) = (prose.words[r.start].start, prose.words[r.end - 1].end);
                self.add(
                    FindingKind::Hedge,
                    a,
                    b,
                    "Say it plainly, or say what makes you unsure.".into(),
                );
            }
        }
    }

    fn contrast(&mut self) {
        let prose = self.prose;
        for (n, s) in prose.sentences.iter().enumerate() {
            let w = &prose.words[s.words.clone()];
            let hit = w.iter().enumerate().find_map(|(i, word)| {
                let negated = word.norm == "not" || word.norm.ends_with("n't");
                if !negated {
                    return None;
                }
                let next = w.get(i + 1).map(|x| x.norm.as_str()).unwrap_or("");
                let intensified = matches!(next, "just" | "only" | "merely" | "simply");
                let rest = &w[i + 1..];
                if intensified && rest.iter().any(|x| x.norm == "but") {
                    return Some(s.end);
                }
                // "It is not a tool; it is a way of life" and the same over two sentences.
                let after_be = word.norm != "don't"
                    && (word.norm != "not" || i > 0 && BE.contains(&w[i - 1].norm.as_str()))
                    && !matches!(
                        word.norm.as_str(),
                        "didn't"
                            | "can't"
                            | "couldn't"
                            | "won't"
                            | "wouldn't"
                            | "hadn't"
                            | "haven't"
                            | "doesn't"
                            | "shouldn't"
                    );
                let at = |from: &[Word], k: usize| {
                    from.get(k).map(|x| x.norm.clone()).unwrap_or_default()
                };
                let restart = |from: &[Word]| {
                    let (first, second) = (at(from, 0), at(from, 1));
                    after_be
                        && ((CONTRAST_STARTS.contains(&first.as_str())
                            && BE.contains(&second.as_str()))
                            || matches!(
                                first.as_str(),
                                "it's" | "that's" | "they're" | "he's" | "she's"
                            ))
                };
                // "It didn't carry freight; it carried ghosts" and "He didn't just drive; he flew".
                let answered = |from: &[Word]| {
                    let (first, second) = (at(from, 0), at(from, 1));
                    let subject = PRONOUNS.contains(&first.as_str())
                        || CONTRAST_STARTS.contains(&first.as_str());
                    let same_verb = word.norm == "didn't" && is_past_of(&second, next);
                    let goes_further = intensified && !second.is_empty() && second != "didn't";
                    subject && (same_verb || goes_further)
                };
                for j in i + 1..w.len().saturating_sub(1) {
                    let gap = &self.text[w[j].end..w[j + 1].start];
                    let speech = gap.contains(['"', '\u{201c}', '\u{201d}']);
                    if gap.contains([',', ';', ':', '-', '\u{2013}', '\u{2014}'])
                        && (restart(&w[j + 1..]) || (!speech && answered(&w[j + 1..])))
                    {
                        return Some(s.end);
                    }
                }
                let next_s = prose.sentences.get(n + 1)?;
                let between = &self.text[s.end..next_s.start];
                if between.contains("\n\n") {
                    return None;
                }
                let claim = &prose.words[next_s.words.clone()];
                // A long denial counts when one noun answers another: "They weren't the ... .
                // These were the ...".
                let noun_for_noun = i <= 2
                    && CONTRAST_STARTS.contains(&w[0].norm.as_str())
                    && ARTICLES.contains(&next)
                    && ARTICLES.contains(&at(claim, 2).as_str());
                let speech = between.contains(['"', '\u{201c}', '\u{201d}']);
                ((restart(claim) && (s.len() <= 14 || noun_for_noun))
                    || (!speech && answered(claim)))
                .then_some(next_s.end)
            });
            if let Some(end) = hit {
                self.add(
                    FindingKind::Contrast,
                    s.start,
                    end,
                    "Try it with the denial cut and only the claim left.".into(),
                );
            }
        }
    }

    fn triads(&mut self) {
        for s in &self.prose.sentences {
            let r = s.words.clone();
            let commas: Vec<usize> = (r.start..r.end.saturating_sub(1))
                .filter(|&i| self.gap(i).trim_start().starts_with(','))
                .collect();
            for (n, &second) in commas.iter().enumerate() {
                let joins = matches!(self.words()[second + 1].norm.as_str(), "and" | "or");
                if !joins || n == 0 {
                    continue;
                }
                let first = commas[n - 1];
                let close = |a: usize, b: usize| b - a <= 4;
                // A comma just before the first item means the list has four or more.
                let longer = n >= 2 && close(commas[n - 2], first);
                if !close(first, second) || longer || second + 2 >= r.end {
                    continue;
                }
                let start = self.words()[first].start;
                let end = self.words()[second + 2].end;
                self.add(
                    FindingKind::Triad,
                    start,
                    end,
                    "Would two be stronger, or one exact word?".into(),
                );
            }
        }
    }

    fn verbs(&mut self) {
        let prose = self.prose;
        for s in &prose.sentences {
            let r = s.words.clone();
            for i in r.start..r.end {
                let w = &prose.words[i];
                let next = (i + 1 < r.end).then(|| &prose.words[i + 1]);
                if i > r.start
                    && FILTER_VERBS.contains(&w.norm.as_str())
                    && PRONOUNS.contains(&prose.words[i - 1].norm.as_str())
                {
                    self.add(
                        FindingKind::FilterWord,
                        prose.words[i - 1].start,
                        w.end,
                        "Show what was seen, heard or felt, and drop the verb of noticing.".into(),
                    );
                }
                let Some(next) = next else { continue };
                let adverb = |w: &Word| {
                    w.norm.ends_with("ly")
                        && w.norm.len() > 4
                        && !NOT_ADVERB.contains(&w.norm.as_str())
                };
                let plain = !self.gap(i).contains(['.', ',', '"', '\u{201d}']);
                if SAID.contains(&w.norm.as_str()) && adverb(next) && plain {
                    self.add(
                        FindingKind::AdverbTag,
                        w.start,
                        next.end,
                        "If the line itself sounds this way, the adverb can go.".into(),
                    );
                }
                if BE.contains(&w.norm.as_str()) {
                    let mut j = i + 1;
                    if adverb(&prose.words[j]) || prose.words[j].norm == "not" {
                        j += 1;
                    }
                    if j < r.end {
                        let p = &prose.words[j].norm;
                        let participle = (p.ends_with("ed")
                            && p.len() > 3
                            && !NOT_PASSIVE.contains(&p.as_str()))
                            || IRREGULAR.contains(&p.as_str());
                        let joined =
                            !self.text[w.end..prose.words[j].start].contains([',', ';', '.', ':']);
                        if participle && joined {
                            self.add(
                                FindingKind::Passive,
                                w.start,
                                prose.words[j].end,
                                "Who does it? Name them if it matters.".into(),
                            );
                        }
                    }
                }
            }
        }
    }

    fn echoes(&mut self) {
        let stops: HashSet<String> = default_stopwords().into_iter().collect();
        let prose = self.prose;
        // A word that is always capitalised is a name; names have to repeat.
        let mut lower: HashSet<&str> = HashSet::new();
        for w in &prose.words {
            if !w.capitalised {
                lower.insert(&w.norm);
            }
        }
        let mut last: HashMap<&str, usize> = HashMap::new();
        for (i, w) in prose.words.iter().enumerate() {
            let word = w.norm.as_str();
            if word.chars().count() < 5
                || stops.contains(word)
                || !lower.contains(word)
                || word.contains('\'')
                || word.contains(|c: char| c.is_ascii_digit())
            {
                continue;
            }
            if let Some(prev) = last.insert(word, i) {
                let distance = i - prev;
                if distance <= ECHO_WINDOW {
                    self.add(
                        FindingKind::Echo,
                        w.start,
                        w.end,
                        format!("Also {distance} words earlier."),
                    );
                }
            }
        }
    }

    fn rhythm(&mut self) {
        let s = &self.prose.sentences;
        for x in s {
            if x.len() > LONG_SENTENCE {
                self.add(
                    FindingKind::LongSentence,
                    x.start,
                    x.end,
                    format!("{} words.", x.len()),
                );
            }
        }
        let first = |i: usize| self.prose.words[s[i].words.start].norm.as_str();
        let mut i = 0;
        let mut runs = Vec::new();
        while i < s.len() {
            let mut j = i + 1;
            while j < s.len() && first(j) == first(i) {
                j += 1;
            }
            if j - i >= 3 {
                runs.push((i, j, first(i).to_string()));
            }
            i = j;
        }
        for (i, j, word) in runs {
            self.add(
                FindingKind::SameOpening,
                s[i].start,
                s[j - 1].end,
                format!("{} sentences in a row open with \"{word}\".", j - i),
            );
        }
        let mut i = 0;
        while i + 5 <= s.len() {
            let mut j = i;
            let (mut lo, mut hi) = (usize::MAX, 0);
            while j < s.len() {
                let n = s[j].len();
                if hi.max(n) - lo.min(n) > 3 {
                    break;
                }
                lo = lo.min(n);
                hi = hi.max(n);
                j += 1;
            }
            if j - i >= 5 && lo >= 6 {
                self.add(
                    FindingKind::EvenRhythm,
                    s[i].start,
                    s[j - 1].end,
                    format!("{} sentences in a row of {lo} to {hi} words.", j - i),
                );
                i = j;
            } else {
                i += 1;
            }
        }
    }

    fn staccato(&mut self) {
        let prose = self.prose;
        let s = &prose.sentences;
        let spoken = spoken_words(self.text, prose);
        let first = |i: usize| &prose.words[s[i].words.start].norm;
        // A number first is most often the number of a list item.
        let told = |i: usize| {
            !spoken[s[i].words.start] && !first(i).starts_with(|c: char| c.is_ascii_digit())
        };
        // Only a full stop and space may stand between: no quote, list mark or new paragraph.
        let joined = |i: usize| {
            let gap = &self.text[prose.words[s[i].words.end - 1].end..s[i + 1].start];
            !gap.contains("\n\n")
                && gap.contains(['.', '!', '?', '\u{2026}'])
                && gap
                    .chars()
                    .all(|c| c.is_whitespace() || matches!(c, '.' | '!' | '?' | '\u{2026}'))
        };
        // Three in a row: two of them very short, or all short with the same word first.
        let beat = |i: usize| {
            let three = i..i + 3;
            let very = three
                .clone()
                .filter(|&k| s[k].len() <= STACCATO_WORDS)
                .count();
            three
                .clone()
                .all(|k| told(k) && s[k].len() <= STACCATO_LONGEST)
                && joined(i)
                && joined(i + 1)
                && (very >= 2 || three.clone().all(|k| first(k) == first(i)))
        };
        let mut runs: Vec<Range<usize>> = Vec::new();
        for i in (0..s.len().saturating_sub(2)).filter(|&i| beat(i)) {
            match runs.last_mut() {
                Some(run) if i < run.end => run.end = i + 3,
                _ => runs.push(i..i + 3),
            }
        }
        for mut run in runs {
            // An ordinary sentence before or after a run that stands without it is not part of it.
            let extra =
                |k: usize, next: usize| s[k].len() > STACCATO_WORDS && first(k) != first(next);
            while run.len() > 3 && extra(run.end - 1, run.end - 2) {
                run.end -= 1;
            }
            while run.len() > 3 && extra(run.start, run.start + 1) {
                run.start += 1;
            }
            self.add(
                FindingKind::Staccato,
                s[run.start].start,
                s[run.end - 1].end,
                "Do they make one point together? Try it as one sentence.".into(),
            );
        }
    }
}

/// For each word, whether it stands between double quotes. Quotes pair up within a paragraph.
pub(crate) fn spoken_words(text: &str, prose: &Prose) -> Vec<bool> {
    let mut inside = false;
    let mut spoken = Vec::with_capacity(prose.words.len());
    let mut at = 0;
    for w in &prose.words {
        let gap = &text[at..w.start];
        if gap.contains("\n\n") {
            inside = false;
        }
        let tail = gap.rsplit("\n\n").next().unwrap_or(gap);
        for c in tail.chars() {
            match c {
                '"' => inside = !inside,
                '\u{201c}' => inside = true,
                '\u{201d}' => inside = false,
                _ => {}
            }
        }
        spoken.push(inside);
        at = w.end;
    }
    spoken
}

/// Share of words that stand between double quotes.
fn dialogue_share(text: &str, prose: &Prose) -> f64 {
    if prose.words.is_empty() {
        return 0.0;
    }
    let spoken = spoken_words(text, prose).into_iter().filter(|x| *x).count();
    spoken as f64 / prose.words.len() as f64
}

/// Reads the whole text and returns every finding in text order.
pub fn revise(text: &str) -> RevisionReport {
    let prose = Prose::read(text);
    let mut pass = Pass {
        text,
        prose: &prose,
        out: Vec::new(),
    };
    pass.phrases();
    pass.contrast();
    pass.triads();
    pass.verbs();
    pass.echoes();
    pass.rhythm();
    pass.staccato();
    for (kind, r, note) in crate::story_rules::marks(&prose) {
        let (a, b) = (prose.words[r.start].start, prose.words[r.end - 1].end);
        pass.add(kind, a, b, note.into());
    }
    let mut findings = pass.out;
    findings.sort_by_key(|f| (f.start, f.end));
    let (mean, spread) = prose.rhythm();
    RevisionReport {
        words: prose.words.len(),
        sentences: prose.sentences.len(),
        mean_sentence: mean,
        sentence_spread: spread,
        dialogue_share: dialogue_share(text, &prose),
        rhythm: prose.sentences.iter().map(|s| (s.len(), s.start)).collect(),
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<FindingKind> {
        revise(text).findings.iter().map(|f| f.kind).collect()
    }
    fn has(text: &str, kind: FindingKind) -> bool {
        kinds(text).contains(&kind)
    }

    #[test]
    fn finds_a_stock_phrase_next_to_punctuation() {
        let t = "He began to delve, and the tapestry\u{2014}old as it was\u{2014}held.";
        let r = revise(t);
        let found: Vec<&str> = r
            .findings
            .iter()
            .filter(|f| f.kind == FindingKind::StockPhrase)
            .map(|f| &t[f.start..f.end])
            .collect();
        assert_eq!(found, ["delve", "tapestry"]);
    }

    #[test]
    fn contrast_is_found_in_one_sentence_and_across_two() {
        assert!(has(
            "It is not just a tool, but a way of life.",
            FindingKind::Contrast
        ));
        assert!(has(
            "This is not a house; it is a verdict.",
            FindingKind::Contrast
        ));
        assert!(has(
            "The house was not empty. It was waiting.",
            FindingKind::Contrast
        ));
        assert!(!has(
            "He was not hungry, so he read the paper.",
            FindingKind::Contrast
        ));
        assert!(!has(
            "She did not go. It was raining.",
            FindingKind::Contrast
        ));
    }

    // Sentences a language model wrote on 2026-12-29 that the pass did not mark.
    #[test]
    fn contrast_with_a_past_tense_verb_said_twice() {
        assert!(has(
            "The 2:14 AM tram line didn\u{2019}t carry the weight of the city anymore; it carried its ghosts.",
            FindingKind::Contrast
        ));
    }

    #[test]
    fn contrast_with_didnt_just_and_no_but() {
        assert!(has(
            "He didn't just drive passengers; he transported souls in transit.",
            FindingKind::Contrast
        ));
    }

    #[test]
    fn contrast_after_a_long_denial_answered_by_these() {
        assert!(has(
            "They weren't the hurried businessmen of the morning rush or the exhausted students of \
             the evening commute. These were the weavers of the night.",
            FindingKind::Contrast
        ));
    }

    #[test]
    fn a_plain_negative_with_a_consequence_is_no_contrast() {
        assert!(!has(
            "He didn't have a key; he climbed in through the window.",
            FindingKind::Contrast
        ));
        assert!(!has(
            "The shops weren't open on the Sunday we arrived, so we ate what was left in the car. \
             These were cold sandwiches.",
            FindingKind::Contrast
        ));
        assert!(!has(
            "\"He didn't just leave,\" she said.",
            FindingKind::Contrast
        ));
    }

    #[test]
    fn past_tenses_are_matched_to_their_verbs() {
        for (past, verb) in [
            ("carried", "carry"),
            ("moved", "move"),
            ("stopped", "stop"),
            ("looked", "look"),
            ("felt", "feel"),
        ] {
            assert!(is_past_of(past, verb), "{past} {verb}");
        }
        assert!(!is_past_of("climbed", "have"));
        assert!(!is_past_of("cared", "carry"));
    }

    fn staccato(text: &str) -> Vec<String> {
        revise(text)
            .findings
            .into_iter()
            .filter(|f| f.kind == FindingKind::Staccato)
            .map(|f| f.text)
            .collect()
    }

    #[test]
    fn short_sentences_in_a_row_that_make_one_point_are_staccato() {
        let found = staccato(
            "We moved the cache to the second server last week and cut cold starts in half. \
             No hacks. No workarounds. That is the real win.",
        );
        // As with every finding, the last full stop is not part of it.
        assert_eq!(found, ["No hacks. No workarounds. That is the real win"]);
    }

    #[test]
    fn a_slightly_longer_sentence_does_not_hide_staccato() {
        assert_eq!(
            staccato(
                "No voices came. No footsteps came. There was no breath but her own. She waited."
            ),
            ["No voices came. No footsteps came. There was no breath but her own. She waited"]
        );
        // The same opening, one sentence past five words.
        assert_eq!(
            staccato("He knew the house. He knew the road. He knew what waited there now.").len(),
            1
        );
        // The same opening, all of them past five words.
        assert_eq!(
            staccato(
                "She thought of the empty house. She thought of the long road. She thought of \
                 her brother's face."
            )
            .len(),
            1
        );
    }

    #[test]
    fn the_classics_are_seldom_staccato() {
        for s in &crate::classics::STORIES {
            let n = staccato(s.text).len();
            // Poe's madman talks like that; the others hardly ever do.
            let most = if s.author.contains("Poe") { 8 } else { 4 };
            assert!(n <= most, "{}: {n}", s.slug);
        }
    }

    #[test]
    fn an_ordinary_sentence_beside_staccato_is_not_part_of_it() {
        assert_eq!(
            staccato(
                "She listened to the old house. No voices. No footsteps. No breath but her own. \
                 Then she went up to the second floor."
            ),
            ["No voices. No footsteps. No breath but her own"]
        );
    }

    #[test]
    fn plain_short_sentences_that_differ_are_not_staccato() {
        // Two of three past five words, with different openings.
        assert!(staccato(
            "The rain had stopped by the evening. Anna went down to the harbour. Nobody was there."
        )
        .is_empty());
        // The same opening, but one of them runs on.
        assert!(staccato(
            "He took his hat. He took his stick. He took the path along the river to the mill."
        )
        .is_empty());
    }
    #[test]
    fn list_items_and_one_long_speech_are_not_staccato() {
        assert!(staccato("- Salt.\n- Rope.\n- Tar.\n").is_empty());
        assert!(staccato("1. Salt.\n2. Rope.\n3. Tar.\n").is_empty());
        assert!(staccato("\"Go. Run. Hide in the barn,\" said Ann.").is_empty());
    }

    #[test]
    fn dialogue_and_a_single_short_sentence_are_not_staccato() {
        assert!(
            staccato("\"Where is he?\"\n\n\"Gone.\"\n\n\"When?\"\n\n\"Last night.\"").is_empty()
        );
        assert!(staccato(
            "Nobody spoke. The train left at nine with half of its carriages empty and the heating off."
        )
        .is_empty());
    }

    #[test]
    fn three_items_are_a_triad_but_two_or_four_are_not() {
        assert!(has(
            "The hall was cold, damp, and silent.",
            FindingKind::Triad
        ));
        assert!(!has(
            "He ran to the gate, and fell over the step.",
            FindingKind::Triad
        ));
        assert!(!has(
            "They sold salt, rope, tar, and candles.",
            FindingKind::Triad
        ));
    }

    #[test]
    fn filter_verbs_adverb_tags_and_passives() {
        assert!(has("She saw the door open.", FindingKind::FilterWord));
        assert!(!has("The blind man saw nothing.", FindingKind::FilterWord));
        assert!(has("\"Go,\" he said angrily.", FindingKind::AdverbTag));
        assert!(has("The letter was quietly burned.", FindingKind::Passive));
        assert!(has("The bridge was built in May.", FindingKind::Passive));
        assert!(!has("She was tired of the noise.", FindingKind::Passive));
    }

    #[test]
    fn echoes_ignore_names_and_distant_repeats() {
        assert!(has(
            "The lantern swung. He set the lantern down.",
            FindingKind::Echo
        ));
        assert!(!has(
            "Raskolnikov sat. Then Raskolnikov stood.",
            FindingKind::Echo
        ));
        assert!(!has(
            "On 2026-10-18 it rained. By 2026-10-18 it froze.",
            FindingKind::Echo
        ));
        let far = format!(
            "The lantern swung. {} The lantern died.",
            "It was so. ".repeat(12)
        );
        assert!(!has(&far, FindingKind::Echo));
    }

    #[test]
    fn rhythm_rules() {
        assert!(has(
            "He sat down. He ate his bread. He went to bed early.",
            FindingKind::SameOpening
        ));
        let even = "The cart rolled down the long hill. A boy ran along beside the wheel. \
                    Two women stood at the open gate. Nobody spoke until the dust had gone. \
                    Then someone laughed and shut the door.";
        assert!(has(even, FindingKind::EvenRhythm));
        assert!(has(
            &format!("It {} ended.", "went on ".repeat(25)),
            FindingKind::LongSentence
        ));
    }

    #[test]
    fn dialogue_share_counts_words_inside_quotes() {
        let r = revise("\"Come in here,\" said Ann.");
        assert!(
            (r.dialogue_share - 0.6).abs() < 1e-9,
            "{}",
            r.dialogue_share
        );
    }

    #[test]
    fn findings_are_ordered_and_slice_cleanly() {
        let t = "\u{201c}Caf\u{e9}s,\u{201d} she said softly. It was seen. It was not a caf\u{e9}; it was a b\u{fc}ro.";
        let r = revise(t);
        assert!(!r.findings.is_empty());
        assert!(r.findings.windows(2).all(|w| w[0].start <= w[1].start));
        for f in &r.findings {
            assert!(t.get(f.start..f.end).is_some());
        }
    }

    #[test]
    fn empty_text_gives_an_empty_report() {
        assert_eq!(revise(""), RevisionReport::default());
    }
}
