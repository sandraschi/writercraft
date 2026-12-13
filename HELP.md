# WriterCraft Help

WriterCraft is a writing studio: a book workspace with readability and style audits, a Calibre
library connector, a corkboard for fiction with an arc and tension view, a Fountain screenplay
studio, a scholar workspace for BibTeX and Typst, and a reader for craft essays. Everything
stays on your machine; drafts for publishing are only written to disk.

## Get Started

### First steps

1. **Start the studio** with `start.bat` (or `cargo run -p writercraft-app`).
2. **Open a book** in the Books studio and pick a chapter: word count, grade level, open
   `[construction]` flags.
3. **Run the style audit** on the chapter to find typical AI-writing tells and rhetorical tics.
4. **Search your Calibre library** and add a book to the corkboard or the bibliography.
5. **Plan a story** on the corkboard and read its tension curve.

## Functions

- **Books studio**: chapters, readability, deep chapter analysis, word frequency panel.
- **Style and claim audits**: AI-writing tells, triads, contrast frames, `[construction]` claims.
- **Companion**: next-chapter drafts and essays staged in `outbox/`, never sent.
- **Calibre connector** (read-only): library discovery and search.
- **Corkboard**: scene cards, arc and tension waveform, who-knows-what matrix, beat sheets,
  tropes.
- **Screenplay studio**: Fountain parsing, run-time estimate, idiolect profiler, POV head-hopping
  check.
- **Scholar studio**: BibTeX index, claim ledger, Typst export.
- **Craft essays** reader.

## Usage (GUI, CLI & MCP)

### In the window

Six workspaces: Books, Calibre, Corkboard, Screenplay, Scholar and Craft essays. Ctrl+Shift+F
toggles the word frequency panel.

### CLI

```powershell
writercraft-cli calibre-libs
writercraft-cli lint chapter.md
writercraft-cli audit chapter.md
writercraft-cli freq chapter.md
writercraft-cli essay canon
```

`writercraft-cli --help` lists every command and its arguments.

### MCP

`writercraft-mcp` serves tools such as `writercraft_style_lint`, `writercraft_claim_audit`,
`writercraft_word_frequency`, `writercraft_calibre_search`, `writercraft_parse_fountain`,
`writercraft_generate_beats` and `writercraft_companion_draft`.

## Tips & Tricks

- Run the style audit before you publish anything an AI helped with.
- Mark unchecked claims with `[construction: ...]`; the claim audit lists them by line.
- Use the who-knows-what matrix to catch plot holes about secrets.
- Run the head-hopping check on third-person limited chapters.
- Export to Typst when a chapter needs academic layout.

## Common Pitfalls & Safety

- **Drafts are staged, not published.** Essays and notes go to `outbox/` and are never posted;
  review before you use them.
- **Companion drafts come from a model**; read and rewrite them, the audit helps.
- **Calibre is read-only** here; edit metadata in Calibre or BookCraft.
- **The audits are word lists and rules**, not judgement of quality.
- **A cloud model** receives the text you send it; a local model keeps it on your machine.

## Planned Extensions

From `docs/PRD.md` and `docs/TIERED_PLAN.md` (as of 2026-12-13):

- Export to PDF, EPUB and Shunn-format submission manuscripts (in the PRD).
- The full eight-menu bar, the five-dialog Help suite, a glyph check, `--smoke` parity and an
  installer.

## Other Crafts

- **Calibre** libraries are read directly; **BookCraft** is the craft that edits them.
- **ScholarCraft** is the scholar side inside this repo, not a separate app.
- The craft-fleet books (on-metacraft and others) are read from their sibling folders.
