//! The languages the launcher speaks, each by its own name, to pick from.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, SharedString, Window, div, px};

use super::app::{Launcher, Screen};
use super::widgets::{EDGE, GAP, ROUND, lit, panel, reachable};
use crate::lang::{Lang, Msg, t, tf};

/// How many languages stand side by side.
const COLUMNS: usize = 3;

impl Launcher {
    pub(super) fn language_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = &cx.theme().colors;
        let (accent, ink, over) = (c.primary, c.primary_foreground, lit(cx));
        let chosen = self.language();
        // The system's own choice first, then every language there is.
        let choices: Vec<Option<Lang>> =
            std::iter::once(None).chain(Lang::all().map(Some)).collect();
        let follows: SharedString =
            tf(Msg::LanguageFollowsSystem, &[&Lang::system().name()]).into();

        let mut grid = div()
            .id("languages")
            .v_flex()
            // Room for the shadows, which the scrolling would cut.
            .px(EDGE)
            .pb(EDGE)
            .flex_1()
            .min_h_0()
            .gap(GAP)
            .overflow_y_scroll();
        for (row, line) in choices.chunks(COLUMNS).enumerate() {
            let mut tiles = div().h_flex().flex_none().w_full().h(px(56.)).gap(GAP);
            for (column, &choice) in line.iter().enumerate() {
                let name: SharedString = match choice {
                    Some(lang) => lang.name().into(),
                    None => follows.clone(),
                };
                let is_chosen = choice == chosen;
                tiles = tiles.child(
                    panel(cx).flex_1().min_w_0().h_full().child(
                        reachable(div().id(("language", row * COLUMNS + column)), cx)
                            .h_flex()
                            .size_full()
                            .rounded(ROUND)
                            .items_center()
                            .justify_center()
                            .text_base()
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .when(is_chosen, |el| el.bg(accent).text_color(ink))
                            .when(!is_chosen, |el| el.hover(move |style| style.bg(over)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.set_language(choice, window, cx);
                            }))
                            .child(div().px_3().truncate().child(name)),
                    ),
                );
            }
            // A short last row still keeps the width of its panels.
            for _ in line.len()..COLUMNS {
                tiles = tiles.child(div().flex_1().min_w_0());
            }
            grid = grid.child(tiles);
        }

        div()
            .v_flex()
            .size_full()
            .child(div().px(EDGE).child(self.header_to(
                t(Msg::Language),
                Screen::Settings,
                window,
                cx,
            )))
            .child(grid)
            .into_any_element()
    }
}
