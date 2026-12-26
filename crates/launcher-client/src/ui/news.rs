//! The news, in full: every item down the side, the chosen one beside it.

use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, Window, div, px};

use super::app::Launcher;
use super::home::label;
use crate::lang::{Msg, date, t};

use super::backdrop::cover;
use super::widgets::{EDGE, GAP, lit, panel, reachable, title, well};

impl Launcher {
    pub(super) fn news_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let dim = cx.theme().colors.muted_foreground;
        let (over, on) = (lit(cx), well(cx));
        let news = self.news.clone();
        // The one the player picked, or failing that the newest.
        let open = news
            .iter()
            .find(|item| Some(item.id) == self.news_open)
            .or_else(|| news.first());

        let mut list = div()
            .id("news-list")
            .v_flex()
            .size_full()
            .gap_1()
            .p_2()
            .overflow_y_scroll();
        for (ix, item) in news.iter().enumerate() {
            let chosen = open.is_some_and(|open| open.id == item.id);
            let id = item.id;
            let picture = item.image_url.as_deref().and_then(|url| self.picture(url));
            list = list.child(
                reachable(div().id(("news-row", ix)), cx)
                    .h_flex()
                    .flex_none()
                    .items_center()
                    .gap_3()
                    .p_2()
                    .rounded(px(12.))
                    .cursor_pointer()
                    .when(chosen, |el| el.bg(on))
                    .when(!chosen, |el| el.hover(move |style| style.bg(over)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.news_open = Some(id);
                        cx.notify();
                    }))
                    .children(picture.map(|picture| {
                        div()
                            .flex_none()
                            .w(px(64.))
                            .h(px(48.))
                            .child(cover(picture).rounded(px(8.)))
                    }))
                    .child(
                        div()
                            .v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(label(date(item.published_at), cx))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .line_clamp(2)
                                    .child(item.title.clone()),
                            ),
                    ),
            );
        }

        let mut article = div()
            .id("news-article")
            .size_full()
            .p_7()
            .overflow_y_scroll();
        article = match open {
            Some(item) => article.child(
                div()
                    .v_flex()
                    .w_full()
                    .max_w(px(640.))
                    .gap_4()
                    .text_base()
                    .children(
                        item.image_url
                            .as_deref()
                            .and_then(|url| self.picture(url))
                            .map(|picture| {
                                div()
                                    .flex_none()
                                    .w_full()
                                    .h(px(260.))
                                    .child(cover(picture).rounded(px(12.)))
                            }),
                    )
                    .child(label(date(item.published_at), cx))
                    .child(title(item.title.clone(), 28.))
                    .child(TextView::markdown(
                        ("news", item.id as u64),
                        item.body.clone(),
                    )),
            ),
            None => article.child(div().text_color(dim).child(t(Msg::NoNews))),
        };

        div()
            .v_flex()
            .size_full()
            .px(EDGE)
            .pb(EDGE)
            .child(self.header(t(Msg::News), window, cx))
            .child(
                div()
                    .h_flex()
                    .flex_1()
                    .min_h_0()
                    .gap(GAP)
                    .child(panel(cx).flex_none().w(px(320.)).h_full().child(list))
                    .child(panel(cx).flex_1().min_w_0().h_full().child(article)),
            )
            .into_any_element()
    }
}
