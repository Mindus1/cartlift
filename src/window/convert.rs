//! The page that converts between containers.

use super::list::{FileList, ListChanged};
use super::parts::{Space, drop_area, heading, missing_keys, muted, output_row};
use super::pick::{self, Wanted, pick};
use super::session::{Origin, Session, SessionEvent};
use crate::engine::convert::{Convert, Target};
use crate::engine::job::Work;
use crate::texts::Texts;
use gpui_kit::component::button::{Button, ButtonVariants as _, Toggle, ToggleGroup, ToggleVariants as _};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Entity, ExternalPaths, ScrollHandle, Task, Window, div, px};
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

impl gpui_kit::EventEmitter<super::OpenSettings> for ConvertPage {}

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
            self.check(cx);
            cx.notify();
        }
    }

    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| list.add(paths, cx));
    }

    fn choose_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        !self.session.read(cx).is_working() && !self.list.read(cx).ready().is_empty()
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

    fn choose_buttons(&self, texts: &'static Texts, is_main: bool, cx: &Context<Self>) -> Vec<AnyElement> {
        let is_locked = self.is_locked(cx);
        let mut buttons = Vec::new();
        if !self.is_from_packages() {
            let button = Button::new("choose-folder").label(texts.choose_folder).disabled(is_locked);
            let button = if is_main { button.primary() } else { button.outline().small() };
            buttons.push(button.on_click(cx.listener(|this, _, window, cx| this.choose_folders(window, cx))).into_any_element());
        }
        let button = Button::new("choose-files").label(texts.choose_files).disabled(is_locked);
        let button = match (is_main, buttons.is_empty()) {
            (true, true) => button.primary(),
            (true, false) => button.outline(),
            _ => button.outline().small(),
        };
        buttons.push(button.on_click(cx.listener(|this, _, window, cx| this.choose_files(window, cx))).into_any_element());
        buttons
    }

    fn target_choice(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let is_locked = self.is_locked(cx);
        let toggles = NAMES
            .iter()
            .enumerate()
            .map(|(index, name)| Toggle::new(("target", index)).label(*name).checked(index == self.target).disabled(is_locked));
        let current = self.target;
        let group =
            ToggleGroup::new("target").segmented().single().outline().accessibility_label(texts.convert_to).children(toggles).on_click(
                cx.listener(move |this, states: &Vec<bool>, _, cx| {
                    // A click on the chosen one leaves it chosen.
                    let chosen = states.iter().position(|on| *on).unwrap_or(current);
                    this.set_target(chosen, cx);
                    cx.notify();
                }),
            );
        let level = h_flex()
            .gap_4()
            .child(div().text_sm().flex_none().child(texts.level))
            .child(Slider::new(&self.slider).horizontal().w(px(200.)).flex_none().accessibility_label(texts.level).disabled(is_locked))
            .child(div().text_sm().w(px(24.)).flex_none().child(self.level.to_string()))
            .child(muted(texts.level_hint, cx).min_w_0());
        v_flex()
            .gap_2()
            .child(heading(texts.convert_to))
            .child(h_flex().gap_4().flex_wrap().child(group).child(muted(texts.about_target(self.target()), cx)))
            .when(matches!(self.target(), Target::Nsz { .. }), |this| this.child(level))
    }

    fn empty(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let (title, hint) = match self.target() {
            Target::Nup => (texts.drop_folder_or_nx, texts.drop_hint_folder),
            Target::Nx => (texts.drop_folder_or_nup, texts.drop_hint_folder),
            _ => (texts.drop_files, texts.drop_hint_packages),
        };
        v_flex().flex_1().min_h_0().px_6().pb_6().child(drop_area(title, hint, self.choose_buttons(texts, true, cx), cx))
    }

    fn filled(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let is_locked = self.is_locked(cx);
        let clear = Button::new("remove-all")
            .ghost()
            .small()
            .label(texts.remove_all)
            .disabled(is_locked)
            .on_click(cx.listener(|this, _, _, cx| this.list.update(cx, |list, cx| list.clear(cx))));
        let start = Button::new("start")
            .primary()
            .label(texts.start_convert)
            .disabled(!self.can_start(cx))
            .when(self.session.read(cx).is_working() && !is_locked, |this| this.tooltip(texts.busy))
            .on_click(cx.listener(|this, _, _, cx| this.start(cx)));
        let change = cx.listener(|this, _, window, cx| this.choose_output(window, cx));
        let folder = &self.session.read(cx).settings.folders.converted;
        v_flex()
            .flex_1()
            .min_h_0()
            .child(h_flex().flex_none().px_6().gap_2().children(self.choose_buttons(texts, false, cx)).child(clear))
            .child(super::scrolled(super::padded_list(&self.list, &self.scroll), &self.scroll))
            .child(
                div()
                    .flex_none()
                    .px_6()
                    .py_4()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(output_row(folder, self.space, texts, is_locked, change, start, cx)),
            )
    }
}

impl Render for ConvertPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let texts = self.session.read(cx).texts();
        let accent = cx.theme().accent;
        let open = cx.listener(|_, _, _, cx| cx.emit(super::OpenSettings));
        // Only what is encrypted needs keys, and an NSZ becomes an NSP without them.
        let banner = matches!(self.target(), Target::Nsz { .. }).then(|| missing_keys(&self.session, open, cx)).flatten();
        let content = if self.list.read(cx).is_empty() { self.empty(texts, cx) } else { self.filled(texts, cx) };
        v_flex()
            .id("convert-page")
            .size_full()
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(accent))
            .on_drop(cx.listener(|this, dropped: &ExternalPaths, _, cx| this.add(dropped.paths().to_vec(), cx)))
            .child(v_flex().flex_none().px_6().pt_6().pb_4().gap_4().children(banner).child(self.target_choice(texts, cx)))
            .child(content)
    }
}
