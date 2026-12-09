# HANDOVER 2026-12-09 18:13 - opencode - word frequency

**Status:** v0.3.1 + word frequency (core, CLI, MCP, UI panel). Committed `3cd771f` on `master`.

## What was done

1. `crates/writercraft-core/src/wordfreq.rs` - tokenizer and frequency table ported from the
   `wordstat` reference implementation (Python, `temp/fh_trial/t1_opencode`).
   A word is unicode letters plus combining marks, optionally joined by `'` or `U+2019`;
   digits, underscores and punctuation split tokens; ties break alphabetically by code point.
   `STOPWORDS_EN` ships 130 common function words. 13 unit tests.
2. `WriterEngine::word_frequency(text, top, ignore_case, filter_stopwords, extra_stopwords)`.
3. `writercraft-cli freq FILE... [--top N] [--ignore-case] [--stopwords FILE] [--keep-stopwords] [--json]`
   - function words are hidden by default (unlike the Python reference, where they are opt-in).
4. MCP tool `writercraft_word_frequency` (`text`, `top`, `ignore_case`, `filter_stopwords`),
   verified over real stdio JSON-RPC, not just compiled.
5. UI: right-hand `Word Frequency` panel. Toggle from View menu, Ctrl+Shift+F, or the command
   palette. Controls: top-N slider, ignore case, hide function words, word filter. Rows show a
   proportion bar, count and share of counted tokens. The report is cached at 200 rows in
   `refresh_wordfreq()` and refreshed on chapter load or when a filter toggles, so the panel
   does not re-tokenize per frame.

## Build gate fix (not optional)

`writercraft-core/Cargo.toml` declared `databasecraft-store` and `databasecraft-core` but no
`.rs` file uses either. `databasecraft-store` pulls rusqlite 0.43 -> libsqlite3-sys 0.40 while
core uses rusqlite 0.40 -> libsqlite3-sys 0.38. Two packages linking `sqlite3` cannot coexist,
so `cargo build/test` failed at resolution for the whole workspace, before any of this work.
Removed the two crate deps and the two `[workspace.dependencies]` entries. Cargo.lock shrank
accordingly. No code change.

## Verification actually run

```
cargo test --workspace          13 + 16 tests pass
cargo clippy (core/app/mcp)     no warnings in the new code
writercraft --smoke             ok, 18 capabilities, 5 books, 13 Calibre libraries
writercraft-cli freq <chapter>  text, --keep-stopwords, --json all exercised
MCP tools/call probe            tools/list includes the tool; two calls return correct JSON
```

## Left alone deliberately

- `cargo fmt --all --check` still fails on pre-existing drift in untouched regions of
  `cli.rs` and `main.rs` (a full-file reformat would produce an unreviewable diff). The new
  code is rustfmt-clean.
- `HANDOVER.md` (legacy, says 17 capabilities) was not edited; this file supersedes it.
- `writercraft-mcp` still has no `tools/list` pagination or Prefab UI; out of scope here.

## Next

- Wire the panel to the screenplay workspace too (currently it reads the Fleet Books chapter).
- Optional: expose `--stopwords` in the MCP tool as a word list rather than a file path.
- `bk freq` in bookkit uses the same tokenizer without a built-in stopword list; if the two
  drift, the unit tests in both repos are the enforcement point.
