use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, FontWeight, MouseButton, Window, div, px};

use crate::ui::dashboard::App;
use crate::ui::data::Page;
use crate::utils::core::theme::AppTheme;
use crate::utils::widgets::icon_btn::icon_button;

/// The 48px custom titlebar. There are deliberately no tabs here: Scan is the
/// home screen, and the gear opens Settings and returns to the previous page.
pub fn title_bar(app: &App, cx: &mut Context<App>) -> AnyElement {
    let theme = cx.global::<AppTheme>().clone();

    let drag =
        move |event: &gpui_kit::MouseDownEvent, window: &mut Window, _: &mut gpui_kit::App| {
            if event.click_count == 2 {
                window.titlebar_double_click();
            } else {
                window.start_window_move();
            }
        };

    let theme_icon = if app.dark {
        IconName::Sun
    } else {
        IconName::Moon
    };

    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(48.0))
        .flex_shrink_0()
        .w_full()
        .bg(theme.bg_titlebar)
        .border_b_1()
        .border_color(theme.border_subtle)
        .pl(px(80.0))
        .pr(px(16.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(9.0))
                .h_full()
                .on_mouse_down(MouseButton::Left, drag)
                .child(
                    div()
                        .size(px(22.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.0))
                        .bg(theme.primary)
                        .child(
                            Icon::new(IconName::Broom)
                                .with_size(px(13.0))
                                .text_color(theme.primary_contrast),
                        ),
                )
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child("sweep_box"),
                )
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(5.0))
                        .bg(theme.bg_surface)
                        .border_1()
                        .border_color(theme.border_subtle)
                        .font_family("Menlo")
                        .text_size(px(10.0))
                        .text_color(theme.text_muted)
                        .child("v0.1.0"),
                ),
        )
        .child(
            div()
                .flex_1()
                .h_full()
                .on_mouse_down(MouseButton::Left, drag),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icon_button(
                    "theme-toggle",
                    theme_icon,
                    &theme,
                    false,
                    cx.listener(|app, _: &ClickEvent, _, cx| app.toggle_theme(cx)),
                ))
                .child(icon_button(
                    "settings-toggle",
                    IconName::Settings,
                    &theme,
                    app.page == Page::Settings,
                    cx.listener(|app, _: &ClickEvent, _, cx| app.toggle_settings(cx)),
                )),
        )
        .into_any_element()
}
