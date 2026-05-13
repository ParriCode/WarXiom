use crate::core::constants::Resource;
use crate::core::game_manager::GameManager;
use crate::gui::assets::GuiAssets;
use crate::gui::floating::{recruit_tooltip, village_menu};
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::panels::{bottom_bar, top_bar};
use crate::gui::theme::GuiTheme;
use crate::gui::types::UiOutput;
use macroquad::prelude::*;

pub struct GameUi {
    pub bank_give_resource: Resource,
    pub bank_receive_resource: Resource,
    pub assets: GuiAssets,
    pub theme: GuiTheme,
}

impl GameUi {
    pub async fn new() -> Self {
        Self {
            bank_give_resource: Resource::Wood,
            bank_receive_resource: Resource::Stone,
            assets: GuiAssets::load().await,
            theme: GuiTheme::default(),
        }
    }

    pub fn wants_pointer_at(&self, state: &GameManager, pointer: Vec2) -> UiOutput {
        let (top, bottom, menu_rect) = self.ui_rects();
        let floating_active = state.can_show_village_menu() && state.selected_village().is_some();

        UiOutput {
            wants_pointer: top.contains(pointer)
                || bottom.contains(pointer)
                || (floating_active && menu_rect.contains(pointer)),
        }
    }

    pub fn map_pointer_bounds(&self) -> Rect {
        let (top, bottom, _) = self.ui_rects();
        let margin = 36.0;
        Rect::new(
            margin,
            top.y + top.h + margin,
            (screen_width() - margin * 2.0).max(0.0),
            (bottom.y - top.h - margin * 2.0).max(0.0),
        )
    }

    pub fn draw(
        &mut self,
        state: &mut GameManager,
        _current_hex_size: &mut f32,
        input: &UiInput,
    ) -> UiOutput {
        let theme = self.theme;
        let assets = &self.assets;
        let (top, bottom, menu_rect) = self.ui_rects();

        let top_hit = top_bar::draw_top_bar(top, state, &theme, assets, input);
        let bottom_hit = bottom_bar::draw_bottom_bar(
            bottom,
            &mut self.bank_give_resource,
            &mut self.bank_receive_resource,
            state,
            &theme,
            assets,
            input,
        );

        let floating_hit = village_menu::draw_village_menu(menu_rect, state, &theme, assets, input);

        if let Some((current, max)) = state.pending_recruitment_status() {
            recruit_tooltip::draw_recruit_tooltip(current, max, input.pointer, &theme, assets);
        }

        UiOutput {
            wants_pointer: top_hit || bottom_hit || floating_hit,
        }
    }

    fn ui_rects(&self) -> (Rect, Rect, Rect) {
        let top_h = screen_height().mul_add(0.11, 0.0).clamp(88.0, 112.0);
        let bottom_h = screen_height().mul_add(0.30, 0.0).clamp(285.0, 340.0);
        let top = layout::top_rect(top_h);
        let bottom = layout::bottom_rect(bottom_h);
        let menu_rect = Rect::new(screen_width() - 350.0, top.h + 14.0, 330.0, 130.0);

        (top, bottom, menu_rect)
    }
}
