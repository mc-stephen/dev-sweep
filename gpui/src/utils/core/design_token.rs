use gpui_kit::{Global, Pixels, px};

/// Layout constants used across the app.
///
/// Keeping radii and the type scale here means the pages read as layout, not
/// as a pile of magic numbers. Values are `Pixels` so they can be passed
/// straight to GPUI style methods.
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct DesignToken {
    pub radius_sm: Pixels,
    pub radius_md: Pixels,
    pub radius_lg: Pixels,
    pub radius_xl: Pixels,
    pub radius_full: Pixels,

    pub font_xs: Pixels,
    pub font_sm: Pixels,
    pub font_base: Pixels,
    pub font_md: Pixels,
    pub font_lg: Pixels,
    pub font_xl: Pixels,
    pub font_display: Pixels,
}

impl Global for DesignToken {}

impl Default for DesignToken {
    fn default() -> Self {
        Self {
            radius_sm: px(6.0),
            radius_md: px(8.0),
            radius_lg: px(12.0),
            radius_xl: px(16.0),
            radius_full: px(9999.0),

            font_xs: px(10.5),
            font_sm: px(11.5),
            font_base: px(12.5),
            font_md: px(13.5),
            font_lg: px(14.0),
            font_xl: px(20.0),
            font_display: px(32.0),
        }
    }
}
