use clap::{Parser, Subcommand};
use std::fs;
use std::path::{Path, PathBuf};
use writercraft_core::classics::{passages, story, Place, STORIES};
use writercraft_core::compare::{compare, compare_with, Standing, MIN_WORDS};
use writercraft_core::desk::{data_dir, Project};
use writercraft_core::{fleet_book, WriterEngine};

type Fallible<T> = Result<T, Box<dyn std::error::Error>>;

/// A book given as a folder, or as the name of a folder among the books.
fn book_path(book: &str) -> Fallible<PathBuf> {
    if Path::new(book).is_dir() {
        return Ok(PathBuf::from(book));
    }
    let dir =
        fleet_book::books_dir().ok_or("no books found; give a folder or set WRITERCRAFT_BOOKS")?;
    let path = dir.join(book);
    if path.is_dir() {
        Ok(path)
    } else {
        Err(format!("no book {book:?} in {}", dir.display()).into())
    }
}

/// An engine with the scene cards of a project, or with the two sample scenes.
fn engine_for(project: Option<&Path>) -> Fallible<WriterEngine> {
    let mut engine = WriterEngine::new();
    match project {
        Some(dir) => engine.set_scenes(Project::open(dir, &data_dir())?.meta.scenes),
        None => eprintln!("no --project given: showing the built-in sample scenes"),
    }
    Ok(engine)
}

