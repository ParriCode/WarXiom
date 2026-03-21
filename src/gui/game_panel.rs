use std::iter::Inspect;

use crate::core::constants::WORLD_RADIUS;
use crate::core::game_manager::GameManager;
use crate::core::world_manager::WorldManager;
use crate::gui::types::UiOutput;

//Estados de juegos
// 1 Guardado

pub struct GamePanel {}

impl GamePanel {
    pub fn new() -> Self {
        Self {}
    }

    /// Dibujar el panel del juego, proporciona información en tiempo real de la partida
    pub fn draw(&self, state: &GameManager, current_hex_size: &mut f32) -> UiOutput {
        let mut out = UiOutput::default();

        egui_macroquad::ui(|ctx| {
            out.wants_pointer = ctx.wants_pointer_input();

            egui_macroquad::egui::SidePanel::left("Panel de Control")
                .resizable(false)
                .default_width(250.0)
                .show(ctx, |ui| {
                // Sección Zoom
                ui.group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("👁️ Vista");
                    });
                    ui.add(
                        egui_macroquad::egui::Slider::new(current_hex_size, 10.0..=120.0)
                            .text("Zoom"),
                    );
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                // Sección 1: Gestión de Turno
                self.ui_turn_info(ui, state);

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                // Sección 2: El Inspector de Terreno
                self.ui_hex_inspector(ui, state);

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                // Sección 3: Gestión de Naciones
                self.ui_nations_list(ui, state);
            });
        });

        out
    }

    /// Dibuja la información del turno actual
    fn ui_turn_info(&self, ui: &mut egui_macroquad::egui::Ui, state: &GameManager) {
        ui.group(|ui| {
            ui.vertical_centered(|ui| {
                ui.heading("⏳ Turno Actual");
            });
            let message = state.read_message().unwrap_or("Preparando...".to_string());
            ui.label(egui_macroquad::egui::RichText::new(message).strong().size(16.0));
            
            if let Some(player_id) = state.current_player_id() {
                if ui.button("Finalizar Turno").clicked() {
                    // Nota: para hacer esto realmente funcional necesitaría una referencia mutable de state
                    // o emitir un evento que maneje main.rs. Por ahora es un placeholder visual o que llama
                    // a un closure si existiera.
                    println!("El jugador {} intentó finalizar el turno", player_id);
                }
            }
        });
    }

    /// Dibuja la información del hexágono seleccionado
    fn ui_hex_inspector(&self, ui: &mut egui_macroquad::egui::Ui, state: &GameManager) {
        ui.group(|ui| {
            ui.vertical_centered(|ui| {
                ui.heading("🔍 Inspector");
            });
            // El mensaje del estado se movió a ui_turn_info
            match state.selected_hex() {
                Some(hex) => {
                    ui.label(format!("Coordenadas: [q:{}, r:{}]", hex.x, hex.y));
                    // Aquí podrías añadir: ui.label(format!("Tipo: {}", tile.type));
                }
                None => {
                    ui.colored_label(
                        egui_macroquad::egui::Color32::GRAY,
                        "Selecciona un hexágono",
                    );
                }
            }
        });
    }

    /// Itera y dibuja cada nación
    fn ui_nations_list(&self, ui: &mut egui_macroquad::egui::Ui, state: &GameManager) {
        ui.label(egui_macroquad::egui::RichText::new("Naciones").strong());

        for nation in state.nations() {
            let color = egui_macroquad::egui::Color32::from_rgb(
                (nation.color.r * 255.0) as u8,
                (nation.color.g * 255.0) as u8,
                (nation.color.b * 255.0) as u8,
            );
            let header_title = egui_macroquad::egui::RichText::new(&nation.name).color(color);

            egui_macroquad::egui::CollapsingHeader::new(header_title)
                .default_open(true)
                .show(ui, |ui| {
                    self.ui_nation_stats(ui, nation);
                    ui.add_space(4.0);
                    self.ui_nation_resources(ui, nation);
                });
        }
    }

    /// Muestra los numeritos rápidos (aldeas, territorios...)
    fn ui_nation_stats(
        &self,
        ui: &mut egui_macroquad::egui::Ui,
        nation: &crate::core::nation::Nation,
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("🏰 {}", nation.villages.len()));
            ui.label(format!("🗺️ {}", nation.territories.len()));
            ui.label(format!("🛣️ {}", nation.roads.len()));
        });
    }

    /// Tabla de recursos de la nación
    fn ui_nation_resources(
        &self,
        ui: &mut egui_macroquad::egui::Ui,
        nation: &crate::core::nation::Nation,
    ) {
        egui_macroquad::egui::Grid::new(format!("res_{}", nation.name))
            .num_columns(2)
            .spacing([20.0, 4.0])
            .show(ui, |ui| {
                let names = ["Oro", "Madera", "Piedra", "Hierro", "Comida"];
                let icons = ["💰", "🪵", "🪨", "⛓️", "🍞"];
                let res = nation.all_resources();

                for i in 0..5 {
                    ui.label(format!("{} {}", icons[i], names[i]));
                    ui.label(egui_macroquad::egui::RichText::new(res[i].to_string()).strong());
                    ui.end_row();
                }
            });
    }
}
