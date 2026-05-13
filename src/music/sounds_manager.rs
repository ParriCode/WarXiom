use crate::core::game_manager::GameEvent;

pub struct SoundManager;

impl SoundManager {
    pub fn new() -> Self {
        Self
    }

    pub fn handle_game_event(&mut self, _event: GameEvent) {
        // Preparado para efectos cortos cuando existan assets de SFX.
    }

    pub fn update(&mut self) {}
}
