//! The few controls every screen shares.

use std::rc::Rc;

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, App, Background, BoxShadow, ClickEvent, Div, ElementId, Entity,
    FontWeight, Hsla, Pixels, SharedString, Window, div, hsla, linear_color_stop, linear_gradient,
    point, px, relative,
};

use super::icon::{AnimatedIcon, IconName};
use super::motion::{glide, glide_for};

/// The corner of a panel. What lies inside one is rounder by less: this,
/// less the space around it.
pub const ROUND: Pixels = px(18.);

/// The space between panels, and between them and the window's edge.
pub const GAP: Pixels = px(12.);
pub const EDGE: Pixels = px(24.);

/// The color of words right on a picture. Pictures are always shaded where
/// words go, so this does not follow the server's colors.
pub fn paper() -> Hsla {
    hsla(0., 0., 1., 1.)
}

/// Black at `share` of its strength, to shade a picture with.
pub fn shade(share: f32) -> Hsla {
    hsla(0., 0., 0., share)
}

/// Shade that grows from nothing to `share` across `angle` degrees.
pub fn fade(angle: f32, share: f32) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(shade(0.), 0.),
        linear_color_stop(shade(share), 1.),
    )
}

/// The soft shadow under whatever lies over a picture.
pub fn lifted() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: shade(0.28),
        offset: point(px(0.), px(8.)),
        blur_radius: px(28.),
        spread_radius: px(-6.),
        inset: false,
    }]
}

/// The fill of a panel: the server's surface with a hint of what is behind.
pub fn surface(cx: &App) -> Hsla {
    let c = &cx.theme().colors;
    c.background.blend(c.secondary.opacity(0.55)).opacity(0.86)
}

/// The thin light edge that parts a panel from what is behind it.
pub fn rim(cx: &App) -> Hsla {
    cx.theme().colors.foreground.opacity(0.09)
}

/// What the pointer does to a panel or a row.
pub fn lit(cx: &App) -> Hsla {
    cx.theme().colors.foreground.opacity(0.08)
}

/// Something sunk into a panel, like the track of a bar.
pub fn well(cx: &App) -> Hsla {
    cx.theme().colors.foreground.opacity(0.1)
}

/// Lets the keyboard reach a clickable element, and shows when it has.
/// Enter and Space then do what a click does.
pub fn reachable<E: StatefulInteractiveElement>(el: E, cx: &App) -> E {
    let ink = cx.theme().colors.foreground;
    el.tab_index(0)
        .focus_visible(move |style| style.border_2().border_color(ink))
}

/// Names and numbers: the heaviest cut, set tight.
pub fn title(text: impl Into<SharedString>, size: f32) -> Div {
    div()
        .font_weight(FontWeight::BLACK)
        .text_size(px(size))
        .line_height(px((size * 1.08).ceil()))
        .child(text.into())
}

/// A slab of the interface. One right on a picture is [`lifted`] as well.
pub fn panel(cx: &App) -> Div {
    div()
        .rounded(ROUND)
        .border_1()
        .border_color(rim(cx))
        .bg(surface(cx))
        .overflow_hidden()
}

/// A small dark plate for a few words on a picture.
pub fn chip() -> Div {
    div()
        .h_flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h(px(30.))
        .px_3()
        .rounded_full()
        .bg(shade(0.42))
        .text_color(paper())
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
}

/// A round button with nothing but an icon in it.
pub fn round_button(
    id: impl Into<ElementId>,
    icon: IconName,
    size: f32,
    (ink, fill, over): (Hsla, Hsla, Hsla),
    window: &mut Window,
    cx: &mut App,
) -> gpui_kit::Stateful<Div> {
    let id = id.into();
    let beat = hover_beat(&id, window, cx);
    reachable(div().id(id.clone()), cx)
        .h_flex()
        .flex_none()
        .size(px(size))
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(fill)
        .cursor_pointer()
        .hover(move |style| style.bg(over))
        .on_hover(advance(&beat))
        .child(
            AnimatedIcon::new((id, "icon"), icon, ink)
                .size(px((size * 0.48).round()))
                .play(*beat.read(cx)),
        )
}

/// A progress bar. Without a known share, a piece slides along it.
pub fn bar(
    id: impl Into<ElementId>,
    done: Option<f32>,
    fill: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let id = id.into();
    let track = div()
        .relative()
        .w_full()
        .h(px(8.))
        .rounded_full()
        .bg(well(cx))
        .overflow_hidden();
    let piece = div().h_full().rounded_full().bg(fill);
    match done {
        // Never shorter than it is tall, so that it stays round.
        Some(done) => {
            // Steps of the work are uneven; the bar runs through them.
            let done = glide_for(id, done.clamp(0., 1.), 0.5, window, cx);
            track.child(piece.min_w(px(8.)).w(relative(done)))
        }
        None => track.child(
            piece.absolute().top_0().w(relative(0.3)).with_animation(
                id,
                Animation::new(std::time::Duration::from_millis(1400))
                    .repeat()
                    .with_easing(gpui_kit::ease_in_out),
                |piece, at| piece.left(relative(at * 1.3 - 0.3)),
            ),
        ),
    }
}

