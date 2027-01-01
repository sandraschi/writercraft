# WriterCraft Help

WriterCraft is a desk for long texts. You write chapters as plain Markdown files, plan scenes on a
corkboard, and go through the finished text sentence by sentence with the revision pass. Around
the desk there is a screenplay editor, a list of sources, a view over all your books, a read-only
window on your Calibre libraries, and five essays on craft.

## Get Started

### First steps

1. **Open the sample.** On the welcome screen choose "Open the sample". This is demo data: a short
   chapter with faults put in on purpose. It is copied to WriterCraft's own data folder, so nothing
   you do there touches your work.
2. **Click a finding** in the list on the right. The words are selected in the text and a note says
   what to ask yourself. Change the sentence and the mark disappears.
3. **Make your own project**: File > New project (Ctrl+N). A project is a folder with a `chapters`
   folder inside, and each chapter is a `.md` file that any other program can open.
4. **Write, and save with Ctrl+S.** The version before each save is kept; look under Write >
   Earlier versions.
5. **Plan** on the corkboard (Ctrl+2). Add a card for each scene, or start from a beat sheet and
   change it.

You need no account, model or internet connection for any of this.

## Functions

Each entry gives the place in the window, then the command line and the MCP tool where there is one.

- **Writing desk**: chapters, word target, find and replace, versions, only-the-text mode.
  Window > Writing desk. CLI `new`, `project`; MCP `writercraft_project` (read only).
- **Revision pass**: sixteen kinds of question about your sentences, from stock phrases to
  endings that explain themselves. Write > Revise. CLI `revise`; MCP `writercraft_revise`.
- **Advice on marked passages**: in the tab "Revise", ask the model you chose about one mark or about
  all of them. It says what the marked words do in that place and leaves them, cuts them or suggests
  an edit; you accept or refuse each one. Edits that bring in names or numbers, grow, or leave the
  marks as they were are not shown. For short sentences in a row it has to suggest a joined version.
  Advice is not saved with the project. In the window only.
- **Compare with the classics**: a chapter of 300 words or more beside fourteen famous short stories,
  one of them, or a text file of your own: sentence openings, unevenness, names, comparisons, smells,
  silence, speech. Also questions no program can answer, and famous first and last lines.
  Write > Compare with the classics. CLI `compare`, `classics`; MCP `writercraft_compare`.
- **Word frequency**: most used words; click one to go to it. Write > Word frequency. CLI `freq`;
  MCP `writercraft_word_frequency`.
- **Write a chapter, with help**: opens by itself in an empty chapter. Say what happens and in what
  mood, or ask the model you chose for three ideas or a rough draft. It reads the text before and your
  scene cards. Runs of short sentences in a draft are sent back to the model to be joined before you see
  it; your own text is never changed that way. Write > Write a chapter, with help. CLI `draft-next` and MCP
  `writercraft_companion_draft` build the prompt only.
- **Export**: the whole manuscript as a web page, Markdown or Typst. File > Export manuscript.
  CLI `export`.
- **Corkboard**: scene cards, the curve of fortune, beat sheets, tropes. Window > Corkboard.
  CLI `scenes`, `arc`, `beats`, `tropes`; MCP `writercraft_scenes`, `writercraft_arc`,
  `writercraft_generate_beats`, `writercraft_tropes`.
- **Who knows what**: finds characters who act on something they have not learned yet. Corkboard >
  Who knows what. CLI `epistemic`; MCP `writercraft_epistemic_validate`.
- **Screenplay**: Fountain scripts, length, how alike the characters sound, slips of point of view.
  Window > Screenplay. CLI `screenplay`, `idiolect`; MCP `writercraft_parse_fountain`,
  `writercraft_idiolect_audit`.
- **Sources**: a BibTeX file, and every open `[construction: ...]` note in the book. Window >
  Sources. CLI `bibtex`, `audit`; MCP `writercraft_bibtex_parse`, `writercraft_claim_audit`.
- **Books**: length, readability and open claims of every book folder that has a `book.toml`.
  Window > Books. CLI `book`, `deep`, `continue`, `fleet-harmonize`; MCP
  `writercraft_fleet_book_inspect`, `writercraft_chapter_deep_analysis`,
  `writercraft_continuation_synthesize`, `writercraft_fleet_harmonize`.
- **Calibre**: search your libraries, make a source or a scene card from a book. Window > Calibre.
  CLI `calibre-libs`, `calibre-search`; MCP `writercraft_calibre_libraries`,
  `writercraft_calibre_search`.
