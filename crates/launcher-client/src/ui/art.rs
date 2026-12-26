//! The launcher's own pictures: one landscape and one floating island for
//! every scene a server can choose. `packaging/art` renders them; the
//! smaller copies are made there too.

use std::sync::{Arc, OnceLock};

use gpui_kit::{Hsla, Image, ImageFormat};
use relic_proto::Scene;

use super::theme::parse_hex;

/// The pictures of one scene.
pub struct Art {
    /// Fills a window.
    pub wide: Arc<Image>,
    /// The same view, small enough for a card.
    pub card: Arc<Image>,
    /// The same view out of focus, to put words over.
    pub haze: Arc<Image>,
    /// The island on its own, with nothing around it.
    pub isle: Arc<Image>,
    /// The air around the island, from the top down.
    pub air: (Hsla, Hsla),
}

macro_rules! art {
    ($name:literal, $top:literal, $bottom:literal) => {
        Art {
            wide: picture(
                ImageFormat::Jpeg,
                include_bytes!(concat!("../../assets/art/", $name, ".jpg")),
            ),
            card: picture(
                ImageFormat::Jpeg,
                include_bytes!(concat!("../../assets/art/", $name, "-card.jpg")),
            ),
            haze: picture(
                ImageFormat::Jpeg,
                include_bytes!(concat!("../../assets/art/", $name, "-haze.jpg")),
            ),
            isle: picture(
                ImageFormat::Webp,
                include_bytes!(concat!("../../assets/art/", $name, "-isle.webp")),
            ),
            air: (color($top), color($bottom)),
        }
    };
}

fn picture(format: ImageFormat, bytes: &[u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(format, bytes.to_vec()))
}

fn color(hex: &str) -> Hsla {
    parse_hex(hex).expect("the colors here are written right")
}

/// The pictures of `scene`. Each set is read once and kept.
pub fn of(scene: Scene) -> &'static Art {
    static SETS: [OnceLock<Art>; 5] = [const { OnceLock::new() }; 5];
    match scene {
        Scene::Mine => SETS[0].get_or_init(|| art!("mine", "#3b2517", "#b9803c")),
        Scene::Deep => SETS[1].get_or_init(|| art!("deep", "#15123f", "#4c43a8")),
        Scene::Forest => SETS[2].get_or_init(|| art!("forest", "#14506a", "#63a68c")),
        Scene::Desert => SETS[3].get_or_init(|| art!("desert", "#7d2f2a", "#e39a5c")),
        Scene::Snow => SETS[4].get_or_init(|| art!("snow", "#24347c", "#8ea9e4")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_has_its_pictures() {
        for scene in [
            Scene::Mine,
            Scene::Deep,
            Scene::Forest,
            Scene::Desert,
            Scene::Snow,
        ] {
            let art = of(scene);
            assert_ne!(art.wide.id(), art.card.id());
            assert_ne!(art.air.0, art.air.1);
        }
    }
}
