# WriterCraft - Tools Reference (CLI & MCP)

The command line and the MCP server share one engine. Making a project and exporting are CLI only.
1. `writercraft-cli <subcommand>` for humans and shell scripts.
2. `writercraft-mcp` for agents, JSON-RPC over stdio. It opens no port.

---

## 1. CLI Commands Reference

### Calibre Operations
```powershell
# List all auto-discovered local Calibre libraries
writercraft-cli calibre-libs

# Search books across Calibre library (zero database locks)
writercraft-cli calibre-search "cybernetics" --limit 5
```

### Fleet Book Corpus & Chapter Auditing
```powershell
# Inspect high-level metrics for on-metacraft (or all books)
writercraft-cli book on-metacraft

# Deep multi-dimensional chapter analysis (reading ease, claims, AI tells, tension)
writercraft-cli deep on-metacraft 01-the-breach.md

# Lint manuscript against Claude-ese tells, triads, and contrast frames
writercraft-cli lint on-metacraft/chapters/01-the-breach.md

# Synthesize 3-beat dialectic continuation scaffold
writercraft-cli continue on-metacraft 01-the-breach.md

# Most frequent words in a chapter (function words hidden by default)
writercraft-cli freq on-metacraft/chapters/01-the-breach.md --top 20

# Count every token, or fold case, or emit JSON
writercraft-cli freq on-metacraft/chapters/01-the-breach.md --keep-stopwords
writercraft-cli freq on-metacraft/chapters/01-the-breach.md --ignore-case --json
```

### AI Writing Companion & Staged Syndication
```powershell
# Plan the next chapter from your notes and print a prompt (calls no model)
writercraft-cli draft-next on-metacraft 01-the-breach.md --hint "focus on high voltage and silicon test coupons" --tone "Coldly Empirical"

# Generate companion Blogpost and Hacker News notes staged locally in ./outbox (never sent unasked)
writercraft-cli syndicate on-metacraft/chapters/01-the-breach.md --out-dir outbox
```

### Narrative, Screenplay & Scholar
```powershell
# List active scene cards
writercraft-cli scenes

# Calculate emotional valence arc and climax scene
writercraft-cli arc

# Generate high-velocity genre beat sheet (romance, thriller, action, scifi)
writercraft-cli beats --genre romance --title "Tethered Hearts" --protagonist "Lady Genevieve"

# Query curated TV Tropes catalog
writercraft-cli tropes

# Parse Fountain screenplay format (.fountain)
writercraft-cli screenplay script.fountain

# Parse BibTeX bibliography file
writercraft-cli bibtex references.bib

# Audit single markdown file for readability and claims
writercraft-cli audit chapter.md

# Generate satirical Frankenstein Smorgasbord beat sheet
writercraft-cli beats --genre frankenstein --title "Protocol Omega" --protagonist "Dr. Elena Vance"
```

### Craft Delectations & Essays
```powershell
# List all 5 in-app craft essays
writercraft-cli essays

# Read full text of an essay (dialectic, canon, frontier/scifi, tropes, publishing)
writercraft-cli essay scifi
writercraft-cli essay canon
```

---

## 2. FastMCP JSON-RPC Tools Reference

All tools are called over stdio (`writercraft-mcp`):

| Tool | Parameters | Description |
|---|---|---|
| `writercraft_scenes` | None | Returns active corkboard scene cards. |
| `writercraft_arc` | None | Returns total scenes, mean valence, peak tension scene ID, and tropes. |
| `writercraft_generate_beats` | `genre`, `title`, `protagonist` | Beat sheet of 4 to 7 scenes saying what each has to do. |
| `writercraft_tropes` | None | Queries TV Tropes and story mechanics index. |
| `writercraft_parse_fountain` | `text` | Parses Fountain screenplay text, returning scenes, character dialogue word share, and run-time estimates. |
| `writercraft_readability_audit` | `text` | Computes Flesch Reading Ease and Kincaid Grade Level. |
| `writercraft_word_frequency` | `text`, `top`, `ignore_case`, `filter_stopwords` | Most frequent words: unicode-aware tokens, apostrophes kept, ties broken alphabetically. |
| `writercraft_style_lint` | `text` | Scans for 35+ Claude-ese crutches, reflexive triads, and contrast frames. |
| `writercraft_claim_audit` | `filename`, `text` | Extracts all `[construction: ...]` tags with line numbers. |
| `writercraft_bibtex_parse` | `bib_content` | Parses BibTeX bibliography into structured citation keys. |
| `writercraft_fleet_book_inspect` | `slug_or_path` (optional) | Inspects one book with a book.toml, or all of them. |
| `writercraft_chapter_deep_analysis` | `book_slug`, `chapter_file` | Performs multi-dimensional deep analysis on chapter content. |
| `writercraft_continuation_synthesize`| `book_slug`, `chapter_file` | Synthesizes 3-beat dialectic continuation scaffold and zero-slop drafting prompt. |
| `writercraft_companion_draft` | `book_slug`, `preceding_title`, `ending_excerpt`, `hints`, `thesis`, `tone` | Plans the next chapter from your notes and builds a prompt. Calls no model, writes no prose. |
| `writercraft_companion_syndicate` | `title`, `text`, `out_dir` | Stages Substack blogpost and Hacker News notes locally in outbox/. |
| `writercraft_calibre_libraries` | None | Auto-discovers all local Calibre libraries registered in system config. |
| `writercraft_calibre_search` | `query`, `library_path` (opt), `limit` (opt) | Searches books in Calibre library without locking SQLite database. |
| `writercraft_list_craft_essays` | None | Lists all in-app literary essays and rhetorical treatises with metadata and reading times. |
| `writercraft_read_craft_essay` | `slug` | Reads the full text of a craft essay (dialectic, canon, frontier, tropes, publishing). |
| `writercraft_frankenstein_beats` | `title`, `protagonist` | Generates the satirical Frankenstein Smorgasbord beat sheet combining Romance, Sci-Fi, Action, and Prestige Gloom. |
| `writercraft_revise` | `text` | The revision pass: every finding with line, byte offsets and a note. |
| `writercraft_compare` | `text`, `with` (one story, optional) | The text beside the classic stories: nine counts, their range and advice. Needs 300 words. |
| `writercraft_project` | `project_dir` | Title, author, chapter order, word counts and target of a project. |
| `writercraft_epistemic_validate` | `graph` (optional) | Finds people who act on facts they have not learned. Without `graph`: the sample, as a pattern. |
| `writercraft_idiolect_audit` | see the tool schema | How the characters of a Fountain script speak, and slips of point of view. |
| `writercraft_fleet_harmonize` | None | Autonomy levels L0-L4, terms spelled two ways, open claims, across all books. |

## 3. Projects and revision (new in December 2026)

```powershell
writercraft-cli new "The Lighthouse Ledger" --author "A. Writer"
writercraft-cli project the-lighthouse-ledger
writercraft-cli revise the-lighthouse-ledger/chapters/01-chapter-one.md
writercraft-cli revise chapter.md --json
writercraft-cli compare chapter.md
writercraft-cli compare chapter.md --with older-chapter.md
writercraft-cli classics endings
writercraft-cli export the-lighthouse-ledger ledger.html   # or .md, .typ
```
