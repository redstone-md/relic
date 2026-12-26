//! The launcher's looks. A look decides how the home screen is laid out; the
//! colors stay the server's in all of them.

use gpui_kit::{App, Global};

use crate::lang::{Msg, t};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    /// The landscape fills the window, the servers are cards along the
    /// bottom.
    #[default]
    Panorama,
    /// Every server is a tall picture; the chosen one stands open.
    Shelf,
    /// One server at a time: its island in front of its name.
    Island,
    /// A plain list with the chosen server beside it.
    Library,
}

/// The look in use, where every tile can ask for it.
struct Current(Look);

impl Global for Current {}

impl Look {
    pub const ALL: [Look; 4] = [Look::Panorama, Look::Shelf, Look::Island, Look::Library];

    /// How the settings file writes it down.
    pub fn code(self) -> &'static str {
        match self {
            Look::Panorama => "panorama",
            Look::Shelf => "shelf",
            Look::Island => "island",
            Look::Library => "library",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|look| look.code() == code)
    }

    pub fn name(self) -> &'static str {
        t(match self {
            Look::Panorama => Msg::LookPanorama,
            Look::Shelf => Msg::LookShelf,
            Look::Island => Msg::LookIsland,
            Look::Library => Msg::LookLibrary,
        })
    }

    pub fn hint(self) -> &'static str {
        t(match self {
            Look::Panorama => Msg::LookPanoramaHint,
            Look::Shelf => Msg::LookShelfHint,
            Look::Island => Msg::LookIslandHint,
            Look::Library => Msg::LookLibraryHint,
        })
    }

    pub fn current(cx: &App) -> Self {
        cx.try_global::<Current>()
            .map_or_else(Look::default, |current| current.0)
    }

    pub fn set(self, cx: &mut App) {
        cx.set_global(Current(self));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_read_back_from_the_settings_file() {
        for look in Look::ALL {
            assert_eq!(Look::from_code(look.code()), Some(look));
        }
        assert_eq!(Look::from_code("from-a-newer-launcher"), None);
    }
}
