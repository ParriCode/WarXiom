use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::{button, dice, panel};
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_dice_panel(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) {
    panel::draw_panel_with_title(rect, "Dados", theme, assets);
    let inner = layout::inset(Rect::new(rect.x, rect.y + 28.0, rect.w, rect.h - 28.0), 7.0);
    let dice_values = state.dice();
    let size = inner.h.min(62.0);
    let gap = 9.0;
    let button_w = 78.0;
    let button_gap = 14.0;
    let total_w = size * 2.0 + gap + button_gap + button_w;
    let start_x = inner.x + (inner.w - total_w).max(0.0) * 0.5;
    let dice_y = inner.y + (inner.h - size) * 0.5;
    dice::draw_die(
        Rect::new(start_x, dice_y, size, size),
        dice_values[0],
        theme,
        assets,
    );
    dice::draw_die(
        Rect::new(start_x + size + gap, dice_y, size, size),
        dice_values[1],
        theme,
        assets,
    );
    let button_rect = Rect::new(
        start_x + size * 2.0 + gap + button_gap,
        inner.y + (inner.h - 38.0) * 0.5,
        button_w,
        38.0,
    );
    let can_roll = state.current_turn_state()
        == Some(crate::core::game_manager::TurnState::RollDice)
        && !state.dice_rolled();
    if button::draw_button(button_rect, "Tirar", can_roll, theme, assets, input).clicked {
        state.roll_dice();
    }
}
