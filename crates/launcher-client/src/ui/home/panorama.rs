//! The panorama: the chosen server's landscape fills the window, its name
//! stands large over it, and the servers are cards along the bottom.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, FontWeight, Window, div, px};
use relic_proto::InstanceInfo;

use super::super::app::Launcher;
use super::super::motion::arrive;
use super::super::widgets::{EDGE, GAP, ROUND, paper};
use super::{state, status_color};

/// The size of a server's card.
const CARD: (f32, f32) = (176., 104.);
/// How far one rises under the pointer.
const LIFT: f32 = 6.;

impl Launcher {
    fn server_card(
        &self,
        ix: usize,
        instance: &InstanceInfo,
        chosen: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let accent = cx.theme().colors.primary;
        let status = status_color(instance.status, cx);
        let (picture, over) = self.server_picture(ix, instance, window, cx);
        let card = picture
            .top(px(-LIFT * over))
            .w(px(CARD.0))
            .h(px(CARD.1))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .v_flex()
                    .justify_end()
                    .p_3()
                    .rounded(ROUND)
                    .border(px(if chosen { 3. } else { 1. }))
                    .border_color(if chosen {
                        accent
                    } else {
                        paper().opacity(0.16 + 0.44 * over)
                    })
                    .text_color(paper())
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .truncate()
                            .child(instance.name.clone()),
                    )
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .text_color(paper().opacity(0.8))
                            .child(div().size(px(7.)).rounded_full().bg(status))
                            .child(state(instance)),
                    ),
            );
        let delay = 40 * ix.min(8) as u16;
        arrive(
            div().flex_none().child(card),
            ("arrival", ix),
            delay,
            (0., 24.),
        )
        .into_any_element()
    }

    pub(super) fn panorama_home(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let scroll = self.follow_chosen();
        let instances = self.instances().to_vec();
        let chosen = self.selected().map(|i| i.id.clone());
        let news = self.news_card(window, cx).map(|card| card.w(px(300.)));
        let main = div()
            .h_flex()
            .flex_1()
            .min_h_0()
            .items_end()
            .justify_between()
            .gap_6()
            .px(EDGE)
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_5()
                    .child(self.headline(600., 88., cx))
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(260.))
                                    .child(self.play_button(window, cx)),
                            )
                            .child(self.fact_chips(cx).flex_1().min_w_0()),
                    ),
            )
            .children(news);
        // One server needs no choosing.
        let servers = (instances.len() > 1).then(|| {
            div()
                .id("servers")
                .h_flex()
                .flex_none()
                .w_full()
                .gap(GAP)
                .px(EDGE)
                // Room to rise into; the row cuts off what leaves it.
                .pt(px(LIFT))
                .overflow_x_scroll()
                .track_scroll(&scroll)
                .children(instances.iter().enumerate().map(|(ix, instance)| {
                    let is_chosen = chosen.as_deref() == Some(instance.id.as_str());
                    self.server_card(ix, instance, is_chosen, window, cx)
                }))
        });
        div()
            .v_flex()
            .size_full()
            .gap(px(24. - LIFT))
            .pb(EDGE)
            .child(main)
            .children(servers)
            .into_any_element()
    }
}
