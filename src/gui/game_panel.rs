use crate::core::builds::{
    BuildCost, ROAD_COST, ROAD_ICON, SOLDIER_COST, SOLDIER_ICON, VillageType,
};
use crate::core::constants;
use crate::core::game_manager::GameManager;
use crate::gui::types::{ScreenMetrics, UiOutput};
use egui_macroquad::egui;
use egui_macroquad::egui::{FontFamily, RichText, Ui};

// --- Constantes de Iconografía y Textos ---
// Se utilizan códigos Unicode de Nerd Fonts para la interfaz visual.
const NERD_FONT_KEY: &str = "nerd_font";
const NERD_GAME_STATE_ICON: &str = "\u{f11ef}";
const ROAD_DESC: &'static str = "Las carreteras permiten expandir el imperio";
const TOWN_DESC: &'static str = "Crea villas para hacer crecer tu imperio";
const SOLDIER_DESC: &'static str = "Crear soldado que luche por tu imperio";


#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderState {
    #[default]
    Economy,
    Military,
    Both,
}

impl RenderState {
    pub fn show_economy(self) -> bool {
        matches!(self, RenderState::Economy | RenderState::Both)
    }

    pub fn show_military(self) -> bool {
        matches!(self, RenderState::Military | RenderState::Both)
    }
}


pub struct GamePanel {}

impl GamePanel {
    pub fn new() -> Self {
        Self {}
    }

