---
created: 2026-12-26T12:40:00+01:00
agent: claude
model: claude-opus-5-6
status: ready-for-review
tags: [writercraft, release, installer, ollama, handover]
pinned_head: 1486fd9
supersedes: HANDOVER_2026-12-26_0730_claude_writing-desk-overhaul.md
---

## What's happening right now
0.5.0 is built and tested on this computer. Nothing of it is pushed, tagged or published. Sandra asked to
be asked before publishing.

## Last concrete action
Installer test, 21 checks passed; portable zip and Claude bundle checked. Details in `BUILD_LOG.md`.

## Next step
Sandra's go. Then `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Publish`. It
builds again, tags `v0.5.0`, pushes and uploads. Afterwards compare the published files, run the installer
test again if the hashes differ, and tick the release line in `docs/TIERED_PLAN.md`.

## Blockers
Her go.

## Open items
- i18n and commands gates fail: there is no catalogue for either.
- Five November essays in `docs/`: removal recommended, no decision.
- Drafts by gemma4:12b are wordy and use stock images. A length limit is not set by default.

## Deliberately not done
- No push, no tag, no release.
- Quotes around `UninstallString`: belongs in the fleet's template.

## Mishap in other repos
`mcp-central-docs/scripts/gen-craft-mcpb-manifests.py --help` does not show help. It ran for every craft
repo without a manifest and changed agtravelcraft, ahkcraft and auditcraft (`mcpb/manifest.json`,
`scripts/craft.config.psd1`) before it was stopped. All three were put back and `git status` is clean. It
also started a debug build in commscraft and the servers of the three repos. A warning trace is filed.