/// Counts how many times the pointer has entered an element. Icons play
/// once per count, so each hover replays them and a replay always finishes.
pub fn hover_beat(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<usize> {
    window.use_keyed_state(ElementId::from((id.clone(), "beat")), cx, |_, _| 0usize)
}

/// A hover listener that advances a [`hover_beat`].
pub fn advance(beat: &Entity<usize>) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let beat = beat.clone();
    move |hovered, _, cx| {
        if *hovered {
            beat.update(cx, |beat, cx| {
                *beat += 1;
                cx.notify();
            });
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Primary,
    Ghost,
    /// No frame: for secondary actions that should not compete.
    Quiet,
}

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Btn {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<IconName>,
    kind: Kind,
    loading: bool,
    disabled: bool,
    full: bool,
    on_click: Option<OnClick>,
}

impl Btn {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            kind: Kind::Ghost,
            loading: false,
            disabled: false,
            full: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    pub fn quiet(mut self) -> Self {
        self.kind = Kind::Quiet;
        self
    }

    /// Shows a spinner and ignores clicks.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full(mut self) -> Self {
        self.full = true;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Btn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let beat = hover_beat(&self.id, window, cx);
        let theme = cx.theme();
        let c = &theme.colors;
        let (bg, hover, fg, border): (Hsla, Hsla, Hsla, Hsla) = match self.kind {
            Kind::Primary => (c.primary, c.primary_hover, c.primary_foreground, c.primary),
            Kind::Ghost => (well(cx), c.foreground.opacity(0.16), c.foreground, rim(cx)),
            Kind::Quiet => {
                let clear = c.foreground.opacity(0.);
                (clear, lit(cx), c.muted_foreground, clear)
            }
        };
        let inert = self.disabled || self.loading;
        let icon_size = px(16.);
        let icon = if self.loading {
            Some(IconName::Loader)
        } else {
            self.icon
        };

        div()
            .id(self.id.clone())
            .h_flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_2()
            .h(px(42.))
            .rounded(px(12.))
            .px(if self.label.is_some() {
                px(16.)
            } else {
                px(10.)
            })
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .font_weight(FontWeight::MEDIUM)
            .text_sm()
            .when(self.full, |el| el.w_full())
            .when(inert, |el| el.opacity(0.6))
            .when(!inert, |el| {
                reachable(el, cx)
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .active(|style| style.opacity(0.85))
                    .on_hover(advance(&beat))
                    .when_some(self.on_click, |el, on_click| {
                        el.on_click(move |event, window, cx| on_click(event, window, cx))
                    })
            })
            .when_some(icon, |el, icon| {
                el.child(
                    AnimatedIcon::new((self.id.clone(), "icon"), icon, fg)
                        .size(icon_size)
                        .play(*beat.read(cx))
                        .looping(self.loading),
                )
            })
            .when_some(self.label, |el, label| el.child(label))
    }
}

/// A labelled text input with an icon that reacts to the pointer.
#[derive(IntoElement)]
pub struct Field {
    id: ElementId,
    label: SharedString,
    icon: IconName,
    input: Entity<InputState>,
    disabled: bool,
}

impl Field {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: IconName,
        input: &Entity<InputState>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            input: input.clone(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let beat = hover_beat(&self.id, window, cx);
        let dim = cx.theme().colors.muted_foreground;
        div()
            .id(self.id.clone())
            .v_flex()
            .w_full()
            .gap_1()
            .on_hover(advance(&beat))
            .child(div().text_xs().text_color(dim).child(self.label))
            .child(
                Input::new(&self.input)
                    .large()
                    .disabled(self.disabled)
                    .prefix(
                        AnimatedIcon::new((self.id.clone(), "icon"), self.icon, dim)
                            .size(px(16.))
                            .play(*beat.read(cx)),
                    ),
            )
    }
}

/// One line of feedback under a form: what went wrong, or what happened.
pub fn message(id: &'static str, text: SharedString, is_error: bool, cx: &App) -> impl IntoElement {
    let c = &cx.theme().colors;
    let color = if is_error { c.danger } else { c.success };
    let icon = if is_error {
        IconName::Alert
    } else {
        IconName::Check
    };
    div()
        .h_flex()
        .w_full()
        .items_start()
        .gap_2()
        .text_sm()
        .text_color(color)
        // Plays once when the message appears, and again when its text changes.
        .child(
            AnimatedIcon::new((ElementId::from(id), text.clone()), icon, color)
                .size(px(16.))
                .play(1),
        )
        .child(div().flex_1().min_w_0().child(text))
}

type OnChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// An on/off switch: a knob that sits left when off and right when on.
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    on: bool,
    on_change: Option<OnChange>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on: false,
            on_change: None,
        }
    }

    pub fn checked(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on = self.on;
        let at = glide(self.id.clone(), if on { 1. } else { 0. }, window, cx);
        let c = &cx.theme().colors;
        let track = c.foreground.opacity(0.18);
        let knob = if at > 0.5 {
            c.primary_foreground
        } else {
            c.foreground
        };
        reachable(div().id(self.id), cx)
            .h_flex()
            .flex_none()
            .w(px(44.))
            .h(px(26.))
            .p(px(4.))
            .rounded_full()
            .bg(track.blend(c.primary.opacity(at)))
            .cursor_pointer()
            .child(div().ml(px(18. * at)).size(px(18.)).rounded_full().bg(knob))
            .when_some(self.on_change, |el, on_change| {
                el.on_click(move |_, window, cx| on_change(&!on, window, cx))
            })
    }
}
