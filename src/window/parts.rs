//! The pieces that all pages are made of. A page never writes them out again: a copy drifts, an import can't.
//! Buttons, fields, menus, tooltips and progress are the kit's.

use super::session::{Keys, Session};
use super::{ChooseFiles, OpenSettings};
use crate::engine::error::Error;
use crate::texts::Texts;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _, Toggle, ToggleGroup, ToggleVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, Div, ElementId, ExternalPaths, Hsla, Pixels, Rems, Role, ScrollHandle, SharedString, Stateful, Window, div, px, rems,
};
use std::path::Path;
use std::time::Duration;

/// One rem at the usual text size of the system. Everything that holds text is measured in it, so it grows with the text.
pub const REM: f32 = 16.;

pub const fn size(pixels: f32) -> Rems {
    rems(pixels / REM)
}

pub const TITLE: Rems = size(22.);
pub const BODY: Rems = size(14.);
pub const SMALL: Rems = size(13.);
/// Only for the log, whose lines are many and look alike.
pub const LOG: Rems = size(12.);

/// Corners: of small things inside of others, and of what floats above a page. The ones between them are the theme's: `radius` is 6
/// and `radius_lg` 10.
pub const ROUND_SMALL: Pixels = px(4.);
pub const ROUND_FLOATING: Pixels = px(14.);

pub const SIDEBAR: Rems = size(240.);
/// A sentence and its button have to be seen together, so nothing on a page of settings gets wider.
pub const READABLE: Rems = size(680.);

/// The sheet below a page. What stands on it can tell by this name that files are held over any part of it.
pub const SHEET: &str = "sheet";

/// How long something of our own takes; `load_theme` tells the kit the same. Without motion it is nothing, and nothing can move around
/// that.
#[derive(Clone, Copy, Debug)]
pub enum Motion {
    /// Something comes.
    Enter,
    /// Something goes. That interests nobody for long.
    Leave,
}

impl Motion {
    pub fn duration(self, cx: &App) -> Duration {
        if cx.reduce_motion() {
            return Duration::ZERO;
        }
        Duration::from_millis(match self {
            Self::Enter => 200,
            Self::Leave => 120,
        })
    }
}

/// Whether there is only room for what matters most.
pub fn is_low(window: &Window) -> bool {
    window.viewport_size().height < size(640.).to_pixels(window.rem_size())
}

/// Whether the words of all buttons in the head of a page have no room beside each other, in every language.
pub fn is_narrow(window: &Window) -> bool {
    window.viewport_size().width < size(960.).to_pixels(window.rem_size())
}

/// A page begins with its head. Each part below brings the space at its sides and under it along, so that what scrolls does that to
/// the edges of the sheet.
pub fn page(head: Div) -> Div {
    v_flex().size_full().child(div().flex_none().px_6().pt_6().pb_4().child(head))
}

/// The name of a page, how much is on it, and at the end what can be done with that. It has the same place and height on every page,
/// so that nothing jumps from one to the next.
pub fn page_head(name: impl Into<SharedString>, about: impl Into<SharedString>, tools: impl IntoElement, cx: &App) -> Div {
    let name = name.into();
    let title = div().id("title").role(Role::Heading).aria_level(1).aria_label(name.clone()).text_size(TITLE).font_semibold();
    // GPUI aligns boxes, not the lines that letters stand on. With these two heights both texts stand on the same one.
    let (title, about) = (title.line_height(size(28.)).child(name), muted(about, cx).line_height(size(20.)));
    let start = h_flex().flex_grow(1.).min_w_0().items_end().gap_3().child(title).child(about);
    // With very large text the tools go below the name instead of over the edge.
    h_flex().flex_wrap().min_h(size(32.)).gap_x_4().gap_y_2().child(start).child(tools)
}

/// The tools of a page with files: takes all of them off it, or adds some.
pub fn file_tools(
    texts: &'static Texts,
    is_locked: bool,
    remove_all: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    choose: impl IntoIterator<Item = Button>,
    window: &Window,
) -> Div {
    let clear = tool("remove-all", IconName::ListX, texts.remove_all, is_narrow(window)).ghost();
    let clear = clear.disabled(is_locked).on_click(remove_all);
    h_flex().gap_2().child(clear).children(choose.into_iter().map(|button| button.outline().disabled(is_locked)))
}

/// One that becomes an icon where its words have no room.
pub fn tool(id: &'static str, icon: IconName, label: &'static str, is_narrow: bool) -> Button {
    let button = Button::new(id);
    if is_narrow { button.icon(icon).accessibility_label(label).tooltip(label) } else { button.label(label) }
}

