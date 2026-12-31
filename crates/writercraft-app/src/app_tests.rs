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

fn field(h: &mut Harness<'static, App>, name: &str, typed: &[&str]) {
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, name)
        .click();
    h.run_steps(2);
    h.key_press(Key::End);
    h.run_steps(2);
    for part in typed {
        h.event(Event::Text((*part).into()));
        h.run_steps(2);
    }
}

/// "Who knows what" with the sample story, saved to a file, and one change that is not saved.
fn changed_story() -> (Harness<'static, App>, PathBuf) {
    let path = project().join("story.json");
    let sample = writercraft_core::epistemic_matrix::EpistemicGraph::sample();
    std::fs::write(&path, serde_json::to_string(&sample).unwrap()).unwrap();
    let mut h = window(None, View::Board);
    h.get_by_label("Who knows what").click();
    h.run_steps(3);
    let app = h.state_mut();
    app.board.knowledge.read(&mut app.sh, path.clone());
    h.run_steps(3);
    field(&mut h, "Summary for FACT-02-PEN", &[" NEW"]);
    assert!(h.state().board.knowledge.unsaved());
    (h, path)
}

fn has_the_change(h: &Harness<'static, App>) -> bool {
    let facts = &h.state().board.knowledge.graph.facts;
    facts
        .get("FACT-02-PEN")
        .is_some_and(|f| f.summary.ends_with(" NEW"))
}

#[test]
fn quitting_asks_about_an_unsaved_story() {
    let (mut h, path) = changed_story();
    act(&mut h, "file.quit");
    assert!(!h.state().may_close, "quit without asking");
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    assert!(has_the_change(&h) && !h.state().may_close);
    act(&mut h, "file.quit");
    // The first "Save" is the button above the story, behind the question.
    h.get_all_by_label("Save").last().unwrap().click();
    h.run_steps(4);
    assert!(h.state().may_close);
    assert!(std::fs::read_to_string(path).unwrap().contains(" NEW"));
}

#[test]
fn a_story_can_be_left_unsaved_on_purpose() {
    let (mut h, path) = changed_story();
    act(&mut h, "file.quit");
    h.get_by_label("Quit without saving").click();
    h.run_steps(4);
    assert!(h.state().may_close);
    assert!(!std::fs::read_to_string(path).unwrap().contains(" NEW"));
}

#[test]
fn another_story_does_not_replace_an_unsaved_one_unasked() {
    for button in ["New empty story", "Load sample", "Open story file..."] {
        let (mut h, path) = changed_story();
        // The last one would open a window of Windows itself if it did not ask.
        if button.starts_with("Open") {
            let app = h.state_mut();
            app.board
                .knowledge
                .ask(&mut app.sh, crate::views::knowledge::Then::Open);
        } else {
            h.get_by_label(button).click();
        }
        h.run_steps(3);
        assert!(has_the_change(&h), "{button} threw the change away");
        h.get_by_label("Cancel").click();
        h.run_steps(3);
        assert!(has_the_change(&h) && h.state().board.knowledge.unsaved());
        if button.starts_with("Open") {
            continue;
        }
        h.get_by_label(button).click();
        h.run_steps(3);
        h.get_by_label("Discard the changes").click();
        h.run_steps(3);
        assert!(!has_the_change(&h), "{button} did nothing");
        assert!(!h.state().board.knowledge.unsaved());
        assert!(!std::fs::read_to_string(path).unwrap().contains(" NEW"));
    }
}

#[test]
fn ctrl_s_saves_the_story_that_is_on_screen() {
    let (mut h, path) = changed_story();
    save(&mut h);
    assert!(std::fs::read_to_string(path).unwrap().contains(" NEW"));
    assert!(!h.state().board.knowledge.unsaved());
}

#[test]
fn a_person_can_be_typed_into_a_scene() {
    let (mut h, _) = changed_story();
    h.get_by_label_contains("SCENE-01 (told").click();
    h.run_steps(20);
    field(&mut h, "Present in SCENE-01", &[",", " ", "Eva"]);
    let scene = &h.state().board.knowledge.graph.scenes[0];
    assert_eq!(scene.present_characters, ["Marta", "Tomas", "Eva"]);
}

