//! Chapter plans, drafting prompts and staged posts.
//!
//! Nothing in this module calls a language model or invents a sentence of the book. A plan is
//! made of the writer's own notes and the previous chapter; a post is made of the chapter's own
//! sentences. The app can hand [`drafting_prompt`] to a model the user has set up.

use crate::desk::slug;
use crate::scholar::ScholarAuditor;
use crate::text::Prose;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ChapterDraftRequest {
    pub book_title: String,
    pub preceding_chapter_title: String,
    pub ending_excerpt: String,
    /// What should happen or be argued, one point per line.
    pub writer_hints: String,
    pub thesis: String,
    pub tone: String,
    pub target_word_count: usize,
    /// Claims of the previous chapter that still need a source.
    pub open_claims: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChapterPlan {
    /// Markdown to put in the new chapter file and write over.
    pub plan_markdown: String,
    /// Prompt for a language model, if the writer wants a machine draft.
    pub drafting_prompt: String,
    /// What the request left open. A plan is only as good as its notes.
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyndicationDrafts {
    pub source_title: String,
    pub blogpost_markdown: String,
    pub hn_note_markdown: String,
    /// Files written, if a folder was given.
    pub staged_files: Vec<String>,
    /// Claims in the chapter that are still marked as unverified.
    pub open_claims: Vec<String>,
    pub guardrail_notice: String,
}

pub const GUARDRAIL: &str =
    "Staged on this computer only. NEVER transmitted, posted or emailed; sending it is up to you.";

fn points(req: &ChapterDraftRequest) -> Vec<&str> {
    req.writer_hints
        .lines()
        .map(|l| l.trim().trim_start_matches(['-', '*']).trim())
        .filter(|l| !l.is_empty())
        .collect()
}

/// The prompt for a model. It carries only what the writer supplied.
pub fn drafting_prompt(req: &ChapterDraftRequest) -> String {
    let mut p = format!(
        "Write the next chapter of \"{}\". It follows the chapter \"{}\", which ends:\n\n{}\n",
        req.book_title,
        req.preceding_chapter_title,
        req.ending_excerpt.trim()
    );
    if !req.thesis.trim().is_empty() {
        p.push_str(&format!(
            "\nWhat the chapter is about: {}\n",
            req.thesis.trim()
        ));
    }
    let points = points(req);
    if !points.is_empty() {
        p.push_str("\nCover these points, in the order that reads best:\n");
        for point in points {
            p.push_str(&format!("- {point}\n"));
        }
    }
    if !req.tone.trim().is_empty() {
        p.push_str(&format!("\nTone: {}\n", req.tone.trim()));
    }
    if req.target_word_count > 0 {
        p.push_str(&format!("Length: about {} words.\n", req.target_word_count));
    }
    p.push_str(
        "\nRules:\n\
         - In a story, choose the details yourself: name the thing, the smell, the colour. Never \
         leave a gap or a note in square brackets. Keep to the people and events given above.\n\
         - In an essay or a factual book, use only facts given above. Where the argument needs one \
         you were not given, write [construction: what to look up] in its place.\n\
         - Plain words. No \"not X, but Y\", no lists of three by habit, no closing summary.\n\
         - Avoid delve, tapestry, testament to, pivotal, seamless and phrases like them.\n\
         - Mix sentences of four words with sentences of thirty. Join actions that belong together \
         in one sentence. Do not begin more than two sentences in a row with the same word.\n\
         - Return the chapter as Markdown, starting with a # heading, and nothing else.\n",
    );
    p
}

pub fn plan_next_chapter(req: &ChapterDraftRequest) -> ChapterPlan {
    let points = points(req);
    let mut missing = Vec::new();
    if req.thesis.trim().is_empty() {
        missing.push("What the chapter is about, in one sentence.".to_string());
    }
    if points.is_empty() {
        missing.push("What happens or is argued, one point per line.".to_string());
    }

    let mut md = String::from("# Untitled chapter\n\n");
    if !req.ending_excerpt.trim().is_empty() {
        md.push_str(&format!("<!-- \"{}\" ends:\n", req.preceding_chapter_title));
        // A comment must not be closed early by the quoted text.
        md.push_str(&req.ending_excerpt.trim().replace("-->", "->"));
        md.push_str("\n-->\n\n");
    }
    if !req.thesis.trim().is_empty() {
        md.push_str(&format!(
            "<!-- About: {} -->\n\n",
            req.thesis.trim().replace("-->", "->")
        ));
    }
    for point in &points {
        md.push_str(&format!("## {point}\n\n"));
    }
    if !req.open_claims.is_empty() {
        md.push_str("<!-- Still to check from the chapter before:\n");
        for claim in &req.open_claims {
            md.push_str(&format!("- {}\n", claim.replace("-->", "->")));
        }
        md.push_str("-->\n");
    }

    ChapterPlan {
        plan_markdown: md,
        drafting_prompt: drafting_prompt(req),
        missing,
    }
}

/// Section headings with the first sentence under each.
fn sections(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut heading: Option<&str> = None;
    let mut body = String::new();
    let mut close = |heading: Option<&str>, body: &mut String| {
        if let Some(h) = heading {
            let first = first_sentences(body, 1);
            if !first.is_empty() {
                out.push((h.to_string(), first));
            }
        }
        body.clear();
    };
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            close(heading, &mut body);
            heading = Some(h.trim());
        } else {
            body.push_str(line);
            body.push('\n');
        }
    }
    close(heading, &mut body);
    out
}

