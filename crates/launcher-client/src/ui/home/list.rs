//! The list: servers as rows of text, the chosen one opened in place with
//! PLAY in it. Nothing moves here, so it costs an old laptop nothing.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, Window, div, px};
use relic_proto::InstanceInfo;

use super::super::app::Launcher;
use super::super::widgets::{board, pixel, reachable, tile};
use super::{MARGIN, cell, game_line, rest, state, status_color};

impl Launcher {
    fn closed_row(&self, ix: usize, instance: &InstanceInfo, cx: &mut Context<Self>) -> AnyElement {
        let status = status_color(instance.status, cx);
        let c = &cx.theme().colors;
        let (dim, hover) = (c.muted_foreground, c.secondary);
        let id = instance.id.clone();
        reachable(tile(cx).id(("row", ix)), cx)
            .h_flex()
            .flex_none()
            .h(px(64.))
            .items_center()
            .gap_4()
            .px(px(MARGIN))
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.select(id.clone(), window, cx);
            }))
            .child(div().flex_none().size(px(8.)).bg(status))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_base()
                    .font_weight(FontWeight::MEDIUM)
                    .truncate()
                    .child(instance.name.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(280.))
                    .text_color(dim)
                    .truncate()
                    .child(game_line(instance)),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(96.))
                    .text_right()
                    .text_color(dim)
                    .child(state(instance)),
            )
            .into_any_element()
    }

    fn open_row(&self, cx: &mut Context<Self>) -> AnyElement {
        tile(cx)
            .h_flex()
            .flex_none()
            .items_center()
            .gap_6()
            .px(px(MARGIN))
            .py_8()
            .child(self.about_server(24., cx).flex_1())
            .child(
                div()
                    .flex_none()
                    .w(px(280.))
                    .h(px(88.))
                    .child(self.play_button(cx)),
            )
            .into_any_element()
    }

    pub(super) fn list_home(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let instances = self.instances().to_vec();
        let chosen = self.selected().map(|i| i.id.clone());
        let server = self
            .handshake
            .as_ref()
            .map(|h| h.server_name.clone())
            .unwrap_or_default();
        let mut rows = board(cx)
            .id("rows")
            .v_flex()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if instances.is_empty() {
            rows = rows.child(self.open_row(cx));
        }
        for (ix, instance) in instances.iter().enumerate() {
            rows = rows.child(if chosen.as_deref() == Some(instance.id.as_str()) {
                self.open_row(cx)
            } else {
                self.closed_row(ix, instance, cx)
            });
        }
        // The page goes on to the bottom, whatever the rows leave.
        rows = rows.child(tile(cx).flex_1().w_full());

        board(cx)
            .v_flex()
            .size_full()
            .child(
                board(cx)
                    .h_flex()
                    .flex_none()
                    .h(px(88.))
                    .child(
                        tile(cx)
                            .h_flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .items_center()
                            .px(px(MARGIN))
                            .child(pixel(server, 16.).truncate()),
                    )
                    .child(cell(220., self.me_tile(cx)))
                    .child(cell(88., self.settings_tile(window, cx))),
            )
            .child(rows)
            .child(
                board(cx)
                    .h_flex()
                    .flex_none()
                    .h(px(72.))
                    .child(rest(self.news_tile(window, cx)))
                    .children(self.link_chips(window, cx).map(|links| links.h_full())),
            )
            .into_any_element()
    }
}
