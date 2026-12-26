//! The library: a plain list of servers, and the chosen one beside it.

use gpui_kit::component::StyledExt;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, Window, div, px};
use relic_proto::InstanceInfo;

use super::super::app::Launcher;
use super::super::backdrop::cover;
use super::super::widgets::{EDGE, GAP, ROUND, fade, lit, reachable, well};
use super::{label, state, status_color};
use crate::lang::{Msg, t};

impl Launcher {
    fn server_row(
        &self,
        ix: usize,
        instance: &InstanceInfo,
        chosen: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let status = status_color(instance.status, cx);
        let (over, on) = (lit(cx), well(cx));
        let id = instance.id.clone();
        reachable(div().id(("server", ix)), cx)
            .h_flex()
            .flex_none()
            .items_center()
            .gap_3()
            .p_2()
            .rounded(px(14.))
            .cursor_pointer()
            .when(chosen, |el| el.bg(on))
            .when(!chosen, |el| el.hover(move |style| style.bg(over)))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.select(id.clone(), window, cx);
            }))
            .child(
                div()
                    .flex_none()
                    .size(px(44.))
                    .child(cover(self.card_picture(instance)).rounded(px(10.))),
            )
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(instance.name.clone()),
                    )
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1p5()
                            .child(div().size(px(7.)).rounded_full().bg(status))
                            .child(label(state(instance), cx)),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn library_home(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let instances = self.instances().to_vec();
        let chosen = self.selected().map(|i| i.id.clone());
        let mut list = div()
            .id("servers")
            .v_flex()
            .flex_none()
            .w(px(264.))
            .h_full()
            .gap_1()
            .overflow_y_scroll();
        if instances.is_empty() {
            list = list.child(label(t(Msg::NothingToPlay), cx).p_2());
        }
        for (ix, instance) in instances.iter().enumerate() {
            let is_chosen = chosen.as_deref() == Some(instance.id.as_str());
            list = list.child(self.server_row(ix, instance, is_chosen, cx));
        }

        let layer = || div().absolute().top_0().left_0().size_full();
        let picture = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(layer().child(cover(self.view()).rounded(ROUND)))
            .child(
                layer()
                    .top_auto()
                    .bottom_0()
                    .h_2_3()
                    .rounded(ROUND)
                    .bg(fade(180., 0.8)),
            )
            .child(
                layer()
                    .v_flex()
                    .justify_end()
                    .gap_4()
                    .p(EDGE)
                    .child(self.headline(600., 64., cx))
                    .child(self.fact_chips(cx)),
            );
        let news = self
            .news_card(window, cx)
            .map(|card| card.h_full().shadow_none());
        let foot = div()
            .h_flex()
            .flex_none()
            .gap(GAP)
            .child(div().flex_1().min_w_0().h(px(68.)).children(news))
            .child(
                div()
                    .flex_none()
                    .w(px(240.))
                    .child(self.play_button(window, cx)),
            );
        div()
            .h_flex()
            .size_full()
            .gap(EDGE)
            .px(EDGE)
            .pb(EDGE)
            .child(list)
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(GAP)
                    .child(picture)
                    .child(foot),
            )
            .into_any_element()
    }
}
