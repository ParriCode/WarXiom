use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::{button, dice, label, panel, slider};
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_attack_panel(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
) {
    panel::draw_panel_with_title(rect, "Ataque", theme, assets);
    let inner = layout::inset(
        Rect::new(rect.x, rect.y + 24.0, rect.w, rect.h - 24.0),
        10.0,
    );
    if let Some(source) = state.attack_source() {
        label::draw_weak_label(
            Rect::new(inner.x, inner.y, inner.w, 18.0),
            &format!("Origen: [{}, {}]", source.x, source.y),
            14,
            theme,
            assets,
        );
    } else {
        label::draw_label(
            Rect::new(inner.x, inner.y, inner.w, 20.0),
            "Selecciona un territorio propio con al menos 2 soldados.",
            15,
            theme,
            assets,
        );
    }

    if let Some(combat) = state.last_combat() {
        let dice_y = inner.y + 28.0;
        for (i, roll) in combat.attack_dice.iter().enumerate() {
            dice::draw_colored_die(
                Rect::new(inner.x + i as f32 * 38.0, dice_y, 32.0, 32.0),
                *roll,
                Color::from_rgba(130, 48, 48, 255),
                theme,
                assets,
            );
        }
        for (i, roll) in combat.defense_dice.iter().enumerate() {
            dice::draw_colored_die(
                Rect::new(inner.x + 140.0 + i as f32 * 38.0, dice_y, 32.0, 32.0),
                *roll,
                Color::from_rgba(44, 82, 150, 255),
                theme,
                assets,
            );
        }
        label::draw_weak_label(
            Rect::new(inner.x, dice_y + 44.0, inner.w, 18.0),
            &format!(
                "Bajas atacante: {} | defensor: {}",
                combat.attacker_losses, combat.defender_losses
            ),
            14,
            theme,
            assets,
        );
    }

    if let Some((min, max)) = state.occupation_limits() {
        let mut amount = state.occupation_amount();
        slider::draw_u32_slider(
            Rect::new(inner.x, inner.y + 96.0, inner.w * 0.62, 92.0),
            &mut amount,
            min,
            max,
            "Ocupación",
            theme,
            assets,
        );
        state.set_occupation_amount(amount);
        let can_confirm = state.can_confirm_occupation();
        let clicked = button::draw_button(
            Rect::new(inner.x + inner.w - 220.0, inner.y + 126.0, 210.0, 38.0),
            "Confirmar ocupación",
            can_confirm,
            theme,
            assets,
        )
        .clicked;
        if can_confirm && (clicked || is_key_pressed(KeyCode::Enter)) {
            state.confirm_occupation();
        }
    }
}
