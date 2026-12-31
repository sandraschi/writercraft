# WriterCraft & ScholarCraft

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![MCP stdio](https://img.shields.io/badge/MCP-stdio-purple)
![ArtCraft harness](https://img.shields.io/badge/ArtCraft-harness-green)

**WriterCraft** is a Windows desk for long texts. Chapters are plain Markdown files in a folder. A
revision pass goes through them and marks places worth a second look: stock phrases, lists of three,
adverbs on dialogue, a run of sentences all the same length. Around it are a corkboard for scenes, a
Fountain screenplay editor, sources and open claims, a read-only view of your Calibre libraries and
five essays on craft. ScholarCraft is the scholarly side of the same program.

Writing, planning and revising work without an account or a network. Drafting with a model is
optional: with a local one your text stays on the machine, with a cloud one it is sent there.

## Install

Tell Claude, Cursor, Antigravity, or OpenCode: **Install writercraft from github sandraschi.**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app and the CLI (Start Menu shortcut, CLI on the user PATH). `-RegisterClients` also registers the MCP exe with the IDEs that are installed. `-Clients cursor,claude-desktop` limits that list. `-Mcpb` installs the Claude Desktop extension bundle.

This page describes version 0.5.0. Finished downloads are on the
[releases page](https://github.com/sandraschi/writercraft/releases).

---

## What works today

| Feature | State | Notes |
|---|---|---|
| Projects: chapters, order, word target | Implemented | Window and CLI; MCP reads only |
| Earlier versions, crash recovery, conflict check | Implemented | Window |
| Revision pass, sixteen kinds of finding | Implemented | Rules for English |
| Comparison with fourteen classic stories, or with a text of your own | Implemented | Window, CLI and MCP; [where the rules come from](docs/PROSE_RULES.md) |
| Find and replace, word frequency, rhythm strip | Implemented | Window; frequency also CLI and MCP |
| Export to HTML, Markdown, Typst | Implemented | Window and CLI |
| Export to PDF, EPUB, Shunn layout | Planned | Convert the Typst or HTML file for now |
| Corkboard, curve of fortune, beat sheets, tropes | Implemented | |
| Who knows what when | Partial | Reads a story file (JSON) in the window, CLI and MCP; there is no editor for it |
| Fountain screenplays, voices, point of view | Implemented | |
| BibTeX and open claims | Implemented | Common entry types |
| Books with a `book.toml` | Implemented | Readability formulas are for English |
| Calibre search | Implemented | Read only |
| Drafting with a model | Implemented | Tested with Ollama and gemma4:12b |
| Advice on marked passages, edits to accept or refuse | Implemented | Window; tested with Ollama and gemma4:12b |
| Web research and text recognition | Partial | Need your own DeepSeek key; not tested against the live service |
| Interface in other languages | Planned | English only |

[docs/gaps.md](docs/gaps.md) lists what is missing and what has not been checked.

## The 6 Sovereign Workspaces

There are seven views now, since the writing desk was added. The heading keeps its old name so that
links to it still work.

### Writing desk

Chapters on the left, the page in the middle, findings on the right. Click a finding to select the
words. Every save keeps the version before it. Unsaved text survives a crash. If another program
changed the file in the meantime you are asked which text to keep.

### 1. 📚 Fleet Books Studio (Interactive Master-Detail)

Every folder with a `book.toml` next to the others is listed, for example
[`on-ai-takeover`](../on-ai-takeover), [`on-hyperwar`](../on-hyperwar), [`on-hyperart`](../on-hyperart),
[`on-metacraft`](../on-metacraft), [`on-hypermind`](../on-hypermind) and `on-hyperhands`. For each
chapter: words, reading ease, sentence rhythm, open claims, and how it ends. `continue` lists what the
next chapter has to pick up and gives you a prompt. A look across all books counts mentions of the
autonomy levels L0 to L4 and finds terms spelled in two ways.

A chapter can be turned into drafts for a blog post and a Hacker News text. They are written to
`outbox/` and **never sent**.

### 2. 🗃️ Calibre Library Connector (Prominent)

Finds the libraries Calibre knows about, from its own settings files. Search by title, author, series
or tag. The database is opened with `SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NO_MUTEX`, so Calibre can stay
open. A book can become a BibTeX entry or a scene card.

### 3. 📌 Fiction & Corkboard Studio

A card holds who, what they want, what stands in the way, how it ends, and whether fortune rose or
fell. The curve above the cards shows the last of these over the whole story. Beat sheets for romance,
thriller, action and science fiction say what each scene has to do and leave the events to you. The
trope list says what each device promises the reader. **Who knows what** tracks facts and secrets and
finds people who act on something they have not learned yet, with flashbacks in the right order.

### 4. 🎬 Screenplay Studio (Fountain) & Idiolect Profiler

Scenes, speaking parts and a page estimate from a `.fountain` file. For each character: words per turn,
share of different words, contractions, sentence length. Two people with the same numbers may sound
alike. Name the character the story is told through, and lines that report another's thoughts are
listed.

### 5. 🎓 Scholar & BibTeX Studio

BibTeX entries as cards and as text. Every `[construction: what to check]` in the book with its line.
Chapters export to Typst.

### 6. 📖 Craft Delectations & Trope Library (Generous Prose Reader)

- `dialectic`: *Writing with a machine in the room*. Why a model writes the likely sentence, and
  twenty things to look for.
- `canon`: *Why some books last*. Dostoevsky, Dickens and the Brontë sisters at work.
- `frontier`: *Writing minds larger than ours*. Gibson, Stephenson, Egan, Banks, and the novel of
  self-improvement.
- `tropes`: *A field guide to clichés*, with the Frankenstein Smorgasbord.
- `publishing`: *Ways to publish*, and some arithmetic on two hundred novels a year.

The texts are in [docs/essays](docs/essays). The November 2026 versions are still in `docs/`.

---

## Workspace Architecture

```
writercraft/
├── crates/
│   ├── writercraft-narrative/   # Scene cards, beat sheets, tropes
│   ├── writercraft-core/        # Projects, revision, text measures, books, Calibre, Fountain, BibTeX, essays
│   ├── writercraft-mcp/         # MCP server over stdio (no network port)
│   └── writercraft-app/         # The window (egui) and writercraft-cli
├── docs/
│   ├── essays/                  # The five essays shown in the program
│   ├── gaps.md                  # What is missing or unchecked
│   ├── DEVELOPMENT.md           # Building, testing, how the code is laid out
│   ├── PRD.md                   # Requirements
│   ├── TIERED_PLAN.md           # What is done and what is next
│   └── TOOLS.md                 # Commands and MCP tools
├── AGENTS.md                    # Rules for agents
├── HELP.md                      # The help shown in the window
├── HANDOVER_*.md                # Dated notes from one session to the next
└── Cargo.toml
```

---

## Verification & Usage

```powershell
cargo test --workspace
just gates
./target/release/writercraft.exe --smoke | Out-String

# A project
./target/release/writercraft-cli.exe new "The Lighthouse Ledger" --author "A. Writer"
./target/release/writercraft-cli.exe project the-lighthouse-ledger
./target/release/writercraft-cli.exe revise the-lighthouse-ledger/chapters/01-chapter-one.md
./target/release/writercraft-cli.exe compare the-lighthouse-ledger/chapters/01-chapter-one.md
./target/release/writercraft-cli.exe classics openings
./target/release/writercraft-cli.exe export the-lighthouse-ledger ledger.html

# Calibre
./target/release/writercraft-cli.exe calibre-libs
./target/release/writercraft-cli.exe calibre-search "cyber" --limit 5

# Books with a book.toml
./target/release/writercraft-cli.exe book on-metacraft
./target/release/writercraft-cli.exe deep on-metacraft 01-the-breach.md
./target/release/writercraft-cli.exe continue on-metacraft 01-the-breach.md
./target/release/writercraft-cli.exe draft-next on-metacraft 01-the-breach.md --hint "the night shift at the substation"
./target/release/writercraft-cli.exe fleet-harmonize

# Stories, scripts, sources
./target/release/writercraft-cli.exe beats --genre romance --title "Tethered Hearts" --protagonist "Lady Genevieve"
./target/release/writercraft-cli.exe screenplay path/to/script.fountain
./target/release/writercraft-cli.exe idiolect path/to/script.fountain --pov "Elena"
./target/release/writercraft-cli.exe epistemic
./target/release/writercraft-cli.exe bibtex path/to/references.bib
```

| Variable | Meaning |
|---|---|
| `WRITERCRAFT_BOOKS` | The folder that holds the book folders. Default: the nearest folder above with a book in it |
| `WRITERCRAFT_DATA` | Settings, versions and recovery files. Default: `%LOCALAPPDATA%\writercraft` |

---

## FastMCP Server Tools (Port 14121 & stdio)

`writercraft-mcp --stdio` has 26 tools and speaks JSON-RPC over stdio. It opens no port; 14121 is only reserved
for it in the fleet registry. It is written in Rust and does not use FastMCP. The full list with
parameters is in [docs/TOOLS.md](docs/TOOLS.md). The ones used most:

| Tool Name | Purpose |
|---|---|
| `writercraft_revise` | Every finding of the revision pass with its place and a note |
| `writercraft_compare` | A text beside the classic stories: nine counts with their usual range |
| `writercraft_project` | Chapters, order and word counts of a project |
| `writercraft_claim_audit` | Open `[construction: ...]` notes |
| `writercraft_word_frequency` | Most used words |
| `writercraft_epistemic_validate` | Who acts on what they do not know |
| `writercraft_calibre_search` | Search a Calibre library |

No tool changes a manuscript. `writercraft_companion_draft` builds a prompt from your notes and calls no
model.

## Licence

MIT or Apache-2.0, at your choice.
