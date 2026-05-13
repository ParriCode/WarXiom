use macroquad::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct UiInput {
    pub pointer: Vec2,
    pub primary_pressed: bool,
    pub ui_confirm_pressed: bool,
    pub scroll_delta: f32,
}

impl UiInput {
    pub fn new(
        pointer: Vec2,
        primary_pressed: bool,
        ui_confirm_pressed: bool,
        scroll_delta: f32,
    ) -> Self {
        Self {
            pointer,
            primary_pressed,
            ui_confirm_pressed,
            scroll_delta,
        }
    }

    pub fn contains(&self, rect: Rect) -> bool {
        rect.contains(self.pointer)
    }

    pub fn clicked(&self, rect: Rect) -> bool {
        self.contains(rect) && self.primary_pressed
    }
}
