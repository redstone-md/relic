//! The player's skin: the figure wearing it, and the way to change it.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, Window, div, px};

use super::app::Launcher;
use super::home::label;
use super::icon::IconName;
use crate::lang::{Msg, t};

use super::widgets::{Btn, EDGE, GAP, lit, panel, reachable, well};

impl Launcher {
    /// Classic arms or slim ones: two halves of one switch.
    fn arms(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = &cx.theme().colors;
        let (accent, ink, over) = (c.primary, c.primary_foreground, lit(cx));
        let half = |id: &'static str, name: &'static str, slim: bool| {
            let chosen = self.slim == slim;
            reachable(div().id(id), cx)
                .h_flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .when(chosen, |el| el.bg(accent).text_color(ink))
                .when(!chosen, |el| el.hover(move |style| style.bg(over)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.slim = slim;
                    cx.notify();
                }))
                .child(name)
        };
        div()
            .h_flex()
            .flex_none()
            .h(px(48.))
            .p_1()
            .gap_1()
            .rounded(px(14.))
            .bg(well(cx))
            .child(half("arms-classic", t(Msg::ArmsClassic), false))
            .child(half("arms-slim", t(Msg::ArmsSlim), true))
            .into_any_element()
    }

    pub(super) fn skin_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let dim = cx.theme().colors.muted_foreground;
        let has_skin = self
            .account
            .as_ref()
            .is_some_and(|account| account.skin_sha256.is_some());
        let busy = self.busy;
        let section = |name: &'static str| {
            div()
                .v_flex()
                .gap_3()
                .child(div().font_weight(FontWeight::BOLD).child(name))
        };
        let buttons = div()
            .v_flex()
            .gap_2()
            .child(
                Btn::new("skin-upload")
                    .label(t(Msg::UploadSkin))
                    .icon(IconName::Plus)
                    .primary()
                    .full()
                    .loading(busy)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.choose_skin(window, cx);
                    })),
            )
            .when(has_skin, |el| {
                el.child(
                    Btn::new("skin-remove")
                        .label(t(Msg::Remove))
                        .quiet()
                        .full()
                        .disabled(busy)
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.remove_skin(window, cx);
                        })),
                )
            });
        let side = panel(cx).flex_none().w(px(340.)).child(
            div()
                .v_flex()
                .gap_6()
                .p_6()
                .child(
                    section(t(Msg::Arms))
                        .child(self.arms(cx))
                        .child(label(t(Msg::ArmsHint), cx)),
                )
                .child(section(t(Msg::File)).child(label(t(Msg::SkinFileHint), cx)))
                .children(self.feedback(cx))
                .child(buttons),
        );
        let figure = div()
            .v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .items_center()
            .child(div().flex_1().min_h_0().w_full().child(self.doll.clone()))
            .child(div().text_color(dim).child(t(Msg::TurnHint)));

        div()
            .v_flex()
            .size_full()
            .px(EDGE)
            .pb(EDGE)
            .child(self.header(t(Msg::Skin), window, cx))
            .child(
                div()
                    .h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .gap(GAP)
                    .child(figure)
                    .child(side),
            )
            .into_any_element()
    }
}
