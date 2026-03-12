use egui_macroquad::egui::debug_text::print;
use hexx::*;
use macroquad::prelude::*;

mod core;
mod gui;
mod render;

use core::constants::HEX_SIZE;
use core::world_manager::WorldManager;
use core::game_manager::GameManager;
use std::result;
use gui::menu::MenuResult;
use gui::menu::draw_main_menu;
use gui::panel::draw_gui;
use render::layout::Layout;

use crate::core::game_manager;
use crate::core::world::World;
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

    let mut game_manager :  Option<GameManager> = None; //::new(num_players); //Al manager luego se le passa un World

    loop {
        clear_background(Color::new(0.1, 0.1, 0.12, 1.0));

        match app_state {
            AppState::MainMenu => {
                
         //       if let result = draw_main_menu(&mut num_players){
                    let result = draw_main_menu(&mut num_players);
                    match result{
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
                        }
                //    }
                }
            
            }

            AppState::Playing => {
                
                // Actualizamos el layout
                layout.update(screen_width(), screen_height(), HEX_SIZE);

                // egui UI (Panel lateral/controles)

                let state = game_manager.as_mut().expect("El GameManager debería estar inicializado");
                let ui_out = draw_gui(&state);

                // Input del mundo (si egui no captura el mouse)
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
