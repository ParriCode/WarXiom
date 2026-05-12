use crate::core::banker::Bank;
use crate::core::builds::{BuildCost, BuildKind, BuildTarget, VillageType};
use crate::core::constants::Resource;
use crate::core::nation::Nation;
pub use crate::core::state::TurnState;
use crate::core::state::{AttackState, ReinforceState, State, StateTransition};
use crate::core::tile::TerrainType;
use crate::core::world::World;
use hexx::{GridEdge, GridVertex, Hex};
use macroquad::rand::gen_range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackArrowKind {
    Combat,
    Occupy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackArrow {
    pub from: Hex,
    pub to: Hex,
    pub kind: AttackArrowKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    CapitalConquered,
    CityConquered,
}

mod attack;
mod reinforce;

pub struct GameManager {
    pub world: World,
    pub bank: Bank,
    players: usize,
    selected_hex: Option<Hex>,
    hovered_vertex: Option<GridVertex>,
    hovered_edge: Option<GridEdge>,
    state: State,
    dice: [u8; 2],
    dice_rolled: bool,
    pending_build: Option<BuildKind>,
    banker_hex: Option<Hex>,
    pending_banker_placement: bool,
    last_message: Option<String>,
    selected_village: Option<GridVertex>,
    show_village_menu: Option<GridVertex>,
    winner_id: Option<usize>,
    pending_recruitment_amount: u32,
    pending_events: Vec<GameEvent>,
}

impl GameManager {
    /// Crea una nueva instancia del GameManager, inicializando el mundo,
    /// el banco y los jugadores. Establece el estado inicial de la partida.
    pub fn new(players: u32) -> Self {
        let players = players.max(1) as usize;
        let world = World::new(players);
        let banker_hex = Self::initial_banker_hex(&world);
        Self {
            world,
            bank: Bank::default(),
            players,
            selected_hex: None,
            hovered_vertex: None,
            hovered_edge: None,
            state: State::initial(),
            dice: [0, 0],
            dice_rolled: false,
            pending_build: None,
            banker_hex,
            pending_banker_placement: false,
            last_message: None,
            selected_village: None,
            show_village_menu: None,
            winner_id: None,
            pending_recruitment_amount: 1,
            pending_events: Vec::new(),
        }
    }

    /// Reinicia la partida actual, limpiando el estado, inventarios,
    /// la posición del banquero y el progreso del turno.
    pub fn init_game(&mut self) {
        self.state = State::initial();
        self.dice = [0, 0];
        self.dice_rolled = false;
        self.pending_build = None;
        self.banker_hex = Self::initial_banker_hex(&self.world);
        self.pending_banker_placement = false;
        self.bank = Bank::default();
        self.last_message = None;
        self.selected_village = None;
        self.show_village_menu = None;
        self.show_village_menu = None;
        self.winner_id = None;
        self.pending_recruitment_amount = 1;
        self.pending_events.clear();
    }

    pub fn update(&mut self) {
        // La interacción principal ocurre en los manejadores de eventos.
    }

    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        self.pending_events.drain(..).collect()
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

    /// Procesa el click sobre un vértice del hexágono (intersecciones).
    /// Dependiendo del estado del turno, puede colocar una capital inicial o seleccionar/mejorar un poblado.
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
            self.click_village(vertex);
        } else {
            println!("Click en vértice ignorado por el estado actual");
        }
    }

    /// Procesa el click sobre una arista del hexágono (bordes).
    /// Usado principalmente para colocar carreteras en la fase inicial.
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

    /// Intenta avanzar a la siguiente fase del turno actual del jugador.
    /// Realiza validaciones como obligar a tirar dados o colocar al banquero antes de avanzar.
    pub fn next_state(&mut self) {
        if self.is_game_over() {
            return;
        }

        if self.current_turn_state() == Some(TurnState::RollDice) && !self.dice_rolled {
            println!("No se puede avanzar sin lanzar los dados");
            return;
        }
        if self.current_turn_state() == Some(TurnState::BankColocation)
            && self.pending_banker_placement
        {
            self.last_message = Some("Coloca al banquero antes de continuar.".to_owned());
            return;
        }
        if matches!(
            self.current_turn_state(),
            Some(TurnState::Attack(AttackState::Occupying { .. }))
        ) {
            self.last_message = Some("Confirma la ocupación antes de continuar.".to_owned());
            return;
        }
        if matches!(
            self.current_turn_state(),
            Some(TurnState::Reinforce(ReinforceState::Confirming { .. }))
        ) {
            self.last_message = Some("Confirma el refuerzo antes de continuar.".to_owned());
            return;
        }

        self.pending_build = None;
        self.last_message = None;
        self.selected_village = None;
        self.show_village_menu = None;

        let transition = self.state.next_state(self.players);
        self.apply_transition(transition);
    }

    /// Fuerza el fin del turno actual y pasa el control al siguiente jugador,
    /// limpiando cualquier acción pendiente (construcción, combate, etc.).
    pub fn next_turn(&mut self) {
        if self.is_game_over() {
            return;
        }

        self.pending_build = None;
        self.last_message = None;
        self.selected_village = None;
        self.show_village_menu = None;
        let transition = self.state.next_turn(self.players);
        self.apply_transition(transition);
    }

    fn apply_transition(&mut self, transition: StateTransition) {
        match transition {
            StateTransition::None => {}
            StateTransition::StartedPlaying { player_id } => {
                println!("Fase de colocación inicial terminada. Comienza la partida.");
                println!("Turno del jugador {}", player_id);
                self.dice = [0, 0];
                self.dice_rolled = false;
                self.world.reset_recruitment_for_player(player_id);
            }
            StateTransition::TurnChanged { player_id } => {
                self.dice = [0, 0];
                self.dice_rolled = false;
                println!("Turno del jugador {}", player_id);
                self.skip_defeated_players();
                self.world
                    .reset_recruitment_for_player(self.state.player_id());
            }
        }
    }

    fn skip_defeated_players(&mut self) {
        let mut checked_players = 0;
        while checked_players < self.players
            && !self.is_game_over()
            && !self.world.player_has_capital(self.state.player_id())
        {
            let transition = self.state.next_turn(self.players);
            if let StateTransition::TurnChanged { player_id } = transition {
                self.dice = [0, 0];
                self.dice_rolled = false;
                println!("Turno saltado. Siguiente jugador activo: {}", player_id);
            }
            checked_players += 1;
        }
    }

    fn handle_defeat_after_claim(
        &mut self,
        defeated_player: Option<usize>,
        conqueror_id: usize,
    ) -> bool {
        let Some(defeated_id) = defeated_player else {
            return false;
        };

        let defeated_name = self.player_name(defeated_id);
        let conqueror_name = self.player_name(conqueror_id);

        if let Some(winner_id) = self.world.sole_surviving_player() {
            self.winner_id = Some(winner_id);
            let winner_name = self.player_name(winner_id);
            self.last_message = Some(format!(
                "¡La capital de {defeated_name} ha caído! {winner_name} conquista Warxiom."
            ));
        } else {
            self.last_message = Some(format!(
                "¡La capital de {defeated_name} ha caído! {conqueror_name} hereda todas sus propiedades."
            ));
            self.skip_defeated_players();
        }

        true
    }

    fn emit_claim_events(&mut self, captured_villages: &[VillageType]) {
        if captured_villages.contains(&VillageType::CAPITAL) {
            self.pending_events.push(GameEvent::CapitalConquered);
        } else if captured_villages.contains(&VillageType::CITY) {
            self.pending_events.push(GameEvent::CityConquered);
        }
    }

    /// Lógica central de economía: Distribuye recursos a los jugadores basándose
    /// en el valor de los dados lanzados y la ubicación de sus poblados en el tablero.
    ///
    fn produce_resources_for_players(&mut self) {
        let dice_total = (self.dice[0] + self.dice[1]) as u32;
        let mut resources_to_add = Vec::new();
        let mut bank_resources_to_add = Vec::new();
        let mut banker_produced = false;

        for village in self.world.villages().values() {
            let amount = village.village_type.production_amount();

            //     let tiles = self.world.at_village_tiles(village);
            let producter_tiles = self
                .world
                .at_village_tiles(village)
                .into_iter()
                .flatten()
                .filter_map(|tile| {
                    let n = tile.number()?;
                    if n == dice_total && tile.kind().to_resource().is_some() {
                        Some(tile)
                    } else {
                        None
                    }
                });

            for tile in producter_tiles {
                let Some(resource) = tile.kind().to_resource() else {
                    continue;
                };
                let hex = tile.hex();
                if Some(hex) == self.banker_hex {
                    banker_produced = true;
                    bank_resources_to_add.push((resource, amount));
                } else {
                    if self
                        .world
                        .nation_by_id(village.owner_id)
                        .has_territory(&hex)
                    {
                        resources_to_add.push((village.owner_id, resource, amount));
                    }
                }
            }
        }

        if !banker_produced {
            if let Some((resource, number)) = self.banker_tile_resource_and_number() {
                if number == dice_total {
                    bank_resources_to_add.push((resource, 1));
                }
            }
        }

        for (resource, amount) in bank_resources_to_add {
            match self.bank.deposit(resource, amount) {
                Ok(()) => {
                    self.last_message = Some(format!(
                        "El banquero obtiene {} {} para el banco.",
                        amount,
                        resource.name()
                    ));
                    println!(
                        "El banco recibe recurso {} , cantidad: {}",
                        resource as u32, amount
                    );
                }
                Err(error) => {
                    self.last_message = Some(error);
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

    pub fn bank(&self) -> &Bank {
        &self.bank
    }

    pub fn bank_resource(&self, resource: Resource) -> u32 {
        self.bank.get_resource(resource)
    }

    pub fn withdraw_bank_resource(
        &mut self,
        resource: Resource,
        amount: u32,
    ) -> Result<(), String> {
        self.bank.withdraw(resource, amount)
    }

    pub fn return_resource_to_bank(
        &mut self,
        resource: Resource,
        amount: u32,
    ) -> Result<(), String> {
        self.bank.deposit(resource, amount)
    }

    pub fn transfer_bank_to_current_player(
        &mut self,
        resource: Resource,
        amount: u32,
    ) -> Result<(), String> {
        let player_id = self.state.player_id();
        let (bank, world) = (&mut self.bank, &mut self.world);
        let nation = world
            .nation_by_id_mut_opt(player_id)
            .ok_or_else(|| format!("No existe el jugador actual {}.", player_id + 1))?;

        bank.transfer_to_nation(nation, resource, amount)
    }

    pub fn transfer_current_player_to_bank(
        &mut self,
        resource: Resource,
        amount: u32,
    ) -> Result<(), String> {
        let player_id = self.state.player_id();
        let (bank, world) = (&mut self.bank, &mut self.world);
        let nation = world
            .nation_by_id_mut_opt(player_id)
            .ok_or_else(|| format!("No existe el jugador actual {}.", player_id + 1))?;

        bank.transfer_from_nation(nation, resource, amount)
    }

    pub fn nations(&self) -> &Vec<Nation> {
        self.world.nations()
    }

    pub fn selected_hex(&self) -> Option<Hex> {
        self.selected_hex
    }

    pub fn banker_hex(&self) -> Option<Hex> {
        self.banker_hex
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

    pub fn is_game_over(&self) -> bool {
        self.winner_id.is_some()
    }

    pub fn winner_name(&self) -> Option<String> {
        self.winner_id.map(|winner_id| self.player_name(winner_id))
    }

    pub fn dice(&self) -> [u8; 2] {
        self.dice
    }

    pub fn dice_rolled(&self) -> bool {
        self.dice_rolled
    }

    pub fn pending_build(&self) -> Option<BuildKind> {
        self.pending_build
    }

    pub fn pending_recruitment_status(&self) -> Option<(u32, u32)> {
        if self.pending_build != Some(BuildKind::Soldier) {
            return None;
        }

        let hex = self.selected_hex?;
        let max = self
            .world
            .available_recruitment_from_hex(self.state.player_id(), hex);
        let current = if max == 0 {
            0
        } else {
            self.pending_recruitment_amount.clamp(1, max)
        };

        Some((current, max))
    }

    pub fn clamp_pending_recruitment_to_current_hex(&mut self) {
        let Some((current, _)) = self.pending_recruitment_status() else {
            return;
        };

        self.pending_recruitment_amount = current.max(1);
    }

    pub fn adjust_pending_recruitment(&mut self, delta: i32) {
        if self.pending_build != Some(BuildKind::Soldier) {
            return;
        }

        let max = self
            .selected_hex
            .map(|hex| {
                self.world
                    .available_recruitment_from_hex(self.state.player_id(), hex)
            })
            .unwrap_or(0);

        if max == 0 {
            self.pending_recruitment_amount = 1;
            return;
        }

        let next = if delta >= 0 {
            self.pending_recruitment_amount
                .saturating_add(delta.unsigned_abs())
        } else {
            self.pending_recruitment_amount
                .saturating_sub(delta.unsigned_abs())
        };
        self.pending_recruitment_amount = next.clamp(1, max);
    }

    pub fn selected_village(&self) -> Option<GridVertex> {
        self.selected_village
    }

    pub fn can_show_village_menu(&self) -> bool {
        let Some(vertex) = self.selected_village else {
            return false;
        };

        self.can_select_village(vertex)
    }

    pub fn selected_village_hexes(&self) -> Option<[Hex; 3]> {
        if self.can_show_village_menu() {
            self.selected_village.map(|vertex| vertex.coordinates())
        } else {
            None
        }
    }

    pub fn selected_village_type(&self) -> Option<VillageType> {
        let vertex = self.selected_village?;
        self.world
            .village_at_vertex(vertex)
            .map(|village| village.village_type)
    }

    pub fn selected_village_recruitment_limit(&self) -> Option<u32> {
        let vertex = self.selected_village?;
        let player_id = self.state.player_id();
        vertex
            .coordinates()
            .iter()
            .map(|hex| self.world.available_recruitment_from_hex(player_id, *hex))
            .max()
    }

    pub fn selected_village_upgrade_cost(&self) -> Option<BuildCost> {
        let vertex = self.selected_village?;
        let player_id = self.state.player_id();
        self.world
            .can_upgrade_village(player_id, vertex)
            .then_some(VillageType::CITY.cost())
    }

    pub fn selected_village_recruitment_cost(&self, amount: u32) -> Option<BuildCost> {
        self.selected_village_recruitment_limit()
            .filter(|limit| amount > 0 && amount <= *limit)
            .map(|_| Self::scale_cost(BuildKind::Soldier.cost(), amount))
    }

    pub fn can_recruit_selected_village(&self, amount: u32) -> bool {
        let Some(vertex) = self.selected_village else {
            return false;
        };
        let Some(cost) = self.selected_village_recruitment_cost(amount) else {
            return false;
        };
        let player_id = self.state.player_id();
        let Some(village) = self.world.village_at_vertex(vertex) else {
            return false;
        };
        let max_recruitment = vertex
            .coordinates()
            .iter()
            .map(|hex| self.world.available_recruitment_from_hex(player_id, *hex))
            .max()
            .unwrap_or(0);
        //las reglas para determinar si se puede reclutar es que se esté comunicado con carreteras con otras villas
        self.current_turn_state() == Some(TurnState::BuildAndRecruit)
            && amount > 0
            && amount <= max_recruitment //No se puede superar el máximo de reclutamiento
            && village.owner_id == player_id
            && self
                .current_player()
                .map_or(false, |nation| nation.can_afford(cost))
            && vertex
                .coordinates()
                .iter()
                .any(|hex| self.world.can_recruit_soldier(player_id, hex))
    }

    pub fn recruit_selected_village(&mut self, amount: u32) -> bool {
        if !self.can_recruit_selected_village(amount) {
            self.last_message = Some("No se puede reclutar desde ese edificio.".to_owned());
            return false;
        }

        let Some(vertex) = self.selected_village else {
            return false;
        };
        let Some(cost) = self.selected_village_recruitment_cost(amount) else {
            return false;
        };
        let player_id = self.state.player_id();
        let Some(target_hex) = vertex
            .coordinates()
            .iter()
            .copied()
            .find(|hex| self.world.available_recruitment_from_hex(player_id, *hex) >= amount)
        else {
            self.last_message = Some("No hay territorio válido para reclutar.".to_owned());
            return false;
        };

        if !self.pay_current_player(cost) {
            self.last_message = Some("Recursos insuficientes para reclutar.".to_owned());
            return false;
        }

        let consumed = self
            .world
            .consume_recruitment_from_hex(player_id, target_hex, amount);
        if consumed == 0 {
            self.last_message = Some("No queda reclutamiento disponible.".to_owned());
            return false;
        }

        if self
            .world
            .nation_by_id_mut(player_id)
            .add_soldiers(&target_hex, consumed)
        {
            self.last_message = Some(format!("Has reclutado {} soldado(s).", consumed));
            true
        } else {
            false
        }
    }

    pub fn can_upgrade_selected_village(&self) -> bool {
        let Some(vertex) = self.selected_village else {
            return false;
        };

        let player_id = self.state.player_id();
        self.current_turn_state() == Some(TurnState::BuildAndRecruit)
            && self.world.can_upgrade_village(player_id, vertex)
            && self
                .current_player()
                .map_or(false, |nation| nation.can_afford(VillageType::CITY.cost()))
    }

    pub fn upgrade_selected_village(&mut self) -> bool {
        if !self.can_upgrade_selected_village() {
            self.last_message = Some("No se puede mejorar ese edificio.".to_owned());
            return false;
        }

        let Some(vertex) = self.selected_village else {
            return false;
        };
        let player_id = self.state.player_id();

        if !self.pay_current_player(VillageType::CITY.cost()) {
            self.last_message = Some("Recursos insuficientes para mejorar.".to_owned());
            return false;
        }

        if self.world.upgrade_village(player_id, vertex) {
            self.last_message = Some("Poblado mejorado a ciudad.".to_owned());
            true
        } else {
            false
        }
    }

    pub fn read_message(&self) -> Option<String> {
        if let Some(message) = &self.last_message {
            return Some(message.clone());
        }

        if let Some(winner_name) = self.winner_name() {
            return Some(format!(
                "Victoria total: {winner_name} ha conquistado todas las capitales."
            ));
        }

        let player_id = self.state.player_id();
        let player_name = self.player_name(player_id);
        Some(self.state.message(&player_name))
    }

    /// Lanza los dos dados al inicio del turno de un jugador.
    /// Si sale 7, desencadena el evento del banquero. En caso contrario, produce recursos.
    pub fn roll_dice(&mut self) {
        if self.is_game_over() {
            return;
        }

        if self.current_turn_state() != Some(TurnState::RollDice) {
            println!("Tirada de dados ignorada");
            return;
        }
        if self.dice_rolled {
            println!("Los dados ya se lanzaron en esta fase");
            return;
        }

        self.dice[0] = gen_range(1, 7) as u8;
        self.dice[1] = gen_range(1, 7) as u8;
        self.dice_rolled = true;
        println!("Dados lanzados: {} y {}", self.dice[0], self.dice[1]);
        if self.dice[0] + self.dice[1] == 7 {
            println!("Banco activado!!");
            self.state.enter_bank_colocation();
            self.pending_banker_placement = true;
            self.last_message = Some("Ha salido un 7. Coloca al banquero.".to_owned());
            return;
        }

        self.produce_resources_for_players();
        let transition = self.state.next_state(self.players);
        self.apply_transition(transition);
    }

    pub fn can_start_purchase(&self, build: BuildKind) -> bool {
        self.current_turn_state() == Some(TurnState::BuildAndRecruit)
            && self
                .current_player()
                .map_or(false, |nation| nation.can_afford(build.cost()))
    }

    pub fn can_trade_with_bank(&self) -> bool {
        self.current_turn_state()
            .map_or(false, TurnState::allows_bank_trade)
            && self.current_player().is_some()
        //&& self.world.player_has_port(self.state.player_id())
    }

    pub fn can_trade_with_bank_resources(
        &self,
        give_resource: Resource,
        receive_resource: Resource,
    ) -> bool {
        self.validate_trade_with_bank(give_resource, receive_resource)
            .is_ok()
    }

    pub fn bank_trade_error(
        &self,
        give_resource: Resource,
        receive_resource: Resource,
    ) -> Option<String> {
        self.validate_trade_with_bank(give_resource, receive_resource)
            .err()
    }

    /// Ejecuta una transacción comercial con el banco.
    /// Retira los recursos del jugador y le entrega los solicitados según la tasa de cambio vigente.
    pub fn trade_with_bank(
        &mut self,
        give_resource: Resource,
        receive_resource: Resource,
    ) -> Result<(), String> {
        if let Err(error) = self.validate_trade_with_bank(give_resource, receive_resource) {
            self.last_message = Some(error.clone());
            return Err(error);
        }

        let player_id = self.state.player_id();
        let has_port = self.world.player_has_port(player_id);
        let (bank, world) = (&mut self.bank, &mut self.world);
        let nation = world
            .nation_by_id_mut_opt(player_id)
            .ok_or_else(|| format!("No existe el jugador actual {}.", player_id + 1))?;

        let result = bank.exchange_with_market(nation, give_resource, receive_resource, has_port);
        match result {
            Ok((give_amount, receive_amount)) => {
                let message = format!(
                    "Has comerciado {} {} por {} {} con el banco.",
                    give_amount,
                    give_resource.name(),
                    receive_amount,
                    receive_resource.name()
                );
                self.last_message = Some(message);
                Ok(())
            }
            Err(error) => {
                self.last_message = Some(error.clone());
                Err(error)
            }
        }
    }

    pub fn bank_market_price(&self, resource: Resource) -> Option<(u32, u32)> {
        self.bank.market_price(resource)
    }

    pub fn bank_trade_price(
        &self,
        give_resource: Resource,
        receive_resource: Resource,
    ) -> Option<(u32, u32)> {
        let player_id = self.state.player_id();
        self.bank
            .market_exchange_quote(
                give_resource,
                receive_resource,
                self.world.player_has_port(player_id),
            )
            .ok()
    }

    pub fn start_purchase(&mut self, build: BuildKind) -> bool {
        if !self.can_start_purchase(build) {
            return false;
        }

        self.pending_build = Some(build);
        if build == BuildKind::Soldier {
            self.pending_recruitment_amount = 1;
        }
        self.last_message = None;
        true
    }

    pub fn can_place_pending_at_current_target(&self) -> bool {
        let Some(hex) = self.selected_hex else {
            return false;
        };

        self.can_place_pending_at(hex, self.hovered_vertex, self.hovered_edge)
    }

    /// Punto de entrada general para procesar clicks en el mapa.
    /// Delega la acción dependiendo del estado actual del turno (colocar banquero, atacar, reforzar, construir, etc.)
    pub fn click_map(&mut self, hex: Hex, vertex: Option<GridVertex>, edge: Option<GridEdge>) {
        if self.is_game_over() {
            return;
        }

        if self.current_turn_state() == Some(TurnState::BankColocation) {
            self.place_banker(hex);
            return;
        }

        if self.pending_build.is_some() {
            self.try_place_pending(hex, vertex, edge);
            return;
        }

        if let Some(v) = vertex {
            if self.current_turn_state() == Some(TurnState::BuildAndRecruit) {
                self.click_village(v);
                return;
            }

            self.clear_selected_village();
        } else {
            self.clear_selected_village();
        }

        if matches!(self.current_turn_state(), Some(TurnState::Attack(_))) {
            self.click_attack_hex(hex);
            return;
        }

        if matches!(self.current_turn_state(), Some(TurnState::Reinforce(_))) {
            self.click_reinforce_hex(hex);
            return;
        }

        if let Some(vertex) = vertex {
            self.click_vertex(vertex);
        } else if let Some(edge) = edge {
            self.click_edge(edge);
        }
    }

    fn click_village(&mut self, vertex: GridVertex) {
        if !self.can_select_village(vertex) {
            self.clear_selected_village();
            return;
        }

        self.selected_village = Some(vertex);
        self.show_village_menu = Some(vertex);
        if self
            .world
            .can_upgrade_village(self.state.player_id(), vertex)
        {
            self.last_message = Some("Puedes mejorar este poblado a ciudad.".to_owned());
        } else {
            self.last_message = Some("Edificio seleccionado.".to_owned());
        }
    }

    fn can_select_village(&self, vertex: GridVertex) -> bool {
        let Some(village) = self.world.village_at_vertex(vertex) else {
            return false;
        };

        self.current_turn_state() == Some(TurnState::BuildAndRecruit)
            && village.owner_id == self.state.player_id()
    }

    fn clear_selected_village(&mut self) {
        self.selected_village = None;
        self.show_village_menu = None;
    }

    /// Intenta colocar un elemento de construcción (poblado, carretera o soldado)
    /// en la posición seleccionada, cobrando el coste correspondiente al jugador.
    fn try_place_pending(
        &mut self,
        hex: Hex,
        vertex: Option<GridVertex>,
        edge: Option<GridEdge>,
    ) -> bool {
        let Some(build) = self.pending_build else {
            return false;
        };
        let player_id = self.state.player_id();

        if !self.can_place_pending_at(hex, vertex, edge) {
            return false;
        }

        match build.target() {
            BuildTarget::Edge => {
                let Some(edge) = edge else {
                    return false;
                };
                if !self.pay_current_player(build.cost()) {
                    self.pending_build = None;
                    return false;
                }
                self.world.add_road(player_id, edge);
            }
            BuildTarget::Vertex => {
                let Some(vertex) = vertex else {
                    return false;
                };
                if !self.pay_current_player(build.cost()) {
                    self.pending_build = None;
                    return false;
                }
                self.world
                    .add_village(player_id, vertex, VillageType::VILLAGE);
            }
            BuildTarget::Hex => {
                let Some((amount, _max)) = self.pending_recruitment_status() else {
                    return false;
                };
                if amount == 0 {
                    return false;
                }

                let cost = Self::scale_cost(BuildKind::Soldier.cost(), amount);
                if !self.pay_current_player(cost) {
                    self.pending_build = None;
                    return false;
                }

                let consumed = self
                    .world
                    .consume_recruitment_from_hex(player_id, hex, amount);
                if consumed == 0 {
                    return false;
                }

                self.world
                    .nation_by_id_mut(player_id)
                    .add_soldiers(&hex, consumed);
                self.last_message = Some(format!("Has reclutado {} soldado(s).", consumed));
            }
        }

        if build != BuildKind::Soldier {
            self.pending_build = None;
        }
        true
    }
    fn can_place_pending_at(
        &self,
        hex: Hex,
        vertex: Option<GridVertex>,
        edge: Option<GridEdge>,
    ) -> bool {
        let Some(build) = self.pending_build else {
            return false;
        };
        if self.current_turn_state() != Some(TurnState::BuildAndRecruit) {
            return false;
        }

        let player_id = self.state.player_id();
        match build.target() {
            BuildTarget::Edge => edge
                .map(|edge| {
                    self.world
                        .can_place_road(player_id, edge.vertices()[0], edge)
                })
                .unwrap_or(false),
            BuildTarget::Vertex => vertex
                .map(|vertex| self.world.can_place_village(player_id, vertex))
                .unwrap_or(false),
            BuildTarget::Hex => {
                let Some((amount, max)) = self.pending_recruitment_status() else {
                    return false;
                };

                amount > 0
                    && amount <= max
                    && self.world.can_recruit_soldier(player_id, &hex)
                    && self.current_player().map_or(false, |nation| {
                        nation.can_afford(Self::scale_cost(BuildKind::Soldier.cost(), amount))
                    })
            }
        }
    }

    fn current_player(&self) -> Option<&Nation> {
        self.world.nation_by_id_opt(self.state.player_id())
    }

    /// Coloca al banquero en un hexágono especificado, siempre que sea tierra firme.
    /// Ocurre cuando se saca un 7 en los dados.
    fn place_banker(&mut self, hex: Hex) -> bool {
        if !self.pending_banker_placement {
            return false;
        }

        if !self.can_place_banker_at(hex) {
            self.last_message =
                Some("El banquero debe colocarse en una casilla de tierra.".to_owned());
            return false;
        }

        self.banker_hex = Some(hex);
        self.pending_banker_placement = false;
        self.last_message = Some(format!("Banquero colocado en [{}, {}].", hex.x, hex.y));
        let transition = self.state.next_state(self.players);
        self.apply_transition(transition);
        true
    }

    fn can_place_banker_at(&self, hex: Hex) -> bool {
        self.world
            .tile_at(hex)
            .map_or(false, |tile| !tile.is_water())
    }

    fn initial_banker_hex(world: &World) -> Option<Hex> {
        world
            .tiles()
            .values()
            .filter(|tile| !tile.is_water() && tile.owner().is_none())
            .max_by_key(|tile| {
                let gold_priority = (tile.kind() == TerrainType::GoldMine) as u32;
                (gold_priority, tile.number().unwrap_or(0))
            })
            .map(|tile| tile.hex())
    }

    fn banker_tile_resource_and_number(&self) -> Option<(Resource, u32)> {
        let hex = self.banker_hex?;
        let tile = self.world.tile_at(hex)?;
        Some((tile.kind().to_resource()?, tile.number()?))
    }

    fn validate_trade_with_bank(
        &self,
        give_resource: Resource,
        receive_resource: Resource,
    ) -> Result<(), String> {
        if !self.can_trade_with_bank() {
            return Err("No se puede comerciar con el banco en esta fase.".to_owned());
        }

        let player_id = self.state.player_id();
        let nation = self
            .world
            .nation_by_id_opt(player_id)
            .ok_or_else(|| format!("No existe el jugador actual {}.", player_id + 1))?;

        let (give_amount, receive_amount) = self.bank.market_exchange_quote(
            give_resource,
            receive_resource,
            self.world.player_has_port(player_id),
        )?;

        self.bank.can_exchange_with_nation(
            nation,
            give_resource,
            receive_resource,
            give_amount,
            receive_amount,
        )
    }

    fn pay_current_player(&mut self, cost: BuildCost) -> bool {
        let player_id = self.state.player_id();
        self.world.nation_by_id_mut(player_id).try_pay(cost)
    }

    fn scale_cost(cost: BuildCost, amount: u32) -> BuildCost {
        cost.map(|resource_cost| resource_cost.saturating_mul(amount))
    }

    fn player_name(&self, player_id: usize) -> String {
        self.world
            .nations()
            .get(player_id)
            .map(|nation| nation.name.clone())
            .unwrap_or_else(|| format!("Jugador {}", player_id + 1))
    }
}
