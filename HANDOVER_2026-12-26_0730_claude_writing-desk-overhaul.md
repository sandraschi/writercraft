---
created: 2026-12-26T07:30:00+01:00
agent: claude
model: claude-opus-5-6
status: ready-for-review
tags: [writercraft, rust, egui, prose, handover]
pinned_head: a9e3614
pinned_dirty: 2
supersedes: HANDOVER_2026-12-09_1813_opencode_word-frequency.md
---

## What's happening right now
The overhaul Sandra asked for (writing desk, revision pass, new essays, help, gates) is built and
committed locally. HELP.md and README.md are rewritten on disk and not committed: the commit-msg hook
blocks them and only Sandra can approve that.

## Last concrete action
`a9e3614`, the report in `docs/reports/2026-12-26-overhaul.md`. 93 tests pass, clippy clean, `--smoke`
passes, MCP lists 25 tools. `just gates`: text, assets, docs, layers pass; i18n and commands fail.

## Next step
Sandra's answer on HELP.md and README.md. With her go, commit them with
`Docs-Removal-Approved: <her words>`.

## Blockers
That approval, and her go to push. Nothing is pushed.

## Open items from earlier handovers
- `HANDOVER_2026-12-09_1813_opencode_word-frequency.md`: the word frequency panel lives on as the "Words"
  pane of the desk.
- New: translation (`i18n/en.tsv` and command ids), PDF/EPUB/Shunn export, an editor for "Who knows what".
  See `docs/gaps.md`.
- New: whether the five November essays in `docs/` stay. The program shows `docs/essays/`.
- New: boardcraft and databasecraft show `skin_settings_card` backdrop controls and never paint a backdrop.

## Context the next agent needs
- The app embeds HELP.md. The committed one describes the old window; the one on disk is right.
- `docs/TIERED_PLAN.md` ticks were set by the session that wrote the code. Someone else should check them.
- Set `WRITERCRAFT_DATA` to an empty folder before running the app, or you write into Sandra's settings.
- `crates/writercraft-core/src/i18n.rs` is an old table that nothing uses.
- A number shown to the writer has to be a count or a named formula. The old scores were invented.