#[derive(Parser)]
#[command(
    name = "writercraft-cli",
    version,
    about = "Writing projects, revision and story tools on the command line"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Read a text and list the places worth a second look, with line numbers
    Revise {
        /// Path to the Markdown or text file
        path: PathBuf,
        /// Emit the whole report as JSON
        #[arg(long)]
        json: bool,
    },
    /// Compare a text of 300 words or more with classic short stories
    Compare {
        /// Path to the Markdown or text file
        path: PathBuf,
        /// Compare with one story only, by its short name (see `classics`), or with a file of yours
        #[arg(short, long)]
        with: Option<String>,
        /// Emit the whole comparison as JSON
        #[arg(long)]
        json: bool,
    },
    /// List the classic stories, or print one, or print famous openings and endings
    Classics {
        /// Short name of a story, or "openings" or "endings"
        name: Option<String>,
    },
    /// Start a project: a folder with one empty chapter
    New {
        title: String,
        #[arg(short, long, default_value = "")]
        author: String,
        /// Folder in which the project folder is made
        #[arg(short, long, default_value = ".")]
        parent: PathBuf,
    },
    /// List the chapters of a project with their word counts
    Project { dir: PathBuf },
    /// Write a project as one file; the ending decides the format (.pdf, .epub, .rtf, .html, .shunn.html, .md, .typ)
    Export { dir: PathBuf, out: PathBuf },
    /// List the scene cards of a project
    Scenes {
        #[arg(short, long)]
        project: Option<PathBuf>,
    },
    /// Mean mood and lowest point of the scene cards
    Arc {
        #[arg(short, long)]
        project: Option<PathBuf>,
    },
    /// Generate a structured beat sheet by genre (romance, thriller, scifi, etc.)
    Beats {
        #[arg(short, long, default_value = "romance")]
        genre: String,
        #[arg(short, long, default_value = "Untitled Project")]
        title: String,
        #[arg(short, long, default_value = "Protagonist")]
        protagonist: String,
    },
    /// List the trope catalog
    Tropes,
    /// Parse a Fountain screenplay file (.fountain)
    Screenplay {
        /// Path to the .fountain file
        path: PathBuf,
    },
    /// Readability scores, stock phrases and open [construction] claims of a file
    Audit {
        /// Path to the markdown file
        path: PathBuf,
    },
    /// Parse a BibTeX bibliography file
    Bibtex {
        /// Path to the .bib file
        path: PathBuf,
    },
    /// Word counts, readability and open claims of a book with a book.toml (or of all books)
    Book {
        /// Book slug or directory (e.g. on-metacraft, on-ai-takeover, or omit for all)
        slug_or_dir: Option<String>,
    },
    /// A closer look at one chapter of a book
    Deep {
        /// Book slug (e.g. on-metacraft)
        book: String,
        /// Chapter file name (e.g. 01-the-breach.md)
        chapter: String,
    },
    /// What the next chapter has to pick up, and a prompt for a model
    Continue {
        /// Book slug (e.g. on-metacraft)
        book: String,
        /// Chapter file name (e.g. 01-the-breach.md)
        chapter: String,
    },
    /// List all discovered Calibre libraries on the system
    CalibreLibs,
    /// Search books in a Calibre library
    CalibreSearch {
        /// Search query (title, author, series, tag)
        query: String,
        /// Optional library path override (defaults to first discovered)
        #[arg(short, long)]
        library: Option<PathBuf>,
        /// Max results limit (default 20)
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// Grade a file for stock phrases, "not X, but Y", lists of three and hedges
    Lint {
        /// Path to the markdown file
        path: PathBuf,
    },
    /// Plan the next chapter from your notes, and print a prompt for a model (calls no model)
    DraftNext {
        /// Book slug (e.g. on-metacraft)
        book: String,
        /// Preceding chapter file (e.g. 01-the-breach.md)
        chapter: String,
        /// What should happen or be argued, one point per line
        #[arg(short, long)]
        hint: Option<String>,
        /// What the chapter is about, in one sentence
        #[arg(short, long)]
        thesis: Option<String>,
        /// Tone, in your own words
        #[arg(short = 'T', long, default_value = "")]
        tone: String,
    },
    /// Draft a blog post and a Hacker News text from a chapter into a local folder; sends nothing
    Syndicate {
        /// Path to the source markdown chapter
        path: PathBuf,
        /// Staging directory for generated drafts (defaults to ./outbox)
        #[arg(short, long, default_value = "outbox")]
        out_dir: PathBuf,
    },
    /// List the essays
    Essays,
    /// Print an essay: dialectic, canon, frontier, tropes or publishing
    Essay {
        /// Essay slug
        slug: String,
    },
    /// Check who knows what when: finds people who act on facts they have not learned
    Epistemic {
        /// JSON file with "facts" and "scenes"; without it the sample is checked
        path: Option<PathBuf>,
        /// Print the sample file to start from
        #[arg(long)]
        sample: bool,
    },
    /// Compare how the characters of a Fountain script speak, and find slips of point of view
    Idiolect {
        /// Path to the script or text file
        path: PathBuf,
        /// Declared POV character (for head-hopping check)
        #[arg(short, long, default_value = "Protagonist")]
        pov: String,
    },
    /// Across all books: autonomy levels, terms with two spellings, open claims
    FleetHarmonize,
    /// Most frequent words in one or more files (unicode-aware, apostrophes kept)
    Freq {
        /// Files to read (UTF-8)
        files: Vec<PathBuf>,
        /// How many words to report
        #[arg(short, long, default_value_t = 20)]
        top: usize,
        /// Fold case so "The" and "the" count together
        #[arg(long)]
        ignore_case: bool,
        /// Extra stopword file, one word per line
        #[arg(long)]
        stopwords: Option<PathBuf>,
        /// Keep function words such as "the" and "and"
        #[arg(long)]
        keep_stopwords: bool,
        /// Emit JSON instead of a text table
        #[arg(long)]
        json: bool,
    },
    /// Print the application command catalog as JSON
    #[command(name = "commands")]
    CommandCatalog,
}

