# WriterCraft - Tiered Execution Plan

**Parent Standard:** [`RUST_ARTCRAFT_STANDARD.md`](../../mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md)  
**Menu Bar Standard:** [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md)  
**Architecture Model:** 4-Tier ArtCraft Incremental Delivery  
**Status:** Active  

---

## Architecture Flow

```
Tier 1: Core Engine ──> Tier 2: MCP / CLI ──> Tier 3: Desktop UI ──> Tier 4: Menu Bar, Help & Packaging
(writercraft-core)     (writercraft-mcp)     (writercraft-app)     (Hardened Workstation)
```

---

## Tier Specifications

### Tier 1 - Core Manuscript & Narrative Engine (`writercraft-core`)
- [ ] One `Command::dispatch` for window, CLI and MCP. Today all three call the same `WriterEngine` methods, without a command type between them.
- [x] Projects: ordered chapters, and scene cards with acts. Cards are not tied to chapters yet.
- [x] Scene cards with point of view, goal, obstacle, outcome and fortune. No locations.
- [x] Lexical richness metrics and readability indices.
- [x] `#![forbid(unsafe_code)]` and zero-panic clippy lints.

### Tier 2 - Headless Driver & FastMCP (`writercraft-mcp`)
- [x] `writercraft-cli`; most commands print JSON, `revise` and `freq` on request.
- [x] MCP stdio server communicating over JSON-RPC 2.0.
- [x] Export to Markdown, HTML and Typst.
- [ ] Export to PDF, EPUB and Shunn layout.
- [x] Headless `--smoke` verification without window initialization.

### Tier 3 - Desktop Workstation UI (`writercraft-app`)
- [x] Immediate-mode `egui` 0.37 / `wgpu` workstation.
- [x] Editor with a book face, marks, and an only-the-text mode (F11). No typewriter scrolling.
- [x] Narrative outline binder and live word-count pacing HUD.

### Tier 4 - Craft Menu Bar Standard, Help Suite & Hardened Verification
- [x] Menu bar with hover switching. Six menus: Insert, Modify and Commands are one menu here, `Write`.
- [x] Help menu with the ten items of the standard, including the five dialogs.
- [x] Tab row mirrors the `Window` menu; bars and panels are switched in `View`.
- [ ] Tofu Guard verification (100% font glyph coverage, zero tofu placeholder boxes).
- [x] `writercraft --smoke` without a window.
- [ ] A release with the new window with installer. 0.5.0 is built and tested (`BUILD_LOG.md`), not published.

### Next
- [ ] Split a chapter in two and join two chapters.
- [ ] Writing sprints with a timer, and words per day.
- [ ] Interface in other languages.
- [ ] Revision rules for German.
- [ ] An editor for "Who knows what" in the window.

Ticks were checked against the code on 2026-12-26 by the session that wrote it. Another agent should confirm them.
