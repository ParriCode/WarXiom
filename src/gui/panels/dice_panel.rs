use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::{button, dice, panel};
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_dice_panel(rect: Rect, state: &mut GameManager, theme: &GuiTheme, assets: &GuiAssets) {
    panel::draw_panel_with_title(rect, "Dados", theme, assets);
    let inner = layout::inset(Rect::new(rect.x, rect.y + 28.0, rect.w, rect.h - 28.0), 7.0);
    let dice_values = state.dice();
    let size = inner.h.min(50.0);
    dice::draw_die(
        Rect::new(inner.x, inner.y, size, size),
        dice_values[0],
        theme,
        assets,
    );
    dice::draw_die(
        Rect::new(inner.x + size + 8.0, inner.y, size, size),
        dice_values[1],
        theme,
        assets,
    );
    let button_rect = Rect::new(inner.x + size * 2.0 + 18.0, inner.y + 4.0, 78.0, 38.0);
    let can_roll = state.current_turn_state()
        == Some(crate::core::game_manager::TurnState::RollDice)
        && !state.dice_rolled();
    if button::draw_button(button_rect, "Tirar", can_roll, theme, assets).clicked {
        state.roll_dice();
    }
}
