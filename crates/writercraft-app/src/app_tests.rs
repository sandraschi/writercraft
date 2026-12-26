//! The window driven without a screen: real clicks and keys, real files in a temp folder.

use super::*;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

const TEXT: &str = "# One\n\nHe began to delve. She saw the door open.\n";
const FILE: &str = "01-chapter-one.md";

fn root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("writercraft-app-{}", std::process::id()));
        std::env::set_var("WRITERCRAFT_DATA", dir.join("data"));
        dir
    })
}

/// A project of its own for each test.
fn project() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let data = root().join("data");
    let p = Project::create(root(), &format!("Test {n}"), "A. Writer", &data).unwrap();
    std::fs::write(p.chapter_path(FILE), TEXT).unwrap();
    p.dir
}

fn on_disk(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("chapters").join(FILE)).unwrap()
}

fn window(dir: Option<&Path>, view: View) -> Harness<'static, App> {
    root();
    let start = Start {
        project: dir.map(Path::to_path_buf),
        view: Some(view),
        skin: Some(SkinId::ArchivePaper),
    };
    let mut h = Harness::builder()
        .with_size([1440.0, 900.0])
        .build_eframe(move |cc| App::new(&cc.egui_ctx, start));
    h.run_steps(3);
    h
}

fn act(h: &mut Harness<'static, App>, id: &str) {
    let ctx = h.ctx.clone();
    h.state_mut().act(&ctx, id);
    h.run_steps(4);
}

/// Types at the end of the chapter that is shown.
fn write(h: &mut Harness<'static, App>, text: &str) {
    let end = h.state().desk.text().len();
    h.state_mut().desk.go_to(end..end);
    h.run_steps(2);
    h.event(Event::Text(text.into()));
    h.run_steps(2);
}

fn save(h: &mut Harness<'static, App>) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::S);
    h.run_steps(3);
}

#[test]
fn every_view_draws_in_light_and_dark() {
    let dir = project();
    for view in View::ALL {
        for with in [None, Some(dir.as_path())] {
            let mut h = window(with, view);
            assert!(h.state().view == view);
            act(&mut h, "view.daylight");
        }
    }
}

#[test]
fn typed_text_is_saved_and_the_old_version_kept() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    write(&mut h, "New words.");
    assert!(h.state().desk.unsaved());
    assert_eq!(on_disk(&dir), TEXT);
    save(&mut h);
    assert_eq!(on_disk(&dir), format!("{TEXT}New words."));
    assert!(!h.state().desk.unsaved());
    assert_eq!(h.state().desk.versions.len(), 1);

    // The version taken back is text on the desk, not a write to the disk.
    let old = h.state().desk.versions[0].clone();
    let text = h
        .state()
        .sh
        .project
        .as_ref()
        .unwrap()
        .read_version(&old)
        .unwrap();
    assert_eq!(text, TEXT);
}

#[test]
fn a_file_changed_elsewhere_is_not_overwritten() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    write(&mut h, "Mine.");
    std::fs::write(dir.join("chapters").join(FILE), "# One\n\nTheirs.\n").unwrap();
    save(&mut h);
    assert_eq!(on_disk(&dir), "# One\n\nTheirs.\n");
    h.get_by_label("Save mine as a new chapter").click();
    h.run_steps(4);
    assert_eq!(on_disk(&dir), "# One\n\nTheirs.\n");
    assert!(h.state().desk.text().ends_with("Mine."));
    assert!(!h.state().desk.unsaved());
    assert_eq!(h.state().desk.counts.len(), 2);
}

#[test]
fn quitting_asks_about_unsaved_text() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    write(&mut h, "Not saved.");
    act(&mut h, "file.quit");
    assert!(!h.state().may_close);
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    assert!(h.state().desk.unsaved());
    act(&mut h, "file.quit");
    h.get_by_label("Save and go on").click();
    h.run_steps(3);
    assert!(h.state().may_close);
    assert!(on_disk(&dir).ends_with("Not saved."));
}

#[test]
fn text_from_a_crash_comes_back() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    write(&mut h, "Lost?");
    std::thread::sleep(std::time::Duration::from_millis(450));
    h.run_steps(2);
    // The window goes away without saving, as in a crash.
    drop(h);
    let mut h = window(Some(&dir), View::Desk);
    assert_eq!(h.state().desk.text(), TEXT);
    h.get_by_label("Bring the unsaved text back").click();
    h.run_steps(3);
    assert!(h.state().desk.text().ends_with("Lost?"));
}

#[test]
fn undo_from_the_menu_reaches_the_text() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    write(&mut h, "Oops.");
    assert!(h.state().desk.text().ends_with("Oops."));
    act(&mut h, "edit.undo");
    assert_eq!(h.state().desk.text(), TEXT);
}

#[test]
fn f8_walks_through_the_findings() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    let shown = |h: &Harness<'static, App>| {
        let d = &h.state().desk;
        d.selected.map(|i| d.report.findings[i].text.clone())
    };
    assert_eq!(shown(&h), None);
    h.key_press(Key::F8);
    h.run_steps(3);
    let first = shown(&h);
    assert_eq!(first.as_deref(), Some("delve"));
    h.key_press(Key::F8);
    h.run_steps(3);
    assert!(shown(&h).is_some() && shown(&h) != first);
}