- **Outbox**: drafts of a blog post and a Hacker News text, written to a folder. Write > Stage a
  blog post in the outbox. CLI `syndicate`; MCP `writercraft_companion_syndicate`.
- **Essays**: Window > Essays. CLI `essays`, `essay canon`; MCP `writercraft_list_craft_essays`,
  `writercraft_read_craft_essay`.

## Usage (GUI, CLI & MCP)

### In the window

Suppose chapter three feels slow. Open it, and look at the strip of bars under the text. Each bar
is a sentence. A row of equal bars is what you were hearing. Press F8 to go from finding to finding,
and use the boxes on the right to hide the kinds you do not want to be asked about. F11 hides
everything but the text. Ctrl+K opens the command palette, which finds any command by name.

### On the command line

```powershell
writercraft-cli new "The Lighthouse Ledger" --author "A. Writer"
writercraft-cli revise the-lighthouse-ledger/chapters/01-chapter-one.md
writercraft-cli compare the-lighthouse-ledger/chapters/01-chapter-one.md --with joyce-araby
writercraft-cli export the-lighthouse-ledger ledger.html
```

`revise` prints line, kind, words and note for each finding. Add `--json` to feed it to another
program. `writercraft-cli --help` lists every command.

### For agents (MCP)

`writercraft-mcp --stdio` speaks JSON-RPC over standard input and output; it opens no network port. After
the usual `initialize`, a call looks like this:

```json
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"writercraft_revise","arguments":{"text":"She delved into the rich tapestry of the town."}}}
```

The answer lists each finding with line, byte offsets and a note. No tool changes your manuscript.
The only one that writes a file is `writercraft_companion_syndicate`, into the folder you name.

## Tips & Tricks

- "Compare" shows where a chapter differs from a hundred years of short stories. It cannot tell who or
  what wrote a text, and it should never be used to accuse anyone.
- Ask a model about one marked passage, not the whole chapter, and stop after one pass. In the
  SlopBench study (`arXiv:2612.40127`), frontier model judges chose sixteen-round whole-essay
  revisions 69 to 100% of the time while blinded human readers chose them 8.0% of the time.
- Finish a chapter before you revise it. Turn the marks off with Ctrl+M while you write.
- "Echoes" and "Passive voice" are off at the start because they find a great deal. Tick them for
  one last look at a finished chapter.
- Write `[construction: check the year]` where a fact is missing and keep going. The Sources view
  collects these notes.
- In a novel told through one person, name that person in the Screenplay view, and lines that report
  somebody else's thoughts are listed.
- Click a word in the frequency list several times to go through its places in the text.
- Edit a chapter in another program if you like. If both have changed, WriterCraft asks before it
  overwrites anything.
- Set `WRITERCRAFT_BOOKS` to the folder that holds your book folders if the Books view does not
  find them.

## Common Pitfalls & Safety

- **A finding is a question.** The pass follows rules and word lists written for English. It cannot
  tell a deliberate list of three from a careless one, and says nothing about whether a page is
  good. In other languages only the counts are of use.
- **A cloud model receives what you send it.** The prompt for a chapter contains your notes, your
  scene cards and the end of the text before; advice on a mark sends the paragraphs around it. With a
  local model such as Ollama it stays on your
  machine.
  Research and text recognition go to DeepSeek and need your own key.
- **Model answers never enter the text by themselves.** They appear in a box, and you choose to
  append them or not. Check every fact in them.
- **A model is a poor judge of its own polish.** WriterCraft never asks a model to score a chapter
  or rewrite it in rounds. Read every suggested edit beside your own words and stop after one pass.
- **Replace all changes the whole chapter.** Ctrl+Z takes it back, and so does an earlier version.
- **Closing after a crash is safe.** Unsaved text is set aside every few moments while you type and
  offered to you the next time.
- **Nothing is ever sent or posted** from the outbox. Calibre libraries are opened read only.
- **An export has the chapters as last saved.** Save first.

## Planned Extensions

These do not exist yet. The list matches `docs/TIERED_PLAN.md`, and `docs/gaps.md` says more.

- PDF and EPUB files directly from the export, and a layout for submissions in Shunn's format.
  Today: export to Typst or HTML and convert with Typst or Calibre.
- An interface in languages other than English.
- Splitting a chapter in two and joining two chapters.
- Writing sprints with a timer, and a record of words per day.
- Rules for revision in German.

## Other Crafts

- **BookCraft** edits Calibre libraries. WriterCraft only reads them.
- **WordCraft** is the place for a formatted document with a letterhead or tables.
- **PdfCraft** works on finished PDF files.
- **ScholarCraft** is the name of the scholarly side of this program. It is no separate app.
