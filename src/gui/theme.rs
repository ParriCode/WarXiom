use macroquad::prelude::*;

use crate::core::constants::Resource;

#[derive(Clone, Copy)]
pub struct GuiTheme {
    pub panel_bg: Color,
    pub panel_bg_alt: Color,
    pub panel_stroke: Color,
    pub button_enabled: Color,
    pub button_hovered: Color,
    pub button_disabled: Color,
    pub button_stroke_enabled: Color,
    pub button_stroke_disabled: Color,
    pub text: Color,
    pub text_weak: Color,
    pub danger: Color,
    pub blue: Color,
    pub success: Color,
    pub selected: Color,
}

pub fn resource_color(resource: Resource) -> Color {
    match resource {
        Resource::Gold => Color::from_rgba(245, 196, 66, 255),
        Resource::Wood => Color::from_rgba(126, 84, 45, 255),
        Resource::Stone => Color::from_rgba(154, 164, 172, 255),
        Resource::Iron => Color::from_rgba(166, 188, 205, 255),
        Resource::Food => Color::from_rgba(92, 190, 92, 255),
        Resource::Water => Color::from_rgba(70, 155, 235, 255),
    }
}

impl Default for GuiTheme {
    fn default() -> Self {
        Self {
            panel_bg: Color::from_rgba(18, 22, 26, 238),
            panel_bg_alt: Color::from_rgba(31, 37, 43, 245),
            panel_stroke: Color::from_rgba(84, 98, 108, 230),
            button_enabled: Color::from_rgba(38, 117, 210, 255),
            button_hovered: Color::from_rgba(55, 140, 235, 255),
            button_disabled: Color::from_rgba(53, 58, 63, 230),
            button_stroke_enabled: Color::from_rgba(135, 210, 255, 255),
            button_stroke_disabled: Color::from_rgba(91, 98, 104, 255),
            text: Color::from_rgba(236, 241, 236, 255),
            text_weak: Color::from_rgba(167, 178, 172, 255),
            danger: Color::from_rgba(224, 78, 78, 255),
            blue: Color::from_rgba(46, 130, 255, 255),
            success: Color::from_rgba(126, 210, 92, 255),
            selected: Color::new(0.99, 0.98, 0.00, 1.00),
        }
    }
}
