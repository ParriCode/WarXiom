use egui_macroquad::egui::debug_text::print;
use hexx::*;
use macroquad::prelude::*;

mod core;
mod gui;
mod render;



use core::constants::HEX_SIZE;
use core::world_manager::WorldManager;
use render::layout::Layout;
use gui::panel::draw_gui;
use gui::menu::draw_main_menu;
use gui::menu::MenuResult;
// Definimos los estados posibles
enum AppState {
    MainMenu,
    Playing,
}

#[macroquad::main("Macroquad + Hexx + Egui")]
async fn main() {
    let mut app_state = AppState::MainMenu; // Empezamos en el menú
    let mut state = WorldManager::default();
    let mut layout = Layout::new(screen_width(), screen_height(), HEX_SIZE);

    let mut num_players : u32 = 2;

    loop {
        clear_background(Color::new(0.1, 0.1, 0.12, 1.0));

        match app_state {
            AppState::MainMenu => {
                let result = draw_main_menu(&mut num_players);
                match result {
                    MenuResult::None =>  {}
                    MenuResult::StartGame =>  { app_state = AppState::Playing;}
                    MenuResult::Quit =>  { println!("Salir");}
                }
                // Lógica del Menú
              /*  egui_macroquad::ui(|ctx| {
                    egui_macroquad::egui::CentralPanel::default().show(ctx, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(50.0);
                            ui.heading("WARXIOM");
                            ui.add_space(20.0);
                            
                            

                            if ui.button("Nueva Partida").clicked() {
                                // Aquí podrías resetear el WorldManager si quisieras
                                app_state = AppState::Playing;
                            }

                            
                            
                            if ui.button("Salir").clicked() {
                                std::process::exit(0);
                            }
                        });
                    });
                }); */
            }

            AppState::Playing => {
                // Actualizamos el layout
                layout.update(screen_width(), screen_height(), HEX_SIZE);

                // egui UI (Panel lateral/controles)
                let ui_out = draw_gui(&mut state);

                // Input del mundo (si egui no captura el mouse)
                if !ui_out.wants_pointer {
                    let (mx, my) = mouse_position();
                    state.set_selected_hex(layout.world_pos_to_hex(mx, my));
                }

                // Render del mapa
                layout.draw_world(&state);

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