//! WriterCraft Core Engine
//!
//! Projects and saving (`desk`), the revision pass (`revision`), style and readability,
//! scene cards, Fountain scripts, BibTeX and open claims, Calibre search, and the essays.

pub mod advice;
pub mod calibre;
pub mod classics;
pub mod companion;
pub mod compare;
pub mod continuation;
pub mod delectation;
pub mod desk;
pub mod epistemic_matrix;
pub mod export;
pub mod fleet_book;
pub mod fleet_harmonizer;
pub mod fountain;
pub mod idiolect;
pub mod manuscript;
mod pdf_text;
pub mod readability;
pub mod revision;
pub mod scholar;
mod story_rules;
pub mod style_guide;
pub mod text;
pub mod wordfreq;

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use thiserror::Error;
use writercraft_narrative::{BeatSheet, NarrativeModel, SceneCard, Trope};

#[derive(Error, Debug)]
pub enum WriterError {
    #[error("Manuscript error: {0}")]
    Manuscript(String),
    #[error("IO error: {0}")]
    Io(String),
    #[error("Calibre error: {0}")]
    Calibre(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NarrativeArcAnalysis {
    pub total_scenes: usize,
    pub average_valence: f64,
    pub max_tension_scene_id: String,
    pub tropes_utilized: Vec<String>,
}

pub struct WriterEngine {
    pub active_scenes: Vec<SceneCard>,
}

impl WriterEngine {
    pub fn new() -> Self {
        Self {
            active_scenes: NarrativeModel::sample_scenes(),
        }
    }

    pub fn set_scenes(&mut self, scenes: Vec<SceneCard>) {
        self.active_scenes = scenes;
    }

    pub fn analyze_narrative_arc(&self) -> Result<NarrativeArcAnalysis, WriterError> {
        if self.active_scenes.is_empty() {
            return Err(WriterError::Manuscript("No scenes in project".to_string()));
        }

        let mut sum_valence = 0.0;
        let mut min_val = 1.0;
        let mut min_id = String::new();
        let mut tropes = Vec::new();

        for s in &self.active_scenes {
            sum_valence += s.emotional_valence;
            if s.emotional_valence < min_val {
                min_val = s.emotional_valence;
                min_id = s.scene_id.clone();
            }
            for t in &s.associated_tropes {
                if !tropes.contains(t) {
                    tropes.push(t.clone());
                }
            }
        }

        Ok(NarrativeArcAnalysis {
            total_scenes: self.active_scenes.len(),
            average_valence: sum_valence / (self.active_scenes.len() as f64),
            max_tension_scene_id: min_id,
            tropes_utilized: tropes,
        })
    }

    pub fn generate_beats(&mut self, genre: &str, title: &str, protagonist: &str) -> BeatSheet {
        let sheet = NarrativeModel::generate_beat_sheet(genre, title, protagonist);
        self.active_scenes = sheet.beats.clone();
        sheet
    }

    pub fn get_tropes(&self) -> Vec<Trope> {
        NarrativeModel::trope_catalog()
    }

    pub fn parse_fountain(&self, script_text: &str) -> fountain::ScreenplayAnalysis {
        fountain::FountainParser::parse(script_text)
    }

    pub fn audit_readability(&self, text: &str) -> readability::ReadabilityAudit {
        readability::ReadabilityAuditor::audit(text)
    }

    pub fn audit_style_guide(&self, text: &str) -> style_guide::StyleAudit {
        style_guide::StyleLinter::lint(text)
    }

    /// Most frequent words in `text`. Set `filter_stopwords` to drop common
    /// English function words; pass extra words through `extra_stopwords`.
    pub fn word_frequency(
        &self,
        text: &str,
        top: usize,
        ignore_case: bool,
        filter_stopwords: bool,
        extra_stopwords: Option<&[String]>,
    ) -> wordfreq::WordFreqReport {
        let mut stops = if filter_stopwords {
            wordfreq::default_stopwords()
        } else {
            Vec::new()
        };
        if let Some(extra) = extra_stopwords {
            stops.extend(extra.iter().cloned());
        }
        let stops = if stops.is_empty() {
            None
        } else {
            Some(stops.as_slice())
        };
        wordfreq::analyze(text, top, ignore_case, stops)
    }

    pub fn revise(&self, text: &str) -> revision::RevisionReport {
        revision::revise(text)
    }

    pub fn plan_next_chapter(
        &self,
        req: &companion::ChapterDraftRequest,
    ) -> companion::ChapterPlan {
        companion::plan_next_chapter(req)
    }

    pub fn companion_syndicate(
        &self,
        source_title: &str,
        source_text: &str,
        out_dir: Option<&Path>,
    ) -> Result<companion::SyndicationDrafts, String> {
        companion::stage_posts(source_title, source_text, out_dir)
    }

    pub fn parse_bibtex(&self, bib_content: &str) -> Vec<scholar::BibEntry> {
        scholar::ScholarAuditor::parse_bibtex(bib_content)
    }

    pub fn audit_claims(&self, file_name: &str, text: &str) -> Vec<scholar::ConstructionClaim> {
        scholar::ScholarAuditor::extract_claims(file_name, text)
    }

    pub fn inspect_fleet_book(
        &self,
        book_dir: &Path,
    ) -> Result<fleet_book::FleetBookInspection, String> {
        fleet_book::FleetBookAuditor::inspect_book(book_dir)
    }

    pub fn scan_all_fleet_books(&self, repos_dir: &Path) -> Vec<fleet_book::FleetBookInspection> {
        fleet_book::FleetBookAuditor::scan_fleet_books(repos_dir)
    }

    pub fn read_chapter_content(&self, book_dir: &Path, file_name: &str) -> Result<String, String> {
        // The name can come from an agent, so it must not lead out of the book.
        if file_name.contains(['/', '\\', ':']) || !file_name.ends_with(".md") {
            return Err(format!("not a chapter file name: {file_name:?}"));
        }
        let path = book_dir.join("chapters").join(file_name);
        fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn analyze_chapter_deep(
        &self,
        file_name: &str,
        content: &str,
    ) -> continuation::ChapterDeepAnalysis {
        continuation::ContinuationEngine::analyze_chapter(file_name, content)
    }

    pub fn synthesize_continuation(
        &self,
        book_slug: &str,
        current_chapter: &continuation::ChapterDeepAnalysis,
        next_file_name: Option<&str>,
    ) -> continuation::ContinuationScaffold {
        continuation::ContinuationEngine::synthesize_continuation(
            book_slug,
            current_chapter,
            next_file_name,
        )
    }

    // Calibre Connector functions
    pub fn discover_calibre_libraries(&self) -> Vec<calibre::CalibreLibraryInfo> {
        calibre::CalibreConnector::discover_libraries()
    }

    pub fn search_calibre(
        &self,
        library_dir: &Path,
        query: &str,
        limit: usize,
    ) -> Result<Vec<calibre::CalibreBook>, String> {
        calibre::CalibreConnector::search_books(library_dir, query, limit)
    }

    pub fn get_calibre_book(
        &self,
        library_dir: &Path,
        book_id: i64,
    ) -> Result<Option<calibre::CalibreBook>, String> {
        calibre::CalibreConnector::get_book(library_dir, book_id)
    }

    // Craft Delectations & Trope Essays
    pub fn list_craft_essays(&self) -> Vec<delectation::CraftEssayInfo> {
        delectation::list_essay_infos()
    }

    pub fn get_craft_essay(&self, slug: &str) -> Option<delectation::CraftEssay> {
        delectation::get_essay(slug)
    }

    pub fn generate_frankenstein_beats(&self, title: &str, protagonist: &str) -> BeatSheet {
        NarrativeModel::generate_beat_sheet("frankenstein", title, protagonist)
    }

    // Epistemic Knowledge Matrix
    pub fn sample_epistemic_graph(&self) -> epistemic_matrix::EpistemicGraph {
        epistemic_matrix::EpistemicGraph::sample()
    }

    pub fn validate_epistemic_graph(
        &self,
        graph: &epistemic_matrix::EpistemicGraph,
    ) -> Vec<epistemic_matrix::EpistemicAnomaly> {
        graph.validate()
    }

    // Character Idiolect & Voice Profiler
    pub fn audit_dialogue_turns(
        &self,
        turns: &[(String, String)],
    ) -> idiolect::IdiolectAuditReport {
        idiolect::IdiolectAnalyzer::audit_dialogue_turns(turns)
    }

    pub fn audit_script_voices(
        &self,
        text: &str,
        declared_pov: &str,
    ) -> idiolect::IdiolectAuditReport {
        idiolect::IdiolectAnalyzer::audit_script(text, declared_pov)
    }

    pub fn scan_pov_head_hopping(
        &self,
        text: &str,
        declared_pov: &str,
        known_characters: &[&str],
    ) -> Vec<idiolect::HeadHoppingIncident> {
        idiolect::IdiolectAnalyzer::scan_pov_head_hopping(text, declared_pov, known_characters)
    }

    // Fleet Cross-Book Harmonization
    pub fn harmonize_fleet_corpus(
        &self,
        repos_dir: &Path,
    ) -> fleet_harmonizer::FleetHarmonizationReport {
        fleet_harmonizer::FleetHarmonizer::audit_fleet_corpus(repos_dir)
    }
}

impl Default for WriterEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pdf_tests;
