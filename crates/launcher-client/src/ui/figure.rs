//! The player's skin worn by a figure: a ray for every point of the picture,
//! against the twelve boxes a player is made of. Around the figure the
//! picture is clear, so it stands in front of anything.

use image::{Rgba, RgbaImage};

/// How much of a picture's height the figure takes; its width is always
/// within half of the height.
const FOCUS: f32 = 1.75;

/// The skin nobody has uploaded yet: a plain figure wearing `accent`.
pub fn blank_skin(accent: [f32; 3]) -> RgbaImage {
    let mut skin = RgbaImage::new(64, 64);
    let mut fill = |x: u32, y: u32, w: u32, h: u32, color: [f32; 3]| {
        let [r, g, b] = color.map(|v| (v.clamp(0., 1.) * 255.).round() as u8);
        for py in y..y + h {
            for px in x..x + w {
                skin.put_pixel(px, py, Rgba([r, g, b, 255]));
            }
        }
    };
    let (bone, slate, ink) = ([0.91, 0.88, 0.81], [0.3, 0.31, 0.36], [0.1, 0.1, 0.12]);
    fill(0, 0, 32, 16, bone);
    fill(10, 12, 1, 1, ink);
    fill(13, 12, 1, 1, ink);
    fill(16, 16, 24, 16, accent);
    fill(40, 16, 16, 16, bone);
    fill(32, 48, 16, 16, bone);
    fill(0, 16, 16, 16, slate);
    fill(16, 48, 16, 16, slate);
    skin
}

/// Brings any skin to the 64×64 layout: the old half-height sheets have one
/// arm and one leg, worn on both sides.
pub fn whole_skin(skin: RgbaImage) -> Option<RgbaImage> {
    match skin.dimensions() {
        (64, 64) => Some(skin),
        (64, 32) => {
            let mut whole = RgbaImage::new(64, 64);
            image::imageops::replace(&mut whole, &skin, 0, 0);
            let limb = |x: u32| image::imageops::crop_imm(&skin, x, 16, 16, 16).to_image();
            image::imageops::replace(&mut whole, &limb(0), 16, 48);
            image::imageops::replace(&mut whole, &limb(40), 32, 48);
            Some(whole)
        }
        _ => None,
    }
}

/// The figure, and the camera looking at it.
pub struct Figure<'a> {
    skin: &'a RgbaImage,
    slim: bool,
    /// Where the camera stands, and its three axes.
    from: [f32; 3],
    forward: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
}

fn norm(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / len, v[1] / len, v[2] / len]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// One ray against the figure: the nearest opaque texel it meets.
struct Ray<'a> {
    skin: &'a RgbaImage,
    from: [f32; 3],
    dir: [f32; 3],
    nearest: f32,
    hit: Option<[f32; 3]>,
}

impl Ray<'_> {
    /// A body part: a box at `center` of `size`, textured from `origin` on
    /// the skin. `puff` inflates it, which is how the outer layer is worn.
    fn part(&mut self, center: [f32; 3], size: [f32; 3], origin: (f32, f32), puff: f32) {
        let mut near = [0f32; 3];
        let mut far = [0f32; 3];
        for axis in 0..3 {
            let half = size[axis] * 0.5 + puff;
            let p = self.from[axis] - center[axis];
            let (t0, t1) = ((-half - p) / self.dir[axis], (half - p) / self.dir[axis]);
            near[axis] = t0.min(t1);
            far[axis] = t0.max(t1);
        }
        let enter = near[0].max(near[1]).max(near[2]);
        let leave = far[0].min(far[1]).min(far[2]);
        if enter > leave || enter < 0. || enter > self.nearest {
            return;
        }
        // Where it entered, in texels from the part's low corner.
        let mut f = [0f32; 3];
        for axis in 0..3 {
            let half = size[axis] * 0.5 + puff;
            let at = self.from[axis] - center[axis] + self.dir[axis] * enter + half;
            f[axis] = (at * size[axis] / (size[axis] + 2. * puff)).clamp(0.01, size[axis] - 0.01);
        }
        let [sx, sy, sz] = size;
        let [dx, dy, dz] = self.dir;
        let (u, v, shade) = if enter == near[1] {
            if dy < 0. {
                (sz + f[0], f[2], 1.)
            } else {
                (sz + sx + f[0], f[2], 0.45)
            }
        } else if enter == near[2] {
            if dz < 0. {
                (sz + f[0], sz + sy - f[1], 0.92)
            } else {
                (2. * sz + 2. * sx - f[0], sz + sy - f[1], 0.92)
            }
        } else if dx < 0. {
            (2. * sz + sx - f[2], sz + sy - f[1], 0.74)
        } else {
            (f[2], sz + sy - f[1], 0.74)
        };
        let (x, y) = ((origin.0 + u) as u32, (origin.1 + v) as u32);
        let Some(texel) = self.skin.get_pixel_checked(x, y) else {
            return;
        };
        if texel[3] < 128 {
            return;
        }
        self.nearest = enter;
        self.hit = Some([0, 1, 2].map(|channel| f32::from(texel[channel]) * shade / 255.));
    }
}

