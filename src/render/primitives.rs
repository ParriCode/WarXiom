use macroquad::prelude::*;


use crate::core::terrain::TerrainColorKey;
// Función para mapear TerrainColorKey a Color de Macroquad
pub fn terrain_color_mq(key: TerrainColorKey) -> Color {
    match key {
        TerrainColorKey::Water  => Color::from_rgba( 60, 120, 220, 255),
        TerrainColorKey::Gold   => Color::from_rgba(220, 190,  60, 255),
        TerrainColorKey::Forest => Color::from_rgba( 60, 160,  80, 255),
        TerrainColorKey::Stone  => Color::from_rgba(140, 140, 140, 255),
        TerrainColorKey::Iron   => Color::from_rgba( 90,  95, 105, 255),
        TerrainColorKey::Farm   => Color::from_rgba(160, 120,  70, 255),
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
) {
    if fill {
        draw_poly(x, y, 6, size, 30.0, fill_color);
    }
    draw_poly_lines(x, y, 6, size, 30.0, thickness, border_color);
}
