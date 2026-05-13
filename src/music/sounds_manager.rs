use crate::core::game_manager::GameEvent;
use crate::music::config::MASTER_VOLUME;

pub struct SoundManager {
    volume: f32,
}

impl SoundManager {
    pub fn new() -> Self {
        Self {
            volume: MASTER_VOLUME,
        }
    }

    pub fn handle_game_event(&mut self, _event: GameEvent) {
        // Preparado para efectos cortos cuando existan assets de SFX.
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    pub fn update(&mut self) {}
}
