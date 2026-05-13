// src/gui/menu.rs
use crate::controllers::pointer::PointerControls;
use crate::gui::input::UiInput;
use macroquad::prelude::*;

const MENU_FOCUS_COUNT: usize = 4;

pub enum MenuResult {
    None,
    StartGame,
    Config,
    Quit,
}

#[derive(Default)]
pub struct MenuState {
    focus_index: usize,
}

#[derive(Clone, Copy)]
struct MenuMetrics {
    scale: f32,
    panel: Rect,
    margin: f32,
    title_size: u16,
    subtitle_size: u16,
    label_size: u16,
    player_size: u16,
    start_size: u16,
    quit_size: u16,
    player_button: Vec2,
    player_gap: f32,
    start_button: Vec2,
    quit_button: Vec2,
}

pub fn draw_main_menu(
    num_players: &mut u32,
    menu_state: &mut MenuState,
    controls: &PointerControls,
    input: &UiInput,
) -> MenuResult {
    *num_players = (*num_players).clamp(2, 4);
    handle_menu_controls(num_players, menu_state, controls);
    draw_menu_background();

    let metrics = menu_metrics();
    draw_menu_panel(metrics);

    let mut res = MenuResult::None;
    let center_x = metrics.panel.x + metrics.panel.w * 0.5;
    let mut y = metrics.panel.y + metrics.margin;

    y += metrics.title_size as f32;
    draw_centered_text(
        "WARXIOM",
        center_x,
        y,
        metrics.title_size,
        Color::from_rgba(232, 246, 221, 255),
    );

    y += 24.0 * metrics.scale;
    draw_centered_text(
        "Conquista hexagonal",
        center_x,
        y,
        metrics.subtitle_size,
        Color::from_rgba(156, 178, 162, 255),
    );

    y += 34.0 * metrics.scale;
    draw_centered_text(
        "Jugadores",
        center_x,
        y,
        metrics.label_size,
        Color::from_rgba(221, 229, 218, 255),
    );

    y += 18.0 * metrics.scale;
    let selector_y = y;
    draw_player_selector(
        num_players,
        metrics,
        selector_y,
        menu_state.focus_index == 0,
        input,
    );

    y += metrics.player_button.y + 28.0 * metrics.scale;
    let start_rect = centered_rect(center_x, y, metrics.start_button);
    if draw_button(
        start_rect,
        "Iniciar partida",
        metrics.start_size,
        Color::from_rgba(126, 210, 92, 255),
        Color::from_rgba(13, 18, 16, 255),
        Color::from_rgba(198, 244, 124, 255),
        menu_state.focus_index == 1,
        input,
    ) {
        res = MenuResult::StartGame;
    }
    if menu_state.focus_index == 1 && controls.ui_confirm_pressed {
        res = MenuResult::StartGame;
    }

    y += metrics.player_button.y + 12.0 * metrics.scale;
    let config_rect = centered_rect(center_x, y, metrics.start_button);

    if draw_button(
        config_rect,
        "Configuracion",
        metrics.start_size,
        Color::from_rgba(126, 210, 92, 255),
        Color::from_rgba(13, 18, 16, 255),
        Color::from_rgba(198, 244, 124, 255),
        menu_state.focus_index == 2,
        input,
    ) {
        res = MenuResult::Config;
    }
    if menu_state.focus_index == 2 && controls.ui_confirm_pressed {
        res = MenuResult::Config;
    }

    y += metrics.start_button.y + 48.0 * metrics.scale;
    let quit_rect = centered_rect(center_x, y, metrics.quit_button);
    if draw_button(
        quit_rect,
        "Salir",
        metrics.quit_size,
        Color::from_rgba(42, 48, 52, 255),
        Color::from_rgba(191, 201, 196, 255),
        Color::from_rgba(90, 101, 96, 255),
        menu_state.focus_index == 3,
        input,
    ) {
        res = MenuResult::Quit;
    }
    if menu_state.focus_index == 3 && controls.ui_confirm_pressed {
        res = MenuResult::Quit;
    }

    res
}