    /// Punto de entrada principal para renderizar la interfaz de usuario del juego.
    /// Gestiona la disposición de los paneles superior (recursos) y inferior (construcción).
    pub fn draw(&self, state: &GameManager, _current_hex_size: &mut f32) -> UiOutput {
        let mut out = UiOutput::default();

        egui_macroquad::ui(|ctx| {
            // Inyectamos la fuente personalizada antes de cualquier renderizado
            self.ensure_nerd_font(ctx);
            out.wants_pointer = ctx.wants_pointer_input();

            // Cálculos de dimensiones basados en ScreenMetrics para adaptabilidad
            let top_panel_height = ScreenMetrics::height(10.0).max(80.0);
            let bottom_panel_height = ScreenMetrics::height(25.0).max(220.0);
            let small_gap = ScreenMetrics::width(0.3).max(5.0);
            let resource_state_gap = ScreenMetrics::width(38.0);

            // --- PANEL SUPERIOR: Información de Recursos y Estado ---
            egui_macroquad::egui::TopBottomPanel::top("panel_recursos")
                .resizable(false)
                .max_height(top_panel_height)
                .show(ctx, |ui| {
                    let active_resources = state
                        .current_player_id()
                        .and_then(|id| state.nations().get(id))
                        .map(|nation| nation.all_resources())
                        .unwrap_or([0; 5]);

                    ui.add_space(ScreenMetrics::height(0.5).max(5.0));
                    ui.horizontal(|ui| {
                        // 🔹 BLOQUE IZQUIERDO: Visualización de los 5 recursos básicos
                        ui.horizontal(|ui| {
                            for (index, resource) in constants::Resource::all().iter().enumerate() {
                                if index > 0 {
                                    ui.add_space(small_gap);
                                }
                                self.resource_group(
                                    ui,
                                    resource.icon(),
                                    resource.name(),
                                    active_resources[index],
                                );
                            }
                        });

                        // Espaciador flexible para empujar el estado del juego a la derecha
                        ui.add_space(resource_state_gap);

                        // 🔹 BLOQUE DERECHO: Información del turno y fase actual
                        self.game_state_group(ui, state);
                    });
                });

            // --- PANEL INFERIOR: Centro de Control y Construcción ---
            egui_macroquad::egui::TopBottomPanel::bottom("panel_control")
                .resizable(false)
                .min_height(bottom_panel_height)
                .max_height(bottom_panel_height)
                .show(ctx, |ui| {
                    let h = ui.available_height();
                    let banker_width = ScreenMetrics::width(8.0).max(120.0);
                    let panel_gap = ScreenMetrics::width(1.0).max(12.0);
                    let card_gap = ScreenMetrics::width(0.6).max(8.0);
                    let player_count = state.nations().len().max(1) as f32;
                    let available_width = ui.available_width();
                    let max_players_panel_width = (available_width * 0.42).max(220.0);
                    let players_panel_width = ((player_count * 180.0)
                        + ((player_count - 1.0) * card_gap))
                        .clamp(220.0, max_players_panel_width);
                    let construction_area_width =
                        (available_width - banker_width - players_panel_width - (panel_gap * 4.0))
                            .max(420.0);
                    let construction_card_width =
                        ((construction_area_width - (card_gap * 2.0)) / 3.0).clamp(165.0, 245.0);

                    ui.with_layout(egui::Layout::left_to_right(egui::Align::BOTTOM), |ui| {
                        // 1. Columna de Mercado/Banquero (Precios de intercambio)
                        ui.allocate_ui_with_layout(
                            egui::vec2(banker_width, h),
                            egui::Layout::top_down(egui::Align::Center),
                            |ui| {
                                self.back_prices_group(ui);
                                ui.add_space(ScreenMetrics::height(0.8).max(8.0));
                                ui.label("Precios");
                            },
                        );

                        ui.add_space(panel_gap);
                        ui.separator();
                        ui.add_space(panel_gap);

                        // 2. Área de Construcción: Muestra cartas interactivas para crear unidades/edificios
                        ui.allocate_ui_with_layout(
                            egui::vec2(construction_area_width, h),
                            egui::Layout::left_to_right(egui::Align::Min),
                            |ui| {
                                // Carta: Carretera
                                ui.allocate_ui(egui::vec2(construction_card_width, 0.0), |ui| {
                                    self.construcion_group(
                                        ui,
                                        ROAD_ICON,
                                        "Carretera",
                                        ROAD_DESC,
                                        ROAD_COST,
                                    );
                                });

                                ui.add_space(card_gap);

                                // Carta: Villa
                                ui.allocate_ui(egui::vec2(construction_card_width, 0.0), |ui| {
                                    self.construcion_group(
                                        ui,
                                        VillageType::VILLAGE.icon(),
                                        "Villa",
                                        TOWN_DESC,
                                        VillageType::VILLAGE.cost(),
                                    );
                                });

                                ui.add_space(card_gap);

                                // Carta: Ejército
                                ui.allocate_ui(egui::vec2(construction_card_width, 0.0), |ui| {
                                    self.construcion_group(
                                        ui,
                                        SOLDIER_ICON,
                                        "Ejercito",
                                        SOLDIER_DESC,
                                        SOLDIER_COST,
                                    );
                                });
                            },
                        );

                        ui.add_space(panel_gap);
                        ui.separator();
                        ui.add_space(panel_gap);

                        ui.allocate_ui_with_layout(
                            egui::vec2(players_panel_width, h),
                            egui::Layout::left_to_right(egui::Align::Min),
                            |ui| {
                                self.other_players_panel(ui, state);
                            },
                        );
                    });
                });
        });

        out
    }

