use macroquad::prelude::*;

#[derive(Default)]
struct UiState {
    line_thickness: f32,
    rect_w: f32,
    rect_h: f32,
    circle_r: f32,
    bg_rgba: [f32; 4],
    show_ui: bool,
}

fn rgba_to_mq(c: [f32; 4]) -> Color {
    Color::new(c[0], c[1], c[2], c[3])
}

#[macroquad::main("BasicShapes + egui")]
async fn main() {
    let mut st = UiState {
        line_thickness: 15.0,
        rect_w: 120.0,
        rect_h: 60.0,
        circle_r: 15.0,
        bg_rgba: [0.0, 0.0, 1.0, 1.0],
        show_ui: true,
    };

    loop {
        clear_background(rgba_to_mq(st.bg_rgba));

        // --- UI ---
        let mut egui_wants_input = false;
        egui_macroquad::ui(|ctx| {
            egui_wants_input = ctx.wants_pointer_input() || ctx.wants_keyboard_input();

            if st.show_ui {
                egui_macroquad::egui::Window::new("Controles")
                    .default_pos([10.0, 10.0])
                    .show(ctx, |ui| {
                        ui.checkbox(&mut st.show_ui, "Mostrar UI");
                        ui.separator();

                        ui.add(
                            egui_macroquad::egui::Slider::new(&mut st.line_thickness, 1.0..=40.0)
                                .text("Grosor línea"),
                        );

                        ui.add(
                            egui_macroquad::egui::Slider::new(&mut st.rect_w, 20.0..=400.0)
                                .text("Rect ancho"),
                        );
                        ui.add(
                            egui_macroquad::egui::Slider::new(&mut st.rect_h, 20.0..=200.0)
                                .text("Rect alto"),
                        );

                        ui.add(
                            egui_macroquad::egui::Slider::new(&mut st.circle_r, 5.0..=80.0)
                                .text("Radio círculo"),
                        );

                        ui.separator();
                        ui.label("Fondo (RGBA):");
                        ui.add(egui_macroquad::egui::Slider::new(&mut st.bg_rgba[0], 0.0..=1.0).text("R"));
                        ui.add(egui_macroquad::egui::Slider::new(&mut st.bg_rgba[1], 0.0..=1.0).text("G"));
                        ui.add(egui_macroquad::egui::Slider::new(&mut st.bg_rgba[2], 0.0..=1.0).text("B"));
                        ui.add(egui_macroquad::egui::Slider::new(&mut st.bg_rgba[3], 0.0..=1.0).text("A"));

                        ui.separator();
                        ui.small(format!("egui captura input: {egui_wants_input}"));
                    });
            } else {
                // mini botón para reabrir UI
                egui_macroquad::egui::Area::new(egui_macroquad::egui::Id::new("open_ui"))

                    .fixed_pos([10.0, 10.0])
                    .show(ctx, |ui| {
                        if ui.button("Abrir UI").clicked() {
                            st.show_ui = true;
                        }
                    });
            }
        });

        // --- Input del juego (ejemplo) ---
        if !egui_wants_input && is_key_pressed(KeyCode::Escape) {
            break;
        }

        // --- Dibujo macroquad ---
        draw_line(40.0, 40.0, 100.0, 200.0, st.line_thickness, BLUE);

        draw_rectangle(
            screen_width() / 2.0 - st.rect_w / 2.0,
            100.0,
            st.rect_w,
            st.rect_h,
            GREEN,
        );

        draw_circle(
            screen_width() - (st.circle_r + 15.0),
            screen_height() - (st.circle_r + 15.0),
            st.circle_r,
            YELLOW,
        );

        draw_text("IT WORKS!", 20.0, 40.0, 30.0, DARKGRAY);

        // --- Render de egui encima ---
        egui_macroquad::draw();

        next_frame().await;
    }
}
