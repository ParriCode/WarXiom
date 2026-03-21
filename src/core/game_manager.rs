use std::any::Any;

use crate::core::builds::VillageType;
use crate::core::{builds::Village, nation::Nation};
use crate::core::world::{self, World};
use crate::core::world_manager::WorldManager;
use hexx::{GridEdge, GridVertex, Hex};
use rand::RngExt;

enum GameState {
    WaitingInitialCapital {
        player_id: usize,
    },
    WaitingInitialRoad {
        player_id: usize,
        capital: GridVertex,
    },
    WaitingTurnAction {
        player_id: usize,
    },

   // //WaitingDiceRoll {
   //     player_id: usize,
  //  },
}

pub struct GameManager {
    world_manager: WorldManager,
    players: u32,
    selected_hex: Option<Hex>,
    hovered_vertex: Option<GridVertex>,
    hovered_edge: Option<GridEdge>,
    game_state: GameState,
    dice: [u8; 2],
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
            game_state: GameState::WaitingInitialCapital { player_id: 0 },
            dice: [0, 0],
        }
    }

    pub fn init_game(&mut self) {
        // El estado inicial ya se configura en new(), pero si se necesita reiniciar:
        self.game_state = GameState::WaitingInitialCapital { player_id: 0 };
    }

    pub fn update(&mut self) {
        // Lógica automática por frame, si la hay.
        // La interacción principal ocurre en los manejadores de eventos.
        match self.game_state {
            GameState::WaitingTurnAction { player_id: _ } => {
                // Posible lógica automática durante el turno (ej. animaciones, chequeos de tiempo)
            }
            _ => {}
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


    // --- Capturadores de Eventos ---

    /// Gestiona la lógica cuando el jugador hace clic en un vértice del mapa.
    ///
    /// Dependiendo del `GameState`, intentará colocar una capital o realizar una acción de turno.
    /// 
    pub fn click_vertex(&mut self, vertex: GridVertex) {
        match self.game_state {
            GameState::WaitingInitialCapital { player_id } => {
                //Colocación de la primera capital en el mapa
                if self
                    .world_manager
                    .can_place_initial_capital(player_id, vertex)
                {
                    println!(
                        "Jugador {} coloca capital inicial en {:?}",
                        player_id, vertex
                    );
                    self.world_manager.place_initial_capital(player_id, vertex);
                    self.game_state = GameState::WaitingInitialRoad {
                        player_id,
                        capital: vertex,
                    };
                }
            }
            //click normal durante el turno ,
            GameState::WaitingTurnAction { player_id: _ } => {
                println!("Ciudad clickeada en turno normal");
            }
            _ => {
                println!("Click en vértice ignorado por el estado actual");
            }
        }
    }

    pub fn click_edge(&mut self, edge: GridEdge) {
        match self.game_state {
            GameState::WaitingInitialRoad { player_id, capital } => {
                if self
                    .world_manager
                    .can_place_initial_road(player_id, capital, edge)
                {
                    println!(
                        "Jugador {} coloca carretera inicial en {:?}",
                        player_id, edge
                    );
                    self.world_manager.place_initial_road(player_id, edge);

                    // Avanzar al siguiente jugador o fase "Playing"
                    let next_player = player_id + 1;
                    if next_player < self.players as usize {
                        self.game_state = GameState::WaitingInitialCapital {
                            player_id: next_player,
                        };
                    } else {
                        // Todos han colocado, empieza el juego real (turno del Jugador 0)
                        self.start_playing_phase();
                    }
                }
            }
            GameState::WaitingTurnAction { player_id: _ } => {
                println!("Carretera clickeada en turno normal");
            }
            _ => {
                println!("Click en arista ignorado por el estado actual");
            }
        }
    }


    //Primera fase inicial terminada, se empieza por el primer jugador
    fn start_playing_phase(&mut self) {
        println!("Fase de colocación inicial terminada. Comienza la partida.");
        self.game_state = GameState::WaitingTurnAction { player_id: 0 };
        self.produce_resources_for_player(0); // El jugador 0 produce recursos al inicio de su primer turno
    }   


    // Función que lleva el estado de juego al siguiente turno 
    pub fn next_turn(&mut self) {
        if let GameState::WaitingTurnAction { player_id } = self.game_state {
            let next_player = (player_id + 1) % (self.players as usize); // Obtener el próximo jugador 
            self.game_state = GameState::WaitingTurnAction {
                player_id: next_player,
            };
            println!("Turno del jugador {}", next_player);
            self.produce_resources_for_player(next_player);
        }
    }
    /// Producir los recursos correspondientes a cada ciudad según el resultado del dado vigente
    fn produce_resources_for_player(&mut self, player_id: usize) {
        let dice_total = (self.dice[0] + self.dice[1]) as u32;

        for village in self.world().villages().values() {
            let owner_id = village.owner_id;


            let village_tiles = self.world().at_village_tiles(village);
            for tile_opt in village_tiles {
                if let Some(tile) = tile_opt {
                    
                    if let  (Some(resource) , Some(number)) 
                        = (tile.kind().to_resource(),  tile.number() )  {
                        
                        self.world_mut().nation_by_id_mut( owner_id).add_resource(resource, tile.kind() as u32);

                        println!("Jugador {} recibe recurso {} , cantidad: {}", owner_id, resource as u32 , tile.kind() as u32);
                    }
                }
            }
        }
    
        // En el futuro: tirar dados y calcular producción.
        // Por ahora, simulamos una producción básica para probar la UI.
        //Iteramos por los vecinos de cada ciudad
        println!("Produciendo recursos base para el jugador {}", player_id);
    }

    pub fn current_player_id(&self) -> Option<usize> {
        match self.game_state {
            GameState::WaitingInitialCapital { player_id } => Some(player_id),
            GameState::WaitingInitialRoad { player_id, .. } => Some(player_id),
            GameState::WaitingTurnAction { player_id } => Some(player_id),
        //    GameState::WaitingDiceRoll { player_id } => Some(player_id),
        }
    }

    pub fn world(&self) -> &World {
        &self.world_manager.world
    }
    pub fn world_mut(&mut self) -> &World{
        &self.world_manager.world
    }

    pub fn nations(&self) -> &Vec<Nation> {
        self.world_manager.world.nations()
    }
    pub fn selected_hex(&self) -> Option<Hex> {
        self.selected_hex
    }

    ///Leet mensaje actual del estado de juego (Lo llama la GUI )
    /// 
    pub fn read_message(&self) -> Option<String> {
        let message: Option<String> = match &self.game_state {
            GameState::WaitingInitialCapital { player_id } => {
                let name = &self.world_manager.world.nations()[*player_id].name;
                Some(format!("{}, coloca tu Capital Inicial.", name))
            }
            GameState::WaitingInitialRoad { player_id, .. } => {
                let name = &self.world_manager.world.nations()[*player_id].name;
                Some(format!(
                    "{}, coloca una Carretera junto a tu Capital.",
                    name
                ))
            }
            GameState::WaitingTurnAction { player_id } => {
                let name = &self.world_manager.world.nations()[*player_id].name;
                Some(format!("Turno de {}.", name))
            }
            //GameState::WaitingDiceRoll { player_id } => {
            //    let name = &self.world_manager.world.nations()[*player_id].name;
            //    Some(format!("{}, tira los dados.", name))
            //}
        };

        message
    }
    pub fn roll_dice(&mut self) {

        match self.game_state {
            GameState::WaitingTurnAction { player_id } => {
            // 1. Obtener el generador (CON EL PUNTO Y COMA)
                let mut rng = rand::rng();

                // 2. Generar los rangos (asegúrate de que self.dice sea [u8; 2])
                self.dice[0] = rng.random_range(1..=6);
                self.dice[1] = rng.random_range(1..=6);
                self.next_turn();
                //Some(format!("tirada de dados con resultado: {} {}", self.dice[0], self.dice[1] ))
            },
                
            _ => {
                println!("Tirada de dados ignorada");
            }
        };
        println!("Dados lanzados: {} y {}", self.dice[0], self.dice[1]);
    }
}
