/// Módulo para manejar el hexgrid usando la biblioteca Hexx.
/// It includes functions for creating a layout and picking a hex based on world coordinates.
/// 

use hexx::*;

/// Alias para no confundirnos: Vec2 de Hexx (glam)
pub type HexVec2 = hexx::Vec2;

pub fn make_layout(screen_w: f32, screen_h: f32, hex_size: f32) -> HexLayout {
    HexLayout {
        orientation: HexOrientation::Pointy,
        origin: HexVec2::new(screen_w / 2.0, screen_h / 2.0),
        scale: HexVec2::splat(hex_size),
        ..Default::default()
    }
}

pub fn pick_hex_at(layout: &HexLayout, world_x: f32, world_y: f32) -> Hex {
    layout.world_pos_to_hex(HexVec2::new(world_x, world_y))
}
