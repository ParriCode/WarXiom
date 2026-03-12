use crate::core::constants::WORLD_RADIUS;
use crate::core::game_manager::GameManager;
use crate::core::world_manager::WorldManager;
use crate::gui::types::UiOutput;

//Estados de juegos
// 1 Guardado

struct GamePanel{

}


pub fn draw_gui(state: &GameManager) -> UiOutput {
    let mut out = UiOutput::default();
    egui_macroquad::ui(|ctx| {
        out.wants_pointer = ctx.wants_pointer_input();

        egui_macroquad::egui::Window::new("Hexx Control").show(ctx, |ui| {
            
            let selected_hex_text : String = match state.selected_hex() {
                Some(hex) => format!("Hex actual: [q:{}, r:{}]", hex.x , hex.y),
                None => "Ninguno".to_string(),
            };

            ui.label(selected_hex_text);

            ui.horizontal(|ui| {
                
                //Mostrar lista de naciones

                //   if ui.button("Construir Carretera").clicked() {
                //       state.build_road(state.selected_hex());
                //   }
                //   if ui.button("Construir Aldea").clicked() {
                //       state.build_village(state.selected_hex());
                //   }
            });
        });
    });

    out
}
