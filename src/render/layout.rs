use crate::core::builds::{ROAD_ICON, SOLDIER_ICON};
use crate::core::constants::*;
use crate::core::game_manager::GameManager;
use crate::core::tile::Tile;
use crate::render;
use crate::render::primitives::{draw_hexagon, terrain_color_mq};
use hexx::*;
use macroquad::prelude::*;
use crate::gui::game_panel::RenderState;



/// Gestiona la proyección de las coordenadas del juego a la pantalla.  
pub struct Layout {
    inner: HexLayout,
    hover_vertex: Option<GridVertex>,
    hover_edge: Option<GridEdge>,
    nerd_font: Font,
    render_state : RenderState
}

impl Layout {
    /// Crea un nuevo gestor de layout.
    pub async fn new(screen_w: f32, screen_h: f32, hex_size: f32) -> Self {
        let hover_vertex: Option<GridVertex> = None;
        let hover_edge: Option<GridEdge> = None;

        let nerd_font = load_ttf_font_from_bytes(include_bytes!(
            "../../assets/fonts/BigBlueTermPlusNerdFont-Regular.ttf"
        ))
        .unwrap();
        let render_state = RenderState::Both;
        Self {
            inner: HexLayout {
                orientation: HexOrientation::Pointy,
                origin: hexx::Vec2::new(screen_w / 2.0, screen_h / 2.0),
                scale: hexx::Vec2::splat(hex_size),
                ..Default::default()
            },
            hover_vertex,
            hover_edge,
            nerd_font,
            render_state,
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

            draw_hexagon(
                pos.x,
                pos.y,
                visual_hex_size,
                0.1 * self.inner.scale.x,
                true,
                BROWN,
                fill,
            );

            let font_size = (visual_hex_size * 0.8) as u16; // Tamaño proporcional al hexágono
            if self.render_state != RenderState::Military{
                if number != None {
                    let text_dimensions = measure_text(&number.unwrap().to_string(), None, font_size, 1.0);

                    draw_text(
                        &number.unwrap().to_string(),
                         pos.x - (text_dimensions.width / 2.0),
                        pos.y + (text_dimensions.offset_y / 2.0), // Usamos offset_y para centrado vertical real
                        font_size as f32,
                        RED, // O el color que prefieras para el texto
                    );
                    self.draw_resource_icon(tile, pos);
                }
            }
            

            //Crear un hexágonos detrás para que haya un hueco ddonde poner la carretera , si el terreno es terrestre lo crea como si fuera tierra
        }

        
        self.draw_building(state);
        self.draw_selection(state);

        if (self.render_state != RenderState::Economy){
            self.draw_soldiers(state);
        }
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

    fn draw_resource_icon(&self, tile: &Tile, pos: hexx::Vec2) {
        let resource = if tile.is_water() {
            Resource::Water
        } else {
            let Some(resource) = tile.kind().to_resource() else {
                return;
            };
            resource
        };

        let icon = resource.icon();
        let font_size = (self.inner.scale.x * 0.65).clamp(12.0, 52.0) as u16;
        let icon_y_offset = self.inner.scale.x * 0.28;
        let text_dimensions = measure_text(icon, Some(&self.nerd_font), font_size, 1.0);

        draw_text_ex(
            icon,
            pos.x - text_dimensions.width / 2.0,
            pos.y - icon_y_offset + text_dimensions.offset_y / 2.0,
            TextParams {
                font: Some(&self.nerd_font),
                font_size,
                color: WHITE,
                ..Default::default()
            },
        );
    }

    fn draw_building(&self, state: &GameManager) {
        for village in state.world().villages().values() {
            let pos = self.inner.vertex_coordinates(village.vertex);
            let offset_y = -0.2 * self.inner.scale.y;
            let pos_offset = hexx::Vec2::new(pos.x, pos.y + offset_y);

            let color = state.world().nation_by_id(village.owner_id).color;
            let font_size = self.inner.scale.x * 0.7;
            self.draw_building_icon(
                village.village_type.icon(),
                pos_offset,
                color,
                0.0,
                font_size,
            );
        }

        for road in state.world().roads().values() {
            let pos = self.inner.edge_coordinates(road.edge);
            let edge_center = (pos[0] + pos[1]) * 0.5;
            let color = state.world().nation_by_id(road.owner_id).color;
            let edge_vector = pos[1] - pos[0];
            let rad = edge_vector.y.atan2(edge_vector.x);
            let font_size = self.inner.scale.x * 0.5;

            self.draw_building_icon(ROAD_ICON, edge_center, color, rad, font_size);
        }
    }

    fn draw_building_icon(
        &self,
        icon: &str,
        pos: hexx::Vec2,
        color: Color,
        rad: f32,
        font_size: f32,
    ) {
        let font_size = font_size.clamp(14.0, 54.0).round() as u16;
        let contorno_size = 4_u16;
        let outline_font_size = font_size + contorno_size;
        let outline_center =
            get_text_center(icon, Some(&self.nerd_font), outline_font_size, 1.0, rad);
        let icon_center = get_text_center(icon, Some(&self.nerd_font), font_size, 1.0, rad);

        //dibujar antes el mismo icono pero negro un poco más grande para tener el contorno
        draw_text_ex(
            icon,
            pos.x - outline_center.x,
            pos.y - outline_center.y,
            TextParams {
                font: Some(&self.nerd_font),
                font_size: outline_font_size,
                color: BLACK,
                rotation: rad,
                ..Default::default()
            },
        );

        draw_text_ex(
            icon,
            pos.x - icon_center.x,
            pos.y - icon_center.y,
            TextParams {
                font: Some(&self.nerd_font),
                font_size,
                color,
                rotation: rad,
                ..Default::default()
            },
        );
    }
    fn draw_soldiers(&self, state: &GameManager) {
        for nation in state.world().nations() {
            for (hex, amount) in nation.soldiers.iter() {
                if *amount == 0 {
                    continue;
                }

                let Some(tile) = state.world().tile_at(*hex) else {
                    continue;
                };

                if tile.is_water() {
                    continue;
                }

                let hex_pos = self.inner.hex_to_world_pos(*hex);
                let icon_pos = hexx::Vec2::new(hex_pos.x, hex_pos.y + self.inner.scale.y * 0.16);
                let icon_font_size = self.inner.scale.x * 0.45;

                self.draw_building_icon(SOLDIER_ICON, icon_pos, nation.color, 0.0, icon_font_size);
                self.draw_soldier_amount(*amount, icon_pos, nation.color);
            }
        }
    }

    fn draw_soldier_amount(&self, amount: u32, icon_pos: hexx::Vec2, color: Color) {
        let text = amount.to_string();
        let font_size = (self.inner.scale.x * 0.28).clamp(10.0, 24.0).round() as u16;
        let text_center = get_text_center(&text, Some(&self.nerd_font), font_size, 1.0, 0.0);
        let circle_radius = (self.inner.scale.x * 0.22).clamp(8.0, 18.0);
        let text_pos = hexx::Vec2::new(icon_pos.x, icon_pos.y + self.inner.scale.y * 0.38);

        draw_circle(text_pos.x, text_pos.y, circle_radius + 2.0, BLACK);
        draw_circle(text_pos.x, text_pos.y, circle_radius, color);

        draw_text_ex(
            &text,
            text_pos.x - text_center.x,
            text_pos.y - text_center.y,
            TextParams {
                font: Some(&self.nerd_font),
                font_size,
                color: WHITE,
                ..Default::default()
            },
        );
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
            let hover_vertex = self.hover_vertex.unwrap();
            // La posición solo mereca la pena calcularla cuando se sabe que se tiene que dibujar el vertice
            let pos = self.inner.vertex_coordinates(hover_vertex);

            let village = state
                .world()
                .villages()
                .values()
                .find(|village| village.vertex.equivalent(&hover_vertex));

            if let Some(village) = village {
                let color = state.world().nation_by_id(village.owner_id).color;
                let font_size = self.inner.scale.x * 0.7;
                self.draw_building_icon(village.village_type.icon(), pos, color, 0.0, font_size);
            } else {
                draw_circle(
                    pos.x,
                    pos.y,
                    VILLAGE_RADIUS * self.inner.scale.x, // Radio del círculo
                    Color::new(0.0, 0.0, 0.5, 1.0),
                );
            }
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
}
