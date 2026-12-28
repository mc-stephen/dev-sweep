use crate::prefs::ACCENTS;
use crate::ui::dashboard::App;
use crate::utils::core::theme::AppTheme;
use gpui_kit::assets::IconName;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App as GpuiApp, ClickEvent, Div, FontWeight, Hsla, IntoElement, SharedString,
    Window, div, px, rgb,
};

/// Settings and community screen.
pub fn render(app: &mut App, cx: &mut Context<App>) -> AnyElement {
    let theme = cx.global::<AppTheme>().clone();

    let appearance = card(&theme)
        .child(card_header(
            "Appearance & Brand Accent",
            "Customize theme mode and swap the primary brand accent color live.",
            &theme,
        ))
        .child(setting_row(
            "Interface Theme",
            "Saved to your local settings and restored on the next launch.",
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .p(px(2.0))
                .rounded(px(999.0))
                .bg(theme.bg_input)
                .border_1()
                .border_color(theme.border_subtle)
                .child(theme_option(
                    "theme-dark",
                    "Dark",
                    IconName::Moon,
                    app.dark,
                    &theme,
                    cx.listener(|app, _: &ClickEvent, _, cx| app.set_theme(true, cx)),
                ))
                .child(theme_option(
                    "theme-light",
                    "Light",
                    IconName::Sun,
                    !app.dark,
                    &theme,
                    cx.listener(|app, _: &ClickEvent, _, cx| app.set_theme(false, cx)),
                ))
                .into_any_element(),
            &theme,
        ))
        .child(setting_row(
            "Brand Primary Color",
            "Updates buttons, active badges, progress bars, and highlights across the app.",
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .children(ACCENTS.into_iter().map(|hex| {
                    let base: Hsla = rgb(hex).into();
                    let ring = if app.accent == hex {
                        theme.text_primary
                    } else {
                        base.opacity(0.0)
                    };
                    let id = SharedString::from(format!("accent-{hex:06X}"));
                    div()
                        .id(id)
                        .size(px(24.0))
                        .rounded(px(999.0))
                        .bg(base)
                        .border_2()
                        .border_color(ring)
                        .cursor_pointer()
                        .on_click(
                            cx.listener(move |app, _: &ClickEvent, _, cx| app.set_accent(hex, cx)),
                        )
                }))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(6.0))
                        .bg(theme.bg_input)
                        .border_1()
                        .border_color(theme.border_subtle)
                        .font_family("Menlo")
                        .text_size(px(10.5))
                        .text_color(theme.text_secondary)
                        .child(format!("#{:06X}", app.accent)),
                )
                .into_any_element(),
            &theme,
        ));

    let scanning = card(&theme)
        .child(card_header(
            "Scanning & Workspace",
            "Pick the folder to scan with Change on the Scan screen. Remember it between launches, or start fresh each time.",
            &theme,
        ))
        .child(engine_row(
            "Remember last scan folder",
            "Restore the folder you picked last time. When off, sweep_box starts at ~/Developer, or your home folder if that does not exist.",
            Switch::new("remember-scan-folder")
                .checked(app.remember_scan_folder)
                .color(theme.primary)
                .on_change(cx.listener(|app, checked: &bool, _, cx| {
                    app.set_remember_scan_folder(*checked, cx);
                })),
            &theme,
        ))
        .child(setting_row(
            "Current scan folder",
            if app.remember_scan_folder {
                "Saved now and restored the next time sweep_box opens."
            } else {
                "This session only — remembering is turned off."
            },
            div()
                .max_w(px(340.0))
                .min_w_0()
                .truncate()
                .px(px(9.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .bg(theme.bg_input)
                .border_1()
                .border_color(theme.border_subtle)
                .font_family("Menlo")
                .text_size(px(10.5))
                .text_color(theme.text_secondary)
                .child(app.scan_folder_label())
                .into_any_element(),
            &theme,
        ));

    let engine = card(&theme)
        .child(card_header(
            "Sweep Engine Behavior",
            "Control how sweep_box handles framework CLIs and missing SDK fallbacks.",
            &theme,
        ))
        .child(engine_row(
            "Prefer native framework CLI commands",
            "Runs cargo clean or flutter clean when the binary is detected in PATH.",
            Switch::new("prefer-cli")
                .checked(app.prefer_cli)
                .color(theme.primary)
                .on_change(cx.listener(|app, checked: &bool, _, cx| {
                    app.set_prefer_cli(*checked, cx);
                })),
            &theme,
        ))
        .child(engine_row(
            "Auto-fallback to direct artifact removal",
            "If Flutter SDK is not installed or the project is pure Dart, remove build/ & .dart_tool/ directly.",
            Switch::new("fallback-direct")
                .checked(app.fallback_direct)
                .color(theme.primary)
                .on_change(cx.listener(|app, checked: &bool, _, cx| {
                    app.set_fallback_direct(*checked, cx);
                })),
            &theme,
        ))
        .child(engine_row(
            "Move to OS Trash instead of permanent delete",
            "Uses the trash crate for recoverable cleanup (slightly slower on huge node_modules).",
            Switch::new("use-trash")
                .checked(app.use_trash)
                .color(theme.primary)
                .on_change(cx.listener(|app, checked: &bool, _, cx| {
                    app.set_use_trash(*checked, cx);
                })),
            &theme,
        ));

    let community = card(&theme)
        .child(card_header(
            "Open Source & Community",
            "Built with Rust & GPUI. Contributions, bug reports, and ideas are welcome.",
            &theme,
        ))
        .child(
            div()
                .pt(px(12.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(community_link(
                    "GitHub Repository",
                    IconName::Github,
                    "https://github.com",
                    &theme,
                    cx,
                ))
                .child(community_link(
                    "Report an Issue",
                    IconName::CircleAlert,
                    "https://github.com/issues",
                    &theme,
                    cx,
                ))
                .child(community_link(
                    "Community & Ideas",
                    IconName::MessageCircle,
                    "https://github.com/discussions",
                    &theme,
                    cx,
                )),
        );

    div()
        .id("settings-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .w_full()
                .max_w(px(820.0))
                .mx_auto()
                .px(px(24.0))
                .py(px(20.0))
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(appearance)
                .child(scanning)
                .child(engine)
                .child(community),
        )
        .into_any_element()
}

fn card(theme: &AppTheme) -> Div {
    div()
        .flex()
        .flex_col()
        .p(px(18.0))
        .rounded(px(14.0))
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border_subtle)
}

fn card_header(title: &'static str, description: &'static str, theme: &AppTheme) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .pb(px(12.0))
        .child(
            div()
                .text_size(px(14.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(title),
        )
        .child(
            div()
                .text_size(px(11.5))
                .line_height(gpui_kit::relative(1.45))
                .text_color(theme.text_muted)
                .child(description),
        )
        .into_any_element()
}

fn setting_row(
    title: &'static str,
    subtitle: &'static str,
    control: AnyElement,
    theme: &AppTheme,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(24.0))
        .py(px(13.0))
        .border_t_1()
        .border_color(theme.border_subtle)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .flex_1()
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .line_height(gpui_kit::relative(1.45))
                        .text_color(theme.text_muted)
                        .child(subtitle),
                ),
        )
        .child(div().flex_shrink_0().child(control))
        .into_any_element()
}

