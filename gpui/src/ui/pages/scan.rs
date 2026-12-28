use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, ClickEvent, FontWeight, Hsla, IntoElement, SharedString,
    div, px, relative, rgb,
};

use crate::ui::dashboard::App;
use crate::utils::core::design_token::DesignToken;
use crate::utils::core::theme::AppTheme;

/// Artifact families shown as non-interactive chips under the folder pill.
const ARTIFACTS: [&str; 6] = [
    "node_modules",
    "target",
    "build",
    ".dart_tool",
    "vendor",
    "dist",
];

/// Scan is the home screen: a split editorial hero on the left and the
/// circular pulse orb on the right. The orb's determinate ring doubles as the
/// progress indicator, so no horizontal progress bar is needed.
pub fn render(app: &mut App, cx: &mut Context<App>) -> AnyElement {
    let theme = cx.global::<AppTheme>().clone();
    let tokens = *cx.global::<DesignToken>();
    let hover_bg = theme.bg_surface_hover;
    let primary = theme.primary;

    let change = div()
        .id("scan-folder-change")
        .px(px(8.0))
        .py(px(2.0))
        .rounded(px(5.0))
        .bg(if app.scan_running {
            theme.bg_surface_hover
        } else {
            theme.primary_soft
        })
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if app.scan_running {
            theme.text_muted
        } else {
            theme.primary
        })
        .child("Change")
        .when(!app.scan_running, |this| {
            this.cursor_pointer()
                .hover(move |style| style.bg(hover_bg).text_color(primary))
                .on_click(cx.listener(|app, _: &ClickEvent, _, cx| app.choose_scan_folder(cx)))
        });

    let folder_pill = div()
        .mt(px(22.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .max_w_full()
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(999.0))
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border_default)
        .child(
            Icon::new(IconName::Folder)
                .with_size(px(13.0))
                .text_color(theme.primary),
        )
        .child(
            div()
                .min_w_0()
                .flex_shrink(1.0)
                .font_family("Menlo")
                .text_size(px(11.5))
                .text_color(theme.text_secondary)
                .truncate()
                .child(app.scan_folder_label()),
        )
        .child(change);

    let artifacts = div()
        .mt(px(20.0))
        .flex()
        .flex_col()
        .gap(px(7.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .font_family("Menlo")
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_muted)
                .child(Icon::new(IconName::ScanSearch).with_size(px(12.0)))
                .child("SCANS FOR"),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(ARTIFACTS.map(|name| artifact_chip(name, &theme))),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme.text_muted)
                .child("Every project type is included automatically."),
        );

    let left = div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(0.0))
        .flex_1()
        .min_w_0()
        .max_w(px(470.0))
        .child(
            div()
                .font_family("Menlo")
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.primary)
                .child("OPEN-SOURCE ARTIFACT CLEANER"),
        )
        .child(
            div()
                .mt(px(12.0))
                .text_size(tokens.font_display)
                .font_weight(FontWeight::EXTRA_BOLD)
                .line_height(relative(1.12))
                .text_color(theme.text_primary)
                .child("Reclaim gigabytes of build artifacts."),
        )
        .child(
            div()
                .mt(px(16.0))
                .max_w(px(430.0))
                .text_size(px(13.5))
                .line_height(relative(1.55))
                .text_color(theme.text_secondary)
                .child(
                    "Scans local repositories for heavy dependency trees and build outputs, \
                     using native CLI cleaners or direct removal when SDKs are absent.",
                ),
        )
        .child(folder_pill)
        .child(artifacts);

    let hero = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(44.0))
        .w_full()
        .max_w(px(840.0))
        .child(left)
        .child(orb(app, &theme, cx));

    div()
        .flex_1()
        .min_h_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(32.0))
        .py(px(24.0))
        .child(hero)
        .into_any_element()
}

fn artifact_chip(label: &'static str, theme: &AppTheme) -> AnyElement {
    div()
        .px(px(7.0))
        .py(px(3.0))
        .rounded(px(5.0))
        .bg(theme.bg_input)
        .border_1()
        .border_color(theme.border_subtle)
        .font_family("Menlo")
        .text_size(px(10.0))
        .text_color(theme.text_secondary)
        .child(label)
        .into_any_element()
}

