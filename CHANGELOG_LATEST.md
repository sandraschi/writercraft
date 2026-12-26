# WriterCraft 0.5.0

WriterCraft now has a desk to write at. Versions up to 0.3.1 could only look at texts.

**New**

- Projects of plain Markdown chapters, with a word target, find and replace, and a mode that shows only
  the text. The version before every save is kept, and unsaved text comes back after a crash.
- A revision pass that underlines eleven kinds of habit, such as stock phrases, "not X, but Y" and long
  runs of equal sentences. Click a finding to go to it.
- An editable corkboard with beat sheets, and export to HTML, Markdown or Typst.
- Drafting with a local model (Ollama) or an online one. Nothing it writes enters your text until you
  say so.
- Welcome screen, command palette, full Help, light and dark themes.
- Five new essays on craft, with sources.

**Changed**

- Invented scores are gone. The numbers you see are counts or named formulas.
- `companion_draft` no longer returns a ready-made passage. It plans from your notes and builds a prompt.

**Downloads**

- `writercraft-0.5.0-setup.exe` installs the program, `writercraft-cli` and `writercraft-mcp` for your user. No administrator
  rights needed. Your texts and settings stay when you uninstall.
- `writercraft.exe` runs without installing.
- `writercraft-v0.5.0.mcpb` is the extension for Claude Desktop.

The files are not signed, so Windows may show a SmartScreen warning at the first start.

**Not there yet:** PDF and EPUB export, an interface in other languages. The revision rules are for
English.
