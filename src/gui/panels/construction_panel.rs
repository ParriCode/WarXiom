use crate::core::builds::{BuildCost, BuildKind};
use crate::core::constants::Resource;
use crate::core::game_manager::GameManager;
use crate::gui::assets::{GuiAssets, draw_text_centered, draw_text_left};
use crate::gui::components::panel;
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::theme::{GuiTheme, resource_color};
use macroquad::prelude::*;

pub fn draw_construction_panel(
    rect: Rect,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) {
    panel::draw_panel_with_title(rect, "Construcción", theme, assets);
    let inner = layout::inset(Rect::new(rect.x, rect.y + 34.0, rect.w, rect.h - 34.0), 8.0);
    let gap = 8.0;
    let card_w = ((inner.w - gap * 2.0) / 3.0).max(120.0);
    for (index, build) in BuildKind::ALL.iter().enumerate() {
        let card_rect = Rect::new(
            inner.x + index as f32 * (card_w + gap),
            inner.y,
            card_w,
            inner.h,
        );
        draw_build_card(card_rect, state, *build, theme, assets, input);
    }
}

fn draw_build_card(
    rect: Rect,
    state: &mut GameManager,
    build: BuildKind,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) {
    panel::draw_panel(rect, theme);
    let inner = layout::inset(rect, 10.0);
    let player_color = current_player_color(state).unwrap_or(theme.text);
    draw_text_left(
        build.icon(),
        inner.x + 4.0,
        inner.y + 68.0,
        60,
        player_color,
        assets.icon_font(),
    );
    draw_text_left(
        build.name(),
        inner.x + 74.0,
        inner.y + 32.0,
        30,
        theme.text,
        assets.regular_font(),
    );
    draw_wrapped_description(
        build.description(),
        Rect::new(inner.x + 74.0, inner.y + 42.0, inner.w - 80.0, 82.0),
        theme,
        assets,
    );
    draw_text_left(
        "Coste:",
        inner.x,
        inner.y + inner.h - 62.0,
        22,
        theme.text_weak,
        assets.regular_font(),
    );
    draw_build_cost_icons(
        build.cost(),
        inner.x + 82.0,
        inner.y + inner.h - 62.0,
        theme,
        assets,
    );
    let selected = state.pending_build() == Some(build);
    let can_buy = state.can_start_purchase(build);
    let label = if selected { "Colocando" } else { "Construir" };
    let button_rect = Rect::new(inner.x, inner.y + inner.h - 44.0, inner.w, 40.0);
    let enabled = can_buy || selected;
    let hovered = enabled && input.contains(button_rect);
    let fill = if !enabled {
        theme.button_disabled
    } else if hovered {
        theme.button_hovered
    } else {
        theme.button_enabled
    };
    let stroke = if enabled {
        theme.button_stroke_enabled
    } else {
        theme.button_stroke_disabled
    };
    draw_rectangle(
        button_rect.x,
        button_rect.y,
        button_rect.w,
        button_rect.h,
        fill,
    );
    draw_rectangle_lines(
        button_rect.x,
        button_rect.y,
        button_rect.w,
        button_rect.h,
        1.5,
        stroke,
    );
    draw_text_centered(label, button_rect, 28, theme.text, assets.regular_font());
    if hovered && input.primary_pressed {
        state.start_purchase(build);
    }
}

fn draw_wrapped_description(text: &str, rect: Rect, theme: &GuiTheme, assets: &GuiAssets) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut line = String::new();
    let mut y = rect.y + 22.0;
    let line_h = 23.0;

    for word in words {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        let dims = measure_text(&candidate, assets.regular_font(), 20, 1.0);
        if dims.width > rect.w && !line.is_empty() {
            draw_text_left(&line, rect.x, y, 20, theme.text_weak, assets.regular_font());
            line = word.to_owned();
            y += line_h;
            if y > rect.y + rect.h {
                return;
            }
        } else {
            line = candidate;
        }
    }

    if !line.is_empty() && y <= rect.y + rect.h {
        draw_text_left(&line, rect.x, y, 20, theme.text_weak, assets.regular_font());
    }
}

fn draw_build_cost_icons(
    cost: BuildCost,
    x: f32,
    baseline_y: f32,
    theme: &GuiTheme,
    assets: &GuiAssets,
) {
    let mut cursor_x = x;
    let mut drew_any = false;

    for (resource, amount) in Resource::all().into_iter().zip(cost) {
        if amount == 0 {
            continue;
        }

        let amount_text = amount.to_string();
        draw_text_left(
            &amount_text,
            cursor_x,
            baseline_y,
            22,
            theme.text,
            assets.regular_font(),
        );
        cursor_x += measure_text(&amount_text, assets.regular_font(), 22, 1.0).width + 4.0;

        draw_text_left(
            resource.icon(),
            cursor_x,
            baseline_y + 1.0,
            23,
            resource_color(resource),
            assets.icon_font(),
        );
        cursor_x += measure_text(resource.icon(), assets.icon_font(), 23, 1.0).width + 14.0;
        drew_any = true;
    }

    if !drew_any {
        draw_text_left(
            "Gratis",
            x,
            baseline_y,
            22,
            theme.text,
            assets.regular_font(),
        );
    }
}

fn current_player_color(state: &GameManager) -> Option<Color> {
    let player_id = state.current_player_id()?;
    state
        .nations()
        .iter()
        .find(|nation| nation.id == player_id)
        .map(|nation| nation.color)
}
