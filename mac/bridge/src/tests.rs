use super::*;
use cartlift::engine::fixture::{self, DLC, Folder, GAME, TitleSpec};
use std::time::Duration;

const ALL: Parts = Parts { exefs: true, romfs: true, control: true, dlc: true };

struct App {
    folder: Folder,
    core: Arc<Core>,
}

/// Cartlift with keys, whose results go below `folder`.
fn app(name: &str, language: &str) -> App {
    let folder = fixture::folder(name);
    let keys = folder.write("prod.keys", fixture::prod_keys_text());
    let core = Core::new(Some(text(&folder.join("settings.json"))), language.into());
    core.set_keys(Some(text(&keys)), None);
    for (page, name) in [(Page::Extract, "extracted"), (Page::Convert, "converted"), (Page::Firmware, "patched")] {
        core.set_folder(page, text(&folder.join(name)));
    }
    App { folder, core }
}

fn text(path: &std::path::Path) -> String {
    // With the slashes of this system, wherever the parts come from.
    path.components().collect::<PathBuf>().display().to_string()
}

impl App {
    fn scan(&self, files: &[&PathBuf]) -> Vec<Arc<ScannedFile>> {
        files.iter().map(|file| self.core.scan(text(file))).collect()
    }

    fn game(&self) -> PathBuf {
        self.folder.write("Game.nsp", fixture::pfs0(&TitleSpec::game().files()))
    }
}

