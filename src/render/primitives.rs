use egui_macroquad::egui::text;
use macroquad::prelude::*;


use crate::core::tile::TerrainColorKey;
// Función para mapear TerrainColorKey a Color de Macroquad
pub fn terrain_color_mq(key: TerrainColorKey) -> Color {
    match key {
// Paleta de colores mejorada
        TerrainColorKey::Water  => Color::from_rgba( 41, 128, 185, 255), // Azul océano
        TerrainColorKey::Gold   => Color::from_rgba(241, 196,  15, 255), // Oro vibrante
        TerrainColorKey::Forest => Color::from_rgba( 30,  80,  40, 255), // Verde bosque oscuro
        TerrainColorKey::Stone  => Color::from_rgba(127, 140, 141, 255), // Gris piedra
        TerrainColorKey::Iron   => Color::from_rgba(100,  70,  60, 255), // Marrón óxido metálico
        TerrainColorKey::Farm   => Color::from_rgba(120, 190,  33, 255), // Verde claro/pasto
    }
}



pub fn draw_hexagon(
    x: f32,
    y: f32,
    size: f32,
    thickness: f32,
    fill: bool,
    border_color: Color,
    fill_color: Color,
    label: Option<u32>, 
) {
    if fill {
        draw_poly(x, y, 6, size, 30.0, fill_color);
    }
    draw_poly_lines(x, y, 6, size, 30.0, thickness, border_color);

    let font_size = (size * 0.8) as u16; // Tamaño proporcional al hexágono
    if label != None{
        let text_dimensions = measure_text(&label.unwrap().to_string(), None, font_size, 1.0);

        draw_text(
            &label.unwrap().to_string(),
            x - (text_dimensions.width / 2.0),
            y + (text_dimensions.offset_y / 2.0), // Usamos offset_y para centrado vertical real
            font_size as f32,
            RED, // O el color que prefieras para el texto
        );
    }
}
