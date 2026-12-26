//! The buttons that minimize, maximize and close the window.

use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Hsla, MouseButton, WindowControlArea, div, px,
};

use super::icon::{AnimatedIcon, IconName};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Control {
    Minimize,
    Maximize,
    Close,
}

impl Control {
    fn area(self) -> WindowControlArea {
        match self {
            Control::Minimize => WindowControlArea::Min,
            Control::Maximize => WindowControlArea::Max,
            Control::Close => WindowControlArea::Close,
        }
    }
}

/// One of the buttons, with its icon in `ink` and `over` under the pointer.
pub(super) fn button(control: Control, ink: Hsla, over: Hsla, cx: &App) -> AnyElement {
    let over = match control {
        Control::Close => cx.theme().colors.danger,
        _ => over,
    };
    let (id, icon) = match control {
        Control::Minimize => ("window-minimize", IconName::Minimize),
        Control::Maximize => ("window-maximize", IconName::Maximize),
        Control::Close => ("window-close", IconName::Close),
    };
    div()
        .id(id)
        .h_flex()
        .flex_none()
        .size(px(34.))
        .items_center()
        .justify_center()
        .rounded_full()
        .hover(move |style| style.bg(over))
        // Windows acts on these areas itself; elsewhere the click is ours.
        .window_control_area(control.area())
        .when(cfg!(target_os = "linux"), |el| {
            el.on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_click(move |_: &ClickEvent, window, cx| match control {
                Control::Minimize => window.minimize_window(),
                Control::Maximize => window.zoom_window(),
                Control::Close => {
                    window.remove_window();
                    cx.stop_propagation();
                }
            })
        })
        .child(AnimatedIcon::new((ElementId::from(id), "icon"), icon, ink).size(px(16.)))
        .into_any_element()
}
