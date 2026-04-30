use crate::core::banker::Bank;
use crate::core::builds::{BuildCost, BuildKind, BuildTarget, VillageType};
use crate::core::constants::Resource;
use crate::core::nation::Nation;
pub use crate::core::state::TurnState;
use crate::core::state::{AttackState, CombatRound, ReinforceState, State, StateTransition};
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
    show_village_menu: Option<GridVertex>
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
            show_village_menu: None  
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
            }
            StateTransition::TurnChanged { player_id } => {
                self.dice = [0, 0];
                self.dice_rolled = false;
                println!("Turno del jugador {}", player_id);
            }
        }
    }

    /// Lógica central de economía: Distribuye recursos a los jugadores basándose
    /// en el valor de los dados lanzados y la ubicación de sus poblados en el tablero.
    /// 
    fn produce_resources_for_players(&mut self , player_id: usize){
      
        let dice_total = (self.dice[0] + self.dice[1]) as u32;
        let mut resources_to_add = Vec::new();
        let mut bank_resources_to_add = Vec::new();
        let mut banker_produced = false;

        for village in self.world.villages().values() {
            let owner = self.world.nation_by_id(village.owner_id);
            let amount = village.village_type.production_amount();

       //     let tiles = self.world.at_village_tiles(village);
            let producter_tiles = self.world.at_village_tiles(village)
                .into_iter()
                .flatten()
                .filter_map(|tile|{
                    let n = tile.number()?; 
                    if n == dice_total && tile.kind().to_resource().is_some(){
                        Some(tile)
                    }else{
                        None
                    }
                });
            
            
            for tile in producter_tiles{
                let resource = tile.kind();
                let hex = tile.hex();
                if Some(hex) == self.banker_hex {
                    banker_produced = true;
                    bank_resources_to_add.push((resource, amount));
                } else {
                    if self.world.nation_by_id(village.owner_id).has_territory(&hex){
                        resources_to_add.push((village.owner_id, resource, amount));

                    }
                }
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
                if let (Some(resource), Some(number)) = (tile.kind().to_resource(), tile.number())
                && self.world.nation_by_id(player_id).has_territory(&tile.hex())
                 {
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
        self.selected_village_type()
            .map(|village_type| village_type.recruitment_limit())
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
        let Some(limit) = self.selected_village_recruitment_limit() else {
            return false;
        };
        let Some(cost) = self.selected_village_recruitment_cost(amount) else {
            return false;
        };
        let player_id = self.state.player_id();
        let Some(village) = self.world.village_at_vertex(vertex) else {
            return false;
        };

        self.current_turn_state() == Some(TurnState::BuildAndRecruit)
            && amount > 0
            && amount <= limit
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
            .find(|hex| self.world.can_recruit_soldier(player_id, hex))
        else {
            self.last_message = Some("No hay territorio válido para reclutar.".to_owned());
            return false;
        };

        if !self.pay_current_player(cost) {
            self.last_message = Some("Recursos insuficientes para reclutar.".to_owned());
            return false;
        }

        if self
            .world
            .nation_by_id_mut(player_id)
            .add_soldiers(&target_hex, amount)
        {
            self.last_message = Some(format!("Has reclutado {} soldado(s).", amount));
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

    pub fn attack_source(&self) -> Option<Hex> {
        match self.state.attack_state()? {
            AttackState::SelectingTarget { source } => Some(source),
            AttackState::CombatResolved { combat } => Some(combat.from),
            AttackState::Occupying { from, .. } => Some(from),
            AttackState::SelectingSource => None,
        }
    }

    pub fn attack_arrows(&self) -> Vec<AttackArrow> {
        let Some(AttackState::SelectingTarget { source }) = self.state.attack_state() else {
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
        match self.state.attack_state()? {
            AttackState::CombatResolved { combat } => Some(combat),
            AttackState::Occupying { combat, .. } => Some(combat),
            _ => None,
        }
    }

    pub fn occupation_target(&self) -> Option<Hex> {
        match self.state.attack_state()? {
            AttackState::Occupying { to, .. } => Some(to),
            _ => None,
        }
    }

    pub fn occupation_limits(&self) -> Option<(u32, u32)> {
        match self.state.attack_state()? {
            AttackState::Occupying { min, max, .. } => Some((min, max)),
            _ => None,
        }
    }

    pub fn occupation_amount(&self) -> u32 {
        match self.state.attack_state() {
            Some(AttackState::Occupying { amount, .. }) => amount,
            _ => 0,
        }
    }

    pub fn set_occupation_amount(&mut self, amount: u32) {
        let Some(AttackState::Occupying {
            from,
            to,
            min,
            max,
            combat,
            ..
        }) = self.state.attack_state()
        else {
            return;
        };

        self.state.set_attack_state(AttackState::Occupying {
            from,
            to,
            min,
            max,
            amount: amount.clamp(min, max),
            combat,
        });
    }

    pub fn can_confirm_occupation(&self) -> bool {
        matches!(
            self.state.attack_state(),
            Some(AttackState::Occupying { min, max, amount, .. }) if amount >= min && amount <= max
        )
    }

    pub fn confirm_occupation(&mut self) -> bool {
        let Some(AttackState::Occupying {
            from,
            to,
            amount,
            mut combat,
            ..
        }) = self.state.attack_state()
        else {
            return false;
        };

        let player_id = self.state.player_id();
        if self.world.move_player_soldiers(player_id, from, to, amount) {
            combat.moved_soldiers = amount;
            self.state
                .set_attack_state(AttackState::CombatResolved { combat });
            self.last_message = Some(format!(
                "Ocupación completada: {} soldado(s) movidos.",
                amount
            ));
            true
        } else {
            self.last_message = Some("No se pudo completar la ocupación.".to_owned());
            false
        }
    }

    pub fn reinforce_source(&self) -> Option<Hex> {
        match self.state.reinforce_state()? {
            ReinforceState::SelectingTarget { source }
            | ReinforceState::Confirming { source, .. }
            | ReinforceState::Done { source, .. } => Some(source),
            ReinforceState::SelectingSource => None,
        }
    }

    pub fn reinforce_target(&self) -> Option<Hex> {
        match self.state.reinforce_state()? {
            ReinforceState::Confirming { target, .. }
            | ReinforceState::Done { target, .. } => Some(target),
            _ => None,
        }
    }

    pub fn reinforce_limit(&self) -> u32 {
        match self.state.reinforce_state() {
            Some(ReinforceState::Confirming { max, .. }) => max,
            Some(ReinforceState::SelectingTarget { source })
            | Some(ReinforceState::Done { source, .. }) => self
                .current_player()
                .map_or(0, |nation| nation.soldiers_in(source).saturating_sub(1)),
            _ => 0,
        }
    }

    pub fn set_reinforce_number(&mut self, number: u32) {
        if let Some(ReinforceState::Confirming {
            source,
            target,
            max,
            ..
        }) = self.state.reinforce_state()
        {
            let amount = number.clamp(1, max.max(1));
            self.state.set_reinforce_state(ReinforceState::Confirming {
                source,
                target,
                amount,
                max,
            });
        }
    }

    pub fn reinforce_number(&self) -> u32 {
        match self.state.reinforce_state() {
            Some(ReinforceState::Confirming { amount, .. })
            | Some(ReinforceState::Done { amount, .. }) => amount,
            _ => 0,
        }
    }

    pub fn reinforcement_targets(&self) -> Vec<Hex> {
        let Some(source) = self.reinforce_source() else {
            return Vec::new();
        };

        self.world
            .reinforcement_targets_from(self.state.player_id(), source)
    }

    pub fn can_confirm_reinforcement(&self) -> bool {
        matches!(
            self.state.reinforce_state(),
            Some(ReinforceState::Confirming { amount, max, .. }) if amount > 0 && amount <= max
        )
    }

    pub fn confirm_reinforcement(&mut self) -> bool {
        let Some(ReinforceState::Confirming {
            source,
            target,
            amount,
            ..
        }) = self.state.reinforce_state()
        else {
            self.last_message = Some("Selecciona origen y destino antes de confirmar.".to_owned());
            return false;
        };

        let player_id = self.state.player_id();
        if self
            .world
            .move_player_soldiers(player_id, source, target, amount)
        {
            self.state.set_reinforce_state(ReinforceState::Done {
                source,
                target,
                amount,
            });
            self.last_message = Some(format!("Refuerzo realizado: {} soldado(s) movidos.", amount));
            true
        } else {
            self.last_message = Some("No se pudo mover el refuerzo.".to_owned());
            false
        }
    }

    pub fn read_message(&self) -> Option<String> {
        if let Some(message) = &self.last_message {
            return Some(message.clone());
        }

        let player_id = self.state.player_id();
        let player_name = self.player_name(player_id);
        Some(self.state.message(&player_name))
    }

    /// Lanza los dos dados al inicio del turno de un jugador.
    /// Si sale 7, desencadena el evento del banquero. En caso contrario, produce recursos.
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

    /// Maneja la lógica de selección de territorios durante la fase de ataque.
    /// Requiere seleccionar primero un origen propio y luego un destino enemigo/neutral válido.
    fn click_attack_hex(&mut self, hex: Hex) -> bool {
        let player_id = self.state.player_id();

        let Some(attack_state) = self.state.attack_state() else {
            return false;
        };

        match attack_state {
            AttackState::SelectingSource | AttackState::CombatResolved { .. } => {
                if self.world.can_attack_from(player_id, hex) {
                    self.state
                        .set_attack_state(AttackState::SelectingTarget { source: hex });
                    self.last_message =
                        Some("Elige un territorio adyacente para atacar.".to_owned());
                    true
                } else {
                    self.last_message = Some(
                        "Elige un territorio propio con al menos 2 soldados.".to_owned(),
                    );
                    false
                }
            }
            AttackState::SelectingTarget { source } => {
                if source == hex {
                    self.state.set_attack_state(AttackState::SelectingSource);
                    self.last_message = Some("Ataque cancelado.".to_owned());
                    return true;
                }

                if !self.world.can_attack_target(player_id, source, hex) {
                    self.last_message = Some("Ese territorio no se puede atacar desde ahí.".to_owned());
                    return false;
                }

                if self.world.target_requires_combat(player_id, hex) {
                    self.resolve_combat(source, hex)
                } else if self.start_occupation_without_combat(source, hex) {
                    true
                } else {
                    self.last_message = Some("No se pudo ocupar el territorio.".to_owned());
                    false
                }
            }
            AttackState::Occupying { .. } => {
                self.last_message = Some("Completa la ocupación antes de atacar de nuevo.".to_owned());
                false
            }
        }
    }

    fn start_occupation_without_combat(&mut self, source: Hex, target: Hex) -> bool {
        let attacker_id = self.state.player_id();
        if self.world.soldiers_at(target) > 0
            || self.world.player_soldiers_at(attacker_id, source) <= 1
        {
            return false;
        }

        if !self.world.claim_territory(attacker_id, target) {
            return false;
        }

        let max = self
            .world
            .player_soldiers_at(attacker_id, source)
            .saturating_sub(1);
        let min = 1.min(max);
        let combat = CombatRound {
            attacker_id,
            defender_id: None,
            from: source,
            to: target,
            attack_dice: [None; 3],
            defense_dice: [None; 2],
            attacker_losses: 0,
            defender_losses: 0,
            conquered: true,
            moved_soldiers: 0,
        };

        self.state.set_attack_state(AttackState::Occupying {
            from: source,
            to: target,
            min,
            max,
            amount: min,
            combat,
        });
        self.last_message =
            Some("Territorio conquistado; elige tropas para ocupar.".to_owned());
        true
    }

    /// Resuelve un combate entre dos territorios contiguos calculando tiradas de dados 
    /// (hasta 3 de ataque y 2 de defensa) y aplicando bajas o conquistas.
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

        let conquered =
            self.world.player_soldiers_at(defender_id, target) == 0
                && self.world.player_soldiers_at(attacker_id, source) > 1;
        if conquered {
            self.world.claim_territory(attacker_id, target);
        }

        let mut attack_dice = [None; 3];
        for (index, roll) in attack_rolls.into_iter().take(3).enumerate() {
            attack_dice[index] = Some(roll);
        }
        let mut defense_dice = [None; 2];
        for (index, roll) in defense_rolls.into_iter().take(2).enumerate() {
            defense_dice[index] = Some(roll);
        }

        let combat = CombatRound {
            attacker_id,
            defender_id: Some(defender_id),
            from: source,
            to: target,
            attack_dice,
            defense_dice,
            attacker_losses,
            defender_losses,
            conquered,
            moved_soldiers: 0,
        };

        if conquered {
            let max = self
                .world
                .player_soldiers_at(attacker_id, source)
                .saturating_sub(1);
            let min = 1.min(max);
            self.state.set_attack_state(AttackState::Occupying {
                from: source,
                to: target,
                min,
                max,
                amount: min,
                combat,
            });
        } else {
            self.state
                .set_attack_state(AttackState::CombatResolved { combat });
        }

        self.last_message = Some(if conquered {
            "Ataque resuelto. Territorio conquistado; elige tropas para ocupar.".to_owned()
        } else {
            format!(
                "Ataque resuelto. Pierde atacante: {}, defensor: {}.",
                attacker_losses, defender_losses
            )
        });
        true
    }

    /// Maneja la selección de territorios para mover tropas (refuerzos)
    /// entre casillas propias conectadas al final del turno.
    fn click_reinforce_hex(&mut self, hex: Hex) -> bool {
        let player_id = self.state.player_id();

        let Some(reinforce_state) = self.state.reinforce_state() else {
            return false;
        };

        match reinforce_state {
            ReinforceState::SelectingSource => {
                if self.world.tile_owner(hex) == Some(player_id)
                    && self.world.player_soldiers_at(player_id, hex) > 1
                {
                    self.state
                        .set_reinforce_state(ReinforceState::SelectingTarget { source: hex });
                    self.last_message =
                        Some("Elige un territorio comunicado para recibir soldados.".to_owned());
                    true
                } else {
                    self.last_message =
                        Some("Elige un territorio propio con al menos 2 soldados.".to_owned());
                    false
                }
            }
            ReinforceState::SelectingTarget { source } => {
                if source == hex {
                    self.state
                        .set_reinforce_state(ReinforceState::SelectingSource);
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

                let max = self
                    .world
                    .player_soldiers_at(player_id, source)
                    .saturating_sub(1);
                self.state
                    .set_reinforce_state(ReinforceState::Confirming {
                        source,
                        target: hex,
                        amount: 1,
                        max,
                    });
                self.last_message =
                    Some("Elige cuántos soldados mover y confirma el refuerzo.".to_owned());
                true
            }
            ReinforceState::Confirming { source, .. } => {
                if source == hex {
                    self.state
                        .set_reinforce_state(ReinforceState::SelectingTarget { source });
                    self.last_message = Some("Destino de refuerzo cancelado.".to_owned());
                    true
                } else {
                    self.last_message =
                        Some("Confirma el refuerzo actual o cancela seleccionando el origen.".to_owned());
                    false
                }
            }
            ReinforceState::Done { .. } => {
                self.last_message = Some("Ya realizaste el único refuerzo permitido.".to_owned());
                false
            }
        }
    }

    fn click_village(&mut self, vertex: GridVertex) {
        if !self.can_select_village(vertex) {
            self.clear_selected_village();
            return;
        }

        self.selected_village = Some(vertex);
        self.show_village_menu = Some(vertex);
        if self.world.can_upgrade_village(self.state.player_id(), vertex) {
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
