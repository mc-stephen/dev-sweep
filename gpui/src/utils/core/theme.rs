use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Global, Hsla, px, rgb, rgba};

/// All of the app's design tokens in one place.
///
/// This is deliberately a plain value type: the global copy lives in
/// `cx.global::<AppTheme>()`, and switching themes replaces it with a new
/// value. A subset is mirrored into gpui-component's `Theme` so that stock
/// components (buttons, inputs, checkboxes...) pick up the same palette.
#[derive(Clone)]
#[allow(dead_code)]
pub struct AppTheme {
    pub is_dark: bool,

    // brand primary
    pub primary: Hsla,
    pub primary_hover: Hsla,
    pub primary_soft: Hsla,
    pub primary_border: Hsla,
    pub primary_contrast: Hsla,

    // semantic status
    pub info: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub info_soft: Hsla,
    pub success_soft: Hsla,
    pub warning_soft: Hsla,
    pub warning_border: Hsla,

    // desktop theme
    pub bg_input: Hsla,
    pub bg_window: Hsla,
    pub bg_desktop: Hsla,
    pub bg_surface: Hsla,
    pub bg_titlebar: Hsla,
    pub bg_elevated: Hsla,
    pub bg_surface_hover: Hsla,

    // border theme
    pub border_subtle: Hsla,
    pub border_strong: Hsla,
    pub border_default: Hsla,

    // text theme
    pub text_muted: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,

    // shadow
    pub shadow_card: Hsla,
    pub shadow_hover: Hsla,
    pub shadow_window: Hsla,
}

impl Global for AppTheme {}

impl Default for AppTheme {
    fn default() -> Self {
        Self {
            is_dark: true,

            primary: rgb(0xE85D3F).into(),
            primary_hover: rgb(0xD64D2F).into(),
            primary_soft: rgba(0xE85D3F26).into(), // ~15%
            primary_contrast: rgb(0xFFFFFF).into(),
            primary_border: rgba(0xE85D3F61).into(), // ~38%

            info: rgb(0x38BDF8).into(),
            success: rgb(0x22C55E).into(),
            warning: rgb(0xF59E0B).into(),
            info_soft: rgba(0x38BDF824).into(),      // ~14%
            success_soft: rgba(0x22C55E24).into(),   // ~14%
            warning_soft: rgba(0xF59E0B24).into(),   // ~14%
            warning_border: rgba(0xF59E0B59).into(), // ~35%

            bg_input: rgb(0x0F1116).into(),
            bg_window: rgb(0x0B0D10).into(),
            bg_desktop: rgb(0x111318).into(),
            bg_surface: rgb(0x181B22).into(),
            bg_titlebar: rgb(0x161920).into(),
            bg_elevated: rgb(0x222631).into(),
            bg_surface_hover: rgb(0x1E222B).into(),

            border_subtle: rgba(0xFFFFFF12).into(), // ~7% white
            border_default: rgba(0xFFFFFF1F).into(), // ~12% white
            border_strong: rgba(0xFFFFFF38).into(), // ~22% white

            text_muted: rgb(0x64748B).into(),
            text_primary: rgb(0xF1F5F9).into(),
            text_secondary: rgb(0x94A3B8).into(),

            shadow_card: rgba(0x00000047).into(),   // ~28% black
            shadow_hover: rgba(0x00000066).into(),  // ~40% black
            shadow_window: rgba(0x000000A6).into(), // ~65% black
        }
    }
}

impl AppTheme {
    pub fn dark() -> Self {
        Self::default()
    }

    /// Same brand accent and status colors, light desktop surfaces.
    pub fn light(&self) -> Self {
        Self {
            is_dark: false,

            primary: self.primary,
            primary_hover: self.primary_hover,
            primary_soft: self.primary_soft,
            primary_border: self.primary_border,
            primary_contrast: self.primary_contrast,

            info: self.info,
            success: self.success,
            warning: self.warning,
            info_soft: self.info_soft,
            success_soft: self.success_soft,
            warning_soft: self.warning_soft,
            warning_border: self.warning_border,

            bg_input: rgb(0xF1F5F9).into(),
            bg_window: rgb(0xF8FAFC).into(),
            bg_desktop: rgb(0xE2E8F0).into(),
            bg_surface: rgb(0xFFFFFF).into(),
            bg_titlebar: rgb(0xFFFFFF).into(),
            bg_elevated: rgb(0xFFFFFF).into(),
            bg_surface_hover: rgb(0xF1F5F9).into(),

            border_subtle: rgba(0x0F172A14).into(),  // ~8%
            border_default: rgba(0x0F172A24).into(), // ~14%
            border_strong: rgba(0x0F172A3D).into(),  // ~24%

            text_muted: rgb(0x94A3B8).into(),
            text_primary: rgb(0x0F172A).into(),
            text_secondary: rgb(0x475569).into(),

            shadow_card: rgba(0x0F172A0D).into(),   // ~5%
            shadow_hover: rgba(0x0F172A38).into(),  // ~22%
            shadow_window: rgba(0x0F172A1F).into(), // ~12%
        }
    }

