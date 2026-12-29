//! The writing desk: a project is a folder of Markdown chapters.
//!
//! The chapters stay ordinary files that any editor can open. `writercraft.json` beside them
//! holds what Markdown cannot: title, author, word target, chapter order and scene cards.
//!
//! Saving has two guards. A chapter that changed on disk since it was opened is never
//! overwritten, and the version being replaced is first copied to the history folder.

use crate::fleet_book::FleetBookAuditor;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use writercraft_narrative::SceneCard;

pub const PROJECT_FILE: &str = "writercraft.json";
/// Versions kept per chapter; the oldest go first.
pub const HISTORY_LIMIT: usize = 100;

#[derive(Debug, Error)]
pub enum DeskError {
    #[error("{0} already exists; pick another title or open the folder")]
    Exists(PathBuf),
    #[error("{0} has no Markdown chapters")]
    NoChapters(PathBuf),
    #[error("{0} changed on disk after it was opened here, so it was not overwritten")]
    Conflict(String),
    #[error("not a chapter file name: {0:?}")]
    BadName(String),
    #[error("the chapter order of this book lives in its book.toml; change it there")]
    OrderInBookToml,
    #[error("the output file must end in .html, .md or .typ")]
    Format,
    #[error("No PDF was written, because its font lacks {0}. Export to .epub or .html instead")]
    PdfLetters(String),
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{PROJECT_FILE} cannot be read: {0}")]
    Meta(#[from] serde_json::Error),
}

type Result<T> = std::result::Result<T, DeskError>;

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> DeskError + '_ {
    |source| DeskError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectMeta {
    pub title: String,
    pub author: String,
    /// Words the finished manuscript should have; 0 means no target.
    pub target_words: usize,
    pub order: Vec<String>,
    pub scenes: Vec<SceneCard>,
    /// Notes on chapters, by file name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub notes: BTreeMap<String, ChapterNotes>,
}

/// What the writer noted before writing a chapter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChapterNotes {
    /// What happens or what is argued, one point per line.
    pub events: String,
    pub mood: String,
    /// The point of the chapter, in one sentence.
    pub point: String,
    /// Words the chapter should have.
    pub words: usize,
}

/// A chapter in memory. `base` is the text as it was on disk when it was read.
#[derive(Debug, Clone, PartialEq)]
pub struct Buffer {
    pub name: String,
    pub text: String,
    base: String,
    crlf: bool,
}

impl Buffer {
    pub fn is_dirty(&self) -> bool {
        self.text != self.base
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub path: PathBuf,
    /// Local time as `YYYY-MM-DD HH:MM:SS`.
    pub when: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub dir: PathBuf,
    pub meta: ProjectMeta,
    pub chapters: Vec<String>,
    chapter_dir: PathBuf,
    history_dir: PathBuf,
    order_in_book_toml: bool,
}

/// Lower-case ASCII file name part. Never empty.
pub fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 60 {
            break;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "untitled".into()
    } else {
        out
    }
}

/// `%LOCALAPPDATA%\writercraft`, or `WRITERCRAFT_DATA` when that is set.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("WRITERCRAFT_DATA") {
        return PathBuf::from(dir);
    }
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("writercraft")
}

/// Stable short key for a folder, so two projects never share a history.
fn folder_key(dir: &Path) -> String {
    let full = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    // FNV-1a: the standard library hasher may change between Rust versions.
    let hash = full
        .to_string_lossy()
        .to_lowercase()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    let name = full.file_name().map(|n| n.to_string_lossy().to_string());
    format!("{}-{hash:016x}", slug(&name.unwrap_or_default()))
}

/// Writes through a temporary file, so a crash leaves the old or the new text, never half.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".writing");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, bytes).map_err(io(&tmp))?;
    fs::rename(&tmp, path).map_err(io(path))
}

fn check_name(name: &str) -> Result<()> {
    let plain = !name.contains(['/', '\\', ':']) && !name.starts_with('.');
    if plain && name.len() > 3 && name.ends_with(".md") {
        Ok(())
    } else {
        Err(DeskError::BadName(name.to_string()))
    }
}

