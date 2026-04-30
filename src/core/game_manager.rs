use crate::core::banker::Bank;
use crate::core::builds::{BuildCost, BuildKind, BuildTarget, VillageType};
use crate::core::constants::Resource;
use crate::core::nation::Nation;
pub use crate::core::state::TurnState;
use crate::core::state::{State, StateTransition};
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
pub struct CombatRound {
    pub attacker_id: usize,
    pub defender_id: Option<usize>,
    pub from: Hex,
    pub to: Hex,
    pub attack_dice: [Option<u8>; 3],
    pub defense_dice: [Option<u8>; 2],
    pub attacker_losses: u32,
    pub defender_losses: u32,
    pub conquered: bool,
}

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
    attack_source: Option<Hex>,
    last_combat: Option<CombatRound>,
    reinforce_source: Option<Hex>,
}

impl GameManager {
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
            attack_source: None,
            last_combat: None,
            reinforce_source: None,
        }
    }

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
        self.attack_source = None;
        self.last_combat = None;
        self.reinforce_source = None;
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
            self.selected_village = Some(vertex);
            let player_id = self.state.player_id();
            if self.world.can_upgrade_village(player_id, vertex) {
                self.last_message = Some("Puedes mejorar este poblado a ciudad.".to_owned());
            } else if let Some(village) = self.world.village_at_vertex(vertex) {
                self.last_message = Some(format!(
                    "Edificio de Jugador {} seleccionado.",
                    village.owner_id + 1
                ));
            }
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

        self.pending_build = None;
        self.last_message = None;
        self.selected_village = None;
        self.attack_source = None;
        self.last_combat = None;
        self.reinforce_source = None;
        let transition = self.state.next_state(self.players);
        self.apply_transition(transition);
    }

    pub fn next_turn(&mut self) {
        self.pending_build = None;
        self.last_message = None;
        self.selected_village = None;
        self.attack_source = None;
        self.last_combat = None;
        self.reinforce_source = None;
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
            }
            StateTransition::TurnChanged { player_id } => {
                self.dice = [0, 0];
                self.dice_rolled = false;
                println!("Turno del jugador {}", player_id);
            }
        }
    }

    fn produce_resources_for_player(&mut self, player_id: usize) {
        let dice_total = (self.dice[0] + self.dice[1]) as u32;
        let mut resources_to_add = Vec::new();
        let mut bank_resources_to_add = Vec::new();
        let mut banker_produced = false;

        for village in self.world.villages().values() {
            let village_tiles = self.world.at_village_tiles(village);
            for tile in village_tiles.into_iter().flatten() {
                if let (Some(resource), Some(number)) = (tile.kind().to_resource(), tile.number()) {
                    if number == dice_total {
                        let amount = village.village_type.production_amount();
                        if Some(tile.hex()) == self.banker_hex {
                            banker_produced = true;
                            bank_resources_to_add.push((resource, amount));
                        } else {
                            resources_to_add.push((village.owner_id, resource, amount));
                        }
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

    pub fn dice(&self) -> [u8; 2] {
        self.dice
    }

    pub fn dice_rolled(&self) -> bool {
        self.dice_rolled
    }

    pub fn pending_build(&self) -> Option<BuildKind> {
        self.pending_build
    }

    pub fn selected_village(&self) -> Option<GridVertex> {
        self.selected_village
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

    pub fn attack_source(&self) -> Option<Hex> {
        self.attack_source
    }

    pub fn attack_arrows(&self) -> Vec<AttackArrow> {
        let Some(source) = self.attack_source else {
            return Vec::new();
        };

        let player_id = self.state.player_id();
        self.world
            .attack_targets_from(player_id, source)
            .into_iter()
            .map(|to| AttackArrow {
                from: source,
                to,
                kind: if self.world.target_requires_combat(player_id, to) {
                    AttackArrowKind::Combat
                } else {
                    AttackArrowKind::Occupy
                },
            })
            .collect()
    }

    pub fn last_combat(&self) -> Option<CombatRound> {
        self.last_combat
    }

    pub fn reinforce_source(&self) -> Option<Hex> {
        self.reinforce_source
    }

    pub fn reinforcement_targets(&self) -> Vec<Hex> {
        let Some(source) = self.reinforce_source else {
            return Vec::new();
        };

        self.world
            .reinforcement_targets_from(self.state.player_id(), source)
    }

    pub fn read_message(&self) -> Option<String> {
        if let Some(message) = &self.last_message {
            return Some(message.clone());
        }

        let player_id = self.state.player_id();
        let player_name = self.player_name(player_id);
        Some(self.state.message(&player_name))
    }

    pub fn roll_dice(&mut self) {
        if self.current_turn_state() != Some(TurnState::RollDice) {
            println!("Tirada de dados ignorada");
            return;
        }
        if self.dice_rolled {
            println!("Los dados ya se lanzaron en esta fase");
            return;
        }

        let player_id = self.state.player_id();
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

        self.produce_resources_for_player(player_id);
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
        self.last_message = None;
        true
    }

    pub fn can_place_pending_at_current_target(&self) -> bool {
        let Some(hex) = self.selected_hex else {
            return false;
        };

        self.can_place_pending_at(hex, self.hovered_vertex, self.hovered_edge)
    }

    pub fn click_map(&mut self, hex: Hex, vertex: Option<GridVertex>, edge: Option<GridEdge>) {
        if self.current_turn_state() == Some(TurnState::BankColocation) {
            self.place_banker(hex);
            return;
        }

        if self.current_turn_state() == Some(TurnState::Attack) {
            self.click_attack_hex(hex);
            return;
        }

        if self.current_turn_state() == Some(TurnState::Reinforce) {
            self.click_reinforce_hex(hex);
            return;
        }

        if self.pending_build.is_some() {
            self.try_place_pending(hex, vertex, edge);
            return;
        }

        if let Some(vertex) = vertex {
            self.click_vertex(vertex);
        } else if let Some(edge) = edge {
            self.click_edge(edge);
        }
    }

    fn click_attack_hex(&mut self, hex: Hex) -> bool {
        let player_id = self.state.player_id();

        if self.world.can_attack_from(player_id, hex) {
            self.attack_source = Some(hex);
            self.last_message = Some("Elige un territorio adyacente para atacar.".to_owned());
            return true;
        }

        let Some(source) = self.attack_source else {
            self.last_message =
                Some("Elige primero un territorio propio con al menos 2 soldados.".to_owned());
            return false;
        };

        if !self.world.can_attack_target(player_id, source, hex) {
            self.last_message = Some("Ese territorio no se puede atacar desde ahí.".to_owned());
            return false;
        }

        if self.world.target_requires_combat(player_id, hex) {
            self.resolve_combat(source, hex)
        } else if self.world.capture_empty_target(player_id, source, hex) {
            self.last_combat = None;
            self.last_message = Some("Territorio ocupado moviendo 1 soldado.".to_owned());
            true
        } else {
            self.last_message = Some("No se pudo ocupar el territorio.".to_owned());
            false
        }
    }

    fn resolve_combat(&mut self, source: Hex, target: Hex) -> bool {
        let attacker_id = self.state.player_id();
        let Some(defender_id) = self.world.defender_player_at(target, attacker_id) else {
            self.last_message = Some("No hay defensor en ese territorio.".to_owned());
            return false;
        };

        let attack_count = self
            .world
            .player_soldiers_at(attacker_id, source)
            .saturating_sub(1)
            .min(3);
        let defense_count = self.world.player_soldiers_at(defender_id, target).min(2);

        if attack_count == 0 || defense_count == 0 {
            return false;
        }

        let mut attack_rolls: Vec<u8> = (0..attack_count).map(|_| gen_range(1, 7) as u8).collect();
        let mut defense_rolls: Vec<u8> =
            (0..defense_count).map(|_| gen_range(1, 7) as u8).collect();

        attack_rolls.sort_by(|a, b| b.cmp(a));
        defense_rolls.sort_by(|a, b| b.cmp(a));

        if self.world.defender_has_capital_at(defender_id, target) {
            if let Some(best_defense) = defense_rolls.first_mut() {
                *best_defense = best_defense.saturating_add(1);
            }
        }

        let comparisons = attack_rolls.len().min(defense_rolls.len());
        let mut attacker_losses = 0;
        let mut defender_losses = 0;
        for index in 0..comparisons {
            if attack_rolls[index] > defense_rolls[index] {
                defender_losses += 1;
            } else {
                attacker_losses += 1;
            }
        }

        if attacker_losses > 0 {
            self.world
                .remove_player_soldiers(attacker_id, source, attacker_losses);
        }
        if defender_losses > 0 {
            self.world
                .remove_player_soldiers(defender_id, target, defender_losses);
        }

        let mut conquered = false;
        if self.world.player_soldiers_at(defender_id, target) == 0
            && self.world.player_soldiers_at(attacker_id, source) > 1
        {
            self.world.claim_territory(attacker_id, target);
            conquered = self
                .world
                .move_player_soldiers(attacker_id, source, target, 1);
        }

        let mut attack_dice = [None; 3];
        for (index, roll) in attack_rolls.into_iter().take(3).enumerate() {
            attack_dice[index] = Some(roll);
        }
        let mut defense_dice = [None; 2];
        for (index, roll) in defense_rolls.into_iter().take(2).enumerate() {
            defense_dice[index] = Some(roll);
        }

        self.last_combat = Some(CombatRound {
            attacker_id,
            defender_id: Some(defender_id),
            from: source,
            to: target,
            attack_dice,
            defense_dice,
            attacker_losses,
            defender_losses,
            conquered,
        });

        self.last_message = Some(if conquered {
            "Ataque resuelto. Territorio conquistado.".to_owned()
        } else {
            format!(
                "Ataque resuelto. Pierde atacante: {}, defensor: {}.",
                attacker_losses, defender_losses
            )
        });
        true
    }

    fn click_reinforce_hex(&mut self, hex: Hex) -> bool {
        let player_id = self.state.player_id();

        if self.reinforce_source.is_none() {
            if self.world.tile_owner(hex) == Some(player_id)
                && self.world.player_soldiers_at(player_id, hex) > 1
            {
                self.reinforce_source = Some(hex);
                self.last_message =
                    Some("Elige un territorio comunicado para recibir 1 soldado.".to_owned());
                return true;
            }

            self.last_message =
                Some("Elige un territorio propio con al menos 2 soldados.".to_owned());
            return false;
        }

        let source = self.reinforce_source.unwrap();
        if source == hex {
            self.reinforce_source = None;
            self.last_message = Some("Refuerzo cancelado.".to_owned());
            return true;
        }

        if !self
            .world
            .reinforcement_targets_from(player_id, source)
            .contains(&hex)
        {
            self.last_message = Some("Ese territorio no está comunicado.".to_owned());
            return false;
        }

        if self.world.move_player_soldiers(player_id, source, hex, 1) {
            self.last_message = Some("Refuerzo realizado: 1 soldado movido.".to_owned());
            self.reinforce_source = None;
            true
        } else {
            self.last_message = Some("No se pudo mover el refuerzo.".to_owned());
            false
        }
    }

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

        if !self.pay_current_player(build.cost()) {
            self.pending_build = None;
            return false;
        }

        match build.target() {
            BuildTarget::Edge => {
                let Some(edge) = edge else {
                    return false;
                };
                self.world.add_road(player_id, edge);
            }
            BuildTarget::Vertex => {
                let Some(vertex) = vertex else {
                    return false;
                };
                self.world
                    .add_village(player_id, vertex, VillageType::VILLAGE);
            }
            BuildTarget::Hex => {
                self.world.nation_by_id_mut(player_id).add_soldiers(&hex, 1);
            }
        }

        self.pending_build = None;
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
            BuildTarget::Hex => self.world.can_recruit_soldier(player_id, &hex),
        }
    }

    fn current_player(&self) -> Option<&Nation> {
        self.world.nation_by_id_opt(self.state.player_id())
    }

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

        let (give_amount, receive_amount) = self
            .bank
            .market_exchange_quote(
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

    fn player_name(&self, player_id: usize) -> String {
        self.world
            .nations()
            .get(player_id)
            .map(|nation| nation.name.clone())
            .unwrap_or_else(|| format!("Jugador {}", player_id + 1))
    }
}