impl<'a> Figure<'a> {
    /// The figure as seen with the pointer at `pointer` (0 to 1 each way):
    /// moving it across walks the camera around.
    pub fn new(skin: &'a RgbaImage, slim: bool, pointer: (f32, f32)) -> Self {
        let yaw = 0.5 + (pointer.0 - 0.5) * 6.;
        let pitch = 0.14 + (0.5 - pointer.1) * 0.5;
        let target = [0., 15., 0.];
        let from = [
            target[0] + 72. * yaw.sin() * pitch.cos(),
            target[1] + 72. * pitch.sin(),
            target[2] + 72. * yaw.cos() * pitch.cos(),
        ];
        let forward = norm([
            target[0] - from[0],
            target[1] - from[1],
            target[2] - from[2],
        ]);
        let right = norm(cross(forward, [0., 1., 0.]));
        let up = cross(right, forward);
        Self {
            skin,
            slim,
            from,
            forward,
            right,
            up,
        }
    }

    /// What a ray through (`x`, `y`) meets: red, green, blue and alpha, each
    /// 0 to 1. The middle of the picture is 0, its top 0.5.
    fn look(&self, x: f32, y: f32) -> [f32; 4] {
        let (from, forward, right, up) = (self.from, self.forward, self.right, self.up);
        let along = |i: usize| forward[i] * FOCUS + x * right[i] + y * up[i];
        // Never exactly along an axis, so no division by zero below.
        let dir = norm([along(0), along(1), along(2)]).map(|v| v + 1e-5);
        let mut ray = Ray {
            skin: self.skin,
            from,
            dir,
            nearest: 1e5,
            hit: None,
        };
        let arm = if self.slim { 3. } else { 4. };
        let reach = 4. + arm * 0.5;
        // Each part twice: the skin itself, then the layer worn over it.
        ray.part([0., 28., 0.], [8., 8., 8.], (0., 0.), 0.);
        ray.part([0., 28., 0.], [8., 8., 8.], (32., 0.), 0.5);
        ray.part([0., 18., 0.], [8., 12., 4.], (16., 16.), 0.);
        ray.part([0., 18., 0.], [8., 12., 4.], (16., 32.), 0.25);
        ray.part([-reach, 18., 0.], [arm, 12., 4.], (40., 16.), 0.);
        ray.part([-reach, 18., 0.], [arm, 12., 4.], (40., 32.), 0.25);
        ray.part([reach, 18., 0.], [arm, 12., 4.], (32., 48.), 0.);
        ray.part([reach, 18., 0.], [arm, 12., 4.], (48., 48.), 0.25);
        ray.part([-2., 6., 0.], [4., 12., 4.], (0., 16.), 0.);
        ray.part([-2., 6., 0.], [4., 12., 4.], (0., 32.), 0.25);
        ray.part([2., 6., 0.], [4., 12., 4.], (16., 48.), 0.);
        ray.part([2., 6., 0.], [4., 12., 4.], (0., 48.), 0.25);
        if let Some([r, g, b]) = ray.hit {
            return [r, g, b, 1.];
        }
        // The shadow it stands in.
        if dir[1] < 0. {
            let t = -from[1] / dir[1];
            let (gx, gz) = (from[0] + dir[0] * t, from[2] + dir[2] * t);
            let away = ((gx / 11.).powi(2) + (gz / 7.).powi(2)).sqrt();
            return [0., 0., 0., 0.55 * (1. - away).clamp(0., 1.)];
        }
        [0.; 4]
    }

    /// One pixel of a `width`×`height` picture as the window wants it, blue
    /// first. `rays` by `rays` of them smooth its edges.
    pub fn pixel(&self, x: u32, y: u32, width: u32, height: u32, rays: u32) -> [u8; 4] {
        let tall = height as f32;
        let mut sum = [0f32; 4];
        for ray in 0..rays * rays {
            let at = |start: u32, step: u32| start as f32 + (step as f32 + 0.5) / rays as f32;
            let across = (at(x, ray % rays) - width as f32 * 0.5) / tall;
            if across.abs() > 0.5 {
                continue;
            }
            let [r, g, b, a] = self.look(across, 0.5 - at(y, ray / rays) / tall);
            for (sum, part) in sum.iter_mut().zip([r * a, g * a, b * a, a]) {
                *sum += part;
            }
        }
        let [r, g, b, a] = sum;
        let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
        let shown = a.max(1e-6);
        [
            byte(b / shown),
            byte(g / shown),
            byte(r / shown),
            byte(a / (rays * rays) as f32),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_figure_stands_in_the_middle() {
        let skin = blank_skin([0.949, 0.706, 0.255]);
        let figure = Figure::new(&skin, false, (0.5, 0.5));
        let (w, h) = (60, 80);
        // The chest is the accent color, blue first.
        let [b, _, r, a] = figure.pixel(w / 2, h / 2, w, h, 2);
        assert!(r > b.saturating_mul(2), "{r} {b}");
        assert_eq!(a, 255);
        assert_eq!(figure.pixel(0, 0, w, h, 2)[3], 0);
    }

    #[test]
    fn old_skins_grow_a_second_side() {
        let mut old = RgbaImage::new(64, 32);
        old.put_pixel(44, 20, Rgba([9, 9, 9, 255]));
        let whole = whole_skin(old).unwrap();
        assert_eq!(whole.dimensions(), (64, 64));
        assert_eq!(whole.get_pixel(36, 52).0, [9, 9, 9, 255]);
        assert!(whole_skin(RgbaImage::new(10, 10)).is_none());
    }
}
