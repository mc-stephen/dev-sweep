use gpui_kit::component::Sizable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::{ElementId, SharedString, px};

/// Filled coral button. Callers can add `.icon(..)` and `.on_click(..)`.
pub fn primary_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id).label(label).primary().with_size(px(34.0))
}

/// Outlined surface button.
pub fn secondary_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id).label(label).secondary().with_size(px(34.0))
}