#[test]
fn a_new_fact_does_not_overwrite_another() {
    let (mut h, _) = changed_story();
    field(&mut h, "New fact id", &["FACT-02-PEN"]);
    field(&mut h, "New fact summary", &["Something else"]);
    h.get_by_label("Add fact").click();
    h.run_steps(3);
    assert!(has_the_change(&h));
    h.get_by_label_contains("FACT-02-PEN is taken");
    field(&mut h, "New fact id", &["-2"]);
    h.get_by_label("Add fact").click();
    h.run_steps(3);
    assert_eq!(h.state().board.knowledge.graph.facts.len(), 4);
}

#[test]
fn a_model_answer_is_shown_and_kept_out_of_the_text() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    let app = h.state_mut();
    let done = crate::jobs::Done {
        title: "Draft by a test".into(),
        result: Ok("Machine words.".into()),
        note: "Short sentences in a row were joined in 2 places.".into(),
    };
    app.desk.take(done, &mut app.sh);
    h.run_steps(3);
    h.get_by_label_contains("joined in 2 places");
    assert_eq!(h.state().desk.text(), TEXT);
    h.get_by_label("Append here").click();
    h.run_steps(3);
    assert!(h.state().desk.text().ends_with("Machine words.\n"));
    assert_eq!(on_disk(&dir), TEXT);
}

fn answer(h: &mut Harness<'static, App>, title: &str, text: &str) {
    let app = h.state_mut();
    let done = crate::jobs::Done {
        title: title.into(),
        result: Ok(text.into()),
        note: String::new(),
    };
    app.desk.take(done, &mut app.sh);
    h.run_steps(3);
}

/// A project whose second chapter has a title and no text yet.
fn empty_chapter() -> (Harness<'static, App>, PathBuf) {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    let app = h.state_mut();
    app.desk.add_chapter(&mut app.sh, "The light stops", "");
    h.run_steps(3);
    (h, dir)
}

#[test]
fn an_empty_chapter_opens_the_writing_help() {
    let (mut h, _) = empty_chapter();
    h.get_by_label("Give me three ideas");
    let app = h.state_mut();
    let prompt = app.desk.prompt(&app.sh);
    assert!(prompt.contains("Write the chapter \"The light stops\""));
    // It follows the chapter before it, not itself.
    let last = TEXT.trim().lines().last().unwrap();
    assert!(prompt.contains(last), "{prompt}");
}

#[test]
fn suggestions_and_ideas_become_notes() {
    let (mut h, _) = empty_chapter();
    h.get_by_label("Suggest events").click();
    h.run_steps(3);
    h.get_by_label("A vengeful ghost appears").click();
    h.run_steps(3);
    h.key_press(Key::Escape);
    h.run_steps(3);
    h.get_by_label("Suggest moods").click();
    h.run_steps(3);
    h.get_by_label("deadly threat").click();
    h.run_steps(3);
    h.key_press(Key::Escape);
    h.run_steps(3);
    answer(
        &mut h,
        "Ideas by a test",
        "1. The lamp dies.\n2. A coat drips.\n",
    );
    h.get_all_by_label("Use this").last().unwrap().click();
    h.run_steps(3);
    let app = h.state_mut();
    let prompt = app.desk.prompt(&app.sh);
    for want in [
        "- A vengeful ghost appears\n",
        "deadly threat",
        "- A coat drips.\n",
    ] {
        assert!(prompt.contains(want), "{want} is not in {prompt}");
    }
    assert!(!prompt.contains("The lamp dies."));
}

fn prompt(h: &mut Harness<'static, App>) -> String {
    let app = h.state_mut();
    app.desk.prompt(&app.sh)
}

fn note(h: &mut Harness<'static, App>, name: &str, text: &str) {
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, name)
        .click();
    h.run_steps(2);
    h.event(Event::Text(text.into()));
    h.run_steps(2);
}