    /// Make this theme the global one and keep gpui-component in sync.
    pub fn apply(&self, cx: &mut App) {
        cx.set_global(self.clone());

        Theme::change(
            if self.is_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            None,
            cx,
        );

        let theme = self.clone();
        Theme::update(cx, |t| {
            t.mode = if theme.is_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            t.font_family = ".SystemUIFont".into();
            t.font_size = px(13.5);
            t.mono_font_family = "Menlo".into();
            t.mono_font_size = px(12.0);
            t.radius = px(8.0);
            t.radius_lg = px(12.0);

            t.colors.background = theme.bg_window;
            t.colors.foreground = theme.text_primary;
            t.colors.border = theme.border_default;
            t.colors.input = theme.bg_input;

            t.colors.primary = theme.primary;
            t.colors.primary_hover = theme.primary_hover;
            t.colors.primary_active = theme.primary_hover;
            t.colors.primary_foreground = theme.primary_contrast;

            t.colors.secondary = theme.bg_surface;
            t.colors.secondary_hover = theme.bg_surface_hover;
            t.colors.secondary_active = theme.bg_surface_hover;
            t.colors.secondary_foreground = theme.text_primary;

            t.colors.muted = theme.bg_surface;
            t.colors.muted_foreground = theme.text_secondary;
            t.colors.accent = theme.primary_soft;
            t.colors.accent_foreground = theme.text_primary;

            t.colors.button = theme.bg_surface;
            t.colors.button_hover = theme.bg_surface_hover;
            t.colors.button_active = theme.bg_surface_hover;
            t.colors.button_foreground = theme.text_primary;

            t.colors.button_primary = theme.primary;
            t.colors.button_primary_hover = theme.primary_hover;
            t.colors.button_primary_active = theme.primary_hover;
            t.colors.button_primary_foreground = theme.primary_contrast;

            t.colors.button_secondary = theme.bg_surface;
            t.colors.button_secondary_hover = theme.bg_surface_hover;
            t.colors.button_secondary_active = theme.bg_surface_hover;
            t.colors.button_secondary_foreground = theme.text_primary;

            t.colors.title_bar = theme.bg_titlebar;
            t.colors.title_bar_border = theme.border_subtle;

            t.colors.progress_bar = theme.primary;
            // Off-track only; checked switches get `theme.primary` explicitly.
            t.colors.switch = theme.text_muted.opacity(0.35);
            t.colors.switch_thumb = theme.primary_contrast;
            t.colors.ring = theme.primary_border;
            t.colors.selection = theme.primary_soft;
            t.colors.overlay = rgba(0x000000A0).into();

            t.colors.success = theme.success;
            t.colors.success_foreground = theme.primary_contrast;
            t.colors.warning = theme.warning;
            t.colors.warning_foreground = theme.primary_contrast;
            t.colors.info = theme.info;
            t.colors.info_foreground = theme.primary_contrast;

            t.colors.popover = theme.bg_elevated;
            t.colors.popover_foreground = theme.text_primary;
            t.colors.list = theme.bg_window;
            t.colors.list_hover = theme.bg_surface_hover;
            t.colors.list_active = theme.bg_surface;
            t.colors.list_active_border = theme.border_default;
        });

        cx.refresh_windows();
    }

    /// Replace the brand accent, deriving hover / soft / border from it.
    pub fn set_accent(&mut self, hex: u32) {
        let base: Hsla = rgb(hex).into();
        self.primary = base;
        self.primary_hover = Hsla {
            l: (base.l * 0.86).max(0.0),
            ..base
        };
        self.primary_soft = base.opacity(0.15);
        self.primary_border = base.opacity(0.38);
    }
}
