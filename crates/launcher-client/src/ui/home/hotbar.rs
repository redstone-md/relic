//! The hotbar: the scene fills the window, the servers are slots along the
//! bottom, and the bar over them fills up while the game gets ready.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, ObjectFit, Window, div, img, px};
use relic_proto::InstanceInfo;

use super::super::app::{KEYED_SERVERS, Launcher, PlayState};
use super::super::pixels;
use super::super::widgets::{bar, pixel, reachable, surface, tile};
use super::{cell, presence, status_color};

const SLOT: f32 = 72.;

/// How wide PLAY is, and the links over it.
const PLAY: f32 = 320.;

/// The frame of a slot, thick enough to read as the game's own.
const RIM: f32 = 4.;

impl Launcher {
    /// A server as an item: its picture, or the block its scene is dug
    /// through, with the key that picks it in the corner.
    fn slot(
        &self,
        ix: usize,
        instance: &InstanceInfo,
        chosen: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let status = status_color(instance.status, cx);
        let c = &cx.theme().colors;
        let (rim, hover, back, ink) = (
            if chosen { c.primary } else { c.border },
            c.muted_foreground,
            c.background,
            c.foreground,
        );
        let banner = instance
            .banner_url
            .as_deref()
            .and_then(|url| self.picture(url));
        let picture = match banner {
            Some(banner) => img(banner),
            None => img(pixels::block_of(instance.scene)),
        };
        let (name, about) = (instance.name.clone(), presence(instance));
        let id = instance.id.clone();
        reachable(div().id(("slot", ix)), cx)
            .relative()
            .flex_none()
            .size(px(SLOT))
            .border(px(RIM))
            .border_color(rim)
            .bg(back)
            .cursor_pointer()
            .when(!chosen, |el| {
                el.hover(move |style| style.border_color(hover))
            })
            .tooltip(move |window, cx| Tooltip::new(format!("{name}. {about}")).build(window, cx))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.select(id.clone(), window, cx);
            }))
            .child(
                picture
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .when(!chosen, |el| el.opacity(0.6)),
            )
            .when(ix < KEYED_SERVERS, |el| {
                el.child(
                    pixel((ix + 1).to_string(), 8.)
                        .absolute()
                        .top_0()
                        .left_0()
                        .px_1()
                        .bg(back)
                        .text_color(ink),
                )
            })
            .child(
                div()
                    .absolute()
                    .right_0()
                    .bottom_0()
                    .p(px(4.))
                    .bg(back)
                    .child(div().size(px(8.)).bg(status)),
            )
            .into_any_element()
    }

    pub(super) fn hotbar_home(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let accent = cx.theme().colors.primary;
        let instances = self.instances().to_vec();
        let chosen = self.selected().map(|i| i.id.clone());
        let slots: Vec<AnyElement> = instances
            .iter()
            .enumerate()
            .map(|(ix, instance)| {
                let is_chosen = chosen.as_deref() == Some(instance.id.as_str());
                self.slot(ix, instance, is_chosen, cx)
            })
            .collect();
        let progress = match &self.play {
            PlayState::Working { progress, .. } => Some(*progress),
            _ => None,
        };

        let top = div()
            .h_flex()
            .flex_none()
            .h(px(72.))
            .gap_2()
            .child(div().w(px(400.)).h_full().child(self.news_tile(window, cx)))
            .child(div().flex_1())
            .child(cell(220., self.me_tile(cx)))
            .child(cell(72., self.settings_tile(window, cx)));
        let words = div()
            .h_flex()
            .flex_none()
            .items_end()
            .justify_between()
            .gap_2()
            .child(
                self.about_server(24., cx)
                    .max_w(px(560.))
                    .p_4()
                    .bg(surface(cx)),
            )
            .children(
                self.link_chips(window, cx)
                    .map(|links| links.min_w(px(PLAY)).justify_between()),
            );
        // The experience bar: there only while there is progress to show.
        let experience = progress.map(|done| bar("experience", done, accent, cx).flex_none());
        let bottom = div()
            .h_flex()
            .flex_none()
            .h(px(SLOT + 16.))
            .gap_2()
            .child(
                // As long as its slots, and no longer than the room there is.
                div().h_flex().flex_1().min_w_0().h_full().child(
                    tile(cx).max_w_full().h_full().child(
                        div()
                            .id("slots")
                            .h_flex()
                            .size_full()
                            .items_center()
                            .gap_1()
                            .px_2()
                            .overflow_x_scroll()
                            .children(slots),
                    ),
                ),
            )
            .child(cell(PLAY, self.play_button(cx)));

        div()
            .v_flex()
            .size_full()
            .gap_2()
            .child(top)
            .child(div().flex_1().min_h_0())
            .child(words)
            .children(experience)
            .child(bottom)
            .into_any_element()
    }
}
