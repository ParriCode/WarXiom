use crate::gui::assets::{GuiAssets, draw_text_centered};
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_die(rect: Rect, value: u8, theme: &GuiTheme, assets: &GuiAssets) {
    draw_colored_die(rect, Some(value), theme.panel_bg_alt, theme, assets);
}

pub fn draw_colored_die(
    rect: Rect,
    value: Option<u8>,
    fill: Color,
    theme: &GuiTheme,
    assets: &GuiAssets,
) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, theme.panel_stroke);
    let label = value.map_or("-".to_owned(), |value| value.to_string());
    draw_text_centered(&label, rect, 27, theme.text, assets.regular_font());
}
