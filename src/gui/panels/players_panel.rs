use crate::core::builds::{ROAD_ICON, SOLDIER_ICON, VillageType};
use crate::core::constants::Resource;
use crate::core::game_manager::GameManager;
use crate::gui::assets::{GuiAssets, draw_text_left};
use crate::gui::components::{panel, resource_chip};
use crate::gui::layout;
use crate::gui::theme::GuiTheme;
use macroquad::prelude::*;

pub fn draw_players_panel(rect: Rect, state: &GameManager, theme: &GuiTheme, assets: &GuiAssets) {
    panel::draw_panel_with_title(rect, "Jugadores", theme, assets);
    let inner = layout::inset(Rect::new(rect.x, rect.y + 28.0, rect.w, rect.h - 28.0), 8.0);
    let player_count = state.nations().len().max(1) as f32;
    let row_gap = 6.0;
    let row_h = ((inner.h - row_gap * (player_count - 1.0)) / player_count).clamp(56.0, 72.0);
    for (index, nation) in state.nations().iter().enumerate() {
        let row = Rect::new(
            inner.x,
            inner.y + index as f32 * (row_h + row_gap),
            inner.w,
            row_h,
        );
        if row.y + row.h > inner.y + inner.h {
            break;
        }
        let current = state.current_player_id() == Some(nation.id);
        draw_rectangle(
            row.x,
            row.y,
            row.w,
            row.h,
            if current {
                Color::from_rgba(38, 58, 78, 245)
            } else {
                theme.panel_bg_alt
            },
        );
        draw_rectangle_lines(
            row.x,
            row.y,
            row.w,
            row.h,
            if current { 2.0 } else { 1.0 },
            if current {
                theme.button_stroke_enabled
            } else {
                theme.panel_stroke
            },
        );
        draw_rectangle(row.x + 8.0, row.y + 9.0, 20.0, 20.0, nation.color);
        draw_text_left(
            &nation.name,
            row.x + 36.0,
            row.y + 25.0,
            20,
            theme.text,
            assets.regular_font(),
        );
        let soldiers: u32 = nation.soldiers.values().copied().sum();
        draw_player_stat_icons(
            row.x + 36.0,
            row.y + 47.0,
            &[
                ("\u{2b21}", nation.territories.len() as u32),
                (VillageType::VILLAGE.icon(), nation.villages.len() as u32),
                (ROAD_ICON, nation.roads.len() as u32),
                (SOLDIER_ICON, soldiers),
            ],
            nation.color,
            theme,
            assets,
        );
        //Dibujado de los recursos de los jugadores
        let resources = nation.all_resources();
        let resource_area_w = (row.w * 0.56).clamp(220.0, 340.0);
        let chip_w = ((resource_area_w - 4.0 * 4.0) / 5.0).clamp(40.0, 64.0);
        let chip_h = (row.h - 16.0).clamp(40.0, 56.0);
        let total_w = chip_w * 5.0 + 4.0 * 4.0;
        let start_x = row.x + row.w - total_w - 8.0;
        if start_x > row.x + 150.0 {
            for (resource_index, resource) in Resource::all().iter().enumerate() {
                let amount = resource
                    .storage_index()
                    .map_or(0, |storage_index| resources[storage_index]);
                resource_chip::draw_resource_chip(
                    Rect::new(
                        start_x + resource_index as f32 * (chip_w + 4.0),
                        row.y + (row.h - chip_h) * 0.5,
                        chip_w,
                        chip_h,
                    ),
                    resource.icon(),
                    None,
                    amount,
                    theme,
                    assets,
                );
            }
        }
    }
}

fn draw_player_stat_icons(
    x: f32,
    baseline_y: f32,
    stats: &[(&str, u32)],
    color: Color,
    theme: &GuiTheme,
    assets: &GuiAssets,
) {
    let mut cursor_x = x;
    let espacio_icono_cantidad_stats = 6.0; // Espacio de las letras sobre el icono del recursos
    //dibujar los iconos y luego la cantidad de cada recurso de los mismos
    for (icon, amount) in stats {
        draw_text_left(icon, cursor_x, baseline_y, 18, color, assets.icon_font());
        cursor_x +=
            measure_text(icon, assets.icon_font(), 17, 1.0).width + espacio_icono_cantidad_stats;

        let amount_text = amount.to_string();
        draw_text_left(
            &amount_text,
            cursor_x,
            baseline_y,
            28,
            theme.text_weak,
            assets.regular_font(),
        );
        cursor_x += measure_text(&amount_text, assets.regular_font(), 18, 1.0).width + 12.0;
    }
}
