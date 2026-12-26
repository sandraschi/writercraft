# Development

## Build and check

```powershell
cargo run -p writercraft-app --bin writercraft      # the window
cargo run -p writercraft-app --bin writercraft-cli -- --help
cargo test --workspace
just gates                                          # the fleet's checks, see craft-gates.toml
just smoke                                          # app and CLI without a window
```

Set `WRITERCRAFT_DATA` to an empty folder when you try things out, so that your own settings and
versions stay as they are (only the theme is always kept in `%LOCALAPPDATA%\writercraft`). `writercraft --screen corkboard --theme dark` opens one view directly.

## Where things are

| Crate | Holds |
|---|---|
| `writercraft-narrative` | Scene cards, beat sheets and tropes, as tables |
| `writercraft-core` | Everything that can be tested without a window |
| `writercraft-mcp` | The stdio server. Standard output carries JSON-RPC and nothing else |
| `writercraft-app` | The window, and `cli.rs` for the command line |

In the core, `desk.rs` has projects, saving, versions and recovery, `revision.rs` the findings and
`text.rs` the splitting into sentences and words.

In the app, `app.rs` receives every command by its id. `menus.rs` declares the menus; the command
palette is made from them, so a new item is in both. Each view is a file in `views/`. `shared.rs` holds
what the views have in common. `help_center.rs` embeds the Markdown files shown under Help.

## Adding a kind of finding

1. Add it to `FindingKind` in `revision.rs`, with a label and a note. Phrase the note as a question or
   a thing to try.
2. Write a test with a sentence that should be found and one that should not.
3. Give it a colour in `kind_color` in `style.rs`.
4. If it finds a lot, leave it off at the start.

## Tests

The window tests in `app_tests.rs` run the real interface without a screen: they click, type, save to a
temporary folder and read the file back. They also fail when a text field has no name for a screen
reader, and when a menu item has no handler.

`help_center.rs` checks that HELP.md has the seven sections the fleet requires, and that the library
versions in the licence list match `Cargo.lock`.

## Rules worth knowing

- `unwrap`, `expect`, `panic` and unsafe code are refused outside tests.
- Calibre databases are opened read only.
- Nothing is sent anywhere without a click. Drafts for publication go to `outbox/`.
- A number shown to the writer has to be a count or a named formula.
