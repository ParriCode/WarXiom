

use egui_macroquad::egui::ahash::AHashMap;
use hexx::Hex;
use crate::core::{terrain::Terrain, territory::Territory};

pub struct World{
    grid_radius: u32,
    territories: AHashMap<Hex, Territory>,

}


impl World{
    pub fn default() -> Self {
        let grid_radius = 6;
        let mut territories = AHashMap::new();
        for hex in Hex::ZERO.range(grid_radius) {
            territories.insert(hex, Territory::default());
        }

        Self {
            grid_radius,
            territories,
        }
    }

    pub fn grid_radius(&self) -> u32 {
        self.grid_radius
    }

    pub fn territory_at(&self, hex: Hex) -> Option<&Territory> {
        self.territories.get(&hex)
    }

    pub fn territory_at_mut(&mut self, hex: Hex) -> Option<&mut Territory> {
        self.territories.get_mut(&hex)
    }
}