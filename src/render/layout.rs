use std::ops::Deref;

use crate::core::builds::Village;
use crate::core::constants::HEX_SIZE;
use crate::core::constants::*;
use crate::core::game_manager::GameManager;
use crate::core::tile::Tile;
use crate::render::primitives::{draw_hexagon, terrain_color_mq};
use egui_macroquad::egui::epaint::text::layout;
use hexx::*;
use macroquad::prelude::*;

/// Gestiona la proyección de las coordenadas del juego a la pantalla.  
pub struct Layout {
    inner: HexLayout,
    hover_vertex: Option<GridVertex>,
    hover_edge: Option<GridEdge>,
    water_texture: Texture2D,
}

impl Layout {
    /// Crea un nuevo gestor de layout.
    pub async fn new(screen_w: f32, screen_h: f32, hex_size: f32) -> Self {
        let hover_vertex: Option<GridVertex> = None;
        let hover_edge: Option<GridEdge> = None;



                // Ajusta esta ruta según dónde esté este archivo .rs
        let water_bytes = include_bytes!("../images/resultado.png");


        // 1. Cargamos la imagen en la RAM de la CPU primero
        let image = Image::from_file_with_format(water_bytes, Some(ImageFormat::Png));

        // ¡Verificación rápida! Si aquí te imprime 1x1 o 0x0, la decodificación falló.
        println!("Tamaño real de la textura: {}x{}", image.as_ref().unwrap().height(), image.as_ref().unwrap().width());

        // 2. La subimos a la memoria de la tarjeta gráfica
        let water_texture = Texture2D::from_image(&image.unwrap());
        water_texture.set_filter(FilterMode::Linear);

        Self {
            inner: HexLayout {
                orientation: HexOrientation::Pointy,
                origin: hexx::Vec2::new(screen_w / 2.0, screen_h / 2.0),
                scale: hexx::Vec2::splat(hex_size),
                ..Default::default()
            },
            hover_vertex,
            hover_edge,
            water_texture,
        }
    }

    /// Actualiza el layout cuando cambia el tamaño de la ventana.
    pub fn update(
        &mut self,
        screen_w: f32,
        screen_h: f32,
        hex_size: f32,
        offset: macroquad::math::Vec2,
    ) {
        self.inner.origin = hexx::Vec2::new(screen_w / 2.0 * offset.x, screen_h / 2.0 * offset.y);
        self.inner.scale = hexx::Vec2::splat(hex_size);
    }

    /// Devuelve el vértice o arista que se encuentra en la posición del ratón.
    ///
    /// ## Parametros
    /// * `mx`: Posición X del ratón.
    /// * `my`: Posición Y del ratón.
    /// * `hex`: Hexágono en el que se encuentra el ratón.
    ///
    /// ## Returns
    /// Devuelve una tupla con el vértice o arista que se encuentra en la posición del ratón.
    pub fn get_hovered_vertex(&self, mx: f32, my: f32, hex: Hex) -> Option<GridVertex> {
        let mouse_pos = hexx::Vec2::new(mx, my);

        // Check vertices
        let corners = self.inner.hex_corners(hex);
        let village_radious = VILLAGE_RADIUS * self.inner.scale.x;
        let dirs = hexx::VertexDirection::ALL_DIRECTIONS;
        for (i, corner) in corners.into_iter().enumerate() {
            if (mouse_pos - corner).length() <= village_radious {
                return Some(GridVertex {
                    origin: hex,
                    direction: dirs[i],
                });
            }
        }
        return None;
    }

    pub fn get_hovered_edge(&self, mx: f32, my: f32, hex: Hex) -> Option<GridEdge> {
        let mouse_pos = hexx::Vec2::new(mx, my);
        let road_width = ROAD_WIDTH * self.inner.scale.x;
        let road_height = ROAD_HEIGHT * self.inner.scale.x;

        let dirs = hexx::EdgeDirection::ALL_DIRECTIONS;
        // Check edges
        let edges = self.inner.hex_edge_corners(hex);
        for (i, edge_pos) in edges.into_iter().enumerate() {
            let edge_center = (edge_pos[0] + edge_pos[1]) * 0.5;
            // approximate collision for edge
            if (mouse_pos - edge_center).length() < road_width.max(road_width) {
                return Some(GridEdge {
                    origin: hex,
                    direction: dirs[i],
                });
            }
        }

        None
    }
    /// Devuelve una tupla con el vertice o arista que se encuentra en la posición del ratón
    /// Si ya hay un vertice seleecionado no se debería de seleccionar la carrertera
    ///
    pub fn get_hovered_builds(
        &mut self,
        mx: f32,
        my: f32,
        hex: Hex,
    ) -> (Option<GridVertex>, Option<GridEdge>) {
        // 1. Intentamos obtener el vértice primero

        self.hover_vertex = None;
        self.hover_edge = None;

        if let Some(gv) = self.get_hovered_vertex(mx, my, hex) {
            // Retorno temprano: Si hay vértice, la arista es obligatoriamente None
            self.hover_vertex = Some(gv);
            return (Some(gv), None);
        }
        // 2 Solo sino hay vertice se mira entonces la arista, para evitar doble selección de objetos
        if let Some(ge) = self.get_hovered_edge(mx, my, hex) {
            self.hover_edge = Some(ge);
            return (None, Some(ge));
        }

        // 3. Si no hay nada
        (None, None)
    }

    /// Traduce una posición de ratón a un hexágono del core.
    pub fn world_pos_to_hex(&self, x: f32, y: f32) -> Hex {
        self.inner.world_pos_to_hex(hexx::Vec2::new(x, y))
    }

    /// Dibuja todo el mundo utilizando este layout.
    /// ## Ciclo de vida del juego

