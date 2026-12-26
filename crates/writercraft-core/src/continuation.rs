//! A closer look at one chapter, and what the next one has to pick up.

use crate::companion::{drafting_prompt, ChapterDraftRequest};
use crate::readability::{AiTellMatch, ReadabilityAudit, ReadabilityAuditor};
use crate::revision::revise;
use crate::scholar::{ConstructionClaim, ScholarAuditor};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChapterDeepAnalysis {
    pub file_name: String,
    pub title: String,
    pub word_count: usize,
    pub readability: ReadabilityAudit,
    pub claims: Vec<ConstructionClaim>,
    /// The last paragraph of prose.
    pub closing_excerpt: String,
    pub detected_tells: Vec<AiTellMatch>,
    pub mean_sentence_words: f64,
    pub sentence_spread: f64,
    /// Share of words inside quotation marks, 0 to 1.
    pub dialogue_share: f64,
    pub revision_findings: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContinuationBeat {
    pub beat_number: usize,
    pub title: String,
    pub objective: String,
}

/// Working notes for the next chapter, made only from the current one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContinuationScaffold {
    pub source_book_slug: String,
    pub source_chapter_file: String,
    pub next_chapter_file: Option<String>,
    pub closing_excerpt: String,
    pub open_claims: Vec<String>,
    pub beats: Vec<ContinuationBeat>,
    pub multi_model_drafting_prompt: String,
}

pub struct ContinuationEngine;

impl ContinuationEngine {
    pub fn analyze_chapter(file_name: &str, content: &str) -> ChapterDeepAnalysis {
        let readability = ReadabilityAuditor::audit(content);
        let report = revise(content);
        // Blank-line paragraphs that hold a sentence; headings and tables do not count.
        let closing_excerpt = content
            .replace("\r\n", "\n")
            .split("\n\n")
            .filter(|p| ReadabilityAuditor::audit(p).total_words > 0)
            .last()
            .unwrap_or_default()
            .trim()
            .to_string();

        ChapterDeepAnalysis {
            file_name: file_name.to_string(),
            title: crate::desk::chapter_title(file_name, content),
            word_count: report.words,
            detected_tells: readability.detected_cliches_and_ai_tells.clone(),
            readability,
            claims: ScholarAuditor::extract_claims(file_name, content),
            closing_excerpt,
            mean_sentence_words: report.mean_sentence,
            sentence_spread: report.sentence_spread,
            dialogue_share: report.dialogue_share,
            revision_findings: report.findings.len(),
        }
    }

    pub fn synthesize_continuation(
        book_slug: &str,
        current: &ChapterDeepAnalysis,
        next_file_name: Option<&str>,
    ) -> ContinuationScaffold {
        let open_claims: Vec<String> = current
            .claims
            .iter()
            .map(|c| c.claim_text.clone())
            .collect();
        let settle = if open_claims.is_empty() {
            "No claim is marked as open. Bring in the one new thing this chapter exists for."
                .to_string()
        } else {
            format!(
                "Check these before building on them: {}.",
                open_claims.join("; ")
            )
        };
        let beats = [
            (
                "Pick up",
                format!(
                    "Start from where \"{}\" stops. Do not retell it.",
                    current.title
                ),
            ),
            ("Move", settle),
            (
                "Leave",
                "End on a changed situation or an open question, before the summary.".to_string(),
            ),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (title, objective))| ContinuationBeat {
            beat_number: i + 1,
            title: title.to_string(),
            objective,
        })
        .collect();

        let request = ChapterDraftRequest {
            book_title: book_slug.to_string(),
            preceding_chapter_title: current.title.clone(),
            ending_excerpt: current.closing_excerpt.clone(),
            open_claims: open_claims.clone(),
            ..Default::default()
        };
        ContinuationScaffold {
            source_book_slug: book_slug.to_string(),
            source_chapter_file: current.file_name.clone(),
            next_chapter_file: next_file_name.map(str::to_string),
            closing_excerpt: current.closing_excerpt.clone(),
            open_claims,
            beats,
            multi_model_drafting_prompt: drafting_prompt(&request),
        }
    }
}
