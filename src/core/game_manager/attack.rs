use super::{AttackArrow, AttackArrowKind, GameManager};
use crate::core::state::{AttackState, CombatRound};
use hexx::Hex;
use macroquad::rand::gen_range;

impl GameManager {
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

    /// Maneja la lógica de selección de territorios durante la fase de ataque.
    /// Requiere seleccionar primero un origen propio y luego un destino enemigo/neutral válido.
    pub(super) fn click_attack_hex(&mut self, hex: Hex) -> bool {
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
                    self.last_message =
                        Some("Elige un territorio propio con al menos 2 soldados.".to_owned());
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
                    self.last_message =
                        Some("Ese territorio no se puede atacar desde ahí.".to_owned());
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
                self.last_message =
                    Some("Completa la ocupación antes de atacar de nuevo.".to_owned());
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

        let claim = self.world.claim_territory_with_outcome(attacker_id, target);
        if !claim.claimed {
            return false;
        }
        self.emit_claim_events(&claim.captured_villages);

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
        if !self.handle_defeat_after_claim(claim.defeated_player, attacker_id) {
            self.last_message =
                Some("Territorio conquistado; elige tropas para ocupar.".to_owned());
        }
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

        let conquered = self.world.player_soldiers_at(defender_id, target) == 0
            && self.world.player_soldiers_at(attacker_id, source) > 1;
        let defeated_player = if conquered {
            let claim = self.world.claim_territory_with_outcome(attacker_id, target);
            self.emit_claim_events(&claim.captured_villages);
            claim.defeated_player
        } else {
            None
        };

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

        if conquered {
            if !self.handle_defeat_after_claim(defeated_player, attacker_id) {
                self.last_message = Some(
                    "Ataque resuelto. Territorio conquistado; elige tropas para ocupar.".to_owned(),
                );
            }
        } else {
            self.last_message = Some(format!(
                "Ataque resuelto. Pierde atacante: {}, defensor: {}.",
                attacker_losses, defender_losses
            ));
        }
        true
    }
}
