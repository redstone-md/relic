//! What every look shows, each drawn to fill the space the look gives it.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Div, ElementId, FontWeight, SharedString, Stateful, Window, div, img,
    px,
};
use relic_proto::InstanceInfo;

use super::super::app::{Launcher, Screen};
use super::super::backdrop::cover;
use super::super::icon::{AnimatedIcon, IconName};
use super::super::motion::{arrive, hover};
use super::super::widgets::{
    ROUND, advance, chip, fade, hover_beat, lifted, lit, panel, paper, reachable, shade, title,
};
use super::{game_line, label, presence, status_color};
use crate::lang::{Msg, date, t, tf};

/// How wide a letter of the heaviest cut is next to its height, about.
const LETTER: f32 = 0.66;

fn letters(text: &str) -> f32 {
    text.chars().count().max(1) as f32
}

/// The largest size at which a name stays on one line of `room` pixels.
pub(super) fn one_line(name: &str, room: f32, most: f32) -> f32 {
    (room / (letters(name) * LETTER)).clamp(24., most).floor()
}

/// The largest size at which a name stays within `room` pixels on one line,
/// or on two when that lets it be larger.
fn fitting(name: &str, room: f32, most: f32) -> f32 {
    let word = name.split_whitespace().map(letters).fold(1., f32::max);
    // Two lines rarely come out even, so each gets more than half.
    let longer = word.max(letters(name) * 0.62);
    let folded = (room / (longer * LETTER)).min(most * 0.72).max(24.);
    one_line(name, room, most).max(folded.floor())
}

impl Launcher {
    /// The name of the chosen server, or of the place when it has none.
    pub(super) fn chosen_name(&self) -> SharedString {
        match (self.selected(), &self.handshake) {
            (Some(instance), _) => instance.name.clone(),
            (None, Some(handshake)) => handshake.server_name.clone(),
            (None, None) => "Relic".to_owned(),
        }
        .into()
    }

    /// Whether the chosen server is up, on a plate.
    pub(super) fn presence_chip(&self, cx: &Context<Self>) -> Option<Div> {
        let instance = self.selected()?;
        let dot = div()
            .size(px(8.))
            .rounded_full()
            .bg(status_color(instance.status, cx));
        Some(chip().child(dot).child(presence(instance)))
    }

    /// The chosen server in words, white on a picture: state, name, and what
    /// it is about.
    pub(super) fn headline(&self, room: f32, most: f32, cx: &Context<Self>) -> Div {
        let name = self.chosen_name();
        let size = fitting(&name, room, most);
        // Every server's words come in anew, one line after the other.
        let whose = self.selected().map(|i| i.id.clone()).unwrap_or_default();
        let step = |part: &str| SharedString::from(format!("{part}-{whose}"));
        let from = (-24. * self.heading, 0.);
        let about: SharedString = match self.selected() {
            Some(instance) => instance.description.clone().into(),
            None => t(Msg::NothingToPlay).into(),
        };
        div()
            .v_flex()
            .items_start()
            .max_w(px(room))
            .min_w_0()
            .gap_3()
            .text_color(paper())
            .children(
                self.presence_chip(cx)
                    .map(|chip| arrive(chip, step("state"), 0, from)),
            )
            .child(arrive(
                title(name, size).max_w_full().line_clamp(2),
                step("name"),
                50,
                from,
            ))
            .when(!about.is_empty(), |el| {
                el.child(arrive(
                    div()
                        .max_w(px(460.))
                        .text_base()
                        .text_color(paper().opacity(0.86))
                        .line_clamp(2)
                        .child(about),
                    step("about"),
                    110,
                    from,
                ))
            })
    }

