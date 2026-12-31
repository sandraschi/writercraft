//! The window: menus, tabs, status line, and which view is shown.

use crate::jobs::Jobs;
use crate::menus::{self, Palette};
use crate::settings::{ProseFont, Settings};
use crate::shared::{Shared, View};
use crate::views::{
    board::Board,
    books::Books,
    calibre::Calibre,
    desk::{self, After, Desk},
    desk_dialogs::sample,
    desk_panes::Pane,
    essays::Essays,
    scholar::Scholar,
    script::Script,
};
use crate::welcome::{self, Ready, Welcome};
use crate::{help_center, style};
use craft_biz_ui::help::HelpState;
use craft_biz_ui::markdown::MarkdownCache;
use craft_biz_ui::menu::{self, Menu};
use craft_biz_ui::skins::{SkinId, SkinState};
use craft_biz_ui::theme;
use eframe::egui::{self, Event, Key, Modifiers, ViewportCommand};
use std::path::PathBuf;
use writercraft_core::desk::{data_dir, Project};
use writercraft_core::WriterEngine;

/// What the command line asked for.
#[derive(Default)]
pub struct Start {
    pub project: Option<PathBuf>,
    pub view: Option<View>,
    pub skin: Option<SkinId>,
}

pub struct App {
    sh: Shared,
    view: View,
    skins: SkinState,
    help: HelpState,
    palette: Palette,
    welcome: Welcome,
    last_project: Option<String>,
    preferences: bool,
    /// Asks about unsaved screenplay or bibliography text before quitting.
    loose_ends: bool,
    may_close: bool,
    /// Sent to the text field in the next frame, when it has the focus again.
    edit_event: Option<Event>,
    saved: Settings,
    desk: Desk,
    board: Board,
    books: Books,
    calibre: Calibre,
    script: Script,
    scholar: Scholar,
    essays: Essays,
}

fn skins(start: Option<SkinId>) -> SkinState {
    let mut s = SkinState::load("writercraft");
    let chosen = std::env::var_os("LOCALAPPDATA")
        .is_some_and(|d| PathBuf::from(d).join("writercraft/skin.json").exists());
    if !chosen || start.is_some() {
        // Not saved: only a choice made by the person is written down.
        s.skin = start.unwrap_or(SkinId::ArchivePaper);
        s.decor = s.skin.recommended_decor();
        s.last_dark = SkinId::ArchivePaperNight;
    }
    s
}

impl App {
    pub fn new(ctx: &egui::Context, start: Start) -> Self {
        let settings = Settings::load();
        let skins = skins(start.skin);
        style::install_fonts(ctx, settings.prose_font);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let mut welcome = Welcome::load();
        if start.view.is_some() || start.project.is_some() {
            welcome.open = false;
        }
        let last = settings.recent.first().cloned();
        let last_project = last
            .as_ref()
            .and_then(|d| Project::open(d, &data_dir()).ok())
            .map(|p| p.meta.title);
        let mut app = App {
            sh: Shared {
                engine: WriterEngine::new(),
                p: skins.palette(),
                status: Default::default(),
                settings: settings.clone(),
                jobs: Jobs::default(),
                project: None,
                md: MarkdownCache::default(),
                go: None,
                open: None,
                find: None,
                bibtex: None,
            },
            view: start.view.unwrap_or(View::Desk),
            skins,
            help: HelpState::default(),
            palette: Palette::default(),
            welcome,
            preferences: false,
            loose_ends: false,
            may_close: false,
            edit_event: None,
            saved: settings,
            desk: Desk::default(),
            board: Board::default(),
            books: Books::default(),
            calibre: Calibre::default(),
            script: Script::default(),
            scholar: Scholar::default(),
            essays: Essays::default(),
            last_project: last_project.clone(),
        };
        if cfg!(test) {
            // Tests neither write the person's skin nor ask a model server.
            app.skins.app.clear();
        } else {
            app.sh.jobs.check_model();
        }
        if !cfg!(test) {
            app.calibre.look(ctx);
        }
        let reopen = app.sh.settings.reopen_last && last_project.is_some();
        if let Some(dir) = start.project.or(last.filter(|_| reopen)) {
            app.desk.open(&mut app.sh, &dir);
        }
        app
    }

