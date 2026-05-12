use crate::gui::assets::{GuiAssets, draw_text_centered, draw_text_left};
use crate::gui::input;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

static SLIDER_DRAGGING: AtomicBool = AtomicBool::new(false);

pub fn draw_u32_slider(
    rect: Rect,
    value: &mut u32,
    min: u32,
    max: u32,
    label: &str,
    theme: &GuiTheme,
    assets: &GuiAssets,
) -> bool {
    let max = max.max(min);
    *value = (*value).clamp(min, max);
    let old = *value;
    let label_rect = Rect::new(rect.x, rect.y, rect.w, 22.0);
    draw_text_left(
        &format!("{label}: {}", *value),
        label_rect.x,
        label_rect.y + 19.0,
        19,
        theme.text,
        assets.regular_font(),
    );

    let hit_area = Rect::new(rect.x, rect.y + 28.0, rect.w, 24.0);
    let track = Rect::new(rect.x, rect.y + 36.0, rect.w, 10.0);
    draw_rectangle(track.x, track.y, track.w, track.h, theme.button_disabled);
    let ratio = if max == min {
        1.0
    } else {
        (*value - min) as f32 / (max - min) as f32
    };
    let knob_x = track.x + track.w * ratio;
    draw_circle(knob_x, track.y + track.h * 0.5, 11.0, theme.button_enabled);
    draw_circle_lines(
        knob_x,
        track.y + track.h * 0.5,
        11.0,
        1.5,
        theme.button_stroke_enabled,
    );

    let minus = Rect::new(rect.x, rect.y + 58.0, 42.0, 30.0);
    let plus = Rect::new(rect.x + rect.w - 42.0, rect.y + 58.0, 42.0, 30.0);
    draw_rectangle(minus.x, minus.y, minus.w, minus.h, theme.panel_bg_alt);
    draw_rectangle(plus.x, plus.y, plus.w, plus.h, theme.panel_bg_alt);
    draw_rectangle_lines(minus.x, minus.y, minus.w, minus.h, 1.0, theme.panel_stroke);
    draw_rectangle_lines(plus.x, plus.y, plus.w, plus.h, 1.0, theme.panel_stroke);
    draw_text_centered("-", minus, 22, theme.text, assets.regular_font());
    draw_text_centered("+", plus, 22, theme.text, assets.regular_font());

    if input::clicked(minus) {
        *value = value.saturating_sub(1).max(min);
    }
    if input::clicked(plus) {
        *value = (*value + 1).min(max);
    }
    if is_mouse_button_pressed(MouseButton::Left) && input::rect_contains_mouse(hit_area) {
        SLIDER_DRAGGING.store(true, Ordering::Relaxed);
    }
    if is_mouse_button_released(MouseButton::Left) {
        SLIDER_DRAGGING.store(false, Ordering::Relaxed);
    }
    if SLIDER_DRAGGING.load(Ordering::Relaxed) && is_mouse_button_down(MouseButton::Left) {
        let x = input::mouse_position_vec2()
            .x
            .clamp(track.x, track.x + track.w);
        let ratio = (x - track.x) / track.w.max(1.0);
        *value = min + ((max - min) as f32 * ratio).round() as u32;
    }
    if input::rect_contains_mouse(rect) {
        let (_, wheel_y) = mouse_wheel();
        if wheel_y > 0.0 {
            *value = (*value + 1).min(max);
        } else if wheel_y < 0.0 {
            *value = value.saturating_sub(1).max(min);
        }
    }

    old != *value
}
