//! What a language model says about marked passages: a reason, and an edit the writer may take.
//!
//! Nothing here calls a model; [`advise`] is handed a function that does. An edit is never trusted:
//! [`check`] refuses one that brings in names or numbers, grows, or leaves the marks as they were.

use crate::revision::{revise, Finding, FindingKind};
use crate::text::Prose;
use std::collections::HashSet;
use std::ops::Range;

/// Whole sentences with one or more marks in them.
#[derive(Debug, Clone, PartialEq)]
pub struct Passage {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub marks: Vec<Finding>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Advice {
    pub passage: Passage,
    pub reason: String,
    /// What the passage could become; empty means cut it. None: the model would leave it, or its edit was refused.
    pub edit: Option<String>,
    /// Why an edit of the model is not shown.
    pub refused: Option<String>,
}

/// The sentences that hold these findings. Findings that share a sentence share a passage.
pub fn passages<'a>(text: &str, findings: impl IntoIterator<Item = &'a Finding>) -> Vec<Passage> {
    let prose = Prose::read(text);
    let mut out: Vec<Passage> = Vec::new();
    for f in findings {
        let touched = |s: &&crate::text::Sentence| s.start < f.end && f.start < s.end;
        let mut held = prose.sentences.iter().filter(touched);
        let first = held.next();
        let last = held.next_back().or(first);
        let start = first.map_or(f.start, |s| s.start.min(f.start));
        let end = last.map_or(f.end, |s| s.end.max(f.end));
        match out.last_mut() {
            Some(p) if start < p.end => {
                p.end = p.end.max(end);
                p.marks.push(f.clone());
            }
            _ => out.push(Passage {
                start,
                end,
                text: String::new(),
                marks: vec![f.clone()],
            }),
        }
    }
    for p in &mut out {
        (p.start, p.end) = with_punctuation(text, p.start, p.end);
        p.text = text[p.start..p.end].to_string();
    }
    out
}

/// A sentence is counted from its first word to its last; an edit needs the marks around it too.
fn with_punctuation(text: &str, start: usize, end: usize) -> (usize, usize) {
    let opens = |c: &char| "\"\u{201c}\u{2018}'*_([".contains(*c);
    let closes = |c: &char| !c.is_whitespace() && !c.is_alphanumeric();
    let before = text[..start].chars().rev().take_while(opens);
    let after = text[end..].chars().take_while(closes);
    (
        start - before.map(char::len_utf8).sum::<usize>(),
        end + after.map(char::len_utf8).sum::<usize>(),
    )
}

/// Where a passage is now. The text may have changed since it was marked.
pub fn locate(text: &str, passage: &str, near: usize) -> Option<Range<usize>> {
    let start = text
        .match_indices(passage)
        .map(|(at, _)| at)
        .min_by_key(|at| at.abs_diff(near))?;
    Some(start..start + passage.len())
}

/// The text with a passage replaced. A cut takes the space around it along.
pub fn replaced(text: &str, at: Range<usize>, edit: &str) -> String {
    let (before, after) = (&text[..at.start], &text[at.end..]);
    if !edit.is_empty() {
        return format!("{before}{edit}{after}");
    }
    let starts = before.is_empty() || before.ends_with('\n');
    let ends = after.is_empty() || after.starts_with('\n');
    match (starts, ends) {
        (true, true) => format!("{before}{}", after.trim_start_matches('\n')),
        (_, false) => format!("{before}{}", after.trim_start_matches(' ')),
        (false, true) => format!("{}{after}", before.trim_end_matches(' ')),
    }
}

/// The paragraph before the passage and the ones it stands in, with the passage in [[ ]].
fn surroundings(text: &str, p: &Passage) -> String {
    let before = &text[..p.start];
    let own = before.rfind("\n\n").map_or(0, |at| at + 2);
    let from = before[..own.saturating_sub(2)]
        .rfind("\n\n")
        .map_or(0, |at| at + 2)
        .min(own);
    let after = &text[p.end..];
    let to = after.find("\n\n").unwrap_or(after.len());
    format!("{}[[{}]]{}", &before[from..], p.text, &after[..to])
}

