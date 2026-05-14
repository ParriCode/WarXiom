use macroquad::prelude::*;

use crate::controllers::pointer::PointerFrame;
use crate::core::builds::{BuildCost, BuildKind, VillageType};
use crate::core::constants::Resource;
use crate::core::game_manager::{GameManager, TurnState};
use crate::core::state::{AttackState, ReinforceState};
use crate::gui::assets::{GuiAssets, draw_text_left};
use crate::gui::theme::resource_color;

const POINTER_RADIUS: f32 = 7.0;
const MENU_W: f32 = 430.0;
const MENU_ROW_H: f32 = 34.0;
const MENU_GAP: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialAction {
    AdvanceOrRollDice,
    ConfirmOccupation,
    ConfirmReinforcement,
    UpgradeVillage,
    DecreaseTroopMovement,
    IncreaseTroopMovement,
    SelectTradeGive(Resource),
    SelectTradeReceive(Resource),
    ConfirmBankTrade,
    ConfirmTroopMovement,
    StartBuild(BuildKind),
}

#[derive(Debug, Clone, Copy)]
pub struct RadialMenuState {
    pub give_resource: Resource,
    pub receive_resource: Resource,
}

impl Default for RadialMenuState {
    fn default() -> Self {
        Self {
            give_resource: Resource::Wood,
            receive_resource: Resource::Stone,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RadialItem {
    pub action: RadialAction,
    pub enabled: bool,
}

pub fn draw_pointer_layer(
    frame: &PointerFrame,
    state: &GameManager,
    menu_state: &RadialMenuState,
    assets: &GuiAssets,
) {
    if frame.radial_menu_open {
        draw_radial_menu(
            frame.position,
            state,
            menu_state,
            frame.radial_selection_index,
            assets,
        );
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

pub fn radial_items(state: &GameManager, menu_state: &RadialMenuState) -> Vec<RadialItem> {
    match state.current_turn_state() {
        Some(TurnState::NegotiationAndTrade) => trade_items(state, menu_state),
        Some(TurnState::BuildAndRecruit) => build_items(state),
        Some(TurnState::Attack(AttackState::Occupying { .. }))
        | Some(TurnState::Reinforce(ReinforceState::Confirming { .. })) => {
            troop_movement_items(state)
        }
        _ => default_items(state),
    }
}

fn default_items(state: &GameManager) -> Vec<RadialItem> {
    let mut items = Vec::new();

    if state.current_turn_state().is_some() {
        items.push(RadialItem {
            action: RadialAction::AdvanceOrRollDice,
            enabled: true,
        });
    }

    items.push(RadialItem {
        action: RadialAction::ConfirmOccupation,
        enabled: state.can_confirm_occupation(),
    });

    items.push(RadialItem {
        action: RadialAction::ConfirmReinforcement,
        enabled: state.can_confirm_reinforcement(),
    });

    items.push(RadialItem {
        action: RadialAction::UpgradeVillage,
        enabled: state.can_upgrade_selected_village(),
    });

    items
}

fn troop_movement_items(state: &GameManager) -> Vec<RadialItem> {
    let (min, max, amount, can_confirm) = troop_movement_values(state);

    vec![
        RadialItem {
            action: RadialAction::DecreaseTroopMovement,
            enabled: amount > min,
        },
        RadialItem {
            action: RadialAction::IncreaseTroopMovement,
            enabled: amount < max,
        },
        RadialItem {
            action: RadialAction::ConfirmTroopMovement,
            enabled: can_confirm,
        },
    ]
}

fn build_items(state: &GameManager) -> Vec<RadialItem> {
    let mut items = BuildKind::ALL
        .into_iter()
        .map(|build| RadialItem {
            action: RadialAction::StartBuild(build),
            enabled: state.can_start_purchase(build),
        })
        .collect::<Vec<_>>();

    items.push(RadialItem {
        action: RadialAction::UpgradeVillage,
        enabled: state.can_upgrade_selected_village(),
    });
    items.push(RadialItem {
        action: RadialAction::AdvanceOrRollDice,
        enabled: true,
    });
    items
}

fn trade_items(state: &GameManager, menu_state: &RadialMenuState) -> Vec<RadialItem> {
    let give = menu_state.give_resource;
    let receive = normalize_receive_resource(give, menu_state.receive_resource);
    let resources = Resource::all();
    let player_resources = current_player_resources(state);
    let mut items = Vec::new();

    for resource in resources {
        let amount = resource_amount(player_resources, resource);
        items.push(RadialItem {
            action: RadialAction::SelectTradeGive(resource),
            enabled: amount > 0,
        });
    }

    for resource in Resource::all()
        .into_iter()
        .filter(|resource| *resource != give)
    {
        items.push(RadialItem {
            action: RadialAction::SelectTradeReceive(resource),
            enabled: state.bank_resource(resource) > 0,
        });
    }

    items.push(RadialItem {
        action: RadialAction::ConfirmBankTrade,
        enabled: state.can_trade_with_bank_resources(give, receive),
    });

    items
}

pub fn run_radial_action(
    action: RadialAction,
    state: &mut GameManager,
    menu_state: &mut RadialMenuState,
) -> bool {
    match action {
        RadialAction::AdvanceOrRollDice => {
            state.advance_or_roll_dice();
            true
        }
        RadialAction::ConfirmOccupation => {
            state.confirm_occupation();
            true
        }
        RadialAction::ConfirmReinforcement => {
            state.confirm_reinforcement();
            true
        }
        RadialAction::UpgradeVillage => {
            state.upgrade_selected_village();
            true
        }
        RadialAction::DecreaseTroopMovement => {
            adjust_troop_movement(state, -1);
            false
        }
        RadialAction::IncreaseTroopMovement => {
            adjust_troop_movement(state, 1);
            false
        }
        RadialAction::SelectTradeGive(resource) => {
            menu_state.give_resource = resource;
            menu_state.receive_resource =
                normalize_receive_resource(resource, menu_state.receive_resource);
            false
        }
        RadialAction::SelectTradeReceive(resource) => {
            menu_state.receive_resource = resource;
            false
        }
        RadialAction::ConfirmBankTrade => {
            let receive =
                normalize_receive_resource(menu_state.give_resource, menu_state.receive_resource);
            let _ = state.trade_with_bank(menu_state.give_resource, receive);
            false
        }
        RadialAction::StartBuild(build) => {
            state.start_purchase(build);
            true
        }
        RadialAction::ConfirmTroopMovement => confirm_troop_movement(state),
    }
}

pub fn next_selection_index(
    current: usize,
    nav: Vec2,
    state: &GameManager,
    menu_state: &RadialMenuState,
) -> usize {
    let len = radial_items(state, menu_state).len();
    if len == 0 || nav.length_squared() == 0.0 {
        return 0;
    }

    if state.current_turn_state() == Some(TurnState::NegotiationAndTrade) {
        return next_trade_selection(current.min(len - 1), nav);
    }

    let delta = if nav.x + nav.y >= 0.0 { 1 } else { -1 };
    (current as i32 + delta).rem_euclid(len as i32) as usize
}

fn next_trade_selection(current: usize, nav: Vec2) -> usize {
    let horizontal = nav.x.abs() > nav.y.abs();

    if horizontal {
        if nav.x > 0.0 {
            return match current {
                0..=4 => 5 + current.min(3),
                5..=8 => 9,
                _ => 0,
            };
        }

        return match current {
            5..=8 => current - 5,
            9 => 5,
            _ => 9,
        };
    }

    if nav.y > 0.0 {
        return match current {
            0..=3 => current + 1,
            4 => 9,
            5..=7 => current + 1,
            8 => 9,
            _ => 0,
        };
    }

    match current {
        1..=4 => current - 1,
        6..=8 => current - 1,
        9 => 8,
        _ => 9,
    }
}

fn draw_radial_menu(
    center: Vec2,
    state: &GameManager,
    menu_state: &RadialMenuState,
    selected_index: usize,
    assets: &GuiAssets,
) {
    match state.current_turn_state() {
        Some(TurnState::NegotiationAndTrade) => {
            draw_trade_menu(center, state, menu_state, selected_index, assets);
        }
        Some(TurnState::BuildAndRecruit) => {
            draw_build_menu(center, state, selected_index, assets);
        }
        Some(TurnState::Attack(AttackState::Occupying { .. })) => {
            draw_slider_troops_menu(center, state, selected_index, assets);
        }
        Some(TurnState::Reinforce(ReinforceState::Confirming { .. })) => {
            draw_slider_troops_menu(center, state, selected_index, assets);
        }

        _ => {
            draw_default_menu(center, state, selected_index, assets);
        }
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
        RadialAction::DecreaseTroopMovement => "-",
        RadialAction::IncreaseTroopMovement => "+",
        RadialAction::SelectTradeGive(_) => "Entregar",
        RadialAction::SelectTradeReceive(_) => "Recibir",
        RadialAction::ConfirmBankTrade => "Comerciar",
        RadialAction::ConfirmTroopMovement => "Mover",
        RadialAction::StartBuild(build) => build.name(),
    }
}
fn draw_slider_troops_menu(
    center: Vec2,
    state: &GameManager,
    selected_index: usize,
    assets: &GuiAssets,
) {
    let items = troop_movement_items(state);
    let (min, max, amount, _) = troop_movement_values(state);
    let title = match state.current_turn_state() {
        Some(TurnState::Attack(AttackState::Occupying { .. })) => "Ocupación",
        Some(TurnState::Reinforce(ReinforceState::Confirming { .. })) => "Refuerzo",
        _ => "Movimiento",
    };
    let rect = menu_rect(center, MENU_W * 0.72, 164.0);
    draw_menu_frame(rect, title, assets);

    let value_text = format!("{amount} / {max}");
    let value_dims = measure_text(&value_text, assets.regular_font(), 20, 1.0);
    draw_text_left(
        &value_text,
        rect.x + rect.w - value_dims.width - MENU_GAP,
        rect.y + 25.0,
        20,
        WHITE,
        assets.regular_font(),
    );

    let slider = Rect::new(
        rect.x + MENU_GAP,
        rect.y + 54.0,
        rect.w - MENU_GAP * 2.0,
        20.0,
    );
    draw_troop_slider(slider, min, max, amount);

    let selected_index = selected_index.min(items.len().saturating_sub(1));
    let row_y = rect.y + 92.0;
    let button_w = (rect.w - MENU_GAP * 4.0) / 3.0;
    for (index, item) in items.iter().enumerate() {
        let row = Rect::new(
            rect.x + MENU_GAP + index as f32 * (button_w + MENU_GAP),
            row_y,
            button_w,
            34.0,
        );
        let detail = match item.action {
            RadialAction::DecreaseTroopMovement => Some("-1"),
            RadialAction::IncreaseTroopMovement => Some("+1"),
            _ => None,
        };
        draw_action_row(
            row,
            radial_action_label(item.action, state),
            detail,
            index == selected_index,
            item.enabled,
            assets,
        );
    }
}
fn draw_default_menu(center: Vec2, state: &GameManager, selected_index: usize, assets: &GuiAssets) {
    let items = radial_items(state, &RadialMenuState::default());
    let rect = menu_rect(
        center,
        MENU_W * 0.58,
        items.len().max(1) as f32 * MENU_ROW_H + 46.0,
    );
    draw_menu_frame(rect, "Acciones", assets);

    if items.is_empty() {
        draw_empty_message(rect, assets);
        return;
    }

    let selected_index = selected_index.min(items.len() - 1);
    for (index, item) in items.iter().enumerate() {
        let row = Rect::new(
            rect.x + MENU_GAP,
            rect.y + 34.0 + index as f32 * MENU_ROW_H,
            rect.w - MENU_GAP * 2.0,
            MENU_ROW_H - 4.0,
        );
        let detail = match item.action {
            RadialAction::UpgradeVillage => Some(format_cost(VillageType::CITY.cost())),
            _ => None,
        };
        draw_action_row(
            row,
            radial_action_label(item.action, state),
            detail.as_deref(),
            index == selected_index,
            item.enabled,
            assets,
        );
    }
}

fn draw_build_menu(center: Vec2, state: &GameManager, selected_index: usize, assets: &GuiAssets) {
    let items = build_items(state);
    let rect = menu_rect(
        center,
        MENU_W * 0.68,
        items.len() as f32 * MENU_ROW_H + 46.0,
    );
    draw_menu_frame(rect, "Construir", assets);

    let selected_index = selected_index.min(items.len().saturating_sub(1));
    for (index, item) in items.iter().enumerate() {
        let row = Rect::new(
            rect.x + MENU_GAP,
            rect.y + 34.0 + index as f32 * MENU_ROW_H,
            rect.w - MENU_GAP * 2.0,
            MENU_ROW_H - 4.0,
        );
        let detail = match item.action {
            RadialAction::StartBuild(build) => Some(format_build_cost(build)),
            RadialAction::UpgradeVillage => Some(format_cost(VillageType::CITY.cost())),
            _ => None,
        };
        draw_action_row(
            row,
            radial_action_label(item.action, state),
            detail.as_deref(),
            index == selected_index,
            item.enabled,
            assets,
        );
    }
}

fn draw_trade_menu(
    center: Vec2,
    state: &GameManager,
    menu_state: &RadialMenuState,
    selected_index: usize,
    assets: &GuiAssets,
) {
    let give = menu_state.give_resource;
    let receive = normalize_receive_resource(give, menu_state.receive_resource);
    let items = trade_items(state, menu_state);
    let rect = menu_rect(center, MENU_W, 278.0);
    draw_menu_frame(rect, "Comercio", assets);

    let left = Rect::new(rect.x + MENU_GAP, rect.y + 58.0, 198.0, 174.0);
    let right = Rect::new(
        rect.x + rect.w - 198.0 - MENU_GAP,
        rect.y + 58.0,
        198.0,
        174.0,
    );
    draw_column_title(left, "Jugador", assets);
    draw_column_title(right, "Banco", assets);

    let player_resources = current_player_resources(state);
    let selected_index = selected_index.min(items.len().saturating_sub(1));
    for (index, resource) in Resource::all().into_iter().enumerate() {
        let row = Rect::new(left.x, left.y + 24.0 + index as f32 * 28.0, left.w, 24.0);
        let amount = resource_amount(player_resources, resource);
        draw_resource_row(
            row,
            resource,
            amount,
            resource == give,
            index == selected_index,
            items[index].enabled,
            assets,
        );
    }

    for (offset, resource) in Resource::all()
        .into_iter()
        .filter(|resource| *resource != give)
        .enumerate()
    {
        let item_index = Resource::BASIC_COUNT + offset;
        let row = Rect::new(
            right.x,
            right.y + 24.0 + offset as f32 * 28.0,
            right.w,
            24.0,
        );
        draw_resource_row(
            row,
            resource,
            state.bank_resource(resource),
            resource == receive,
            item_index == selected_index,
            items[item_index].enabled,
            assets,
        );
    }

    let quote = state
        .bank_trade_price(give, receive)
        .map(|(give_amount, receive_amount)| format!("{give_amount}: {receive_amount}"))
        .unwrap_or_else(|| "sin cambio".to_owned());
    draw_text_left(
        &format!("Tasa {quote}"),
        rect.x + MENU_GAP,
        rect.y + rect.h - 18.0,
        16,
        Color::from_rgba(190, 202, 210, 255),
        assets.regular_font(),
    );

    let button_index = items.len().saturating_sub(1);
    let button = Rect::new(rect.x + rect.w - 146.0, rect.y + rect.h - 38.0, 136.0, 30.0);
    draw_action_row(
        button,
        "Comerciar",
        None,
        selected_index == button_index,
        items[button_index].enabled,
        assets,
    );
}

fn draw_menu_frame(rect: Rect, title: &str, assets: &GuiAssets) {
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.02, 0.03, 0.04, 0.92),
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        2.0,
        Color::new(0.66, 0.78, 0.92, 0.88),
    );
    draw_text_left(
        title,
        rect.x + MENU_GAP,
        rect.y + 24.0,
        20,
        WHITE,
        assets.regular_font(),
    );
}

fn draw_action_row(
    rect: Rect,
    label: &str,
    detail: Option<&str>,
    selected: bool,
    enabled: bool,
    assets: &GuiAssets,
) {
    let fill = if selected {
        Color::new(0.20, 0.35, 0.54, 0.96)
    } else if enabled {
        Color::new(0.10, 0.14, 0.18, 0.94)
    } else {
        Color::new(0.07, 0.08, 0.09, 0.82)
    };
    let stroke = if selected {
        Color::new(1.0, 0.88, 0.28, 0.98)
    } else {
        Color::new(0.30, 0.38, 0.44, 0.86)
    };
    let text = if enabled {
        WHITE
    } else {
        Color::from_rgba(110, 118, 124, 255)
    };

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if selected { 2.0 } else { 1.0 },
        stroke,
    );
    draw_text_left(
        label,
        rect.x + 8.0,
        rect.y + 21.0,
        16,
        text,
        assets.regular_font(),
    );

    if let Some(detail) = detail {
        let dims = measure_text(detail, assets.regular_font(), 14, 1.0);
        draw_text_left(
            detail,
            rect.x + rect.w - dims.width - 8.0,
            rect.y + 20.0,
            14,
            text,
            assets.regular_font(),
        );
    }
}

fn draw_column_title(rect: Rect, title: &str, assets: &GuiAssets) {
    draw_text_left(
        title,
        rect.x,
        rect.y + 16.0,
        16,
        Color::from_rgba(190, 202, 210, 255),
        assets.regular_font(),
    );
}

fn draw_resource_row(
    rect: Rect,
    resource: Resource,
    amount: u32,
    chosen: bool,
    selected: bool,
    enabled: bool,
    assets: &GuiAssets,
) {
    draw_action_row(rect, "", None, selected, enabled, assets);
    let text_color = if enabled {
        WHITE
    } else {
        Color::from_rgba(110, 118, 124, 255)
    };
    let marker = if chosen { ">" } else { " " };
    draw_text_left(
        marker,
        rect.x + 6.0,
        rect.y + 18.0,
        15,
        Color::from_rgba(255, 226, 82, 255),
        assets.regular_font(),
    );
    draw_text_left(
        resource.icon(),
        rect.x + 22.0,
        rect.y + 18.0,
        16,
        resource_color(resource),
        assets.icon_font(),
    );
    draw_text_left(
        resource.name(),
        rect.x + 48.0,
        rect.y + 18.0,
        14,
        text_color,
        assets.regular_font(),
    );
    let amount_text = amount.to_string();
    let dims = measure_text(&amount_text, assets.regular_font(), 14, 1.0);
    draw_text_left(
        &amount_text,
        rect.x + rect.w - dims.width - 8.0,
        rect.y + 18.0,
        14,
        text_color,
        assets.regular_font(),
    );
}

fn draw_empty_message(rect: Rect, assets: &GuiAssets) {
    draw_text_left(
        "Sin opciones",
        rect.x + MENU_GAP,
        rect.y + 58.0,
        16,
        Color::from_rgba(148, 158, 164, 255),
        assets.regular_font(),
    );
}

fn menu_rect(center: Vec2, width: f32, height: f32) -> Rect {
    let x = (center.x - width * 0.5).clamp(8.0, (screen_width() - width - 8.0).max(8.0));
    let y = (center.y - height * 0.5).clamp(8.0, (screen_height() - height - 8.0).max(8.0));
    Rect::new(x, y, width, height)
}

fn current_player_resources(state: &GameManager) -> [u32; Resource::BASIC_COUNT] {
    state
        .current_player_id()
        .and_then(|id| state.nations().get(id))
        .map(|nation| nation.all_resources())
        .unwrap_or([0; Resource::BASIC_COUNT])
}

fn resource_amount(resources: [u32; Resource::BASIC_COUNT], resource: Resource) -> u32 {
    resource.storage_index().map_or(0, |index| resources[index])
}

fn normalize_receive_resource(give: Resource, receive: Resource) -> Resource {
    if give != receive {
        return receive;
    }

    Resource::all()
        .into_iter()
        .find(|resource| *resource != give)
        .unwrap_or(Resource::Gold)
}

fn format_build_cost(build: BuildKind) -> String {
    format_cost(build.cost())
}

fn format_cost(cost: BuildCost) -> String {
    let mut parts = Vec::new();
    for (resource, amount) in Resource::all().into_iter().zip(cost) {
        if amount > 0 {
            parts.push(format!("{} {}", amount, resource.name()));
        }
    }

    if parts.is_empty() {
        "Gratis".to_owned()
    } else {
        parts.join(" ")
    }
}

fn troop_movement_values(state: &GameManager) -> (u32, u32, u32, bool) {
    match state.current_turn_state() {
        Some(TurnState::Attack(AttackState::Occupying { .. })) => {
            let (min, max) = state.occupation_limits().unwrap_or((0, 0));
            (
                min,
                max,
                state.occupation_amount().clamp(min, max.max(min)),
                state.can_confirm_occupation(),
            )
        }
        Some(TurnState::Reinforce(ReinforceState::Confirming { .. })) => {
            let max = state.reinforce_limit();
            (
                1,
                max,
                state.reinforce_number().clamp(1, max.max(1)),
                state.can_confirm_reinforcement(),
            )
        }
        _ => (0, 0, 0, false),
    }
}

fn adjust_troop_movement(state: &mut GameManager, delta: i32) {
    match state.current_turn_state() {
        Some(TurnState::Attack(AttackState::Occupying { .. })) => {
            let next = state.occupation_amount().saturating_add_signed(delta);
            state.set_occupation_amount(next);
        }
        Some(TurnState::Reinforce(ReinforceState::Confirming { .. })) => {
            let next = state.reinforce_number().saturating_add_signed(delta);
            state.set_reinforce_number(next);
        }
        _ => {}
    }
}

fn confirm_troop_movement(state: &mut GameManager) -> bool {
    match state.current_turn_state() {
        Some(TurnState::Attack(AttackState::Occupying { .. })) => {
            state.confirm_occupation();
            true
        }
        Some(TurnState::Reinforce(ReinforceState::Confirming { .. })) => {
            state.confirm_reinforcement();
            true
        }
        _ => false,
    }
}

fn draw_troop_slider(rect: Rect, min: u32, max: u32, amount: u32) {
    draw_rectangle(
        rect.x,
        rect.y + rect.h * 0.35,
        rect.w,
        rect.h * 0.3,
        Color::new(0.08, 0.10, 0.12, 0.95),
    );
    draw_rectangle_lines(
        rect.x,
        rect.y + rect.h * 0.35,
        rect.w,
        rect.h * 0.3,
        1.0,
        Color::new(0.30, 0.38, 0.44, 0.86),
    );

    let range = max.saturating_sub(min);
    let t = if range == 0 {
        1.0
    } else {
        amount.saturating_sub(min) as f32 / range as f32
    };
    let filled_w = rect.w * t.clamp(0.0, 1.0);
    draw_rectangle(
        rect.x,
        rect.y + rect.h * 0.35,
        filled_w,
        rect.h * 0.3,
        Color::new(0.22, 0.48, 0.78, 0.96),
    );

    let knob_x = rect.x + filled_w;
    draw_circle(
        knob_x.clamp(rect.x, rect.x + rect.w),
        rect.y + rect.h * 0.5,
        8.0,
        Color::new(1.0, 0.88, 0.28, 0.98),
    );
}
