//! WriterCraft MCP server: JSON-RPC over stdio, one message per line.
//!
//! Run it with `--stdio` or `mcp`. It opens no port and calls no language model.
use serde_json::{json, Value};
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use writercraft_core::classics::STORIES;
use writercraft_core::compare::{compare, MIN_WORDS};
use writercraft_core::desk::{data_dir, Project};
use writercraft_core::epistemic_matrix::EpistemicGraph;
use writercraft_core::{fleet_book, WriterEngine};

/// Newest MCP revision this server speaks.
const PROTOCOL_VERSION: &str = "2026-07-28";
/// Revisions this server can answer in. On `initialize` the client's requested version is
/// echoed when listed, else [`PROTOCOL_VERSION`] (MCP version negotiation, as in devcraft).
/// Claude Code rejected a fixed 2026-07-28 reply ("protocol version is not supported"), BUG-098.
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[
    PROTOCOL_VERSION,
    "2025-11-25",
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
];

fn negotiate_protocol(params: Option<&serde_json::Value>) -> &'static str {
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(serde_json::Value::as_str);
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|v| Some(*v) == asked)
        .unwrap_or(PROTOCOL_VERSION)
}

/// A book given as a folder, or as the name of a folder among the books.
fn book_path(book: &str) -> Result<PathBuf, String> {
    if book.is_empty() {
        return Err("name a book or give its folder".into());
    }
    if Path::new(book).is_dir() {
        return Ok(PathBuf::from(book));
    }
    let dir = fleet_book::books_dir().ok_or("no books found; set WRITERCRAFT_BOOKS")?;
    let path = dir.join(book);
    if path.is_dir() {
        Ok(path)
    } else {
        Err(format!("no book {book:?} in {}", dir.display()))
    }
}

