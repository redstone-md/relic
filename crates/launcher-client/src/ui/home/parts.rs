//! What every look shows, each drawn to fill the space the look gives it.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Div, ElementId, FontWeight, SharedString, Window, div, img, px,
};

use super::super::app::{Launcher, Screen};
use super::super::icon::{AnimatedIcon, IconName};
use super::super::look::Look;
use super::super::widgets::{advance, hover_beat, pixel, reachable, tile};
use super::{MARGIN, game_line, label, presence, status_color};
use crate::lang::{Msg, date, t, tf};

impl Launcher {
    /// The chosen server in words: state, name, game, and what it is about.
    pub(super) fn about_server(&self, size: f32, cx: &Context<Self>) -> Div {
        let dim = cx.theme().colors.muted_foreground;
        let words = div().v_flex().min_w_0().gap_1();
        let Some(instance) = self.selected() else {
            let server = self
                .handshake
                .as_ref()
                .map(|h| h.server_name.clone())
                .unwrap_or_default();
            return words
                .child(pixel(server, size))
                .child(div().text_color(dim).child(t(Msg::NothingToPlay)));
        };
        let dot = div()
            .flex_none()
            .size(px(8.))
            .bg(status_color(instance.status, cx));
        words
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .child(dot)
                    .child(presence(instance)),
            )
            .child(pixel(instance.name.clone(), size))
            .child(div().text_color(dim).child(game_line(instance)))
            .when(!instance.description.is_empty(), |el| {
                el.child(div().pt_1().child(instance.description.clone()))
            })
    }

    /// The scene, filling its parent.
    pub(in super::super) fn scene_layer(&self) -> Div {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(self.scene())
    }

    /// The latest news, one line of it. The rest is a click away.
    pub(super) fn news_tile(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let c = &cx.theme().colors;
        let (dim, hover) = (c.muted_foreground, c.secondary);
        let id = ElementId::from("news-tile");
        let beat = hover_beat(&id, window, cx);
        let base = tile(cx)
            .id(id)
            .h_flex()
            .size_full()
            .min_w_0()
            .items_center()
            .gap_4()
            // In line with the rows above it in the list.
            .px(if Look::current(cx) == Look::List {
                px(MARGIN)
            } else {
                px(20.)
            });
        let Some(latest) = self.news.first() else {
            return base
                .child(
                    div()
                        .v_flex()
                        .gap_1()
                        .child(label(t(Msg::News), cx))
                        .child(div().text_color(dim).child(t(Msg::NoNews))),
                )
                .into_any_element();
        };
        let latest_id = latest.id;
        reachable(base, cx)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_hover(advance(&beat))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.read_news(Some(latest_id), cx);
            }))
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(label(tf(Msg::NewsDated, &[&date(latest.published_at)]), cx))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(latest.title.clone()),
                    ),
            )
            .child(
                AnimatedIcon::new("news-open", IconName::ChevronRight, dim)
                    .size(px(20.))
                    .play(*beat.read(cx)),
            )
            .into_any_element()
    }

    /// The player's face, or a stand-in until it arrives.
    pub(in super::super) fn face(&self, id: &'static str, cx: &Context<Self>) -> AnyElement {
        let c = &cx.theme().colors;
        match &self.head {
            Some(head) => img(head.clone())
                .flex_none()
                .size(px(48.))
                .into_any_element(),
            None => div()
                .h_flex()
                .flex_none()
                .size(px(48.))
                .items_center()
                .justify_center()
                .bg(c.border)
                .child(AnimatedIcon::new(id, IconName::User, c.muted_foreground).size(px(24.)))
                .into_any_element(),
        }
    }

    /// Who is playing. Their skin is a click away.
    pub(super) fn me_tile(&self, cx: &mut Context<Self>) -> AnyElement {
        let hover = cx.theme().colors.secondary;
        let name: SharedString = self
            .account
            .as_ref()
            .map(|a| a.username.clone())
            .unwrap_or_default()
            .into();
        reachable(tile(cx).id("me"), cx)
            .h_flex()
            .size_full()
            .items_center()
            .gap_3()
            .px_4()
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.go(Screen::Skin, cx);
            }))
            .child(self.face("face", cx))
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(div().font_weight(FontWeight::MEDIUM).truncate().child(name))
                    .child(label(t(Msg::ChangeSkin), cx)),
            )
            .into_any_element()
    }

    pub(super) fn settings_tile(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let c = &cx.theme().colors;
        let (text, hover) = (c.foreground, c.secondary);
        let id = ElementId::from("settings");
        let beat = hover_beat(&id, window, cx);
        reachable(tile(cx).id(id), cx)
            .h_flex()
            .size_full()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .tooltip(|window, cx| Tooltip::new(t(Msg::Settings)).build(window, cx))
            .on_hover(advance(&beat))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.go(Screen::Settings, cx);
            }))
            .child(
                AnimatedIcon::new("settings-icon", IconName::Settings, text)
                    .size(px(28.))
                    .play(*beat.read(cx)),
            )
            .into_any_element()
    }

    /// The server's links side by side, for looks without a column to list
    /// them in.
    pub(super) fn link_chips(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let links = self.handshake.as_ref()?.links.clone();
        if links.is_empty() {
            return None;
        }
        let row = tile(cx).h_flex().flex_none().items_center().children(
            links.into_iter().enumerate().map(|(ix, link)| {
                let icon = IconName::for_link(link.icon.as_deref());
                self.link(ix, icon, link.label, link.url, window, cx)
            }),
        );
        Some(row)
    }

    pub(super) fn link(
        &self,
        ix: usize,
        icon: IconName,
        name: String,
        url: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = &cx.theme().colors;
        let (dim, text, hover) = (c.muted_foreground, c.foreground, c.secondary);
        let id = ElementId::from(("link", ix));
        let beat = hover_beat(&id, window, cx);
        reachable(div().id(id.clone()), cx)
            .h_flex()
            .flex_none()
            .items_center()
            .gap_3()
            .h(px(40.))
            .px_4()
            .text_color(dim)
            .cursor_pointer()
            .hover(move |style| style.bg(hover).text_color(text))
            .on_hover(advance(&beat))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.open_link(&url, cx);
            }))
            .child(
                AnimatedIcon::new((id, "icon"), icon, dim)
                    .size(px(16.))
                    .play(*beat.read(cx)),
            )
            .child(div().min_w_0().truncate().child(name))
            .into_any_element()
    }
}