    /// Dibuja un widget de recurso individual con icono y cantidad.
    fn resource_group(&self, ui: &mut Ui, icon: &str, desc: &str, amount: u32) {
        ui.group(|ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(ScreenMetrics::width(0.3).max(5.0));
                // Icono grande de Nerd Font
                self.icon_font_text(ui, icon, ScreenMetrics::height(2.6).clamp(22.0, 32.0));
                ui.add_space(ScreenMetrics::width(0.3).max(5.0));

                ui.vertical(|ui| {
                    ui.label(RichText::new(desc).strong()); // Nombre del recurso
                    ui.label(format!("{}", amount)); // Cantidad disponible
                });
            });
        });
    }

    /// Widget para los precios del banquero (Pendiente de lógica de datos)
    fn back_prices_group(&self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.label("precios del banquero");
        });
    }

    /// Helper genérico para renderizar texto usando la fuente Monospace (donde reside Nerd Font)
    fn icon_font_text(&self, ui: &mut Ui, icon: &str, size: f32) {
        ui.label(RichText::new(icon).size(size).family(FontFamily::Monospace));
    }

    /// Muestra el estado global de la partida (Jugador activo, fase y notificaciones)
    fn game_state_group(&self, ui: &mut egui_macroquad::egui::Ui, state: &GameManager) {
        use egui_macroquad::egui::{Color32, Frame, RichText, Stroke};

        Frame::group(ui.style())
            .stroke(Stroke::new(1.0, Color32::from_gray(90)))
            .show(ui, |ui| {
                // Layout inverso (Derecha a Izquierda) para alinearse al borde derecho de la pantalla
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        let player = state
                            .current_player_id()
                            .map(|id| format!("Turno {}", id + 1))
                            .unwrap_or_else(|| "Turno".to_owned());
                        let phase = state.turn_state_label().unwrap_or("Sin fase");

                        ui.label(RichText::new(player).strong());
                        ui.label(format!("Fase: {}", phase));

                        // Mensajes de log/sistema rápidos
                        if let Some(message) = state.read_message() {
                            ui.label(RichText::new(message).small().weak());
                        }
                    });
                    self.icon_font_text(
                        ui,
                        NERD_GAME_STATE_ICON,
                        ScreenMetrics::height(2.6).clamp(22.0, 32.0),
                    );
                });
            });
    }

    /// Crea una "tarjeta" de construcción que incluye icono, descripción, coste y botón de acción.
    fn construcion_group(&self, ui: &mut Ui, icon: &str, name: &str, desc: &str, cost: BuildCost) {
        let card_width = ui.available_width().clamp(165.0, 245.0);
        let card_height = 160.0;

        ui.allocate_ui(egui::vec2(card_width, card_height), |ui| {
            egui::Frame::new()
                .fill(egui::Color32::from_gray(40))
                .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
                .corner_radius(4.0)
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_width(card_width);

                    ui.vertical(|ui| {
                        // 🔹 FILA SUPERIOR
                        ui.horizontal(|ui| {
                            // ICONO
                            ui.allocate_ui(egui::vec2(60.0, 60.0), |ui| {
                                ui.centered_and_justified(|ui| {
                                    self.icon_font_text(ui, icon, 80.0);
                                });
                            });

                            ui.add_space(20.0);

                            // TEXTO
                            ui.vertical(|ui| {
                                ui.label(RichText::new(name).strong().size(22.0));
                                ui.label(RichText::new(desc).small().weak().size(14.0));
                            });
                        });

                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);

                        // FILA INFERIOR
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Coste:").small());
                            self.coste_group(ui, cost);
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let build_button = egui::Button::new(
                                RichText::new("Construir")
                                    .strong()
                                    .size(18.0)
                                    .color(egui::Color32::from_rgb(120, 210, 255)),
                            )
                            .min_size(egui::vec2(118.0, 34.0))
                            .stroke(egui::Stroke::new(
                                1.5,
                                egui::Color32::from_rgb(120, 210, 255),
                            ));

                            if ui.add(build_button).clicked() {
                                // acción
                            }
                        });
                    });
                });
        });
    }

    /// Renderiza dinámicamente los iconos y valores de coste (solo si son > 0)
    fn coste_group(&self, ui: &mut Ui, cost: BuildCost) {
        ui.horizontal_wrapped(|ui| {
            for (recurso, &cantidad) in constants::Resource::all().iter().zip(cost.iter()) {
                if cantidad > 0 {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        self.icon_font_text(ui, recurso.icon(), 16.0);
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("{}", cantidad)).strong());
                    });

                    ui.add_space(4.0);
                }
            }
        });
    }

    /// Muestra información detallada sobre el hexágono seleccionado en el mapa
    fn ui_hex_inspector(&self, ui: &mut egui_macroquad::egui::Ui, state: &GameManager) {
        ui.group(|ui| {
            ui.vertical_centered(|ui| {
                ui.heading("🔍 Inspector");
            });
            match state.selected_hex() {
                Some(hex) => {
                    ui.label(format!("Coordenadas: [q:{}, r:{}]", hex.x, hex.y));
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

    /// Lista todas las naciones en la partida con sus estadísticas principales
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

    /// Muestra iconos de resumen (Aldeas, Territorio, Caminos) por nación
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

    /// Rejilla (Grid) detallada de recursos de una nación específica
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

    /// Asegura que la fuente Nerd Font esté cargada y disponible en la familia Monospace.
    /// Se ejecuta en cada frame para verificar la consistencia del contexto.
    fn ensure_nerd_font(&self, ctx: &egui_macroquad::egui::Context) {
        let nerd_font_bytes =
            include_bytes!("../../assets/fonts/BigBlueTermPlusNerdFont-Regular.ttf");

        let mut fonts = egui_macroquad::egui::FontDefinitions::default();
        fonts.font_data.insert(
            NERD_FONT_KEY.to_owned(),
            egui_macroquad::egui::FontData::from_static(nerd_font_bytes).into(),
        );

        // Asociamos Nerd Font a la familia Monospace para usarla mediante RichText::family
        if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
            if !mono.contains(&NERD_FONT_KEY.to_owned()) {
                mono.push(NERD_FONT_KEY.to_owned());
            }
        }

        ctx.set_fonts(fonts);
    }
    fn other_players_panel(&self, ui: &mut Ui, state: &GameManager) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (i, nation) in state.nations().iter().enumerate() {
                self.player_card(ui, i, nation);
            }
        });
    }

    //Cartas del jugador
    fn player_card(&self, ui: &mut Ui, player_index: usize, nation: &crate::core::nation::Nation) {
        let color = egui::Color32::from_rgb(
            (nation.color.r * 255.0) as u8,
            (nation.color.g * 255.0) as u8,
            (nation.color.b * 255.0) as u8,
        );

        let card_width = 170.0;
        let card_height = 150.0;

        ui.allocate_ui_with_layout(
            egui::vec2(card_width, card_height),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                egui::Frame::new()
                    .fill(egui::Color32::from_gray(40))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
                    .corner_radius(4.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(card_width - 16.0);
                        ui.set_height(card_height - 16.0);

                        ui.label(
                            RichText::new(format!("Jugador {}", player_index + 1))
                                .color(color)
                                .strong()
                                .size(18.0),
                        );
                        ui.add_space(8.0);

                        ui.label(RichText::new("Recursos").strong());

                        let res = nation.all_resources();
                        ui.horizontal(|ui| {
                            self.player_resource_chip(ui, constants::Resource::Gold.icon(), res[0]);
                            self.player_resource_chip(ui, constants::Resource::Wood.icon(), res[1]);
                            self.player_resource_chip(
                                ui,
                                constants::Resource::Stone.icon(),
                                res[2],
                            );
                        });
                        ui.horizontal(|ui| {
                            self.player_resource_chip(ui, constants::Resource::Iron.icon(), res[3]);
                            self.player_resource_chip(ui, constants::Resource::Food.icon(), res[4]);
                        });

                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);

                        ui.label(RichText::new("Estado").strong());
                        ui.horizontal(|ui| {
                            ui.label(format!("🏘 {}", nation.villages.len()));
                            ui.label(format!("🛣 {}", nation.roads.len()));
                            ui.label(format!("⚔ {}", nation.soldiers.len()));
                        });
                    });
            },
        );
    }

    fn player_resource_chip(&self, ui: &mut Ui, icon: &str, amount: u32) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            self.icon_font_text(ui, icon, 16.0);
            ui.label(RichText::new(amount.to_string()).size(14.0).strong());
        });
    }
}
