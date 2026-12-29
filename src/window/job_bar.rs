//! The running or the last job, at the bottom of every page.

use super::parts::{LOG, SMALL, Tone, card, icon_button, is_low, muted, note, size};
use super::session::{Origin, Run, Session, SessionEvent};
use crate::engine::job::Outcome;
use crate::engine::monitor::{Entry, Problem};
use crate::texts::Texts;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Div, Entity, FocusHandle, Hsla, KeyDownEvent, ListSizingBehavior, Rems, SharedString, UniformListScrollHandle, Window, div,
    point, px, uniform_list,
};

/// More would push the page away. The log has them all.
const SHOWN_PROBLEMS: usize = 3;

/// The height of a line of the log.
const LINE: Rems = size(20.);
/// Closer to the end than this, somebody is reading the end of it.
const NEARLY: gpui_kit::Pixels = px(40.);

pub struct JobBar {
    session: Entity<Session>,
    scroll: UniformListScrollHandle,
    log_focus: FocusHandle,
    /// How long the log was when it was scrolled to its end.
    followed: usize,
}

impl JobBar {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |this, _, cx| {
            this.follow_log(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe(&session, |_, _, _: &SessionEvent, cx| cx.notify()).detach();
        Self { session, scroll: UniformListScrollHandle::new(), log_focus: cx.focus_handle(), followed: 0 }
    }

    /// Keeps the newest line in sight, unless the user reads further up.
    fn follow_log(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let length = session.run.as_ref().map_or(0, |run| run.monitor.report().log.len());
        let scroll = self.scroll.0.borrow().base_handle.clone();
        // The offset is negative.
        let is_at_end = self.followed == 0 || scroll.max_offset().y + scroll.offset().y <= NEARLY;
        if session.shows_log() && length != self.followed && is_at_end {
            self.scroll.scroll_to_item(length.saturating_sub(1), gpui_kit::ScrollStrategy::Bottom);
        }
        self.followed = length;
    }

    /// Without a mouse the log has to scroll, too.
    fn scroll_log(&mut self, key: &str, window: &Window, cx: &mut Context<Self>) {
        let line = LINE.to_pixels(window.rem_size());
        let scroll = self.scroll.0.borrow().base_handle.clone();
        let end = -scroll.max_offset().y;
        let at = scroll.offset();
        let y = match key {
            "up" => at.y + line,
            "down" => at.y - line,
            "pageup" => at.y + scroll.bounds().size.height,
            "pagedown" => at.y - scroll.bounds().size.height,
            "home" => px(0.),
            "end" => end,
            _ => return,
        };
        scroll.set_offset(point(at.x, y.min(px(0.)).max(end)));
        cx.notify();
    }

    fn log_button(&self, texts: &'static Texts, cx: &Context<Self>) -> Button {
        let is_shown = self.session.read(cx).shows_log();
        let button = Button::new("log").ghost().small().label(if is_shown { texts.hide_log } else { texts.show_log });
        let button = button.aria_expanded(is_shown).when(is_shown, |this| this.tooltip("Esc"));
        button.on_click(cx.listener(move |this, _, _, cx| this.show_log(!is_shown, cx)))
    }

    pub fn show_log(&mut self, is_wanted: bool, cx: &mut Context<Self>) {
        self.followed = 0;
        self.session.update(cx, |session, cx| {
            session.wants_log = is_wanted;
            cx.notify();
        });
    }

    fn running(&self, run: &Run, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let is_cancelled = run.monitor.is_cancelled();
        let step = match &run.monitor.report().step {
            _ if is_cancelled => texts.cancelling.to_owned(),
            Some(step) => texts.step(step),
            None => texts.starting.to_owned(),
        };
        // Not finished before it is finished.
        let percent = (run.monitor.progress() * 100.0).min(99.0).floor();
        let cancel = Button::new("cancel")
            .outline()
            .small()
            .label(texts.cancel)
            .disabled(is_cancelled)
            .on_click(cx.listener(|this, _, _, cx| this.session.update(cx, |session, cx| session.cancel(cx))));
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_4()
                    .child(div().flex_1().min_w_0().truncate().child(step))
                    .child(div().flex_none().child(format!("{percent}\u{A0}%")))
                    .child(self.log_button(texts, cx))
                    .child(cancel),
            )
            .child(Progress::new("progress").small().value(percent).accessibility_label(texts.progress))
    }