#[test]
fn a_chapter_is_compared_with_the_classics() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    act(&mut h, "pane.compare");
    // The sample chapter is shorter than a comparison needs.
    assert_eq!(h.state().desk.compare.result, Some(None));
    h.get_by_label("A comparison needs at least 300 words of prose on both sides.");
    h.get_by_label("Questions for you").click();
    h.run_steps(10);
    h.get_by_label_contains("What in it could only come from you");

    let page = "She crossed the room like a ghost. She smelled the salt in the cold air.\n\n";
    let app = h.state_mut();
    app.desk.set_text(page.repeat(40));
    std::thread::sleep(std::time::Duration::from_millis(700));
    h.run_steps(5);
    let all = h.state().desk.compare.result.clone().unwrap().unwrap();
    assert!(all.outside() >= 4, "{all:?}");
    h.get_by_label("Different first words");

    let app = h.state_mut();
    app.desk.compare.with = Some("joyce-araby");
    app.desk.compare.result = None;
    h.run_steps(3);
    let one = h.state().desk.compare.result.clone().unwrap().unwrap();
    assert_eq!(one.reference, "Araby by James Joyce");
    assert_ne!(one.rows, all.rows);

    let app = h.state_mut();
    app.desk.compare.own = Some(("mine.md".into(), page.repeat(40)));
    app.desk.compare.result = None;
    h.run_steps(3);
    let own = h.state().desk.compare.result.clone().unwrap().unwrap();
    assert_eq!((own.reference.as_str(), own.outside()), ("mine.md", 0));
}

#[test]
fn notes_stay_with_their_chapter() {
    let (mut h, dir) = empty_chapter();
    note(&mut h, "Mood and tone", "slow dread");
    note(&mut h, "The point of the chapter", "Nobody is coming.");
    // Another chapter has notes of its own.
    let app = h.state_mut();
    app.desk.show_chapter(&mut app.sh, FILE);
    act(&mut h, "pane.draft");
    assert!(!prompt(&mut h).contains("slow dread"));
    note(&mut h, "Mood and tone", "comic panic");
    let app = h.state_mut();
    app.desk.show_chapter(&mut app.sh, "02-the-light-stops.md");
    h.run_steps(3);
    let back = prompt(&mut h);
    assert!(back.contains("slow dread") && back.contains("Nobody is coming."));
    assert!(!back.contains("comic panic"));

    // Quitting right after typing keeps the notes and asks nothing: the text has not changed.
    act(&mut h, "file.quit");
    assert!(h.state().may_close);
    assert_eq!(on_disk(&dir), TEXT);
    let mut h = window(Some(&dir), View::Desk);
    act(&mut h, "pane.draft");
    assert!(prompt(&mut h).contains("comic panic"));
    let app = h.state_mut();
    app.desk.show_chapter(&mut app.sh, "02-the-light-stops.md");
    h.run_steps(3);
    assert!(prompt(&mut h).contains("slow dread"));
}

#[test]
fn notes_are_written_when_typing_stops() {
    let (mut h, dir) = empty_chapter();
    note(&mut h, "Mood and tone", "slow dread");
    std::thread::sleep(std::time::Duration::from_millis(1200));
    h.run_steps(3);
    let meta = Project::open(&dir, &data_dir()).unwrap().meta;
    assert_eq!(meta.notes["02-the-light-stops.md"].mood, "slow dread");
    assert_eq!(meta.notes.len(), 1, "no entry for a chapter without notes");
}

#[test]
fn notes_for_the_next_chapter_go_with_it() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    act(&mut h, "pane.draft");
    note(&mut h, "Mood and tone", "slow dread");
    let app = h.state_mut();
    app.desk.add_chapter(&mut app.sh, "The light stops", "");
    h.run_steps(3);
    assert!(prompt(&mut h).contains("slow dread"));
    let app = h.state_mut();
    app.desk.show_chapter(&mut app.sh, FILE);
    h.run_steps(3);
    assert!(!prompt(&mut h).contains("slow dread"));
}

#[test]
fn a_draft_goes_into_the_empty_chapter() {
    let (mut h, dir) = empty_chapter();
    answer(
        &mut h,
        "Draft by a test",
        "# Some title\n\nThe lamp went out.",
    );
    h.get_by_label("Put it in this chapter").click();
    h.run_steps(3);
    assert_eq!(
        h.state().desk.text(),
        "# The light stops\n\nThe lamp went out.\n"
    );
    assert_eq!(on_disk(&dir), TEXT);
}

