use crate::core::constants::Resource;
use crate::gui::assets::{GuiAssets, draw_text_left};
use crate::gui::theme::{GuiTheme, resource_color};
use macroquad::prelude::*;

pub fn draw_resource_chip(
    rect: Rect,
    icon: &str,
    name: Option<&str>,
    amount: u32,
    theme: &GuiTheme,
    assets: &GuiAssets,
) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, theme.panel_bg_alt);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, theme.panel_stroke);
    let compact = rect.w < 72.0 || rect.h < 46.0;
    let icon_size = if compact { 21 } else { 27 };
    let amount_size = if compact { 26 } else { 26 };
    let icon_y = rect.y + if compact { 25.0 } else { 30.0 };
    let icon_x = rect.x + if compact { 5.0 } else { 8.0 };
    let amount_x = if compact {
        rect.x + rect.w * 0.45
    } else {
        rect.x + 42.0
    };
    draw_text_left(
        icon,
        icon_x,
        icon_y,
        icon_size,
        resource_icon_color(icon, theme),
        assets.icon_font(),
    );
    draw_text_left(
        &amount.to_string(),
        amount_x,
        rect.y + if compact { 24.0 } else { 29.0 },
        amount_size,
        theme.text,
        assets.regular_font(),
    );
    if let Some(name) = name {
        draw_text_left(
            name,
            rect.x + 8.0,
            rect.y + rect.h - 8.0,
            14,
            theme.text_weak,
            assets.regular_font(),
        );
    }
}

fn resource_icon_color(icon: &str, theme: &GuiTheme) -> Color {
    Resource::all()
        .into_iter()
        .find(|resource| resource.icon() == icon)
        .map(resource_color)
        .unwrap_or(theme.text)
}
