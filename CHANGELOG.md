# Changelog

## Unreleased

### New

- The revision pass marks staccato: three or more sentences of at most five words in a row, outside
  dialogue. That makes twelve kinds of finding.

### Changed

- "Not X, but Y" is also found when the verb comes back ("didn't carry freight; it carried ghosts"),
  after "didn't just" without a "but", and after a long denial that a noun answers ("They weren't
  the ... These were the ...").

## 0.5.0 - 2026-12-26

### New

- A writing desk. Projects are folders of Markdown chapters, with word target, find and replace, word
  frequency, a strip showing sentence lengths, and a mode that hides everything but the text.
- A revision pass with eleven kinds of finding. Each is marked in the text and listed with a note; a
  click or F8 goes to it. Also as `writercraft-cli revise` and the MCP tool `writercraft_revise`.
- The version before every save is kept. Unsaved text comes back after a crash. A chapter changed by
  another program is not overwritten without asking.
- Export of a project to HTML, Markdown or Typst.
- An editable corkboard with a curve of fortune. Beat sheets can be taken back.
- Screenplays and BibTeX files can be edited and saved.
- Welcome screen, command palette, full Help menu, preferences, light and dark themes, zoom with
  Ctrl and the mouse wheel.
- `writercraft --smoke`, `craft-gates.toml` and a `justfile`.
- MCP tools `writercraft_revise` and `writercraft_project`.
- The prompt for a draft tells a story from a factual text. In a story the model no longer leaves gaps.

### Changed

- The five essays are rewritten, with sources. They are in `docs/essays/`.
- Beat sheets say what each scene has to do. They used to contain ready-made plots.
- The trope list says what each device promises the reader and where it goes wrong.
- Reading times are counted from the text.
- The books are found by their `book.toml`. The fixed list had missed `on-hyperhands`.
- The view on autonomy levels uses L0 to L4, as the books do.

### Fixed

- Scores with nothing behind them are gone. In their place are counts that can be checked.
- `companion_draft` returned the same invented prose for every book. It now plans from your notes, says
  what they leave open, and gives you a prompt.
- Errors of fact in the essays, among them the source of a line by William Gibson, the side on which
  Banks's Horza fights, the figures for the Dzungars, and what has to be declared to Amazon.

### Removed

- The sign-in dialog, the language selector, and Save and Undo entries. None of them did anything.
- A sample chapter that was presented as model output, and a personal library path in the code.

## 0.4.0 - not released

Word frequency in the window, CLI and MCP server (2026-12-09).

## 0.3.1 - 2026-11-10

The first published version with the books, Calibre, corkboard and essay views.

## 0.1.0 - 2026-11-06

Alpha.