    /// The game and the extras of the chosen pack, as plates. The extras
    /// open their catalog.
    pub(super) fn fact_chips(&self, cx: &mut Context<Self>) -> Div {
        let mut row = div().h_flex().flex_wrap().gap_2();
        let Some(instance) = self.selected() else {
            return row;
        };
        row = row.child(chip().child(game_line(instance)));
        row = row.children(self.mod_count().map(|count| chip().child(count)));
        let cards = self.mod_cards();
        if !cards.is_empty() {
            let on = cards.iter().filter(|card| card.on()).count();
            let says = format!("{}: {on}/{}", t(Msg::OptionalMods), cards.len());
            row = row.child(
                reachable(chip().id("mods-fact"), cx)
                    .cursor_pointer()
                    .hover(|style| style.bg(shade(0.65)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.open_mods(Screen::Home, cx);
                    }))
                    .child(AnimatedIcon::new("mods-icon", IconName::Puzzle, paper()).size(px(14.)))
                    .child(says),
            );
        }
        row
    }

    /// The latest news on a panel, with its picture when it has one. The
    /// rest is a click away.
    pub(super) fn news_card(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let latest = self.news.first()?;
        let dim = cx.theme().colors.muted_foreground;
        let over = lit(cx);
        let id = ElementId::from("news-card");
        let beat = hover_beat(&id, window, cx);
        let latest_id = latest.id;
        let picture = latest
            .image_url
            .as_deref()
            .and_then(|url| self.picture(url));
        let card = reachable(div().id(id), cx)
            .h_flex()
            .size_full()
            .rounded(ROUND)
            .items_center()
            .gap_3()
            .p_2()
            .when(picture.is_none(), |el| el.pl_4())
            .cursor_pointer()
            .hover(move |style| style.bg(over))
            .on_hover(advance(&beat))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.read_news(Some(latest_id), cx);
            }))
            .children(picture.map(|picture| {
                div()
                    .flex_none()
                    .w(px(84.))
                    .h_full()
                    .child(cover(picture).rounded(px(11.)))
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
                            .line_height(px(18.))
                            .line_clamp(2)
                            .child(latest.title.clone()),
                    ),
            )
            .child(
                AnimatedIcon::new("news-open", IconName::ChevronRight, dim)
                    .size(px(20.))
                    .play(*beat.read(cx)),
            );
        Some(
            panel(cx)
                .flex_none()
                .h(px(84.))
                .shadow(lifted())
                .child(card),
        )
    }

    /// The player's face, or a stand-in until it arrives.
    pub(in super::super) fn face(
        &self,
        id: &'static str,
        size: f32,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = &cx.theme().colors;
        // Round enough to belong here, square enough to stay a block's face.
        let corner = px(size * 0.28);
        match &self.head {
            Some(head) => img(head.clone())
                .flex_none()
                .size(px(size))
                .rounded(corner)
                .into_any_element(),
            None => div()
                .h_flex()
                .flex_none()
                .size(px(size))
                .rounded(corner)
                .items_center()
                .justify_center()
                .bg(c.primary)
                .child(
                    AnimatedIcon::new(id, IconName::User, c.primary_foreground)
                        .size(px(size * 0.6)),
                )
                .into_any_element(),
        }
    }

    /// A server as a picture to click, shaded at the bottom for its name.
    /// The look decides its size and what is written on it, and what comes of
    /// the pointer being over it, by a share from 0 to 1.
    pub(super) fn server_picture(
        &self,
        ix: usize,
        instance: &InstanceInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, f32) {
        let id = instance.id.clone();
        let (over, on_hover) = hover(("server", ix), window, cx);
        let layer = || div().absolute().top_0().left_0().size_full();
        let picture = reachable(div().id(("server", ix)), cx)
            .relative()
            .flex_none()
            .rounded(ROUND)
            .cursor_pointer()
            .on_hover(on_hover)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.select(id.clone(), window, cx);
            }))
            .child(layer().child(cover(self.card_picture(instance)).rounded(ROUND)))
            .child(layer().rounded(ROUND).bg(fade(180., 0.78)));
        (picture, over)
    }
}

#[cfg(test)]
mod tests {
    use super::fitting;

    #[test]
    fn long_names_are_set_smaller() {
        assert_eq!(fitting("Oak", 600., 96.), 96.);
        let long = fitting("Supercalifragilistic", 600., 96.);
        assert!((24. ..96.).contains(&long), "{long}");
        // Two words can stand on two lines, and stay larger for it.
        assert!(fitting("Extraordinary Adventures", 600., 96.) > long);
    }
}