fn handle_menu_controls(
    num_players: &mut u32,
    menu_state: &mut MenuState,
    controls: &PointerControls,
) {
    let nav = controls.ui_nav;

    if nav.y < 0.0 {
        menu_state.focus_index = menu_state.focus_index.saturating_sub(1);
    } else if nav.y > 0.0 {
        menu_state.focus_index = (menu_state.focus_index + 1).min(MENU_FOCUS_COUNT - 1);
    }

    if menu_state.focus_index == 0 {
        if nav.x < 0.0 {
            *num_players = num_players.saturating_sub(1).clamp(2, 4);
        } else if nav.x > 0.0 {
            *num_players = (*num_players + 1).clamp(2, 4);
        }
    }
}

fn menu_metrics() -> MenuMetrics {
    let w = screen_width();
    let h = screen_height();
    let scale = (w / 920.0).min(h / 560.0).clamp(0.62, 1.0);
    let max_panel_w = (w - 28.0).max(280.0);
    let max_panel_h = (h - 28.0).max(240.0);
    let panel_w = (450.0 * scale).clamp(280.0, max_panel_w);
    let panel_h = (500.0 * scale).clamp(240.0, max_panel_h);
    let panel = Rect::new((w - panel_w) * 0.5, (h - panel_h) * 0.5, panel_w, panel_h);

    MenuMetrics {
        scale,
        panel,
        margin: 28.0 * scale,
        title_size: (48.0 * scale).round() as u16,
        subtitle_size: (16.0 * scale).round() as u16,
        label_size: (17.0 * scale).round() as u16,
        player_size: (30.0 * scale).round() as u16,
        start_size: (21.0 * scale).round() as u16,
        quit_size: (15.0 * scale).round() as u16,
        player_button: vec2(86.0 * scale, 62.0 * scale),
        player_gap: 10.0 * scale,
        start_button: vec2(250.0 * scale, 48.0 * scale),
        quit_button: vec2(120.0 * scale, 32.0 * scale),
    }
}

fn draw_menu_panel(metrics: MenuMetrics) {
    let panel = metrics.panel;
    draw_rectangle(
        panel.x + 8.0 * metrics.scale,
        panel.y + 10.0 * metrics.scale,
        panel.w,
        panel.h,
        Color::from_rgba(0, 0, 0, 80),
    );
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        Color::from_rgba(18, 22, 26, 238),
    );
    draw_rectangle_lines(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        2.0,
        Color::from_rgba(126, 210, 92, 220),
    );
    draw_line(
        panel.x + 18.0 * metrics.scale,
        panel.y + panel.h - 16.0 * metrics.scale,
        panel.x + panel.w - 18.0 * metrics.scale,
        panel.y + panel.h - 16.0 * metrics.scale,
        2.0,
        Color::from_rgba(46, 130, 255, 110),
    );
}

fn draw_player_selector(
    num_players: &mut u32,
    metrics: MenuMetrics,
    y: f32,
    focused: bool,
    input: &UiInput,
) {
    let total_width = metrics.player_button.x * 3.0 + metrics.player_gap * 2.0;
    let mut x = metrics.panel.x + (metrics.panel.w - total_width) * 0.5;

    for players in 2..=4 {
        let selected = *num_players == players;
        let rect = Rect::new(x, y, metrics.player_button.x, metrics.player_button.y);
        let fill = if selected {
            Color::from_rgba(46, 130, 255, 255)
        } else {
            Color::from_rgba(39, 46, 52, 245)
        };
        let border = if selected {
            Color::from_rgba(190, 222, 255, 255)
        } else {
            Color::from_rgba(82, 94, 101, 255)
        };

        if draw_button(
            rect,
            &players.to_string(),
            metrics.player_size,
            fill,
            WHITE,
            border,
            focused && selected,
            input,
        ) {
            *num_players = players;
        }

        x += metrics.player_button.x + metrics.player_gap;
    }
}