/// The button and the key start the same.
pub fn choose_files(texts: &'static Texts) -> Button {
    let button = Button::new("choose-files").label(texts.choose_files).tooltip(texts.with_ctrl("O"));
    button.on_click(|_, window, cx| window.dispatch_action(Box::new(ChooseFiles), cx))
}

pub fn heading(text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div().id(text.clone()).role(Role::Heading).aria_level(2).aria_label(text.clone()).font_semibold().child(text)
}

/// What says more about a checkbox. The kit cuts off what hangs below the last line of it.
pub fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    muted(text, cx).pb_1()
}

/// What says more about something else.
pub fn muted(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_size(SMALL).text_color(cx.theme().muted_foreground).child(text.into())
}

/// One line that ends in dots if it has to, with the whole text on hover.
pub fn whole_on_hover(line: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    let line = line.min_w_0().truncate().child(text.clone());
    line.tooltip(move |window, cx| Tooltip::new(text.clone()).max_w(size(560.)).build(window, cx))
}

/// Paths, IDs and names of files: what has to be typed exactly.
pub fn mono(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    whole_on_hover(div().id(id.into()).font_family(cx.theme().mono_font_family.clone()).text_size(SMALL), text)
}

/// A state with its color and its sign, so that the color isn't all there is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Good,
    Warning,
    Bad,
    Neutral,
}

impl Tone {
    pub fn color(self, cx: &App) -> Hsla {
        match self {
            Self::Good => cx.theme().success,
            Self::Warning => cx.theme().warning,
            Self::Bad => cx.theme().danger,
            Self::Neutral => cx.theme().muted_foreground,
        }
    }

    fn icon(self) -> Option<IconName> {
        match self {
            Self::Good => Some(IconName::CircleCheck),
            Self::Warning => Some(IconName::TriangleAlert),
            Self::Bad => Some(IconName::CircleX),
            Self::Neutral => None,
        }
    }
}

/// A sentence with the sign of its tone in front.
pub fn note(tone: Tone, text: impl IntoElement, cx: &App) -> Div {
    let sign = |icon| h_flex().h(size(20.)).flex_none().child(Icon::new(icon).small());
    h_flex()
        .items_start()
        .gap_2()
        .text_size(SMALL)
        .line_height(size(20.))
        .text_color(tone.color(cx))
        // As high as a line, so that the sign stands beside the first one.
        .children(tone.icon().map(sign))
        .child(div().min_w_0().child(text))
}

/// Why a file can't be used. Missing keys are already explained above the files.
pub fn file_trouble(error: &Error, texts: &Texts, cx: &App) -> Div {
    match error {
        Error::NoKeys => muted(texts.no_keys, cx),
        error => note(Tone::Bad, texts.error(error), cx),
    }
}

/// What belongs together, like the rows of a list.
pub fn card(cx: &App) -> Div {
    let theme = cx.theme();
    v_flex().flex_none().w_full().min_w_0().border_1().border_color(theme.border).rounded(theme.radius_lg).bg(theme.group_box)
}

/// Rows below each other with a line between two of them.
pub fn rows(rows: impl IntoIterator<Item = Div>, cx: &App) -> Div {
    let line = cx.theme().border;
    let row = |(index, row): (usize, Div)| row.px_4().py_3().when(index > 0, |this| this.border_t_1().border_color(line));
    card(cx).children(rows.into_iter().enumerate().map(row))
}

/// The large area of an empty page: what goes there, what else there is to know, and the buttons that do the same.
pub fn drop_zone(what: &'static str, hint: &'static str, buttons: impl IntoIterator<Item = Button>, cx: &App) -> Div {
    let accent = cx.theme().ring;
    let words = v_flex().items_center().gap_1().text_center().child(heading(what)).child(muted(hint, cx).max_w(size(440.)));
    let area = v_flex()
        .flex_1()
        .min_h(size(200.))
        .items_center()
        .justify_center()
        .gap_4()
        .p_6()
        .border_1()
        .border_dashed()
        .border_color(cx.theme().input)
        .rounded(cx.theme().radius_lg)
        // The whole sheet takes files, so the edge shows it wherever they are. Without a group of its own, GPUI wouldn't look at what is
        // held over this.
        .group("drop-zone")
        .group_drag_over::<ExternalPaths>(SHEET, |style| style.border_color(accent))
        .child(Icon::new(IconName::FolderInput).size(size(24.)).text_color(cx.theme().muted_foreground))
        .child(words)
        .child(h_flex().gap_2().children(buttons));
    v_flex().flex_1().child(area)
}