fn engine_row(
    title: &'static str,
    subtitle: &'static str,
    switch: Switch,
    theme: &AppTheme,
) -> AnyElement {
    setting_row(title, subtitle, switch.into_any_element(), theme)
}

fn theme_option(
    id: &'static str,
    label: &'static str,
    icon: IconName,
    active: bool,
    theme: &AppTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut GpuiApp) + 'static,
) -> AnyElement {
    let background = if active {
        theme.primary
    } else {
        theme.bg_input
    };
    let foreground = if active {
        theme.primary_contrast
    } else {
        theme.text_secondary
    };
    let hover_bg = if active {
        theme.primary_hover
    } else {
        theme.bg_surface_hover
    };

    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(5.0))
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(999.0))
        .bg(background)
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(foreground)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .child(Icon::new(icon).with_size(px(12.0)))
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

fn community_link(
    label: &'static str,
    icon: IconName,
    url: &'static str,
    theme: &AppTheme,
    cx: &mut Context<App>,
) -> AnyElement {
    let hover_bg = theme.bg_surface_hover;
    let hover_border = theme.border_default;
    let foreground = theme.text_secondary;

    div()
        .id(SharedString::from(format!("link-{label}")))
        .flex()
        .items_center()
        .justify_between()
        .px(px(12.0))
        .py(px(10.0))
        .rounded(px(8.0))
        .bg(theme.bg_input)
        .border_1()
        .border_color(theme.border_subtle)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg).border_color(hover_border))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(foreground)
                .child(Icon::new(icon).with_size(px(14.0)))
                .child(label),
        )
        .child(
            Icon::new(IconName::ArrowUpRight)
                .with_size(px(13.0))
                .text_color(theme.text_muted),
        )
        .on_click(cx.listener(move |_app, _: &ClickEvent, _, cx| {
            cx.open_url(url);
        }))
        .into_any_element()
}
