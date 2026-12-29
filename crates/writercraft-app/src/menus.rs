//! The menu bar and the command palette. Both show the same list of actions.

use crate::settings::ProseFont;
use crate::shared::{Shared, View};
use craft_biz_ui::menu::{self, Item, Menu, Picked};
use craft_biz_ui::skins::{SkinPalette, SkinState};
use eframe::egui::{self, Key, Modifiers, RichText};

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::COMMAND
};

fn file(sh: &Shared, current: View) -> Menu {
    let open = sh.project.is_some();
    let needs = "Open a project first";
    // These views save files of their own, with or without a project.
    let own_file = matches!(current, View::Board | View::Script | View::Scholar);
    let mut recent: Vec<Item> = sh
        .settings
        .recent
        .iter()
        .enumerate()
        .map(|(i, dir)| Item::action(dir.display().to_string(), &format!("recent.{i}")))
        .collect();
    recent.push(Item::sep());
    recent.push(
        Item::action("Clear this list", "recent.clear").enabled(!sh.settings.recent.is_empty()),
    );
    Menu::new(
        "File",
        vec![
            Item::action("New project...", "file.new").key(CTRL, Key::N),
            Item::action("Open project folder...", "file.open").key(CTRL, Key::O),
            Item::sub("Open recent", recent),
            Item::action("Open the sample project", "file.sample"),
            Item::sep(),
            Item::action(if own_file { "Save" } else { "Save chapter" }, "file.save")
                .key(CTRL, Key::S)
                .enabled(open || own_file)
                .hint(needs),
            Item::action("Save all chapters", "file.save_all")
                .key(CTRL_SHIFT, Key::S)
                .enabled(open)
                .hint(needs),
            Item::sep(),
            Item::action("Export manuscript...", "file.export")
                .key(CTRL, Key::E)
                .enabled(open)
                .hint(needs),
            Item::action("Show folder in Explorer", "file.reveal")
                .enabled(open)
                .hint(needs),
            Item::sep(),
            Item::action("Close project", "file.close")
                .key(CTRL, Key::W)
                .enabled(open)
                .hint(needs),
            Item::action("Quit", "file.quit").key(CTRL, Key::Q),
        ],
    )
    .id("file")
}

fn edit() -> Menu {
    Menu::new(
        "Edit",
        vec![
            Item::action("Undo", "edit.undo").key_text("Ctrl+Z"),
            Item::action("Redo", "edit.redo").key_text("Ctrl+Y"),
            Item::sep(),
            Item::action("Cut", "edit.cut").key_text("Ctrl+X"),
            Item::action("Copy", "edit.copy").key_text("Ctrl+C"),
            Item::action("Paste", "edit.paste").key_text("Ctrl+V"),
            Item::action("Select all", "edit.all").key_text("Ctrl+A"),
            Item::sep(),
            Item::action("Find and replace...", "edit.find").key(CTRL, Key::F),
            Item::sep(),
            Item::action("Preferences...", "edit.preferences").key(CTRL, Key::Comma),
        ],
    )
    .id("edit")
}

fn view(sh: &Shared, skins: &SkinState, focus: bool) -> Menu {
    let s = &sh.settings;
    let fonts = ProseFont::ALL
        .into_iter()
        .map(|f| Item::action(f.label(), &format!("font.{f:?}")).checked(s.prose_font == f))
        .collect();
    Menu::new(
        "View",
        vec![
            Item::action("Zoom in", "view.zoom_in").key(CTRL, Key::Equals),
            Item::action("Zoom out", "view.zoom_out").key(CTRL, Key::Minus),
            Item::action("Reset zoom", "view.zoom_reset").key(CTRL, Key::Num0),
            Item::sep(),
            Item::action("Only the text", "view.focus")
                .key(Modifiers::NONE, Key::F11)
                .checked(focus),
            Item::action("Marks in the text", "view.marks")
                .key(CTRL, Key::M)
                .checked(s.marks),
            Item::action("Tab bar", "view.tabs")
                .key(CTRL, Key::B)
                .checked(s.tab_bar),
            Item::action("Status bar", "view.status").checked(s.status_bar),
            Item::sep(),
            Item::sub("Book face", fonts),
            Item::action("Larger text", "view.larger").key(CTRL_SHIFT, Key::Period),
            Item::action("Smaller text", "view.smaller").key(CTRL_SHIFT, Key::Comma),
            Item::sep(),
            Item::action("Switch light and dark", "view.daylight").key(CTRL, Key::D),
            Item::sub("Interface theme", skins.menu_items()),
        ],
    )
    .id("view")
}

fn write(sh: &Shared) -> Menu {
    let open = sh.project.is_some();
    let needs = "Open a project first";
    let on = |label: &str, id: &str| Item::action(label, id).enabled(open).hint(needs);
    let genres = [
        ("Romance", "romance"),
        ("Thriller", "thriller"),
        ("Action", "action"),
        ("Science fiction", "scifi"),
        ("All tropes at once", "frankenstein"),
    ];
    Menu::new(
        "Write",
        vec![
            on("Add chapter...", "write.chapter").key(CTRL_SHIFT, Key::N),
            Item::sep(),
            on("Next finding", "write.next").key(Modifiers::NONE, Key::F8),
            on("Previous finding", "write.previous").key(Modifiers::SHIFT, Key::F8),
            Item::sep(),
            on("Revise", "pane.revise").key(CTRL_SHIFT, Key::R),
            on("Write a chapter, with help", "pane.draft").key(CTRL_SHIFT, Key::D),
            on("Compare with the classics", "pane.compare"),
            on("Word frequency", "pane.words").key(CTRL_SHIFT, Key::F),
            on("Earlier versions", "pane.versions").key(CTRL_SHIFT, Key::H),
            Item::sep(),
            Item::sub(
                "Put a beat sheet on the corkboard",
                genres
                    .iter()
                    .map(|(label, id)| Item::action(*label, &format!("beats.{id}")))
                    .collect(),
            ),
            on("Stage a blog post in the outbox", "write.stage"),
        ],
    )
    .id("write")
}