/// What a model is sent about one passage. Read the answer with [`read_answer`].
pub fn advice_prompt(text: &str, passage: &Passage) -> String {
    let mut p = format!(
        "You are a careful line editor. A simple program has marked a passage in a writer's \
         manuscript. A mark is a question, not a mistake: good writers do all of these things on \
         purpose.\n\nThe passage is between [[ and ]]. The rest is there for you to read, not to \
         edit.\n\n{}\n\nThe marks:\n",
        surroundings(text, passage)
    );
    for f in &passage.marks {
        let quote: String = f.text.chars().take(160).collect();
        p.push_str(&format!(
            "- {}: \"{quote}\". {}\n",
            f.kind.label(),
            f.kind.about()
        ));
    }
    p.push_str(
        "\nAsk what a reader would lose if the marked words were gone or plain. If you can name it, \
         the answer is KEEP. If all you can say is that it adds rhythm, emphasis or atmosphere, \
         it should change. Then answer in exactly this form:\n\nREASON: one or two plain \
         sentences to the writer, about these words in this place\nEDIT: the new wording of the \
         passage, or the one word KEEP, or the one word CUT if the text is better without the \
         passage\n\nRules for the edit:\n- Give only what replaces the words between [[ and ]], \
         not the text around them.\n- Make the smallest change that deals with the marks. Every \
         other word stays the writer's.\n- Rather cut than add. Do not swap one stock phrase for \
         another.\n- Bring in no fact, name, number, image or comparison that is not there. \
         Do not turn a guess into a fact.\n- Keep tense, person, voice, dialogue and paragraphs.\n- Every sentence stays a whole \
         sentence with its own verb. No fragments, no neat closing line.\n- Use no dashes that \
         were not there.\n",
    );
    p
}

/// The reason and the edit in an answer. No edit means "keep it", an empty one "cut it".
pub fn read_answer(answer: &str) -> Option<(String, Option<String>)> {
    let plain = answer.replace("**", "").replace("\r\n", "\n");
    // ASCII only, so that places in one are places in the other.
    let upper = plain.to_ascii_uppercase();
    let reason_at = upper.find("REASON:")?;
    let edit_at = reason_at + upper[reason_at..].find("EDIT:")?;
    let reason = plain[reason_at + 7..edit_at].trim();
    let edit = plain[edit_at + 5..].trim().trim_matches('`').trim();
    let edit = edit.strip_prefix("[[").unwrap_or(edit);
    let edit = edit.strip_suffix("]]").unwrap_or(edit).trim();
    if reason.is_empty() || edit.is_empty() {
        return None;
    }
    let word = edit.trim_matches(|c: char| !c.is_alphabetic());
    let edit = match word.to_ascii_lowercase().as_str() {
        "keep" => None,
        "cut" => Some(String::new()),
        _ => Some(edit.to_string()),
    };
    Some((reason.to_string(), edit))
}

fn quotes(text: &str) -> usize {
    text.matches(['"', '\u{201c}', '\u{201d}']).count()
}

fn dashes(text: &str) -> usize {
    text.matches(['\u{2014}', '\u{2013}']).count() + text.matches(" - ").count()
}

/// Capitalised words inside sentences, and everything with a digit.
fn names_and_numbers(text: &str) -> Vec<(String, String)> {
    let prose = Prose::read(text);
    let opening: HashSet<usize> = prose.sentences.iter().map(|s| s.words.start).collect();
    let named = |i: usize, w: &crate::text::Word| {
        let me = w.norm == "i" || w.norm.starts_with("i'") || w.norm.starts_with("i\u{2019}");
        let after_quote = text[..w.start].ends_with(['"', '\u{201c}', '\'', '\u{2018}']);
        w.capitalised && !me && !after_quote && !opening.contains(&i)
    };
    prose
        .words
        .iter()
        .enumerate()
        .filter(|(i, w)| named(*i, w) || w.norm.contains(|c: char| c.is_ascii_digit()))
        .map(|(_, w)| (w.norm.clone(), text[w.start..w.end].to_string()))
        .collect()
}

/// Marks of each kind in a stretch of the text.
fn marks_in(text: &str, range: Range<usize>) -> Vec<(FindingKind, usize)> {
    let findings = revise(text).findings;
    let here = |k| {
        findings
            .iter()
            .filter(|f| f.kind == k && f.start < range.end && range.start < f.end)
            .count()
    };
    FindingKind::ALL.map(|k| (k, here(k))).to_vec()
}

