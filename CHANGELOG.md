# Changelog

## Unreleased

### New

- Advice on marked passages, in the tab "Revise": a model says what the marked words do in that place
  and leaves them, cuts them or suggests an edit, which you accept or refuse. The program checks each
  edit first and does not show one that brings in names or numbers, grows, adds a mark, or leaves the
  marks as they were. An accepted edit can be undone.
- Short sentences in a row get a stricter treatment. The mark also finds runs with one sentence of up to
  eight words, and three short sentences that open with the same word. A model may not answer such a
  mark with "keep" or "cut": it has to join the sentences. A rough draft is checked before you see it,
  and the model joins its own runs; the draft says how many, and quotes what is left.
- Documented SlopBench (`arXiv:2612.40127`) in `docs/PROSE_RULES.md`, the essay *Writing with a machine
  in the room*, `HELP.md`, and a quiet note in the Revise advice pane explaining why advice runs on one
  passage once rather than in whole-chapter loops.

## 0.6.0 - 2026-12-31

- New: tab Write helps with an empty or unfinished chapter: three ideas to choose from or a rough draft, from a language model you choose. Notes are kept with each chapter.
- New: tab Compare sets your story beside fourteen classic stories.
- New kinds of finding: short choppy sentences in a row, heaped comparisons, stock gestures for feelings, blended feelings, and endings that explain themselves.
- Fixed: the PDF export keeps letters, signs and long lines.
- Fixed: asks before an unsaved story is lost.
- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.
- Fixed: Copy and paste work with other programs, web links open in the browser, and languages such as Japanese and Chinese show up properly.
- Fixed: Every drop-down list has a name for screen readers.

### New

- The revision pass marks staccato: three or more sentences of at most five words in a row, outside
  dialogue. That made twelve kinds of finding.
- Help with an empty chapter. The tab "Write" (it was "Next chapter") opens by itself there and works
  on this chapter. It takes what happens and the mood, with suggestions for both, and a model offers
  three ideas to choose from or a rough draft. The model reads the end of the text before and the
  scene cards. A chapter with text can be gone on with.
- Drafts of tense scenes are less choppy: the prompt asks for a long, a few middling and one short
  sentence in each paragraph.
- Notes in the tab "Write" are kept with each chapter, in `writercraft.json`. Notes for the chapter
  after the last one move to it when it is added.
- Four more kinds of finding, for stories: heaped comparisons, feelings shown by stock body parts,
  blended feelings ("a mix of gratitude and nostalgia"), and endings that explain themselves.
- The tab "Compare" puts a chapter beside fourteen classic short stories (Poe, Chekhov, M. R. James,
  Lovecraft and others), one of them, or a text file of yours. It has famous first and last lines, the
  stories to read, and questions only the writer can answer. CLI `compare` and `classics`; MCP
  `writercraft_compare`. `docs/PROSE_RULES.md` has the seven papers and the trial behind the rules.

### Changed

- Rules for drafts: one comparison and one smell at most, plain names for feelings, an ending without a
  lesson. An answer without any text is asked for again instead of being shown as a blank draft.
- "Not X, but Y" is also found when the verb comes back ("didn't carry freight; it carried ghosts"),
  after "didn't just" without a "but", and after a long denial that a noun answers ("They weren't
  the ... These were the ...").
- A PDF is refused, with the letters named, when the text has letters its font lacks (Greek, Cyrillic,
  Chinese, emoji). They used to become question marks.

### Fixed

- "Who knows what": quitting, opening another story, "New empty story" and "Load sample" ask before
  unsaved changes are lost. Ctrl+S saves the story when it is on screen, also without a project.
- A comma can be typed in the "Present" field of a scene, and a new fact no longer overwrites one with
  the same id.
- PDF: Central European letters, the euro sign, dashes and curly quotes are kept. Long links, titles
  and code lines wrap; they used to leave the page or be cut. `_italic_` loses its marks, and a lone
  `*` as in "5 * 3" stays.
- Ctrl+S works for screenplays and sources when no project is open.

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
