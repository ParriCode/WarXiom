use macroquad::prelude::*;

pub struct GuiAssets {
    pub font: Option<Font>,
    pub nerd_font: Option<Font>,
}

impl GuiAssets {
    pub async fn load() -> Self {
        let nerd_font = load_ttf_font_from_bytes(include_bytes!(
            "../../assets/fonts/BigBlueTermPlusNerdFont-Regular.ttf"
        ))
        .ok();

        Self {
            font: None,
            nerd_font,
        }
    }

    pub fn regular_font(&self) -> Option<&Font> {
        self.font.as_ref()
    }

    pub fn icon_font(&self) -> Option<&Font> {
        self.nerd_font.as_ref().or(self.font.as_ref())
    }
}

pub fn draw_text_left(
    text: &str,
    x: f32,
    baseline_y: f32,
    size: u16,
    color: Color,
    font: Option<&Font>,
) {
    draw_text_ex(
        text,
        x,
        baseline_y,
        TextParams {
            font,
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

pub fn draw_text_centered(text: &str, rect: Rect, size: u16, color: Color, font: Option<&Font>) {
    let dims = measure_text(text, font, size, 1.0);
    let x = rect.x + (rect.w - dims.width) * 0.5;
    let y = rect.y + (rect.h + dims.height) * 0.5 - dims.offset_y * 0.35;
    draw_text_left(text, x, y, size, color, font);
}

pub fn draw_text_centered_shadowed(
    text: &str,
    rect: Rect,
    size: u16,
    color: Color,
    font: Option<&Font>,
) {
    let dims = measure_text(text, font, size, 1.0);
    let x = rect.x + (rect.w - dims.width) * 0.5;
    let y = rect.y + (rect.h + dims.height) * 0.5 - dims.offset_y * 0.35;
    let shadow = Color::from_rgba(0, 0, 0, 210);
    draw_text_left(text, x + 1.5, y + 1.5, size, shadow, font);
    draw_text_left(text, x - 1.0, y + 1.0, size, shadow, font);
    draw_text_left(text, x, y, size, color, font);
}
