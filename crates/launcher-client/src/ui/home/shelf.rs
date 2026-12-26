//! The shelf: every server is a spine, and the chosen one stands open with
//! its scene, its name and PLAY.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Window, div, img, px};
use relic_proto::{InstanceInfo, InstanceStatus};

use super::super::app::Launcher;
use super::super::pixels;
use super::super::widgets::{board, canvas, pixel, reachable, surface, tile};
use super::{cell, label, presence, rest, status_color};

const SPINE: f32 = 72.;

/// The least room the open server needs for its name and PLAY.
const OPEN: f32 = 560.;

/// How tall one letter of a spine stands, and how many fit on the shortest
/// window.
const LETTER: f32 = 22.;
const LETTERS: usize = 14;

/// A name for a spine: whole when it fits, else cut with a mark that it is.
fn spine_letters(name: &str) -> Vec<char> {
    let letters: Vec<char> = name.to_uppercase().chars().collect();
    if letters.len() <= LETTERS {
        return letters;
    }
    let kept: String = letters[..LETTERS - 1].iter().collect();
    kept.trim_end().chars().chain(['.']).collect()
}

impl Launcher {
    fn spine(&self, ix: usize, instance: &InstanceInfo, cx: &mut Context<Self>) -> AnyElement {
        let status = status_color(instance.status, cx);
        let hover = cx.theme().colors.secondary;
        let id = instance.id.clone();
        let tip = format!("{}. {}", instance.name, presence(instance));
        reachable(tile(cx).id(("spine", ix)), cx)
            .v_flex()
            .flex_none()
            .w(px(SPINE))
            .h_full()
            .items_center()
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.select(id.clone(), window, cx);
            }))
            .child(
                img(pixels::block_of(instance.scene))
                    .flex_none()
                    .size(px(SPINE)),
            )
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .pt_5()
                    .overflow_hidden()
                    .children(spine_letters(&instance.name).into_iter().map(|letter| {
                        pixel(letter.to_string(), 16.)
                            .flex_none()
                            .h(px(LETTER))
                            .line_height(px(LETTER))
                    })),
            )
            .child(
                div()
                    .v_flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .pb_4()
                    .child(div().size(px(8.)).bg(status))
                    .when(instance.status == InstanceStatus::Running, |el| {
                        el.child(label(instance.players_online.to_string(), cx))
                    }),
            )
            .into_any_element()
    }

    /// The open server. The name and PLAY sit in opposite corners, cut out
    /// of the picture by the same gap that parts the spines.
    fn open_server(&self, cx: &mut Context<Self>) -> AnyElement {
        let gap = px(4.);
        tile(cx)
            .relative()
            .flex_1()
            .min_w(px(OPEN))
            .h_full()
            .child(self.scene_layer())
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .max_w(px(OPEN - 60.))
                    .pr(gap)
                    .pb(gap)
                    .bg(canvas(cx))
                    .child(self.about_server(24., cx).p_5().bg(surface(cx))),
            )
            .child(
                div()
                    .absolute()
                    .right_0()
                    .bottom_0()
                    .w(px(320.))
                    .h(px(112.))
                    .pl(gap)
                    .pt(gap)
                    .bg(canvas(cx))
                    .child(self.play_button(cx)),
            )
            .into_any_element()
    }

    pub(super) fn shelf_home(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let instances = self.instances().to_vec();
        let chosen = self.selected().map(|i| i.id.clone());
        let mut shelf = board(cx)
            .id("shelf")
            .h_flex()
            .flex_1()
            .min_h_0()
            .overflow_x_scroll();
        if instances.is_empty() {
            shelf = shelf.child(self.open_server(cx));
        }
        for (ix, instance) in instances.iter().enumerate() {
            shelf = shelf.child(if chosen.as_deref() == Some(instance.id.as_str()) {
                self.open_server(cx)
            } else {
                self.spine(ix, instance, cx)
            });
        }
        let links = self.link_chips(window, cx).map(|links| links.h_full());
        board(cx)
            .v_flex()
            .size_full()
            .child(shelf)
            .child(
                board(cx)
                    .h_flex()
                    .flex_none()
                    .h(px(72.))
                    .child(rest(self.news_tile(window, cx)))
                    .children(links)
                    .child(cell(208., self.me_tile(cx)))
                    .child(cell(72., self.settings_tile(window, cx))),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_names_are_cut_to_fit_a_spine() {
        let spine = |name: &str| spine_letters(name).into_iter().collect::<String>();
        assert_eq!(spine("Oakvale"), "OAKVALE");
        assert_eq!(spine("Дальний рубеж"), "ДАЛЬНИЙ РУБЕЖ");
        assert_eq!(spine("Test world with a long name"), "TEST WORLD WI.");
    }
}
