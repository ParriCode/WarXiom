use macroquad::prelude::*;

pub fn inset(rect: Rect, padding: f32) -> Rect {
    Rect::new(
        rect.x + padding,
        rect.y + padding,
        (rect.w - padding * 2.0).max(0.0),
        (rect.h - padding * 2.0).max(0.0),
    )
}

pub fn top_rect(height: f32) -> Rect {
    Rect::new(0.0, 0.0, screen_width(), height)
}

pub fn bottom_rect(height: f32) -> Rect {
    Rect::new(0.0, screen_height() - height, screen_width(), height)
}

pub fn split_horizontal(rect: Rect, widths: &[f32], gap: f32) -> Vec<Rect> {
    let mut x = rect.x;
    widths
        .iter()
        .map(|width| {
            let child = Rect::new(x, rect.y, *width, rect.h);
            x += *width + gap;
            child
        })
        .collect()
}

pub fn split_vertical(rect: Rect, heights: &[f32], gap: f32) -> Vec<Rect> {
    let mut y = rect.y;
    heights
        .iter()
        .map(|height| {
            let child = Rect::new(rect.x, y, rect.w, *height);
            y += *height + gap;
            child
        })
        .collect()
}

pub struct RowLayout {
    pub cursor: Vec2,
    pub rect: Rect,
    pub gap: f32,
}

impl RowLayout {
    pub fn new(rect: Rect, gap: f32) -> Self {
        Self {
            cursor: vec2(rect.x, rect.y),
            rect,
            gap,
        }
    }

    pub fn next(&mut self, width: f32) -> Rect {
        let child = Rect::new(self.cursor.x, self.rect.y, width, self.rect.h);
        self.cursor.x += width + self.gap;
        child
    }
}

pub struct ColumnLayout {
    pub cursor: Vec2,
    pub rect: Rect,
    pub gap: f32,
}

impl ColumnLayout {
    pub fn new(rect: Rect, gap: f32) -> Self {
        Self {
            cursor: vec2(rect.x, rect.y),
            rect,
            gap,
        }
    }

    pub fn next(&mut self, height: f32) -> Rect {
        let child = Rect::new(self.rect.x, self.cursor.y, self.rect.w, height);
        self.cursor.y += height + self.gap;
        child
    }
}
