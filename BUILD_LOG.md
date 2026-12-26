# WriterCraft build log

## 2026-12-26 - 0.5.0 published

- **Built from** `6a60c94` with `scripts/release.ps1 -Publish`, gates included (93 tests, 1 off by
  default). No failures. https://github.com/sandraschi/writercraft/releases/tag/v0.5.0
- **Checked on the published files**, not on the earlier build: all downloads match `SHA256SUMS.txt`,
  the installer test passed again (21 checks), and the programs in the zip are the released ones.
- SHA-256 of the published setup file:
  `7d920154ef9309fe004b444ba2cd38a05c9594fb0cda302451f3111165ef5b23`.

## 2026-12-26 - 0.5.0, built and tested before publishing

- **Built from** `1486fd9` with `scripts/release.ps1 -SkipGates`. The gates had passed just before on the
  same files: format, clippy, 93 tests (1 more is off by default, see below).
- **Audit before the build** (`TAURI_PRODUCTION_PITFALLS.md`): sections A to G and J are about a Tauri
  window with a Python server and do not apply. Section I (running program locks its file) did apply: the
  copied installer script was older than the fleet's and did not check for it. It was replaced by the
  current one, which asks the user to close the program.
- **Other changes for this build**: the installer now brings `writercraft-mcp.exe`; the bundle manifest
  listed 22 tools and now lists 25.
- **Installer test** (Windows 11, silent, 21 checks, all passed): 0.4.0 installed, 0.5.0 over it, files
  equal to the released ones, Start menu, entry in Windows' list of programs, app, CLI and MCP server
  run from the installed folder, update while the program is open, uninstall. User data stays.
- **Portable zip and Claude bundle**: unpacked, programs equal to the released ones, app starts its smoke
  check, server lists 25 tools. The bundle was not installed in Claude Desktop.
- **Drafting with Ollama** (gemma4:12b, through the button in the window): works, and Stop works. The
  first draft had about 14 `[construction: ...]` gaps in a story and very short sentences. The prompt was
  changed; the next draft had no gaps. It is still wordy and full of stock images, and it went
  well beyond a two-line note. One run each, so this is an impression and not a measurement.
- **Not checked**: the clickable pages of the installer (only silent runs), a computer without developer
  tools, a signed build (there is none).
- **Known**: the programs contain folder names from the build computer, put there by the Rust compiler
  (`C:\Users\<name>\.cargo\...`). `UninstallString` is written without quotes in the fleet's script.
- **Sizes**: app 19.6 MB, CLI 3.3 MB, MCP 2.9 MB, setup 7.4 MB, bundle 1.4 MB.

SHA-256 of the tested setup file:
`569c433e20558270a5ad3c65a17e44d8452dce06a067c7c35a97623b8844efbb`. Publishing with the script builds
again, so compare before calling the published file tested.
