use crate::core::constants;
use crate::core::game_manager::GameManager;
use crate::gui::types::UiOutput;
use egui_macroquad::egui::{FontFamily, RichText, Ui};
use egui_macroquad::egui;

//Estados de juegos
// 1 Guardado

//fuentes de recursos

// Para usarlos:
// ResourceIcons::COIN
const NERD_FONT_KEY: &str = "nerd_font";
//estado del juego
const NERD_GAME_STATE_ICON: &str = "\u{f11ef}";
const NERD_ROAD_ICON: &str = "\u{f07fe}";
const NERD_TOWN_ICON: &str = "\u{f1875}";
const NERD_SOLDIER_ICON: &str = "\u{f0787}";

const ROAD_DESC : &'static str = "Las carreteras permiten expandir el imperio";
const TOWN_DESC : &'static str = "Las villas crean recursos y permiten defendese";
const SOLDIER_DESC : &'static str = "Crear soldado que luche por tu imperio";
pub struct GamePanel {} 

impl GamePanel {
    pub fn new() -> Self {
        Self {}
    }

    /// Dibujar el panel del juego, proporciona información en tiempo real de la partida
    pub fn draw(&self, state: &GameManager, _current_hex_size: &mut f32) -> UiOutput {
        let mut out = UiOutput::default();

        egui_macroquad::ui(|ctx| {
            self.ensure_nerd_font(ctx);
            out.wants_pointer = ctx.wants_pointer_input();

            egui_macroquad::egui::TopBottomPanel::top("panel_recursos")
                .resizable(false)
                .max_height(750.0)
                .show(ctx, |ui| {
                
                //recursos 
                
                // Sección Zoom
                ui.add_space(5.0);
                ui.horizontal(|ui|{
                    self.resource_group(ui, constants::Resource::Gold.icon(), "oro", 00);
                    ui.add_space(5.0);
                    self.resource_group(ui, constants::Resource::Stone.icon() , "piedra", 00);
                    ui.add_space(5.0);
                    self.resource_group(ui, constants::Resource::Wood.icon(), "madera", 00);
                    ui.add_space(5.0);
                    self.resource_group(ui, constants::Resource::Iron.icon(), "hierro", 00);
                    ui.add_space(5.0);
                    self.resource_group(ui, constants::Resource::Food.icon(), "comida", 00);
                    ui.add_space(ui.available_width());
                    self.game_state_group(ui, state);
                });
                
                //ui.group(|ui| {
                //    ui.vertical_centered(|ui| {
                //        ui.heading("👁️ Vista");
                //    });
                //    ui.add(
                //        egui_macroquad::egui::Slider::new(current_hex_size, 10.0..=120.0)
                //            .text("Zoom"),
                //    );
                //});

              //  ui.add_space(10.0);
              //  ui.separator();
              //  ui.add_space(10.0);
//
              //  // Sección 1: Gestión de Turno
              //  self.ui_turn_info(ui, state);
//
              //  ui.add_space(10.0);
              //  ui.separator();
              //  ui.add_space(10.0);
//
              //  // Sección 2: El Inspector de Terreno
              //  self.ui_hex_inspector(ui, state);
//
              //  ui.add_space(10.0);
              //  ui.separator();
              //  ui.add_space(10.0);
//
              //  // Sección 3: Gestión de Naciones
              //  self.ui_nations_list(ui, state);
            });

        egui_macroquad::egui::TopBottomPanel::bottom("panel_control")
            .resizable(false)
            .min_height(250.0)
            .max_height(250.0)
            .show(ctx, |ui| {
                let h = ui.available_height();

                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    // Columna izquierda: precios del banquero
                    ui.allocate_ui_with_layout(
                        egui::vec2(140.0, h),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            self.back_prices_group(ui);
                            ui.add_space(8.0);
                            ui.label("Precios");
                        },
                    );

                    ui.add_space(20.0);
                    ui.separator();
                    ui.add_space(20.0);

                    // Columna derecha: construcción
                    ui.allocate_ui_with_layout(
                        egui::vec2(520.0, h),
                        egui::Layout::left_to_right(egui::Align::Min),
                        |ui| {
                            ui.allocate_ui(egui::vec2(250.0, 0.0), |ui| {
                                self.construcion_group(
                                    ui,
                                    NERD_ROAD_ICON,
                                    "Carretera",
                                    ROAD_DESC,
                                    [1, 0, 2, 0, 0],
                                );
                            });

                            ui.add_space(10.0);

                            ui.allocate_ui(egui::vec2(250.0, 0.0), |ui| {
                                self.construcion_group(
                                    ui,
                                    NERD_TOWN_ICON,
                                    "Villa",
                                    TOWN_DESC,
                                    [1,1, 2, 4, 1],
                                );
                            });
                            ui.add_space(10.0);

                            ui.allocate_ui(egui::vec2(250.0, 0.0), |ui| {
                                self.construcion_group(
                                    ui,
                                    NERD_SOLDIER_ICON,
                                    "Ejercito",
                                    SOLDIER_DESC,
                                    [1,1, 2, 4, 1],
                                );
                            });
                        },
                    );
                });
            });
        });

        out
    }



    fn resource_group(&self, ui: &mut Ui, icon : &str , desc: &str , amount : u32) {

        ui.group(|ui| {

            ui.horizontal_centered(|ui| {
                // 1. Icono a la izquierda (Nerd Font)
                // Aumentamos un poco el tamaño para que luzca
                ui.add_space(5.0); // Un pequeño respiro entre icono y texto
                self.icon_font_text(ui, icon, 28.0);
                ui.add_space(5.0);
                // 2. División de dos cosas a la derecha (Vertical)
                ui.vertical(|ui| {
                    // Arriba: Descripción del recurso
                    ui.label(RichText::new(desc).strong());
                    
                    // Abajo: Cantidad
                    ui.label(format!("{}", amount));
                });
            });
        });
    }

    fn back_prices_group(&self, ui :  &mut Ui ){
        ui.vertical_centered(|ui|{
            ui.label("precios del banquero");

        });
    }
    /// Dibuja la información del turno actual
   // fn ui_turn_info(&self, ui: &mut Ui, state: &GameManager) {
   //    ui.group(|ui| {
   //         ui.horizontal(|ui| {
   //             // 1. Icono a la izquierda (Nerd Font)
   //             // Aumentamos un poco el tamaño para que luzca
   //             ui.label(RichText::new(icon).size(24.0));