    fn go(&mut self, view: View) {
        self.view = view;
        self.scholar.stale = true;
    }

    /// Runs a menu, palette or welcome action.
    fn act(&mut self, ctx: &egui::Context, id: &str) {
        if help_center::open(&mut self.help, id) || self.skins.apply_menu_action(id) {
            return;
        }
        let (kind, arg) = id.split_once('.').unwrap_or((id, ""));
        match kind {
            "go" => {
                if let Some(v) = View::from_id(arg) {
                    self.go(v);
                }
            }
            "pane" => {
                if let Some(pane) = Pane::from_id(arg) {
                    self.desk.pane = pane;
                    self.desk.only_text = false;
                    self.go(View::Desk);
                }
            }
            "beats" => {
                self.board.beats(&mut self.sh, arg);
                self.go(View::Board);
            }
            "font" => {
                if let Some(f) = ProseFont::ALL.into_iter().find(|f| format!("{f:?}") == arg) {
                    self.sh.settings.prose_font = f;
                    style::install_fonts(ctx, f);
                }
            }
            "recent" => match arg.parse::<usize>() {
                Ok(i) => self.sh.open = self.sh.settings.recent.get(i).cloned(),
                Err(_) => self.sh.settings.recent.clear(),
            },
            "file" => self.act_file(arg),
            "edit" => self.act_edit(ctx, arg),
            "view" => self.act_view(arg),
            "write" => self.act_write(arg),
            _ => match id {
                "help.palette" => self.palette.toggle(),
                "help.welcome" => self.welcome.open = true,
                _ => self.sh.warn(format!("Unknown command: {id}")),
            },
        }
    }

    fn act_file(&mut self, arg: &str) {
        let sh = &mut self.sh;
        match arg {
            "new" => self.desk.ask(sh, After::New),
            "open" => self.desk.pick_folder(sh),
            "sample" => {
                sh.open = sample(sh);
                sh.go = Some(View::Desk);
            }
            // Ctrl+S belongs to the text that is on screen.
            "save" => match self.view {
                View::Script => self.script.save(sh, false),
                View::Scholar => self.scholar.save(sh),
                View::Board if self.board.shows_knowledge() => self.board.knowledge.save(sh),
                _ => self.desk.save(sh),
            },
            "save_all" => {
                self.desk.save_all(sh);
            }
            "export" => self.export(),
            "reveal" => {
                let shown = sh
                    .project
                    .as_ref()
                    .map(|p| std::process::Command::new("explorer").arg(&p.dir).spawn());
                if let Some(Err(e)) = shown {
                    sh.warn(e.to_string());
                }
            }
            "close" => {
                self.board.save(sh);
                self.desk.ask(sh, After::Close);
            }
            "quit" => self.quit(),
            _ => self.sh.warn(format!("Unknown command: {arg}")),
        }
    }

    fn quit(&mut self) {
        self.board.save(&mut self.sh);
        if self.unsaved().is_empty() {
            self.desk.ask(&mut self.sh, After::Quit);
        } else {
            self.loose_ends = true;
        }
    }

