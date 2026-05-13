use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::{button, label, panel};
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_game_state_panel(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) {
    panel::draw_panel(rect, theme);
    let inner = layout::inset(rect, 8.0);
    let player = state
        .current_player_id()
        .map(|id| format!("Turno {}", id + 1))
        .unwrap_or_else(|| "Turno".to_owned());
    let phase = state.turn_state_label().unwrap_or("Sin fase");
    label::draw_label(
        Rect::new(inner.x, inner.y, inner.w, 20.0),
        &player,
        22,
        theme,
        assets,
    );
    label::draw_weak_label(
        Rect::new(inner.x, inner.y + 28.0, inner.w, 20.0),
        &format!("Fase: {phase}"),
        18,
        theme,
        assets,
    );
    if let Some(message) = state.read_message() {
        label::draw_weak_label(
            Rect::new(inner.x, inner.y + 54.0, inner.w - 112.0, 20.0),
            &message,
            16,
            theme,
            assets,
        );
    }

    let next_rect = Rect::new(inner.x + inner.w - 104.0, inner.y + 20.0, 98.0, 38.0);
    if button::draw_button(next_rect, "Pasar", true, theme, assets, input).clicked {
        state.next_state();
    }
}