/// Markdown files of a folder in name order.
fn markdown_files(dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(io(dir))? {
        let entry = entry.map_err(io(dir))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if check_name(&name).is_ok() && entry.path().is_file() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

impl Project {
    /// Makes `parent/<slug>` with one empty chapter. Fails if the folder is already there.
    pub fn create(parent: &Path, title: &str, author: &str, data: &Path) -> Result<Project> {
        let dir = parent.join(slug(title));
        if dir.exists() {
            return Err(DeskError::Exists(dir));
        }
        let chapters = dir.join("chapters");
        fs::create_dir_all(&chapters).map_err(io(&chapters))?;
        let first = chapters.join("01-chapter-one.md");
        write_atomic(&first, b"# Chapter One\n\n")?;
        let meta = ProjectMeta {
            title: title.trim().to_string(),
            author: author.trim().to_string(),
            order: vec!["01-chapter-one.md".into()],
            ..Default::default()
        };
        let text = serde_json::to_string_pretty(&meta)?;
        write_atomic(&dir.join(PROJECT_FILE), text.as_bytes())?;
        Project::open(&dir, data)
    }

    /// Opens a folder with a `chapters` folder in it, or a folder of Markdown files.
    pub fn open(dir: &Path, data: &Path) -> Result<Project> {
        let inner = dir.join("chapters");
        let chapter_dir = if inner.is_dir() {
            inner
        } else {
            dir.to_path_buf()
        };
        let files = markdown_files(&chapter_dir)?;
        if files.is_empty() {
            return Err(DeskError::NoChapters(dir.to_path_buf()));
        }
        let meta_path = dir.join(PROJECT_FILE);
        let mut meta: ProjectMeta = if meta_path.exists() {
            serde_json::from_str(&fs::read_to_string(&meta_path).map_err(io(&meta_path))?)?
        } else {
            ProjectMeta::default()
        };
        let book = FleetBookAuditor::read_manifest(dir).ok();
        let order_in_book_toml = book.as_ref().is_some_and(|b| !b.chapter_files.is_empty());
        let order = match &book {
            Some(b) if order_in_book_toml => b.chapter_files.clone(),
            _ => meta.order.clone(),
        };
        if meta.title.is_empty() {
            meta.title = match book {
                Some(b) => {
                    meta.author = b.author;
                    b.title
                }
                None => dir
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
            };
        }
        let mut chapters: Vec<String> = Vec::new();
        for name in order.into_iter().chain(files.iter().cloned()) {
            if files.contains(&name) && !chapters.contains(&name) {
                chapters.push(name);
            }
        }
        Ok(Project {
            history_dir: data.join("history").join(folder_key(dir)),
            dir: dir.to_path_buf(),
            meta,
            chapters,
            chapter_dir,
            order_in_book_toml,
        })
    }

    pub fn save_meta(&self) -> Result<()> {
        let text = serde_json::to_string_pretty(&self.meta)?;
        write_atomic(&self.dir.join(PROJECT_FILE), text.as_bytes())
    }

    pub fn chapter_path(&self, name: &str) -> PathBuf {
        self.chapter_dir.join(name)
    }

    pub fn read(&self, name: &str) -> Result<Buffer> {
        check_name(name)?;
        let path = self.chapter_path(name);
        let raw = fs::read_to_string(&path).map_err(io(&path))?;
        let crlf = raw.contains("\r\n");
        let text = raw.replace("\r\n", "\n");
        Ok(Buffer {
            name: name.to_string(),
            base: text.clone(),
            text,
            crlf,
        })
    }

    /// Writes the buffer. The replaced version goes to the history first.
    pub fn save(&self, buffer: &mut Buffer) -> Result<()> {
        if !buffer.is_dirty() {
            return Ok(());
        }
        let on_disk = self.read(&buffer.name)?;
        if on_disk.base != buffer.base {
            return Err(DeskError::Conflict(buffer.name.clone()));
        }
        self.keep_version(&buffer.name, &on_disk.base)?;
        let out = if buffer.crlf {
            buffer.text.replace('\n', "\r\n")
        } else {
            buffer.text.clone()
        };
        write_atomic(&self.chapter_path(&buffer.name), out.as_bytes())?;
        buffer.base = buffer.text.clone();
        self.drop_stash(&buffer.name);
        Ok(())
    }

    fn stash_path(&self, name: &str) -> PathBuf {
        self.history_dir.join("unsaved").join(name)
    }

    /// Puts unsaved text aside, for the case that the program or the computer stops.
    pub fn stash(&self, buffer: &Buffer) -> Result<()> {
        check_name(&buffer.name)?;
        let path = self.stash_path(&buffer.name);
        let dir = self.history_dir.join("unsaved");
        fs::create_dir_all(&dir).map_err(io(&dir))?;
        write_atomic(&path, buffer.text.as_bytes())
    }

    /// Text put aside by [`Project::stash`] that never reached the chapter file.
    pub fn stashed(&self, buffer: &Buffer) -> Option<String> {
        let text = fs::read_to_string(self.stash_path(&buffer.name)).ok()?;
        (text != buffer.text).then_some(text)
    }

    pub fn drop_stash(&self, name: &str) {
        // Nothing put aside is the normal case, so a missing file is fine.
        let _ = fs::remove_file(self.stash_path(name));
    }

    /// Writes the buffer next to the original as `<name>-mine-<time>.md`, for a conflict.
    pub fn save_copy(&mut self, buffer: &Buffer) -> Result<String> {
        check_name(&buffer.name)?;
        let stem = buffer.name.trim_end_matches(".md");
        let name = format!(
            "{stem}-mine-{}.md",
            chrono::Local::now().format("%Y%m%d-%H%M%S")
        );
        write_atomic(&self.chapter_path(&name), buffer.text.as_bytes())?;
        self.chapters.push(name.clone());
        Ok(name)
    }

    fn keep_version(&self, name: &str, text: &str) -> Result<()> {
        let dir = self.history_dir.join(name);
        fs::create_dir_all(&dir).map_err(io(&dir))?;
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S%3f");
        write_atomic(&dir.join(format!("{stamp}.md")), text.as_bytes())?;
        let all = markdown_files(&dir)?;
        for old in all.iter().take(all.len().saturating_sub(HISTORY_LIMIT)) {
            let path = dir.join(old);
            fs::remove_file(&path).map_err(io(&path))?;
        }
        Ok(())
    }

    /// Earlier versions of a chapter, newest first.
    pub fn versions(&self, name: &str) -> Vec<Version> {
        let dir = self.history_dir.join(name);
        let mut names = markdown_files(&dir).unwrap_or_default();
        names.reverse();
        names
            .into_iter()
            .map(|n| {
                let part = |a: usize, b: usize| n.get(a..b).unwrap_or("??").to_string();
                Version {
                    when: format!(
                        "{}-{}-{} {}:{}:{}",
                        part(0, 4),
                        part(4, 6),
                        part(6, 8),
                        part(9, 11),
                        part(11, 13),
                        part(13, 15)
                    ),
                    path: dir.join(&n),
                }
            })
            .collect()
    }

    pub fn read_version(&self, version: &Version) -> Result<String> {
        fs::read_to_string(&version.path).map_err(io(&version.path))
    }

    /// Adds an empty chapter at the end and returns its file name.
    pub fn add_chapter(&mut self, title: &str) -> Result<String> {
        if self.order_in_book_toml {
            return Err(DeskError::OrderInBookToml);
        }
        let number = self.chapters.len() + 1;
        let name = format!("{number:02}-{}.md", slug(title));
        let path = self.chapter_path(&name);
        if path.exists() {
            return Err(DeskError::Exists(path));
        }
        write_atomic(&path, format!("# {}\n\n", title.trim()).as_bytes())?;
        self.chapters.push(name.clone());
        self.meta.order = self.chapters.clone();
        self.save_meta()?;
        Ok(name)
    }

    /// Moves a chapter one place up or down. The file names do not change.
    pub fn move_chapter(&mut self, index: usize, down: bool) -> Result<()> {
        if self.order_in_book_toml {
            return Err(DeskError::OrderInBookToml);
        }
        let other = if down {
            index + 1
        } else {
            index.wrapping_sub(1)
        };
        if index < self.chapters.len() && other < self.chapters.len() {
            self.chapters.swap(index, other);
            self.meta.order = self.chapters.clone();
            self.save_meta()?;
        }
        Ok(())
    }

    /// All chapters as saved on disk, in order, with a blank line between them.
    pub fn manuscript(&self) -> Result<String> {
        let mut out = String::new();
        for name in &self.chapters {
            let chapter = self.read(name)?;
            out.push_str(chapter.text.trim());
            out.push_str("\n\n");
        }
        Ok(out)
    }

    /// Writes the manuscript as `.html`, `.shunn.html`, `.rtf`, `.epub`, `.pdf`, `.md` or `.typ`,
    /// whichever the file name ends in.
    pub fn export(&self, out: &Path) -> Result<()> {
        let (title, author) = (&self.meta.title, &self.meta.author);
        let text = self.manuscript()?;
        let lower_name = out
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        if lower_name.ends_with(".shunn.html") {
            let html = crate::export::to_shunn_html(title, author, &text);
            return write_atomic(out, html.as_bytes());
        }
        let bytes: Vec<u8> = match out.extension().and_then(|e| e.to_str()) {
            Some("html") => crate::manuscript::to_html(title, author, &text).into_bytes(),
            Some("rtf") => crate::export::to_shunn_rtf(title, author, &text).into_bytes(),
            Some("epub") => crate::export::to_epub(title, author, &text),
            Some("pdf") => {
                let missing = crate::export::pdf_missing(title, author, &text);
                if !missing.is_empty() {
                    let shown: Vec<String> = missing
                        .iter()
                        .take(8)
                        .map(|c| format!("{c} (U+{:04X})", u32::from(*c)))
                        .collect();
                    let more = missing.len().saturating_sub(8);
                    let rest = if more > 0 {
                        format!(" and {more} more")
                    } else {
                        String::new()
                    };
                    return Err(DeskError::PdfLetters(shown.join(", ") + &rest));
                }
                crate::export::to_pdf(title, author, &text)
            }
            Some("typ") => crate::scholar::ScholarAuditor::export_to_typst(
                title,
                &[author.as_str()],
                "",
                &text,
            )
            .into_bytes(),
            Some("md") => text.into_bytes(),
            _ => return Err(DeskError::Format),
        };
        write_atomic(out, &bytes)
    }
}

/// Title of a chapter: its first `# ` heading, or the file name without number and ending.
pub fn chapter_title(name: &str, text: &str) -> String {
    if let Some(t) = text.lines().find_map(|l| l.strip_prefix("# ")) {
        return t.trim().to_string();
    }
    let stem = name.trim_end_matches(".md");
    stem.trim_start_matches(|c: char| c.is_ascii_digit() || c == '-')
        .replace('-', " ")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static N: AtomicU32 = AtomicU32::new(0);

    struct Tmp(PathBuf);
    impl Tmp {
        fn new() -> Tmp {
            let n = N.fetch_add(1, Ordering::SeqCst);
            let dir =
                std::env::temp_dir().join(format!("writercraft-desk-{}-{n}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Tmp(dir)
        }
        fn project(&self) -> Project {
            Project::create(&self.0, "The Salt Road", "A. Writer", &self.0.join("data")).unwrap()
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_saved_chapter_survives_a_reopen() {
        let t = Tmp::new();
        let mut p = t.project();
        let two = p.add_chapter("The Ferry").unwrap();
        let mut b = p.read(&two).unwrap();
        b.text.push_str("The ferry was late.\n");
        assert!(b.is_dirty());
        p.save(&mut b).unwrap();
        assert!(!b.is_dirty());

        let again = Project::open(&p.dir, &t.0.join("data")).unwrap();
        assert_eq!(again.chapters, ["01-chapter-one.md", "02-the-ferry.md"]);
        assert_eq!(
            again.read(&two).unwrap().text,
            "# The Ferry\n\nThe ferry was late.\n"
        );
        assert!(again.manuscript().unwrap().contains("The ferry was late."));
    }

    #[test]
    fn a_file_changed_elsewhere_is_not_overwritten() {
        let t = Tmp::new();
        let mut p = t.project();
        let mut b = p.read("01-chapter-one.md").unwrap();
        b.text.push_str("Mine.");
        fs::write(p.chapter_path(&b.name), "Theirs.").unwrap();
        assert!(matches!(p.save(&mut b), Err(DeskError::Conflict(_))));
        assert_eq!(
            fs::read_to_string(p.chapter_path(&b.name)).unwrap(),
            "Theirs."
        );
        assert!(b.is_dirty());
        let copy = p.save_copy(&b).unwrap();
        assert!(p.read(&copy).unwrap().text.ends_with("Mine."));
    }

    #[test]
    fn every_save_keeps_the_version_it_replaced() {
        let t = Tmp::new();
        let p = t.project();
        let mut b = p.read("01-chapter-one.md").unwrap();
        for text in ["one", "two", "three"] {
            b.text = text.into();
            p.save(&mut b).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        let v = p.versions(&b.name);
        assert_eq!(v.len(), 3);
        assert_eq!(p.read_version(&v[0]).unwrap(), "two");
        assert_eq!(p.read_version(&v[2]).unwrap(), "# Chapter One\n\n");
        assert!(
            !v[0].path.starts_with(&p.dir),
            "history stays out of the project folder"
        );
    }

    #[test]
    fn unsaved_text_can_be_brought_back() {
        let t = Tmp::new();
        let p = t.project();
        let mut b = p.read("01-chapter-one.md").unwrap();
        assert_eq!(p.stashed(&b), None);
        b.text.push_str("Not saved yet.");
        p.stash(&b).unwrap();

        // A new start reads the old file and finds the text that was put aside.
        let again = p.read(&b.name).unwrap();
        assert_eq!(p.stashed(&again).as_deref(), Some(b.text.as_str()));
        p.save(&mut b).unwrap();
        assert_eq!(p.stashed(&p.read(&b.name).unwrap()), None);
    }
    #[test]
    fn windows_line_endings_are_kept() {
        let t = Tmp::new();
        let p = t.project();
        fs::write(p.chapter_path("01-chapter-one.md"), "a\r\nb\r\n").unwrap();
        let mut b = p.read("01-chapter-one.md").unwrap();
        assert_eq!(b.text, "a\nb\n");
        b.text.push_str("c\n");
        p.save(&mut b).unwrap();
        assert_eq!(
            fs::read_to_string(p.chapter_path(&b.name)).unwrap(),
            "a\r\nb\r\nc\r\n"
        );
    }

    #[test]
    fn chapters_move_and_the_order_is_remembered() {
        let t = Tmp::new();
        let mut p = t.project();
        p.add_chapter("Two").unwrap();
        p.move_chapter(1, false).unwrap();
        p.move_chapter(0, false).unwrap(); // already first: nothing happens
        let again = Project::open(&p.dir, &t.0.join("data")).unwrap();
        assert_eq!(again.chapters, ["02-two.md", "01-chapter-one.md"]);
    }

    #[test]
    fn a_book_toml_decides_the_order_and_is_not_changed() {
        let t = Tmp::new();
        let dir = t.0.join("book");
        fs::create_dir_all(dir.join("chapters")).unwrap();
        fs::write(
            dir.join("book.toml"),
            "[book]\nslug = \"b\"\ntitle = \"Book\"\nauthor = \"B. Author\"\n[chapters]\norder = [\n\"z.md\",\n\"a.md\",\n]\n",
        )
        .unwrap();
        for n in ["a.md", "z.md", "extra.md", "a.md.20260101.bak"] {
            fs::write(dir.join("chapters").join(n), "x").unwrap();
        }
        let mut p = Project::open(&dir, &t.0.join("data")).unwrap();
        assert_eq!(p.meta.title, "Book");
        assert_eq!(p.chapters, ["z.md", "a.md", "extra.md"]);
        assert!(matches!(
            p.add_chapter("New"),
            Err(DeskError::OrderInBookToml)
        ));
        assert!(matches!(
            p.move_chapter(0, true),
            Err(DeskError::OrderInBookToml)
        ));
    }

    #[test]
    fn a_pdf_with_letters_it_cannot_show_is_refused() {
        let t = Tmp::new();
        let p = t.project();
        let mut b = p.read("01-chapter-one.md").unwrap();
        b.text
            .push_str("Say \u{41f}\u{440}\u{438}\u{432}\u{435}\u{442}.\n");
        p.save(&mut b).unwrap();
        let pdf = t.0.join("out.pdf");
        let why = p.export(&pdf).unwrap_err().to_string();
        assert!(why.contains('\u{41f}') && why.contains(".epub"), "{why}");
        assert!(!pdf.exists());
        p.export(&t.0.join("out.epub")).unwrap();
    }

    #[test]
    fn hostile_names_are_refused() {
        let t = Tmp::new();
        let p = t.project();
        for name in ["../x.md", "a/b.md", "C:\\x.md", "", ".md", "x.txt", "..md"] {
            assert!(matches!(p.read(name), Err(DeskError::BadName(_))), "{name}");
        }
        assert_eq!(slug("../../Etc: Passwd!"), "etc-passwd");
        assert_eq!(slug("\u{4e2d}\u{6587}"), "untitled");
        assert!(matches!(
            Project::create(&t.0, "The Salt Road", "", &t.0),
            Err(DeskError::Exists(_))
        ));
        assert!(matches!(
            Project::open(&t.0, &t.0),
            Err(DeskError::NoChapters(_))
        ));
    }
}