/// The first `n` sentences of the prose, with their closing punctuation.
fn first_sentences(text: &str, n: usize) -> String {
    let prose = Prose::read(text);
    let Some(first) = prose.sentences.first() else {
        return String::new();
    };
    let last = &prose.sentences[n.min(prose.sentences.len()) - 1];
    let stop = prose
        .words
        .get(last.words.end)
        .map(|w| w.start)
        .unwrap_or(text.len());
    let tail: String = text[last.end..stop]
        .chars()
        .take_while(|c| !c.is_whitespace())
        .collect();
    // An opening quotation mark or emphasis sits before the first word.
    let lead = text[..first.start]
        .rfind(char::is_whitespace)
        .map_or(0, |i| i + 1);
    let lead = if text.is_char_boundary(lead) {
        lead
    } else {
        first.start
    };
    format!("{}{tail}", &text[lead..last.end])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Drafts a blog post and a Hacker News text from the chapter's own sentences.
pub fn stage_posts(
    source_title: &str,
    source_text: &str,
    out_dir: Option<&Path>,
) -> Result<SyndicationDrafts, String> {
    let words = Prose::read(source_text).words.len();
    if words == 0 {
        return Err("the chapter has no prose to draw on".into());
    }
    let open_claims: Vec<String> = ScholarAuditor::extract_claims(source_title, source_text)
        .into_iter()
        .map(|c| c.claim_text)
        .collect();
    let sections = sections(source_text);

    let mut blog = format!(
        "# {source_title}\n\n{}\n\n",
        first_sentences(source_text, 4)
    );
    if !sections.is_empty() {
        blog.push_str("## In this chapter\n\n");
        for (heading, first) in &sections {
            blog.push_str(&format!("**{heading}.** {first}\n\n"));
        }
    }
    blog.push_str(&format!("The full chapter has {words} words.\n"));

    let mut hn = format!(
        "Title: {source_title}\n\n{}\n",
        first_sentences(source_text, 2)
    );
    if !sections.is_empty() {
        let names: Vec<&str> = sections.iter().map(|(h, _)| h.as_str()).collect();
        hn.push_str(&format!("\nIt covers: {}.\n", names.join("; ")));
    }

    let mut staged_files = Vec::new();
    if let Some(dir) = out_dir {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = slug(source_title);
        for (file, text) in [
            (format!("blogpost_{name}.md"), &blog),
            (format!("hn_note_{name}.txt"), &hn),
        ] {
            let path = dir.join(file);
            fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
            staged_files.push(path.to_string_lossy().to_string());
        }
    }

    Ok(SyndicationDrafts {
        source_title: source_title.to_string(),
        blogpost_markdown: blog,
        hn_note_markdown: hn,
        staged_files,
        open_claims,
        guardrail_notice: GUARDRAIL.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_holds_only_what_the_writer_gave() {
        let req = ChapterDraftRequest {
            book_title: "The Salt Road".into(),
            preceding_chapter_title: "The Ferry".into(),
            ending_excerpt: "Nobody met the boat.".into(),
            writer_hints: "- Mara finds the ledger\nThe harbour master lies".into(),
            open_claims: vec!["ferry timetable 1911".into()],
            ..Default::default()
        };
        let plan = plan_next_chapter(&req);
        assert!(plan.plan_markdown.contains("## Mara finds the ledger\n"));
        assert!(plan.plan_markdown.contains("- ferry timetable 1911"));
        assert_eq!(plan.missing.len(), 1, "the thesis was left open");
        assert!(plan.drafting_prompt.contains("Nobody met the boat."));
        // Only headings are left once the comments are gone: no invented prose.
        assert!(Prose::read(&plan.plan_markdown).words.is_empty());
    }

    #[test]
    fn posts_quote_the_chapter_and_list_open_claims() {
        let text = "# The Ferry\n\n\"Late again,\" said Mara. The boat came at nine. It was empty.\n\n## The ledger\n\nThe ledger was wet [construction: check the ink]. She dried it.\n";
        let posts = match stage_posts("The Ferry", text, None) {
            Ok(p) => p,
            Err(e) => unreachable!("{e}"),
        };
        assert!(posts
            .hn_note_markdown
            .contains("\"Late again,\" said Mara. The boat came at nine."));
        assert!(posts
            .blogpost_markdown
            .contains("**The ledger.** The ledger was wet"));
        assert_eq!(posts.open_claims, ["check the ink"]);
        assert!(posts.staged_files.is_empty());
        assert!(stage_posts("Empty", "# Only a heading", None).is_err());
    }
}
