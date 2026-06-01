use macroquad::prelude::*;

mod controllers;
mod core;
mod gui;
mod music;
mod render;

use controllers::Pointer;
use core::constants::HEX_SIZE;
use core::game_manager::{GameManager, MapPointerInput};
use gui::config_panel::{ConfigPanelState, ConfigResult, draw_config_panel};
use gui::game_ui::GameUi;
use gui::input::UiInput;
use gui::load_panel::draw_load_panel;
use gui::menu::draw_main_menu;
use gui::menu::{MenuResult, MenuState};
use gui::types::ScreenMetrics;
use music::{MusicPlayer, SoundManager};
use render::layout::Layout;
use render::pointer_layour;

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
    let mut menu_state = MenuState::default();
    let mut pointer = Pointer::new();
    let mut radial_menu_state = pointer_layour::RadialMenuState::default();
    let mut exit_confirm_open = false;
    let mut exit_confirm_accept_selected = false;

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
                let pointer_frame = pointer.update();
                let ui_input = UiInput::new(
                    pointer_frame.position,
                    pointer_frame.controls.primary_pressed,
                    pointer_frame.controls.ui_confirm_pressed,
                    pointer_frame.controls.scroll_delta,
                );
                //       if let result = draw_main_menu(&mut num_players){
                let result = draw_main_menu(
                    &mut num_players,
                    &mut menu_state,
                    &pointer_frame.controls,
                    &ui_input,
                );
                match result {
                    MenuResult::None => {}
                    MenuResult::StartGame => {
                        //Comienza el juego
                        //Se crea el mundo , y luego el WordManager lo mueve
                        //una única ejecución , se carga el manager del juego
                        game_manager = Some(GameManager::new(num_players));
                        exit_confirm_open = false;
                        exit_confirm_accept_selected = false;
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
                    pointer.controller_manager_mut(),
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
                // Pantalla de game over.

                //estado del juegp
                let state = game_manager.as_mut().unwrap();
                let mut pointer_frame = pointer.update(); //ACTUALIZAR CONTROLES AQUÏ , CAPTURA DE EVENTOS ; TODO
                //GAME_OVER  , ? esto lo debo de cambiar , arreglo rápido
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
                    if pointer_frame.controls.cancel_pressed {
                        game_manager = None;
                        game_ui = GameUi::new().await;
                        music_player.play_menu();
                        app_state = AppState::MainMenu;
                    }
                } else {
                    let ui_input = UiInput::new(
                        pointer_frame.position,
                        pointer_frame.controls.primary_pressed,
                        pointer_frame.controls.ui_confirm_pressed,
                        pointer_frame.controls.scroll_delta,
                    );
                    // si se pulsa cancelar y estamos en un menú radial siemplemente se sale de él
                    if pointer_frame.controls.cancel_pressed {
                        if pointer_frame.radial_menu_open {
                            pointer.close_radial_menu();
                            pointer_frame.radial_menu_open = false;
                        } else if exit_confirm_open {
                            //Si estamos en partida debe de salir una pantalla preguntado si de verdad desea salir
                            exit_confirm_open = false;
                        } else {
                            exit_confirm_open = true;
                            exit_confirm_accept_selected = false;
                        }
                        pointer_frame.controls.cancel_pressed = false;
                    }

                    if exit_confirm_open {
                        if pointer_frame.controls.ui_nav.x.abs() > 0.0 {
                            exit_confirm_accept_selected = pointer_frame.controls.ui_nav.x < 0.0;
                        }
                    }

                    // true si el puntero libre se encuentra dentro de la UI
                    let wants_ui_pointer = exit_confirm_open
                        || game_ui
                            .wants_pointer_at(state, ui_input.pointer)
                            .wants_pointer;
                    //delta de la cámara
                    if !exit_confirm_open {
                        map_offset += pointer_frame.controls.camera_delta;
                    }

                    //MENU RADIAL
                    if pointer_frame.radial_menu_open && !exit_confirm_open {
                        let radial_items = pointer_layour::radial_items(state, &radial_menu_state);
                        if !radial_items.is_empty() {
                            let nav = pointer_frame.controls.ui_nav;
                            if nav.length_squared() > 0.0 {
                                let next_index = pointer_layour::next_selection_index(
                                    pointer.radial_selection_index(),
                                    nav,
                                    state,
                                    &radial_menu_state,
                                );
                                pointer.set_radial_selection_index(next_index, radial_items.len());
                                pointer_frame.radial_selection_index =
                                    pointer.radial_selection_index();
                            }

                            if pointer_frame.controls.primary_pressed {
                                let index = pointer_frame
                                    .radial_selection_index
                                    .min(radial_items.len() - 1);
                                if radial_items[index].enabled {
                                    let should_close = pointer_layour::run_radial_action(
                                        radial_items[index].action,
                                        state,
                                        &mut radial_menu_state,
                                    );
                                    if should_close {
                                        pointer.close_radial_menu();
                                        pointer_frame.radial_menu_open = false;
                                    }
                                }
                                pointer_frame.controls.primary_pressed = false;
                            }
                        } else if pointer_frame.controls.primary_pressed {
                            pointer_frame.controls.primary_pressed = false;
                        }
                    }

                    if !exit_confirm_open
                        && !wants_ui_pointer
                        && state.pending_build() != Some(BuildKind::Soldier)
                        && pointer_frame.controls.zoom_delta != 0.0
                    {
                        current_hex_size += pointer_frame.controls.zoom_delta * 2.0;
                        current_hex_size = current_hex_size.clamp(10.0, 120.0);
                    }

                    layout.update(
                        screen_width(),
                        screen_height(),
                        current_hex_size,
                        -map_offset,
                    );
                    if wants_ui_pointer {
                        state.clear_pointer_target();
                    } else if pointer_frame.radial_menu_open {
                        state.clear_pointer_target();
                    //PUNTERO LIBRE
                    } else if pointer_frame.is_free {
                        //Si el puntero está libre significa que puedo moverlo como quier
                        //Transformar la posición del puntero a un hex que el gameManger entienda
                        let pointer_pos = pointer_frame.position;
                        let hovered_hex = layout.world_pos_to_hex(pointer_pos.x, pointer_pos.y);
                        let (hovered_vertex, hovered_edge) =
                            layout.get_hovered_builds(pointer_pos.x, pointer_pos.y, hovered_hex);
                        //INPUTS AL STATE , se le da el hover , y presionado
                        state.handle_map_pointer_input(
                            hovered_hex,
                            hovered_vertex,
                            hovered_edge,
                            MapPointerInput {
                                primary_pressed: pointer_frame.controls.primary_pressed,
                                scroll_delta: pointer_frame.controls.scroll_delta, //(rueda) del zooma (botón en el caso del mando)
                            },
                        );
                    } else {
                        //PUNTERO NO LIBRE
                        let target = layout.pointer_map_target(
                            pointer_frame.position,
                            pointer_frame.controls.selector_nav,
                            state,
                        );
                        let pointer_position = keep_map_target_in_view(
                            target.screen_position,
                            game_ui.map_pointer_bounds(),
                            &mut map_offset,
                        );
                        if pointer_position != target.screen_position {
                            layout.update(
                                screen_width(),
                                screen_height(),
                                current_hex_size,
                                -map_offset,
                            );
                        }
                        pointer.set_position(pointer_position);
                        pointer_frame.position = pointer_position;

                        state.handle_map_pointer_input(
                            target.hex,
                            target.vertex,
                            target.edge,
                            MapPointerInput {
                                primary_pressed: pointer_frame.controls.primary_pressed,
                                scroll_delta: pointer_frame.controls.scroll_delta, //(rueda) del zoom
                            },
                        );
                    }

                    if !exit_confirm_open && pointer_frame.controls.next_phase_pressed {
                        state.advance_or_roll_dice();
                    }
                    //Actualizar estados , ahora mismo solo actualiza el estado del banquero , (podría eliminar)
                    //TODO , eliminar sino es relevante actualizando el estado del banquero
                    state.update();
                    for event in state.drain_events() {
                        sound_manager.handle_game_event(event.clone());
                        music_player.handle_game_event(event);
                    }
                    //ahora si , dibujar primero el mundo , luego dibujar la UI , ambos deben de tener el estado del juego
                    layout.draw_world(state);
                    let hud_input = if exit_confirm_open {
                        UiInput::new(ui_input.pointer, false, false, 0.0)
                    } else {
                        ui_input
                    };
                    //UI  , dibujado
                    game_ui.draw(state, &mut current_hex_size, &hud_input);
                    pointer_layour::draw_pointer_layer(
                        &pointer_frame,
                        state,
                        &radial_menu_state,
                        &game_ui.assets,
                    );

                    if exit_confirm_open {
                        match draw_exit_confirmation(&ui_input, exit_confirm_accept_selected) {
                            ExitConfirmResult::None => {}
                            ExitConfirmResult::Stay => {
                                exit_confirm_open = false;
                            }
                            ExitConfirmResult::Exit => {
                                exit_confirm_open = false;
                                game_manager = None;
                                game_ui = GameUi::new().await;
                                music_player.play_menu();
                                app_state = AppState::MainMenu;
                            }
                        }
                    }
                }
            }
        }

        // --- 9. Fin del Frame ---
        // Esperar al siguiente frame
        next_frame().await;
    }
}

