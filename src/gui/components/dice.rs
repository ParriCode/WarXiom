use crate::core::some_icons;
use crate::gui::assets::GuiAssets;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_die(rect: Rect, value: u8, theme: &GuiTheme, assets: &GuiAssets) {
    draw_colored_die(rect, Some(value), WHITE, theme, assets);
}

pub fn draw_colored_die(
    rect: Rect,
    value: Option<u8>,
    fill: Color,
    theme: &GuiTheme,
    assets: &GuiAssets,
) {
    //draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    //draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, theme.panel_stroke);
    let label = value.map_or("-", some_icons::dice_number);
    let size = (rect.h * 1.05).clamp(32.0, 72.0).round() as u16;
    draw_centered_icon(label, rect, size, fill, assets.icon_font());
}

fn draw_centered_icon(label: &str, rect: Rect, size: u16, color: Color, font: Option<&Font>) {
    let dims = measure_text(label, font, size, 1.0);
    let x = rect.x + (rect.w - dims.width) * 0.5 ;
    let y = rect.y + (rect.h + dims.height) * 0.5 ;

    draw_text_ex(
        label,
        x,
        y,
        TextParams {
            font,
            font_size: size,
            color,
            ..Default::default()
        },
    );
}
