use hexx::GridVertex;
use hexx::Hex;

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
    pub moved_soldiers: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackState {
    SelectingSource,
    SelectingTarget {
        source: Hex,
    },
    CombatResolved {
        combat: CombatRound,
    },
    Occupying {
        from: Hex,
        to: Hex,
        min: u32,
        max: u32,
        amount: u32,
        combat: CombatRound,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReinforceState {
    SelectingSource,
    SelectingTarget {
        source: Hex,
    },
    Confirming {
        source: Hex,
        target: Hex,
        amount: u32,
        max: u32,
    },
    Done {
        source: Hex,
        target: Hex,
        amount: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnState {
    RollDice,
    NegotiationAndTrade,
    BankColocation,
    BuildAndRecruit,
    Attack(AttackState),
    Reinforce(ReinforceState),
}

impl AttackState {
    pub fn label(self) -> &'static str {
        match self {
            Self::SelectingSource => "Ataque: origen",
            Self::SelectingTarget { .. } => "Ataque: objetivo",
            Self::CombatResolved { .. } => "Ataque: resultado",
            Self::Occupying { .. } => "Ataque: ocupación",
        }
    }
    pub fn message(self, player_name: &str) -> String {
        match self {
            Self::SelectingSource => {
                format!("{player_name}, selecciona el territorio desde el que quieres atacar.")
            }
            Self::SelectingTarget { .. } => {
                format!("{player_name}, selecciona el territorio objetivo del ataque.")
            }
            Self::CombatResolved { combat } => {
                if combat.conquered {
                    format!("{player_name}, combate ganado. Ocupa el territorio conquistado.")
                } else {
                    format!(
                        "{player_name}, combate resuelto. Puedes seguir atacando o pasar de fase."
                    )
                }
            }
            Self::Occupying { min, max, .. } => {
                format!(
                    "{player_name}, mueve entre {min} y {max} soldados al territorio conquistado."
                )
            }
        }
    }
}

impl ReinforceState {
    pub fn label(self) -> &'static str {
        match self {
            Self::SelectingSource => "Refuerzo: origen",
            Self::SelectingTarget { .. } => "Refuerzo: destino",
            Self::Confirming { .. } => "Refuerzo: confirmar",
            Self::Done { .. } => "Refuerzo: completado",
        }
    }
    pub fn message(self, player_name: &str) -> String {
        match self {
            Self::SelectingSource => {
                format!("{player_name}, selecciona el territorio origen del refuerzo.")
            }
            Self::SelectingTarget { .. } => {
                format!("{player_name}, selecciona un territorio aliado comunicado como destino.")
            }
            Self::Confirming { max, .. } => {
                format!("{player_name}, elige cuántos soldados mover. Máximo: {max}.")
            }
            Self::Done { .. } => {
                format!("{player_name}, refuerzo completado.")
            }
        }
    }
}

impl TurnState {
    pub fn initial() -> Self {
        Self::RollDice
    }

    pub fn next_state(self) -> Option<Self> {
        match self {
            Self::RollDice => Some(Self::NegotiationAndTrade),
            Self::NegotiationAndTrade => Some(Self::BuildAndRecruit),
            Self::BankColocation => Some(Self::NegotiationAndTrade),
            Self::BuildAndRecruit => Some(Self::Attack(AttackState::SelectingSource)),
            Self::Attack(_) => Some(Self::Reinforce(ReinforceState::SelectingSource)),
            Self::Reinforce(_) => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::RollDice => "Tirada de dados",
            Self::BankColocation => "Colocación del banquero",
            Self::NegotiationAndTrade => "Negociación y comercio",
            Self::BuildAndRecruit => "Construcción y reclutamiento",
            Self::Attack(attack_state) => attack_state.label(),
            Self::Reinforce(reinforce_state) => reinforce_state.label(),
        }
    }

    pub fn message(self, player_name: &str) -> String {
        match self {
            Self::RollDice => format!("{player_name}, tira los dados."),
            Self::BankColocation => format!("{player_name}, coloca al banquero."),
            Self::NegotiationAndTrade => {
                format!("{player_name}, negocia e intercambia recursos.")
            }
            Self::BuildAndRecruit => {
                format!("{player_name}, construye y recluta tropas.")
            }
            Self::Attack(attack_state) => attack_state.message(player_name),
            Self::Reinforce(reinforce_state) => reinforce_state.message(player_name),
        }
    }

    pub fn allows_bank_trade(self) -> bool {
        matches!(self, Self::NegotiationAndTrade | Self::BuildAndRecruit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateKind {
    WaitingInitialCapital,
    WaitingInitialRoad { capital: GridVertex },
    Playing { turn_state: TurnState },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateTransition {
    None,
    StartedPlaying { player_id: usize },
    TurnChanged { player_id: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    player_id: usize,
    kind: StateKind,
}

impl State {
    pub fn initial() -> Self {
        Self {
            player_id: 0,
            kind: StateKind::WaitingInitialCapital,
        }
    }

    pub fn player_id(&self) -> usize {
        self.player_id
    }

    pub fn current_turn_state(&self) -> Option<TurnState> {
        match self.kind {
            StateKind::Playing { turn_state } => Some(turn_state),
            _ => None,
        }
    }

    pub fn is_playing(&self) -> bool {
        matches!(self.kind, StateKind::Playing { .. })
    }

    pub fn label(&self) -> &'static str {
        match self.kind {
            StateKind::WaitingInitialCapital => "Capital inicial",
            StateKind::WaitingInitialRoad { .. } => "Carretera inicial",
            StateKind::Playing { turn_state } => turn_state.label(),
        }
    }

    pub fn message(&self, player_name: &str) -> String {
        match self.kind {
            StateKind::WaitingInitialCapital => {
                format!("{player_name}, coloca tu Capital Inicial.")
            }
            StateKind::WaitingInitialRoad { .. } => {
                format!("{player_name}, coloca una Carretera junto a tu Capital.")
            }
            StateKind::Playing { turn_state } => turn_state.message(player_name),
        }
    }

    pub fn waiting_initial_capital_player(&self) -> Option<usize> {
        match self.kind {
            StateKind::WaitingInitialCapital => Some(self.player_id),
            _ => None,
        }
    }

    pub fn waiting_initial_road(&self) -> Option<(usize, GridVertex)> {
        match self.kind {
            StateKind::WaitingInitialRoad { capital } => Some((self.player_id, capital)),
            _ => None,
        }
    }

    pub fn confirm_initial_capital(&mut self, player_id: usize, capital: GridVertex) -> bool {
        if self.waiting_initial_capital_player() != Some(player_id) {
            return false;
        }

        self.kind = StateKind::WaitingInitialRoad { capital };
        true
    }

    pub fn confirm_initial_road(&mut self, player_count: usize) -> StateTransition {
        if !matches!(self.kind, StateKind::WaitingInitialRoad { .. }) {
            return StateTransition::None;
        }

        let next_player = self.player_id + 1;
        if next_player < player_count {
            self.player_id = next_player;
            self.kind = StateKind::WaitingInitialCapital;
            StateTransition::None
        } else {
            self.start_playing()
        }
    }

    pub fn start_playing(&mut self) -> StateTransition {
        self.player_id = 0;
        self.kind = StateKind::Playing {
            turn_state: TurnState::initial(),
        };
        StateTransition::StartedPlaying { player_id: 0 }
    }

    pub fn next_state(&mut self, player_count: usize) -> StateTransition {
        let StateKind::Playing { turn_state } = self.kind else {
            return StateTransition::None;
        };

        if let Some(next_turn_state) = turn_state.next_state() {
            self.kind = StateKind::Playing {
                turn_state: next_turn_state,
            };
            StateTransition::None
        } else {
            self.next_turn(player_count)
        }
    }

    pub fn enter_bank_colocation(&mut self) -> bool {
        if !self.is_playing() {
            return false;
        }

        self.kind = StateKind::Playing {
            turn_state: TurnState::BankColocation,
        };
        true
    }

    pub fn next_turn(&mut self, player_count: usize) -> StateTransition {
        if !self.is_playing() {
            return StateTransition::None;
        }

        self.player_id = (self.player_id + 1) % player_count.max(1);
        self.kind = StateKind::Playing {
            turn_state: TurnState::initial(),
        };
        StateTransition::TurnChanged {
            player_id: self.player_id,
        }
    }

    pub fn attack_state(&self) -> Option<AttackState> {
        match self.kind {
            StateKind::Playing {
                turn_state: TurnState::Attack(state),
            } => Some(state),
            _ => None,
        }
    }

    pub fn set_attack_state(&mut self, attack_state: AttackState) -> bool {
        match &mut self.kind {
            StateKind::Playing {
                turn_state: TurnState::Attack(state),
            } => {
                *state = attack_state;
                true
            }
            _ => false,
        }
    }

    pub fn reinforce_state(&self) -> Option<ReinforceState> {
        match self.kind {
            StateKind::Playing {
                turn_state: TurnState::Reinforce(state),
            } => Some(state),
            _ => None,
        }
    }

    pub fn set_reinforce_state(&mut self, reinforce_state: ReinforceState) -> bool {
        match &mut self.kind {
            StateKind::Playing {
                turn_state: TurnState::Reinforce(state),
            } => {
                *state = reinforce_state;
                true
            }
            _ => false,
        }
    }
}
