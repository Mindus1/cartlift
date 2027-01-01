//! The window: title bar and sidebar are one frame, and the page is a sheet that lies on it.

mod convert;
mod extract;
mod firmware;
mod gallery;
mod job_bar;
mod list;
mod note;
mod parts;
mod pick;
mod session;
mod settings;
#[cfg(test)]
mod tests;
mod updater;

use crate::settings::{Appearance, Motion, Store};
use crate::update::Source;
use convert::ConvertPage;
use extract::ExtractPage;
use firmware::FirmwarePage;
use gallery::GalleryPage;
use gpui_kit::assets::IconName;
use gpui_kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::sidebar::{Sidebar, SidebarItem as _, SidebarMenu, SidebarMenuItem};
use gpui_kit::component::theme::{Theme, ThemeMode, ThemeSet};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, TitleBar, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, App, Bounds, Context, Div, Entity, ExternalPaths, FocusHandle, Image, ImageFormat, KeyBinding, Overflow, Pixels, SharedString,
    Size, Window, WindowBounds, WindowOptions, div, img, px, size,
};
use job_bar::JobBar;
use note::Note;
use parts::{BODY, REM, SHEET, SIDEBAR, SMALL};
use session::{Origin, Session, SessionEvent};
use settings::SettingsPage;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use updater::Updater;

const FIRST_SIZE: Size<Pixels> = size(px(980.), px(680.));
/// The tests look at every page in it.
const SMALLEST: Size<Pixels> = size(px(880.), px(560.));

gpui_kit::actions!(cartlift, [ChooseFiles, CloseWhatIsOpen, OpenSettings, ShowConvert, ShowExtract, ShowFirmware, TakeBack]);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Extract,
    Convert,
    Firmware,
    /// Only in debug builds.
    Gallery,
    Settings,
}

pub struct Shell {
    session: Entity<Session>,
    page: Page,
    extract: Entity<ExtractPage>,
    convert: Entity<ConvertPage>,
    firmware: Entity<FirmwarePage>,
    gallery: Entity<GalleryPage>,
    settings: Entity<SettingsPage>,
    job_bar: Entity<JobBar>,
    updater: Entity<Updater>,
    logo: Arc<Image>,
    /// What was said last, and how much was said so far.
    note: Option<Note>,
    notes: usize,
    focus: FocusHandle,
    /// The user wants to quit as soon as the job has cleaned up.
    is_quitting: bool,
}

/// Three renames that a virus scanner holds up.
const LONGEST_SWAP: Duration = Duration::from_secs(5);

