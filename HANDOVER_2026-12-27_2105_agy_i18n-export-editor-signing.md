---
created: 2026-12-27T21:05:00+01:00
agent: agy
status: done
tags: [writercraft, i18n, export, editor, signing, installer, handover]
supersedes: HANDOVER_2026-12-26_1620_claude_release-0-5-0-published.md
---

## What's happening right now
All requested post-0.5.0 items (1, 3, 5, 6, 7) are implemented, verified, and committed locally on `master`. Nothing has been pushed or tagged for a new release yet.

## Last concrete action
- Commit `b0fa7d0`: Removed dead `writercraft-core/src/i18n.rs`, added `i18n/en.tsv`, `i18n/en-XA.tsv`, `i18n/ar-XB.tsv`, `docs/commands.md`, and `writercraft-cli commands` (60 command IDs). All 6 fleet gates pass (`craft-gates.py all`).
- Commit `64ac4f5`: Added pure-Rust `writercraft-core/src/export.rs` supporting `.pdf` (PDF 1.4 Shunn layout), `.epub` (EPUB 3 stored ZIP with uncompressed `mimetype` first), `.rtf` (Shunn Standard Manuscript Format), and `.shunn.html`, wired into `Project::export`, GUI FileDialog, and CLI.
- Commit `4f6ce27`: Upgraded `crates/writercraft-app/src/views/knowledge.rs` into a full interactive editor for "Who knows what" (add/edit/remove facts, scenes, revealed facts, action dependencies, planted lies, Save / Save as / New empty story / Load sample).
- Commit `9c675fe`: Added `[profile.release] strip = "symbols"` in `Cargo.toml`, dynamic `--remap-path-prefix` in `scripts/craft-common.ps1` (verified 0 leaked `C:\Users\sandr`, `D:\Dev\repos`, `.cargo`, or `.rustup` paths in all 3 release binaries), and `scripts/sign-release.ps1` + `just sign-release` using `signtool.exe` (SHA-256 + DigiCert RFC 3161 timestamp) with local CodeSigningCert (`CN=Sandra Schipal (WriterCraft)`, thumbprint `BAD6771EB48B8C3C993F147EDCD61B7E9B344B42` in `Cert:\CurrentUser\My`).
- Verified clickable NSIS installer UI pages (Directory + InstFiles), all 7 installed files (including `writercraft-mcp.exe`), clean-environment execution (`--smoke`, `commands`, and all 7 export formats), clickable NSIS uninstaller UI pages, and `.mcpb` bundle unpack + stdio JSON-RPC (`initialize`, `tools/list` 25/25, `tools/call writercraft_revise`).

## Next step
Decide on:
1. Whether to keep or remove the 5 November essays in `docs/` (`PUBLISHING_AVENUES.md`, `THE_CLASSICAL_CANON.md`, `THE_SPECULATIVE_FRONTIER.md`, `TROPE_SMORGASBORD.md`, `WRITER_AND_AI_DIALECTIC.md`).
2. Whether to bump to `0.5.1` / `0.6.0` and push + publish a new release.

## Open items
- Code signing uses a local self-signed certificate in `Cert:\CurrentUser\My` (valid Authenticode signature + RFC 3161 timestamp, but `UnknownError` trust status on other PCs until a commercial CA/EV cert or Azure Trusted Signing is used).
- Clean-PC testing was simulated via stripped `PATH` and empty `WRITERCRAFT_DATA`/`WRITERCRAFT_BOOKS` on Goliath; a separate physical PC or Windows Sandbox run has not been done yet.
- `scripts/craft-common.ps1` has the `--remap-path-prefix` fix locally; promote to `mcp-central-docs/templates/craft-app` if wanted fleet-wide.
- Claude Desktop `.mcpb` was verified by unpacking and driving the bundled `writercraft-mcp.exe mcp` over stdio JSON-RPC; interactive click-import inside the Claude Desktop GUI was not driven.

## Deliberately not done
- Did not delete the 5 November essays in `docs/` (waiting for Sandra's decision).
- Did not push to `origin/master` or publish a new GitHub release tag.
