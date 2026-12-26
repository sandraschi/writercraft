# Gaps

What WriterCraft does not do, or does and has not been checked. Last gone through on 2026-12-26.

## Missing

| Gap | What happens today |
|---|---|
| PDF, EPUB and Shunn layout | Export writes HTML, Markdown and Typst. Convert those with Typst or Calibre |
| Interface in other languages | English only. `just gates` therefore fails its `i18n` and `commands` checks: there is no `i18n/en.tsv` and no command catalogue. The other checks pass. `writercraft-core/src/i18n.rs` holds an older table of labels in several languages; the window does not use it, and it names functions that no longer exist |
| Revision rules for other languages | Word lists and readability formulas are for English. Counts and rhythm work anywhere |
| Editor for "Who knows what" | The window reads a JSON story file and can save the sample as a pattern |
| Splitting and joining chapters | Cut and paste, or a file manager |
| Writing sprints, words per day | Only the words added since opening are shown |
| Scene cards tied to chapters | Cards and chapters live in the same project but do not know each other |
| One command type for window, CLI and MCP | All three call the same engine methods. The PRD asks for `Command::dispatch` |
| Making a project or exporting over MCP | CLI only. The MCP server never writes to a manuscript, on purpose |

## Not checked

- **Online models, research and text recognition** were tested with a made-up answer only. Drafting with
  a local model is tested: `cargo test -p writercraft-app live_model -- --ignored` drives the window
  against the model you have set up (Ollama, gemma4:12b, 2026-12-26).
- **Installer.** Tried by hand for each release on one Windows 11 computer. Results are in `BUILD_LOG.md`.
- **Screen readers.** Every text field has a name and the tests fail if one is missing. Nobody has
  used the program with a screen reader.
- **Very long chapters.** The marks are worked out for the whole chapter after a change. No timing has
  been taken above a few thousand words.
- **Glyphs.** Text in the interface uses the fonts shipped with egui and Georgia or another book face
  from Windows. There is no test that every character can be drawn.
- **Essays.** Lines marked `[construction: ...]` in `docs/essays/` still need a source.

## Known limits of the revision pass

- "Passive voice" goes by a form of "to be" and a participle, so it also finds "is tired".
- "Lists of three" sometimes takes a sentence with two commas for a list.
- "Echoes" is noisy in factual writing, where a term has to be repeated. It is off at the start.
