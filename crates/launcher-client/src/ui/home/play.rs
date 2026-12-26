//! PLAY, in every state the game can be in.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, Window, div, px};

use super::super::app::{Launcher, PlayState};
use super::super::motion::hover;
use super::super::widgets::{ROUND, bar, lifted, lit, reachable, rim, surface, title};
use crate::lang::{Msg, t};

/// How tall PLAY is in every look.
pub(super) const PLAY_HEIGHT: f32 = 68.;

impl Launcher {
    /// PLAY, and while the game is being set up, how far along that is.
    /// As wide as its parent.
    pub(super) fn play_button(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (over, on_hover) = hover("play", window, cx);
        let c = &cx.theme().colors;
        let (accent, ink, bright, dim, danger) = (
            c.primary,
            c.primary_foreground,
            c.primary_hover,
            c.muted_foreground,
            c.danger,
        );
        let ready = self.selected().is_some();
        let base = div()
            .id("play")
            .w_full()
            .h(px(PLAY_HEIGHT))
            .rounded(ROUND)
            .shadow(lifted());
        // The states that say something say it on a panel.
        let plate = |cx: &Context<Self>| {
            div()
                .v_flex()
                .size_full()
                .justify_center()
                .rounded(ROUND)
                .border_1()
                .border_color(rim(cx))
                .bg(surface(cx))
                .px_5()
        };
        let word = |text: &'static str, size: f32| {
            div()
                .h_flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(title(text, size))
        };
        let start = cx.listener(|this, _: &ClickEvent, window, cx| this.play(window, cx));
        match &self.play {
            PlayState::Idle if ready => reachable(base, cx)
                .bg(accent.blend(bright.opacity(over)))
                .on_hover(on_hover)
                .text_color(ink)
                .cursor_pointer()
                .active(|style| style.opacity(0.88))
                .on_click(start)
                .child(word(t(Msg::Play), 26. + 1.5 * over))
                .into_any_element(),
            PlayState::Idle => base
                .child(plate(cx).text_color(dim).child(word(t(Msg::Play), 26.)))
                .into_any_element(),
            PlayState::Working { label, progress } => base
                .child(
                    plate(cx)
                        .gap_2p5()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .truncate()
                                .child(label.clone()),
                        )
                        .child(bar("play-progress", *progress, accent, window, cx)),
                )
                .into_any_element(),
            PlayState::Running => base
                .child(plate(cx).child(word(t(Msg::Playing), 18.)))
                .into_any_element(),
            PlayState::Failed(reason) => {
                // Two lines rarely hold the path of a log; the rest is in
                // the tooltip.
                let whole = reason.clone();
                let over = lit(cx);
                reachable(base, cx)
                    .cursor_pointer()
                    .tooltip(move |window, cx| {
                        let whole = whole.clone();
                        Tooltip::element(move |_, _| div().max_w(px(420.)).child(whole.clone()))
                            .build(window, cx)
                    })
                    .on_click(start)
                    .child(
                        plate(cx)
                            .gap_1()
                            .hover(move |style| style.border_color(over))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(danger)
                                    .truncate()
                                    .child(reason.clone()),
                            )
                            .child(div().font_weight(FontWeight::BOLD).child(t(Msg::TryAgain))),
                    )
                    .into_any_element()
            }
        }
    }
}
