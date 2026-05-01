use crate::core::constants;
use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::{panel, resource_chip};
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_resources_panel(rect: Rect, state: &GameManager, theme: &GuiTheme, assets: &GuiAssets) {
    panel::draw_panel_with_title(rect, "Recursos", theme, assets);
    let resources = state
        .current_player_id()
        .and_then(|id| state.nations().get(id))
        .map(|nation| nation.all_resources())
        .unwrap_or([0; 5]);
    let inner = layout::inset(Rect::new(rect.x, rect.y + 28.0, rect.w, rect.h - 28.0), 7.0);
    let gap = 6.0;
    let chip_w = ((inner.w - gap * 4.0) / 5.0).max(60.0);
    for (index, resource) in constants::Resource::all().iter().enumerate() {
        let chip = Rect::new(
            inner.x + index as f32 * (chip_w + gap),
            inner.y,
            chip_w,
            inner.h,
        );
        let amount = resource.storage_index().map_or(0, |index| resources[index]);
        resource_chip::draw_resource_chip(chip, resource.icon(), None, amount, theme, assets);
    }
}
