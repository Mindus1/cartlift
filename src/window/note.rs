//! The short sentence at the lower edge that says what was just taken away, with the way back. A new one takes the place of the one
//! before. The kit's notification can't be it, because it slides in from afar.

use super::Shell;
use super::parts::{Motion, ROUND_FLOATING, size};
use super::session::Origin;
use gpui_kit::assets::IconName;
use gpui_kit::base::motion::{Presence, Transition};
use gpui_kit::component::button::Button;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FocusHandle, SharedString, Task, Window, deferred, div, px};
use std::rc::Rc;
use std::time::Duration;

/// How long it takes to decide against something.
const STAYS: Duration = Duration::from_secs(8);
/// A long sentence needs more than that.
const FOR_A_LETTER: Duration = Duration::from_millis(80);
/// Whoever is on it needs it for longer.
const AGAIN: Duration = Duration::from_secs(1);
/// How far it rises when it comes.
const RISE: f32 = 8.;

/// What was done, and how it is taken back.
#[derive(Clone)]
pub struct Said {
    pub text: SharedString,
    pub undo: Rc<dyn Fn(&mut App)>,
    /// The page whose list it is about. A job there needs the list as it is.
    pub origin: Option<Origin>,
}

pub(super) struct Note {
    said: Said,
    number: usize,
    is_going: bool,
    is_pointed: bool,
    focus: FocusHandle,
    _waiting: Task<()>,
}

impl Shell {
    pub(super) fn say(&mut self, said: Said, window: &mut Window, cx: &mut Context<Self>) {
        let mut stays = STAYS.max(FOR_A_LETTER * said.text.chars().count() as u32);
        let waiting = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(stays).await;
                let is_needed = this.update_in(cx, |this, window, cx| {
                    let is_needed = this.note.as_ref().is_some_and(|note| note.is_pointed || note.focus.contains_focused(window, cx));
                    if !is_needed {
                        this.let_note_go(cx);
                    }
                    is_needed
                });
                if !is_needed.unwrap_or(false) {
                    return;
                }
                stays = AGAIN;
            }
        });
        self.notes += 1;
        let (number, focus) = (self.notes, cx.focus_handle());
        self.note = Some(Note { said, number, is_going: false, is_pointed: false, focus, _waiting: waiting });
        cx.notify();
    }

    /// Whether there was one to let go.
    pub(super) fn let_note_go(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(note) = self.note.as_mut().filter(|note| !note.is_going) else { return false };
        note.is_going = true;
        let (number, leaves) = (note.number, Motion::Leave.duration(cx));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(leaves).await;
            let _ = this.update(cx, |this, cx| {
                this.note.take_if(|note| note.number == number);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
        true
    }

    /// A list that is being worked through can't change, so the way back is closed.
    pub(super) fn let_note_about_go(&mut self, origin: Origin, cx: &mut Context<Self>) {
        if self.note.as_ref().is_some_and(|note| note.said.origin == Some(origin)) {
            self.let_note_go(cx);
        }
    }

    /// Takes back what was said last, as long as that can be seen.
    pub(super) fn take_back(&mut self, cx: &mut Context<Self>) {
        if let Some(undo) = self.note.as_ref().map(|note| note.said.undo.clone())
            && self.let_note_go(cx)
        {
            undo(cx);
        }
    }

    #[cfg(test)]
    pub(super) fn said(&self) -> Option<SharedString> {
        self.note.as_ref().filter(|note| !note.is_going).map(|note| note.said.text.clone())
    }

    pub(super) fn note(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let note = self.note.as_ref()?;
        let motion = if note.is_going { Motion::Leave } else { Motion::Enter };
        let seen = Presence::new(SharedString::from(format!("note-{}", note.number)), !note.is_going)
            .transition(Transition::new(motion.duration(cx)))
            .sample(window, cx)
            .progress;
        let texts = self.session.read(cx).texts();
        let undo = Button::new("undo").outline().icon(IconName::Undo2).label(texts.undo);
        let undo = undo.flex_none().tooltip(texts.with_ctrl("Z")).on_click(cx.listener(|this, _, _, cx| this.take_back(cx)));
        let sheet = h_flex()
            .id("note")
            .track_focus(&note.focus)
            .occlude()
            .max_w(size(560.))
            .pl_4()
            .pr_2()
            .py_2()
            .gap_4()
            .rounded(ROUND_FLOATING)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().popover)
            // It lies above the page without darkening it, so it needs one.
            .shadow_lg()
            .opacity(seen)
            .on_hover(cx.listener(|this, is_over: &bool, _, _| this.note.iter_mut().for_each(|note| note.is_pointed = *is_over)))
            // A screen reader says it without going there.
            .child(LiveRegion::new(("said", note.number), note.said.text.clone()).min_w_0())
            .child(undo);
        let place = div().absolute().left_0().right_0().bottom(px(24. - RISE * (1. - seen))).flex().justify_center().px_4();
        Some(deferred(place.child(sheet)))
    }
}
