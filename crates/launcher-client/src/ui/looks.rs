//! The launcher's looks to pick from, each as a small drawing of its home
//! screen. A click puts it on at once.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Div, FontWeight, Hsla, Window, div, px, relative};

use super::app::{Launcher, Screen};
use super::home::label;
use super::look::Look;
use super::widgets::{board, reachable, tile};
use crate::lang::{Msg, t};

/// The tones a drawing is made of.
#[derive(Clone, Copy)]
struct Ink {
    paper: Hsla,
    block: Hsla,
    scene: Hsla,
    accent: Hsla,
}

/// A block of a drawing; the caller says how big.
fn block(color: Hsla) -> Div {
    div().flex_none().bg(color)
}

fn row() -> Div {
    div().h_flex().w_full().gap(px(3.))
}

fn draw_board(ink: Ink) -> Div {
    div()
        .v_flex()
        .size_full()
        .gap(px(3.))
        .child(
            row()
                .flex_1()
                .child(div().flex_1().h_full().bg(ink.scene))
                .child(block(ink.block).w(relative(0.32)).h_full()),
        )
        .child(
            row()
                .h(relative(0.18))
                .child(div().flex_1().h_full().bg(ink.block))
                .child(block(ink.accent).w(relative(0.32)).h_full()),
        )
}

fn draw_hotbar(ink: Ink) -> Div {
    let slots = (0..5).map(|ix| {
        div()
            .size(px(18.))
            .border_2()
            .border_color(if ix == 0 { ink.accent } else { ink.paper })
            .bg(ink.block)
    });
    div()
        .v_flex()
        .size_full()
        .justify_between()
        .p_2()
        .bg(ink.scene)
        .child(
            row()
                .justify_between()
                .child(block(ink.block).w(relative(0.4)).h(px(14.)))
                .child(block(ink.block).w(relative(0.2)).h(px(14.))),
        )
        .child(
            div()
                .v_flex()
                .gap(px(3.))
                .child(block(ink.block).w(relative(0.3)).h(px(22.)))
                .child(
                    row()
                        .items_center()
                        .children(slots)
                        .child(div().flex_1())
                        .child(block(ink.accent).w(relative(0.3)).h(px(18.))),
                ),
        )
}

fn draw_shelf(ink: Ink) -> Div {
    let spine = || block(ink.block).w(px(16.)).h_full();
    div()
        .v_flex()
        .size_full()
        .gap(px(3.))
        .child(
            row()
                .flex_1()
                .child(spine())
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .h_full()
                        .bg(ink.scene)
                        .child(
                            block(ink.block)
                                .absolute()
                                .top_0()
                                .left_0()
                                .w(relative(0.45))
                                .h(px(24.)),
                        )
                        .child(
                            block(ink.accent)
                                .absolute()
                                .right_0()
                                .bottom_0()
                                .w(relative(0.45))
                                .h(px(20.)),
                        ),
                )
                .children((0..3).map(|_| spine())),
        )
        .child(block(ink.block).w_full().h(px(12.)))
}

fn draw_list(ink: Ink) -> Div {
    let line = || row().child(block(ink.block).w_full().h(px(10.)));
    div()
        .v_flex()
        .size_full()
        .gap(px(6.))
        .child(line())
        .child(
            row()
                .items_center()
                .justify_between()
                .py_1()
                .child(block(ink.scene).w(relative(0.5)).h(px(24.)))
                .child(block(ink.accent).w(relative(0.28)).h(px(24.))),
        )
        .children((0..3).map(|_| line()))
}

impl Launcher {
    fn look_card(&self, look: Look, chosen: bool, cx: &mut Context<Self>) -> AnyElement {
        let c = &cx.theme().colors;
        let (accent, hover) = (c.primary, c.secondary);
        let ink = Ink {
            paper: c.background,
            block: c.border,
            scene: c.muted_foreground.opacity(0.55),
            accent,
        };
        let drawing = match look {
            Look::Board => draw_board(ink),
            Look::Hotbar => draw_hotbar(ink),
            Look::Shelf => draw_shelf(ink),
            Look::List => draw_list(ink),
        };
        reachable(tile(cx).id(look.code()), cx)
            .h_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .items_center()
            .gap_6()
            .p_6()
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.set_look(look, cx)))
            .child(
                // The frame says which one is on, so it is always there.
                div()
                    .flex_none()
                    .w(px(212.))
                    .h(px(140.))
                    .p_1()
                    .border_2()
                    .border_color(if chosen { accent } else { ink.block })
                    .bg(ink.paper)
                    .child(drawing),
            )
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::MEDIUM)
                            .child(look.name()),
                    )
                    .child(label(look.hint(), cx))
                    .when(chosen, |el| {
                        el.child(div().text_xs().text_color(accent).child(t(Msg::LookInUse)))
                    }),
            )
            .into_any_element()
    }

    pub(super) fn looks_screen(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let current = Look::current(cx);
        let mut grid = board(cx).v_flex().flex_1().min_h_0();
        for pair in Look::ALL.chunks(2) {
            let mut line = board(cx).h_flex().flex_1().min_h_0().w_full();
            for &look in pair {
                line = line.child(self.look_card(look, look == current, cx));
            }
            grid = grid.child(line);
        }
        board(cx)
            .v_flex()
            .size_full()
            .child(self.header_to(t(Msg::Look), Screen::Settings, cx))
            .child(grid)
            .into_any_element()
    }
}
