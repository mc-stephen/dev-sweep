use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, IntoElement, Window, div, px};

use crate::utils::core::theme::AppTheme;

/// A square, bordered icon button used by the titlebar and small toolbars.
pub fn icon_button(
    id: &'static str,
    icon: IconName,
    theme: &AppTheme,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let rest_bg = if active {
        theme.primary_soft
    } else {
        theme.bg_surface
    };
    let rest_fg = if active {
        theme.primary
    } else {
        theme.text_secondary
    };
    let rest_border = if active {
        theme.primary_border
    } else {
        theme.border_subtle
    };
    let hover_bg = theme.bg_surface_hover;
    let hover_fg = theme.text_primary;
    let hover_border = theme.border_default;

    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(30.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(rest_border)
        .bg(rest_bg)
        .text_color(rest_fg)
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(hover_bg)
                .text_color(hover_fg)
                .border_color(hover_border)
        })
        .child(Icon::new(icon).with_size(px(15.0)))
        .on_click(on_click)
        .into_any_element()
}
