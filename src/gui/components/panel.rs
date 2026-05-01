use crate::gui::assets::{GuiAssets, draw_text_left};
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_panel(rect: Rect, theme: &GuiTheme) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, theme.panel_bg);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, theme.panel_stroke);
}

pub fn draw_panel_with_title(rect: Rect, title: &str, theme: &GuiTheme, assets: &GuiAssets) {
    draw_panel(rect, theme);
    let inner = layout::inset(rect, 10.0);
    draw_text_left(
        title,
        inner.x,
        inner.y + 21.0,
        21,
        theme.text,
        assets.regular_font(),
    );
}
