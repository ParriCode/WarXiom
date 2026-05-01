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

use crate::core::builds::BuildKind;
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
    // --- 1. Inicialización ---
    let mut app_state = AppState::MainMenu; // Estado inicial de la aplicación

    // Inicializamos el sistema de dibujado del mapa (layout) y las métricas de pantalla
    let mut layout = Layout::new(screen_width(), screen_height(), HEX_SIZE).await;
    ScreenMetrics::init(screen_width(), screen_height());

    // Variables globales de configuración y estado visual
    let mut num_players: u32 = 2;
    let mut current_hex_size = HEX_SIZE;
    let mut map_offset = vec2(0.0, 0.0); // Desplazamiento de la cámara para el paneo

    // El núcleo lógico del juego; se instanciará al iniciar una partida
    let mut game_manager: Option<GameManager> = None;

    // El panel de interfaz gráfica (UI)
    let mut game_panel = GamePanel::new();
    // --- 2. Bucle principal del juego (Game Loop) ---
    loop {
        // Actualizar métricas por si la ventana cambia de tamaño
        ScreenMetrics::init(screen_width(), screen_height());
        // Limpiar la pantalla con el color de fondo en cada frame
        clear_background(Color::new(0.1, 0.1, 0.12, 1.0));

        // Máquina de estados principal de la aplicación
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
                if state.is_game_over() {
                    layout.update(
                        screen_width(),
                        screen_height(),
                        current_hex_size,
                        -map_offset,
                    );
                    state.update();
                    layout.draw_world(state);

                    let exit_clicked = state.winner_name().map_or(false, |winner_name| {
                        layout.draw_victory_overlay(&winner_name)
                    });
                    if exit_clicked {
                        break;
                    }
                    if is_key_pressed(KeyCode::Escape) {
                        game_manager = None;
                        game_panel = GamePanel::new();
                        app_state = AppState::MainMenu;
                    }
                } else {
                    // pasos que sigue el flujo de ejecución del juego son los siguientes
                    // 1. leer los inputs
                    // 2. convertir click en vertex/edge si es necesario
                    // 3. llamar al gameManager.on_clicked() (si es necesario)
                    // 4. Realizar update del manajer
                    // 5. dibujar
                    // --- 1. Interfaz de Usuario (UI) ---
                    // Dibujamos el panel de juego (Egui). Esto nos devuelve información sobre si el ratón
                    // está interactuando con la interfaz o con el fondo (el mapa).
                    let ui_out = game_panel.draw(state, &mut current_hex_size);

                    // --- 2. Input de Cámara (Navegación por el mapa) ---
                    // Paneo (arrastrar con el click derecho)
                    if is_mouse_button_down(MouseButton::Right) {
                        map_offset += mouse_delta_position();
                    }

                    // Zoom (rueda del ratón), solo si el ratón no está sobre una ventana de la interfaz
                    // y no estamos ajustando reclutamiento.
                    if !ui_out.wants_pointer && state.pending_build() != Some(BuildKind::Soldier) {
                        let (_, wy) = mouse_wheel();
                        if wy != 0.0 {
                            current_hex_size += wy * 2.0;
                            current_hex_size = current_hex_size.clamp(10.0, 120.0); // Limites de zoom
                        }
                    }

                    // --- 3. Actualizar Motor de Dibujado (Layout) ---
                    // Le pasamos el nuevo tamaño, zoom y offset calculado
                    layout.update(
                        screen_width(),
                        screen_height(),
                        current_hex_size,
                        -map_offset,
                    );

                    // --- 4. Interacción con el Mapa ---
                    // Si el ratón no está bloqueado por la UI, procesamos interacciones en el mundo 3D/2D
                    if !ui_out.wants_pointer {
                        let (mx, my) = mouse_position();

                        // Convertimos coordenadas de pantalla a la coordenada hexagonal lógica
                        let hovered_hex = layout.world_pos_to_hex(mx, my);
                        state.set_selected_hex(Some(hovered_hex));
                        state.clamp_pending_recruitment_to_current_hex();

                        if state.pending_build() == Some(BuildKind::Soldier) {
                            let (_, wy) = mouse_wheel();
                            if wy != 0.0 {
                                state.adjust_pending_recruitment(wy.signum() as i32);
                            }
                        }

                        // Comprobamos si estamos enfocando elementos construibles (vértices o aristas)
                        let (hov_v, hov_e) = layout.get_hovered_builds(mx, my, hovered_hex);

                        // Guardamos la información del foco (hover) en el estado del juego para dibujarla luego
                        state.set_hovered_vertex(hov_v);
                        state.set_hovered_edge(hov_e);

                        // Disparamos la acción de "click izquierdo" en el mapa
                        if is_mouse_button_pressed(MouseButton::Left) {
                            state.click_map(hovered_hex, hov_v, hov_e);
                        }
                    } else {
                        // Si el ratón está sobre la UI, reseteamos las interacciones en el mapa
                        state.set_selected_hex(None);
                        state.set_hovered_vertex(None);
                        state.set_hovered_edge(None);
                    }

                    // --- 5. Atajos de Teclado Globales ---
                    if is_key_pressed(KeyCode::Space) {
                        // Lógica para avanzar la fase del turno con la barra espaciadora
                        if state.current_turn_state() == Some(TurnState::RollDice) {
                            if state.dice_rolled() {
                                state.next_state(); // Si ya tiramos, pasamos a la siguiente fase
                            } else {
                                println!("Presionada tirada de dados");
                                state.roll_dice(); // Si no, tiramos dados
                            }
                        } else {
                            state.next_state(); // Pasar de fase en cualquier otro momento
                        }
                    }

                    // --- 6. Actualización Lógica del Juego ---
                    // Aquí el modelo procesa su estado interno (economía, finales de partida, etc.)
                    state.update();

                    // --- 7. Dibujado de Gráficos (Renderizado del Mundo) ---
                    layout.draw_world(state);

                    // --- 8. Salir al Menú Principal ---
                    if is_key_pressed(KeyCode::Escape) {
                        app_state = AppState::MainMenu;
                    }
                }
            }
        }

        // --- 9. Fin del Frame ---
        // Dibujamos todo lo de egui (UI) por encima del juego
        egui_macroquad::draw();
        // Esperar al siguiente frame
        next_frame().await;
    }
}
