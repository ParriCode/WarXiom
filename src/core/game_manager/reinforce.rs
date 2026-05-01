use super::GameManager;
use crate::core::state::ReinforceState;
use hexx::Hex;

impl GameManager {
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
            ReinforceState::Confirming { target, .. } | ReinforceState::Done { target, .. } => {
                Some(target)
            }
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
            self.last_message = Some(format!(
                "Refuerzo realizado: {} soldado(s) movidos.",
                amount
            ));
            true
        } else {
            self.last_message = Some("No se pudo mover el refuerzo.".to_owned());
            false
        }
    }

    /// Maneja la selección de territorios para mover tropas (refuerzos)
    /// entre casillas propias conectadas al final del turno.
    pub(super) fn click_reinforce_hex(&mut self, hex: Hex) -> bool {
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
                self.state.set_reinforce_state(ReinforceState::Confirming {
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
                    self.last_message = Some(
                        "Confirma el refuerzo actual o cancela seleccionando el origen.".to_owned(),
                    );
                    false
                }
            }
            ReinforceState::Done { .. } => {
                self.last_message = Some("Ya realizaste el único refuerzo permitido.".to_owned());
                false
            }
        }
    }
}
