//! The island: one server at a time. Its name fills the width of the
//! window and its piece of land floats in front of it.

use std::f32::consts::TAU;

use gpui_kit::component::StyledExt;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Window, div, img, px};

use super::super::app::{Launcher, PlayState};
use super::super::art;
use super::super::chrome::HEIGHT as TITLE_BAR;
use super::super::icon::IconName;
use super::super::motion::{arrive, clock, glide};
use super::super::widgets::{EDGE, paper, round_button, shade, title};
use super::parts::one_line;
use super::play::PLAY_HEIGHT;

/// How wide the columns beside PLAY are.
const SIDE: f32 = 270.;
/// How far the island rises and sinks, and the seconds that takes.
const RISE: f32 = 7.;
const DRIFT: f32 = 6.;

impl Launcher {
    /// The server `step` places on from the chosen one, around the end.
    fn neighbour(&self, step: isize) -> Option<String> {
        let instances = self.instances();
        let chosen = &self.selected()?.id;
        let at = instances.iter().position(|i| i.id == *chosen)? as isize;
        let next = (at + step).rem_euclid(instances.len() as isize) as usize;
        Some(instances[next].id.clone())
    }

    fn arrow(
        &self,
        id: &'static str,
        icon: IconName,
        step: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = (paper(), shade(0.28), shade(0.5));
        round_button(id, icon, 52., colors, window, cx)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if let Some(id) = this.neighbour(step) {
                    this.select(id, window, cx);
                }
            }))
            .into_any_element()
    }

    /// Which of the servers this one is.
    fn dots(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let chosen = self.selected().map(|i| i.id.clone());
        div()
            .h_flex()
            .justify_center()
            .gap_2()
            .children(self.instances().iter().enumerate().map(|(ix, instance)| {
                let id = instance.id.clone();
                let on = chosen.as_deref() == Some(id.as_str());
                let at = glide(("dot", ix), if on { 1. } else { 0. }, window, cx);
                div()
                    .id(("dot", ix))
                    .h(px(8.))
                    .w(px(8. + 16. * at))
                    .rounded_full()
                    .bg(paper().opacity(0.4 + 0.6 * at))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.select(id.clone(), window, cx);
                    }))
            }))
            .into_any_element()
    }

    pub(super) fn island_home(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let whose = self.selected().map(|i| i.id.clone()).unwrap_or_default();
        let many = self.instances().len() > 1;
        let name = self.chosen_name();
        let view = window.viewport_size();
        let room = f32::from(view.width) - 2. * f32::from(EDGE);
        let size = one_line(&name, room, f32::from(view.height) * 0.3);
        let layer = || div().absolute().top_0().left_0().size_full();

        let name = layer()
            .h_flex()
            .items_start()
            .justify_center()
            .px(EDGE)
            .child(arrive(
                title(name, size)
                    .text_center()
                    .text_color(paper().opacity(0.95))
                    .whitespace_nowrap(),
                format!("name-{whose}"),
                0,
                (40. * self.heading, 0.),
            ));
        // The island covers the feet of a large name and clears a small one;
        // its tip ends above the dots.
        let top = size * 0.34;
        let side = f32::from(view.height) - TITLE_BAR - PLAY_HEIGHT - 52. - top;
        // It drifts while someone may be looking: not behind other windows,
        // and not next to a running game.
        let watched = window.is_window_active() && !matches!(self.play, PlayState::Running);
        let drift = (clock("drift", watched, window, cx) * TAU / DRIFT).sin() * RISE;
        let isle = layer()
            .h_flex()
            .items_start()
            .justify_center()
            .pt(px(top + drift))
            .child(arrive(
                img(art::of(self.scene()).isle.clone())
                    .flex_none()
                    .size(px(side)),
                format!("isle-{whose}"),
                0,
                (140. * self.heading, 0.),
            ));
        let arrows = many.then(|| {
            layer()
                .h_flex()
                .items_center()
                .justify_between()
                .px(EDGE)
                .child(self.arrow("previous", IconName::ChevronLeft, -1, window, cx))
                .child(self.arrow("next", IconName::ChevronRight, 1, window, cx))
        });
        let about = div()
            .v_flex()
            .flex_none()
            .w(px(SIDE))
            .items_start()
            .gap_2()
            .children(self.presence_chip(cx))
            .child(self.fact_chips(cx));
        let play = div()
            .v_flex()
            .flex_none()
            .w(px(248.))
            .gap_4()
            .when(many, |el| el.child(self.dots(window, cx)))
            .child(self.play_button(window, cx));
        let news = div()
            .flex_none()
            .w(px(SIDE))
            .children(self.news_card(window, cx));
        let foot = layer()
            .top_auto()
            .bottom_0()
            .h_auto()
            .h_flex()
            .items_end()
            .justify_between()
            .px(EDGE)
            .pb(EDGE)
            .child(about)
            .child(play)
            .child(news);
        div()
            .relative()
            .size_full()
            .child(name)
            .child(isle)
            .children(arrows)
            .child(foot)
            .into_any_element()
    }
}
