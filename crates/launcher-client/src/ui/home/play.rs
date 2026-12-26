//! PLAY, in every state the game can be in.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, div, px};

use super::super::app::{Launcher, PlayState};
use super::super::look::Look;
use super::super::widgets::{bar, pixel, reachable, surface};
use crate::lang::{Msg, t};

impl Launcher {
    /// PLAY, and while the game is being set up, how far along that is.
    /// Fills its parent.
    pub(super) fn play_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = &cx.theme().colors;
        let (accent, ink, lit, background, border, dim, danger) = (
            c.primary,
            c.primary_foreground,
            c.primary_hover,
            surface(cx),
            c.border,
            c.muted_foreground,
            c.danger,
        );
        let ready = self.selected().is_some();
        let base = div().id("play").size_full().overflow_hidden();
        let word = |text: &'static str, size: f32| {
            div()
                .h_flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(pixel(text, size))
        };
        let start = cx.listener(|this, _: &ClickEvent, window, cx| this.play(window, cx));
        match &self.play {
            PlayState::Idle if ready => reachable(base, cx)
                .bg(accent)
                .text_color(ink)
                .cursor_pointer()
                .hover(move |style| style.bg(lit))
                .active(|style| style.opacity(0.85))
                .on_click(start)
                .child(word(t(Msg::Play), 32.))
                .into_any_element(),
            PlayState::Idle => base
                .bg(border)
                .text_color(dim)
                .child(word(t(Msg::Play), 32.))
                .into_any_element(),
            PlayState::Working { label, progress } => base
                .v_flex()
                .justify_center()
                .gap_3()
                .px_5()
                .bg(background)
                .child(div().truncate().child(label.clone()))
                // The hotbar has a bar of its own, across the window.
                .when(!Look::current(cx).floats(), |el| {
                    el.child(bar("play-progress", *progress, accent, cx))
                })
                .into_any_element(),
            PlayState::Running => base
                .bg(background)
                .text_color(accent)
                .child(word(t(Msg::Playing), 16.))
                .into_any_element(),
            PlayState::Failed(reason) => {
                // Two lines rarely hold the path of a log; the rest is in
                // the tooltip.
                let whole = reason.clone();
                reachable(base, cx)
                    .v_flex()
                    .justify_center()
                    .gap_2()
                    .px_4()
                    .bg(background)
                    .cursor_pointer()
                    .hover(move |style| style.bg(border))
                    .tooltip(move |window, cx| {
                        let whole = whole.clone();
                        Tooltip::element(move |_, _| div().max_w(px(420.)).child(whole.clone()))
                            .build(window, cx)
                    })
                    .on_click(start)
                    .child(
                        div()
                            .text_xs()
                            .text_color(danger)
                            .line_clamp(2)
                            .child(reason.clone()),
                    )
                    .child(pixel(t(Msg::TryAgain), 8.).text_color(accent))
                    .into_any_element()
            }
        }
    }
}