/// Runs the app until its window is closed.
pub fn run() {
    let store = store();
    // Nothing is on the screen yet that could wait.
    let settings = store.load();
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        let text_scale = crate::system::text_scale();
        init(text_scale, cx);
        // Large text needs more room, but the screen has only so much.
        let screen = cx.primary_display().map_or(FIRST_SIZE, |display| display.bounds().size);
        let smallest = SMALLEST.map(|side| side * text_scale).min(&screen);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, FIRST_SIZE.max(&smallest), cx))),
            window_min_size: Some(smallest),
            // A Linux desktop finds name and icon with it.
            app_id: Some("io.github.ferrichrome.cartlift".into()),
            ..TitleBar::window_options()
        };
        gpui_kit::open_window(options, cx, move |window, cx| {
            window.set_window_title("Cartlift");
            let session = cx.new(|cx| Session::new(store, settings, cx));
            let program = crate::update::program();
            let updater = cx.new(|cx| Updater::new(session.clone(), update_source(), program.clone(), cx));
            window.on_next_frame(move |_, cx| {
                // There is a window, so the version before this one isn't needed any more.
                cx.background_spawn(async move { program.iter().for_each(|program| crate::update::remove_old(program)) }).detach();
            });
            if !cfg!(debug_assertions) {
                updater.update(cx, |updater, cx| updater.check_if_due(cx));
            }
            cx.new(|cx| Shell::new(session, updater, window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

/// A script that looks at the window brings a home of its own, so that it never touches the user's settings and keys.
fn store() -> Store {
    #[cfg(feature = "driver")]
    if let Some(home) = std::env::var_os("CARTLIFT_HOME") {
        let settings = PathBuf::from(home).join("settings.json");
        if !settings.exists() {
            // Without a file this would be the first start, which looks for the user's keys.
            std::fs::write(&settings, "{}").expect("CARTLIFT_HOME is a folder");
        }
        return Store::at(settings);
    }
    Store::in_app_data()
}

/// A script that tries out updates brings its own place and key.
fn update_source() -> Source {
    #[cfg(feature = "driver")]
    if let (Ok(address), Ok(key)) = (std::env::var("CARTLIFT_UPDATES"), std::env::var("CARTLIFT_UPDATES_KEY")) {
        return Source::at(&address, crate::engine::keys::from_hex(&key).expect("CARTLIFT_UPDATES_KEY is a key in hex"));
    }
    Source::github()
}

fn init(text_scale: f32, cx: &mut App) {
    gpui_kit::init(cx);
    load_theme(text_scale, cx);
    // Whatever is open in front of a page, such as a menu, takes the keys that it knows before that.
    cx.bind_keys([
        KeyBinding::new("ctrl-o", ChooseFiles, Some("Cartlift")),
        KeyBinding::new("ctrl-z", TakeBack, Some("Cartlift")),
        KeyBinding::new("escape", CloseWhatIsOpen, Some("Cartlift")),
        KeyBinding::new("ctrl-1", ShowExtract, Some("Cartlift")),
        KeyBinding::new("ctrl-2", ShowConvert, Some("Cartlift")),
        KeyBinding::new("ctrl-3", ShowFirmware, Some("Cartlift")),
        KeyBinding::new("ctrl-,", OpenSettings, Some("Cartlift")),
    ]);
}

/// Puts our colors in the place of the usual light and dark ones.
fn load_theme(text_scale: f32, cx: &mut App) {
    let set: ThemeSet = serde_json::from_str(include_str!("../../themes/cartlift.json")).expect("the theme is part of the app");
    Theme::update(cx, |theme| {
        theme.motion.duration_fast = Duration::from_millis(150);
        theme.motion.duration_normal = Duration::from_millis(200);
        theme.motion.duration_slow = Duration::from_millis(250);
        for mut config in set.themes {
            config.font_size = Some(REM * text_scale);
            config.mono_font_size = Some(13. * text_scale);
            // The kit has one color for what is chosen and for what is under the pointer. Its menus and quiet buttons are about the
            // pointer, and that stays neutral. What is chosen takes its tint from the sidebar, see `parts::chosen_ground`.
            config.colors.accent = config.colors.secondary_hover.clone();
            if config.mode.is_dark() {
                theme.dark_theme = Rc::new(config);
            } else {
                theme.light_theme = Rc::new(config);
            }
        }
    });
}

fn apply_appearance(appearance: Appearance, cx: &mut App) {
    match appearance {
        Appearance::System => Theme::sync_system_appearance(None, cx),
        Appearance::Light => Theme::change(ThemeMode::Light, None, cx),
        Appearance::Dark => Theme::change(ThemeMode::Dark, None, cx),
    }
}

/// Everything that moves asks GPUI, which only knows what the system wants.
fn apply_motion(motion: Motion, cx: &mut App) {
    let preference = match motion {
        Motion::System => ReduceMotionPreference::System,
        Motion::On => ReduceMotionPreference::Allow,
        Motion::Off => ReduceMotionPreference::Reduce,
    };
    set_reduce_motion_preference(preference, cx);
}

impl Shell {
    fn new(session: Entity<Session>, updater: Entity<Updater>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&session, window, |this, _, event: &SessionEvent, window, cx| match event {
            SessionEvent::SettingsChanged => this.apply_settings(cx),
            SessionEvent::Say(said) => this.say(said.clone(), window, cx),
            SessionEvent::JobStarted(origin) => this.let_note_about_go(*origin, cx),
            SessionEvent::JobEnded(_) if this.is_quitting => window.remove_window(),
            // There is nothing left to ask about.
            SessionEvent::JobEnded(_) if window.has_active_dialog(cx) => window.close_all_dialogs(cx),
            _ => {}
        })
        .detach();
        cx.observe_window_appearance(window, |this, _, cx| this.apply_settings(cx)).detach();
        // Keys work before anything was clicked, and after the thing that had the focus is gone.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.on_focus_lost(window, |this, window, cx| {
            // A dialog looks after its own.
            if !window.has_active_dialog(cx) {
                this.focus.focus(window, cx);
            }
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            cx.notify();
            // The user may have made room meanwhile.
            if window.is_window_active() {
                this.ask_disk(cx);
            }
        })
        .detach();
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| this.update(cx, |this, cx| this.may_close(window, cx)).unwrap_or(true));
        let extract = cx.new(|cx| ExtractPage::new(session.clone(), cx));
        let convert = cx.new(|cx| ConvertPage::new(session.clone(), cx));
        let firmware = cx.new(|cx| FirmwarePage::new(session.clone(), window, cx));
        // The feet of the pages are drawn here.
        cx.observe(&extract, |_, _, cx| cx.notify()).detach();
        cx.observe(&convert, |_, _, cx| cx.notify()).detach();
        cx.observe(&firmware, |_, _, cx| cx.notify()).detach();
        #[cfg(feature = "driver")]
        if let Some(files) = std::env::var_os("CARTLIFT_FILES") {
            // A script can click, but it can't drop files.
            let files: Vec<_> = std::env::split_paths(&files).collect();
            extract.update(cx, |page, cx| page.add(files.clone(), cx));
            convert.update(cx, |page, cx| page.add(files.clone(), cx));
            firmware.update(cx, |page, cx| page.add(files, cx));
        }
        let this = Self {
            page: Page::Extract,
            extract,
            convert,
            firmware,
            gallery: cx.new(|_| GalleryPage::new()),
            settings: cx.new(|cx| SettingsPage::new(session.clone(), updater.clone(), window, cx)),
            job_bar: cx.new(|cx| JobBar::new(session.clone(), cx)),
            updater,
            logo: Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../../assets/title.png").to_vec())),
            session,
            note: None,
            notes: 0,
            focus,
            is_quitting: false,
        };
        this.apply_settings(cx);
        this
    }

    fn apply_settings(&self, cx: &mut Context<Self>) {
        let settings = &self.session.read(cx).settings;
        let (appearance, motion, language) = (settings.appearance, settings.motion, settings.language);
        apply_appearance(appearance, cx);
        apply_motion(motion, cx);
        gpui_kit::component::set_locale(language.tag());
        cx.notify();
    }

    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.ask_disk(cx);
        cx.notify();
    }

    /// Free space changes behind our back.
    fn ask_disk(&self, cx: &mut Context<Self>) {
        match self.page {
            Page::Extract => self.extract.update(cx, |page, cx| page.ask_disk(cx)),
            Page::Convert => self.convert.update(cx, |page, cx| page.ask_disk(cx)),
            Page::Firmware => self.firmware.update(cx, |page, cx| page.ask_disk(cx)),
            Page::Gallery | Page::Settings => {}
        }
    }

    /// Not every page has a list, and one that is being worked through stays as it is.
    fn takes_files(&self, cx: &App) -> bool {
        let origin = match self.page {
            Page::Extract => Origin::Extract,
            Page::Convert => Origin::Convert,
            Page::Firmware => Origin::Firmware,
            Page::Gallery | Page::Settings => return false,
        };
        !self.session.read(cx).is_working_for(origin)
    }

    fn add(&mut self, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        match self.page {
            Page::Extract => self.extract.update(cx, |page, cx| page.add(files, cx)),
            Page::Convert => self.convert.update(cx, |page, cx| page.add(files, cx)),
            Page::Firmware => self.firmware.update(cx, |page, cx| page.add(files, cx)),
            Page::Gallery | Page::Settings => {}
        }
    }

    fn choose_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.page {
            Page::Extract => self.extract.update(cx, |page, cx| page.choose_files(window, cx)),
            Page::Convert => self.convert.update(cx, |page, cx| page.choose_files(window, cx)),
            Page::Firmware => self.firmware.update(cx, |page, cx| page.choose_files(window, cx)),
            Page::Gallery | Page::Settings => {}
        }
    }

    /// One thing at a time, the one in front first. The result of a job stays until somebody closes it on purpose.
    fn close_what_is_open(&mut self, cx: &mut Context<Self>) {
        if !self.let_note_go(cx) {
            self.job_bar.update(cx, |bar, cx| bar.show_log(false, cx));
        }
    }

    /// Closing the window during a job asks first.
    fn may_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.session.read(cx).is_updating {
            self.quit_after_update(window, cx);
            return false;
        }
        if !self.session.read(cx).is_working() {
            return true;
        }
        if self.is_quitting || window.has_active_dialog(cx) {
            return false;
        }
        let texts = self.session.read(cx).texts();
        let this = cx.weak_entity();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let this = this.clone();
            dialog
                .title(texts.quit_title)
                .description(texts.quit_text)
                .show_cancel(true)
                .cancel_text(texts.quit_keep)
                .ok_text(texts.quit_confirm)
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, window, cx| {
                    let _ = this.update(cx, |this, cx| this.quit_after_job(window, cx));
                    true
                })
        });
        false
    }

    /// The program may be without its file for a moment, and that isn't the moment to end.
    fn quit_after_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.updater.update(cx, |updater, _| updater.cancel());
        let is_first = self.session.update(cx, |session, _| !std::mem::replace(&mut session.is_quitting, true));
        if !is_first {
            return;
        }
        cx.spawn_in(window, async move |this, cx| {
            let end = std::time::Instant::now() + LONGEST_SWAP;
            // A download that hangs doesn't hear that it was cancelled, but it won't replace anything any more.
            while std::time::Instant::now() < end && this.read_with(cx, |this, cx| this.session.read(cx).is_updating).unwrap_or(false) {
                cx.background_executor().timer(Duration::from_millis(50)).await;
            }
            let _ = cx.update(|window, _| window.remove_window());
        })
        .detach();
    }

    /// For a button that doesn't come from the system, which would ask `may_close` itself.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.may_close(window, cx) {
            window.remove_window();
        }
    }

    fn quit_after_job(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_quitting = true;
        if self.session.read(cx).is_working() {
            self.session.update(cx, |session, cx| session.cancel(cx));
        } else {
            window.remove_window();
        }
    }

    fn sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let texts = self.session.read(cx).texts();
        let row = |page: Page, id: &'static str, label: &'static str, icon: IconName| {
            let mut row = SidebarMenuItem::new(label).id(id).icon(icon).active(self.page == page);
            // The kit clips a row, and with it the ring of the focus around it. The words in it are cut off by themselves.
            row.style().overflow.x = Some(Overflow::Visible);
            row.on_click(cx.listener(move |this, _, _, cx| this.show(page, cx)))
        };
        let item = |page: Page, id: &'static str, label: &'static str, icon: IconName, key: &str| {
            let key = SharedString::from(texts.with_ctrl(key));
            row(page, id, label, icon).suffix(move |_, _| names_key(key.clone()))
        };
        let mut pages = SidebarMenu::new()
            .child(item(Page::Extract, "page-extract", texts.extract, IconName::PackageOpen, "1"))
            .child(item(Page::Convert, "page-convert", texts.convert, IconName::ArrowLeftRight, "2"))
            .child(item(Page::Firmware, "page-firmware", texts.firmware, IconName::Cpu, "3"));
        if cfg!(debug_assertions) {
            pages = pages.child(row(Page::Gallery, "page-gallery", "Parts", IconName::Shapes));
        }
        let settings = SidebarMenu::new().child(item(Page::Settings, "page-settings", texts.settings, IconName::Settings, ","));
        let settings = settings.render("settings-menu", window, cx).into_any_element();
        // Not in the list that the kit has between the two, which would cut off the ring at its sides. A few pages needn't scroll.
        let pages = v_flex().w_full().child(pages.render("pages-menu", window, cx));
        Sidebar::<SidebarMenu>::new("sidebar")
            .collapsible(false)
            .w(SIDEBAR)
            .header(pages)
            .footer(v_flex().w_full().gap_2().child(self.updater.clone()).child(settings))
    }

    fn page(&self) -> AnyView {
        match self.page {
            Page::Extract => self.extract.clone().into(),
            Page::Convert => self.convert.clone().into(),
            Page::Firmware => self.firmware.clone().into(),
            Page::Gallery => self.gallery.clone().into(),
            Page::Settings => self.settings.clone().into(),
        }
    }

    /// What of a page stays where it is. It isn't part of the page itself, so that a note can float above the one and not the other.
    fn foot(&self, window: &Window, cx: &mut Context<Self>) -> Option<Div> {
        match self.page {
            Page::Extract => self.extract.update(cx, |page, cx| page.foot(window, cx)),
            Page::Convert => self.convert.update(cx, |page, cx| page.foot(cx)),
            Page::Firmware => self.firmware.update(cx, |page, cx| page.foot(cx)),
            Page::Gallery | Page::Settings => None,
        }
    }

    fn sheet(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let theme = cx.theme();
        let held = theme.background.blend(theme.drop_target);
        let sheet = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .border_t_1()
            .border_l_1()
            .border_color(theme.border)
            .rounded_tl(theme.radius_lg)
            .bg(theme.background)
            .group(SHEET)
            .when(self.takes_files(cx), |this| {
                // On all of it, so that nobody has to aim.
                this.drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(held))
                    .on_drop(cx.listener(|this, dropped: &ExternalPaths, _, cx| this.add(dropped.paths().to_vec(), cx)))
            });
        let note = self.note(window, cx);
        sheet
            .child(div().relative().flex_1().min_h_0().child(self.page()).children(note))
            .children(self.foot(window, cx))
            .child(self.job_bar.clone())
    }
}

