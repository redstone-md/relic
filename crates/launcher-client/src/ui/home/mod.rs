//! The main screen: the chosen server, the others, the news, the player and
//! PLAY. `parts` and `play` draw them; every look puts them together its own
//! way, one file per look.

mod island;
mod library;
mod panorama;
mod parts;
mod play;
mod shelf;

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, FontWeight, Hsla, ScrollHandle, SharedString, Window, div, px,
};
use relic_proto::{FileKind, InstanceInfo, InstanceStatus, LoaderKind};

use super::app::Launcher;
use super::icon::{AnimatedIcon, IconName};
use super::look::Look;
use crate::lang::{self, Msg, t, tf};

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
        .text_base()
        .font_weight(FontWeight::BOLD)
        .child(AnimatedIcon::new(id, icon, text).size(px(16.)).play(1))
        .child(title)
        .into_any_element()
}

/// A quiet line that says what something is.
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

    /// The scroll of a row of servers, moved so that the chosen one is in
    /// view whenever another one has been chosen.
    fn follow_chosen(&mut self) -> ScrollHandle {
        let chosen = self.selected().map(|instance| instance.id.clone());
        if chosen != self.followed {
            let at = |id: &String| self.instances().iter().position(|i| i.id == *id);
            if let Some(ix) = chosen.as_ref().and_then(at) {
                self.servers.scroll_to_item(ix);
            }
            self.followed = chosen;
        }
        self.servers.clone()
    }

    pub(super) fn home_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match Look::current(cx) {
            Look::Panorama => self.panorama_home(window, cx),
            Look::Shelf => self.shelf_home(window, cx),
            Look::Island => self.island_home(window, cx),
            Look::Library => self.library_home(window, cx),
        }
    }
}
