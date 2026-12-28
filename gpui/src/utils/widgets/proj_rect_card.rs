use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, SharedString, Window, div, px,
};

use crate::ui::data::Project;
use crate::utils::core::theme::AppTheme;
use crate::utils::widgets::chips::{artifact_tag, eco_badge, strategy_badge};

/// One full-width project row: select box, ecosystem badge, artifact tags,
/// strategy chip, size, and the per-row Sweep action.
pub fn project_row(
    project: &Project,
    theme: &AppTheme,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_sweep: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let is_cleaned = project.cleaned;
    let is_selected = project.selected && !is_cleaned;

    let rest_bg = theme.bg_surface;
    let rest_border = if is_selected {
        theme.primary_border
    } else {
        theme.border_subtle
    };
    let hover_bg = theme.bg_surface_hover;
    let hover_border = if is_selected {
        theme.primary_border
    } else {
        theme.border_default
    };
    let action_hover_bg = theme.bg_surface_hover;
    let action_hover_border = theme.border_strong;

    let row_id = SharedString::from(format!("row-{}", project.id));
    let check_id = SharedString::from(format!("check-{}", project.id));
    let sweep_id = SharedString::from(format!("sweep-{}", project.id));
    let size_label = project.size_label();
    let path = project.path.clone();
    let root = project.root.short();

    let artifact_tags: Vec<_> = project
        .artifacts
        .iter()
        .map(|artifact| artifact_tag(&artifact.name, &artifact.size_label, theme))
        .collect();

    let cleaned_tag = div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .text_size(px(11.0))
        .text_color(theme.success)
        .child(Icon::new(IconName::Check).with_size(px(11.0)))
        .child("Artifacts cleaned");

    let artifacts_line: AnyElement = if is_cleaned {
        cleaned_tag.into_any_element()
    } else {
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .flex_wrap()
            .children(artifact_tags)
            .into_any_element()
    };

    let strategy = strategy_badge(project.strategy, &project.strategy_label, theme);
    let badge = eco_badge(project.eco);
    let sweep_label = if is_cleaned { "Swept" } else { "Sweep" };

    div()
        .id(row_id)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .w_full()
        .px(px(16.0))
        .py(px(13.0))
        .bg(rest_bg)
        .border_1()
        .border_color(rest_border)
        .rounded(px(12.0))
        .when(is_cleaned, |this| this.opacity(0.52))
        .hover(move |style| style.bg(hover_bg).border_color(hover_border))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .id(check_id)
                        .flex_shrink_0()
                        .size(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(if is_selected {
                            theme.primary
                        } else if is_cleaned {
                            theme.border_subtle
                        } else {
                            theme.border_strong
                        })
                        .bg(if is_selected {
                            theme.primary
                        } else {
                            theme.bg_input
                        })
                        .when(is_selected, |this| {
                            this.child(
                                Icon::new(IconName::Check)
                                    .with_size(px(11.0))
                                    .text_color(theme.primary_contrast),
                            )
                        })
                        .when(!is_cleaned, |this| {
                            this.cursor_pointer().on_click(on_toggle)
                        }),
                )
                .child(badge)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.0))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme.text_primary)
                                        .child(project.name.clone()),
                                )
                                .child(
                                    div()
                                        .font_family("Menlo")
                                        .text_size(px(10.5))
                                        .text_color(theme.text_muted)
                                        .child(root),
                                ),
                        )
                        .child(
                            div()
                                .font_family("Menlo")
                                .text_size(px(11.0))
                                .text_color(theme.text_muted)
                                .truncate()
                                .child(path),
                        )
                        .child(artifacts_line),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .flex_shrink_0()
                .child(strategy)
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .w(px(72.0))
                        .font_family("Menlo")
                        .text_size(px(13.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(if is_cleaned {
                            theme.text_muted
                        } else {
                            theme.text_primary
                        })
                        .child(size_label),
                )
                .child(
                    div()
                        .id(sweep_id)
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(if is_cleaned {
                            theme.border_subtle
                        } else {
                            theme.border_default
                        })
                        .bg(theme.bg_surface)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if is_cleaned {
                            theme.text_muted
                        } else {
                            theme.text_primary
                        })
                        .when(!is_cleaned, |this| {
                            this.cursor_pointer().hover(move |style| {
                                style.bg(action_hover_bg).border_color(action_hover_border)
                            })
                        })
                        .child(sweep_label)
                        .on_click(on_sweep),
                ),
        )
        .into_any_element()
}
