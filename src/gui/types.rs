#[derive(Debug, Clone, Copy, Default)]
pub struct UiOutput {
    pub wants_pointer: bool,
}

use std::sync::{OnceLock, RwLock};

#[derive(Debug, Clone, Copy)]
pub struct ScreenSize {
    width: f32,
    height: f32,
}

impl Default for ScreenSize {
    fn default() -> Self {
        Self {
            width: 0.0,
            height: 0.0,
        }
    }
}

static SCREEN_SIZE: OnceLock<RwLock<ScreenSize>> = OnceLock::new();

pub struct ScreenMetrics;

impl ScreenMetrics {
    pub fn init(width: f32, height: f32) {
        let screen_size = SCREEN_SIZE.get_or_init(|| RwLock::new(ScreenSize::default()));
        if let Ok(mut screen_size) = screen_size.write() {
            screen_size.width = width;
            screen_size.height = height;
        }
    }

    pub fn width(percent: f32) -> f32 {
        Self::screen_size().width * Self::normalize_percent(percent)
    }

    pub fn height(percent: f32) -> f32 {
        Self::screen_size().height * Self::normalize_percent(percent)
    }

    fn screen_size() -> ScreenSize {
        SCREEN_SIZE
            .get()
            .and_then(|screen_size| screen_size.read().ok().map(|screen_size| *screen_size))
            .unwrap_or_default()
    }

    fn normalize_percent(percent: f32) -> f32 {
        percent.clamp(0.0, 100.0) / 100.0
    }
}
