use crate::core::nation::Nation;
use crate::core::world::World;
use crate::hex::Hex;
use crate::{WorldManager, core::world_manager};
pub struct GameManager {
    world_manager: WorldManager,
    players: u32,
    selected_hex: Option<Hex>,
}

impl GameManager {
    ///Creación del mundo y del WorldManager
    /// La información necesaria para la creación de una partida es la siguiente:
    ///  1. Número de jugadores
    pub fn new(players: u32) -> Self {
        //iniciar partida
        let world_manager = WorldManager::new();
        Self {
            world_manager,
            players,
            selected_hex: None,
        }
    }

    /// Función que corre los turnos de juego
    /// 1. Iniciar partida (iniciada en el main)
    ///
    ///
    pub fn running() {}

    pub fn set_selected_hex(&mut self, hex: Hex) {
        self.selected_hex = Some(hex);
    }

    pub fn world(&self) -> &World {
        &self.world_manager.world
    }
    pub fn nations(&self) -> &Vec<Nation> {
        self.world_manager.world.nations()
    }
    pub fn selected_hex(&self) -> Option<Hex> {
        self.selected_hex
    }
}
