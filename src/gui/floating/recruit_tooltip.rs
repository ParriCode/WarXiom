use crate::gui::assets::{GuiAssets, draw_text_left};
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_recruit_tooltip(
    current: u32,
    max: u32,
    pointer: Vec2,
    theme: &GuiTheme,
    assets: &GuiAssets,
) {
    let label = format!("{current}:{max}");
    let size = 22;
    let dims = measure_text(&label, assets.regular_font(), size, 1.0);
    let rect = Rect::new(
        pointer.x + 18.0,
        pointer.y - 26.0,
        dims.width + 14.0,
        dims.height + 12.0,
    );
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::from_rgba(10, 12, 15, 225),
    );
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, theme.panel_stroke);
    draw_text_left(
        &label,
        rect.x + 7.0,
        rect.y + rect.h - 7.0,
        size,
        theme.text,
        assets.regular_font(),
    );
}
