//! The page that lowers the firmware a game needs.

use super::list::{FileList, ListChanged};
use super::parts::{
    Output, Space, Tone, choose_files, drop_zone, file_tools, foot, heading, hint, missing_keys, note, page, page_head, scrolled, size,
    start_button,
};
use super::pick::{self, Wanted, pick};
use super::session::{Origin, Session, SessionEvent};
use crate::engine::firmware::{FIRMWARES, Firmware};
use crate::engine::job::Work;
use crate::engine::lower::Lower;
use crate::texts::Texts;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, IndexPath, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, ScrollHandle, SharedString, Task, Window, div};
use std::path::PathBuf;

pub struct FirmwarePage {
    session: Entity<Session>,
    list: Entity<FileList>,
    select: Entity<SelectState<Vec<SharedString>>>,
    /// Those whose keys are there, newest first.
    firmwares: Vec<Firmware>,
    chosen: Option<Firmware>,
    lower_required_version: bool,
    space: Space,
    asking_disk: Task<()>,
    scroll: ScrollHandle,
}

impl FirmwarePage {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let list = cx.new(|cx| FileList::new(session.clone(), Origin::Firmware, cx));
        let select = cx.new(|cx| SelectState::new(Vec::new(), None, window, cx));
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&list, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&list, |this, _, _: &ListChanged, cx| this.check(cx)).detach();
        cx.subscribe_in(&session, window, |this, _, event: &SessionEvent, window, cx| match event {
            SessionEvent::KeysChanged => this.offer_firmwares(window, cx),
            SessionEvent::JobEnded(_) => this.ask_disk(cx),
            _ => {}
        })
        .detach();
        cx.subscribe(&select, |this, _, event: &SelectEvent<Vec<SharedString>>, cx| {
            let SelectEvent::Confirm(name) = event;
            let firmware = this.firmwares.iter().find(|firmware| Some(name_of(**firmware)) == *name);
            this.chosen = firmware.copied().or(this.chosen);
            this.list.update(cx, |list, cx| list.forget_endings(cx));
            cx.notify();
        })
        .detach();
        let mut this = Self {
            session,
            list,
            select,
            firmwares: Vec::new(),
            chosen: None,
            lower_required_version: true,
            space: Space::default(),
            asking_disk: Task::ready(()),
            scroll: ScrollHandle::new(),
        };
        this.offer_firmwares(window, cx);
        this.ask_disk(cx);
        this
    }

    #[cfg(test)]
    pub fn list(&self) -> Entity<FileList> {
        self.list.clone()
    }

    #[cfg(test)]
    pub fn offered(&self) -> Vec<Firmware> {
        self.firmwares.clone()
    }

    /// A firmware without keys can't be chosen. The choice stays if it still can be.
    fn offer_firmwares(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        self.firmwares = FIRMWARES.into_iter().rev().filter(|firmware| session.has_keys_for(*firmware)).collect();
        self.chosen = self.chosen.filter(|chosen| self.firmwares.contains(chosen)).or(self.firmwares.first().copied());
        let names: Vec<SharedString> = self.firmwares.iter().copied().map(name_of).collect();
        let index = self.firmwares.iter().position(|firmware| Some(*firmware) == self.chosen).map(IndexPath::new);
        self.select.update(cx, |select, cx| {
            select.set_items(names, window, cx);
            select.set_selected_index(index, window, cx);
        });
        cx.notify();
    }

    fn work(&self, files: Vec<PathBuf>, firmware: Firmware, cx: &Context<Self>) -> Lower {
        let folder = self.session.read(cx).settings.folders.patched.clone();
        Lower { files, folder, firmware, lower_required_version: self.lower_required_version }
    }

    fn check(&mut self, cx: &mut Context<Self>) {
        let work = self.work(self.list.read(cx).paths.clone(), self.chosen.unwrap_or(FIRMWARES[0]), cx);
        self.list.update(cx, |list, cx| list.check(move || work.preview(), cx));
    }

    pub fn ask_disk(&mut self, cx: &mut Context<Self>) {
        let free = pick::free_space(self.session.read(cx).settings.folders.patched.clone(), cx);
        self.asking_disk = cx.spawn(async move |this, cx| {
            let free = free.await;
            let _ = this.update(cx, |this, cx| {
                this.space.free = free;
                cx.notify();
            });
        });
    }

    fn is_locked(&self, cx: &Context<Self>) -> bool {
        self.session.read(cx).is_working_for(Origin::Firmware)
    }

    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| list.add(paths, cx));
    }

    pub fn choose_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            return;
        }
        let filter = self.session.read(cx).texts().filter_packages;
        pick(Wanted::Files { filter, endings: pick::PACKAGES }, None, window, cx, Self::add);
    }

    fn choose_output(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let folder = self.session.read(cx).settings.folders.patched.clone();
        pick(Wanted::Folder, Some(&folder), window, cx, |this, mut chosen, cx| {
            let folder = chosen.remove(0);
            this.session.update(cx, |session, cx| session.change(|settings| settings.folders.patched = folder, cx));
            this.ask_disk(cx);
            this.check(cx);
        });
    }

    fn can_start(&self, cx: &Context<Self>) -> bool {
        self.chosen.is_some() && self.session.read(cx).may_start() && !self.list.read(cx).ready().is_empty()
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        let Some(firmware) = self.chosen.filter(|_| self.can_start(cx)) else { return };
        let work = self.work(self.list.read(cx).ready(), firmware, cx);
        self.list.update(cx, |list, cx| list.forget_endings(cx));
        self.session.update(cx, |session, cx| {
            session.start(Origin::Firmware, work.folder.clone(), Work::Lower(work), cx);
        });
    }

    fn about(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let limits = [texts.firmware_signature, texts.firmware_crash, texts.firmware_untested];
        // One sign for all of them, or nothing stands out.
        let limits = v_flex().gap_1().text_color(cx.theme().foreground).children(limits.map(|limit| div().child(limit)));
        v_flex().gap_2().child(texts.firmware_about).child(note(Tone::Warning, limits, cx))
    }

    fn choices(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let is_locked = self.is_locked(cx);
        let select = Select::new(&self.select)
            .w(size(160.))
            .placeholder(texts.nothing_to_choose)
            .accessibility_label(texts.firmware_target)
            .disabled(is_locked || self.firmwares.is_empty());
        let target = v_flex().gap_2().flex_none().child(heading(texts.firmware_target)).child(select);
        let required = Checkbox::new("lower-required")
            .label(texts.lower_required)
            .checked(self.lower_required_version)
            .disabled(is_locked)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.lower_required_version = *on;
                this.list.update(cx, |list, cx| list.forget_endings(cx));
                cx.notify();
            }))
            .child(hint(texts.lower_required_hint, cx));
        // Beside the select and not beside its heading.
        let choices = h_flex().items_start().gap_6().child(target).child(div().flex_1().min_w_0().pt(size(28.)).child(required));
        let has_none = self.firmwares.is_empty() && self.session.read(cx).key_set().is_some();
        v_flex().gap_2().child(choices).children(has_none.then(|| note(Tone::Warning, texts.firmware_no_keys, cx)))
    }

    /// What stands below the page and doesn't scroll. An empty page needs nothing.
    pub fn foot(&self, cx: &Context<Self>) -> Option<Div> {
        if self.list.read(cx).is_empty() {
            return None;
        }
        let session = self.session.read(cx);
        let (texts, obstacle) = (session.texts(), self.list.read(cx).obstacle(session));
        let start = start_button(texts.start_lower, self.can_start(cx), obstacle);
        let start = start.on_click(cx.listener(|this, _, _, cx| this.start(cx)));
        let change = cx.listener(|this, _, window, cx| this.choose_output(window, cx));
        let output = Output { folder: &session.settings.folders.patched, space: self.space, obstacle, is_locked: self.is_locked(cx) };
        Some(foot(None, output, start, change, texts, cx))
    }
}

fn name_of(firmware: Firmware) -> SharedString {
    firmware.to_string().into()
}

impl Render for FirmwarePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let texts = session.texts();
        let choices = v_flex()
            .flex_none()
            .gap_4()
            .children(missing_keys(session, cx))
            .child(self.about(texts, cx))
            // Above the files, because a long list would push it out of sight.
            .child(self.choices(texts, cx));
        let list = self.list.read(cx);
        let (head, files) = if list.is_empty() {
            let zone = drop_zone(texts.drop_files, texts.drop_hint_packages, [choose_files(texts).primary()], cx);
            (page_head(texts.firmware, "", div(), cx), zone.into_any_element())
        } else {
            let clear = cx.listener(|this, _, _, cx| this.list.update(cx, |list, cx| list.clear(cx)));
            let tools = file_tools(texts, self.is_locked(cx), clear, [choose_files(texts)], window);
            (page_head(texts.firmware, list.count(texts), tools, cx), self.list.clone().into_any_element())
        };
        // All of it scrolls, because in a small window not all of it has room.
        page(head).child(scrolled("firmware", &self.scroll, v_flex().flex_1().gap_4().child(choices).child(files)))
    }
}
