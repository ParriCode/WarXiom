use crate::core::constants::HEX_SIZE;
use crate::core::constants::*;
use crate::core::tile::Tile;
use crate::core::world_manager::WorldManager;
use crate::render::primitives::{draw_hexagon, terrain_color_mq};
use hexx::*;
use macroquad::prelude::*;

/// Gestiona la proyección de las coordenadas del juego a la pantalla.
pub struct Layout {
    inner: HexLayout,
}

impl Layout {
    /// Crea un nuevo gestor de layout.
    pub fn new(screen_w: f32, screen_h: f32, hex_size: f32) -> Self {
        Self {
            inner: HexLayout {
                orientation: HexOrientation::Pointy,
                origin: hexx::Vec2::new(screen_w / 2.0, screen_h / 2.0),
                scale: hexx::Vec2::splat(hex_size),
                ..Default::default()
            },
        }
    }

    /// Actualiza el layout cuando cambia el tamaño de la ventana.
    pub fn update(&mut self, screen_w: f32, screen_h: f32, hex_size: f32) {
        self.inner.origin = hexx::Vec2::new(screen_w / 2.0, screen_h / 2.0);
        self.inner.scale = hexx::Vec2::splat(hex_size);
    }

    /// Traduce una posición de ratón a un hexágono del core.
    pub fn world_pos_to_hex(&self, x: f32, y: f32) -> Hex {
        self.inner.world_pos_to_hex(hexx::Vec2::new(x, y))
    }

    /// Dibuja todo el mundo utilizando este layout.
    pub fn draw_world(&self, state: &WorldManager) {
        for hex in Hex::ZERO.range(state.world.grid_radius()) {
            let pos = self.inner.hex_to_world_pos(hex);
            // Intentamos obtener el territorio del world
            //let tile = Some(state.world.tile_at(hex));

            if let Some(tile) = state.world.tile_at(hex) {
                let fill = if hex == state.selected_hex() {
                    YELLOW
                } else {
                    terrain_color_mq(tile.color_key())
                };

                let number = tile.number();

                draw_hexagon(pos.x, pos.y, HEX_SIZE, 2.0, true, GRAY, fill, number);

                let corners = self.inner.hex_corners(hex);
                //Demo de las ciudades
                for corner_pos in corners {
                    draw_circle(
                        corner_pos.x,
                        corner_pos.y,
                        VILLAGE_RADIUS, // Radio del círculo (ajustable)
                        DARKBLUE,       // Color del vértice
                    );
                }

                let edges = self.inner.hex_edge_corners(hex);
                let mut i = 0;
                for edge_pos in edges {
                    // Calculamos el centro de la arista para posicionar el elemento
                    let edge_center = (edge_pos[0] + edge_pos[1]) * 0.5;
                    draw_ellipse(
                        edge_center.x,
                        edge_center.y,
                        ROAD_WIDTH,
                        ROAD_HEIGHT,
                        90.0 + i as f32 * 60.0,
                        RED,
                    );
                    i += 1;
                }
            }
        }
    }
}
