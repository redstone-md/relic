//! The board: the scene with a column of servers beside it, and along the
//! bottom the news, the player and PLAY.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, SharedString, Stateful, Window, div, px};
use relic_proto::InstanceInfo;

use super::super::app::{Launcher, Screen};
use super::super::icon::IconName;
use super::super::widgets::{board, pixel, reachable, surface, tile};
use super::{cell, label, loader_name, rest, state, status_color};
use crate::lang::{Msg, t};

/// How wide the column of servers is, and PLAY under it.
const SIDE: f32 = 340.;

impl Launcher {
    fn server_row(
        &self,
        ix: usize,
        instance: &InstanceInfo,
        chosen: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let status = status_color(instance.status, cx);
        let c = &cx.theme().colors;
        let (accent, ink, dim, hover) = (
            c.primary,
            c.primary_foreground,
            c.muted_foreground,
            c.secondary,
        );
        let id = instance.id.clone();
        reachable(div().id(("instance", ix)), cx)
            .h_flex()
            .flex_none()
            .items_center()
            .gap_3()
            .h(px(48.))
            .px_4()
            .cursor_pointer()
            // The chosen one is the one PLAY starts.
            .when(chosen, |el| el.bg(accent).text_color(ink))
            .when(!chosen, |el| el.hover(move |style| style.bg(hover)))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.select(id.clone(), window, cx);
            }))
            .child(
                div()
                    .flex_none()
                    .size(px(8.))
                    .bg(if chosen { ink } else { status }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .font_weight(FontWeight::MEDIUM)
                    .truncate()
                    .child(instance.name.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .text_xs()
                    .text_color(if chosen { ink } else { dim })
                    .child(state(instance)),
            )
            .into_any_element()
    }

    fn servers_tile(&self, cx: &mut Context<Self>) -> AnyElement {
        let instances = self.instances().to_vec();
        let chosen = self.selected().map(|i| i.id.clone());
        let mut list = div()
            .id("servers")
            .v_flex()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if instances.is_empty() {
            list = list.child(label(t(Msg::NothingToPlay), cx).px_4().text_sm());
        }
        for (ix, instance) in instances.iter().enumerate() {
            let is_chosen = chosen.as_deref() == Some(instance.id.as_str());
            list = list.child(self.server_row(ix, instance, is_chosen, cx));
        }
        tile(cx)
            .v_flex()
            .flex_1()
            .min_h_0()
            .child(label(t(Msg::Servers), cx).flex_none().px_4().pt_4().pb_2())
            .child(list)
            .into_any_element()
    }

    fn links_tile(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let links = self.handshake.as_ref()?.links.clone();
        if links.is_empty() {
            return None;
        }
        let mut list = tile(cx).v_flex().flex_none();
        for (ix, link) in links.into_iter().enumerate() {
            let icon = IconName::for_link(link.icon.as_deref());
            list = list.child(self.link(ix, icon, link.label, link.url, window, cx));
        }
        Some(list.into_any_element())
    }

    /// Two small tiles about the pack: its extras, which open the catalog,
    /// and its game. Who is online is already said twice above them.
    fn facts(&self, cx: &mut Context<Self>) -> AnyElement {
        let fact = |id: &'static str,
                    name: &'static str,
                    value: String,
                    note: Option<SharedString>,
                    cx: &Context<Self>|
         -> Stateful<gpui_kit::Div> {
            // The pixel face is wide: long words drop a size to stay inside.
            let size = if value.chars().count() > 8 { 8. } else { 16. };
            tile(cx)
                .id(id)
                .v_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .justify_between()
                .p_4()
                .child(label(name, cx).truncate())
                .child(
                    div()
                        .v_flex()
                        .gap_1()
                        .child(pixel(value, size))
                        .children(note.map(|note| label(note, cx).truncate())),
                )
        };
        let (version, loader) = match self.selected() {
            Some(i) => (
                i.minecraft_version.clone(),
                Some(loader_name(i.loader.kind).into()),
            ),
            None => ("-".to_owned(), None),
        };
        let cards = self.mod_cards();
        let count = self.mod_count().map(SharedString::from);
        let mods = if cards.is_empty() {
            fact("mods-fact", t(Msg::OptionalMods), "-".into(), count, cx)
        } else {
            let hover = cx.theme().colors.secondary;
            let on = cards.iter().filter(|card| card.on()).count();
            let value = format!("{on}/{}", cards.len());
            fact("mods-fact", t(Msg::OptionalMods), value, count, cx)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.open_mods(Screen::Home, cx);
                }))
        };
        board(cx)
            .h_flex()
            .flex_none()
            .h(px(112.))
            .child(mods)
            .child(fact("game-fact", "Minecraft", version, loader, cx))
            .into_any_element()
    }

    /// The chosen server's picture, with its name on a plate in the corner.
    fn scene_tile(&self, cx: &Context<Self>) -> AnyElement {
        tile(cx)
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.scene_layer())
            .child(
                self.about_server(24., cx)
                    .absolute()
                    .left_4()
                    .bottom_4()
                    .max_w(px(460.))
                    .p_4()
                    .bg(surface(cx)),
            )
            .into_any_element()
    }

    pub(super) fn board_home(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        board(cx)
            .v_flex()
            .size_full()
            .child(
                board(cx)
                    .h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.scene_tile(cx))
                    .child(
                        board(cx)
                            .v_flex()
                            .flex_none()
                            .w(px(SIDE))
                            .h_full()
                            .child(self.servers_tile(cx))
                            .children(self.links_tile(window, cx))
                            .child(self.facts(cx)),
                    ),
            )
            .child(
                board(cx)
                    .h_flex()
                    .flex_none()
                    .h(px(96.))
                    .child(rest(self.news_tile(window, cx)))
                    .child(cell(220., self.me_tile(cx)))
                    .child(cell(96., self.settings_tile(window, cx)))
                    .child(cell(SIDE, self.play_button(cx))),
            )
            .into_any_element()
    }
}