/// Whether an edit keeps to the rules. The error says what is wrong with it.
pub fn check(text: &str, passage: &Passage, edit: &str) -> Result<(), String> {
    if edit.is_empty() {
        return Ok(());
    }
    let old = &passage.text;
    let (before, after) = (Prose::read(old).words.len(), Prose::read(edit).words.len());
    if after == 0 {
        return Err("it has no words".into());
    }
    if after > before + before / 5 + 3 {
        return Err(format!("it grew from {before} to {after} words"));
    }
    if edit.matches('\n').count() != old.matches('\n').count() {
        return Err("it changed the paragraphs".into());
    }
    if quotes(edit) != quotes(old) {
        return Err("it changed the quotation marks".into());
    }
    if dashes(edit) > dashes(old) {
        return Err("it added a dash".into());
    }
    let known: HashSet<String> = Prose::read(text)
        .words
        .into_iter()
        .map(|w| w.norm)
        .collect();
    if let Some((_, new)) = names_and_numbers(edit)
        .into_iter()
        .find(|(norm, _)| !known.contains(norm))
    {
        return Err(format!("it brought in \"{new}\""));
    }
    let changed = format!("{}{edit}{}", &text[..passage.start], &text[passage.end..]);
    let was = marks_in(text, passage.start..passage.end);
    let is = marks_in(&changed, passage.start..passage.start + edit.len());
    if let Some(((kind, _), _)) = is.iter().zip(&was).find(|(a, b)| a.1 > b.1) {
        return Err(format!(
            "it made a new mark, \"{}\"",
            kind.label().to_lowercase()
        ));
    }
    let sum = |list: &[(FindingKind, usize)]| list.iter().map(|m| m.1).sum::<usize>();
    if sum(&is) >= sum(&was) {
        return Err("the marks are all still there".into());
    }
    Ok(())
}

/// Puts right what a model gets wrong in passing: a lost capital, straight marks in curly text.
fn tidy(old: &str, edit: &str) -> String {
    let mut edit = edit.to_string();
    if old.contains('\u{2019}') && !old.contains('\'') {
        edit = edit.replace('\'', "\u{2019}");
    }
    let first = edit.char_indices().find(|(_, c)| c.is_alphabetic());
    let capital = old.chars().find(|c| c.is_alphabetic());
    if let (Some((at, c)), Some(true)) = (first, capital.map(char::is_uppercase)) {
        edit.replace_range(at..at + c.len_utf8(), &c.to_uppercase().to_string());
    }
    edit
}