fn print<T: serde::Serialize>(value: &T) -> Fallible<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn main() {
    if let Err(e) = run(Cli::parse()) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Fallible<()> {
    let mut engine = WriterEngine::new();

    match cli.command {
        Commands::Revise { path, json } => {
            let report = engine.revise(&fs::read_to_string(&path)?);
            if json {
                return print(&report);
            }
            for f in &report.findings {
                let shown: String = f.text.chars().take(70).collect();
                println!("{}: {}: {shown} | {}", f.line, f.kind.label(), f.note);
            }
            println!(
                "-- {} words, {} sentences of {:.1} words on average, {} findings",
                report.words,
                report.sentences,
                report.mean_sentence,
                report.findings.len()
            );
        }
        Commands::Compare { path, with, json } => {
            let text = fs::read_to_string(&path)?;
            let found = match with.as_deref() {
                Some(own) if story(own).is_none() => {
                    let reference = fs::read_to_string(own)
                        .map_err(|e| format!("no story or file {own:?}: {e}"))?;
                    compare_with(&text, own, &reference)
                }
                slug => compare(&text, slug),
            };
            let found = found.ok_or(format!("a comparison needs at least {MIN_WORDS} words"))?;
            if json {
                return print(&found);
            }
            println!("{} words, beside {}", found.words, found.reference);
            for r in &found.rows {
                let side = match r.standing {
                    Standing::Below => "below",
                    Standing::Inside => "",
                    Standing::Above => "above",
                };
                println!(
                    "{:<44} {:>6.1}  ({:.1} to {:.1}) {side:5} {}",
                    r.label, r.yours, r.low, r.high, r.advice
                );
            }
            println!("-- {} of {} outside", found.outside(), found.rows.len());
        }
        Commands::Classics { name } => match name.as_deref() {
            None => {
                for s in &STORIES {
                    println!("{:<28} {}, {} ({})", s.slug, s.title, s.author, s.year);
                }
            }
            Some(kind @ ("openings" | "endings")) => {
                let place = if kind == "openings" {
                    Place::Opening
                } else {
                    Place::Ending
                };
                for p in passages().iter().filter(|p| p.place == place) {
                    println!("{}\n  {}, {} ({})\n", p.text, p.author, p.work, p.year);
                }
            }
            Some(slug) => println!("{}", story(slug).ok_or(format!("no story {slug:?}"))?.text),
        },
        Commands::New {
            title,
            author,
            parent,
        } => {
            let project = Project::create(&parent, &title, &author, &data_dir())?;
            println!("{}", project.dir.display());
        }
        Commands::Project { dir } => {
            let project = Project::open(&dir, &data_dir())?;
            let mut total = 0;
            for name in &project.chapters {
                let words = engine.revise(&project.read(name)?.text).words;
                total += words;
                println!("{words:>8}  {name}");
            }
            println!("{total:>8}  {}", project.meta.title);
        }
        Commands::Export { dir, out } => {
            Project::open(&dir, &data_dir())?.export(&out)?;
            println!("{}", out.display());
        }
        Commands::Scenes { project } => print(&engine_for(project.as_deref())?.active_scenes)?,
        Commands::Arc { project } => {
            print(&engine_for(project.as_deref())?.analyze_narrative_arc()?)?;
        }
        Commands::Beats {
            genre,
            title,
            protagonist,
        } => {
            let sheet = engine.generate_beats(&genre, &title, &protagonist);
            println!("{}", serde_json::to_string_pretty(&sheet)?);
        }
        Commands::Tropes => {
            let tropes = engine.get_tropes();
            println!("{}", serde_json::to_string_pretty(&tropes)?);
        }
        Commands::Screenplay { path } => {
            let content = fs::read_to_string(&path)?;
            let analysis = engine.parse_fountain(&content);
            println!("{}", serde_json::to_string_pretty(&analysis)?);
        }
        Commands::Audit { path } => {
            let content = fs::read_to_string(&path)?;
            let fname = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("document.md");
            let read_audit = engine.audit_readability(&content);
            let claims = engine.audit_claims(fname, &content);

            let combined = serde_json::json!({
                "file": fname,
                "readability": read_audit,
                "unverified_claims": claims,
            });
            println!("{}", serde_json::to_string_pretty(&combined)?);
        }
        Commands::Bibtex { path } => {
            let content = fs::read_to_string(&path)?;
            let entries = engine.parse_bibtex(&content);
            println!("{}", serde_json::to_string_pretty(&entries)?);
        }
        Commands::Book { slug_or_dir } => match slug_or_dir {
            Some(book) => print(&engine.inspect_fleet_book(&book_path(&book)?)?)?,
            None => {
                let dir = fleet_book::books_dir().ok_or("no books found; set WRITERCRAFT_BOOKS")?;
                print(&engine.scan_all_fleet_books(&dir))?;
            }
        },
        Commands::Deep { book, chapter } => {
            let text = engine.read_chapter_content(&book_path(&book)?, &chapter)?;
            print(&engine.analyze_chapter_deep(&chapter, &text))?;
        }
        Commands::Continue { book, chapter } => {
            let dir = book_path(&book)?;
            let text = engine.read_chapter_content(&dir, &chapter)?;
            let analysis = engine.analyze_chapter_deep(&chapter, &text);
            let files = engine.inspect_fleet_book(&dir)?.manifest.chapter_files;
            let next = files.iter().skip_while(|f| **f != chapter).nth(1);
            print(&engine.synthesize_continuation(&book, &analysis, next.map(String::as_str)))?;
        }
        Commands::CalibreLibs => {
            let libs = engine.discover_calibre_libraries();
            println!("{}", serde_json::to_string_pretty(&libs)?);
        }
        Commands::CalibreSearch {
            query,
            library,
            limit,
        } => {
            let lib_path = match library {
                Some(p) => p,
                None => {
                    let libs = engine.discover_calibre_libraries();
                    if let Some(first) = libs.first() {
                        PathBuf::from(&first.path)
                    } else {
                        return Err("no Calibre library found; give one with --library".into());
                    }
                }
            };
            let books = engine.search_calibre(&lib_path, &query, limit)?;
            println!("{}", serde_json::to_string_pretty(&books)?);
        }
        Commands::Lint { path } => {
            let content = fs::read_to_string(&path)?;
            let audit = engine.audit_style_guide(&content);
            println!("{}", serde_json::to_string_pretty(&audit)?);
        }
        Commands::DraftNext {
            book,
            chapter,
            hint,
            thesis,
            tone,
        } => {
            let dir = book_path(&book)?;
            let text = engine.read_chapter_content(&dir, &chapter)?;
            let analysis = engine.analyze_chapter_deep(&chapter, &text);
            let plan =
                engine.plan_next_chapter(&writercraft_core::companion::ChapterDraftRequest {
                    book_title: engine.inspect_fleet_book(&dir)?.manifest.title,
                    preceding_chapter_title: analysis.title,
                    ending_excerpt: analysis.closing_excerpt,
                    writer_hints: hint.unwrap_or_default(),
                    thesis: thesis.unwrap_or_default(),
                    tone,
                    target_word_count: 0,
                    open_claims: analysis.claims.into_iter().map(|c| c.claim_text).collect(),
                    ..Default::default()
                });
            print(&plan)?;
        }
        Commands::Syndicate { path, out_dir } => {
            let content = fs::read_to_string(&path)?;
            let title = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Chapter");
            let syn = engine.companion_syndicate(title, &content, Some(&out_dir))?;
            println!("{}", serde_json::to_string_pretty(&syn)?);
        }
        Commands::Essays => {
            let list = engine.list_craft_essays();
            println!("{}", serde_json::to_string_pretty(&list)?);
        }
        Commands::Essay { slug } => match engine.get_craft_essay(&slug) {
            Some(essay) => {
                println!("\n=== {} ===", essay.title);
                println!("{}\n", essay.subtitle);
                println!(
                    "Category: {} | Reading Time: ~{} min | Words: {}\n",
                    essay.category, essay.reading_time_mins, essay.word_count
                );
                println!("--------------------------------------------------");
                println!("{}", essay.content_markdown);
            }
            None => {
                eprintln!("Unknown essay slug '{}'. Available: dialectic, canon, frontier, tropes, publishing", slug);
                std::process::exit(1);
            }
        },
        Commands::Epistemic { path, sample } => {
            if sample {
                return print(&engine.sample_epistemic_graph());
            }
            let graph = match &path {
                Some(p) => writercraft_core::epistemic_matrix::EpistemicGraph::from_json(
                    &fs::read_to_string(p)?,
                )?,
                None => engine.sample_epistemic_graph(),
            };
            print(&serde_json::json!({
                "is_sample": path.is_none(),
                "facts": graph.facts,
                "timeline_beats": graph.build_timeline(),
                "anomalies": engine.validate_epistemic_graph(&graph),
            }))?;
        }
        Commands::Idiolect { path, pov } => {
            print(&engine.audit_script_voices(&fs::read_to_string(&path)?, &pov))?;
        }
        Commands::FleetHarmonize => {
            let dir = fleet_book::books_dir().ok_or("no books found; set WRITERCRAFT_BOOKS")?;
            print(&engine.harmonize_fleet_corpus(&dir))?;
        }
        Commands::Freq {
            files,
            top,
            ignore_case,
            stopwords,
            keep_stopwords,
            json,
        } => {
            let mut joined = String::new();
            for path in &files {
                let text = fs::read_to_string(path)
                    .map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
                joined.push_str(&text);
                joined.push('\n');
            }
            let extra = stopwords
                .as_deref()
                .map(writercraft_core::wordfreq::load_stopwords_file);
            let report =
                engine.word_frequency(&joined, top, ignore_case, !keep_stopwords, extra.as_deref());
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else if report.top.is_empty() {
                println!("(no words)");
            } else {
                let width = report
                    .top
                    .iter()
                    .map(|row| row.word.chars().count())
                    .max()
                    .unwrap_or(0);
                for row in &report.top {
                    println!("{:>6}  {:<width$}", row.count, row.word, width = width);
                }
                println!(
                    "-- {} tokens, {} counted, {} stopped, {} unique",
                    report.total_tokens,
                    report.counted_tokens,
                    report.stopped_tokens,
                    report.unique_words
                );
            }
        }
        Commands::CommandCatalog => {
            const COMMANDS: &[(&str, &str)] = &[
                ("file.new", "New project..."),
                ("file.open", "Open project folder..."),
                ("file.sample", "Open the sample project"),
                ("file.save", "Save chapter"),
                ("file.save_all", "Save all chapters"),
                ("file.export", "Export manuscript..."),
                ("file.reveal", "Show folder in Explorer"),
                ("file.close", "Close project"),
                ("file.quit", "Quit"),
                ("recent.clear", "Clear this list"),
                ("edit.undo", "Undo"),
                ("edit.redo", "Redo"),
                ("edit.cut", "Cut"),
                ("edit.copy", "Copy"),
                ("edit.paste", "Paste"),
                ("edit.all", "Select all"),
                ("edit.find", "Find and replace..."),
                ("edit.preferences", "Preferences..."),
                ("view.zoom_in", "Zoom in"),
                ("view.zoom_out", "Zoom out"),
                ("view.zoom_reset", "Reset zoom"),
                ("view.focus", "Only the text"),
                ("view.marks", "Marks in the text"),
                ("view.tabs", "Tab bar"),
                ("view.status", "Status bar"),
                ("view.larger", "Larger text"),
                ("view.smaller", "Smaller text"),
                ("view.daylight", "Switch light and dark"),
                ("view.reset", "Reset the layout"),
                ("write.chapter", "Add chapter..."),
                ("write.next", "Next finding"),
                ("write.previous", "Previous finding"),
                ("pane.revise", "Revise"),
                ("pane.draft", "Write a chapter, with help"),
                ("pane.compare", "Compare with the classics"),
                ("pane.words", "Word frequency"),
                ("pane.versions", "Earlier versions"),
                ("beats.romance", "Romance"),
                ("beats.thriller", "Thriller"),
                ("beats.action", "Action"),
                ("beats.scifi", "Science fiction"),
                ("beats.frankenstein", "All tropes at once"),
                ("write.stage", "Stage a blog post in the outbox"),
                ("go.desk", "Desk"),
                ("go.corkboard", "Corkboard"),
                ("go.screenplay", "Screenplay"),
                ("go.sources", "Sources"),
                ("go.books", "Books"),
                ("go.calibre", "Calibre"),
                ("go.essays", "Essays"),
                ("help.welcome", "Welcome screen"),
                ("help.palette", "Command palette..."),
                ("help.shortcuts", "Keyboard shortcuts..."),
                ("help.start", "Getting started..."),
                ("help.usage", "Usage (GUI, CLI & MCP)..."),
                ("help.tips", "Tips & tricks..."),
                ("help.pitfalls", "Common pitfalls & safety..."),
                ("help.planned", "Planned extensions..."),
                ("help.docs", "Project files & docs..."),
                ("help.licenses", "Licenses & notices..."),
                ("help.about", "About WriterCraft"),
            ];
            let rows: Vec<_> = COMMANDS
                .iter()
                .map(|(id, label)| serde_json::json!({ "id": id, "label": label }))
                .collect();
            print(&serde_json::json!({ "commands": rows }))?;
        }
    }
    Ok(())
}
