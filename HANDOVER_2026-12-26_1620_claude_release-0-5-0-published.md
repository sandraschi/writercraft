---
created: 2026-12-26T16:20:00+01:00
agent: claude
model: claude-opus-5-6
status: done
tags: [writercraft, release, handover]
pinned_head: 6a60c94
supersedes: HANDOVER_2026-12-26_1240_claude_release-0-5-0-prepared.md
---

## What's happening right now
0.5.0 is published, on Sandra's go ("publish. add script check"):
https://github.com/sandraschi/writercraft/releases/tag/v0.5.0 (tag on `6a60c94`).

## Last concrete action
All seven files downloaded from GitHub and compared by hash, then the installer test run on the published
setup file: 21 checks, all passed. Details in `BUILD_LOG.md`.

## Next step
None that is agreed.

## Blockers
None.

## Open items
- i18n and commands gates fail: there is no catalogue for either.
- Five November essays in `docs/`: removal recommended, no decision.
- Drafts by gemma4:12b are wordy and use stock images.
- Not checked: the clickable installer pages, the bundle in Claude Desktop, a clean computer.
- The programs contain folder names from the build computer (`C:\Users\<name>\.cargo\...`).

## Deliberately not done
- No signing: there is no certificate.
- 0.3.1 and 0.1.0 stay on the releases page as they are.
