use hexx::*;
use macroquad::prelude::*;

mod core;
mod gui;
mod render;

use core::constants::HEX_SIZE;
use core::hexgrid::{make_layout, pick_hex_at};
use core::state::WorldState;

use gui::panel::draw_gui;
use render::world::draw_world;

#[macroquad::main("Macroquad + Hexx + Egui")]
async fn main() {
    let mut state = WorldState::default();
    // let layout = make_layout(screen_width(), screen_height(), HEX_SIZE);
    loop {
        clear_background(Color::new(0.1, 0.1, 0.12, 1.0));

        // Create hex layout
        let layout = make_layout(screen_width(), screen_height(), HEX_SIZE);

        // egui UI
        let ui_out = draw_gui(&mut state);

        // Input del mundo (si egui no captura el mouse)
        if !ui_out.wants_pointer {
            let (mx, my) = mouse_position();
            state.set_selected_hex(pick_hex_at(&layout, mx, my));
        }

        // Render
        draw_world(&layout, &state);
        egui_macroquad::draw();
        next_frame().await;
    }
}