/// Scene cards of a project folder, or the two sample scenes when none is named.
fn load_scenes(engine: &mut WriterEngine, arguments: &Value) -> Result<bool, String> {
    let Some(dir) = arguments.get("project_dir").and_then(Value::as_str) else {
        *engine = WriterEngine::new();
        return Ok(true);
    };
    let project = Project::open(Path::new(dir), &data_dir()).map_err(|e| e.to_string())?;
    engine.set_scenes(project.meta.scenes);
    Ok(false)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = WriterEngine::new();

    // Check if arguments contain --stdio or if stdin is piped
    let args: Vec<String> = std::env::args().collect();
    let is_stdio = args.iter().any(|a| a == "--stdio" || a == "mcp");

    if !is_stdio && args.len() <= 1 {
        let status = json!({
            "mcp_server": "writercraft",
            "version": env!("CARGO_PKG_VERSION"),
            "transport": "stdio; start with --stdio",
            "calibre_libraries": engine.discover_calibre_libraries().len(),
            "books_dir": fleet_book::books_dir(),
        });
        println!("{}", serde_json::to_string_pretty(&status)?);
        return Ok(());
    }
    // stdio JSON-RPC loop for agent protocol
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let reader = stdin.lock();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Ok(req) = serde_json::from_str::<Value>(trimmed) {
            // A message without an id is a notification and must not be answered.
            let Some(id) = req.get("id").cloned() else {
                continue;
            };
            let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");

            let response = match method {
                "initialize" => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "protocolVersion": negotiate_protocol(req.get("params")),
                        "serverInfo": { "name": "writercraft-mcp", "version": env!("CARGO_PKG_VERSION") },
                        "capabilities": { "tools": {} }
                    }
                }),
                "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
                "tools/list" => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "tools": [
                            {
                                "name": "writercraft_revise",
                                "description": "Revision pass over a text: stock phrases, contrast frames, lists of three, hedges, filter verbs, adverbs on dialogue, passives, echoes, long sentences, repeated openings, even rhythm, staccato, heaped comparisons, feelings by body part, blended feelings, explained endings. Every finding has line, byte offsets and a note. Changes nothing",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": { "text": { "type": "string" } },
                                    "required": ["text"]
                                }
                            },
                            {
                                "name": "writercraft_compare",
                                "description": "Compare a text of 300 words or more with classic short stories: variety of sentence openings, unevenness of sentences and paragraphs, names, comparisons, smells, silence, dialogue, each with the range of the classics and advice. It does not and cannot tell who or what wrote a text",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "text": { "type": "string" },
                                        "with": { "type": "string", "description": "One story only", "enum": STORIES.iter().map(|s| s.slug).collect::<Vec<_>>() }
                                    },
                                    "required": ["text"]
                                }
                            },
                            {
                                "name": "writercraft_project",
                                "description": "Read a writing project: title, author, chapter order, word counts, target. Read only",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": { "project_dir": { "type": "string" } },
                                    "required": ["project_dir"]
                                }
                            },
                            {
                                "name": "writercraft_scenes",
                                "description": "Scene cards of a project folder; without project_dir, two built-in sample scenes",
                                "inputSchema": { "type": "object", "properties": { "project_dir": { "type": "string" } } }
                            },
                            {
                                "name": "writercraft_arc",
                                "description": "Mean mood, lowest scene and tropes of a project's scene cards; without project_dir, of the sample scenes",
                                "inputSchema": { "type": "object", "properties": { "project_dir": { "type": "string" } } }
                            },
                            {
                                "name": "writercraft_generate_beats",
                                "description": "Template beat sheet by genre (romance, thriller, action, scifi, frankenstein). Each beat says what the scene has to do. Any other genre gets scifi",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "genre": { "type": "string" },
                                        "title": { "type": "string" },
                                        "protagonist": { "type": "string" }
                                    },
                                    "required": ["genre", "title", "protagonist"]
                                }
                            },
                            {
                                "name": "writercraft_tropes",
                                "description": "List the trope catalog",
                                "inputSchema": { "type": "object", "properties": {} }
                            },
                            {
                                "name": "writercraft_parse_fountain",
                                "description": "Parse a Fountain screenplay into scenes, lines per character and a page estimate",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": { "text": { "type": "string" } },
                                    "required": ["text"]
                                }
                            },
                            {
                                "name": "writercraft_readability_audit",
                                "description": "Flesch and Flesch-Kincaid scores (English) and a count of stock phrases",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": { "text": { "type": "string" } },
                                    "required": ["text"]
                                }
                            },
                            {
                                "name": "writercraft_word_frequency",
                                "description": "Most frequent words in a manuscript text: unicode-aware tokens, apostrophes kept, optional stopword filtering, ties broken alphabetically",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "text": { "type": "string" },
                                        "top": { "type": "integer" },
                                        "ignore_case": { "type": "boolean" },
                                        "filter_stopwords": { "type": "boolean" }
                                    },
                                    "required": ["text"]
                                }
                            },
                            {
                                "name": "writercraft_claim_audit",
                                "description": "List the [construction: ...] marks, which flag claims that still need a source",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "filename": { "type": "string" },
                                        "text": { "type": "string" }
                                    },
                                    "required": ["filename", "text"]
                                }
                            },
                            {
                                "name": "writercraft_bibtex_parse",
                                "description": "Parse BibTeX entries",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": { "bib_content": { "type": "string" } },
                                    "required": ["bib_content"]
                                }
                            },
                            {
                                "name": "writercraft_fleet_book_inspect",
                                "description": "Word counts, readability and open claims of a book that has a book.toml; empty or \"all\" scans every book",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": { "slug_or_path": { "type": "string" } }
                                }
                            },
                            {
                                "name": "writercraft_chapter_deep_analysis",
                                "description": "One chapter: readability, open claims, sentence rhythm, share of dialogue, last paragraph",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "book_slug": { "type": "string" },
                                        "chapter_file": { "type": "string" }
                                    },
                                    "required": ["book_slug", "chapter_file"]
                                }
                            },
                            {
                                "name": "writercraft_continuation_synthesize",
                                "description": "What the next chapter has to pick up from this one, and a drafting prompt",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "book_slug": { "type": "string" },
                                        "chapter_file": { "type": "string" }
                                    },
                                    "required": ["book_slug", "chapter_file"]
                                }
                            },
                            {
                                "name": "writercraft_calibre_libraries",
                                "description": "List the Calibre libraries on this computer. Read only",
                                "inputSchema": { "type": "object", "properties": {} }
                            },
                            {
                                "name": "writercraft_calibre_search",
                                "description": "Search books in a Calibre library by query string matching title, author, series, or tags",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "query": { "type": "string" },
                                        "library_path": { "type": "string" },
                                        "limit": { "type": "integer" }
                                    },
                                    "required": ["query"]
                                }
                            },
                            {
                                "name": "writercraft_style_lint",
                                "description": "Grade a text for stock phrases, contrast frames, lists of three and hedges. For positions and more rules use writercraft_revise",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": { "text": { "type": "string" } },
                                    "required": ["text"]
                                }
                            },
                            {
                                "name": "writercraft_companion_draft",
                                "description": "Plan the next chapter from your notes and build a drafting prompt from them. Calls no model and writes no prose; lists what the notes leave open",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "book_title": { "type": "string" },
                                        "preceding_title": { "type": "string" },
                                        "ending_excerpt": { "type": "string" },
                                        "hints": { "type": "string", "description": "What happens or is argued, one point per line" },
                                        "thesis": { "type": "string", "description": "What the chapter is about, in one sentence" },
                                        "tone": { "type": "string" },
                                        "target_words": { "type": "integer" }
                                    },
                                    "required": ["book_title", "preceding_title", "ending_excerpt"]
                                }
                            },
                            {
                                "name": "writercraft_companion_syndicate",
                                "description": "Draft a blog post and a Hacker News text from the chapter's own sentences into a local folder. Sends nothing",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "title": { "type": "string" },
                                        "text": { "type": "string" },
                                        "out_dir": { "type": "string" }
                                    },
                                    "required": ["title", "text"]
                                }
                            },
                            {
                                "name": "writercraft_list_craft_essays",
                                "description": "List the essays on craft",
                                "inputSchema": { "type": "object", "properties": {} }
                            },
                            {
                                "name": "writercraft_read_craft_essay",
                                "description": "Read an essay: dialectic, canon, frontier, tropes or publishing",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "slug": { "type": "string" }
                                    },
                                    "required": ["slug"]
                                }
                            },
                            {
                                "name": "writercraft_frankenstein_beats",
                                "description": "The satirical Frankenstein Smorgasbord beat sheet: four genres' worst habits in one plot",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "title": { "type": "string" },
                                        "protagonist": { "type": "string" }
                                    }
                                }
                            },
                            {
                                "name": "writercraft_epistemic_validate",
                                "description": "Who knows what when: finds people who act on facts they have not learned yet. Without graph it checks the built-in sample and returns it as a pattern to copy",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": { "graph": { "type": "object", "description": "{ facts: { id: {...} }, scenes: [...] }, shaped as in the sample" } }
                                }
                            },
                            {
                                "name": "writercraft_idiolect_audit",
                                "description": "Compare how the characters of a Fountain script speak, and find slips of point of view",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "text": { "type": "string" },
                                        "declared_pov": { "type": "string" }
                                    },
                                    "required": ["text"]
                                }
                            },
                            {
                                "name": "writercraft_fleet_harmonize",
                                "description": "Across all books: mentions of the autonomy levels L0-L4, terms written two ways, open claims",
                                "inputSchema": { "type": "object", "properties": {} }
                            }
                        ]
                    }
                }),
                "tools/call" => {
                    let tool_name = req
                        .get("params")
                        .and_then(|p| p.get("name"))
                        .and_then(|n| n.as_str())
                        .unwrap_or("");
                    let arguments = req
                        .get("params")
                        .and_then(|p| p.get("arguments"))
                        .cloned()
                        .unwrap_or(json!({}));

                    let call_result: Value = match tool_name {
                        "writercraft_revise" => {
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            json!(engine.revise(text))
                        }
                        "writercraft_compare" => {
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            let with = arguments.get("with").and_then(|v| v.as_str());
                            match compare(text, with) {
                                Some(c) => json!(c),
                                None => json!({
                                    "error": format!("needs at least {MIN_WORDS} words and a known story"),
                                    "stories": STORIES
                                }),
                            }
                        }
                        "writercraft_project" => {
                            let dir = arguments
                                .get("project_dir")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            match Project::open(Path::new(dir), &data_dir()) {
                                Ok(p) => {
                                    let chapters: Vec<Value> = p
                                        .chapters
                                        .iter()
                                        .map(|name| match p.read(name) {
                                            Ok(b) => json!({ "file": name, "words": engine.revise(&b.text).words }),
                                            Err(e) => json!({ "file": name, "error": e.to_string() }),
                                        })
                                        .collect();
                                    json!({
                                        "title": p.meta.title,
                                        "author": p.meta.author,
                                        "target_words": p.meta.target_words,
                                        "scene_cards": p.meta.scenes.len(),
                                        "chapters": chapters
                                    })
                                }
                                Err(e) => json!({ "error": e.to_string() }),
                            }
                        }
                        "writercraft_scenes" => match load_scenes(&mut engine, &arguments) {
                            Ok(sample) => {
                                json!({ "is_sample": sample, "scenes": engine.active_scenes })
                            }
                            Err(e) => json!({ "error": e }),
                        },
                        "writercraft_arc" => {
                            match load_scenes(&mut engine, &arguments).and_then(|sample| {
                                Ok((
                                    sample,
                                    engine.analyze_narrative_arc().map_err(|e| e.to_string())?,
                                ))
                            }) {
                                Ok((sample, arc)) => json!({ "is_sample": sample, "arc": arc }),
                                Err(e) => json!({ "error": e }),
                            }
                        }
                        "writercraft_generate_beats" => {
                            let g = arguments
                                .get("genre")
                                .and_then(|v| v.as_str())
                                .unwrap_or("scifi");
                            let t = arguments
                                .get("title")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Untitled");
                            let p = arguments
                                .get("protagonist")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Protagonist");
                            let sheet = engine.generate_beats(g, t, p);
                            json!(sheet)
                        }
                        "writercraft_tropes" => json!({ "tropes": engine.get_tropes() }),
                        "writercraft_parse_fountain" => {
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            json!(engine.parse_fountain(text))
                        }
                        "writercraft_readability_audit" => {
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            json!(engine.audit_readability(text))
                        }
                        "writercraft_word_frequency" => {
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            let top = arguments.get("top").and_then(|v| v.as_u64()).unwrap_or(20)
                                as usize;
                            let ignore_case = arguments
                                .get("ignore_case")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            let filter_stopwords = arguments
                                .get("filter_stopwords")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            json!(engine.word_frequency(
                                text,
                                top,
                                ignore_case,
                                filter_stopwords,
                                None
                            ))
                        }
                        "writercraft_claim_audit" => {
                            let fname = arguments
                                .get("filename")
                                .and_then(|v| v.as_str())
                                .unwrap_or("manuscript.md");
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            json!({ "claims": engine.audit_claims(fname, text) })
                        }
                        "writercraft_bibtex_parse" => {
                            let bib = arguments
                                .get("bib_content")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            json!({ "entries": engine.parse_bibtex(bib) })
                        }
                        "writercraft_fleet_book_inspect" => {
                            let target = arguments
                                .get("slug_or_path")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            if target.is_empty() || target == "all" {
                                match fleet_book::books_dir() {
                                    Some(dir) => {
                                        json!({ "fleet_books": engine.scan_all_fleet_books(&dir) })
                                    }
                                    None => {
                                        json!({ "error": "no books found; set WRITERCRAFT_BOOKS" })
                                    }
                                }
                            } else {
                                match book_path(target).and_then(|p| engine.inspect_fleet_book(&p))
                                {
                                    Ok(res) => json!(res),
                                    Err(e) => json!({ "error": e }),
                                }
                            }
                        }
                        "writercraft_chapter_deep_analysis" => {
                            let book_slug = arguments
                                .get("book_slug")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let chapter_file = arguments
                                .get("chapter_file")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            match book_path(book_slug)
                                .and_then(|dir| engine.read_chapter_content(&dir, chapter_file))
                            {
                                Ok(content) => {
                                    let analysis =
                                        engine.analyze_chapter_deep(chapter_file, &content);
                                    json!(analysis)
                                }
                                Err(e) => json!({ "error": e }),
                            }
                        }
                        "writercraft_continuation_synthesize" => {
                            let book_slug = arguments
                                .get("book_slug")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let chapter_file = arguments
                                .get("chapter_file")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            match book_path(book_slug)
                                .and_then(|dir| engine.read_chapter_content(&dir, chapter_file))
                            {
                                Ok(content) => {
                                    let analysis =
                                        engine.analyze_chapter_deep(chapter_file, &content);
                                    let scaffold =
                                        engine.synthesize_continuation(book_slug, &analysis, None);
                                    json!(scaffold)
                                }
                                Err(e) => json!({ "error": e }),
                            }
                        }
                        "writercraft_calibre_libraries" => {
                            json!({ "libraries": engine.discover_calibre_libraries() })
                        }
                        "writercraft_calibre_search" => {
                            let query = arguments
                                .get("query")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let limit = arguments
                                .get("limit")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(20) as usize;
                            let lib_path_arg =
                                arguments.get("library_path").and_then(|v| v.as_str());

                            let lib_path = match lib_path_arg {
                                Some(lp) => Path::new(lp).to_path_buf(),
                                None => match engine.discover_calibre_libraries().first() {
                                    Some(first) => PathBuf::from(&first.path),
                                    None => PathBuf::new(),
                                },
                            };
                            match engine.search_calibre(&lib_path, query, limit) {
                                Ok(books) => json!({
                                    "library": lib_path.to_string_lossy(),
                                    "query": query,
                                    "total_found": books.len(),
                                    "books": books
                                }),
                                Err(e) => json!({ "error": e }),
                            }
                        }
                        "writercraft_style_lint" => {
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            json!(engine.audit_style_guide(text))
                        }
                        "writercraft_companion_draft" => {
                            let get = |key: &str| {
                                arguments
                                    .get(key)
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string()
                            };
                            let ending_excerpt = get("ending_excerpt");
                            json!(engine.plan_next_chapter(
                                &writercraft_core::companion::ChapterDraftRequest {
                                    book_title: get("book_title"),
                                    preceding_chapter_title: get("preceding_title"),
                                    writer_hints: get("hints"),
                                    thesis: get("thesis"),
                                    tone: get("tone"),
                                    target_word_count: arguments
                                        .get("target_words")
                                        .and_then(Value::as_u64)
                                        .unwrap_or(0)
                                        as usize,
                                    open_claims: engine
                                        .audit_claims("excerpt", &ending_excerpt)
                                        .into_iter()
                                        .map(|c| c.claim_text)
                                        .collect(),
                                    ending_excerpt,
                                    ..Default::default()
                                }
                            ))
                        }
                        "writercraft_companion_syndicate" => {
                            let title = arguments
                                .get("title")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Untitled");
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            let out_dir_str = arguments
                                .get("out_dir")
                                .and_then(|v| v.as_str())
                                .unwrap_or("outbox");
                            let out_path = Path::new(out_dir_str);
                            match engine.companion_syndicate(title, text, Some(out_path)) {
                                Ok(res) => json!(res),
                                Err(e) => json!({ "error": e }),
                            }
                        }
                        "writercraft_list_craft_essays" => {
                            json!({ "essays": engine.list_craft_essays() })
                        }
                        "writercraft_read_craft_essay" => {
                            let slug = arguments
                                .get("slug")
                                .and_then(|v| v.as_str())
                                .unwrap_or("dialectic");
                            match engine.get_craft_essay(slug) {
                                Some(essay) => json!({
                                    "slug": essay.slug,
                                    "title": essay.title,
                                    "subtitle": essay.subtitle,
                                    "category": essay.category,
                                    "reading_time_mins": essay.reading_time_mins,
                                    "word_count": essay.word_count,
                                    "abstract": essay.abstract_text,
                                    "content_markdown": essay.content_markdown
                                }),
                                None => json!({ "error": format!("Unknown essay slug: {}", slug) }),
                            }
                        }
                        "writercraft_frankenstein_beats" => {
                            let title = arguments
                                .get("title")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Untitled");
                            let protagonist = arguments
                                .get("protagonist")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Protagonist");
                            json!(engine.generate_frankenstein_beats(title, protagonist))
                        }
                        "writercraft_epistemic_validate" => {
                            let given = arguments.get("graph");
                            let graph = match given {
                                Some(g) => EpistemicGraph::from_json(&g.to_string())
                                    .map_err(|e| e.to_string()),
                                None => Ok(engine.sample_epistemic_graph()),
                            };
                            match graph {
                                Ok(graph) => json!({
                                    "is_sample": given.is_none(),
                                    "graph": graph,
                                    "timeline_beats": graph.build_timeline(),
                                    "anomalies": engine.validate_epistemic_graph(&graph)
                                }),
                                Err(e) => json!({ "error": e }),
                            }
                        }
                        "writercraft_idiolect_audit" => {
                            let text = arguments.get("text").and_then(|v| v.as_str()).unwrap_or("");
                            let pov = arguments
                                .get("declared_pov")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Protagonist");
                            json!(engine.audit_script_voices(text, pov))
                        }
                        "writercraft_fleet_harmonize" => match fleet_book::books_dir() {
                            Some(dir) => json!(engine.harmonize_fleet_corpus(&dir)),
                            None => json!({ "error": "no books found; set WRITERCRAFT_BOOKS" }),
                        },
                        _ => json!({ "error": format!("Unknown tool: {}", tool_name) }),
                    };

                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{
                                "type": "text",
                                "text": serde_json::to_string_pretty(&call_result).unwrap_or_default()
                            }],
                            "isError": call_result.get("error").is_some()
                        }
                    })
                }
                _ => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32601, "message": "Method not found" }
                }),
            };

            use std::io::Write;
            let resp_str = serde_json::to_string(&response).unwrap_or_default();
            let _ = writeln!(stdout, "{}", resp_str);
            let _ = stdout.flush();
        }
    }

    Ok(())
}

#[cfg(test)]
mod bug098_negotiate_tests {
    use super::*;

    #[test]
    fn initialize_echoes_a_supported_client_version() {
        let p = |v: &str| serde_json::json!({ "protocolVersion": v });
        assert_eq!(negotiate_protocol(Some(&p("2024-11-05"))), "2024-11-05");
        assert_eq!(negotiate_protocol(Some(&p("2025-06-18"))), "2025-06-18");
        assert_eq!(negotiate_protocol(Some(&p("1999-01-01"))), PROTOCOL_VERSION);
        assert_eq!(negotiate_protocol(None), PROTOCOL_VERSION);
    }
}
