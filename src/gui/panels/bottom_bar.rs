use crate::core::constants::Resource;
use crate::core::game_manager::{GameManager, TurnState};
use crate::gui::assets::GuiAssets;
use crate::gui::components::panel;
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::panels::{
    attack_panel, bank_panel, construction_panel, players_panel, reinforce_panel,
};
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_bottom_bar(
    rect: Rect,
    bank_give_resource: &mut Resource,
    bank_receive_resource: &mut Resource,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) -> bool {
    panel::draw_panel(rect, theme);
    let inner = layout::inset(rect, 8.0);
    let gap = 8.0;
    let bank_w = 250.0;
    let players_w = (inner.w * 0.34).clamp(410.0, 560.0);
    let center_w = (inner.w - bank_w - players_w - gap * 2.0).max(330.0);
    let rects = layout::split_horizontal(inner, &[bank_w, center_w, players_w], gap);
    bank_panel::draw_bank_panel(
        rects[0],
        bank_give_resource,
        bank_receive_resource,
        state,
        theme,
        assets,
        input,
    );

    match state.current_turn_state() {
        Some(TurnState::Attack(_)) => {
            attack_panel::draw_attack_panel(rects[1], state, theme, assets, input)
        }
        Some(TurnState::Reinforce(_)) => {
            reinforce_panel::draw_reinforce_panel(rects[1], state, theme, assets, input)
        }
        _ => {
            let construction_rect = Rect::new(
                rects[1].x,
                rects[1].y,
                rects[1].w,
                (rects[1].h - 46.0).max(0.0),
            );
            construction_panel::draw_construction_panel(
                construction_rect,
                state,
                theme,
                assets,
                input,
            );
        }
    }

    players_panel::draw_players_panel(rects[2], state, theme, assets);
    input.contains(rect)
}