fn wait(job: &RunningJob) -> JobEnd {
    for _ in 0..4000 {
        if let Some(end) = job.progress().end {
            return end;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the job doesn't end");
}

#[test]
fn a_game_in_two_files_is_one_card_in_the_language_of_the_user() {
    let app = app("bridge-card", "de-AT");
    let game = app.game();
    let update = TitleSpec::update(&TitleSpec::game(), 0x10000, &[("/hello.txt", b"new")]);
    let dlc = TitleSpec::dlc(DLC, 0, &[("/dlc.bin", b"more")]);
    let other = app.folder.write("Rest.nsp", fixture::pfs0(&fixture::joined(&[&update, &dlc])));
    let broken = app.folder.write("Broken.nsp", "x");
    let games = app.core.games(app.scan(&[&game, &other, &broken]), ALL);
    assert_eq!(games.cards.len(), 1);
    let card = &games.cards[0];
    assert_eq!((card.id.as_str(), card.name.as_deref()), (format!("{GAME:016X}").as_str(), Some("Test Game")));
    assert!(card.icon.is_some() || card.version.is_some());
    let rows: Vec<_> = card.rows.iter().map(|row| (row.label.as_str(), row.place.as_str())).collect();
    assert_eq!((rows[0], rows.len()), (("Spiel", "Game.nsp"), 3));
    assert!(rows[1].0.starts_with("Update") && rows[1].1 == "Rest.nsp");
    assert_eq!(rows[2], ("1 DLC", "in derselben Datei"));
    assert_eq!((games.others.len(), games.others[0].name.as_str(), games.others[0].note.tone), (1, "Broken.nsp", Tone::Bad));
    assert!(games.parts.iter().all(|part| part.is_possible) && games.has_work && games.needed.is_some());
    let nothing = Parts { exefs: false, romfs: false, control: false, dlc: false };
    assert!(!app.core.games(app.scan(&[&game]), nothing).has_work);
    let without_dlc = app.core.games(app.scan(&[&game]), ALL);
    assert!(!without_dlc.parts[3].is_possible && without_dlc.has_work);
}

#[test]
fn files_are_known_once_and_folders_are_opened_only_for_extracting() {
    let app = app("bridge-new", "en");
    let (game, note) = (app.folder.write("in/Game.nsp", "x"), app.folder.write("in/notes.txt", "x"));
    let folder = text(note.parent().unwrap());
    let new = |known: Vec<String>, added, opens| app.core.new_files(known, added, opens);
    assert_eq!(new(vec![], vec![folder.clone()], true), [text(&game)]);
    assert_eq!(new(vec![], vec![folder.clone()], false), std::slice::from_ref(&folder));
    assert!(new(vec![text(&game)], vec![folder, text(&game)], true).is_empty());
}

#[test]
fn a_job_ends_with_something_to_show() {
    let app = app("bridge-job", "en");
    let job = app.core.start_extract(app.scan(&[&app.game()]), ALL);
    let end = wait(&job);
    assert_eq!(end.note, Note { tone: Tone::Good, text: "Done".into() });
    let game = app.folder.join(format!("extracted/{GAME:016X}"));
    assert_eq!(end.show.as_deref(), Some(text(&game).as_str()));
    assert!(game.join("romfs/hello.txt").is_file());
    let progress = job.progress();
    assert_eq!((progress.fraction, progress.log_length as usize), (1.0, job.log(0).len()));
    assert!(job.log(progress.log_length).is_empty() && job.log(9999).is_empty());
}

#[test]
fn each_file_has_its_own_end() {
    let app = app("bridge-convert", "en");
    let (game, broken) = (app.game(), app.folder.write("Broken.nsp", "x"));
    let work =
        |files: &[&PathBuf]| FileWork::Convert { files: files.iter().map(|file| text(file)).collect(), target: Target::Nsz, level: 200 };
    let states = app.core.preview(work(&[&game, &broken]));
    assert_eq!((states[0].fits, states[0].note.text.as_str(), states[1].fits), (true, "Becomes Game.nsz", false));
    assert_eq!(states[0].again, None);
    let end = wait(&app.core.start_files(work(&[&game, &broken])));
    assert_eq!(end.note.tone, Tone::Warning);
    assert_eq!(end.files.iter().map(|file| file.note.tone).collect::<Vec<_>>(), [Tone::Good, Tone::Bad]);
    assert!(app.folder.join("converted/Game.nsz").is_file());
    let after = &app.core.preview(work(&[&game]))[0];
    assert_eq!((after.note.tone, after.again.as_deref()), (Tone::Warning, Some("The next start replaces Game.nsz")));
}

#[test]
fn a_cancelled_job_leaves_nothing_behind() {
    let app = app("bridge-cancel", "es");
    let job = app.core.start_files(FileWork::Convert { files: vec![text(&app.game())], target: Target::Nsz, level: 22 });
    job.cancel();
    assert!(job.progress().is_cancelling);
    wait(&job);
    assert!(app.folder.names().iter().all(|name| !name.contains("~cartlift")), "{:?}", app.folder.names());
}

#[test]
fn keys_are_explained_and_never_shown() {
    let app = app("bridge-keys", "en");
    let state = app.core.read_keys();
    assert_eq!((state.prod.note.tone, state.prod.note.text.as_str()), (Tone::Good, "Works for games up to firmware 12.1.0"));
    assert_eq!((state.firmwares[0].name.as_str(), state.trouble), ("12.1.0", None));
    let gone = app.core.set_keys(Some(text(&app.folder.join("gone.keys"))), None);
    assert_eq!((gone.prod.note.tone, gone.trouble.as_deref()), (Tone::Bad, Some("This file isn't there any more.")));
    assert!(gone.firmwares.is_empty());
    let none = app.core.set_keys(None, None);
    assert!(none.trouble.unwrap().contains("prod.keys") && none.prod.note.tone == Tone::Neutral);
}

#[test]
fn what_only_other_systems_have_in_the_settings_stays() {
    let folder = fixture::folder("bridge-settings");
    let file = folder.write("settings.json", r#"{"language":"japanese","appearance":"dark"}"#);
    let core = Core::new(Some(text(&file)), "fr".into());
    assert_eq!(core.labels().extract, "Extraire");
    core.set_folder(Page::Extract, text(&folder));
    let written = std::fs::read_to_string(file).unwrap();
    assert!(written.contains("japanese") && written.contains("dark"));
}
