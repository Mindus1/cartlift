//! The page that converts between containers.

use super::list::{FileList, ListChanged};
use super::parts::{
    Output, Space, choose_files, drop_zone, file_tools, foot, heading, is_narrow, missing_keys, muted, page, page_head, scrolled, segments,
    size, start_button, tool,
};
use super::pick::{self, Wanted, pick};
use super::session::{Origin, Session, SessionEvent};
use crate::engine::convert::{Convert, Target};
use crate::engine::job::Work;
use crate::texts::Texts;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, ScrollHandle, Task, Window, div};
use std::path::PathBuf;

const USUAL_LEVEL: i32 = 18;
const NAMES: [&str; 4] = ["NSP", "NSZ", "NUP", "NX"];

pub struct ConvertPage {
    session: Entity<Session>,
    list: Entity<FileList>,
    /// The position in `NAMES`.
    target: usize,
    level: i32,
    slider: Entity<SliderState>,
    space: Space,
    asking_disk: Task<()>,
    scroll: ScrollHandle,
}

impl ConvertPage {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let list = cx.new(|cx| FileList::new(session.clone(), Origin::Convert, cx));
        let slider = cx.new(|_| SliderState::new().min(1.0).max(22.0).step(1.0).default_value(USUAL_LEVEL as f32));
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&list, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&list, |this, _, _: &ListChanged, cx| this.check(cx)).detach();
        cx.subscribe(&session, |this, _, event: &SessionEvent, cx| {
            if matches!(event, SessionEvent::JobEnded(_)) {
                this.ask_disk(cx);
            }
        })
        .detach();
        cx.subscribe(&slider, |this, _, event: &SliderEvent, cx| {
            if let SliderEvent::Change(value) = event {
                this.level = value.start().round() as i32;
                this.list.update(cx, |list, cx| list.forget_endings(cx));
                cx.notify();
            }
        })
        .detach();
        let asking_disk = Task::ready(());
        let mut this = Self {
            session,
            list,
            target: 0,
            level: USUAL_LEVEL,
            slider,
            space: Space::default(),
            asking_disk,
            scroll: ScrollHandle::new(),
        };
        this.ask_disk(cx);
        this
    }

    #[cfg(test)]
    pub fn list(&self) -> Entity<FileList> {
        self.list.clone()
    }

    fn target(&self) -> Target {
        [Target::Nsp, Target::Nsz { level: self.level }, Target::Nup, Target::Nx][self.target]
    }

    fn is_from_packages(&self) -> bool {
        matches!(self.target(), Target::Nsp | Target::Nsz { .. })
    }

    fn work(&self, inputs: Vec<PathBuf>, cx: &Context<Self>) -> Convert {
        let folder = self.session.read(cx).settings.folders.converted.clone();
        Convert { inputs, folder, target: self.target() }
    }

    fn check(&mut self, cx: &mut Context<Self>) {
        let work = self.work(self.list.read(cx).paths.clone(), cx);
        self.list.update(cx, |list, cx| list.check(move || work.preview(), cx));
    }

    pub fn ask_disk(&mut self, cx: &mut Context<Self>) {
        let free = pick::free_space(self.session.read(cx).settings.folders.converted.clone(), cx);
        self.asking_disk = cx.spawn(async move |this, cx| {
            let free = free.await;
            let _ = this.update(cx, |this, cx| {
                this.space.free = free;
                cx.notify();
            });
        });
    }

    fn is_locked(&self, cx: &Context<Self>) -> bool {
        self.session.read(cx).is_working_for(Origin::Convert)
    }

    fn set_target(&mut self, target: usize, cx: &mut Context<Self>) {
        if self.target != target && !self.is_locked(cx) {
            self.target = target;
            let takes_folders = !self.is_from_packages();
            self.list.update(cx, |list, _| list.takes_folders = takes_folders);
            self.check(cx);
            cx.notify();
        }
    }

    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| list.add(paths, cx));
    }

    pub fn choose_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            return;
        }
        let filter = self.session.read(cx).texts().filter_packages;
        let endings = match self.target() {
            Target::Nup => &["nx"][..],
            Target::Nx => &["nup"],
            _ => pick::PACKAGES,
        };
        pick(Wanted::Files { filter, endings }, None, window, cx, Self::add);
    }

    fn choose_folders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = self.session.read(cx).settings.folders.extracted.clone();
        pick(Wanted::Folders, Some(&start), window, cx, Self::add);
    }

    fn choose_output(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let folder = self.session.read(cx).settings.folders.converted.clone();
        pick(Wanted::Folder, Some(&folder), window, cx, |this, mut chosen, cx| {
            let folder = chosen.remove(0);
            this.session.update(cx, |session, cx| session.change(|settings| settings.folders.converted = folder, cx));
            this.ask_disk(cx);
            this.check(cx);
        });
    }

    fn can_start(&self, cx: &Context<Self>) -> bool {
        self.session.read(cx).may_start() && !self.list.read(cx).ready().is_empty()
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if self.can_start(cx) {
            let work = self.work(self.list.read(cx).ready(), cx);
            self.list.update(cx, |list, cx| list.forget_endings(cx));
            self.session.update(cx, |session, cx| {
                session.start(Origin::Convert, work.folder.clone(), Work::Convert(work), cx);
            });
        }
    }

    /// Why the start button can't be pressed, if the page doesn't say it anyway.
    fn obstacle(&self, cx: &Context<Self>) -> Option<&'static str> {
        self.list.read(cx).obstacle(self.session.read(cx))
    }

    /// A folder can hold an extracted game, so it comes first where one can be packed.
    fn choose_buttons(&self, is_narrow: bool, texts: &'static Texts, cx: &Context<Self>) -> Vec<Button> {
        let folder = (!self.is_from_packages()).then(|| {
            let button = tool("choose-folder", IconName::FolderPlus, texts.choose_folder, is_narrow);
            button.on_click(cx.listener(|this, _, window, cx| this.choose_folders(window, cx)))
        });
        folder.into_iter().chain([choose_files(texts)]).collect()
    }

    fn target_choice(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let is_locked = self.is_locked(cx);
        let this = cx.weak_entity();
        let choose = move |chosen: usize, _: &mut Window, cx: &mut gpui_kit::App| {
            let _ = this.update(cx, |this, cx| this.set_target(chosen, cx));
        };
        let group = segments("target", texts.convert_to, NAMES, self.target, is_locked, choose, cx);
        let slider = Slider::new(&self.slider).horizontal().w(size(200.)).flex_none().accessibility_label(texts.level).disabled(is_locked);
        let level = h_flex()
            .gap_4()
            .child(div().flex_none().child(texts.level))
            .child(slider)
            .child(div().w(size(24.)).flex_none().child(self.level.to_string()))
            .child(muted(texts.level_hint, cx).min_w_0());
        v_flex()
            .gap_2()
            .child(heading(texts.convert_to))
            .child(h_flex().gap_4().child(group.flex_none()).child(muted(texts.about_target(self.target()), cx).min_w_0()))
            .when(matches!(self.target(), Target::Nsz { .. }), |this| this.child(level))
    }

    fn empty(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let (what, hint) = match self.target() {
            Target::Nup => (texts.drop_folder_or_nx, texts.drop_hint_folder),
            Target::Nx => (texts.drop_folder_or_nup, texts.drop_hint_folder),
            _ => (texts.drop_files, texts.drop_hint_packages),
        };
        let mut buttons = self.choose_buttons(false, texts, cx).into_iter();
        let main = buttons.next().map(|button| button.primary());
        drop_zone(what, hint, main.into_iter().chain(buttons.map(|button| button.outline())), cx)
    }

    /// What stands below the page and doesn't scroll. An empty page needs nothing.
    pub fn foot(&self, cx: &Context<Self>) -> Option<Div> {
        if self.list.read(cx).is_empty() {
            return None;
        }
        let session = self.session.read(cx);
        let (texts, obstacle) = (session.texts(), self.obstacle(cx));
        let start = start_button(texts.start_convert, self.can_start(cx), obstacle);
        let start = start.on_click(cx.listener(|this, _, _, cx| this.start(cx)));
        let change = cx.listener(|this, _, window, cx| this.choose_output(window, cx));
        let output = Output { folder: &session.settings.folders.converted, space: self.space, obstacle, is_locked: self.is_locked(cx) };
        Some(foot(None, output, start, change, texts, cx))
    }
}

impl Render for ConvertPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let texts = session.texts();
        // Only what is encrypted needs keys, and an NSZ becomes an NSP without them.
        let keys = missing_keys(session, cx).filter(|_| matches!(self.target(), Target::Nsz { .. }));
        let choices = v_flex().flex_none().px_6().pb_4().gap_4().children(keys).child(self.target_choice(texts, cx));
        let list = self.list.read(cx);
        if list.is_empty() {
            let zone = v_flex().flex_1().min_h_0().px_6().pb_6().child(self.empty(texts, cx));
            return page(page_head(texts.convert, "", div(), cx)).child(choices).child(zone);
        }
        let clear = cx.listener(|this, _, _, cx| this.list.update(cx, |list, cx| list.clear(cx)));
        let tools = file_tools(texts, self.is_locked(cx), clear, self.choose_buttons(is_narrow(window), texts, cx), window);
        let head = page_head(texts.convert, list.count(texts), tools, cx);
        page(head).child(choices).child(scrolled("list", &self.scroll, div().child(self.list.clone())))
    }
}
