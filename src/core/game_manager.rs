use crate::core::nation::Nation;
pub use crate::core::state::TurnState;
use crate::core::state::{State, StateTransition};
use crate::core::world::World;
use hexx::{GridEdge, GridVertex, Hex};
use macroquad::rand::gen_range;

pub struct GameManager {
    pub world: World,
    players: usize,
    selected_hex: Option<Hex>,
    hovered_vertex: Option<GridVertex>,
    hovered_edge: Option<GridEdge>,
    state: State,
    dice: [u8; 2],
}

impl GameManager {
    pub fn new(players: u32) -> Self {
        let players = players.max(1) as usize;
        Self {
            world: World::new(players),
            players,
            selected_hex: None,
            hovered_vertex: None,
            hovered_edge: None,
            state: State::initial(),
            dice: [0, 0],
        }
    }

    pub fn init_game(&mut self) {
        self.state = State::initial();
        self.dice = [0, 0];
    }

    pub fn update(&mut self) {
        // La interacción principal ocurre en los manejadores de eventos.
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

    pub fn click_vertex(&mut self, vertex: GridVertex) {
        if let Some(player_id) = self.state.waiting_initial_capital_player() {
            if self.world.can_place_capital(player_id, vertex) {
                println!(
                    "Jugador {} coloca capital inicial en {:?}",
                    player_id, vertex
                );
                self.world.add_capital(player_id, vertex);
                self.state.confirm_initial_capital(player_id, vertex);
                self.world.put_initial_soldiers(player_id);
                println!("soldados iniciales colocados");
            }
            return;
        }

        if self.state.is_playing() {
            
            println!("Ciudad clickeada en turno normal");
        } else {
            println!("Click en vértice ignorado por el estado actual");
        }
    }

    pub fn click_edge(&mut self, edge: GridEdge) {
        if let Some((player_id, capital)) = self.state.waiting_initial_road() {
            if self.world.can_place_road(player_id, capital, edge) {
                println!(
                    "Jugador {} coloca carretera inicial en {:?}",
                    player_id, edge
                );
                self.world.add_road(player_id, edge);

                let transition = self.state.confirm_initial_road(self.players);
                self.apply_transition(transition);
            }
            return;
        }

        if self.state.is_playing() {
            println!("Carretera clickeada en turno normal");
        } else {
            println!("Click en arista ignorado por el estado actual");
        }
    }

    pub fn next_state(&mut self) {
        let transition = self.state.next_state(self.players);
        self.apply_transition(transition);
    }

    pub fn next_turn(&mut self) {
        let transition = self.state.next_turn(self.players);
        self.apply_transition(transition);
    }

    fn apply_transition(&mut self, transition: StateTransition) {
        match transition {
            StateTransition::None => {}
            StateTransition::StartedPlaying { player_id } => {
                println!("Fase de colocación inicial terminada. Comienza la partida.");
                println!("Turno del jugador {}", player_id);
            }
            StateTransition::TurnChanged { player_id } => {
                self.dice = [0, 0];
                println!("Turno del jugador {}", player_id);
            }
        }
    }

    fn produce_resources_for_player(&mut self, player_id: usize) {
        let dice_total = (self.dice[0] + self.dice[1]) as u32;
        let mut resources_to_add = Vec::new();

        for village in self.world.villages().values() {
            let village_tiles = self.world.at_village_tiles(village);
            for tile in village_tiles.into_iter().flatten() {
                if let (Some(resource), Some(number)) = (tile.kind().to_resource(), tile.number()) {
                    if number == dice_total {
                        resources_to_add.push((
                            village.owner_id,
                            resource,
                            village.village_type as u32,
                        ));
                    }
                }
            }
        }

        for (owner_id, resource, amount) in resources_to_add {
            self.world_mut()
                .nation_by_id_mut(owner_id)
                .add_resource(resource, amount);
            println!(
                "Jugador {} recibe recurso {} , cantidad: {}",
                owner_id, resource as u32, amount
            );
        }

        println!("Produciendo recursos base para el jugador {}", player_id);
    }

    pub fn current_player_id(&self) -> Option<usize> {
        Some(self.state.player_id())
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    pub fn nations(&self) -> &Vec<Nation> {
        self.world.nations()
    }

    pub fn selected_hex(&self) -> Option<Hex> {
        self.selected_hex
    }

    pub fn current_turn_state(&self) -> Option<TurnState> {
        self.state.current_turn_state()
    }

    pub fn turn_state_label(&self) -> Option<&'static str> {
        Some(self.state.label())
    }

    pub fn is_playing(&self) -> bool {
        self.state.is_playing()
    }

    pub fn dice(&self) -> [u8; 2] {
        self.dice
    }

    pub fn read_message(&self) -> Option<String> {
        let player_id = self.state.player_id();
        let player_name = self.player_name(player_id);
        Some(self.state.message(&player_name))
    }

    pub fn roll_dice(&mut self) {
        if self.current_turn_state() != Some(TurnState::RollDice) {
            println!("Tirada de dados ignorada");
            return;
        }

        let player_id = self.state.player_id();
        self.dice[0] = gen_range(1, 7) as u8;
        self.dice[1] = gen_range(1, 7) as u8;
        println!("Dados lanzados: {} y {}", self.dice[0], self.dice[1]);

        self.produce_resources_for_player(player_id);
        self.next_state();
    }

    fn player_name(&self, player_id: usize) -> String {
        self.world
            .nations()
            .get(player_id)
            .map(|nation| nation.name.clone())
            .unwrap_or_else(|| format!("Jugador {}", player_id + 1))
    }
}