#[test]
fn a_long_draft_comes_into_view() {
    let (mut h, _) = empty_chapter();
    let long = "The lamp went out over the water.\n\n".repeat(60);
    answer(
        &mut h,
        "Ideas by a test",
        "1. The lamp dies.\n2. A coat drips.\n",
    );
    answer(&mut h, "Draft by a test", &long);
    h.run_steps(20);
    let button = h.get_by_label("Put it in this chapter");
    assert!(button.rect().bottom() < 880.0, "{:?}", button.rect());
    button.click();
    h.run_steps(3);
    assert_eq!(h.state().desk.text().matches("lamp").count(), 60);
}

#[test]
fn a_chapter_with_text_can_be_gone_on_with() {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    act(&mut h, "pane.draft");
    let app = h.state_mut();
    assert!(app.desk.prompt(&app.sh).contains("Write the next chapter"));
    h.get_by_label("Go on with this one").click();
    h.run_steps(3);
    let app = h.state_mut();
    assert!(app.desk.prompt(&app.sh).contains("Go on with the chapter"));
}

/// Needs the model set up in `~/.craft/ai_config.json`. Run it before a release:
/// `cargo test -p writercraft-app live_model -- --ignored --nocapture`
#[test]
#[ignore = "asks a real language model"]
fn live_model_helps_with_an_empty_chapter() {
    let mut h = window(None, View::Desk);
    act(&mut h, "file.sample");
    let app = h.state_mut();
    app.desk.add_chapter(&mut app.sh, "The light stops", "");
    app.sh.jobs.check_model();
    h.run_steps(3);
    assert!(h.state().sh.jobs.model.local, "not a local model");
    until(&mut h, "model found", |a| {
        a.sh.jobs.model.ready == Some(true)
    });
    for (menu, pick) in [
        ("Suggest events", "A vengeful ghost appears"),
        ("Suggest moods", "deadly threat"),
    ] {
        h.get_by_label(menu).click();
        h.run_steps(3);
        h.get_by_label(pick).click();
        h.run_steps(3);
    }
    h.get_by_label("Give me three ideas").click();
    h.run_steps(3);
    until(&mut h, "ideas", |a| a.sh.jobs.running().is_none());
    h.run_steps(20);
    assert_eq!(h.get_all_by_label("Use this").count(), 3);
    h.get_all_by_label("Use this").next().unwrap().click();
    h.run_steps(3);
    let app = h.state_mut();
    println!("{}\n", app.desk.prompt(&app.sh));
    h.get_by_label("Write a rough draft").click();
    h.run_steps(3);
    until(&mut h, "draft", |a| a.sh.jobs.running().is_none());
    h.run_steps(20);
    h.get_by_label("Put it in this chapter").click();
    h.run_steps(3);
    let text = h.state().desk.text();
    println!("{text}");
    assert!(text.starts_with("# The light stops\n\n"));
    assert_eq!(text.matches("\n# ").count(), 0, "a second title");
    assert!(text.split_whitespace().count() > 100);
    // A tense scene used to come out at ten words a sentence, a quarter of them under six.
    let report = writercraft_core::revision::revise(text);
    println!("{:.1} words a sentence", report.mean_sentence);
    assert!(report.mean_sentence > 12.0, "choppy");
    let runs = |f: &&writercraft_core::revision::Finding| {
        f.kind == writercraft_core::revision::FindingKind::Staccato
    };
    let left: Vec<_> = report.findings.iter().filter(runs).collect();
    println!("staccato left: {left:?}");
    assert!(left.len() <= 1, "short sentences in a row");
}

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

