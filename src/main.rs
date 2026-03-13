use egui_macroquad::egui::debug_text::print;
use egui_macroquad::macroquad::miniquad::{self, EventHandler};

use hexx::*;
use macroquad::prelude::*;

mod core;
mod gui;
mod render;

use core::constants::HEX_SIZE;
use core::game_manager::GameManager;
use core::world_manager::WorldManager;
use gui::game_panel::GamePanel;
use gui::menu::MenuResult;
use gui::menu::draw_main_menu;
use render::layout::Layout;
use std::result;

use crate::core::game_manager;
use crate::core::world::World;
use crate::gui::game_panel;
// Definimos los estados posibles
enum AppState {
    MainMenu,
    Playing,
}

#[macroquad::main("Macroquad + Hexx + Egui")]
async fn main() {
    let mut app_state = AppState::MainMenu; // Empezamos en el menú

    //  let world = World::default();

    let mut layout = Layout::new(screen_width(), screen_height(), HEX_SIZE);

    let mut num_players: u32 = 2;
    let mut current_hex_size = HEX_SIZE;

    let mut game_manager: Option<GameManager> = None; //::new(num_players); //Al manager luego se le passa un World

    let mut game_panel = GamePanel::new();

    let mut map_offset = vec2(0.0, 0.0);
    let mut dragging_map = false;
    loop {
        clear_background(Color::new(0.1, 0.1, 0.12, 1.0));

        match app_state {
            AppState::MainMenu => {
                //       if let result = draw_main_menu(&mut num_players){
                let result = draw_main_menu(&mut num_players);
                match result {
                    MenuResult::None => {}
                    MenuResult::StartGame => {
                        //Comienza el juego
                        //Se crea el mundo , y luego el WordManager lo mueve
                        //una única ejecución , se carga el manager del juego
                        game_manager = Some(GameManager::new(num_players));
                        app_state = AppState::Playing;
                    }
                    MenuResult::Quit => {
                        println!("Salir");
                    } //    }
                }
            }

            AppState::Playing => {
                let state = game_manager
                    .as_mut()
                    .expect("El GameManager debería estar inicializado");
                println!(
                    "{} {}",
                    is_mouse_button_pressed(MouseButton::Left),
                    is_mouse_button_down(MouseButton::Left)
                );
               
               
                //let ev = MiniquadInputEvent::MouseButtonDown {
                //    x: 100.0,
                //    y: 200.0,
                //    btn: miniquad::MouseButton::Left,
                //};
//
                //ev.repeat(&mut handler);
               
//               
//                let ui_out = game_panel.draw(state, &mut current_hex_size);
//
//                let (mx, my) = mouse_position();
//                let mouse_inside =
//                    mx >= 0.0 && mx <= screen_width() && my >= 0.0 && my <= screen_height();
//
//                // iniciar drag solo dentro de ventana y fuera de UI
//                if mouse_inside
//                    && !ui_out.wants_pointer
//                    && is_mouse_button_pressed(MouseButton::Left)
//                {
//                    dragging_map = true;
//                }
//
//                // cancelar drag si sales de la ventana
//                if !mouse_inside {
//                    dragging_map = false;
//                }
//
//                // mover mientras dure el drag
//                if dragging_map {
//                    if mouse_inside && is_mouse_button_down(MouseButton::Left) {
//                        map_offset += mouse_delta_position();
//                    } else {
//                        dragging_map = false;
//                    }
//                }

                // Input del mundo (si egui no captura el mouse)
                if !ui_out.wants_pointer {
                    let (_, wy) = mouse_wheel();
                    if wy != 0.0 {
                        current_hex_size += wy * 2.0;
                        current_hex_size = current_hex_size.clamp(10.0, 120.0);
                    }
                }

                // Actualizamos el layout ANTES de medir el world_pos_to_hex
                layout.update(
                    screen_width(),
                    screen_height(),
                    current_hex_size,
                    -map_offset,
                );

                // Determinar el hexágono seleccionado después de actualizar el layout
                if !ui_out.wants_pointer {
                    let (mx, my) = mouse_position();
                    state.set_selected_hex(layout.world_pos_to_hex(mx, my));
                }

                // Render del mapa
                layout.draw_world(state);

                // Tecla opcional para volver al menú
                if is_key_pressed(KeyCode::Escape) {
                    app_state = AppState::MainMenu;
                }
            }
        }

        egui_macroquad::draw();
        next_frame().await;
    }
}
