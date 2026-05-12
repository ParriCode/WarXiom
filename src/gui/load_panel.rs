use macroquad::prelude::*;

pub fn draw_load_panel() {
    let w = screen_width();
    let h = screen_height();
    let t = get_time() as f32;

    clear_background(Color::from_rgba(10, 14, 17, 255));

    let panel_w = (w * 0.48).clamp(280.0, 520.0);
    let panel_h = 148.0;
    let panel = Rect::new((w - panel_w) * 0.5, (h - panel_h) * 0.5, panel_w, panel_h);

    draw_rectangle(
        panel.x + 8.0,
        panel.y + 10.0,
        panel.w,
        panel.h,
        Color::from_rgba(0, 0, 0, 90),
    );
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        Color::from_rgba(18, 22, 26, 245),
    );
    draw_rectangle_lines(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        2.0,
        Color::from_rgba(126, 210, 92, 220),
    );

    draw_centered_text(
        "WARXIOM",
        panel.x + panel.w * 0.5,
        panel.y + 48.0,
        38,
        Color::from_rgba(232, 246, 221, 255),
    );
    draw_centered_text(
        "Cargando musica",
        panel.x + panel.w * 0.5,
        panel.y + 82.0,
        18,
        Color::from_rgba(156, 178, 162, 255),
    );

    let bar = Rect::new(panel.x + 34.0, panel.y + 108.0, panel.w - 68.0, 10.0);
    draw_rectangle(
        bar.x,
        bar.y,
        bar.w,
        bar.h,
        Color::from_rgba(39, 46, 52, 255),
    );

    let pulse = 0.35 + 0.65 * ((t * 2.8).sin() * 0.5 + 0.5);
    draw_rectangle(
        bar.x,
        bar.y,
        bar.w * pulse,
        bar.h,
        Color::from_rgba(46, 130, 255, 255),
    );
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
