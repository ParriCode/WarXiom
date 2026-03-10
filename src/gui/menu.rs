// src/gui/menu.rs
use egui_macroquad::egui;

pub enum MenuResult {
    None,
    StartGame,
    Quit,
}

pub fn draw_main_menu(num_players :&mut  u32) -> MenuResult {
    let mut res = MenuResult::None;

    egui_macroquad::ui(|ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);
                ui.heading("HEXX WORLD GENERATOR");
                ui.add_space(20.0);
                // El slider modifica directamente la variable a través de la referencia
                ui.add(egui::Slider::new(num_players, 2..=6).text("Jugadores"));
                if ui.button("🚀 Iniciar Simulación").clicked() {
                    res = MenuResult::StartGame;
                }
                
                if ui.button("❌ Salir").clicked() {
                    res = MenuResult::Quit;
                }
            });
        });
    });

    res
}