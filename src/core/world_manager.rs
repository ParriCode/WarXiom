//use crate::core::terrain::Terrain;
//use crate::core::terrain::TerrainType;

//use egui_macroquad::egui::ahash::AHashMap;
use crate::core::nation::Nation;
use crate::core::world::World;
/// This module defines the `WorldState` struct, which holds the state of the world in the game. It includes information about the grid radius and the currently selected hex.
///
///
///
///
use hexx::Hex;
//use macroquad::prelude::*;

//Ciclo de vida de la partida
pub enum GamePhase {
    Placement,
    Running,
}

pub struct WorldManager {
    ///selected_hex: Hex,
    pub world: World,
    pub nations: Vec<Nation>,
    pub phase: GamePhase,
}

//impl Default for WorldManager {
//    pub fn new() {
//
//    }
//}

impl WorldManager {
    pub fn new() -> Self {
        let world = World::default();
        Self {
            world,
            nations: Vec::new(),
            phase: GamePhase::Placement,
        }
    }





}
