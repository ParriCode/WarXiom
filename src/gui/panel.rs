use crate::core::world_manager::WorldManager;
use crate::gui::types::UiOutput;

//Estados de juegos
// 1 Guardado

pub fn draw_gui(state: &mut WorldManager) -> UiOutput {
    let mut out = UiOutput::default();

    egui_macroquad::ui(|ctx| {
        out.wants_pointer = ctx.wants_pointer_input();

        egui_macroquad::egui::Window::new("Hexx Control").show(ctx, |ui| {
            ui.add(
                egui_macroquad::egui::Slider::new(&mut state.world.grid_radius(), 1..=15)
                    .text("Radio Grilla"),
            );
            ui.label(format!(
                "Hex actual: [q:{}, r:{}]",
                state.selected_hex().x,
                state.selected_hex().y
            ));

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