//
   //             ui.add_space(8.0); // Un pequeño respiro entre icono y texto
//
   //             // 2. División de dos cosas a la derecha (Vertical)
   //             ui.vertical(|ui| {
   //                 // Arriba: Descripción del recurso
   //                 ui.label(egui::RichText::new(description).strong());
   //                 
   //                 // Abajo: Cantidad
   //                 ui.label(format!("{}", amount));
   //             });
   //         });
   // });
   // }

    fn icon_font_text(&self, ui: &mut Ui,  icon : &str , size : f32){
         ui.label(
        RichText::new(icon)
                .size(size)
                .family(FontFamily::Monospace),
        );
    }

    fn game_state_group(&self, ui: &mut egui_macroquad::egui::Ui, state: &GameManager) {
        use egui_macroquad::egui::{Color32, Frame, RichText, Stroke};
        
        Frame::group(ui.style())
            .stroke(Stroke::new(1.0, Color32::from_gray(90)))
            .show(ui, |ui| {
               ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui|{
                    
                    self.icon_font_text(ui, NERD_GAME_STATE_ICON, 28.0);
                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui|{
                        let player = state.current_player_id()
                            .map(|id| format!("Turno {}", id + 1))
                            .unwrap_or_else(|| "Turno".to_owned());
                        let phase = state.turn_state_label().unwrap_or("Sin fase");

                        ui.label(RichText::new(player).strong());
                        ui.label(format!("Fase: {}", phase));
                        if let Some(message) = state.read_message() {
                            ui.label(RichText::new(message).small().weak());
                        }
                    });
               });
               
               
            });
    }

    fn construcion_group(&self, ui: &mut Ui, icon: &str, name: &str, desc: &str, cost: [i32; 5]) {
        // 1. Definimos el "estilo" del frame
        ui.set_min_width(250.0);
        ui.set_max_width(250.0);
        egui::Frame::new()
            .fill(egui::Color32::from_gray(40)) // Color de fondo (opcional)
            .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY)) // Borde
            .corner_radius(4.0) // Esquinas redondeadas
            .inner_margin(8.0) // PADDING interno (¡lo que buscabas!)
            .outer_margin(5.0) // Margen por fuera del borde
            .show(ui, |ui| {
                
                // Aquí dentro va todo tu código de antes
                ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        self.icon_font_text(ui, icon, 80.0);
                        ui.add_space(20.0);
                        
                        ui.vertical(|ui| {
                            // Ahora el padding top es más natural gracias al inner_margin, 
                            // pero puedes seguir usando add_space si quieres ajuste fino
                            ui.add_space(5.0); 
                            ui.label(RichText::new(name).strong().size(14.0));
                            ui.label(RichText::new(desc).small().weak().size(18.0));
                        });
                    });

                    ui.add_space(8.0);
                    ui.separator(); // Queda de locos dentro de un frame
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("coste:").small());
                        self.coste_group(ui, cost);
                        //rellenar todo el espacio para arrastrar el botón a la derecha
                        ui.add_space(ui.available_width());

                        if ui.button("Construir")
                            .clicked() {
                            // acción
                        }
                    });
                });
            });
    }
    fn coste_group(&self, ui: &mut Ui, cost: [i32; 5]) {
        ui.horizontal_centered(|ui| {
            // Enumerate nos da 'i' (0, 1, 2...) y 'cantidad'
            for (i, &cantidad) in cost.iter().enumerate() {
                
                // Solo mostramos el recurso si tiene un coste real
                if cantidad > 0 {
                    // Convertimos el índice 'i' de nuevo a nuestro Enum Resource
                    // Esto es seguro porque sabemos que i está entre 0 y 4
                    let recurso = match i {
                        0 => constants::Resource::Gold,
                        1 => constants::Resource::Wood,
                        2 => constants::Resource::Stone,
                        3 => constants::Resource::Iron,
                        4 => constants::Resource::Food,
                        _ => continue, // Por si acaso
                    };

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        
                        // 1. Dibujamos el icono (usando tu función existente)
                        self.icon_font_text(ui, recurso.icon(), 16.0);
                        
                        // 2. Dibujamos la cantidad al lado
                        ui.label(RichText::new(format!("{}", cantidad)).strong());
                    });
                    
                    ui.add_space(8.0); // Espacio entre cada tipo de recurso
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

    fn ensure_nerd_font(&self, ctx: &egui_macroquad::egui::Context) {
        let nerd_font_bytes =
            include_bytes!("../../assets/fonts/BigBlueTermPlusNerdFont-Regular.ttf");

        let mut fonts = egui_macroquad::egui::FontDefinitions::default();
        fonts.font_data.insert(
            NERD_FONT_KEY.to_owned(),
            egui_macroquad::egui::FontData::from_static(nerd_font_bytes).into(),
        );

        if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
            if !mono.contains(&NERD_FONT_KEY.to_owned()) {
                mono.push(NERD_FONT_KEY.to_owned());
            }
        }

        ctx.set_fonts(fonts);
    }
}