enum ExitConfirmResult {
    None,
    Stay,
    Exit,
}

fn draw_exit_confirmation(input: &UiInput, accept_selected: bool) -> ExitConfirmResult {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.52));

    let panel = Rect::new((sw - 420.0) * 0.5, (sh - 180.0) * 0.5, 420.0, 180.0);
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        Color::from_rgba(18, 22, 26, 245),
    );
    draw_rectangle_lines(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        2.0,
        Color::from_rgba(196, 226, 255, 235),
    );

    draw_centered_overlay_text(
        "Salir de la partida",
        panel.x + panel.w * 0.5,
        panel.y + 48.0,
        28,
        WHITE,
    );
    draw_centered_overlay_text(
        "¿Quieres volver al menú principal?",
        panel.x + panel.w * 0.5,
        panel.y + 82.0,
        18,
        Color::from_rgba(205, 214, 220, 255),
    );

    let yes = Rect::new(panel.x + 58.0, panel.y + 118.0, 130.0, 40.0);
    let no = Rect::new(panel.x + panel.w - 188.0, panel.y + 118.0, 130.0, 40.0);
    let yes_clicked = draw_overlay_button(yes, "Salir", accept_selected, input);
    let no_clicked = draw_overlay_button(no, "Cancelar", !accept_selected, input);

    if input.ui_confirm_pressed {
        return if accept_selected {
            ExitConfirmResult::Exit
        } else {
            ExitConfirmResult::Stay
        };
    }

    if yes_clicked {
        ExitConfirmResult::Exit
    } else if no_clicked {
        ExitConfirmResult::Stay
    } else {
        ExitConfirmResult::None
    }
}

