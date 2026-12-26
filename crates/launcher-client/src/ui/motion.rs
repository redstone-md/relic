//! How things move: values that glide to where they should be, and elements
//! that arrive instead of appearing. Everything here stands still when the
//! app is set to reduce motion.

use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{Animation, AnimationElement, AnimationExt, App, ElementId, Entity, Window, px};

/// How long a value takes to reach a new target.
const GLIDE: f32 = 0.26;
/// How long an element takes to arrive.
const ARRIVAL: f32 = 0.36;

/// Fast at first and settling softly, like something with weight.
pub fn settle(at: f32) -> f32 {
    1. - (1. - at.clamp(0., 1.)).powi(4)
}

/// A value on its way from one target to the next.
#[derive(Clone, Copy)]
struct Glide {
    from: f32,
    to: f32,
    since: Instant,
}

impl Glide {
    fn at(&self, now: Instant, seconds: f32) -> f32 {
        let share = now.duration_since(self.since).as_secs_f32() / seconds;
        self.from + (self.to - self.from) * settle(share)
    }

    /// Heads for `to` from wherever the value is right now.
    fn aim(&mut self, to: f32, now: Instant, seconds: f32) {
        if self.to != to {
            *self = Glide {
                from: self.at(now, seconds),
                to,
                since: now,
            };
        }
    }

    fn moving(&self, now: Instant, seconds: f32) -> bool {
        self.from != self.to && now.duration_since(self.since).as_secs_f32() < seconds
    }
}

/// `to`, reached gradually whenever it changes. Starts out at its target.
pub fn glide(id: impl Into<ElementId>, to: f32, window: &mut Window, cx: &mut App) -> f32 {
    glide_for(id, to, GLIDE, window, cx)
}

/// A [`glide`] that takes `seconds`.
pub fn glide_for(
    id: impl Into<ElementId>,
    to: f32,
    seconds: f32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    if cx.reduce_motion() {
        return to;
    }
    let now = Instant::now();
    let id = ElementId::from((id.into(), "glide"));
    let state = window.use_keyed_state(id, cx, |_, _| Glide {
        from: to,
        to,
        since: now,
    });
    let glide = state.update(cx, |glide, _| {
        glide.aim(to, now, seconds);
        *glide
    });
    if glide.moving(now, seconds) {
        window.request_animation_frame();
    }
    glide.at(now, seconds)
}

/// Whether the pointer is over an element, from 0 to 1, and the listener for
/// its `on_hover`.
pub fn hover(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> (f32, impl Fn(&bool, &mut Window, &mut App) + 'static) {
    let id = id.into();
    let over: Entity<bool> =
        window.use_keyed_state(ElementId::from((id.clone(), "over")), cx, |_, _| false);
    let to = if *over.read(cx) { 1. } else { 0. };
    let share = glide(ElementId::from((id, "hover")), to, window, cx);
    let listener = move |hovered: &bool, _: &mut Window, cx: &mut App| {
        over.update(cx, |over, cx| {
            *over = *hovered;
            cx.notify();
        });
    };
    (share, listener)
}

/// Seconds that pass only while `running`, for motion that never ends: it
/// freezes in place instead of jumping back, and costs nothing meanwhile.
pub fn clock(id: impl Into<ElementId>, running: bool, window: &mut Window, cx: &mut App) -> f32 {
    let state = window.use_keyed_state(id, cx, |_, _| (0f32, None::<Instant>));
    let running = running && !cx.reduce_motion();
    if running {
        window.request_animation_frame();
    }
    state.update(cx, |(passed, last), _| {
        let now = Instant::now();
        let before = last.take();
        if running {
            // A frame that came late must not show as a leap.
            *passed += before.map_or(0., |at| now.duration_since(at).as_secs_f32().min(0.05));
            *last = Some(now);
        }
        *passed
    })
}

/// Lets `el` arrive after `delay` milliseconds, by `(x, y)` pixels from where
/// it belongs. It arrives again whenever `id` changes.
pub fn arrive<E>(
    el: E,
    id: impl Into<ElementId>,
    delay: u16,
    (x, y): (f32, f32),
) -> AnimationElement<E>
where
    E: Styled + IntoElement + 'static,
{
    let wait = f32::from(delay) / 1000.;
    let whole = wait + ARRIVAL;
    el.with_animation(
        id,
        Animation::new(Duration::from_secs_f32(whole)),
        move |el, at| {
            let at = settle((at * whole - wait) / ARRIVAL);
            el.relative()
                .left(px(x * (1. - at)))
                .top(px(y * (1. - at)))
                .opacity(at)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glide_turned_around_midway_does_not_jump() {
        let start = Instant::now();
        let mut glide = Glide {
            from: 0.,
            to: 1.,
            since: start,
        };
        let midway = start + Duration::from_millis(100);
        let before = glide.at(midway, 0.4);
        assert!(before > 0. && before < 1.);

        glide.aim(0., midway, 0.4);
        assert!((glide.at(midway, 0.4) - before).abs() < 1e-6);
        let end = midway + Duration::from_millis(400);
        assert_eq!(glide.at(end, 0.4), 0.);
        assert!(!glide.moving(end, 0.4));
    }
}