    fn ended(&self, run: &Run, outcome: &Outcome, texts: &'static Texts, window: &Window, cx: &Context<Self>) -> Div {
        let report = run.monitor.report();
        let (tone, text) = match outcome {
            Outcome::Done => (Tone::Good, texts.done.to_owned()),
            Outcome::DoneWithProblems => (Tone::Warning, (texts.done_with_problems)(report.problems)),
            Outcome::Failed(error) => (Tone::Bad, (texts.failed)(&texts.error(error))),
            Outcome::Cancelled if run.origin == Origin::Extract => (Tone::Neutral, texts.cancelled_extract.to_owned()),
            Outcome::Cancelled => (Tone::Neutral, texts.cancelled.to_owned()),
        };
        let folder = match &report.results[..] {
            // One extracted game has a folder of its own.
            [only] if run.origin == Origin::Extract => only.clone(),
            _ => run.folder.clone(),
        };
        let open = Button::new("open-folder")
            .outline()
            .small()
            .icon(IconName::FolderOpen)
            .label(texts.open_folder)
            .on_click(move |_, _, cx| cx.open_with_system(&folder));
        let close = icon_button("dismiss", IconName::X, texts.close);
        let close = close.on_click(cx.listener(|this, _, _, cx| this.session.update(cx, |session, cx| session.dismiss(cx))));
        let shown = if is_low(window) { 1 } else { SHOWN_PROBLEMS };
        let hidden = report.problems.saturating_sub(shown);
        let problems =
            report.first_problems().take(shown).map(|problem| div().line_clamp(3).child(problem_text(problem, texts)).into_any_element());
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .gap_4()
                    // Somebody who can't see it hears that it has ended.
                    .child(div().flex_1().min_w_0().child(note(tone, LiveRegion::new("job-end", text), cx)))
                    .child(self.log_button(texts, cx))
                    .when(!report.results.is_empty() || run.monitor.has_left_files(), |this| this.child(open))
                    .child(close),
            )
            // The log has them, too.
            .when(!self.session.read(cx).shows_log() && report.problems > 0, |this| {
                let hidden = (hidden > 0).then(|| muted((texts.more_problems)(hidden), cx));
                this.child(v_flex().gap_1().children(problems).children(hidden))
            })
    }

    fn log(&self, run: &Run, texts: &'static Texts, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        // The page needs some room, too.
        let height = if is_low(window) { size(80.) } else { size(160.) };
        let monitor = run.monitor.clone();
        let count = monitor.report().log.len();
        let colors: [Hsla; 3] = [cx.theme().muted_foreground, cx.theme().foreground, Tone::Warning.color(cx)];
        let (font, ring) = (cx.theme().mono_font_family.clone(), cx.theme().ring);
        let lines = uniform_list("log-lines", count, move |range, _, _| {
            let report = monitor.report();
            let lines = report.log.get(range.clone()).unwrap_or_default().iter();
            range
                .zip(lines)
                .map(|(index, entry)| {
                    let (color, text) = match entry {
                        Entry::Step(step) => (colors[0], texts.step(step)),
                        Entry::Wrote(path) => (colors[1], (texts.wrote)(&path.display().to_string())),
                        Entry::Problem(problem) => (colors[2], problem_text(problem, texts).to_string()),
                    };
                    let text = SharedString::from(text);
                    let whole = text.clone();
                    div()
                        .id(("line", index))
                        .h(LINE)
                        .truncate()
                        .text_color(color)
                        .tooltip(move |window, cx| Tooltip::new(whole.clone()).max_w(size(560.)).build(window, cx))
                        .child(text)
                })
                .collect::<Vec<_>>()
        });
        card(cx)
            .id("log-area")
            .track_focus(&self.log_focus.clone().tab_stop(true))
            .focus_visible(|style| style.border_color(ring))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| this.scroll_log(&event.keystroke.key, window, cx)))
            .h(height)
            .px_4()
            .py_2()
            .font_family(font)
            .text_size(LOG)
            .child(lines.with_sizing_behavior(ListSizingBehavior::Auto).track_scroll(&self.scroll).size_full())
    }
}

/// The file comes first, then what is wrong with it.
fn problem_text(problem: &Problem, texts: &Texts) -> SharedString {
    format!("{}: {}", problem.file, texts.error(&problem.error)).into()
}

impl Render for JobBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let texts = session.texts();
        let Some(run) = &session.run else { return div() };
        let state = match &run.outcome {
            None => self.running(run, texts, cx),
            Some(outcome) => self.ended(run, outcome, texts, window, cx),
        };
        v_flex()
            .flex_none()
            .w_full()
            .px_6()
            .py_4()
            .gap_3()
            .border_t_1()
            .border_color(cx.theme().border)
            .text_size(SMALL)
            .child(state)
            .when(session.shows_log(), |this| this.child(self.log(run, texts, window, cx)))
    }
}
