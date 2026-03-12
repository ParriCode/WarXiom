use std::ops::Deref;

use crate::core::constants::HEX_SIZE;
use crate::core::constants::*;
use crate::core::game_manager::GameManager;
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
    /// ## Ciclo de vida del juego

    pub fn draw_world(&self, state: &GameManager) {
        for tile in state.world().tiles().values(){
            let pos = self.inner.hex_to_world_pos(tile.hex());
            // Intentamos obtener el territorio del world
            //let tile = Some(state.world.tile_at(hex));

            let is_tile_selected = state.selected_hex().map_or(false , |h| h == tile.hex());
          
            let fill = if is_tile_selected{ 
                YELLOW
            }else{
                terrain_color_mq(tile.color_key())
            };

            let number = tile.number();

            draw_hexagon(pos.x, pos.y, HEX_SIZE, 2.0, true, GRAY, fill, number);

        //    let corners = self.inner.hex_corners(tile.hex());
            //Demo de las ciudades
       //     for corner_pos in corners {
       //         draw_circle(
       //             corner_pos.x,
       //             corner_pos.y,
       //             VILLAGE_RADIUS, // Radio del círculo (ajustable)
       //             DARKBLUE,       // Color del vértice
       //         );
       //     }

      //      let edges = self.inner.hex_edge_corners(tile.hex());
      //      let mut i = 0;
      //      for edge_pos in edges {
      //          // Calculamos el centro de la arista para posicionar el elemento
      //          let edge_center = (edge_pos[0] + edge_pos[1]) * 0.5;
      //          draw_ellipse(
      //              edge_center.x,
      //              edge_center.y,
      //              ROAD_WIDTH,
      //              ROAD_HEIGHT,
      //              90.0 + i as f32 * 60.0,
      //              RED,
      //          );
      //          i += 1;
      //      }
    
        }
        
       
           


    }

    fn draw_message(&self, message: &String) {
        let sw = screen_width();
        let sh = screen_height();

        let font_size = 30.0;
        let color = WHITE;

        // Medimos el texto para poder centrarlo X respecto al ancho de pantalla
        let text_dims = measure_text(message, None, font_size as u16, 1.0);

        let x = (sw - text_dims.width) / 2.0;
        let y = sh - 40.0; // 40 píxeles arriba del borde inferior

        draw_text(message, x, y, font_size, color);
    }

    fn draw_building(){

    }



}
