use hexx::*;
use macroquad::prelude::*;

mod core;
mod gui;
mod render;

use core::constants::HEX_SIZE;
use core::world_manager::WorldManager;
use render::layout::Layout;

use gui::panel::draw_gui;

#[macroquad::main("Macroquad + Hexx + Egui")]
async fn main() {
    let mut state = WorldManager::default();
    let mut layout = Layout::new(screen_width(), screen_height(), HEX_SIZE);

    loop {
        clear_background(Color::new(0.1, 0.1, 0.12, 1.0));

        // Actualizamos el layout (por si cambia el tamaño de ventana)
        layout.update(screen_width(), screen_height(), HEX_SIZE);

        // egui UI
        let ui_out = draw_gui(&mut state);

        // Input del mundo (si egui no captura el mouse)
        if !ui_out.wants_pointer {
            let (mx, my) = mouse_position();
            state.set_selected_hex(layout.world_pos_to_hex(mx, my));
        }

        // Render unificado
        layout.draw_world(&state);

        egui_macroquad::draw();
        next_frame().await;
    }
}
