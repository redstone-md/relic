//! The shelf: every server is a tall picture, and the chosen one stands
//! open with its name and PLAY.

use gpui_kit::component::StyledExt;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, FontWeight, Window, div, px};
use relic_proto::InstanceInfo;

use super::super::app::Launcher;
use super::super::backdrop::cover;
use super::super::motion::glide_for;
use super::super::widgets::{EDGE, GAP, ROUND, fade, lifted, paper, shade};
use super::{presence, state, status_color};

/// How wide a closed server is, and the least an open one needs.
const CLOSED: f32 = 104.;
const OPEN: f32 = 520.;
/// The seconds a server takes to open.
const UNFOLD: f32 = 0.45;

/// Gives `el` its share of the shelf when it is `open` from 0 to 1. One
/// opens by as much as another closes, so together they always fill it.
fn unfolding<E: Styled>(el: E, open: f32, more: f32) -> E {
    let least = CLOSED + (OPEN - CLOSED) * open + more;
    el.flex_grow(open)
        .flex_shrink_0()
        .flex_basis(px(least))
        .min_w(px(least))
}

impl Launcher {
    fn closed_server(
        &self,
        ix: usize,
        instance: &InstanceInfo,
        open: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let status = status_color(instance.status, cx);
        let tip = format!("{}. {}", instance.name, presence(instance));
        let (picture, over) = self.server_picture(ix, instance, window, cx);
        unfolding(picture, open, 14. * over)
            .h_full()
            .shadow(lifted())
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .v_flex()
                    .justify_end()
                    .gap_1()
                    .p_3()
                    .rounded(ROUND)
                    .border_1()
                    .border_color(paper().opacity(0.12 + 0.48 * over))
                    .bg(paper().opacity(0.08 * over))
                    .text_color(paper())
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .line_height(px(18.))
                            .line_clamp(3)
                            .child(instance.name.clone()),
                    )
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .text_color(paper().opacity(0.8))
                            .child(div().flex_none().size(px(7.)).rounded_full().bg(status))
                            .child(div().min_w_0().truncate().child(state(instance))),
                    ),
            )
            .into_any_element()
    }

    fn open_server(&self, open: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let layer = || div().absolute().top_0().left_0().size_full();
        let news = self
            .news_card(window, cx)
            .map(|card| card.w(px(320.)).absolute().top(px(16.)).right(px(16.)));
        let card = self.selected().map(|i| self.card_picture(i));
        // What is written on it waits until there is room for it.
        let ink = ((open - 0.5) * 2.).clamp(0., 1.);
        unfolding(div(), open, 0.)
            .relative()
            .overflow_hidden()
            .h_full()
            .rounded(ROUND)
            .shadow(lifted())
            // The card is there at once; the large picture may take a moment.
            .children(card.map(|card| layer().child(cover(card).rounded(ROUND))))
            .child(layer().child(cover(self.view()).rounded(ROUND)))
            .child(
                layer()
                    .top_auto()
                    .bottom_0()
                    .h_2_3()
                    .rounded(ROUND)
                    .bg(fade(180., 0.82)),
            )
            .children(news.map(|news| news.opacity(ink)))
            .child(
                layer()
                    .v_flex()
                    // As wide as it is going to be, so that no line breaks anew
                    // while the server opens.
                    .min_w(px(OPEN))
                    .justify_end()
                    .gap_5()
                    .p(EDGE)
                    .rounded(ROUND)
                    .border_1()
                    .border_color(paper().opacity(0.12))
                    .child(self.headline(480., 72., cx))
                    .child(
                        div()
                            .opacity(ink)
                            .h_flex()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(240.))
                                    .child(self.play_button(window, cx)),
                            )
                            .child(self.fact_chips(cx).flex_1().min_w_0()),
                    ),
            )
            .bg(shade(0.3))
            .into_any_element()
    }

    pub(super) fn shelf_home(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let scroll = self.follow_chosen();
        let instances = self.instances().to_vec();
        let chosen = self.selected().map(|i| i.id.clone());
        let mut shelf = div()
            .id("shelf")
            .h_flex()
            .size_full()
            .gap(GAP)
            .px(EDGE)
            .pb(EDGE)
            .overflow_x_scroll()
            .track_scroll(&scroll);
        if instances.is_empty() {
            shelf = shelf.child(self.open_server(1., window, cx));
        }
        for (ix, instance) in instances.iter().enumerate() {
            let is_chosen = chosen.as_deref() == Some(instance.id.as_str());
            let to = if is_chosen { 1. } else { 0. };
            let open = glide_for(("open", ix), to, UNFOLD, window, cx);
            shelf = shelf.child(if is_chosen {
                self.open_server(open, window, cx)
            } else {
                self.closed_server(ix, instance, open, window, cx)
            });
        }
        shelf.into_any_element()
    }
}
