use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::{button, dice, label, panel, slider};
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_attack_panel(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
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
        let dice_size = 38.0;
        let gap = 7.0;
        let attack_area = Rect::new(inner.x, dice_y, inner.w * 0.5 - 8.0, dice_size);
        let defense_area = Rect::new(
            inner.x + inner.w * 0.5 + 8.0,
            dice_y,
            inner.w * 0.5 - 8.0,
            dice_size,
        );
        draw_combat_dice_group(
            attack_area,
            &combat.attack_dice,
            dice_size,
            gap,
            Color::from_rgba(168, 42, 42, 255),
            theme,
            assets,
        );
        draw_combat_dice_group(
            defense_area,
            &combat.defense_dice,
            dice_size,
            gap,
            Color::from_rgba(44, 94, 184, 255),
            theme,
            assets,
        );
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
        println!("OCUPANDO , AHORA SE DEBERIA DE SELECCIONAR");
        slider::draw_u32_slider(
            Rect::new(inner.x, inner.y + 96.0, inner.w * 0.62, 92.0),
            &mut amount,
            min,
            max,
            "Ocupación",
            theme,
            assets,
            input,
        );
        state.set_occupation_amount(amount);
        let can_confirm = state.can_confirm_occupation();
        let clicked = button::draw_button(
            Rect::new(inner.x + inner.w - 220.0, inner.y + 126.0, 210.0, 38.0),
            "Confirmar ocupación",
            can_confirm,
            theme,
            assets,
            input,
        )
        .clicked;
        if can_confirm && (clicked || is_key_pressed(KeyCode::Enter)) {
            state.confirm_occupation();
        }
    }
}

fn draw_combat_dice_group(
    area: Rect,
    rolls: &[Option<u8>],
    dice_size: f32,
    gap: f32,
    fill: Color,
    theme: &GuiTheme,
    assets: &GuiAssets,
) {
    let total_w = rolls.len() as f32 * dice_size + rolls.len().saturating_sub(1) as f32 * gap;
    let start_x = area.x + (area.w - total_w).max(0.0) * 0.5;

    for (i, roll) in rolls.iter().enumerate() {
        dice::draw_colored_die(
            Rect::new(
                start_x + i as f32 * (dice_size + gap),
                area.y,
                dice_size,
                dice_size,
            ),
            *roll,
            fill,
            theme,
            assets,
        );
    }
}
