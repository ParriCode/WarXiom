use crate::core::nation::Nation;
use crate::core::world::World;
use crate::core::world_manager::WorldManager;
use hexx::{GridEdge, GridVertex, Hex};
#[derive(PartialEq)]
enum GameState {
    Default,
    InitGame,
    PlacingInitialCapital {
        player_id: usize,
        village: GridVertex,
    },
    PlacingInitialroad {
        player_id: usize,
        village: GridVertex,
    },
    Playing {
        current_player: u32,
    },
}

pub struct GameManager {
    world_manager: WorldManager,
    players: u32,
    selected_hex: Option<Hex>,
    hovered_vertex: Option<GridVertex>,
    hovered_edge: Option<GridEdge>,
    game_state: GameState,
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
            hovered_vertex: None,
            hovered_edge: None,
            game_state: GameState::InitGame,
        }
    }

    pub fn init_game(&mut self) {
        if self.game_state == GameState::Default {
            self.game_state = GameState::InitGame;
        } else {
        }
    }

    pub fn update(&mut self) {
        self.running();
    }

    /// Función que corre los turnos de juego
    pub fn running(&self) {
        match self.game_state {
            GameState::Default => {}
            GameState::InitGame => {
                println!(
                    "Aquí lo que haría sería esperar a que el jugador ponga sus ciudades , entonces cambiará el estado"
                )
            }
            GameState::PlacingInitialCapital { player_id, village } => {}
            GameState::PlacingInitialroad { player_id, village } => {}
            GameState::Playing { current_player } => {}
        }
    }

    pub fn set_selected_hex(&mut self, hex: Option<Hex>) {
        self.selected_hex = hex;
    }

    pub fn set_hovered_vertex(&mut self, vertex: Option<GridVertex>) {
        self.hovered_vertex = vertex;
    }

    pub fn set_hovered_edge(&mut self, edge: Option<GridEdge>) {
        self.hovered_edge = edge;
    }

    pub fn hovered_vertex(&self) -> Option<GridVertex> {
        self.hovered_vertex
    }

    pub fn hovered_edge(&self) -> Option<GridEdge> {
        self.hovered_edge
    }

    pub fn click_vertex(&self, vertex: GridVertex) {
        println!("Ciudad clickeada");
    }

    pub fn click_edge(&self, edge: GridEdge) {
        println!("Carretera clickeada");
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

    pub fn read_message(&self) -> Option<String> {
        let message: Option<String> = match self.game_state {
            GameState::Default => None,
            GameState::InitGame => Some("Comienzo del juego".to_string()),
            _ => None,
        };

        message
    }
}
