use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::{button, label, panel, slider};
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_reinforce_panel(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) {
    panel::draw_panel_with_title(rect, "Refuerzo", theme, assets);
    let inner = layout::inset(
        Rect::new(rect.x, rect.y + 24.0, rect.w, rect.h - 24.0),
        10.0,
    );
    let source = state
        .reinforce_source()
        .map(|hex| format!("[{}, {}]", hex.x, hex.y))
        .unwrap_or_else(|| "sin origen".to_owned());
    let target = state
        .reinforce_target()
        .map(|hex| format!("[{}, {}]", hex.x, hex.y))
        .unwrap_or_else(|| "sin destino".to_owned());
    let target_count = state.reinforcement_targets().len();
    label::draw_label(
        Rect::new(inner.x, inner.y, inner.w, 20.0),
        &format!("Origen {source} -> Destino {target}"),
        16,
        theme,
        assets,
    );
    label::draw_weak_label(
        Rect::new(inner.x, inner.y + 24.0, inner.w, 18.0),
        &format!("Territorios comunicados: {target_count}"),
        14,
        theme,
        assets,
    );

    let max = state.reinforce_limit();
    if max > 0 {
        let mut amount = state.reinforce_number().max(1);
        slider::draw_u32_slider(
            Rect::new(inner.x, inner.y + 54.0, inner.w * 0.62, 92.0),
            &mut amount,
            1,
            max,
            "Soldados",
            theme,
            assets,
            input,
        );
        state.set_reinforce_number(amount);
    }

    let can_confirm = state.can_confirm_reinforcement();
    let clicked = button::draw_button(
        Rect::new(inner.x + inner.w - 210.0, inner.y + 80.0, 200.0, 38.0),
        "Confirmar refuerzo",
        can_confirm,
        theme,
        assets,
        input,
    )
    .clicked;
    if can_confirm && (clicked || is_key_pressed(KeyCode::Enter)) {
        state.confirm_reinforcement();
    }
}
