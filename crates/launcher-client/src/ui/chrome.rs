//! The strip along the top of the window: whose launcher this is, a place
//! to drag the window by, the server's links, the player, and the buttons
//! that minimize, maximize and close the window.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, FontWeight, Hsla, MouseButton, SharedString, Window, WindowControlArea,
    div, img, px,
};

use super::app::{Launcher, Newer, PlayState, Screen};
use super::control::{self, Control};
use super::icon::IconName;
use super::widgets::{EDGE, paper, reachable, round_button, shade, title};
use crate::lang::{Msg, t, tf};

/// How tall the bar is.
pub(super) const HEIGHT: f32 = 60.;

/// The colors of the bar: what it is written in, the plates its buttons
/// have, and what the pointer makes of them.
#[derive(Clone, Copy)]
struct Ink {
    text: Hsla,
    plate: Hsla,
    over: Hsla,
}

impl Launcher {
    fn bar_ink(&self, cx: &Context<Self>) -> Ink {
        if self.on_picture(cx) {
            return Ink {
                text: paper(),
                plate: shade(0.32),
                over: shade(0.55),
            };
        }
        let text = cx.theme().colors.foreground;
        Ink {
            text,
            plate: text.opacity(0.08),
            over: text.opacity(0.16),
        }
    }

    /// The top of a screen that is not home: the way back, and its name.
    pub(super) fn header(
        &self,
        name: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.header_to(name, Screen::Home, window, cx)
    }

    /// A header whose arrow leads back to `back`.
    pub(super) fn header_to(
        &self,
        name: &'static str,
        back: Screen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ink = self.bar_ink(cx);
        let colors = (ink.text, ink.plate, ink.over);
        div()
            .h_flex()
            .flex_none()
            .items_center()
            .gap_4()
            .pb_3()
            .child(
                round_button("back", IconName::ArrowLeft, 42., colors, window, cx).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.go(back, cx);
                    }),
                ),
            )
            .child(title(name, 28.))
            .into_any_element()
    }

    /// The server's links, by their icons.
    fn links(&self, ink: Ink, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let links = self
            .handshake
            .as_ref()
            .map(|h| h.links.clone())
            .unwrap_or_default();
        links
            .into_iter()
            .enumerate()
            .map(|(ix, link)| {
                let icon = IconName::for_link(link.icon.as_deref());
                let (name, url) = (SharedString::from(link.label), link.url);
                let colors = (ink.text, ink.plate, ink.over);
                round_button(("link", ix), icon, 36., colors, window, cx)
                    .tooltip(move |window, cx| Tooltip::new(name.clone()).build(window, cx))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_link(&url, cx);
                    }))
                    .into_any_element()
            })
            .collect()
    }

    /// Who is playing. Their skin is a click away.
    fn me(&self, ink: Ink, cx: &mut Context<Self>) -> AnyElement {
        let name: SharedString = self
            .account
            .as_ref()
            .map(|a| a.username.clone())
            .unwrap_or_default()
            .into();
        reachable(div().id("me"), cx)
            .h_flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(36.))
            .max_w(px(200.))
            .pl(px(5.))
            .pr_4()
            .rounded_full()
            .bg(ink.plate)
            .cursor_pointer()
            .hover(move |style| style.bg(ink.over))
            .tooltip(|window, cx| Tooltip::new(t(Msg::ChangeSkin)).build(window, cx))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.go(Screen::Skin, cx);
            }))
            .child(self.face("face", 26., cx))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(name),
            )
            .into_any_element()
    }

    /// The word that a newer launcher is there, as a button.
    fn update_pill(&self, newer: Newer, cx: &mut Context<Self>) -> AnyElement {
        let c = &cx.theme().colors;
        // Restarting mid-install would leave the game half set up.
        let busy = matches!(self.play, PlayState::Working { .. });
        let says = match &newer {
            Newer::Installed { version } => tf(Msg::RestartToUpdate, &[version]),
            Newer::Released { version, .. } => tf(Msg::UpdateReleased, &[version]),
        };
        div()
            .id("newer-release")
            .h_flex()
            .flex_none()
            .h(px(36.))
            .items_center()
            .px_4()
            .rounded_full()
            .bg(c.primary)
            .text_color(c.primary_foreground)
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .child(says)
            .when(busy, |el| el.opacity(0.6))
            .when(!busy, |el| {
                reachable(el, cx).cursor_pointer().on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| match &newer {
                        Newer::Installed { .. } => this.restart(cx),
                        Newer::Released { page, .. } => this.open_link(page, cx),
                    },
                ))
            })
            .into_any_element()
    }

    pub(super) fn title_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let ink = self.bar_ink(cx);
        let name = match &self.handshake {
            Some(handshake) if self.screen.inside() => handshake.server_name.clone(),
            _ => "Relic".to_owned(),
        };
        let mac = cfg!(target_os = "macos");

        let brand = div()
            .id("window-drag")
            .h_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .items_center()
            .gap_3()
            // macOS keeps its own three buttons on the left.
            .pl(if mac { px(92.) } else { EDGE })
            .window_control_area(WindowControlArea::Drag)
            .when(!cfg!(target_os = "windows"), |el| {
                el.on_mouse_down(MouseButton::Left, |_, window, _| {
                    window.start_window_move();
                })
            })
            .children(
                self.logo
                    .clone()
                    .map(|logo| img(logo).h(px(28.)).max_w(px(120.))),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_base()
                    .font_weight(FontWeight::BOLD)
                    .child(name),
            );

        let mut bar = div()
            .h_flex()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
            .items_center()
            .gap_2()
            .pr_3()
            .text_color(ink.text)
            .child(brand);
        if let Some(newer) = self.newer.clone() {
            bar = bar.child(self.update_pill(newer, cx));
        }
        if self.screen == Screen::Home {
            let colors = (ink.text, ink.plate, ink.over);
            bar = bar
                .children(self.links(ink, window, cx))
                .child(self.me(ink, cx))
                .child(
                    round_button("settings", IconName::Settings, 36., colors, window, cx)
                        .tooltip(|window, cx| Tooltip::new(t(Msg::Settings)).build(window, cx))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.go(Screen::Settings, cx);
                        })),
                );
        }
        bar.when(!mac, |el| {
            el.child(
                div()
                    .h_flex()
                    .flex_none()
                    .pl_2()
                    .child(control::button(Control::Minimize, ink.text, ink.over, cx))
                    .child(control::button(Control::Maximize, ink.text, ink.over, cx))
                    .child(control::button(Control::Close, ink.text, ink.over, cx)),
            )
        })
        .into_any_element()
    }
}