/// Like the one above, for the chapter after this one.
#[test]
#[ignore = "asks a real language model"]
fn live_model_writes_a_draft_and_can_be_stopped() {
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
    h.run_steps(20);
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

/// The library list arrives from a background search, so it is put in place here.
#[test]
fn the_calibre_view_with_a_library_names_every_control() {
    let mut h = window(None, View::Calibre);
    h.state_mut().calibre.libraries =
        crate::shared::Load::Ready(vec![writercraft_core::calibre::CalibreLibraryInfo {
            name: "Test".into(),
            path: root().join("no-library").display().to_string(),
            total_books: 3,
            exists: false,
        }]);
    h.run_steps(4);
    h.get_by_label("Calibre library");
}

/// The chapter with advice on its two sentences: an edit for the first, none for the second.
fn with_advice() -> (Harness<'static, App>, PathBuf) {
    let dir = project();
    let mut h = window(Some(&dir), View::Desk);
    let findings = &h.state().desk.report.findings;
    let passages = writercraft_core::advice::passages(TEXT, findings);
    let edits = [Some("He began to dig.".to_string()), None];
    assert_eq!(passages.len(), edits.len());
    for (passage, edit) in passages.into_iter().zip(edits) {
        h.state_mut().desk.advised(crate::jobs::Advised {
            chapter: FILE.into(),
            advice: writercraft_core::advice::Advice {
                passage,
                reason: "A worn word.".into(),
                edit,
                refused: None,
            },
        });
    }
    h.run_steps(3);
    (h, dir)
}

#[test]
fn an_edit_is_taken_only_with_a_click_and_can_be_undone() {
    let (mut h, dir) = with_advice();
    assert_eq!(h.state().desk.text(), TEXT);
    h.get_by_label("He began to dig.");
    h.get_by_label("Accept").click();
    h.run_steps(4);
    let new = TEXT.replace("delve", "dig");
    assert_eq!(h.state().desk.text(), new);
    assert_eq!(on_disk(&dir), TEXT, "nothing is saved without asking");
    assert!(h.query_by_label("Accept").is_none());
    act(&mut h, "edit.undo");
    assert_eq!(h.state().desk.text(), TEXT);
}

#[test]
fn a_refused_edit_leaves_the_text_and_is_not_asked_about_again() {
    let (mut h, _) = with_advice();
    h.state_mut().sh.jobs.model.ready = Some(true);
    h.run_steps(2);
    h.get_by_label("Refuse").click();
    h.run_steps(3);
    assert_eq!(h.state().desk.text(), TEXT);
    h.get_by_label("The model would leave it as it is.");
    h.get_by_label("Clear").click();
    h.run_steps(3);
    assert!(h.state().desk.advice.list.is_empty());
    h.get_by_label("Ask about all 0");
}

#[test]
fn advice_on_a_changed_passage_cannot_be_taken() {
    let (mut h, _) = with_advice();
    let app = h.state_mut();
    app.desk.set_text(TEXT.replace("began to delve", "delved"));
    h.run_steps(3);
    h.get_by_label("You have changed this passage since.");
    assert!(h.query_by_label("Accept").is_none());
    // Advice that comes after its passage has gone is dropped.
    let late = h.state_mut().desk.advice.list.remove(0);
    let left = h.state().desk.advice.list.len();
    h.state_mut().desk.advised(late);
    assert_eq!(h.state().desk.advice.list.len(), left);
}

#[test]
#[ignore = "asks a real language model"]
fn live_model_advises_on_marked_passages() {
    let mut h = window(None, View::Desk);
    act(&mut h, "file.sample");
    act(&mut h, "pane.revise");
    h.state_mut().sh.jobs.check_model();
    assert!(h.state().sh.jobs.model.local, "not a local model");
    until(&mut h, "model found", |a| {
        a.sh.jobs.model.ready == Some(true)
    });
    let before = h.state().desk.text().to_string();
    h.get_by_label_contains("Ask about all").click();
    h.run_steps(3);
    until(&mut h, "first advice", |a| !a.desk.advice.list.is_empty());
    assert!(h.state().sh.jobs.running().is_some(), "it comes one by one");
    until(&mut h, "advice", |a| a.sh.jobs.running().is_none());
    println!("{}", h.state().sh.status.0);
    let list = &h.state().desk.advice.list;
    for a in list.iter().map(|l| &l.advice) {
        println!(
            "- {}\n  {}\n  {:?} {:?}",
            a.passage.text, a.reason, a.edit, a.refused
        );
    }
    let edits = list.iter().filter(|l| l.advice.edit.is_some()).count();
    assert!(
        edits >= 3 && edits < list.len(),
        "{edits} of {}",
        list.len()
    );
    assert_eq!(h.state().desk.text(), before);
    let marks = h.state().desk.report.findings.len();
    for _ in 0..3 {
        h.get_all_by_label("Accept").next().unwrap().click();
        h.run_steps(3);
    }
    std::thread::sleep(std::time::Duration::from_millis(500));
    h.run_steps(5);
    assert_ne!(h.state().desk.text(), before);
    assert!(h.state().desk.report.findings.len() < marks);
}