fn window(current: View) -> Menu {
    let keys = [
        Key::Num1,
        Key::Num2,
        Key::Num3,
        Key::Num4,
        Key::Num5,
        Key::Num6,
        Key::Num7,
    ];
    let mut items: Vec<Item> = View::ALL
        .into_iter()
        .zip(keys)
        .map(|(v, key)| {
            Item::action(v.label(), &format!("go.{}", v.id()))
                .key(CTRL, key)
                .checked(v == current)
        })
        .collect();
    items.push(Item::sep());
    items.push(Item::action("Reset the layout", "view.reset"));
    items.push(Item::action("Welcome screen", "help.welcome"));
    Menu::new("Window", items).id("window")
}

fn help() -> Menu {
    Menu::new(
        "Help",
        vec![
            Item::action("Command palette...", "help.palette").key(CTRL, Key::K),
            Item::action("Keyboard shortcuts...", "help.shortcuts").key(Modifiers::NONE, Key::F1),
            Item::sep(),
            Item::action("Getting started...", "help.start"),
            Item::action("Usage (GUI, CLI & MCP)...", "help.usage"),
            Item::action("Tips & tricks...", "help.tips"),
            Item::action("Common pitfalls & safety...", "help.pitfalls"),
            Item::action("Planned extensions...", "help.planned"),
            Item::action("Project files & docs...", "help.docs"),
            Item::sep(),
            Item::action("Licenses & notices...", "help.licenses"),
            Item::action("About WriterCraft", "help.about"),
        ],
    )
    .id("help")
}

pub fn build(sh: &Shared, skins: &SkinState, current: View, focus: bool) -> Vec<Menu> {
    vec![
        file(sh, current),
        edit(),
        view(sh, skins, focus),
        write(sh),
        window(current),
        help(),
    ]
}

/// The action id of a pick. All items of this app are actions.
pub fn action(picked: Picked) -> Option<String> {
    match picked {
        Picked::Action(id) => Some(id),
        _ => None,
    }
}

#[derive(Default)]
pub struct Palette {
    pub open: bool,
    query: String,
    at: usize,
}

impl Palette {
    pub fn toggle(&mut self) {
        *self = Palette {
            open: !self.open,
            ..Default::default()
        };
    }

    /// Draws the palette when it is open. Returns the chosen action.
    pub fn show(&mut self, ctx: &egui::Context, p: &SkinPalette, menus: &[Menu]) -> Option<String> {
        if !self.open {
            return None;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.open = false;
            return None;
        }
        let words: Vec<String> = self
            .query
            .to_lowercase()
            .split_whitespace()
            .map(str::to_string)
            .collect();
        let hits: Vec<&Item> = menu::leaves(menus)
            .into_iter()
            .filter(|i| i.enabled && matches!(i.kind, menu::Kind::Action(_)))
            .filter(|i| {
                let hay = i.label.to_lowercase();
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .collect();
        let (down, up, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::Enter),
            )
        });
        self.at = (self.at + usize::from(down)).saturating_sub(usize::from(up));
        self.at = self.at.min(hits.len().saturating_sub(1));
        let mut chosen = enter.then(|| hits.get(self.at)).flatten().copied();
        egui::Window::new("Command palette")
            .title_bar(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
            .frame(
                egui::Frame::window(&ctx.global_style())
                    .fill(p.card_fill)
                    .inner_margin(14.0),
            )
            .show(ctx, |ui| {
                ui.set_width(520.0);
                let field = ui
                    .add(
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text("Type what you want to do")
                            .desired_width(f32::INFINITY),
                    )
                    .accessible_name("Type what you want to do");
                field.request_focus();
                if field.changed() {
                    self.at = 0;
                }
                ui.add_space(6.0);
                if hits.is_empty() {
                    ui.label(RichText::new("No command matches.").color(p.text_secondary));
                }
                egui::ScrollArea::vertical()
                    .max_height(380.0)
                    .show(ui, |ui| {
                        for (n, item) in hits.iter().enumerate() {
                            let keys = item
                                .shortcut
                                .map(|k| ui.ctx().format_shortcut(&k))
                                .or_else(|| item.shortcut_text.clone())
                                .unwrap_or_default();
                            let row = ui.add(
                                egui::Button::selectable(n == self.at, item.label.as_str())
                                    .right_text(RichText::new(keys).color(p.text_secondary))
                                    .min_size(egui::vec2(ui.available_width(), 26.0)),
                            );
                            if n == self.at && (down || up) {
                                row.scroll_to_me(None);
                            }
                            if row.clicked() {
                                chosen = Some(item);
                            }
                        }
                    });
            });
        let id = match &chosen?.kind {
            menu::Kind::Action(id) => id.clone(),
            _ => return None,
        };
        self.open = false;
        Some(id)
    }
}
