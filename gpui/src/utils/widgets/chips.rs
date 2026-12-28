use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, FontWeight, Hsla, IntoElement, Window, div, px, rgb};

use crate::ui::data::{Eco, StrategyKind};
use crate::utils::core::theme::AppTheme;

pub fn eco_color(eco: Eco) -> Hsla {
    rgb(eco.hex()).into()
}

/// Square ecosystem mark shown at the left of a project row.
pub fn eco_badge(eco: Eco) -> AnyElement {
    let color = eco_color(eco);
    div()
        .flex_shrink_0()
        .size(px(36.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .bg(color.opacity(0.14))
        .border_1()
        .border_color(color.opacity(0.28))
        .font_family("Menlo")
        .text_size(px(11.5))
        .font_weight(FontWeight::BOLD)
        .text_color(color)
        .child(eco.badge())
        .into_any_element()
}

/// Small monospace tag for one detected artifact directory.
pub fn artifact_tag(name: &str, size: &str, theme: &AppTheme) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .px(px(7.0))
        .py(px(2.0))
        .rounded(px(5.0))
        .bg(theme.bg_surface_hover)
        .border_1()
        .border_color(theme.border_subtle)
        .font_family("Menlo")
        .text_size(px(10.5))
        .text_color(theme.text_secondary)
        .child(div().text_color(theme.text_muted).child(name.to_string()))
        .child(size.to_string())
        .into_any_element()
}

/// Strategy chip: CLI, direct removal, or fallback warning.
pub fn strategy_badge(kind: StrategyKind, label: &str, theme: &AppTheme) -> AnyElement {
    let (color, background, border) = match kind {
        StrategyKind::Cli => (
            theme.success,
            theme.success_soft,
            theme.success.opacity(0.30),
        ),
        StrategyKind::Manual => (theme.info, theme.info_soft, theme.info.opacity(0.30)),
        StrategyKind::Warn => (theme.warning, theme.warning_soft, theme.warning_border),
    };

    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(4.0))
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .bg(background)
        .border_1()
        .border_color(border)
        .font_family("Menlo")
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .when(kind == StrategyKind::Warn, |this| {
            this.child(Icon::new(IconName::TriangleAlert).with_size(px(10.0)))
        })
        .child(label.to_string())
        .into_any_element()
}

/// One ecosystem filter pill, with an optional count badge.
pub fn filter_pill(
    id: &'static str,
    label: &'static str,
    count: usize,
    active: bool,
    theme: &AppTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let background = if active {
        theme.primary
    } else {
        theme.bg_surface
    };
    let foreground = if active {
        theme.primary_contrast
    } else {
        theme.text_secondary
    };
    let border = if active {
        theme.primary
    } else {
        theme.border_subtle
    };
    let count_bg = if active {
        theme.primary_contrast.opacity(0.18)
    } else {
        theme.bg_surface_hover
    };
    let count_fg = if active {
        theme.primary_contrast
    } else {
        theme.text_muted
    };
    let hover_bg = if active {
        theme.primary_hover
    } else {
        theme.bg_surface_hover
    };
    let hover_fg = if active {
        theme.primary_contrast
    } else {
        theme.text_primary
    };
    let hover_border = if active {
        theme.primary_hover
    } else {
        theme.border_default
    };

    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(999.0))
        .bg(background)
        .border_1()
        .border_color(border)
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(foreground)
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(hover_bg)
                .text_color(hover_fg)
                .border_color(hover_border)
        })
        .child(label)
        .child(
            div()
                .px(px(5.0))
                .py(px(0.0))
                .rounded(px(4.0))
                .bg(count_bg)
                .text_size(px(10.0))
                .font_family("Menlo")
                .text_color(count_fg)
                .child(count.to_string()),
        )
        .on_click(on_click)
        .into_any_element()
}
