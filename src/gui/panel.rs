use crate::core::state::WorldState;
use crate::gui::types::UiOutput;

pub fn draw_gui(state: &mut WorldState) -> UiOutput {
    let mut out = UiOutput::default();

    egui_macroquad::ui(|ctx| {
        out.wants_pointer = ctx.wants_pointer_input();

        egui_macroquad::egui::Window::new("Hexx Control").show(ctx, |ui| {
            ui.add(egui_macroquad::egui::Slider::new(&mut state.world.grid_radius(), 1..=15).text("Radio Grilla"));
            ui.label(format!("Hex actual: [q:{}, r:{}]", state.selected_hex().x, state.selected_hex().y));
        });
    });

    out
}
