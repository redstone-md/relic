//! What lies behind everything: the chosen server's picture on the home
//! screen, and the same picture out of focus behind the rest.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, Div, Image, ObjectFit, SharedString, Window, div,
    ease_in_out, img, linear_color_stop, linear_gradient, relative,
};
use relic_proto::{InstanceInfo, Scene};

use super::app::{Launcher, Screen};
use super::art::{self, Art};
use super::look::Look;
use super::motion::settle;
use super::widgets::{fade, shade};

/// How long one picture takes to give way to the next.
const CROSSFADE: Duration = Duration::from_millis(600);

fn layer() -> Div {
    div().absolute().top_0().left_0().size_full()
}

/// `draw` coming up over `before`, once for every `id`. It is given how far
/// along that is.
fn replace(before: Option<Div>, id: String, draw: impl Fn(f32) -> Div + 'static) -> Div {
    layer().children(before).child(layer().with_animation(
        SharedString::from(id),
        Animation::new(CROSSFADE),
        move |el, at| el.opacity(ease_in_out(at)).child(draw(at)),
    ))
}

/// A picture that fills its parent and is cut to it.
pub fn cover(picture: Arc<Image>) -> gpui_kit::Img {
    // Laid out in the flow, it would grow to its own proportions instead of
    // keeping to its place.
    img(picture)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .object_fit(ObjectFit::Cover)
}

impl Launcher {
    /// The picture of a server for a card: its own banner, else its scene.
    pub(super) fn card_picture(&self, instance: &InstanceInfo) -> Arc<Image> {
        self.banner(instance)
            .unwrap_or_else(|| art::of(instance.scene).card.clone())
    }

    fn banner(&self, instance: &InstanceInfo) -> Option<Arc<Image>> {
        self.picture(instance.banner_url.as_deref()?)
    }

    /// The scene in view: the chosen server's, once there is one to choose.
    pub(super) fn scene(&self) -> Scene {
        self.selected()
            .filter(|_| self.screen.inside())
            .map_or(Scene::default(), |instance| instance.scene)
    }

    /// The large picture in view: the chosen server's banner, else the
    /// wallpaper of the whole place, else the scene.
    pub(super) fn view(&self) -> Arc<Image> {
        self.selected()
            .filter(|_| self.screen.inside())
            .and_then(|instance| self.banner(instance))
            .or_else(|| self.background.clone())
            .unwrap_or_else(|| art::of(self.scene()).wide.clone())
    }

    /// The large picture, coming up over the one shown before it.
    pub(super) fn crossfade(&self) -> Div {
        let now = self.view();
        let id = format!("view-{}", now.id());
        let before = self.before.clone().filter(|old| old.id() != now.id());
        // The new one drifts into place while it comes up.
        replace(before.map(|old| layer().child(cover(old))), id, move |at| {
            let past = 0.05 * (1. - settle(at));
            layer().overflow_hidden().child(
                layer()
                    .left(relative(-past / 2.))
                    .top(relative(-past / 2.))
                    .size(relative(1. + past))
                    .child(cover(now.clone())),
            )
        })
    }

    /// What `draw` makes of the scene in view, coming up over what it made
    /// of the scene before.
    fn scenery(&self, draw: impl Fn(&'static Art) -> Div + 'static) -> Div {
        let (old, now) = (self.scene_before, self.scene());
        let before = (old != now).then(|| draw(art::of(old)));
        replace(before, format!("scene-{now:?}"), move |_| {
            draw(art::of(now))
        })
    }

    /// Whether the window is one large picture right now, so that what is
    /// written on it is white whatever the server's colors are.
    pub(super) fn on_picture(&self, cx: &Context<Self>) -> bool {
        match self.screen {
            Screen::Home => matches!(Look::current(cx), Look::Panorama | Look::Island),
            screen => !screen.inside(),
        }
    }

    /// The layer behind the title bar and the screen.
    pub(super) fn backdrop(&self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let ground = cx.theme().colors.background;
        let haze = |veil: f32| {
            layer()
                .child(self.scenery(|art| layer().child(cover(art.haze.clone()))))
                .child(layer().bg(ground.opacity(veil)))
                .into_any_element()
        };
        match (self.screen, Look::current(cx)) {
            (Screen::Home, Look::Panorama) => layer()
                .child(self.crossfade())
                // Words stand on the left and along the bottom, and the title
                // bar at the top; the picture is left alone elsewhere.
                .child(layer().bg(linear_gradient(
                    90.,
                    linear_color_stop(shade(0.62), 0.),
                    linear_color_stop(shade(0.), 0.62),
                )))
                .child(layer().top_auto().bottom_0().h_1_2().bg(fade(180., 0.7)))
                .child(layer().h_24().bg(fade(0., 0.45)))
                .into_any_element(),
            (Screen::Home, Look::Island) => self
                .scenery(|art| {
                    let (top, bottom) = art.air;
                    layer().bg(linear_gradient(
                        180.,
                        linear_color_stop(top, 0.),
                        linear_color_stop(bottom, 1.),
                    ))
                })
                .into_any_element(),
            (Screen::Home, Look::Shelf) => haze(0.55),
            (Screen::Home, Look::Library) => layer().bg(ground).into_any_element(),
            (screen, _) if !screen.inside() => layer()
                .child(self.crossfade())
                .child(layer().bg(linear_gradient(
                    90.,
                    linear_color_stop(shade(0.5), 0.),
                    linear_color_stop(shade(0.), 0.7),
                )))
                .child(layer().h_24().bg(fade(0., 0.45)))
                .into_any_element(),
            _ => haze(0.72),
        }
    }
}
