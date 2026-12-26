//! Books kept as a folder with a `book.toml` and a `chapters` folder: title, chapter order,
//! word counts, readability and open `[construction]` claims. Read only.

use crate::readability::ReadabilityAuditor;
use crate::scholar::ScholarAuditor;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct FleetBookManifest {
    pub slug: String,
    pub title: String,
    pub subtitle: Option<String>,
    /// Empty when `book.toml` names no author.
    pub author: String,
    pub port: Option<u16>,
    pub theme: Option<String>,
    pub chapter_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChapterSummary {
    pub file_name: String,
    pub word_count: usize,
    pub claims_count: usize,
    pub flesch_reading_ease: f64,
    pub flesch_kincaid_grade: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FleetBookInspection {
    pub manifest: FleetBookManifest,
    pub book_dir: String,
    pub total_words: usize,
    pub total_claims: usize,
    pub total_chapters: usize,
    pub chapters: Vec<ChapterSummary>,
    /// Chapters that `book.toml` lists and the folder does not have.
    pub missing_chapters: Vec<String>,
}

/// Entries looked at per folder: a temp or download folder can hold tens of thousands.
const LOOK_AT: usize = 2000;

/// The folder that holds the books: `WRITERCRAFT_BOOKS`, or the nearest folder above the
/// working directory or the program that has a book directly inside it.
pub fn books_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("WRITERCRAFT_BOOKS") {
        return Some(PathBuf::from(dir));
    }
    let has_book = |dir: &Path| {
        fs::read_dir(dir).is_ok_and(|mut entries| {
            entries
                .by_ref()
                .take(LOOK_AT)
                .any(|e| e.is_ok_and(|e| e.path().join("book.toml").is_file()))
        })
    };
    [std::env::current_dir().ok(), std::env::current_exe().ok()]
        .into_iter()
        .flatten()
        .find_map(|start| {
            start
                .ancestors()
                .find(|d| has_book(d))
                .map(Path::to_path_buf)
        })
}

pub struct FleetBookAuditor;

impl FleetBookAuditor {
    pub fn read_manifest(dir: &Path) -> Result<FleetBookManifest, String> {
        let path = dir.join("book.toml");
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self::parse_book_toml(&text))
    }

    pub fn inspect_book(dir: &Path) -> Result<FleetBookInspection, String> {
        let manifest = Self::read_manifest(dir)?;
        let mut chapters = Vec::new();
        let mut missing_chapters = Vec::new();
        for file in &manifest.chapter_files {
            let Ok(content) = fs::read_to_string(dir.join("chapters").join(file)) else {
                missing_chapters.push(file.clone());
                continue;
            };
            let read = ReadabilityAuditor::audit(&content);
            chapters.push(ChapterSummary {
                file_name: file.clone(),
                word_count: read.total_words,
                claims_count: ScholarAuditor::extract_claims(file, &content).len(),
                flesch_reading_ease: read.flesch_reading_ease,
                flesch_kincaid_grade: read.flesch_kincaid_grade,
            });
        }
        Ok(FleetBookInspection {
            manifest,
            book_dir: dir.to_string_lossy().to_string(),
            total_words: chapters.iter().map(|c| c.word_count).sum(),
            total_claims: chapters.iter().map(|c| c.claims_count).sum(),
            total_chapters: chapters.len(),
            chapters,
            missing_chapters,
        })
    }

    /// Every folder directly under `repos_dir` that holds a `book.toml` and `chapters`.
    pub fn scan_fleet_books(repos_dir: &Path) -> Vec<FleetBookInspection> {
        let Ok(entries) = fs::read_dir(repos_dir) else {
            return Vec::new();
        };
        let mut dirs: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("book.toml").is_file() && p.join("chapters").is_dir())
            .collect();
        dirs.sort();
        dirs.iter()
            .filter_map(|d| Self::inspect_book(d).ok())
            .collect()
    }

    /// Reads the few keys WriterCraft needs. `order` may span lines or stand on one.
    fn parse_book_toml(content: &str) -> FleetBookManifest {
        let mut m = FleetBookManifest::default();
        let mut section = String::new();
        let mut in_order = false;
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if !in_order && line.starts_with('[') {
                section = line.trim_matches(['[', ']']).trim().to_string();
                continue;
            }
            let mut list = line;
            if !in_order {
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                let value = value.trim();
                let text = value.trim_matches('"').to_string();
                match (section.as_str(), key.trim()) {
                    ("book", "slug") => m.slug = text,
                    ("book", "title") => m.title = text,
                    ("book", "subtitle") => m.subtitle = Some(text),
                    ("book", "author") => m.author = text,
                    ("book", "theme") => m.theme = Some(text),
                    ("book", "port") => m.port = text.parse().ok(),
                    ("chapters", "order") => {
                        in_order = true;
                        list = value;
                    }
                    _ => {}
                }
            }
            if in_order {
                // Every second piece between quotation marks is a file name.
                m.chapter_files.extend(
                    list.split('"')
                        .skip(1)
                        .step_by(2)
                        .filter(|f| f.ends_with(".md"))
                        .map(str::to_string),
                );
                in_order = !list.contains(']');
            }
        }
        if m.title.is_empty() {
            m.title = m.slug.clone();
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_may_be_on_one_line_or_many() {
        let one = "[book]\ntitle = \"T\"\n[chapters]\norder = [\"a.md\", \"b.md\"]\n[style]\nx = \"c.md\"\n";
        let many = "[book]\ntitle = \"T\"\n[chapters]\ndir = \"chapters\"\norder = [\n  \"a.md\",\n  # \"old.md\",\n  \"b.md\", # note\n]\n";
        for text in [one, many] {
            let m = FleetBookAuditor::parse_book_toml(text);
            assert_eq!(m.chapter_files, ["a.md", "b.md"]);
            assert_eq!(m.author, "", "no author is guessed");
        }
    }
}
