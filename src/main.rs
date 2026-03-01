use macroquad::prelude::*;

// 1. Definimos el estado de nuestra UI
struct State {
    color: [f32; 3],
    radius: f32,
}

#[macroquad::main("Egui en Macroquad")]
async fn main() {
    // Inicializamos el estado
    let mut state = State {
        color: [1.0, 0.5, 0.0], // Naranja inicial
        radius: 50.0,
    };

    loop {
        clear_background(BLACK);

        // 2. Dibujamos la UI de egui
        egui_macroquad::ui(|ctx| {
            egui_macroquad::egui::Window::new("Panel de Control").show(ctx, |ui| {
                ui.label("¡Hola desde Egui!");
                
                // Slider para el radio
                ui.add(egui_macroquad::egui::Slider::new(&mut state.radius, 10.0..=200.0).text("Radio"));
                
                // Selector de color
                ui.color_edit_button_rgb(&mut state.color);
            });
        });

        // 3. Dibujamos elementos de Macroquad usando el estado de la UI
        draw_circle(
            screen_width() / 2.0,
            screen_height() / 2.0,
            state.radius,
            Color::new(state.color[0], state.color[1], state.color[2], 1.0),
        );

        // 4. ¡IMPORTANTE! Renderizar egui al final para que aparezca encima
        egui_macroquad::draw();

        next_frame().await;
    }
}