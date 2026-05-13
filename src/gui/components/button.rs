use crate::gui::assets::{GuiAssets, draw_text_centered_shadowed};
use crate::gui::input::UiInput;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub struct ButtonResult {
    pub clicked: bool,
    pub hovered: bool,
}

pub fn draw_button(
    rect: Rect,
    label: &str,
    enabled: bool,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) -> ButtonResult {
    let hovered = enabled && input.contains(rect);
    let fill = if !enabled {
        theme.button_disabled
    } else if hovered {
        theme.button_hovered
    } else {
        theme.button_enabled
    };
    let stroke = if enabled {
        theme.button_stroke_enabled
    } else {
        theme.button_stroke_disabled
    };

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, stroke);
    draw_text_centered_shadowed(label, rect, 20, theme.text, assets.regular_font());

    ButtonResult {
        clicked: hovered && input.primary_pressed,
        hovered,
    }
}
