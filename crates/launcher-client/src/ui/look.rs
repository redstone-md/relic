//! The launcher's looks. A look decides where things stand on the home
//! screen and what tiles are made of everywhere else; the colors stay the
//! server's in all of them.

use gpui_kit::{App, Global, Pixels, px};

use crate::lang::{Msg, t};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    /// Tiles edge to edge around the scene.
    #[default]
    Board,
    /// The scene fills the window and everything floats over it, servers in
    /// a row of slots along the bottom.
    Hotbar,
    /// A server is a spine on a shelf; the chosen one stands open.
    Shelf,
    /// Rows of text and no moving pictures.
    List,
}

/// The look in use, where every tile can ask for it.
struct Current(Look);

impl Global for Current {}

impl Look {
    pub const ALL: [Look; 4] = [Look::Board, Look::Hotbar, Look::Shelf, Look::List];

    /// How the settings file writes it down.
    pub fn code(self) -> &'static str {
        match self {
            Look::Board => "board",
            Look::Hotbar => "hotbar",
            Look::Shelf => "shelf",
            Look::List => "list",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|look| look.code() == code)
    }

    pub fn name(self) -> &'static str {
        t(match self {
            Look::Board => Msg::LookBoard,
            Look::Hotbar => Msg::LookHotbar,
            Look::Shelf => Msg::LookShelf,
            Look::List => Msg::LookList,
        })
    }

    pub fn hint(self) -> &'static str {
        t(match self {
            Look::Board => Msg::LookBoardHint,
            Look::Hotbar => Msg::LookHotbarHint,
            Look::Shelf => Msg::LookShelfHint,
            Look::List => Msg::LookListHint,
        })
    }

    pub fn current(cx: &App) -> Self {
        cx.try_global::<Current>()
            .map_or_else(Look::default, |current| current.0)
    }

    pub fn set(self, cx: &mut App) {
        cx.set_global(Current(self));
    }

    /// The gap between tiles.
    pub fn seam(self) -> Pixels {
        match self {
            Look::Board | Look::List => px(1.),
            Look::Shelf => px(4.),
            Look::Hotbar => px(8.),
        }
    }

    /// Whether the scene lies behind the whole window, with tiles over it.
    pub fn floats(self) -> bool {
        self == Look::Hotbar
    }

    /// Whether a screen without a picture of its own shows the scene.
    pub fn has_scene(self) -> bool {
        self != Look::List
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
