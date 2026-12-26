//! Relic launcher: connects to a server, signs the player in and starts
//! the game the server describes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backend;
mod lang;
mod ui;

use std::borrow::Cow;

use gpui_kit::component::TitleBar;
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px, size};

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            // The launcher's own face, in every weight it is set in.
            let fonts: [&'static [u8]; 4] = [
                include_bytes!("../assets/fonts/Rubik-Regular.ttf"),
                include_bytes!("../assets/fonts/Rubik-Medium.ttf"),
                include_bytes!("../assets/fonts/Rubik-Bold.ttf"),
                include_bytes!("../assets/fonts/Rubik-Black.ttf"),
            ];
            cx.text_system()
                .add_fonts(fonts.into_iter().map(Cow::Borrowed).collect())
                .expect("the built-in fonts load");
            let bounds = Bounds::centered(None, size(px(1040.), px(660.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                // Matches the .desktop file, so that a dock shows its icon.
                app_id: Some("relic-launcher".into()),
                window_min_size: Some(size(px(900.), px(580.))),
                // The launcher draws its own title bar; the name is still what
                // the taskbar shows.
                titlebar: Some(TitlebarOptions {
                    title: Some("Relic".into()),
                    // In the middle of the launcher's own title bar.
                    traffic_light_position: Some(point(px(20.), px(20.))),
                    ..TitleBar::title_bar_options()
                }),
                ..TitleBar::window_options()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| ui::app::Launcher::new(window, cx))
            })
            .expect("the launcher window opens");
        });
}
