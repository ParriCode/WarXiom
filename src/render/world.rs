use hexx::*;
use macroquad::prelude::*;

use crate::core::constants::HEX_SIZE;
use crate::core::terrain::TerrainType;
use crate::render::primitives::draw_hexagon;
use crate::render::primitives::terrain_color_mq;

use crate::core::state::WorldState;


pub fn draw_world(layout: &HexLayout, state: &WorldState) {
    for hex in Hex::ZERO.range(state.world.grid_radius()) {
        let pos = layout.hex_to_world_pos(hex);

        let terrain = state.world.terraint_at(hex).unwrap();

        let fill = if hex == state.selected_hex() {
            YELLOW
        } else {
            terrain_color_mq(terrain.kind().color_key())
        };

        draw_hexagon(pos.x, pos.y, HEX_SIZE, 2.0, true, GRAY, fill);
    }
}
