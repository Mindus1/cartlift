//! The window as a user works with it, without a screen.

use super::*;
use crate::engine::fixture::{self, DLC, Folder, GAME, TitleSpec};
use crate::settings::Settings;
use crate::texts::Language;
use crate::update::server::{Answer, Server, Signer};
use gpui_kit::base::Root;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt};
use gpui_kit::{ElementId, FileDropEvent, PlatformInput, Point, Role, ScrollDelta, TestAppContext, WindowHandle, point};
use updater::State;

struct App {
    window: WindowHandle<Root>,
    shell: Entity<Shell>,
    folder: Folder,
}

/// Opens the window with keys and with output folders of its own.
fn open(name: &str, language: Language, with_keys: bool, cx: &mut TestAppContext) -> App {
    open_with(name, language, with_keys, Source::at("http://127.0.0.1:9", [0; 32]), None, cx)
}

fn open_with(name: &str, language: Language, with_keys: bool, source: Source, newest: Option<&str>, cx: &mut TestAppContext) -> App {
    let folder = fixture::folder(name);
    let keys = folder.write("prod.keys", fixture::prod_keys_text());
    let store = Store::at(folder.join("settings.json"));
    let mut settings =
        Settings { language, prod_keys: with_keys.then_some(keys), title_keys: None, motion: Motion::Off, ..Settings::default() };
    settings.folders.extracted = folder.join("extracted");
    settings.folders.converted = folder.join("converted");
    settings.folders.patched = folder.join("patched");
    settings.updates.newest = newest.map(str::to_owned);
    let program = folder.write("program/Cartlift.exe", "old");
    cx.update(|cx| init(1., cx));
    cx.executor().allow_parking();
    let mut shell = None;
    let window = cx.open_window(FIRST_SIZE, |window, cx| {
        let session = cx.new(|cx| Session::new(store, settings, cx));
        let updater = cx.new(|cx| Updater::new(session.clone(), source, Some(program), cx));
        let view = cx.new(|cx| Shell::new(session, updater, window, cx));
        shell = Some(view.clone());
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    App { window, shell: shell.unwrap(), folder }
}

impl App {
    fn draw(&self, cx: &mut TestAppContext) {
        cx.update_window(self.window.into(), |_, window, cx| window.render_frame(cx)).unwrap();
    }

    fn click(&self, id: impl Into<ElementId>, cx: &mut TestAppContext) {
        cx.update_window(self.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    /// To the end of what `id` stands on.
    fn scroll_down(&self, id: &'static str, cx: &mut TestAppContext) {
        cx.update_window(self.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.scroll(id, ScrollDelta::Pixels(point(px(0.), px(-9999.))), cx);
        })
        .unwrap();
    }

    fn go_to(&self, page: &'static str, cx: &mut TestAppContext) {
        let menu = if page == "page-settings" { "settings-menu" } else { "pages-menu" };
        let item = ElementId::NamedChild(ElementId::from(page).into(), menu.into());
        self.click(item, cx);
    }

    fn session<R>(&self, cx: &mut TestAppContext, read: impl FnOnce(&Session) -> R) -> R {
        self.shell.read_with(cx, |shell, cx| read(shell.session.read(cx)))
    }

    /// Jobs have a real thread, so this waits for real.
    fn wait_for_job(&self, cx: &mut TestAppContext) {
        for _ in 0..1000 {
            if !self.session(cx, Session::is_working) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
            cx.executor().advance_clock(Duration::from_millis(100));
            cx.run_until_parked();
        }
        panic!("the job doesn't end");
    }

    fn game(&self) -> PathBuf {
        self.folder.write("Game.nsp", fixture::pfs0(&TitleSpec::game().files()))
    }

    fn add_to_extract(&self, files: Vec<PathBuf>, cx: &mut TestAppContext) {
        let page = self.shell.read_with(cx, |shell, _| shell.extract.clone());
        page.update(cx, |page, cx| page.add(files, cx));
        cx.run_until_parked();
    }

    fn label(&self, id: &'static str, cx: &mut TestAppContext) -> Option<String> {
        cx.update_window(self.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.try_find(id).and_then(|element| element.label().map(str::to_owned))
        })
        .unwrap()
    }
}

#[gpui_kit::test]
fn a_game_is_extracted_with_a_few_clicks(cx: &mut TestAppContext) {
    let app = open("window-extract", Language::English, true, cx);
    let dlc = TitleSpec::dlc(DLC, 0, &[("/dlc.bin", b"more")]);
    let both = app.folder.write("Both.nsp", fixture::pfs0(&fixture::joined(&[&TitleSpec::game(), &dlc])));
    app.add_to_extract(vec![both.clone(), both], cx);
    app.click("start", cx);
    assert!(app.session(cx, |session| session.is_working_for(Origin::Extract)));
    app.draw(cx);
    app.wait_for_job(cx);
    app.draw(cx);
    assert!(app.session(cx, |s| matches!(s.run.as_ref().unwrap().outcome, Some(crate::engine::job::Outcome::Done))));
    let game = app.folder.join(format!("extracted/{GAME:016X}"));
    assert!(game.join("romfs/hello.txt").is_file() && game.join(format!("dlc/{DLC:016X}/dlc.bin")).is_file());
    app.click("dismiss", cx);
    assert!(app.session(cx, |session| session.run.is_none()));
}

#[gpui_kit::test]
fn a_list_that_is_worked_through_stays_as_it_is(cx: &mut TestAppContext) {
    let app = open("window-locked", Language::German, true, cx);
    let game = app.game();
    app.add_to_extract(vec![game.clone()], cx);
    app.click("start", cx);
    let page = app.shell.read_with(cx, |shell, _| shell.extract.clone());
    app.add_to_extract(vec![app.folder.write("Other.nsp", "x")], cx);
    app.click("remove-all", cx);
    assert_eq!(page.read_with(cx, |page, _| page.paths()), [game]);
    app.wait_for_job(cx);
    app.click("remove-all", cx);
    assert!(page.read_with(cx, |page, _| page.paths()).is_empty());
}

#[gpui_kit::test]
fn every_page_draws_in_every_language(cx: &mut TestAppContext) {
    let app = open("window-languages", Language::English, true, cx);
    let files = vec![app.game(), app.folder.write("Broken.nsp", "x"), app.folder.write("Some.nx", b"NXAR____")];
    app.add_to_extract(files.clone(), cx);
    let (convert, firmware) = app.shell.read_with(cx, |shell, _| (shell.convert.clone(), shell.firmware.clone()));
    convert.update(cx, |page, cx| page.add(files.clone(), cx));
    firmware.update(cx, |page, cx| page.add(files, cx));
    cx.run_until_parked();
    for size in [FIRST_SIZE, SMALLEST] {
        cx.simulate_window_resize(app.window.into(), size);
        for language in Language::ALL {
            let session = app.shell.read_with(cx, |shell, _| shell.session.clone());
            session.update(cx, |session, cx| session.change(|settings| settings.language = language, cx));
            cx.run_until_parked();
            for (page, start) in [
                ("page-extract", Some(language.texts().start_extract)),
                ("page-convert", Some(language.texts().start_convert)),
                ("page-firmware", Some(language.texts().start_lower)),
                ("page-settings", None),
            ] {
                app.go_to(page, cx);
                assert_eq!(app.label("start", cx).as_deref(), start, "{page} in {language:?}");
            }
        }
    }
}

#[gpui_kit::test]
fn converting_shows_what_became_of_each_file(cx: &mut TestAppContext) {
    let app = open("window-convert", Language::English, true, cx);
    app.go_to("page-convert", cx);
    let page = app.shell.read_with(cx, |shell, _| shell.convert.clone());
    page.update(cx, |page, cx| page.add(vec![app.game(), app.folder.write("Broken.nsp", "x")], cx));
    cx.run_until_parked();
    app.click("start", cx);
    app.wait_for_job(cx);
    app.draw(cx);
    assert!(app.folder.join("converted/Game.nsp").is_file());
    // What didn't fit wasn't part of the job, so there is no problem.
    assert!(app.session(cx, |s| matches!(s.run.as_ref().unwrap().outcome, Some(crate::engine::job::Outcome::Done))));
}

#[gpui_kit::test]
fn a_firmware_without_keys_cannot_be_chosen(cx: &mut TestAppContext) {
    let app = open("window-firmware", Language::English, true, cx);
    let page = app.shell.read_with(cx, |shell, _| shell.firmware.clone());
    let newest = page.read_with(cx, |page, _| page.offered());
    assert_eq!(newest.first().map(|firmware| firmware.generation), Some(fixture::NEWEST_GENERATION));
    let session = app.shell.read_with(cx, |shell, _| shell.session.clone());
    session.update(cx, |session, cx| session.change(|settings| settings.prod_keys = None, cx));
    cx.run_until_parked();
    assert!(page.read_with(cx, |page, _| page.offered()).is_empty());
}

#[gpui_kit::test]
fn closing_during_a_job_asks_first(cx: &mut TestAppContext) {
    let app = open("window-close", Language::English, true, cx);
    let may_close = |cx: &mut TestAppContext| {
        cx.update_window(app.window.into(), |_, window, cx| app.shell.update(cx, |shell, cx| shell.may_close(window, cx))).unwrap()
    };
    assert!(may_close(cx));
    app.add_to_extract(vec![app.game()], cx);
    app.click("start", cx);
    assert!(!may_close(cx));
    app.draw(cx);
    assert!(cx.update_window(app.window.into(), |_, window, cx| window.has_active_dialog(cx)).unwrap());
    // Asking twice doesn't open a second question.
    assert!(!may_close(cx));
    cx.update_window(app.window.into(), |_, window, cx| app.shell.update(cx, |shell, cx| shell.quit_after_job(window, cx))).unwrap();
    assert!(app.session(cx, |session| session.run.as_ref().unwrap().monitor.is_cancelled()));
    app.wait_for_job(cx);
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}

/// Only Linux has the button from GPUI Kit, which would close the window without a question.
#[cfg(target_os = "linux")]
#[gpui_kit::test]
fn the_button_in_the_title_bar_asks_too(cx: &mut TestAppContext) {
    use gpui_kit::{Decorations, Tiling};
    let app = open("window-close-button", Language::English, true, cx);
    cx.simulate_window_decorations_change(app.window.into(), Decorations::Client { tiling: Tiling::default() });
    app.add_to_extract(vec![app.game()], cx);
    app.click("start", cx);
    app.click("close", cx);
    assert_eq!(cx.windows().len(), 1);
    app.draw(cx);
    assert!(cx.update_window(app.window.into(), |_, window, cx| window.has_active_dialog(cx)).unwrap());
    app.wait_for_job(cx);
    cx.run_until_parked();
    app.click("close", cx);
    assert!(cx.windows().is_empty());
}

#[gpui_kit::test]
fn without_keys_the_page_leads_to_the_settings(cx: &mut TestAppContext) {
    let app = open("window-no-keys", Language::Japanese, false, cx);
    app.click("open-settings", cx);
    assert_eq!(app.shell.read_with(cx, |shell, _| shell.page), Page::Settings);
}

#[gpui_kit::test]
fn the_firmware_options_are_there_once(cx: &mut TestAppContext) {
    let app = open("window-once", Language::English, true, cx);
    app.go_to("page-firmware", cx);
    let page = app.shell.read_with(cx, |shell, _| shell.firmware.clone());
    page.update(cx, |page, cx| page.add(vec![app.game()], cx));
    cx.run_until_parked();
    // Looking for an ID that is there twice panics.
    assert!(app.label("lower-required", cx).is_some());
    let mut reached = Vec::new();
    for _ in 0..12 {
        cx.update_window(app.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.press("tab", cx);
            window.render_frame(cx);
            let ids = ["choose-files", "remove-all", "lower-required", "change-folder", "start"];
            reached.extend(ids.into_iter().filter(|id| window.find(*id).focused() == Some(true)));
        })
        .unwrap();
    }
    reached.dedup();
    assert!(
        ["lower-required", "choose-files", "remove-all", "change-folder", "start"].iter().all(|id| reached.contains(id)),
        "{reached:?}"
    );
}

#[gpui_kit::test]
fn a_second_start_says_what_it_replaces(cx: &mut TestAppContext) {
    let app = open("window-replaces", Language::English, true, cx);
    app.go_to("page-convert", cx);
    let list = app.shell.read_with(cx, |shell, cx| shell.convert.read(cx).list());
    list.update(cx, |list, cx| list.add(vec![app.game()], cx));
    cx.run_until_parked();
    assert_eq!(list.read_with(cx, |list, _| list.state(0)), "becomes");
    app.click("start", cx);
    assert_eq!(list.read_with(cx, |list, _| list.state(0)), "becomes");
    app.wait_for_job(cx);
    cx.run_until_parked();
    assert_eq!(list.read_with(cx, |list, _| list.state(0)), "done, replaces");
    app.draw(cx);
    app.click("start", cx);
    assert_eq!(list.read_with(cx, |list, _| list.state(0)), "replaces");
    app.wait_for_job(cx);
}

#[gpui_kit::test]
fn files_with_the_same_name_keep_their_own_reasons(cx: &mut TestAppContext) {
    let app = open("window-same-name", Language::English, true, cx);
    let list = app.shell.read_with(cx, |shell, cx| shell.convert.read(cx).list());
    let (gone, good) = (app.folder.write("one/Game.nsp", std::fs::read(app.game()).unwrap()), app.game());
    list.update(cx, |list, cx| list.add(vec![gone.clone(), good], cx));
    cx.run_until_parked();
    // It disappears after it was looked at.
    std::fs::remove_file(gone).unwrap();
    app.go_to("page-convert", cx);
    app.click("start", cx);
    app.wait_for_job(cx);
    cx.run_until_parked();
    let states = list.read_with(cx, |list, _| [list.state(0), list.state(1)]);
    assert_eq!(states, ["failed", "done, replaces"]);
}

#[gpui_kit::test]
fn what_is_removed_does_not_come_back(cx: &mut TestAppContext) {
    let app = open("window-removed", Language::English, true, cx);
    let list = app.shell.read_with(cx, |shell, cx| shell.convert.read(cx).list());
    let (first, second) = (app.game(), app.folder.write("Second.nsp", "x"));
    list.update(cx, |list, cx| list.add(vec![first], cx));
    cx.run_until_parked();
    list.update(cx, |list, cx| list.add(vec![second.clone()], cx));
    // Before the second one has arrived.
    list.update(cx, |list, cx| list.clear(cx));
    assert!(list.read_with(cx, |list, _| list.ready()).is_empty());
    cx.run_until_parked();
    assert_eq!(list.read_with(cx, |list, _| list.paths.clone()), [second]);
}

#[gpui_kit::test]
fn new_keys_during_a_job_count_afterwards(cx: &mut TestAppContext) {
    let app = open("window-late-keys", Language::English, false, cx);
    let nup = crate::engine::fixture::small_nup(&app.folder.join("Free.nup"));
    app.add_to_extract(vec![nup, app.game()], cx);
    let page = app.shell.read_with(cx, |shell, _| shell.extract.clone());
    assert_eq!(page.read_with(cx, |page, _| page.failures()), 1);
    app.click("start", cx);
    let (session, keys) = (app.shell.read_with(cx, |shell, _| shell.session.clone()), app.folder.join("prod.keys"));
    session.update(cx, |session, cx| session.change(|settings| settings.prod_keys = Some(keys), cx));
    cx.run_until_parked();
    app.wait_for_job(cx);
    cx.run_until_parked();
    assert_eq!(page.read_with(cx, |page, _| page.failures()), 0);
}

#[gpui_kit::test]
fn the_question_goes_away_with_the_job(cx: &mut TestAppContext) {
    let app = open("window-question", Language::English, true, cx);
    app.add_to_extract(vec![app.game()], cx);
    app.click("start", cx);
    cx.update_window(app.window.into(), |_, window, cx| app.shell.update(cx, |shell, cx| shell.may_close(window, cx))).unwrap();
    app.wait_for_job(cx);
    cx.run_until_parked();
    assert!(!cx.update_window(app.window.into(), |_, window, cx| window.has_active_dialog(cx)).unwrap());
}

/// A list with a package that isn't one, for every system.
fn list_of(version: &str, signer: &Signer) -> Answer {
    let file = format!(r#"{{"name":"Cartlift-x.zip","size":1,"sha256":"{}"}}"#, "00".repeat(32));
    let json = format!(r#"{{"version":"{version}","files":{{"windows-x64":{file},"linux-x64":{file}}}}}"#);
    Answer::File(signer.sign(&json))
}

impl App {
    fn updater(&self, cx: &mut TestAppContext) -> Entity<Updater> {
        self.shell.read_with(cx, |shell, _| shell.updater.clone())
    }

    /// The server has a real thread, so this waits for real.
    fn wait_for_updater(&self, cx: &mut TestAppContext) {
        let updater = self.updater(cx);
        for _ in 0..1000 {
            cx.run_until_parked();
            if !updater.read_with(cx, |updater, _| matches!(updater.state, State::Checking | State::Installing(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
            cx.executor().advance_clock(Duration::from_millis(100));
        }
        panic!("the updater doesn't end");
    }

    fn has(&self, id: &'static str, cx: &mut TestAppContext) -> bool {
        cx.update_window(self.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.try_find(id).is_some()
        })
        .unwrap()
    }
}

#[gpui_kit::test]
fn a_newer_version_is_offered_and_remembered(cx: &mut TestAppContext) {
    let (server, signer) = (Server::start(), Signer::new());
    let app = open_with("window-update", Language::English, true, Source::at(&server.address, signer.key()), None, cx);
    assert!(!app.has("install-update", cx));
    server.put("/update.txt", list_of("0.0.1", &signer));
    app.updater(cx).update(cx, |updater, cx| updater.check(false, cx));
    app.wait_for_updater(cx);
    assert!(!app.has("install-update", cx), "an older version is no update");
    server.put("/update.txt", list_of("99.0.0", &signer));
    app.go_to("page-settings", cx);
    app.scroll_down("choose-prod.keys", cx);
    app.click("check-updates", cx);
    app.wait_for_updater(cx);
    assert!(app.has("install-update", cx) && app.has("update-news", cx));
    let updates = app.session(cx, |session| session.settings.updates.clone());
    assert_eq!(updates.newest.as_deref(), Some("99.0.0"));
    assert!(updates.checked > 1_700_000_000);
}

#[gpui_kit::test]
fn a_known_update_is_offered_without_asking_again(cx: &mut TestAppContext) {
    let nobody = Source::at("http://127.0.0.1:9", [0; 32]);
    let app = open_with("window-update-known", Language::French, true, nobody, Some("99.0.0"), cx);
    assert!(app.has("install-update", cx));
}

#[gpui_kit::test]
fn only_somebody_who_asked_hears_of_trouble(cx: &mut TestAppContext) {
    let app = open("window-update-offline", Language::English, true, cx);
    let updater = app.updater(cx);
    updater.update(cx, |updater, cx| updater.check(false, cx));
    app.wait_for_updater(cx);
    assert!(updater.read_with(cx, |updater, _| matches!(updater.state, State::Idle)));
    updater.update(cx, |updater, cx| updater.check(true, cx));
    app.wait_for_updater(cx);
    assert!(updater.read_with(cx, |updater, _| matches!(updater.state, State::Failed(_))));
    assert_eq!(app.session(cx, |session| session.settings.updates.checked), 0);
}

#[gpui_kit::test]
fn jobs_and_updates_keep_out_of_each_others_way(cx: &mut TestAppContext) {
    let (server, signer) = (Server::start(), Signer::new());
    server.put("/update.txt", list_of("99.0.0", &signer));
    server.put("/v99.0.0/Cartlift-x.zip", Answer::File(b"not what was signed".into()));
    let source = Source::at(&server.address, signer.key());
    let app = open_with("window-update-job", Language::English, true, source, Some("99.0.0"), cx);
    app.add_to_extract(vec![app.game()], cx);
    app.click("start", cx);
    app.click("install-update", cx);
    assert!(app.updater(cx).read_with(cx, |updater, _| matches!(updater.state, State::Idle)), "a job is running");
    app.wait_for_job(cx);
    app.click("dismiss", cx);
    app.updater(cx).update(cx, |updater, cx| updater.install(cx));
    assert!(app.session(cx, |session| !session.may_start()), "an update is running");
    app.wait_for_updater(cx);
    // The package was refused, so everything goes on as before.
    assert!(app.has("open-downloads", cx) && app.session(cx, Session::may_start));
    assert_eq!(std::fs::read(app.folder.join("program/Cartlift.exe")).unwrap(), b"old");
}

#[gpui_kit::test]
fn an_offer_that_is_gone_is_no_alarm(cx: &mut TestAppContext) {
    let (server, signer) = (Server::start(), Signer::new());
    server.put("/update.txt", list_of("0.0.1", &signer));
    let source = Source::at(&server.address, signer.key());
    let app = open_with("window-update-gone", Language::English, true, source, Some("99.0.0"), cx);
    app.click("install-update", cx);
    app.wait_for_updater(cx);
    assert!(app.updater(cx).read_with(cx, |updater, _| matches!(updater.state, State::UpToDate)));
    assert!(!app.has("install-update", cx) && app.session(cx, Session::may_start));
}

#[gpui_kit::test]
fn a_release_does_not_offer_a_beta_that_somebody_left(cx: &mut TestAppContext) {
    let nobody = Source::at("http://127.0.0.1:9", [0; 32]);
    let app = open_with("window-update-beta", Language::English, true, nobody, Some("99.0.0-beta.1"), cx);
    assert_eq!(app.has("install-update", cx), crate::update::Version::own().is_beta());
}

#[gpui_kit::test]
fn closing_during_an_update_waits_until_it_is_safe(cx: &mut TestAppContext) {
    let app = open_with("window-update-close", Language::English, true, Source::at("http://127.0.0.1:9", [0; 32]), Some("99.0.0"), cx);
    let session = app.shell.read_with(cx, |shell, _| shell.session.clone());
    session.update(cx, |session, _| session.is_updating = true);
    let may_close = |cx: &mut TestAppContext| {
        cx.update_window(app.window.into(), |_, window, cx| app.shell.update(cx, |shell, cx| shell.may_close(window, cx))).unwrap()
    };
    assert!(!may_close(cx) && !may_close(cx));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1, "the update isn't finished yet");
    session.update(cx, |session, _| session.is_updating = false);
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}

const FILE_PAGES: [&str; 3] = ["page-extract", "page-convert", "page-firmware"];

impl App {
    fn press(&self, key: &str, cx: &mut TestAppContext) {
        cx.update_window(self.window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.press(key, cx);
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    fn page(&self, cx: &mut TestAppContext) -> Page {
        self.shell.read_with(cx, |shell, _| shell.page)
    }

    fn said(&self, cx: &mut TestAppContext) -> Option<String> {
        self.shell.read_with(cx, |shell, _| shell.said().map(|said| said.replace('\u{A0}', " ")))
    }

    fn wait(&self, seconds: u64, cx: &mut TestAppContext) {
        cx.executor().advance_clock(Duration::from_secs(seconds));
        cx.run_until_parked();
    }

    /// Onto the page that is open.
    fn add(&self, files: Vec<PathBuf>, cx: &mut TestAppContext) {
        self.shell.update(cx, |shell, cx| shell.add(files, cx));
        cx.run_until_parked();
    }

    /// The names of the files on the page that is open.
    fn names(&self, cx: &mut TestAppContext) -> Vec<String> {
        let paths = self.shell.read_with(cx, |shell, cx| match shell.page {
            Page::Extract => shell.extract.read(cx).paths(),
            Page::Convert => shell.convert.read(cx).list().read(cx).paths.clone(),
            Page::Firmware => shell.firmware.read(cx).list().read(cx).paths.clone(),
            Page::Gallery | Page::Settings => Vec::new(),
        });
        paths.iter().map(|path| crate::engine::paths::display_name(path)).collect()
    }

    fn broken(&self, names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(|name| self.folder.write(name, "x")).collect()
    }

    /// The button that takes one file off the page that is open. The files are none that Cartlift knows.
    fn click_remove(&self, index: usize, cx: &mut TestAppContext) {
        match self.page(cx) {
            Page::Extract => self.click(SharedString::from(format!("remove-other-{index}")), cx),
            _ => self.click(("remove", index), cx),
        }
    }
}

#[gpui_kit::test]
fn what_was_removed_comes_back_on_every_page(cx: &mut TestAppContext) {
    let app = open("window-undo", Language::English, true, cx);
    let files = app.broken(&["a.nsp", "b.nsp", "c.nsp"]);
    for page in FILE_PAGES {
        app.go_to(page, cx);
        app.add(files.clone(), cx);
        app.click_remove(1, cx);
        assert_eq!(app.names(cx), ["a.nsp", "c.nsp"], "{page}");
        assert_eq!(app.said(cx).as_deref(), Some("1 file removed from the list"));
        app.click("undo", cx);
        assert_eq!(app.names(cx), ["a.nsp", "b.nsp", "c.nsp"], "{page}");
        assert_eq!(app.said(cx), None);

        app.click("remove-all", cx);
        assert!(app.names(cx).is_empty());
        assert_eq!(app.said(cx).as_deref(), Some("3 files removed from the list"));
        // What came meanwhile stays.
        app.add(app.broken(&["d.nsp"]), cx);
        app.press("ctrl-z", cx);
        assert_eq!(app.names(cx), ["a.nsp", "b.nsp", "c.nsp", "d.nsp"], "{page}");
        app.press("ctrl-z", cx);
        assert_eq!(app.names(cx).len(), 4, "there is nothing left to take back");
    }
}

#[gpui_kit::test]
fn a_note_goes_by_itself_and_its_way_back_with_it(cx: &mut TestAppContext) {
    let app = open("window-note", Language::English, true, cx);
    app.add(app.broken(&["a.nsp"]), cx);
    app.click("remove-all", cx);
    app.wait(7, cx);
    assert!(app.said(cx).is_some(), "it takes a while to decide");
    app.wait(2, cx);
    assert_eq!(app.said(cx), None);
    app.press("ctrl-z", cx);
    assert!(app.names(cx).is_empty());
}

#[gpui_kit::test]
fn a_job_closes_the_way_back_to_its_own_list_only(cx: &mut TestAppContext) {
    let app = open("window-note-job", Language::English, true, cx);
    app.add([vec![app.game()], app.broken(&["a.nsp"])].concat(), cx);
    app.click_remove(1, cx);
    app.click("start", cx);
    assert_eq!(app.said(cx), None);
    app.wait_for_job(cx);

    app.go_to("page-convert", cx);
    app.add(app.broken(&["b.nsp"]), cx);
    app.click("remove-all", cx);
    app.go_to("page-extract", cx);
    app.click("start", cx);
    assert!(app.said(cx).is_some(), "the job is about another list");
    app.wait_for_job(cx);
}

#[gpui_kit::test]
fn a_list_with_folders_on_it_does_not_call_them_files(cx: &mut TestAppContext) {
    let app = open("window-items", Language::English, true, cx);
    app.go_to("page-convert", cx);
    app.click(("target", 2usize), cx);
    app.add(vec![app.folder.write("Game/exefs/main", "x").parent().unwrap().parent().unwrap().to_path_buf()], cx);
    app.click("remove-all", cx);
    assert_eq!(app.said(cx).as_deref(), Some("1 item removed from the list"));
}

#[gpui_kit::test]
fn a_key_file_that_was_let_go_comes_back(cx: &mut TestAppContext) {
    let app = open("window-forget", Language::English, true, cx);
    let file = app.folder.write("title.keys", "");
    let session = app.shell.read_with(cx, |shell, _| shell.session.clone());
    session.update(cx, |session, cx| session.change(|settings| settings.title_keys = Some(file.clone()), cx));
    app.go_to("page-settings", cx);
    app.click("forget", cx);
    assert_eq!(app.session(cx, |session| session.settings.title_keys.clone()), None);
    app.press("ctrl-z", cx);
    assert_eq!(app.session(cx, |session| session.settings.title_keys.clone()), Some(file));
}

#[gpui_kit::test]
fn keys_lead_everywhere(cx: &mut TestAppContext) {
    let app = open("window-keys", Language::English, true, cx);
    // Right after the start, before anything was clicked.
    for (key, page) in [("ctrl-2", Page::Convert), ("ctrl-3", Page::Firmware), ("ctrl-,", Page::Settings), ("ctrl-1", Page::Extract)] {
        app.press(key, cx);
        assert_eq!(app.page(cx), page, "{key}");
    }
    // Without a mouse, and the button that had the focus is gone afterwards.
    app.add(app.broken(&["a.nsp"]), cx);
    let is_there = |cx: &mut TestAppContext| {
        cx.update_window(app.window.into(), |_, window, _| window.find("remove-all").focused() == Some(true)).unwrap()
    };
    for _ in 0..12 {
        app.press("tab", cx);
        if is_there(cx) {
            break;
        }
    }
    app.press("enter", cx);
    assert!(app.names(cx).is_empty());
    app.draw(cx);
    app.press("ctrl-z", cx);
    assert_eq!(app.names(cx), ["a.nsp"]);
}

#[gpui_kit::test]
fn escape_closes_one_thing_at_a_time(cx: &mut TestAppContext) {
    let app = open("window-escape", Language::English, true, cx);
    app.add(vec![app.game()], cx);
    app.click("start", cx);
    app.wait_for_job(cx);
    app.click("log", cx);
    app.click("remove-all", cx);
    let shows_log =
        |cx: &mut TestAppContext| cx.update_window(app.window.into(), |_, window, _| window.find("log").expanded() == Some(true)).unwrap();
    app.press("escape", cx);
    assert!(app.said(cx).is_none() && shows_log(cx), "the note is in front");
    app.press("escape", cx);
    assert!(!shows_log(cx));
    app.press("escape", cx);
    assert!(app.has("dismiss", cx), "only somebody who wants that closes the result");
}

#[gpui_kit::test]
fn motion_is_a_setting_that_counts_at_once(cx: &mut TestAppContext) {
    let app = open("window-motion", Language::English, true, cx);
    app.go_to("page-settings", cx);
    for (index, motion, is_still) in [(1usize, Motion::On, false), (2, Motion::Off, true)] {
        app.click(("motion", index), cx);
        assert_eq!(app.session(cx, |session| session.settings.motion), motion);
        assert_eq!(cx.update(|cx| cx.reduce_motion()), is_still);
    }
    app.click(("appearance", 2usize), cx);
    assert!(cx.update(|cx| cx.theme().mode.is_dark()));
}

#[gpui_kit::test]
fn the_whole_page_takes_files(cx: &mut TestAppContext) {
    let app = open("window-drop", Language::English, true, cx);
    let drop = |file: PathBuf, position: Point<Pixels>, cx: &mut TestAppContext| {
        let paths = ExternalPaths(vec![file].into());
        for event in [FileDropEvent::Entered { position, paths }, FileDropEvent::Pending { position }, FileDropEvent::Submit { position }] {
            cx.update_window(app.window.into(), |_, window, cx| {
                window.render_frame(cx);
                window.dispatch_event(PlatformInput::FileDrop(event), cx);
                window.render_frame(cx);
            })
            .unwrap();
        }
        cx.run_until_parked();
    };
    let files = app.broken(&["a.nsp", "b.nsp", "c.nsp"]);
    for page in FILE_PAGES {
        app.go_to(page, cx);
        // Beside the name of the page, on the list, and beside the main button.
        for (file, position) in files.iter().zip([point(px(500.), px(60.)), point(px(600.), px(400.)), point(px(700.), px(655.))]) {
            drop(file.clone(), position, cx);
        }
        assert_eq!(app.names(cx).len(), 3, "{page}");
    }
}

/// Every page in every language. A new page belongs in here.
fn look_at_every_page(app: &App, size: Size<Pixels>, look: impl Fn(&str, &mut Window), cx: &mut TestAppContext) {
    cx.simulate_window_resize(app.window.into(), size);
    for language in Language::ALL {
        let session = app.shell.read_with(cx, |shell, _| shell.session.clone());
        session.update(cx, |session, cx| session.change(|settings| settings.language = language, cx));
        for page in FILE_PAGES.into_iter().chain(["page-gallery", "page-settings"]) {
            app.go_to(page, cx);
            cx.update_window(app.window.into(), |_, window, cx| {
                window.render_frame(cx);
                for element in window.elements() {
                    let (left, right) = (element.bounds().left(), element.bounds().right());
                    assert!(left >= px(0.) && right <= size.width, "{language:?}, {page}: {:?} reaches out", element.path());
                    let is_nameless = element.role() == Some(Role::Button) && element.label().is_none_or(str::is_empty);
                    assert!(!is_nameless, "{language:?}, {page}: {:?} has no name", element.path());
                }
                if FILE_PAGES.contains(&page) {
                    let of = |id: &'static str| window.find(id).bounds();
                    assert!(of("start").bottom() <= size.height, "{language:?}, {page}: the button can't be reached");
                    assert!(of("change-folder").right() < of("start").left(), "{language:?}, {page}: the folder is below the button");
                }
                look(page, window);
            })
            .unwrap();
        }
    }
}

/// The window with as much on every page as makes trouble.
fn open_full(name: &str, cx: &mut TestAppContext) -> App {
    let app = open(name, Language::English, true, cx);
    let long = format!("{}.nsp", "a long name ".repeat(10));
    for page in FILE_PAGES {
        app.go_to(page, cx);
        app.add([vec![app.game()], app.broken(&[&long])].concat(), cx);
    }
    app.go_to("page-convert", cx);
    // With folders there is a button more.
    app.click(("target", 2usize), cx);
    app
}

#[gpui_kit::test]
fn nothing_is_cut_off_in_the_smallest_window(cx: &mut TestAppContext) {
    let app = open_full("window-smallest", cx);
    let look = |page: &str, window: &mut Window| {
        if FILE_PAGES.contains(&page) {
            // They would stand below the name if there was no room beside it, and then the head would jump from page to page.
            assert_eq!(window.find("choose-files").bounds().top_right(), point(SMALLEST.width - px(24.), px(59.)), "{page}");
        }
    };
    look_at_every_page(&app, SMALLEST, look, cx);
}

#[gpui_kit::test]
fn large_text_stays_in_the_window(cx: &mut TestAppContext) {
    let app = open_full("window-large-text", cx);
    cx.update(|cx| {
        load_theme(1.5, cx);
        // Only another one than before is read from the new theme.
        apply_appearance(Appearance::Dark, cx);
    });
    look_at_every_page(&app, FIRST_SIZE, |_, window| assert_eq!(window.rem_size(), px(REM * 1.5)), cx);
}
