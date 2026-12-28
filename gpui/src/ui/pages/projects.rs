use gpui_kit::assets::IconName;
use gpui_kit::component::Disableable;
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, IntoElement, div, px};

use crate::ui::dashboard::App;
use crate::ui::data::EcoFilter;
use crate::utils::core::theme::AppTheme;
use crate::utils::widgets::chips::filter_pill;
use crate::utils::widgets::proj_rect_card::project_row;
use crate::utils::widgets::text_btn::{primary_button, secondary_button};

/// Projects dashboard: summary stats, filters, and the sweepable project list.
pub fn render(app: &mut App, cx: &mut Context<App>) -> AnyElement {
    let theme = cx.global::<AppTheme>().clone();

    let total = app.total_reclaimable();
    let selected = app.selected_size();
    let selected_count = app.selected_count();
    let detected = app
        .projects
        .iter()
        .filter(|project| !project.cleaned)
        .count();
    let visible = app.visible_indices(cx);
    let all_selected = app.all_visible_selected(cx);

    let header = div()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(16.0))
        .pb(px(16.0))
        .border_b_1()
        .border_color(theme.border_subtle)
        .child(
            div()
                .flex()
                .items_end()
                .child(stat_block(
                    "Reclaimable Total",
                    format!("{total:.2} GB"),
                    false,
                    &theme,
                ))
                .child(divider(&theme))
                .child(stat_block(
                    "Selected to Sweep",
                    format!("{selected:.2} GB"),
                    true,
                    &theme,
                ))
                .child(divider(&theme))
                .child(stat_block(
                    "Detected Projects",
                    detected.to_string(),
                    false,
                    &theme,
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    secondary_button("rescan", "Rescan")
                        .icon(Icon::new(IconName::RotateCcw).with_size(px(13.0)))
                        .on_click(cx.listener(|app, _: &ClickEvent, _, cx| app.go_to_scan(cx))),
                )
                .child(
                    primary_button(
                        "clean-selected",
                        format!("Clean Selected ({selected:.2} GB)"),
                    )
                    .icon(Icon::new(IconName::Trash).with_size(px(13.0)))
                    .disabled(selected_count == 0)
                    .on_click(cx.listener(|app, _: &ClickEvent, _, cx| app.open_clean_modal(cx))),
                ),
        );

    let folder_pill = div()
        .id("folder-filter")
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(999.0))
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border_subtle)
        .cursor_pointer()
        .hover({
            let hover_bg = theme.bg_surface_hover;
            let hover_border = theme.border_default;
            move |style| style.bg(hover_bg).border_color(hover_border)
        })
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme.text_muted)
                .child("Folder:"),
        )
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_secondary)
                .child(app.folder_filter.label()),
        )
        .child(
            Icon::new(IconName::ChevronDown)
                .with_size(px(12.0))
                .text_color(theme.text_muted),
        )
        .on_click(cx.listener(|app, _: &ClickEvent, _, cx| {
            let next = app.folder_filter.next();
            app.folder_filter = next;
            cx.notify();
        }));

    let filter_row = div()
        .mt(px(16.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .w_full()
        .child(
            div().flex_1().min_w(px(240.0)).child(
                Input::new(&app.search_input)
                    .prefix(
                        Icon::new(IconName::Search)
                            .with_size(px(14.0))
                            .text_color(theme.text_muted),
                    )
                    .cleanable(true)
                    .border_1()
                    .border_color(theme.border_default)
                    .h(px(34.0)),
            ),
        )
        .child(folder_pill);

    let eco_pills = div()
        .mt(px(12.0))
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(6.0))
        .children(EcoFilter::ALL.into_iter().map(|eco| {
            let id = match eco {
                EcoFilter::All => "eco-all",
                EcoFilter::Rust => "eco-rust",
                EcoFilter::Node => "eco-node",
                EcoFilter::Flutter => "eco-flutter",
                EcoFilter::Laravel => "eco-laravel",
                EcoFilter::Cpp => "eco-cpp",
            };
            filter_pill(
                id,
                eco.label(),
                eco.count(&app.projects),
                app.eco_filter == eco,
                &theme,
                cx.listener(move |app, _: &ClickEvent, _, cx| {
                    app.eco_filter = eco;
                    cx.notify();
                }),
            )
        }));

    let meta_bar = div()
        .mt(px(16.0))
        .pb(px(10.0))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .id("select-all-visible")
                .flex()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .on_click(cx.listener(|app, _: &ClickEvent, _, cx| {
                    let next = !app.all_visible_selected(cx);
                    app.set_all_visible_selected(next, cx);
                }))
                .child(
                    div()
                        .flex_shrink_0()
                        .size(px(15.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(if all_selected {
                            theme.primary
                        } else {
                            theme.border_strong
                        })
                        .bg(if all_selected {
                            theme.primary
                        } else {
                            theme.bg_input
                        })
                        .when(all_selected, |this| {
                            this.child(
                                Icon::new(IconName::Check)
                                    .with_size(px(10.0))
                                    .text_color(theme.primary_contrast),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(theme.text_primary)
                        .child("Select all visible projects"),
                ),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme.text_muted)
                .child(format!(
                    "Showing {} of {} projects",
                    visible.len(),
                    app.projects.len()
                )),
        );

    let rows: Vec<AnyElement> = visible
        .iter()
        .map(|&index| {
            let project = &app.projects[index];
            let on_toggle = cx.listener(move |app, _: &ClickEvent, _, cx| {
                let selected = !app.projects[index].selected;
                app.set_project_selected(index, selected, cx);
            });
            let on_sweep = cx.listener(move |app, _: &ClickEvent, _, cx| {
                app.open_single_clean(index, cx);
            });
            project_row(project, &theme, on_toggle, on_sweep)
        })
        .collect();

    let list = if rows.is_empty() {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .py(px(52.0))
            .child(
                Icon::new(IconName::Search)
                    .with_size(px(22.0))
                    .text_color(theme.text_muted),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme.text_secondary)
                    .child("No projects match your current folder or ecosystem filter."),
            )
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(7.0))
            .children(rows)
            .into_any_element()
    };

    div()
        .id("projects-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .w_full()
                .max_w(px(1000.0))
                .mx_auto()
                .px(px(24.0))
                .py(px(20.0))
                .child(header)
                .child(filter_row)
                .child(eco_pills)
                .child(meta_bar)
                .child(list),
        )
        .into_any_element()
}

fn stat_block(label: &'static str, value: String, highlight: bool, theme: &AppTheme) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(label),
        )
        .child(
            div()
                .font_family("Menlo")
                .text_size(px(20.0))
                .font_weight(FontWeight::BOLD)
                .text_color(if highlight {
                    theme.primary
                } else {
                    theme.text_primary
                })
                .child(value),
        )
        .into_any_element()
}

fn divider(theme: &AppTheme) -> AnyElement {
    div()
        .w(px(1.0))
        .h(px(28.0))
        .mx(px(18.0))
        .bg(theme.border_subtle)
        .into_any_element()
}
