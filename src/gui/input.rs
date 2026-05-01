use macroquad::prelude::*;

pub fn mouse_position_vec2() -> Vec2 {
    let (x, y) = mouse_position();
    vec2(x, y)
}

pub fn rect_contains_mouse(rect: Rect) -> bool {
    rect.contains(mouse_position_vec2())
}

pub fn clicked(rect: Rect) -> bool {
    rect_contains_mouse(rect) && is_mouse_button_pressed(MouseButton::Left)
}

pub fn scroll_delta() -> f32 {
    mouse_wheel().1
}
