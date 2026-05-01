use crate::gui::assets::{GuiAssets, draw_text_centered, draw_text_left};
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_label(rect: Rect, text: &str, size: u16, theme: &GuiTheme, assets: &GuiAssets) {
    draw_text_left(
        text,
        rect.x,
        rect.y + size as f32,
        size,
        theme.text,
        assets.regular_font(),
    );
}

pub fn draw_weak_label(rect: Rect, text: &str, size: u16, theme: &GuiTheme, assets: &GuiAssets) {
    draw_text_left(
        text,
        rect.x,
        rect.y + size as f32,
        size,
        theme.text_weak,
        assets.regular_font(),
    );
}

pub fn draw_center_label(rect: Rect, text: &str, size: u16, theme: &GuiTheme, assets: &GuiAssets) {
    draw_text_centered(text, rect, size, theme.text, assets.regular_font());
}