/// The rows of the kit's sidebar have no tooltip of their own, so this lies on one of them. Clicks go through it.
fn names_key(key: SharedString) -> impl IntoElement {
    let area = div().id("key").absolute().inset_0();
    area.tooltip(move |window, cx| Tooltip::new(key.clone()).build(window, cx))
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // As the system does it: the window that has the keys says so.
        let color = if window.is_window_active() { cx.theme().foreground } else { cx.theme().muted_foreground };
        let name = div().text_size(SMALL).text_color(color).child("Cartlift");
        let title = h_flex().gap_2().child(img(self.logo.clone()).size(px(18.))).child(name);
        v_flex()
            .size_full()
            .key_context("Cartlift")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &ChooseFiles, window, cx| this.choose_files(window, cx)))
            .on_action(cx.listener(|this, _: &TakeBack, _, cx| this.take_back(cx)))
            .on_action(cx.listener(|this, _: &CloseWhatIsOpen, _, cx| this.close_what_is_open(cx)))
            .on_action(cx.listener(|this, _: &ShowExtract, _, cx| this.show(Page::Extract, cx)))
            .on_action(cx.listener(|this, _: &ShowConvert, _, cx| this.show(Page::Convert, cx)))
            .on_action(cx.listener(|this, _: &ShowFirmware, _, cx| this.show(Page::Firmware, cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| this.show(Page::Settings, cx)))
            .bg(cx.theme().sidebar)
            .text_color(cx.theme().foreground)
            .text_size(BODY)
            .child(
                TitleBar::new()
                    .bg(cx.theme().title_bar)
                    .on_close_window(cx.listener(|this, _, window, cx| this.close(window, cx)))
                    .child(title),
            )
            .child(h_flex().flex_1().min_h_0().items_start().child(self.sidebar(window, cx)).child(self.sheet(window, cx)))
    }
}
