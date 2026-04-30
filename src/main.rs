use egui_macroquad::egui::debug_text::print;
use egui_macroquad::macroquad::miniquad::{self, EventHandler};

use hexx::*;
use macroquad::prelude::*;

mod core;
mod gui;
mod render;

use core::constants::HEX_SIZE;
use core::game_manager::{GameManager, TurnState};
use gui::game_panel::GamePanel;
use gui::menu::MenuResult;
use gui::menu::draw_main_menu;
use gui::types::ScreenMetrics;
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

    let mut layout = Layout::new(screen_width(), screen_height(), HEX_SIZE).await;
    ScreenMetrics::init(screen_width(), screen_height());
    let mut num_players: u32 = 2;
    let mut current_hex_size = HEX_SIZE;

    let mut game_manager: Option<GameManager> = None; //::new(num_players); //Al manager luego se le passa un World

    let mut game_panel = GamePanel::new();

    let mut map_offset = vec2(0.0, 0.0);
    loop {
        ScreenMetrics::init(screen_width(), screen_height());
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
                        break;
                    } //    }
                }
            }

            AppState::Playing => {
                let state = game_manager.as_mut().unwrap();
                // pasos que sigue el flujo de ejecución del juego son los siguientes
                // 1. leer los inputs
                // 2. convertir click en vertex/edge si es necesario
                // 3. llamar al gameManager.on_clicked() (si es necesario)
                // 4. Realizar update del manajer
                // 5. dibujar
                // 1. UI
                let ui_out = game_panel.draw(state, &mut current_hex_size);

                // 2. Input cámara
                if is_mouse_button_down(MouseButton::Right) {
                    map_offset += mouse_delta_position();
                }

                if !ui_out.wants_pointer {
                    let (_, wy) = mouse_wheel();
                    if wy != 0.0 {
                        current_hex_size += wy * 2.0;
                        current_hex_size = current_hex_size.clamp(10.0, 120.0);
                    }
                }

                // 3. Recalcular layout
                layout.update(
                    screen_width(),
                    screen_height(),
                    current_hex_size,
                    -map_offset,
                );

                // 4. Leer puntero y convertir a coords del juego
                if !ui_out.wants_pointer {
                    let (mx, my) = mouse_position();
                    let hovered_hex = layout.world_pos_to_hex(mx, my);

                    state.set_selected_hex(Some(hovered_hex));

                    let (hov_v, hov_e) = layout.get_hovered_builds(mx, my, hovered_hex);

                    // 5. Guardar hover
                    state.set_hovered_vertex(hov_v);
                    state.set_hovered_edge(hov_e);

                    // 6. Disparar evento click
                    if is_mouse_button_pressed(MouseButton::Left) {
                        state.click_map(hovered_hex, hov_v, hov_e);
                    }
                } else {
                    state.set_selected_hex(None);
                    state.set_hovered_vertex(None);
                    state.set_hovered_edge(None);
                }

                if is_key_pressed(KeyCode::Space) {
                    if state.current_turn_state() == Some(TurnState::RollDice) {
                        if state.dice_rolled() {
                            state.next_state();
                        } else {
                            println!("Presionada tirada de dados");
                            state.roll_dice();
                        }
                    } else {
                        state.next_state();
                    }
                }

                // 7. Update lógica
                state.update();

                // 8. Render
                layout.draw_world(state);

                if is_key_pressed(KeyCode::Escape) {
                    app_state = AppState::MainMenu;
                }
            }
        }

        egui_macroquad::draw();
        next_frame().await;
    }
}