/// Asks about one passage. A faulty answer is sent back once with what is wrong; an edit that is
/// still faulty is not shown, but the reason is.
pub fn advise(
    text: &str,
    passage: &Passage,
    mut ask: impl FnMut(String) -> Result<String, String>,
) -> Result<Advice, String> {
    let prompt = advice_prompt(text, passage);
    let mut problem: Option<(String, String)> = None;
    for _ in 0..2 {
        let again = problem.as_ref().map_or(String::new(), |(_, what)| {
            format!(
                "\nYou have answered this before and your edit could not be used: {what}. Give a \
                 better edit, or KEEP.\n"
            )
        });
        let Some((reason, edit)) = read_answer(&ask(format!("{prompt}{again}"))?) else {
            problem.get_or_insert((String::new(), "it was not in the form asked for".into()));
            continue;
        };
        let edit = edit.map(|e| tidy(&passage.text, &e));
        let edit = edit.filter(|e| e != &passage.text);
        match edit.as_ref().map(|e| check(text, passage, e)) {
            None | Some(Ok(())) => {
                return Ok(Advice {
                    passage: passage.clone(),
                    reason,
                    edit,
                    refused: None,
                })
            }
            Some(Err(what)) => problem = Some((reason, what)),
        }
    }
    match problem {
        Some((reason, what)) if !reason.is_empty() => Ok(Advice {
            passage: passage.clone(),
            reason,
            edit: None,
            refused: Some(what),
        }),
        _ => Err("the model's answer could not be read".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# One\n\nThe rain had stopped.\n\nHe began to delve into the box. Anna \
        watched him from the stairs, and she said nothing. \"Leave it,\" he said angrily. Then \
        the light went out.\n";

    fn marked(text: &str) -> Vec<Passage> {
        passages(text, &revise(text).findings)
    }
    fn delve() -> Passage {
        let all = marked(TEXT);
        all.into_iter()
            .find(|p| p.text.contains("delve"))
            .expect("marked")
    }

    #[test]
    fn a_passage_is_whole_sentences_with_all_their_marks() {
        let p = delve();
        assert_eq!(p.text, "He began to delve into the box.");
        assert_eq!(&TEXT[p.start..p.end], p.text);
        let t = "He began to delve into the rich tapestry of the town. It rained.\n";
        let all = marked(t);
        assert_eq!(all.len(), 1, "{all:?}");
        assert!(all[0].marks.len() >= 2);
    }

    #[test]
    fn a_passage_keeps_its_quotation_marks() {
        let all = marked(TEXT);
        let p = all.iter().find(|p| p.text.contains("angrily")).unwrap();
        assert_eq!(quotes(&p.text) % 2, 0, "{:?}", p.text);
    }

    #[test]
    fn the_prompt_shows_the_passage_in_its_place() {
        let p = advice_prompt(TEXT, &delve());
        assert!(p.contains("[[He began to delve into the box.]] Anna"));
        assert!(p.contains("The rain had stopped."));
        assert!(p.contains("- Stock phrases: \"delve\""));
    }

    #[test]
    fn answers_are_read_with_and_without_decoration() {
        let (reason, edit) =
            read_answer("**REASON:** It is worn.\n\n**EDIT:** [[He dug.]]").unwrap();
        assert_eq!(
            (reason.as_str(), edit.as_deref()),
            ("It is worn.", Some("He dug."))
        );
        assert_eq!(read_answer("Reason: Fine.\nEdit: KEEP.").unwrap().1, None);
        assert_eq!(read_answer("I like it."), None);
        assert_eq!(read_answer("REASON: x\nEDIT:"), None);
        // A letter that grows in upper case must not shift the places.
        assert_eq!(
            read_answer("\u{149} REASON: stra\u{df}e\nEDIT: KEEP")
                .unwrap()
                .0,
            "stra\u{df}e"
        );
    }

    #[test]
    fn faulty_edits_are_refused() {
        let p = delve();
        let why = |edit: &str| check(TEXT, &p, edit).err().unwrap_or_default();
        assert_eq!(why("He began to dig into the box."), "");
        assert_eq!(why("Anna began to dig into the box."), "");
        assert!(why("He began to delve into this box.").contains("still there"));
        assert!(why("He dug into the box with Martin.").contains("Martin"));
        assert!(why("He dug into the box for 20 minutes.").contains("20"));
        assert!(why("He dug \u{2014} into the box.").contains("dash"));
        assert!(why("\"He dug into the box.").contains("quotation"));
        assert!(why("He dug into\nthe box.").contains("paragraphs"));
        assert!(
            why("He dug into the box that stood there in the hall beside the old stairs.")
                .contains("grew")
        );
    }

    #[test]
    fn small_slips_are_put_right() {
        assert_eq!(tidy("\"She ran.", "\"he ran."), "\"He ran.");
        assert_eq!(tidy("ran on.", "ran."), "ran.");
        assert_eq!(tidy("I don\u{2019}t.", "I won't."), "I won\u{2019}t.");
        assert_eq!(tidy("I don't.", "I won't."), "I won't.");
    }

    #[test]
    fn a_cut_leaves_no_hole() {
        assert_eq!(
            read_answer("REASON: x\nEDIT: CUT").unwrap().1.as_deref(),
            Some("")
        );
        assert_eq!(check(TEXT, &delve(), ""), Ok(()));
        let cut = |text: &str, what: &str| replaced(text, locate(text, what, 0).unwrap(), "");
        assert_eq!(cut("A. B. C.\n", "B."), "A. C.\n");
        assert_eq!(cut("A. B. C.\n", "A."), "B. C.\n");
        assert_eq!(cut("A. B. C.\n", "C."), "A. B.\n");
        assert_eq!(cut("A.\n\nB.\n\nC.\n", "B."), "A.\n\nC.\n");
        assert_eq!(replaced("A. B.", 3..5, "D."), "A. D.");
    }

    #[test]
    fn a_faulty_edit_is_sent_back_once() {
        let mut asked = Vec::new();
        let mut answers = vec![
            "REASON: Good.\nEDIT: He dug into the box.",
            "REASON: Worn.\nEDIT: He dug for Martin.",
        ];
        let a = advise(TEXT, &delve(), |p| {
            asked.push(p);
            Ok(answers.pop().unwrap().into())
        })
        .unwrap();
        assert_eq!(a.edit.as_deref(), Some("He dug into the box."));
        assert!(asked[1].contains("it brought in \"Martin\""));

        let a = advise(TEXT, &delve(), |_| {
            Ok("REASON: Worn.\nEDIT: He dug for Martin.".into())
        })
        .unwrap();
        assert_eq!((a.edit, a.reason.as_str()), (None, "Worn."));
        assert!(a.refused.unwrap().contains("Martin"));
        assert!(advise(TEXT, &delve(), |_| Ok("Hello".into())).is_err());
        assert!(advise(TEXT, &delve(), |_| Err("gone".into())).is_err());
    }

    #[test]
    fn a_passage_is_found_again_after_changes() {
        let p = delve();
        let moved = format!("New first line.\n\n{TEXT}");
        let r = locate(&moved, &p.text, p.start).unwrap();
        assert_eq!(&moved[r], p.text);
        assert_eq!(locate("a b a", "a", 4), Some(4..5));
        assert_eq!(locate("gone", &p.text, 0), None);
    }
}
