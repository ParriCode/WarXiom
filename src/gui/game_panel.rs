use crate::core::builds::{BuildCost, BuildKind};
use crate::core::constants::{self, Resource};
use crate::core::game_manager::{GameManager, TurnState};
use crate::gui::types::{ScreenMetrics, UiOutput};
use egui_macroquad::egui;
use egui_macroquad::egui::{FontFamily, RichText, Ui};

// --- Constantes de Iconografía y Textos ---
// Se utilizan códigos Unicode de Nerd Fonts para la interfaz visual.
const NERD_FONT_KEY: &str = "nerd_font";
const NERD_GAME_STATE_ICON: &str = "\u{f11ef}";
pub struct GamePanel {
    bank_give_resource: Resource,
    bank_receive_resource: Resource,
    recruitment_count: u32,
}

impl GamePanel {
    pub fn new() -> Self {
        Self {
            bank_give_resource: Resource::Wood,
            bank_receive_resource: Resource::Stone,
            recruitment_count: 1,
        }
    }

    /// Punto de entrada principal para renderizar la interfaz de usuario del juego.
    /// Gestiona la disposición de los paneles superior (recursos) y inferior (construcción).
    pub fn draw(&mut self, state: &mut GameManager, _current_hex_size: &mut f32) -> UiOutput {
        let mut out = UiOutput::default();

        egui_macroquad::ui(|ctx| {
            // Inyectamos la fuente personalizada antes de cualquier renderizado
            self.ensure_nerd_font(ctx);
            out.wants_pointer = ctx.wants_pointer_input();

            // Cálculos de dimensiones basados en ScreenMetrics para adaptabilidad
            let top_panel_height = ScreenMetrics::height(10.0).max(80.0);
            let bottom_panel_height = ScreenMetrics::height(25.0).max(220.0);
            let small_gap = ScreenMetrics::width(0.3).max(5.0);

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
                        let available_width = ui.available_width();
                        let available_height = ui.available_height();
                        let compact_top_bar = available_width < 760.0;
                        let state_width = if compact_top_bar {
                            (available_width * 0.34).clamp(170.0, 220.0)
                        } else {
                            (available_width * 0.24).clamp(220.0, 310.0)
                        };
                        let dice_width = if compact_top_bar {
                            (available_width * 0.25).clamp(130.0, 180.0)
                        } else {
                            (available_width * 0.20).clamp(190.0, 260.0)
                        };
                        let resource_width =
                            (available_width - state_width - dice_width - (small_gap * 2.0))
                                .max(0.0);

                        // 🔹 BLOQUE IZQUIERDO: Visualización de los 5 recursos básicos
                        ui.allocate_ui_with_layout(
                            egui::vec2(resource_width, available_height),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                for (index, resource) in
                                    constants::Resource::all().iter().enumerate()
                                {
                                    if index > 0 {
                                        ui.add_space(small_gap);
                                    }
                                    let amount = resource
                                        .storage_index()
                                        .map_or(0, |index| active_resources[index]);
                                    self.resource_group(
                                        ui,
                                        resource.icon(),
                                        resource.name(),
                                        amount,
                                    );
                                }
                            },
                        );

                        ui.add_space(small_gap);

                        //ui.allocate_ui_with_layout(
                        //  egui::vec2(dice_width, available_height),
                        // egui::Layout::left_to_right(egui::Align::Center),
                        //|ui| {
                        self.dice_group(ui, state);
                        // },
                        // );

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
                    let banker_width = ScreenMetrics::width(15.0).clamp(220.0, 300.0);
                    let panel_gap = ScreenMetrics::width(1.0).max(12.0);
                    let card_gap = ScreenMetrics::width(0.6).max(8.0);
                    let player_count = state.nations().len().max(1) as f32;
                    let available_width = ui.available_width();
                    let max_players_panel_width = (available_width * 0.42).max(220.0);
                    let players_panel_width = 360.0;
                    let construction_area_width = 600.0;
                    let construction_card_width = 200.0;

                    ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                        // 1. Columna de Mercado/Banquero (Precios de intercambio)
                        ui.allocate_ui_with_layout(
                            egui::vec2(banker_width, h),
                            egui::Layout::top_down(egui::Align::Center),
                            |ui| {
                                self.bank_trade_group(ui, state);
                            },
                        );

                        ui.add_space(panel_gap);
                        ui.separator();
                        ui.add_space(panel_gap);

                        // 2. Área de Construcción: Muestra cartas interactivas para crear unidades/edificios
                        match state.current_turn_state() {
                            Some(TurnState::Attack(_)) => {
                                self.attack_group(ui, state);
                            }
                            Some(TurnState::Reinforce(_)) => {
                                self.reinforce_group(ui, state);
                            }
                            _ => {
                                self.upgrade_group(ui, state);
                                ui.horizontal_centered(|ui| {
                                    for (index, build) in BuildKind::ALL.iter().enumerate() {
                                        if index > 0 {
                                            ui.add_space(card_gap);
                                        }

                                        self.construcion_group(ui, state, *build);
                                    }
                                });
                            }
                        }

                        ui.add_space(panel_gap);
                        ui.separator();
                        ui.add_space(panel_gap);

                        self.other_players_panel(ui, state);
                    });
                });

            if state.can_show_village_menu() {
                self.village_menu(ctx, state);
            }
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

    /// Helper genérico para renderizar texto usando la fuente Monospace (donde reside Nerd Font)
    fn icon_font_text(&self, ui: &mut Ui, icon: &str, size: f32) {
        ui.label(RichText::new(icon).size(size).family(FontFamily::Monospace));
    }

    /// Renderiza la interfaz de intercambio comercial con la banca.
    /// Permite al jugador seleccionado intercambiar recursos a una tasa determinada.
    fn bank_trade_group(&mut self, ui: &mut Ui, state: &mut GameManager) {
        if self.bank_give_resource == self.bank_receive_resource {
            self.bank_receive_resource = Resource::Wood;
        }

        let player_amount = state
            .current_player_id()
            .and_then(|id| state.nations().get(id))
            .map_or(0, |nation| nation.get_resource(self.bank_give_resource));
        let bank_amount = state.bank_resource(self.bank_receive_resource);
        let price = state.bank_trade_price(self.bank_give_resource, self.bank_receive_resource);
        let can_trade = state
            .can_trade_with_bank_resources(self.bank_give_resource, self.bank_receive_resource);
        let disabled_reason = (!can_trade)
            .then(|| state.bank_trade_error(self.bank_give_resource, self.bank_receive_resource))
            .flatten();

        egui::Frame::new()
            .fill(egui::Color32::from_gray(40))
            .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
            .corner_radius(4.0)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical(|ui| {
                    ui.label(RichText::new("Banco").strong().size(18.0));
                    if let Some((give_amount, receive_amount)) = price {
                        ui.label(
                            RichText::new(format!(
                                "{} {} -> {} {}",
                                give_amount,
                                self.bank_give_resource.name(),
                                receive_amount,
                                self.bank_receive_resource.name()
                            ))
                            .small(),
                        );
                    } else {
                        ui.label(RichText::new("Sin oferta").small());
                    }
                    ui.add_space(6.0);

                    ui.label("Pagas");
                    Self::market_resource_combo(
                        ui,
                        "bank_give_resource",
                        &mut self.bank_give_resource,
                    );
                    ui.label(format!(
                        "Tienes: {} {}",
                        player_amount,
                        self.bank_give_resource.name()
                    ));

                    ui.add_space(6.0);
                    ui.label("Recibes");
                    Self::market_resource_combo(
                        ui,
                        "bank_receive_resource",
                        &mut self.bank_receive_resource,
                    );
                    ui.label(format!(
                        "Banco: {} {}",
                        bank_amount,
                        self.bank_receive_resource.name()
                    ));

                    ui.add_space(8.0);
                    if let Some(reason) = &disabled_reason {
                        ui.colored_label(egui::Color32::from_gray(170), reason);
                    }

                    if ui
                        .add_enabled(can_trade, Self::action_button("Comerciar", can_trade))
                        .clicked()
                    {
                        if let Err(error) = state
                            .trade_with_bank(self.bank_give_resource, self.bank_receive_resource)
                        {
                            println!("{}", error);
                        }
                    }
                });
            });
    }

    /// Helper que dibuja un desplegable (ComboBox) para seleccionar un recurso en el mercado.
    fn market_resource_combo(ui: &mut Ui, id: &str, selected: &mut Resource) {
        egui::ComboBox::from_id_salt(id)
            .selected_text(selected.name())
            .show_ui(ui, |ui| {
                for resource in Resource::all() {
                    ui.selectable_value(selected, resource, resource.name());
                }
            });
    }

    /// Renderiza visualmente los dos dados globales del juego (los que deciden la recolección de recursos).
    fn dice_group(&self, ui: &mut Ui, state: &mut GameManager) {
        ui.group(|ui| {
            let dice = state.dice();

            self.die_square(ui, dice[0]);
            self.die_square(ui, dice[1]);
        });
    }

    /// Dibuja un dado individual neutral (color gris).
    fn die_square(&self, ui: &mut Ui, value: u8) {
        let text = if value == 0 {
            "-".to_owned()
        } else {
            value.to_string()
        };

        egui::Frame::new()
            .fill(egui::Color32::from_gray(26))
            .stroke(egui::Stroke::new(1.5, egui::Color32::from_gray(150)))
            .corner_radius(4.0)
            .show(ui, |ui| {
                ui.set_min_size(egui::vec2(42.0, 42.0));

                ui.set_max_width(42.0);
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new(text).strong().size(26.0));
                });
            });
    }

    /// Dibuja un dado de color (usado en combates para diferenciar ataque de defensa).
    fn colored_die_square(&self, ui: &mut Ui, value: Option<u8>, fill: egui::Color32) {
        let text = value.map_or("-".to_owned(), |value| value.to_string());

        egui::Frame::new()
            .fill(fill)
            .stroke(egui::Stroke::new(1.5, egui::Color32::from_gray(190)))
            .corner_radius(4.0)
            .show(ui, |ui| {
                ui.set_min_size(egui::vec2(42.0, 42.0));
                ui.set_max_width(42.0);
                ui.centered_and_justified(|ui| {
                    ui.label(
                        RichText::new(text)
                            .strong()
                            .size(26.0)
                            .color(egui::Color32::WHITE),
                    );
                });
            });
    }

    /// Muestra el estado global de la partida (Jugador activo, fase y notificaciones)
    fn game_state_group(&self, ui: &mut egui_macroquad::egui::Ui, state: &GameManager) {
        use egui_macroquad::egui::{Color32, Frame, RichText, Stroke};

        Frame::group(ui.style())
            .stroke(Stroke::new(1.0, Color32::from_gray(90)))
            .show(ui, |ui| {
                ui.set_min_width(210.0);
                ui.horizontal_centered(|ui| {
                    self.icon_font_text(
                        ui,
                        NERD_GAME_STATE_ICON,
                        ScreenMetrics::height(2.6).clamp(22.0, 32.0),
                    );
                    ui.add_space(6.0);
                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                        let player = state
                            .current_player_id()
                            .map(|id| format!("Turno {}", id + 1))
                            .unwrap_or_else(|| "Turno".to_owned());
                        let phase = state.turn_state_label().unwrap_or("Sin fase");

                        ui.label(RichText::new(player).strong());
                        ui.label(format!("Fase: {}", phase));
                    });
                    // Mensajes de log/sistema rápidos
                    if let Some(message) = state.read_message() {
                        let message = format!("| {}", message);
                        ui.label(RichText::new(message));
                    }
                });
            });
    }

    /// Interfaz para mejorar una villa seleccionada a una ciudad (si el jugador tiene recursos y el turno es correcto).
    fn upgrade_group(&self, ui: &mut Ui, state: &mut GameManager) {
        let Some(_vertex) = state.selected_village() else {
            return;
        };

        ui.horizontal(|ui| {
            ui.label(RichText::new("Edificio seleccionado").strong());
            let can_upgrade = state.can_upgrade_selected_village();

            if ui
                .add_enabled(can_upgrade, Self::action_button("Mejorar", can_upgrade))
                .clicked()
            {
                state.upgrade_selected_village();
            }
        });
        ui.add_space(6.0);
    }

    /// Panel de combate. Se muestra en la fase de ataque e indica los resultados
    /// de la última tirada de dados (atacante rojo, defensor azul).
    fn attack_group(&self, ui: &mut Ui, state: &mut GameManager) {
        ui.horizontal_centered(|ui| {
            ui.set_max_width(600.0); //Esto debería de limitar la zona y además hacer que reescalen
            ui.set_min_width(600.0); //Esto debería de limitar la zona y además hacer que reescalen

            egui::Frame::new()
                .fill(egui::Color32::from_gray(40))
                .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
                .corner_radius(4.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.set_width(400.0);
                    ui.set_min_width(400.0);
                    ui.set_max_width(600.0);

                    ui.vertical(|ui| {
                        ui.label(RichText::new("Combate").strong().size(20.0));
                        ui.label(
                            "Selecciona un territorio propio con soldados y luego un objetivo.",
                        );
                        ui.add_space(8.0);

                        let combat = state.last_combat();
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Ataque").strong());
                            let dice = combat.map_or([None; 3], |combat| combat.attack_dice);
                            for die in dice {
                                self.colored_die_square(
                                    ui,
                                    die,
                                    egui::Color32::from_rgb(150, 35, 35),
                                );
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Defensa").strong());
                            let dice = combat.map_or([None; 2], |combat| combat.defense_dice);
                            for die in dice {
                                self.colored_die_square(
                                    ui,
                                    die,
                                    egui::Color32::from_rgb(35, 80, 170),
                                );
                            }
                        });

                        ui.add_space(8.0);
                        if let Some(combat) = combat {
                            ui.label(format!(
                                "Bajas: atacante {} | defensor {}",
                                combat.attacker_losses, combat.defender_losses
                            ));
                            if combat.conquered {
                                ui.colored_label(
                                    egui::Color32::from_rgb(120, 210, 255),
                                    "Territorio conquistado",
                                );
                                if combat.moved_soldiers > 0 {
                                    ui.label(format!(
                                        "Ocupación: {} soldado(s)",
                                        combat.moved_soldiers
                                    ));
                                }
                            }
                        } else if let Some(source) = state.attack_source() {
                            ui.label(format!("Origen: [{}, {}]", source.x, source.y));
                        }
                    });
                });
            //FRAME DE ABAJO
            if let Some((min, max)) = state.occupation_limits() {
                ui.add_space(8.0);
                egui::Frame::new()
                    .fill(egui::Color32::from_gray(40))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
                    .corner_radius(4.0)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(200.0);
                            ui.set_max_width(200.0);
                            ui.set_min_width(200.0);
                            ui.label(RichText::new("Ocupación").strong().size(18.0));
                            if let Some(target) = state.occupation_target() {
                                ui.label(format!(
                                    "Destino conquistado: [{}, {}]",
                                    target.x, target.y
                                ));
                            }

                            let mut amount = state.occupation_amount().clamp(min, max);
                            if ui
                                .add(egui::Slider::new(&mut amount, min..=max).text("soldados"))
                                .changed()
                            {
                                state.set_occupation_amount(amount);
                            }

                            let can_confirm = state.can_confirm_occupation();
                            if ui
                                .add_enabled(
                                    can_confirm,
                                    Self::action_button("Confirmar ocupación", can_confirm),
                                )
                                .clicked()
                            {
                                state.confirm_occupation();
                            }
                        });
                    });
            }
        });
    }

    /// Panel de refuerzos. Se muestra en la fase de refuerzo para mover tropas
    /// entre territorios interconectados.
    fn reinforce_group(&self, ui: &mut Ui, state: &mut GameManager) {
        egui::Frame::new()
            .fill(egui::Color32::from_gray(40))
            .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
            .corner_radius(4.0)
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_max_width(600.0);
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        ui.set_width(600.0);
                        ui.set_max_width(600.0);

                        ui.label(RichText::new("Refuerzo").strong().size(20.0));
                        ui.add_space(5.0);
                        ui.label("Selecciona origen y destino comunicado.");
                        if let Some(source) = state.reinforce_source() {
                            ui.add_space(8.0);
                            ui.label(format!("Origen: [{}, {}]", source.x, source.y));
                            ui.label(format!(
                                "Destinos disponibles: {}",
                                state.reinforcement_targets().len()
                            ));
                        }
                        if let Some(target) = state.reinforce_target() {
                            ui.label(format!("Destino: [{}, {}]", target.x, target.y));
                        }
                    });
                    let limit = state.reinforce_limit();
                    if limit > 0 && state.reinforce_target().is_some() {
                        let mut amount = state.reinforce_number().max(1).min(limit);
                        if ui
                            .add(egui::Slider::new(&mut amount, 1..=limit).text("soldados"))
                            .changed()
                        {
                            state.set_reinforce_number(amount);
                        }

                        let can_confirm = state.can_confirm_reinforcement();
                        if ui
                            .add_enabled(
                                can_confirm,
                                Self::action_button("Confirmar refuerzo", can_confirm),
                            )
                            .clicked()
                        {
                            state.confirm_reinforcement();
                        }
                    } else {
                        ui.label("Selecciona origen y destino para elegir la cantidad.");
                    }
                });
            });
    }

    /// Crea una "tarjeta" de construcción que incluye icono, descripción, coste y botón de acción.
    fn construcion_group(&self, ui: &mut Ui, state: &mut GameManager, build: BuildKind) {
        let icon = build.icon();
        let name = build.name();
        let desc = build.description();
        let cost = build.cost();
        let card_width = ui.available_width().clamp(165.0, 245.0);
        let card_height = 160.0;
        let can_buy = state.can_start_purchase(build);
        let selected = state.pending_build() == Some(build);

        ui.allocate_ui(egui::vec2(card_width, card_height), |ui| {
            egui::Frame::new()
                .fill(egui::Color32::from_gray(40))
                .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
                .corner_radius(4.0)
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_width(card_width);

                    ui.vertical_centered(|ui| {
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
                            let label = if selected { "Colocando" } else { "Construir" };
                            if ui
                                .add_enabled(can_buy, Self::action_button(label, can_buy))
                                .clicked()
                            {
                                state.start_purchase(build);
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
                let res = nation.all_resources();

                for resource in constants::Resource::all() {
                    let amount = resource.storage_index().map_or(0, |index| res[index]);
                    ui.label(format!("{} {}", resource.icon(), resource.name()));
                    ui.label(egui_macroquad::egui::RichText::new(amount.to_string()).strong());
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
    /// Muestra una fila con las tarjetas de resumen de todos los jugadores de la partida.
    fn other_players_panel(&self, ui: &mut Ui, state: &GameManager) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (i, nation) in state.nations().iter().enumerate() {
                self.player_card(ui, i, nation);
            }
        });
    }

    /// Tarjeta de resumen de un jugador individual: muestra sus recursos, poblados, caminos y tropas.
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
                        for resources in constants::Resource::all().chunks(3) {
                            ui.horizontal(|ui| {
                                for resource in resources {
                                    let amount =
                                        resource.storage_index().map_or(0, |index| res[index]);
                                    self.player_resource_chip(ui, resource.icon(), amount);
                                }
                            });
                        }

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

    /// Pequeña etiqueta ("chip") que muestra un recurso y su cantidad para las tarjetas de jugador.
    fn player_resource_chip(&self, ui: &mut Ui, icon: &str, amount: u32) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            self.icon_font_text(ui, icon, 16.0);
            ui.label(RichText::new(amount.to_string()).size(14.0).strong());
        });
    }
    fn reinforment_menu(&mut self, ctx: &egui_macroquad::egui::Context, state: &mut GameManager) {}
    //vetana flotante para reclutar soldados o mejorar la ciudad
    fn village_menu(&mut self, ctx: &egui_macroquad::egui::Context, state: &mut GameManager) {
        if state.selected_village().is_some() {
            let recruitment_limit = state.selected_village_recruitment_limit().unwrap_or(1);
            self.recruitment_count = self.recruitment_count.clamp(1, recruitment_limit.max(1));

            egui::Window::new("Edificio")
                .resizable(false)
                .default_size(egui::vec2(300.0, 190.0))
                .show(ctx, |ui| {
                    if let Some(village_type) = state.selected_village_type() {
                        ui.label(RichText::new(format!("{:?}", village_type)).strong());
                    }

                    ui.add_space(6.0);
                    ui.label("Reclutamiento");
                    ui.add(
                        egui::Slider::new(
                            &mut self.recruitment_count,
                            1..=recruitment_limit.max(1),
                        )
                        .text("soldados"),
                    );
                    ui.label(format!("Máximo por turno: {}", recruitment_limit));
                    ui.horizontal(|ui| {
                        let recruit_cost = state
                            .selected_village_recruitment_cost(self.recruitment_count)
                            .map(Self::format_build_cost)
                            .unwrap_or_else(|| "no disponible".to_owned());
                        let can_recruit =
                            state.can_recruit_selected_village(self.recruitment_count);

                        ui.label(format!("Coste: {}", recruit_cost));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    can_recruit,
                                    Self::action_button("Reclutar", can_recruit),
                                )
                                .clicked()
                            {
                                state.recruit_selected_village(self.recruitment_count);
                            }
                        });
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);

                    let upgrade_cost = state
                        .selected_village_upgrade_cost()
                        .map(Self::format_build_cost);

                    let can_upgrade = state.can_upgrade_selected_village();
                    let upgrade_label = upgrade_cost
                        .as_ref()
                        .map_or("Mejorar".to_owned(), |cost| format!("Mejorar ({cost})"));
                    if ui
                        .add_enabled(can_upgrade, Self::action_button(upgrade_label, can_upgrade))
                        .clicked()
                    {
                        state.upgrade_selected_village();
                    }
                });
        }
    }

    fn format_build_cost(cost: BuildCost) -> String {
        constants::Resource::all()
            .into_iter()
            .zip(cost)
            .filter(|(_, amount)| *amount > 0)
            .map(|(resource, amount)| format!("{} {}", amount, resource.name()))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn action_button<'a>(label: impl Into<String>, enabled: bool) -> egui::Button<'a> {
        let label = label.into();

        egui::Button::new(
            RichText::new(label)
                .strong()
                .size(18.0)
                .color(egui::Color32::WHITE),
        )
        .min_size(egui::vec2(118.0, 34.0))
        .fill(if enabled {
            egui::Color32::from_rgb(30, 115, 220)
        } else {
            egui::Color32::from_gray(48)
        })
        .stroke(egui::Stroke::new(
            1.5,
            if enabled {
                egui::Color32::from_rgb(120, 210, 255)
            } else {
                egui::Color32::from_gray(80)
            },
        ))
    }
}
