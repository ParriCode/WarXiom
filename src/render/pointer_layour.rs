use macroquad::prelude::*;

use crate::controllers::pointer::PointerFrame;
use crate::core::game_manager::{GameManager, TurnState};

const POINTER_RADIUS: f32 = 7.0;
const RADIAL_RADIUS: f32 = 78.0;
const RADIAL_ITEM_RADIUS: f32 = 27.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialAction {
    AdvanceOrRollDice,
    ConfirmOccupation,
    ConfirmReinforcement,
    UpgradeVillage,
}

pub fn draw_pointer_layer(frame: &PointerFrame, state: &GameManager) {
    if frame.radial_menu_open {
        draw_radial_menu(frame.position, state, frame.radial_selection_index);
    }

    if frame.is_free {
        draw_pointer(frame.position);
    }
}

fn draw_pointer(position: Vec2) {
    draw_circle(
        position.x,
        position.y,
        POINTER_RADIUS,
        Color::new(0.05, 0.08, 0.10, 0.72),
    );
    draw_circle_lines(position.x, position.y, POINTER_RADIUS + 1.5, 2.0, WHITE);
    draw_line(
        position.x - 13.0,
        position.y,
        position.x - 4.0,
        position.y,
        2.0,
        WHITE,
    );
    draw_line(
        position.x + 4.0,
        position.y,
        position.x + 13.0,
        position.y,
        2.0,
        WHITE,
    );
    draw_line(
        position.x,
        position.y - 13.0,
        position.x,
        position.y - 4.0,
        2.0,
        WHITE,
    );
    draw_line(
        position.x,
        position.y + 4.0,
        position.x,
        position.y + 13.0,
        2.0,
        WHITE,
    );
}

pub fn available_radial_actions(state: &GameManager) -> Vec<RadialAction> {
    let mut actions = Vec::new();

    if state.current_turn_state().is_some() {
        actions.push(RadialAction::AdvanceOrRollDice);
    }

    if state.can_confirm_occupation() {
        actions.push(RadialAction::ConfirmOccupation);
    }

    if state.can_confirm_reinforcement() {
        actions.push(RadialAction::ConfirmReinforcement);
    }

    if state.can_upgrade_selected_village() {
        actions.push(RadialAction::UpgradeVillage);
    }

    actions
}

pub fn run_radial_action(action: RadialAction, state: &mut GameManager) {
    match action {
        RadialAction::AdvanceOrRollDice => state.advance_or_roll_dice(),
        RadialAction::ConfirmOccupation => {
            state.confirm_occupation();
        }
        RadialAction::ConfirmReinforcement => {
            state.confirm_reinforcement();
        }
        RadialAction::UpgradeVillage => {
            state.upgrade_selected_village();
        }
    }
}

fn draw_radial_menu(center: Vec2, state: &GameManager, selected_index: usize) {
    let options = available_radial_actions(state);

    draw_circle(
        center.x,
        center.y,
        RADIAL_RADIUS,
        Color::new(0.02, 0.03, 0.04, 0.72),
    );
    draw_circle_lines(
        center.x,
        center.y,
        RADIAL_RADIUS,
        2.0,
        Color::new(0.66, 0.78, 0.92, 0.88),
    );

    if options.is_empty() {
        return;
    }

    let step = std::f32::consts::TAU / options.len() as f32;
    for (index, action) in options.iter().enumerate() {
        let selected = index == selected_index.min(options.len() - 1);
        let angle = -std::f32::consts::FRAC_PI_2 + step * index as f32;
        let item = center + vec2(angle.cos(), angle.sin()) * RADIAL_RADIUS;
        let fill = if selected {
            Color::new(0.22, 0.44, 0.72, 0.98)
        } else {
            Color::new(0.12, 0.18, 0.24, 0.94)
        };
        let stroke = if selected {
            Color::new(1.0, 0.92, 0.48, 0.98)
        } else {
            Color::new(0.72, 0.86, 1.0, 0.92)
        };
        draw_circle(item.x, item.y, RADIAL_ITEM_RADIUS, fill);
        draw_circle_lines(item.x, item.y, RADIAL_ITEM_RADIUS, 1.5, stroke);
        draw_radial_label(radial_action_label(*action, state), item);
    }
}

fn radial_action_label(action: RadialAction, state: &GameManager) -> &'static str {
    match action {
        RadialAction::AdvanceOrRollDice => match state.current_turn_state() {
            Some(TurnState::RollDice) if !state.dice_rolled() => "Dados",
            _ => "Fase",
        },
        RadialAction::ConfirmOccupation => "Ocupar",
        RadialAction::ConfirmReinforcement => "Refuerzo",
        RadialAction::UpgradeVillage => "Mejorar",
    }
}

fn draw_radial_label(label: &str, center: Vec2) {
    let font_size = 15u16;
    let dims = measure_text(label, None, font_size, 1.0);
    draw_text(
        label,
        center.x - dims.width * 0.5,
        center.y + dims.height * 0.35,
        font_size as f32,
        WHITE,
    );
}