fn draw_button(
    rect: Rect,
    label: &str,
    font_size: u16,
    fill: Color,
    text_color: Color,
    border: Color,
    focused: bool,
    input: &UiInput,
) -> bool {
    let hovered = input.contains(rect);
    let button_fill = if hovered {
        Color::new(
            (fill.r + 0.08).min(1.0),
            (fill.g + 0.08).min(1.0),
            (fill.b + 0.08).min(1.0),
            fill.a,
        )
    } else {
        fill
    };

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, button_fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, border);
    if focused {
        draw_focus_rect(rect);
    }
    draw_centered_text_in_rect(label, rect, font_size, text_color);

    hovered && input.primary_pressed
}

fn draw_focus_rect(rect: Rect) {
    draw_rectangle_lines(
        rect.x - 4.0,
        rect.y - 4.0,
        rect.w + 8.0,
        rect.h + 8.0,
        3.0,
        Color::from_rgba(255, 226, 82, 255),
    );
}

fn centered_rect(center_x: f32, y: f32, size: Vec2) -> Rect {
    Rect::new(center_x - size.x * 0.5, y, size.x, size.y)
}

fn draw_centered_text(text: &str, center_x: f32, baseline_y: f32, font_size: u16, color: Color) {
    let dims = measure_text(text, None, font_size, 1.0);
    draw_text_ex(
        text,
        center_x - dims.width * 0.5,
        baseline_y,
        TextParams {
            font_size,
            color,
            ..Default::default()
        },
    );
}

fn draw_centered_text_in_rect(text: &str, rect: Rect, font_size: u16, color: Color) {
    let dims = measure_text(text, None, font_size, 1.0);
    let x = rect.x + (rect.w - dims.width) * 0.5;
    let y = rect.y + (rect.h + dims.height) * 0.5 - dims.offset_y * 0.35;
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font_size,
            color,
            ..Default::default()
        },
    );
}

fn draw_menu_background() {
    let w = screen_width();
    let h = screen_height();
    let t = get_time() as f32;

    clear_background(Color::from_rgba(11, 15, 18, 255));
    draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(17, 24, 27, 255));
    draw_rectangle(
        0.0,
        h * 0.58,
        w,
        h * 0.42,
        Color::from_rgba(35, 39, 31, 255),
    );

    let band_color = Color::from_rgba(126, 210, 92, 26);
    draw_line(-80.0, h * 0.16, w + 80.0, h * 0.02, 18.0, band_color);
    draw_line(-80.0, h * 0.84, w + 80.0, h * 0.98, 18.0, band_color);

    let radius = 42.0;
    let x_step = radius * 1.52;
    let y_step = radius * 1.32;
    let start_x = -radius;
    let start_y = -radius;
    let cols = (w / x_step).ceil() as i32 + 4;
    let rows = (h / y_step).ceil() as i32 + 4;

    for row in 0..rows {
        for col in 0..cols {
            let x = start_x + col as f32 * x_step + if row % 2 == 0 { 0.0 } else { x_step * 0.5 };
            let y = start_y + row as f32 * y_step;
            let wave = ((row as f32 * 0.7 + col as f32 * 0.35 + t * 0.9).sin() + 1.0) * 0.5;
            let color = match (row + col) % 5 {
                0 => Color::new(0.18, 0.48, 0.22, 0.34 + wave * 0.08),
                1 => Color::new(0.15, 0.44, 0.68, 0.28 + wave * 0.08),
                2 => Color::new(0.47, 0.43, 0.34, 0.28 + wave * 0.06),
                3 => Color::new(0.34, 0.38, 0.34, 0.24 + wave * 0.06),
                _ => Color::new(0.40, 0.20, 0.14, 0.22 + wave * 0.05),
            };

            draw_poly(x, y, 6, radius, 30.0, color);
            draw_poly_lines(x, y, 6, radius, 30.0, 2.0, Color::from_rgba(6, 9, 10, 110));
        }
    }

    draw_rectangle(0.0, 0.0, w, 4.0, Color::from_rgba(126, 210, 92, 120));
    draw_rectangle(0.0, h - 4.0, w, 4.0, Color::from_rgba(46, 130, 255, 100));
}