fn keep_map_target_in_view(target: Vec2, bounds: Rect, map_offset: &mut Vec2) -> Vec2 {
    let mut overflow = Vec2::ZERO;
    let right = bounds.x + bounds.w;
    let bottom = bounds.y + bounds.h;

    if target.x < bounds.x {
        overflow.x = target.x - bounds.x;
    } else if target.x > right {
        overflow.x = target.x - right;
    }

    if target.y < bounds.y {
        overflow.y = target.y - bounds.y;
    } else if target.y > bottom {
        overflow.y = target.y - bottom;
    }

    if overflow == Vec2::ZERO {
        return target;
    }

    map_offset.x += overflow.x / (screen_width() * 0.5).max(1.0);
    map_offset.y += overflow.y / (screen_height() * 0.5).max(1.0);
    target - overflow
}

fn draw_overlay_button(rect: Rect, label: &str, selected: bool, input: &UiInput) -> bool {
    let hovered = input.contains(rect);
    let fill = if hovered || selected {
        Color::from_rgba(42, 92, 142, 255)
    } else {
        Color::from_rgba(36, 42, 48, 255)
    };
    let stroke = if selected {
        Color::from_rgba(255, 226, 82, 255)
    } else {
        Color::from_rgba(126, 150, 168, 255)
    };

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if selected { 2.5 } else { 1.5 },
        stroke,
    );
    draw_centered_overlay_text(label, rect.x + rect.w * 0.5, rect.y + 26.0, 20, WHITE);

    hovered && input.primary_pressed
}

fn draw_centered_overlay_text(text: &str, center_x: f32, baseline_y: f32, size: u16, color: Color) {
    let dims = measure_text(text, None, size, 1.0);
    draw_text_ex(
        text,
        center_x - dims.width * 0.5,
        baseline_y,
        TextParams {
            font_size: size,
            color,
            ..Default::default()
        },
    );
}
