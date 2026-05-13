use crate::core::constants::Resource;
use crate::core::game_manager::GameManager;
use crate::gui::assets::{GuiAssets, draw_text_centered};
use crate::gui::components::{button, label, panel, resource_chip};
use crate::gui::input::UiInput;
use crate::gui::layout;
use crate::gui::theme::{GuiTheme, resource_color};
use macroquad::prelude::*;

pub fn draw_bank_panel(
    rect: Rect,
    bank_give_resource: &mut Resource,
    bank_receive_resource: &mut Resource,
    state: &mut GameManager,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) {
    panel::draw_panel_with_title(rect, "Banco", theme, assets);
    let inner = layout::inset(Rect::new(rect.x, rect.y + 28.0, rect.w, rect.h - 28.0), 8.0);
    label::draw_weak_label(
        Rect::new(inner.x, inner.y, inner.w, 18.0),
        "Entregas",
        16,
        theme,
        assets,
    );
    draw_resource_selector(
        Rect::new(inner.x, inner.y + 24.0, inner.w, 38.0),
        bank_give_resource,
        theme,
        assets,
        input,
    );
    label::draw_weak_label(
        Rect::new(inner.x, inner.y + 70.0, inner.w, 18.0),
        "Recibes",
        16,
        theme,
        assets,
    );
    draw_resource_selector(
        Rect::new(inner.x, inner.y + 90.0, inner.w, 38.0),
        bank_receive_resource,
        theme,
        assets,
        input,
    );

    let quote = state
        .bank_trade_price(*bank_give_resource, *bank_receive_resource)
        .map(|(give, receive)| format!("{give}:{receive}"))
        .unwrap_or_else(|| "sin cambio".to_owned());
    label::draw_label(
        Rect::new(inner.x, inner.y + 134.0, inner.w, 20.0),
        &format!("Tasa {quote}"),
        18,
        theme,
        assets,
    );

    let bank_amount = state.bank_resource(*bank_receive_resource);
    resource_chip::draw_resource_chip(
        Rect::new(inner.x, inner.y + 158.0, inner.w, 48.0),
        bank_receive_resource.icon(),
        Some("Banco"),
        bank_amount,
        theme,
        assets,
    );

    let can_trade =
        state.can_trade_with_bank_resources(*bank_give_resource, *bank_receive_resource);
    if button::draw_button(
        Rect::new(inner.x, rect.y + rect.h - 48.0, inner.w, 38.0),
        "Comerciar",
        can_trade,
        theme,
        assets,
        input,
    )
    .clicked
    {
        let _ = state.trade_with_bank(*bank_give_resource, *bank_receive_resource);
    }
}

fn draw_resource_selector(
    rect: Rect,
    selected: &mut Resource,
    theme: &GuiTheme,
    assets: &GuiAssets,
    input: &UiInput,
) {
    let resources = Resource::all();
    let gap = 4.0;
    let w = (rect.w - gap * 4.0) / 5.0;
    for (index, resource) in resources.into_iter().enumerate() {
        let child = Rect::new(rect.x + index as f32 * (w + gap), rect.y, w, rect.h);
        let is_selected = *selected == resource;
        let hovered = input.contains(child);
        let fill = if is_selected {
            theme.button_enabled
        } else if hovered {
            theme.panel_stroke
        } else {
            theme.panel_bg_alt
        };
        draw_rectangle(child.x, child.y, child.w, child.h, fill);
        draw_rectangle_lines(
            child.x,
            child.y,
            child.w,
            child.h,
            if is_selected { 2.0 } else { 1.0 },
            if is_selected {
                theme.button_stroke_enabled
            } else {
                theme.panel_stroke
            },
        );
        draw_text_centered(
            resource.icon(),
            child,
            25,
            resource_color(resource),
            assets.icon_font(),
        );
        let result = button::ButtonResult {
            clicked: hovered && input.primary_pressed,
            hovered,
        };
        if result.clicked {
            *selected = resource;
        }
    }
}