    pub fn draw_world(&self, state: &GameManager) {
        let hovered_v = state.hovered_vertex();
        let hovered_e = state.hovered_edge();

        for tile in state.world().tiles().values() {
            let pos = self.inner.hex_to_world_pos(tile.hex());
            //          self.draw_masks(state);

            let is_tile_selected = state.selected_hex().map_or(false, |h| h == tile.hex());

            let fill = if is_tile_selected && !(hovered_v.is_some() || hovered_e.is_some()) {
                YELLOW
            } else {
                terrain_color_mq(tile.color_key())
            };

            let number = tile.number();

            // Usa scale.x en lugar de HEX_SIZE
             let visual_hex_size = self.inner.scale.x * 0.9; // deja un pequeño margen
            
            if tile.is_water() {
                self.draw_water_tile(pos, visual_hex_size);
            } else {
                draw_hexagon(
                    pos.x,
                    pos.y,
                    visual_hex_size,
                    0.1 * self.inner.scale.x,
                    true,
                    BROWN,
                    fill,
                    number,
                );
            }
                //Crear un hexágonos detrás para que haya un hueco ddonde poner la carretera , si el terreno es terrestre lo crea como si fuera tierra
            
        }
        self.draw_building(state);
        self.draw_selection(state);
        //   self.draw_building(state);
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

    fn draw_building(&self, state: &GameManager) {
        for village in state.world().villages().values() {
            //         println!("Drawing village at vertex nigga");
            //dibujar los edificios de cada nación
            let pos = self.inner.vertex_coordinates(village.vertex);

            // Calculamos el radio dinámico según el zoom (scale)
            let dynamic_radius = crate::core::constants::VILLAGE_RADIUS
                * (self.inner.scale.x);

            draw_circle(
                pos.x,
                pos.y,
                dynamic_radius,
                state.world().nation_by_id(village.owner_id).color,
            );
        }

        for road in state.world().roads().values(){
            let pos = self.inner.edge_coordinates(road.edge);
            let color: Color;
            let edge_center = (pos[0] + pos[1]) * 0.5;

            color = state.world().nation_by_id(road.owner_id).color;
           
            // Calcular la posición y orientación de la carretera
            let i = hexx::EdgeDirection::ALL_DIRECTIONS
                .iter()
                .position(|&d| d == road.edge.direction)
                .unwrap_or(0);
            draw_ellipse(
                edge_center.x,
                edge_center.y,
                ROAD_WIDTH * self.inner.scale.x,
                ROAD_HEIGHT * self.inner.scale.x,
                90.0 + i as f32 * 60.0,
                color,
            );
        }
    }
    /// Dibuja las máscaras de los hexágonos seleccionados
    /// Esta función se encarga del dibujado general de los elementos que se encuentran en los vertices y aristas
    fn draw_selection(&self, state: &GameManager) -> bool {
        // Si no hay hexágono seleccionado, no se dibuja nada
        //  println!("Dibujando");
        let hex = match state.selected_hex() {
            Some(h) => h,
            None => return false,
        };

        // Si el hexágono seleccionado no existe en el mundo, no se dibuja nada
        if !state.world().tiles().contains_key(&hex) {
            return false;
        }
        //Si hay una villa seleccionada Se dibuja seleccionadoa , sino está seleccionada ni hay presión encima entonces
        // no se dibuja
        // Si hay presión encima de una villa pero no está seleccionada se dibuja

        if self.hover_vertex.is_some() {
            // La posición solo mereca la pena calcularla cuando se sabe que se tiene que dibujar el vertice
            let pos = self.inner.vertex_coordinates(self.hover_vertex.unwrap());

            let village = state.world().villages().get(&self.hover_vertex.unwrap());

            let color: Color;
            if village.is_some() {
                color = state.world().nation_by_id(village.unwrap().owner_id).color;
            } else {
                color = Color::new(0.0, 0.0, 0.5, 1.0);
            }
            draw_circle(
                pos.x,
                pos.y,
                VILLAGE_RADIUS * self.inner.scale.x, // Radio del círculo
                color,
            );
        }

        // Misma lógica para las carreteras
        if self.hover_edge.is_some() {
            let pos = self.inner.edge_coordinates(self.hover_edge.unwrap());
            let road = state.world().roads().get(&self.hover_edge.unwrap());
            let color: Color;
            let edge_center = (pos[0] + pos[1]) * 0.5;
            if road.is_some() {
                color = state.world().nation_by_id(road.unwrap().owner_id).color;
            } else {
                color = Color::new(0.0, 0.0, 0.5, 1.0);
            }
            // Calcular la posición y orientación de la carretera
            let i = hexx::EdgeDirection::ALL_DIRECTIONS
                .iter()
                .position(|&d| d == self.hover_edge.unwrap().direction)
                .unwrap_or(0);
            draw_ellipse(
                edge_center.x,
                edge_center.y,
                ROAD_WIDTH * self.inner.scale.x,
                ROAD_HEIGHT * self.inner.scale.x,
                90.0 + i as f32 * 60.0,
                color,
            );
        }

        return self.hover_vertex.is_some() || self.hover_edge.is_some();
    }


    fn draw_water_tile(&self, pos: hexx::Vec2, visual_hex_size: f32) {
        let w = visual_hex_size * 2.0;
        let h = visual_hex_size * 2.0;

        draw_texture_ex(
            &self.water_texture,
            pos.x - w * 0.505,
            pos.y - h * 0.505,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w+2.0, h+2.0)),
                ..Default::default()
            },
        );

        // Borde del hexágono por encima de la textura
        draw_poly_lines(
            pos.x,
            pos.y,
            6,
            visual_hex_size,
            30.0, // pointy hex
            2.0,
            BROWN,
        );
    }
}
