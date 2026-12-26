//! The launcher's looks to pick from, each as a small model of its home
//! screen made of the pictures the launcher has. A click puts it on at once.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Div, FontWeight, Hsla, Pixels, Window, div, img, linear_color_stop,
    linear_gradient, px, relative,
};
use relic_proto::Scene;

use super::app::{Launcher, Screen};
use super::art;
use super::backdrop::cover;
use super::home::label;
use super::look::Look;
use super::widgets::{EDGE, GAP, ROUND, fade, lit, panel, paper, reachable};
use crate::lang::{Msg, t};

/// The corners of the parts of a model, and of the model itself.
const PART: Pixels = px(5.);
const MODEL: Pixels = px(12.);

/// The scenes the servers of a model have.
const SCENES: [Scene; 4] = [Scene::Forest, Scene::Snow, Scene::Desert, Scene::Deep];

fn layer() -> Div {
    div().absolute().top_0().left_0().size_full()
}

fn card(scene: Scene) -> Div {
    div()
        .flex_none()
        .child(cover(art::of(scene).card.clone()).rounded(PART))
}

/// A line of words, too small to read.
fn line(width: f32, height: f32, color: Hsla) -> Div {
    div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(3.))
        .bg(color)
}

fn panorama(accent: Hsla) -> Div {
    layer()
        .child(layer().child(cover(art::of(SCENES[0]).card.clone()).rounded(MODEL)))
        .child(layer().rounded(MODEL).bg(fade(180., 0.6)))
        .child(
            layer()
                .v_flex()
                .justify_end()
                .items_start()
                .gap_2()
                .p_3()
                .child(line(86., 14., paper()))
                .child(line(54., 16., accent))
                .child(
                    div()
                        .h_flex()
                        .gap(px(5.))
                        .children(SCENES.map(|scene| card(scene).w(px(40.)).h(px(24.)))),
                ),
        )
}

fn shelf(accent: Hsla, ground: Hsla) -> Div {
    let open = div()
        .relative()
        .flex_1()
        .h_full()
        .child(layer().child(cover(art::of(SCENES[1]).card.clone()).rounded(PART)))
        .child(
            layer()
                .v_flex()
                .justify_end()
                .gap(px(5.))
                .p_2()
                .child(line(58., 11., paper()))
                .child(line(40., 12., accent)),
        );
    let closed = |scene| card(scene).w(px(26.)).h_full();
    layer()
        .h_flex()
        .gap(px(5.))
        .p_2()
        .rounded(MODEL)
        .bg(ground)
        .child(closed(SCENES[0]))
        .child(open)
        .child(closed(SCENES[2]))
        .child(closed(SCENES[3]))
}

fn island(accent: Hsla) -> Div {
    let art = art::of(SCENES[2]);
    layer()
        .rounded(MODEL)
        .bg(linear_gradient(
            180.,
            linear_color_stop(art.air.0, 0.),
            linear_color_stop(art.air.1, 1.),
        ))
        .child(
            layer()
                .h_flex()
                .items_start()
                .justify_center()
                .pt_4()
                .child(line(168., 34., paper())),
        )
        .child(
            layer()
                .h_flex()
                .items_start()
                .justify_center()
                .pt_2()
                .child(img(art.isle.clone()).flex_none().size(px(128.))),
        )
        .child(
            layer()
                .h_flex()
                .items_end()
                .justify_center()
                .pb_3()
                .child(line(64., 16., accent)),
        )
}

fn library(accent: Hsla, ground: Hsla, dim: Hsla) -> Div {
    let row = |scene| {
        div()
            .h_flex()
            .items_center()
            .gap(px(5.))
            .child(card(scene).size(px(18.)))
            .child(line(34., 6., dim))
    };
    layer()
        .h_flex()
        .gap_3()
        .p_3()
        .rounded(MODEL)
        .bg(ground)
        .child(div().v_flex().gap(px(7.)).children(SCENES.map(row)))
        .child(
            div()
                .v_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .gap(px(6.))
                .child(card(SCENES[3]).flex_1().min_h_0().w_full())
                .child(div().h_flex().justify_end().child(line(48., 16., accent))),
        )
}

impl Launcher {
    fn look_card(&self, look: Look, chosen: bool, cx: &mut Context<Self>) -> AnyElement {
        let c = &cx.theme().colors;
        let (accent, ground, dim) = (c.primary, c.background, c.muted_foreground);
        let over = lit(cx);
        let model = match look {
            Look::Panorama => panorama(accent),
            Look::Shelf => shelf(accent, ground),
            Look::Island => island(accent),
            Look::Library => library(accent, ground, dim.opacity(0.6)),
        };
        panel(cx)
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                reachable(div().id(look.code()), cx)
                    .h_flex()
                    .size_full()
                    .rounded(ROUND)
                    .items_center()
                    .gap_5()
                    .p_4()
                    .cursor_pointer()
                    .hover(move |style| style.bg(over))
                    .on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| this.set_look(look, cx)),
                    )
                    .child(
                        // The frame says which one is on, so it is always
                        // there.
                        div()
                            .flex_none()
                            .w(relative(0.54))
                            .h(px(158.))
                            .p(px(3.))
                            .rounded(px(18.))
                            .border(px(3.))
                            .border_color(if chosen { accent } else { accent.opacity(0.) })
                            .child(div().relative().size_full().child(model)),
                    )
                    .child(
                        div()
                            .v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .child(look.name()),
                            )
                            .child(label(look.hint(), cx))
                            .when(chosen, |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(accent)
                                        .child(t(Msg::LookInUse)),
                                )
                            }),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn looks_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let current = Look::current(cx);
        let mut grid = div().v_flex().flex_1().min_h_0().gap(GAP);
        for pair in Look::ALL.chunks(2) {
            let mut line = div().h_flex().flex_1().min_h_0().w_full().gap(GAP);
            for &look in pair {
                line = line.child(self.look_card(look, look == current, cx));
            }
            grid = grid.child(line);
        }
        div()
            .v_flex()
            .size_full()
            .px(EDGE)
            .pb(EDGE)
            .child(self.header_to(t(Msg::Look), Screen::Settings, window, cx))
            .child(grid)
            .into_any_element()
    }
}
