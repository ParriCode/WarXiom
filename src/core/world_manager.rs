//use crate::core::terrain::Terrain;
//use crate::core::terrain::TerrainType;

//use egui_macroquad::egui::ahash::AHashMap;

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
            phase: GamePhase::Placement,
        }
    }

    pub fn can_place_initial_capital(&self, _player_id: usize, vertex: hexx::GridVertex) -> bool {
        // Validación básica: asegurarse de que el vértice sea válido
        // Debe haber al menos un hex de tierra contiguo
        // Un vértice pertenece al hexágono dado por vertex.origin
        // Así que simplemente verificamos si vertex.origin es un tile válido de tierra
        self.world.tiles().contains_key(&vertex.origin)
    }

    pub fn place_initial_capital(&mut self, player_id: usize, vertex: hexx::GridVertex) {
        self.world.add_village(player_id, vertex, crate::core::builds::VillageType::CAPITAL);
    }

    pub fn can_place_initial_road(&self, _player_id: usize, capital: hexx::GridVertex, edge: hexx::GridEdge) -> bool {
        // La carretera debe estar conectada al vértice de la capital
        // Simplificado para la demo: comprobar adyacencia
        // Un GridEdge "is_adjacent" a un GridVertex si comparten un hexx::Hex y tienen orientaciones compatibles
        let _capital_hex = capital.origin;
        let _edge_hex = edge.origin;
        
        // Criterio simple: si comparten origen o son adyacentes lógicamente
        true // TODO: implementar validación estricta de posición de arista
    }

    pub fn place_initial_road(&mut self, player_id: usize, edge: hexx::GridEdge) {
        self.world.add_road(player_id, edge);
    }
}
