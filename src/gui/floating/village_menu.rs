use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::{button, label, panel};
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_village_menu(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) -> bool {
    if !state.can_show_village_menu() || state.selected_village().is_none() {
        return false;
    }

    panel::draw_panel_with_title(rect, "Edificio", theme, assets);
    let inner = layout::inset(
        Rect::new(rect.x, rect.y + 24.0, rect.w, rect.h - 24.0),
        10.0,
    );
    if let Some(village_type) = state.selected_village_type() {
        label::draw_label(
            Rect::new(inner.x, inner.y, inner.w, 20.0),
            &format!("{:?}", village_type),
            20,
            theme,
            assets,
        );
    }

    let can_upgrade = state.can_upgrade_selected_village();
    if button::draw_button(
        Rect::new(inner.x, inner.y + 44.0, inner.w, 40.0),
        "Mejorar",
        can_upgrade,
        theme,
        assets,
        input,
    )
    .clicked
    {
        state.upgrade_selected_village();
    }

    input.contains(rect)
}