#[test]
fn find_and_replace_changes_only_what_was_found() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    act(&mut h, "edit.find");
    h.event(Event::Text("DELVE".into()));
    h.run_steps(2);
    h.get_by_label("1 found");
    h.get_by_label("Replace all").click();
    h.run_steps(3);
    assert_eq!(h.state().desk.text(), TEXT.replace("delve", ""));
}

#[test]
fn the_palette_finds_and_runs_a_command() {
    let mut h = window(None, View::Desk);
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run_steps(3);
    h.event(Event::Text("corkb".into()));
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert!(h.state().view == View::Board);
    assert!(!h.state().palette.open);
}

#[test]
fn preferences_offer_only_what_the_program_does() {
    let mut h = window(None, View::Desk);
    act(&mut h, "edit.preferences");
    h.get_by_label("Theme");
    assert!(h.query_by_label_contains("ackdrop").is_none());
}

#[test]
fn every_menu_command_is_known() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    let app = h.state();
    let menus = menus::build(&app.sh, &app.skins, app.view, false);
    let ids: Vec<String> = menu::leaves(&menus)
        .into_iter()
        .filter_map(|i| match &i.kind {
            menu::Kind::Action(id) => Some(id.clone()),
            _ => None,
        })
        // These open a window of Windows itself.
        .filter(|id| !["file.open", "file.export", "file.reveal"].contains(&id.as_str()))
        .collect();
    assert!(ids.len() > 60, "only {} commands", ids.len());
    for id in ids {
        act(&mut h, &id);
        let status = &h.state().sh.status.0;
        assert!(!status.contains("Unknown command"), "{status}");
        h.key_press(Key::Escape);
        h.run_steps(2);
    }
}

#[test]
fn cards_are_saved_with_the_project() {
    let dir = project();
    let mut h = window(Some(&dir), View::Board);
    h.get_by_label("Add a card").click();
    h.run_steps(4);
    let again = Project::open(&dir, &data_dir()).unwrap();
    assert_eq!(again.meta.scenes.len(), 1);

    act(&mut h, "beats.thriller");
    assert!(h.state().sh.scenes().len() > 1);
    h.get_by_label("Bring the old cards back").click();
    h.run_steps(4);
    let again = Project::open(&dir, &data_dir()).unwrap();
    assert_eq!(again.meta.scenes.len(), 1);
}

#[test]
fn a_model_answer_is_shown_and_kept_out_of_the_text() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    let app = h.state_mut();
    let done = crate::jobs::Done {
        title: "Draft by a test".into(),
        result: Ok("Machine words.".into()),
    };
    app.desk.take(done, &mut app.sh);
    h.run_steps(3);
    assert_eq!(h.state().desk.text(), TEXT);
    h.get_by_label("Append here").click();
    h.run_steps(3);
    assert!(h.state().desk.text().ends_with("Machine words.\n"));
    assert_eq!(on_disk(&dir), TEXT);
}

/// Needs the model set up in `~/.craft/ai_config.json`. Run it before a release:
/// `cargo test -p writercraft-app live_model -- --ignored --nocapture`
#[test]
#[ignore = "asks a real language model"]
fn live_model_writes_a_draft_and_can_be_stopped() {
    fn until(h: &mut Harness<'static, App>, what: &str, ready: impl Fn(&App) -> bool) {
        let start = std::time::Instant::now();
        while !ready(h.state()) {
            assert!(start.elapsed().as_secs() < 300, "waited too long: {what}");
            std::thread::sleep(std::time::Duration::from_millis(100));
            h.run_steps(1);
        }
        println!("{what}: {:.1} s", start.elapsed().as_secs_f32());
        h.run_steps(3);
    }
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    act(&mut h, "pane.draft");
    h.state_mut().sh.jobs.check_model();
    assert!(h.state().sh.jobs.model.local, "not a local model");
    until(&mut h, "model found", |a| {
        a.sh.jobs.model.ready == Some(true)
    });
    h.get_by_role_and_label(
        egui::accesskit::Role::MultilineTextInput,
        "What happens or what is argued",
    )
    .click();
    h.run_steps(2);
    h.event(Event::Text(
        "She finds a wet coat in the hall. It is not her father's.".into(),
    ));
    h.run_steps(2);

    h.get_by_label("Write a rough draft").click();
    h.run_steps(3);
    assert!(h.state().sh.jobs.running().is_some());
    until(&mut h, "draft", |a| a.sh.jobs.running().is_none());
    h.get_by_label("Append here").click();
    h.run_steps(3);
    let text = h.state().desk.text().to_string();
    let draft = text.strip_prefix(TEXT).unwrap();
    println!("{draft}");
    assert!(draft.split_whitespace().count() > 50);
    assert_eq!(on_disk(&dir), TEXT, "nothing is saved without asking");

    h.get_by_label("Write a rough draft").click();
    h.run_steps(3);
    std::thread::sleep(std::time::Duration::from_secs(2));
    h.get_by_label("Stop").click();
    until(&mut h, "stopped", |a| a.sh.jobs.running().is_none());
}