    /// What is not saved yet, apart from the chapters: those have their own question.
    fn unsaved(&self) -> Vec<&'static str> {
        [
            (self.script.unsaved(), "the screenplay"),
            (self.scholar.unsaved(), "the sources"),
            (
                self.board.knowledge.unsaved(),
                "the story in \"Who knows what\"",
            ),
        ]
        .into_iter()
        .filter_map(|(unsaved, name)| unsaved.then_some(name))
        .collect()
    }

    fn export(&mut self) {
        let Some(project) = &self.sh.project else {
            return;
        };
        let name = writercraft_core::desk::slug(&project.meta.title);
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("{name}.pdf"))
            .add_filter("PDF manuscript", &["pdf"])
            .add_filter("EPUB 3 e-book", &["epub"])
            .add_filter("Shunn manuscript (RTF)", &["rtf"])
            .add_filter("Web page / Shunn HTML", &["html"])
            .add_filter("Typst", &["typ"])
            .add_filter("Markdown", &["md"])
            .save_file()
        else {
            return;
        };
        let note = if self.desk.unsaved() {
            " The export has the chapters as last saved; some changes are not saved yet."
        } else {
            ""
        };
        match project.export(&path) {
            Ok(()) => self
                .sh
                .say(format!("Exported to {}.{note}", path.display())),
            Err(e) => self.sh.warn(e.to_string()),
        }
    }

    fn act_edit(&mut self, ctx: &egui::Context, arg: &str) {
        match arg {
            "find" => {
                self.go(View::Desk);
                return self.desk.open_find();
            }
            "preferences" => {
                self.preferences = !self.preferences;
                return;
            }
            _ => {}
        }
        if let (View::Desk, Some(name)) = (self.view, &self.desk.current) {
            ctx.memory_mut(|m| m.request_focus(desk::editor_id(name)));
        }
        let key = |key| {
            Some(Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND | Modifiers::CTRL,
            })
        };
        match arg {
            "undo" => self.edit_event = key(Key::Z),
            "redo" => self.edit_event = key(Key::Y),
            "all" => self.edit_event = key(Key::A),
            "cut" => ctx.send_viewport_cmd(ViewportCommand::RequestCut),
            "copy" => ctx.send_viewport_cmd(ViewportCommand::RequestCopy),
            "paste" => ctx.send_viewport_cmd(ViewportCommand::RequestPaste),
            _ => self.sh.warn(format!("Unknown command: {arg}")),
        }
    }

    fn act_view(&mut self, arg: &str) {
        let s = &mut self.sh.settings;
        match arg {
            "zoom_in" => s.zoom = (s.zoom + 0.1).min(3.0),
            "zoom_out" => s.zoom = (s.zoom - 0.1).max(0.5),
            "zoom_reset" => s.zoom = 1.0,
            "larger" => s.prose_size = (s.prose_size + 1.0).min(36.0),
            "smaller" => s.prose_size = (s.prose_size - 1.0).max(12.0),
            "focus" => {
                self.desk.only_text = !self.desk.only_text;
                self.view = View::Desk;
            }
            "marks" => {
                s.marks = !s.marks;
                self.desk.remark(s);
            }
            "tabs" => s.tab_bar = !s.tab_bar,
            "status" => s.status_bar = !s.status_bar,
            "daylight" => self.skins.toggle_daylight(),
            "reset" => {
                s.tab_bar = true;
                s.status_bar = true;
                s.zoom = 1.0;
                self.desk.only_text = false;
            }
            _ => self.sh.warn(format!("Unknown command: {arg}")),
        }
    }

    fn act_write(&mut self, arg: &str) {
        let sh = &mut self.sh;
        match arg {
            "chapter" => self.desk.new_chapter(""),
            "next" => self.desk.step(sh, true),
            "previous" => self.desk.step(sh, false),
            "stage" => {
                let Some(project) = &sh.project else { return };
                let out = project.dir.join("outbox");
                let staged =
                    sh.engine
                        .companion_syndicate(&self.desk.title(), self.desk.text(), Some(&out));
                match staged {
                    Ok(d) => sh.say(format!(
                        "Drafts are in {}. Nothing was sent. {} open claims are listed in them.",
                        out.display(),
                        d.open_claims.len()
                    )),
                    Err(e) => sh.warn(e),
                }
            }
            _ => self.sh.warn(format!("Unknown command: {arg}")),
        }
        self.view = View::Desk;
    }

    /// Requests that one view left for another.
    fn deliver(&mut self) {
        if let Some(dir) = self.sh.open.take() {
            self.board.save(&mut self.sh);
            self.desk.ask(&mut self.sh, After::Open(dir));
        }
        if let Some(card) = self.calibre.card.take() {
            self.board.add(&mut self.sh, card);
        }
        if let Some((name, line)) = self.sh.find.take() {
            self.desk.show_chapter(&mut self.sh, &name);
            let text = self.desk.text();
            let start: usize = text
                .split_inclusive('\n')
                .take(line.saturating_sub(1))
                .map(str::len)
                .sum();
            let end = text[start..].find('\n').map_or(text.len(), |n| start + n);
            self.desk.go_to(start..end);
        }
        if let Some(view) = self.sh.go.take() {
            self.go(view);
        }
        if let Some(done) = self.sh.jobs.poll() {
            // Advice waits where it belongs; other answers are brought into view.
            if !done.title.starts_with("Advice") {
                self.view = View::Desk;
            }
            self.desk.take(done, &mut self.sh);
        }
        for advised in self.sh.jobs.advised() {
            self.desk.advised(advised);
        }
    }

    fn zoom(&mut self, ctx: &egui::Context) {
        let wheel = ctx.input(|i| i.zoom_delta());
        if wheel != 1.0 {
            let s = &mut self.sh.settings;
            s.zoom = (s.zoom * wheel).clamp(0.5, 3.0);
        }
        if (ctx.zoom_factor() - self.sh.settings.zoom).abs() > 0.001 {
            ctx.set_zoom_factor(self.sh.settings.zoom);
        }
    }

    fn bars(&mut self, ui: &mut egui::Ui, menus: &[Menu]) -> Option<String> {
        let mut picked = None;
        egui::Panel::top("menu").show(ui, |ui| picked = menu::bar(ui, menus));
        if self.sh.settings.tab_bar && !self.desk.only_text {
            egui::Panel::top("tabs").show(ui, |ui| {
                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    for v in View::ALL {
                        if ui.selectable_label(self.view == v, v.label()).clicked() {
                            self.go(v);
                        }
                    }
                });
                ui.add_space(3.0);
            });
        }
        if self.sh.settings.status_bar {
            let p = self.sh.p;
            egui::Panel::bottom("status").show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (text, warn) = &self.sh.status;
                    let color = if *warn {
                        p.accent_warn
                    } else {
                        p.text_secondary
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(s) = self.desk.status() {
                            ui.label(style::dim(&p, s));
                        }
                        if let Some(job) = self.sh.jobs.running() {
                            ui.label(style::dim(&p, format!("{job} ...")));
                            ui.spinner();
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(egui::RichText::new(text).size(13.0).color(color))
                                    .truncate(),
                            )
                            .on_hover_text(text);
                        });
                    });
                });
            });
        }
        picked.and_then(menus::action)
    }

    fn preferences_window(&mut self, ctx: &egui::Context) {
        let mut open = self.preferences;
        let before = self.sh.settings.prose_font;
        egui::Window::new("Preferences")
            .open(&mut open)
            .default_width(460.0)
            .show(ctx, |ui| {
                let s = &mut self.sh.settings;
                ui.checkbox(&mut s.reopen_last, "Open the last project at startup");
                ui.horizontal(|ui| {
                    ui.label("Book face");
                    egui::ComboBox::from_id_salt("face")
                        .selected_text(s.prose_font.label())
                        .show_ui(ui, |ui| {
                            for f in ProseFont::ALL {
                                ui.selectable_value(&mut s.prose_font, f, f.label());
                            }
                        })
                        .response
                        .accessible_name("Font for the text");
                    ui.add(
                        egui::Slider::new(&mut s.prose_size, 12.0..=36.0)
                            .text("size")
                            .trailing_fill(true),
                    );
                });
                // Not the shared kit's card: it also offers backdrops, which nothing here paints.
                ui.horizontal(|ui| {
                    ui.label("Theme");
                    let mut skin = self.skins.skin;
                    egui::ComboBox::from_id_salt("theme")
                        .selected_text(skin.label())
                        .show_ui(ui, |ui| {
                            for id in SkinId::ALL {
                                ui.selectable_value(&mut skin, id, id.label());
                            }
                        })
                        .response
                        .accessible_name("Color theme");
                    if skin != self.skins.skin {
                        self.skins.select(skin);
                    }
                });
                ui.add_space(8.0);
                ui.label(style::dim(
                    &self.sh.p,
                    format!("Settings and earlier versions: {}", data_dir().display()),
                ));
                ui.label(style::dim(
                    &self.sh.p,
                    "The model and its keys are shared by all crafts: .craft\\ai_config.json in \
                     your user folder.",
                ));
            });
        self.preferences = open;
        if self.sh.settings.prose_font != before {
            style::install_fonts(ctx, self.sh.settings.prose_font);
        }
    }

    fn loose_ends_window(&mut self, ctx: &egui::Context) {
        egui::Modal::new(egui::Id::unique("loose_ends")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(style::heading(&self.sh.p, "Unsaved text"));
            ui.label(format!("Not saved yet: {}.", self.unsaved().join(", ")));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Save").clicked() {
                    if self.script.unsaved() {
                        self.script.save(&mut self.sh, false);
                    }
                    if self.scholar.unsaved() {
                        self.scholar.save(&mut self.sh);
                    }
                    if self.board.knowledge.unsaved() {
                        self.board.knowledge.save(&mut self.sh);
                    }
                    self.loose_ends = false;
                    if self.unsaved().is_empty() {
                        self.desk.ask(&mut self.sh, After::Quit);
                    }
                }
                if ui.button("Quit without saving").clicked() {
                    self.loose_ends = false;
                    self.script = Script::default();
                    self.scholar = Scholar::default();
                    self.desk.ask(&mut self.sh, After::Quit);
                }
                if ui.button("Cancel").clicked() {
                    self.loose_ends = false;
                }
            });
        });
    }

    fn welcome(&mut self, ctx: &egui::Context) {
        if !self.welcome.open {
            return;
        }
        let ready = Ready {
            last: self.last_project.clone(),
            model: self.sh.jobs.model.label.clone(),
            model_ready: self.sh.jobs.model.ready,
            libraries: self.calibre.count(),
        };
        if ready.model_ready.is_none() || ready.libraries.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        match self.welcome.show(ctx, &self.sh.p, &ready) {
            Some(welcome::Action::Write) => {
                self.go(View::Desk);
                match (&self.last_project, self.sh.settings.recent.first()) {
                    (Some(_), Some(dir)) if self.sh.project.is_none() => {
                        self.sh.open = Some(dir.clone());
                    }
                    (Some(_), _) => {}
                    (None, _) => self.act_file("new"),
                }
            }
            Some(welcome::Action::Sample) => self.act_file("sample"),
            Some(welcome::Action::Plan) => self.go(View::Board),
            Some(welcome::Action::Help) => self.act(ctx, "help.start"),
            Some(welcome::Action::Enter) | None => {}
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(event) = self.edit_event.take() {
            ctx.input_mut(|i| i.events.push(event));
        }
        self.zoom(&ctx);
        self.skins.apply_to_ctx(&ctx);
        self.sh.p = self.skins.palette();
        theme::set_tokens(&ctx, self.sh.p.tokens());
        style::buttons(&ctx, &self.sh.p);
        self.deliver();

        if ctx.input(|i| i.viewport().close_requested()) && !self.may_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.quit();
        }
        if std::mem::take(&mut self.desk.quit) {
            self.may_close = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }

        let menus = menus::build(&self.sh, &self.skins, self.view, self.desk.only_text);
        let mut todo = menu::consume_shortcuts(&ctx, &menus).and_then(menus::action);
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::P)) {
            todo = Some("help.palette".into());
        }
        todo = self.palette.show(&ctx, &self.sh.p, &menus).or(todo);
        todo = self.bars(ui, &menus).or(todo);

        match self.view {
            View::Desk => self.desk.show(ui, &mut self.sh),
            View::Board => self.board.show(ui, &mut self.sh),
            View::Script => self.script.show(ui, &mut self.sh),
            View::Scholar => self.scholar.show(ui, &mut self.sh, &self.desk),
            View::Books => self.books.show(ui, &mut self.sh),
            View::Calibre => self.calibre.show(ui, &mut self.sh),
            View::Essays => self.essays.show(ui, &mut self.sh),
        }

        self.desk.dialogs(&ctx, &mut self.sh);
        if self.preferences {
            self.preferences_window(&ctx);
        }
        if self.loose_ends {
            self.loose_ends_window(&ctx);
        }
        let zoom = self.sh.settings.zoom;
        help_center::show(&ctx, &mut self.help, &menus, !self.sh.p.is_light, zoom);
        self.welcome(&ctx);
        if let Some(id) = todo {
            self.act(&ctx, &id);
            ctx.request_repaint();
        }
        if self.sh.settings != self.saved && !ctx.input(|i| i.pointer.any_down()) {
            self.saved = self.sh.settings.clone();
            if let Err(e) = self.saved.save() {
                self.sh.warn(format!("Settings were not saved: {e}"));
            }
        }
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