fn orb(app: &mut App, theme: &AppTheme, cx: &mut Context<App>) -> AnyElement {
    let scanning = app.scan_running;
    let border_primary = theme.primary_border;
    let pulse_color = theme.primary.opacity(0.22);
    let scan_bg = theme.primary;
    let scan_hover = theme.primary_hover;
    let scan_fg = theme.primary_contrast;
    let violet: Hsla = rgb(0xA78BFA).into();

    // Little non-interactive artboards around the orb. Base positions are
    // absolute inside the 280px canvas; each one bobs on its own sine phase.
    let decorations: [(IconName, f32, f32, Hsla, f32, f32, u64); 6] = [
        (
            IconName::FolderCode,
            48.0,
            30.0,
            theme.primary,
            0.0,
            4.0,
            3400,
        ),
        (IconName::FileCode, 204.0, 22.0, theme.info, 1.3, 3.2, 4100),
        (
            IconName::Braces,
            246.0,
            100.0,
            theme.success,
            2.6,
            4.6,
            3700,
        ),
        (
            IconName::Package,
            206.0,
            206.0,
            theme.warning,
            3.9,
            3.4,
            4400,
        ),
        (IconName::FileArchive, 54.0, 232.0, violet, 5.2, 4.2, 3900),
        (
            IconName::FileTerminal,
            2.0,
            134.0,
            theme.text_muted,
            0.7,
            3.0,
            4600,
        ),
    ];

    let orbit = decorations.into_iter().enumerate().map(
        |(index, (icon, left, top, color, phase, bob, period))| {
            let initial_y = phase.sin() * bob;
            div()
                .absolute()
                .left(px(left))
                .top(px(top + initial_y))
                .size(px(30.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(9.0))
                .bg(theme.bg_surface)
                .border_1()
                .border_color(theme.border_subtle)
                .shadow_sm()
                .opacity(if scanning { 0.55 } else { 0.95 })
                .child(Icon::new(icon).with_size(px(15.0)).text_color(color))
                .with_animation(
                    SharedString::from(format!("orbit-decor-{index}")),
                    Animation::new(Duration::from_millis(period))
                        .repeat()
                        .with_max_fps(30.0),
                    move |this, delta| {
                        let y = (delta * std::f32::consts::TAU + phase).sin() * bob;
                        this.top(px(top + y))
                    },
                )
        },
    );

    let outer_ring = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .m_auto()
        .size(px(158.0))
        .rounded(px(9999.0))
        .border_1()
        .border_color(pulse_color);

    let dashed_ring = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .m_auto()
        .size(px(196.0))
        .rounded(px(9999.0))
        .border_1()
        .border_dashed()
        .border_color(border_primary);

    let dashed_ring: AnyElement = if scanning {
        dashed_ring
            .with_animation(
                "orb-pulse",
                Animation::new(Duration::from_millis(1300)).repeat(),
                move |this, delta| {
                    let size = 196.0 + 58.0 * delta;
                    this.opacity(0.55 * (1.0 - delta)).w(px(size)).h(px(size))
                },
            )
            .into_any_element()
    } else {
        dashed_ring.into_any_element()
    };

    let progress_ring = if scanning {
        let svg = progress_ring_svg(app.scan_progress);
        Some(
            div()
                .absolute()
                .top(px(66.0))
                .left(px(66.0))
                .size(px(148.0))
                .child(
                    Icon::default()
                        .data(svg.as_bytes())
                        .with_size(px(148.0))
                        .text_color(theme.primary),
                )
                .into_any_element(),
        )
    } else {
        None
    };

    let button = div()
        .id("scan-orb")
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .m_auto()
        .size(px(124.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .rounded(px(9999.0))
        .bg(scan_bg)
        .text_color(scan_fg)
        .shadow_lg()
        .when(!scanning, |this| {
            this.cursor_pointer()
                .hover(move |style| style.bg(scan_hover))
        })
        .child(
            Icon::new(IconName::ScanSearch)
                .with_size(px(26.0))
                .text_color(scan_fg),
        )
        .child(
            div()
                .text_size(px(13.5))
                .font_weight(FontWeight::BOLD)
                .text_color(scan_fg)
                .child(if scanning { "Scanning" } else { "Scan" }),
        )
        .when(scanning, |this| {
            this.child(
                div()
                    .font_family("Menlo")
                    .text_size(px(10.5))
                    .text_color(scan_fg.opacity(0.85))
                    .child(format!("{:.0}%", app.scan_progress * 100.0)),
            )
        })
        .on_click(cx.listener(|app, _: &ClickEvent, _, cx| app.start_scan(cx)));

    let caption = if scanning {
        app.scan_path.clone()
    } else {
        "Non-destructive".to_string()
    };

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .flex_shrink_0()
        .child(
            div()
                .relative()
                .size(px(280.0))
                .child(outer_ring)
                .child(dashed_ring)
                .children(progress_ring)
                .children(orbit)
                .child(button),
        )
        .child(
            div()
                .max_w(px(280.0))
                .font_family("Menlo")
                .text_size(px(10.5))
                .text_color(theme.text_muted)
                .truncate()
                .child(caption),
        )
        .into_any_element()
}

fn progress_ring_svg(progress: f32) -> String {
    const RADIUS: f32 = 46.0;
    let circumference = std::f32::consts::TAU * RADIUS;
    let filled = (progress.clamp(0.0, 1.0) * circumference).max(0.0);
    let arc = if filled > 0.05 {
        format!(
            r#"<circle cx="50" cy="50" r="{RADIUS}" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-dasharray="{filled:.3} {circumference:.3}" transform="rotate(-90 50 50)"/>"#
        )
    } else {
        String::new()
    };

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" fill="none"><circle cx="50" cy="50" r="{RADIUS}" stroke="currentColor" stroke-width="2.5" opacity="0.18"/>{arc}</svg>"#
    )
}
