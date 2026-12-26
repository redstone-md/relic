//! The main screen: the chosen server, the others, the news, the player and
//! PLAY. `parts` and `play` draw them; every look puts them together its own
//! way, one file per look.

mod board;
mod hotbar;
mod list;
mod parts;
mod play;
mod shelf;

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, FontWeight, Hsla, SharedString, Window, div, px};
use relic_proto::{FileKind, InstanceInfo, InstanceStatus, LoaderKind};

use super::app::Launcher;
use super::icon::{AnimatedIcon, IconName};
use super::look::Look;
use crate::lang::{self, Msg, t, tf};

/// The margin text keeps from the window's edges in the list.
const MARGIN: f32 = 40.;

fn loader_name(kind: LoaderKind) -> &'static str {
    match kind {
        LoaderKind::Vanilla => "Vanilla",
        LoaderKind::Fabric => "Fabric",
        LoaderKind::Quilt => "Quilt",
        LoaderKind::Forge => "Forge",
        LoaderKind::NeoForge => "NeoForge",
    }
}

fn status_label(status: InstanceStatus) -> &'static str {
    match status {
        InstanceStatus::Running => t(Msg::Online),
        InstanceStatus::Starting => t(Msg::Starting),
        InstanceStatus::Installing => t(Msg::Installing),
        InstanceStatus::Stopping => t(Msg::Stopping),
        InstanceStatus::Stopped => t(Msg::Offline),
        InstanceStatus::Crashed => t(Msg::Down),
    }
}

fn status_color(status: InstanceStatus, cx: &App) -> Hsla {
    let c = &cx.theme().colors;
    match status {
        InstanceStatus::Running => c.success,
        InstanceStatus::Crashed => c.danger,
        InstanceStatus::Stopped => c.muted_foreground,
        _ => c.warning,
    }
}

/// How busy a server is, or what it is doing instead: `17/40`, `Offline`.
fn state(instance: &InstanceInfo) -> String {
    match instance.status {
        InstanceStatus::Running => format!("{}/{}", instance.players_online, instance.players_max),
        status => status_label(status).to_owned(),
    }
}

/// What the game is, in words: `Minecraft 1.21.1 with Fabric`.
fn game_line(instance: &InstanceInfo) -> String {
    match instance.loader.kind {
        LoaderKind::Vanilla => format!("Minecraft {}", instance.minecraft_version),
        kind => tf(
            Msg::GameWithLoader,
            &[&instance.minecraft_version, &loader_name(kind)],
        ),
    }
}

/// Whether the server is up, and how busy.
fn presence(instance: &InstanceInfo) -> String {
    match instance.status {
        InstanceStatus::Running => tf(
            Msg::OnlinePlaying,
            &[&instance.players_online, &instance.players_max],
        ),
        status => status_label(status).to_owned(),
    }
}

/// A column of a bar: `width` wide, as tall as the bar.
fn cell(width: f32, child: AnyElement) -> Div {
    div().flex_none().w(px(width)).h_full().child(child)
}

/// The column that takes the room the others leave.
fn rest(child: AnyElement) -> Div {
    div().flex_1().min_w_0().h_full().child(child)
}

/// A small heading with an icon that plays as the section appears.
pub(super) fn heading(
    id: &'static str,
    icon: IconName,
    title: &'static str,
    cx: &App,
) -> AnyElement {
    let text = cx.theme().colors.foreground;
    div()
        .h_flex()
        .items_center()
        .gap_2()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(AnimatedIcon::new(id, icon, text).size(px(16.)).play(1))
        .child(title)
        .into_any_element()
}

/// The quiet line that says what a tile holds.
pub(super) fn label(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_xs()
        .text_color(cx.theme().colors.muted_foreground)
        .child(text.into())
}

impl Launcher {
    /// How many mods the chosen pack has, once that is known.
    fn mod_count(&self) -> Option<String> {
        let manifest = self.manifest.as_ref()?;
        let mods = manifest
            .files
            .iter()
            .filter(|file| file.kind == FileKind::Mod)
            .count();
        (mods > 0).then(|| lang::mods(mods))
    }

    pub(super) fn home_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match Look::current(cx) {
            Look::Board => self.board_home(window, cx),
            Look::Hotbar => self.hotbar_home(window, cx),
            Look::Shelf => self.shelf_home(window, cx),
            Look::List => self.list_home(window, cx),
        }
    }
}
