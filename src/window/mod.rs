//! The window: title bar, sidebar, the chosen page and the job at the bottom.

mod convert;
mod extract;
mod firmware;
mod job_bar;
mod list;
mod parts;
mod pick;
mod session;
mod settings;
#[cfg(test)]
mod tests;
mod updater;

use crate::settings::Store;
use crate::update::Source;
use convert::ConvertPage;
use extract::ExtractPage;
use firmware::FirmwarePage;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::sidebar::{Sidebar, SidebarItem as _, SidebarMenu, SidebarMenuItem};
use gpui_kit::component::theme::{Theme, ThemeSet};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, TitleBar, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Entity, Image, ImageFormat, ScrollHandle, Stateful, Window, WindowBounds, WindowOptions, div, img,
    px, size,
};
use job_bar::JobBar;
use session::{Session, SessionEvent, apply_appearance};
use settings::SettingsPage;
use std::rc::Rc;
use std::sync::Arc;
use updater::Updater;

/// A page that needs keys sends the user there.
pub struct OpenSettings;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Extract,
    Convert,
    Firmware,
    Settings,
}

pub struct Shell {
    session: Entity<Session>,
    page: Page,
    extract: Entity<ExtractPage>,
    convert: Entity<ConvertPage>,
    firmware: Entity<FirmwarePage>,
    settings: Entity<SettingsPage>,
    job_bar: Entity<JobBar>,
    updater: Entity<Updater>,
    logo: Arc<Image>,
    /// The user wants to quit as soon as the job has cleaned up.
    is_quitting: bool,
}

/// Three renames that a virus scanner holds up.
const LONGEST_SWAP: std::time::Duration = std::time::Duration::from_secs(5);

/// Runs the app until its window is closed.
pub fn run() {
    let store = Store::in_app_data();
    // Nothing is on the screen yet that could wait.
    let settings = store.load();
    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        load_theme(cx);
        apply_appearance(settings.appearance, cx);
        gpui_kit::component::set_locale(settings.language.tag());
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(980.), px(680.)), cx))),
            window_min_size: Some(size(px(760.), px(560.))),
            // A Linux desktop finds name and icon with it.
            app_id: Some("io.github.mindus1.cartlift".into()),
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

/// A script that tries out updates brings its own place and key.
fn update_source() -> Source {
    #[cfg(feature = "driver")]
    if let (Ok(address), Ok(key)) = (std::env::var("CARTLIFT_UPDATES"), std::env::var("CARTLIFT_UPDATES_KEY")) {
        return Source::at(&address, crate::engine::keys::from_hex(&key).expect("CARTLIFT_UPDATES_KEY is a key in hex"));
    }
    Source::github()
}

/// Puts our colors in the place of the usual light and dark ones.
fn load_theme(cx: &mut App) {
    let set: ThemeSet = serde_json::from_str(include_str!("../../themes/cartlift.json")).expect("the theme is part of the app");
    Theme::update(cx, |theme| {
        for mut config in set.themes {
            config.shadow = Some(false);
            if config.mode.is_dark() {
                theme.dark_theme = Rc::new(config);
            } else {
                theme.light_theme = Rc::new(config);
            }
        }
    });
}

impl Shell {
    fn new(session: Entity<Session>, updater: Entity<Updater>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&session, window, |this, _, event: &SessionEvent, window, cx| {
            if !matches!(event, SessionEvent::JobEnded(_)) {
                return;
            }
            if this.is_quitting {
                window.remove_window();
            } else if window.has_active_dialog(cx) {
                // There is nothing left to ask about.
                window.close_all_dialogs(cx);
            }
        })
        .detach();
        cx.observe_window_appearance(window, |this, _, cx| {
            let appearance = this.session.read(cx).settings.appearance;
            apply_appearance(appearance, cx);
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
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
        cx.subscribe(&extract, |this, _, _: &OpenSettings, cx| this.show(Page::Settings, cx)).detach();
        cx.subscribe(&convert, |this, _, _: &OpenSettings, cx| this.show(Page::Settings, cx)).detach();
        cx.subscribe(&firmware, |this, _, _: &OpenSettings, cx| this.show(Page::Settings, cx)).detach();
        #[cfg(feature = "driver")]
        if let Some(files) = std::env::var_os("CARTLIFT_FILES") {
            // A script can click, but it can't drop files.
            let files: Vec<_> = std::env::split_paths(&files).collect();
            extract.update(cx, |page, cx| page.add(files.clone(), cx));
            convert.update(cx, |page, cx| page.add(files.clone(), cx));
            firmware.update(cx, |page, cx| page.add(files, cx));
        }
        Self {
            page: Page::Extract,
            extract,
            convert,
            firmware,
            settings: cx.new(|cx| SettingsPage::new(session.clone(), updater.clone(), window, cx)),
            job_bar: cx.new(|cx| JobBar::new(session.clone(), cx)),
            updater,
            logo: Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../../assets/title.png").to_vec())),
            session,
            is_quitting: false,
        }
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
            Page::Settings => {}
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
                cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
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
        let item = |page: Page, id: &'static str, label: &'static str, icon: IconName| {
            SidebarMenuItem::new(label)
                .id(id)
                .icon(icon)
                .active(self.page == page)
                .on_click(cx.listener(move |this, _, _, cx| this.show(page, cx)))
        };
        let pages = SidebarMenu::new()
            .child(item(Page::Extract, "page-extract", texts.extract, IconName::PackageOpen))
            .child(item(Page::Convert, "page-convert", texts.convert, IconName::ArrowLeftRight))
            .child(item(Page::Firmware, "page-firmware", texts.firmware, IconName::Cpu));
        let settings = SidebarMenu::new().child(item(Page::Settings, "page-settings", texts.settings, IconName::Settings));
        let settings = settings.render("settings-menu", window, cx).into_any_element();
        Sidebar::new("sidebar")
            .collapsible(false)
            .w(px(200.))
            .child(pages)
            .footer(v_flex().w_full().gap_2().child(self.updater.clone()).child(settings))
    }

    fn page(&self) -> AnyElement {
        match self.page {
            Page::Extract => self.extract.clone().into_any_element(),
            Page::Convert => self.convert.clone().into_any_element(),
            Page::Firmware => self.firmware.clone().into_any_element(),
            Page::Settings => self.settings.clone().into_any_element(),
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = h_flex().gap_2().child(img(self.logo.clone()).size(px(16.))).child(div().text_sm().font_semibold().child("Cartlift"));
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                TitleBar::new()
                    .bg(cx.theme().title_bar)
                    .on_close_window(cx.listener(|this, _, window, cx| this.close(window, cx)))
                    .child(title),
            )
            .child(
                h_flex().flex_1().min_h_0().items_start().child(self.sidebar(window, cx)).child(
                    v_flex().flex_1().min_w_0().h_full().child(div().flex_1().min_h_0().child(self.page())).child(self.job_bar.clone()),
                ),
            )
    }
}

/// The files of a page, in an area that scrolls.
fn padded_list(list: &Entity<list::FileList>, scroll: &ScrollHandle) -> Stateful<gpui_kit::Div> {
    div().id("list").size_full().overflow_y_scroll().track_scroll(scroll).px_6().py_4().child(list.clone())
}

/// An area that scrolls, with its bar beside it.
fn scrolled(content: Stateful<gpui_kit::Div>, scroll: &ScrollHandle) -> gpui_kit::Div {
    div().relative().flex_1().size_full().min_h_0().child(content).vertical_scrollbar(scroll)
}
