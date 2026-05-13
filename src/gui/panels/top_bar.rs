use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::components::panel;
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::panels::{dice_panel, game_state_panel, resources_panel};
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_top_bar(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) -> bool {
    panel::draw_panel(rect, theme);
    let inner = layout::inset(rect, 8.0);
    let gap = 8.0;
    let resources_w = (inner.w * 0.35).clamp(340.0, 460.0);
    let dice_w = 220.0;
    let state_w = (inner.w - resources_w - dice_w - gap * 2.0).max(260.0);
    let rects = layout::split_horizontal(inner, &[resources_w, dice_w, state_w], gap);
    resources_panel::draw_resources_panel(rects[0], state, theme, assets);
    dice_panel::draw_dice_panel(rects[1], state, theme, assets, input);
    game_state_panel::draw_game_state_panel(rects[2], state, theme, assets, input);
    input.contains(rect)
}
