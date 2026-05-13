use macroquad::prelude::*;

mod controllers;
mod core;
mod gui;
mod music;
mod render;

use controllers::ControlerManager;
use core::constants::HEX_SIZE;
use core::game_manager::{GameManager, TurnState};
use gui::config_panel::{ConfigPanelState, ConfigResult, draw_config_panel};
use gui::game_ui::GameUi;
use gui::load_panel::draw_load_panel;
use gui::menu::MenuResult;
use gui::menu::draw_main_menu;
use gui::types::ScreenMetrics;
use music::{MusicPlayer, SoundManager};
use render::layout::Layout;

use crate::core::builds::BuildKind;

// Definimos los estados posibles
enum AppState {
    LoadingMenuMusic,
    MainMenu,
    Config,
    Playing,
}

#[macroquad::main("Warxiom")]
async fn main() {
    // --- 1. Inicialización ---
    let mut app_state = AppState::LoadingMenuMusic; // Estado inicial de la aplicación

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
    let mut game_ui = GameUi::new().await;
    let mut config_panel_state = ConfigPanelState::default();
    let mut controller_manager = ControlerManager::new();

    let mut music_player = MusicPlayer::new();
    let mut sound_manager = SoundManager::new();
    music_player.begin_menu_load();

    // --- 2. Bucle principal del juego (Game Loop) ---
    loop {
        music_player.update();
        sound_manager.update();
        // Actualizar métricas por si la ventana cambia de tamaño
        ScreenMetrics::init(screen_width(), screen_height());
        // Limpiar la pantalla con el color de fondo en cada frame
        clear_background(Color::new(0.1, 0.1, 0.12, 1.0));

        // Máquina de estados principal de la aplicación
        match app_state {
            AppState::LoadingMenuMusic => {
                draw_load_panel();
                if music_player.menu_ready() {
                    music_player.play_menu();
                    app_state = AppState::MainMenu;
                }
            }
            //Estado jugando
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
                        music_player.play_game();
                        app_state = AppState::Playing;
                    }
                    MenuResult::Config => {
                        app_state = AppState::Config;
                    }
                    MenuResult::Quit => {
                        println!("Salir");
                        break;
                    } //    }
                }
            }
            AppState::Config => {
                match draw_config_panel(
                    &mut config_panel_state,
                    &mut music_player,
                    &mut sound_manager,
                    &mut controller_manager,
                ) {
                    ConfigResult::None => {}
                    ConfigResult::Back => {
                        app_state = AppState::MainMenu;
                    }
                }

                if is_key_pressed(KeyCode::Escape) {
                    app_state = AppState::MainMenu;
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
                        game_ui = GameUi::new().await;
                        music_player.play_menu();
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
                    // Calculamos primero si el ratón cae sobre la interfaz. El HUD se dibuja
                    // al final del frame para que el mapa no lo tape.
                    let ui_out = game_ui.wants_pointer(state);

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
                    //si el ratón no está bloqueado , entonces realizar mierda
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

                        //Comprobar si hay elementos construibles enfocados
                        let (hov_v, hov_e) = layout.get_hovered_builds(mx, my, hovered_hex);

                        //guardar información dle hover (Se sibuja luego en el layout)
                        state.set_hovered_vertex(hov_v);
                        state.set_hovered_edge(hov_e);

                        //disparar click izquierdo en el mapa
                        if is_mouse_button_pressed(MouseButton::Left) {
                            state.click_map(hovered_hex, hov_v, hov_e);
                        }
                    } else {
                        //Si el ratón se encuentra sobre la UI, restear su estado de hover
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
                    //Obtener eventos de juego
                    for event in state.drain_events() {
                        sound_manager.handle_game_event(event.clone());
                        music_player.handle_game_event(event);
                    }

                    // --- 7. Dibujado de Gráficos (Renderizado del Mundo) ---
                    layout.draw_world(state);
                    game_ui.draw(state, &mut current_hex_size);

                    // --- 8. Salir al Menú Principal ---
                    if is_key_pressed(KeyCode::Escape) {
                        music_player.play_menu();
                        app_state = AppState::MainMenu;
                    }
                }
            }
        }

        // --- 9. Fin del Frame ---
        // Esperar al siguiente frame
        next_frame().await;
    }
}
