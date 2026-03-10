//use crate::core::terrain::Terrain;
//use crate::core::terrain::TerrainType;

//use egui_macroquad::egui::ahash::AHashMap;
/// This module defines the `WorldState` struct, which holds the state of the world in the game. It includes information about the grid radius and the currently selected hex.
///
///
///
///
use hexx::Hex;
use crate::core::world::World;
//use macroquad::prelude::*;
pub struct WorldManager {
    selected_hex: Hex,
    pub world: World,


}

impl Default for WorldManager {
    fn default() -> Self {
        Self {
            selected_hex: Hex::ZERO,
            //1. Creación del mundo, 
            //2. Ahora toca crear a los jugadores
            world: World::default(),
        }
    }
}

impl WorldManager {
    pub fn selected_hex(&self) -> Hex {
        self.selected_hex
    }

    pub fn set_selected_hex(&mut self, hex: Hex) {
        self.selected_hex = hex;
    }
}