/// A button that only shows an icon. Its name is in the tooltip, and a screen reader says it.
pub fn icon_button(id: impl Into<ElementId>, icon: IconName, label: impl Into<SharedString>) -> Button {
    let label = label.into();
    Button::new(id).ghost().small().icon(icon).accessibility_label(label.clone()).tooltip(label)
}

/// What lies behind something that is chosen. The kit's `accent` is what lies under the pointer, see `load_theme`.
pub fn chosen_ground(cx: &App) -> Hsla {
    cx.theme().sidebar_accent
}

/// One of a few values, all in sight. Four at most, more go into a select.
pub fn segments(
    id: &'static str,
    label: &'static str,
    options: impl IntoIterator<Item = &'static str>,
    chosen: usize,
    is_locked: bool,
    choose: impl Fn(usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> ToggleGroup {
    let toggle = |(index, option)| {
        let is_chosen = index == chosen;
        let toggle = Toggle::new((id, index)).label(option).checked(is_chosen).disabled(is_locked);
        toggle.when(is_chosen, |this| this.bg(chosen_ground(cx)))
    };
    ToggleGroup::new(id)
        .segmented()
        .single()
        .outline()
        .accessibility_label(label)
        .children(options.into_iter().enumerate().map(toggle))
        // A click on the chosen one would leave none, but a value stays chosen.
        .on_click(move |states, window, cx| {
            states.iter().enumerate().filter(|(index, is_on)| **is_on && *index != chosen).for_each(|(index, _)| choose(index, window, cx));
        })
}

/// A piece of the shape that something has while it loads.
pub fn bar(width: f32, height: f32) -> Skeleton {
    Skeleton::new().w(size(width)).max_w_full().h(size(height)).rounded(ROUND_SMALL)
}

/// What scrolls below the head of a page, with its bar at the edge of the sheet. It is at least as high as the room it has.
pub fn scrolled(id: impl Into<ElementId>, scroll: &ScrollHandle, content: Div) -> Div {
    let content = v_flex().min_h_full().px_6().pb_6().child(content);
    let area = div().id(id.into()).size_full().overflow_y_scroll().track_scroll(scroll).child(content);
    div().relative().flex_1().w_full().min_h_0().child(area).vertical_scrollbar(scroll)
}

/// Free space, or how much of it is needed and whether that is too much.
#[derive(Clone, Copy, Default)]
pub struct Space {
    pub needed: Option<u64>,
    pub free: Option<u64>,
}

impl Space {
    pub fn is_too_small(&self) -> bool {
        matches!((self.needed, self.free), (Some(needed), Some(free)) if needed > free)
    }
}

/// The main button of a page. If it can't be pressed and nothing else on the page says why, `obstacle` does.
pub fn start_button(label: &'static str, is_possible: bool, obstacle: Option<&'static str>) -> Button {
    let button = Button::new("start").primary().flex_none().label(label).disabled(!is_possible);
    button.when_some(obstacle, |this, obstacle| this.tooltip(obstacle))
}

/// Where the results of a page go, and what is in the way of making them.
pub struct Output<'a> {
    pub folder: &'a Path,
    pub space: Space,
    pub obstacle: Option<&'static str>,
    pub is_locked: bool,
}

/// The foot of a page: what the job needs to know, and at the end the button that starts it. What scrolls goes below its line.
pub fn foot(
    choices: Option<Div>,
    output: Output,
    start: Button,
    on_change: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    texts: &'static Texts,
    cx: &App,
) -> Div {
    let change = Button::new("change-folder").outline().small().flex_none().label(texts.change).disabled(output.is_locked);
    let change = change.accessibility_label(format!("{}: {}", texts.save_to, texts.change)).on_click(on_change);
    let folder = h_flex().gap_2().min_w_0().child(mono("output-folder", output.folder.display().to_string(), cx)).child(change);
    let space = output.space;
    let about = match output.obstacle {
        Some(obstacle) => note(Tone::Neutral, obstacle, cx),
        None => {
            let tone = if space.is_too_small() { Tone::Warning } else { Tone::Neutral };
            note(tone, texts.space_line(space.needed, space.free).unwrap_or_else(|| "\u{A0}".into()), cx)
        }
    };
    let words = v_flex().flex_1().min_w_0().gap_1().child(heading(texts.save_to)).child(folder).child(about);
    let row = h_flex().w_full().gap_4().items_end().child(words).child(start);
    v_flex().flex_none().px_6().pt_4().pb_6().gap_4().border_t_1().border_color(cx.theme().border).children(choices).child(row)
}

/// Shown where packages are needed and no keys are there.
pub fn missing_keys(session: &Session, cx: &App) -> Option<Div> {
    if session.key_set().is_some() || session.are_keys_being_read() {
        return None;
    }
    let texts = session.texts();
    let trouble = match &session.keys {
        Keys::Failed(error) => key_trouble(error, texts),
        _ => texts.no_keys_text.into(),
    };
    let open = Button::new("open-settings").outline().small().label(texts.open_settings).tooltip(texts.with_ctrl(","));
    let open = open.on_click(|_, window, cx| window.dispatch_action(Box::new(OpenSettings), cx));
    let words = v_flex().gap_1().child(note(Tone::Warning, texts.no_keys_title, cx).font_semibold()).child(muted(trouble, cx));
    Some(card(cx).p_4().gap_3().child(words).child(h_flex().child(open)))
}

/// About a key file, so it doesn't have to be named.
pub fn key_trouble(error: &Error, texts: &Texts) -> String {
    match error {
        Error::Io(error) if error.kind() == std::io::ErrorKind::NotFound => texts.file_gone.into(),
        error => texts.error(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Appearance, Motion as Moves};
    use crate::window::{apply_appearance, apply_motion, load_theme};
    use gpui_kit::{Rgba, TestAppContext};

    /// WCAG 2.1 AA: for text, and for what isn't text but says something.
    const TEXT: f32 = 4.5;
    const SHAPE: f32 = 3.;

    fn contrast(front: Hsla, ground: Hsla) -> f32 {
        let light = |color: Hsla| {
            let part = |value: f32| if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) };
            let Rgba { r, g, b, .. } = color.into();
            0.2126 * part(r) + 0.7152 * part(g) + 0.0722 * part(b) + 0.05
        };
        let (front, ground) = (light(front), light(ground));
        front.max(ground) / front.min(ground)
    }

    /// Whatever is drawn on something else, as the kit reads it from the theme. A new pair belongs in here.
    #[gpui_kit::test]
    fn everything_can_be_read_in_light_and_dark(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            load_theme(1., cx);
            for appearance in [Appearance::Light, Appearance::Dark] {
                apply_appearance(appearance, cx);
                let t = cx.theme();
                let mut pairs = Vec::new();
                for (name, ground) in [
                    ("page", t.background),
                    ("page with files over it", t.background.blend(t.drop_target)),
                    ("frame", t.sidebar),
                    ("card", t.group_box),
                    ("popover", t.popover),
                    ("muted", t.muted),
                    ("what is under the pointer", t.accent),
                    ("chosen", chosen_ground(cx)),
                ] {
                    pairs.push((format!("text on {name}"), t.foreground, ground, TEXT));
                    pairs.push((format!("quiet text on {name}"), t.muted_foreground, ground, TEXT));
                    pairs.push((format!("ring on {name}"), t.ring, ground, SHAPE));
                }
                for (name, ground) in [("page", t.background), ("frame", t.sidebar), ("card", t.group_box), ("popover", t.popover)] {
                    pairs.push((format!("link on {name}"), t.link, ground, TEXT));
                    for tone in [Tone::Good, Tone::Warning, Tone::Bad] {
                        pairs.push((format!("{tone:?} on {name}"), tone.color(cx), ground, TEXT));
                    }
                }
                for (name, front, grounds) in [
                    ("primary", t.primary_foreground, [t.primary, t.primary_hover, t.primary_active]),
                    ("secondary", t.secondary_foreground, [t.secondary, t.secondary_hover, t.secondary_active]),
                    ("danger", t.button_danger_foreground, [t.button_danger, t.button_danger_hover, t.button_danger_active]),
                ] {
                    pairs.extend(grounds.map(|ground| (format!("the button {name}"), front, ground, TEXT)));
                }
                let pale = pairs.into_iter().filter(|(_, front, ground, least)| contrast(*front, *ground) < *least);
                let pale: Vec<_> = pale.map(|(name, front, ground, _)| format!("{name}: {:.2}", contrast(front, ground))).collect();
                assert!(pale.is_empty(), "{appearance:?}: {pale:#?}");
            }
        });
    }

    #[gpui_kit::test]
    fn nothing_moves_if_nothing_should(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            apply_motion(Moves::On, cx);
            let motions = [Motion::Enter, Motion::Leave];
            assert!(motions.iter().all(|motion| (100..=250).contains(&motion.duration(cx).as_millis())));
            apply_motion(Moves::Off, cx);
            assert!(motions.iter().all(|motion| motion.duration(cx).is_zero()));
        });
    }
}
