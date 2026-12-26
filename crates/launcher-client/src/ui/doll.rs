//! The figure on the skin screen: turns with the pointer, and is drawn anew
//! only while something about it changes.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, Corners, Hsla, MouseMoveEvent, Pixels, RenderImage, Rgba, Window, canvas, div, px,
};
use image::{Frame, RgbaImage};

use super::figure::{Figure, blank_skin};

/// Everything a frame is drawn from, but for where the pointer is.
#[derive(Clone, PartialEq)]
struct Worn {
    skin: Option<Arc<RgbaImage>>,
    slim: bool,
    accent: [f32; 3],
}

/// What moves between frames, and what the last frame left behind.
struct Motion {
    last: Option<Instant>,
    /// Where the pointer is and where the figure has turned to so far, both
    /// 0 to 1 each way.
    aim: (f32, f32),
    turned: (f32, f32),
    bounds: Option<Bounds<Pixels>>,
    shown: Option<Shown>,
}

struct Shown {
    worn: Worn,
    turned: (f32, f32),
    size: (u32, u32),
    picture: Arc<RenderImage>,
}

pub struct Doll {
    worn: Worn,
    motion: Rc<RefCell<Motion>>,
}

impl Doll {
    pub fn new() -> Self {
        Self {
            worn: Worn {
                skin: None,
                slim: false,
                accent: [0.5; 3],
            },
            motion: Rc::new(RefCell::new(Motion {
                last: None,
                aim: (0.5, 0.5),
                turned: (0.5, 0.5),
                bounds: None,
                shown: None,
            })),
        }
    }

    pub fn wear(&mut self, skin: Option<Arc<RgbaImage>>, slim: bool, accent: Hsla) {
        let color = Rgba::from(accent);
        self.worn = Worn {
            skin,
            slim,
            accent: [color.r, color.g, color.b],
        };
    }
}

/// Draws the whole picture, its rows shared out between the processor's
/// cores.
fn draw(figure: &Figure, width: u32, height: u32, rays: u32) -> Option<RgbaImage> {
    let line = width as usize * 4;
    let mut bytes = vec![0u8; line * height as usize];
    if bytes.is_empty() {
        return None;
    }
    let workers = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .clamp(1, 8);
    let share = (height as usize).div_ceil(workers);
    std::thread::scope(|scope| {
        for (ix, rows) in bytes.chunks_mut(share * line).enumerate() {
            scope.spawn(move || {
                for (y, row) in rows.chunks_exact_mut(line).enumerate() {
                    let y = (ix * share + y) as u32;
                    for (x, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        *pixel = figure.pixel(x as u32, y, width, height, rays);
                    }
                }
            });
        }
    });
    RgbaImage::from_raw(width, height, bytes)
}

fn paint(worn: &Worn, motion: &RefCell<Motion>, bounds: Bounds<Pixels>, window: &mut Window) {
    let scale = window.scale_factor();
    let device = |length: Pixels| (f32::from(length) * scale).ceil() as u32;
    let size = (device(bounds.size.width), device(bounds.size.height));

    let mut motion = motion.borrow_mut();
    motion.bounds = Some(bounds);
    let now = Instant::now();
    let since = motion.last.replace(now);
    let off = |motion: &Motion| {
        (motion.aim.0 - motion.turned.0)
            .abs()
            .max((motion.aim.1 - motion.turned.1).abs())
    };
    if off(&motion) > 0.002 {
        let dt = since.map_or(0., |last| now.duration_since(last).as_secs_f32().min(0.05));
        let ease = (dt * 7.).min(1.);
        motion.turned.0 += (motion.aim.0 - motion.turned.0) * ease;
        motion.turned.1 += (motion.aim.1 - motion.turned.1) * ease;
        window.request_animation_frame();
    }

    let turned = motion.turned;
    let fresh = motion
        .shown
        .as_ref()
        .is_some_and(|old| old.worn == *worn && old.turned == turned && old.size == size);
    if !fresh {
        let blank;
        let skin = match &worn.skin {
            Some(skin) => skin.as_ref(),
            None => {
                blank = blank_skin(worn.accent);
                &blank
            }
        };
        let figure = Figure::new(skin, worn.slim, turned);
        // Dense screens hide the steps on an edge by themselves.
        let rays = if scale < 1.5 { 2 } else { 1 };
        let Some(picture) = draw(&figure, size.0, size.1, rays) else {
            return;
        };
        let old = motion.shown.replace(Shown {
            worn: worn.clone(),
            turned,
            size,
            picture: Arc::new(RenderImage::new(vec![Frame::new(picture)])),
        });
        if let Some(old) = old {
            window.drop_image(old.picture).ok();
        }
    }
    let Some(shown) = &motion.shown else { return };
    let picture = shown.picture.clone();
    if let Err(err) = window.paint_image(bounds, bounds, Corners::default(), picture, 0, false) {
        tracing::warn!("could not draw the skin: {err}");
    }
}

impl Render for Doll {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (worn, motion) = (self.worn.clone(), self.motion.clone());
        div()
            .size_full()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let mut motion = this.motion.borrow_mut();
                let Some(bounds) = motion.bounds else { return };
                let within = |at: Pixels, from: Pixels, length: Pixels| {
                    ((at - from) / length.max(px(1.))).clamp(0., 1.)
                };
                motion.aim = (
                    within(event.position.x, bounds.origin.x, bounds.size.width),
                    within(event.position.y, bounds.origin.y, bounds.size.height),
                );
                cx.notify();
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| paint(&worn, &motion, bounds, window),
                )
                .size_full(),
            )
    }
}
