use crate::core::builds::{ROAD_ICON, SOLDIER_ICON};
use crate::core::constants::*;
use crate::core::game_manager::{AttackArrowKind, GameManager};
use crate::core::tile::Tile;
use crate::render::primitives::{draw_hexagon, terrain_color_mq};
use hexx::*;
use macroquad::prelude::*;

/// Gestiona la proyección de las coordenadas del juego a la pantalla.  
pub struct Layout {
    inner: HexLayout,
    hover_vertex: Option<GridVertex>,
    hover_edge: Option<GridEdge>,
    nerd_font: Font,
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
        let _road_height = ROAD_HEIGHT * self.inner.scale.x;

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
            let is_reinforce_source = state.reinforce_source().map_or(false, |h| h == tile.hex());
            let is_reinforce_target = state.reinforcement_targets().contains(&tile.hex());

            let fill = if is_reinforce_source {
                ORANGE
            } else if is_reinforce_target {
                YELLOW
            } else if is_tile_selected && !(hovered_v.is_some() || hovered_e.is_some()) {
                YELLOW
            } else {
                terrain_color_mq(tile.color_key())
            };

            // Usa scale.x en lugar de HEX_SIZE
            let visual_hex_size = self.inner.scale.x * 0.9; // deja un pequeño margen
            let border_color = self.hex_border_color(state, tile);

            draw_hexagon(
                pos.x,
                pos.y,
                visual_hex_size,
                0.1 * self.inner.scale.x,
                true,
                border_color,
                fill,
            );

            self.draw_tile_overlay(state, tile, pos);

            //Crear un hexágonos detrás para que haya un hueco ddonde poner la carretera , si el terreno es terrestre lo crea como si fuera tierra
        }

        self.draw_banker(state);
        self.draw_attack_arrows(state);
        self.draw_building(state);
        self.draw_selection(state);
        self.draw_pending_build_preview(state);
        //   self.draw_building(state);
    }

    fn hex_border_color(&self, state: &GameManager, tile: &Tile) -> Color {
        if let Some(owner_id) = tile.owner() {
            return state.world().nation_by_id(owner_id as usize).color;
        }

        state
            .world()
            .nations()
            .iter()
            .find(|nation| nation.has_territory(&tile.hex()))
            .map(|nation| nation.color)
            .unwrap_or(BROWN)
    }

    fn draw_tile_overlay(&self, state: &GameManager, tile: &Tile, pos: hexx::Vec2) {
        self.draw_resource_icon(tile, pos);
        self.draw_tile_number(tile, pos);
        self.draw_soldiers_at_hex(state, tile.hex(), pos);
    }

    fn draw_tile_number(&self, tile: &Tile, pos: hexx::Vec2) {
        let Some(number) = tile.number() else {
            return;
        };

        let text = number.to_string();
        let font_size = (self.inner.scale.x * 0.44).clamp(12.0, 34.0).round() as u16;
        let text_center = get_text_center(&text, None, font_size, 1.0, 0.0);
        let text_pos = hexx::Vec2::new(
            pos.x - self.inner.scale.x * 0.32,
            pos.y + self.inner.scale.y * 0.20,
        );

        draw_text_ex(
            &text,
            text_pos.x - text_center.x,
            text_pos.y - text_center.y,
            TextParams {
                font_size,
                color: RED,
                ..Default::default()
            },
        );
    }

    fn draw_soldiers_at_hex(&self, state: &GameManager, hex: Hex, hex_pos: hexx::Vec2) {
        let Some((amount, color)) = self.soldiers_at_hex(state, hex) else {
            return;
        };

        let icon_pos = hexx::Vec2::new(
            hex_pos.x + self.inner.scale.x * 0.32,
            hex_pos.y + self.inner.scale.y * 0.10,
        );
        let icon_font_size = self.inner.scale.x * 0.38;

        self.draw_building_icon(SOLDIER_ICON, icon_pos, color, 0.0, icon_font_size);
        self.draw_soldier_amount(amount, icon_pos, color);
    }

    fn soldiers_at_hex(&self, state: &GameManager, hex: Hex) -> Option<(u32, Color)> {
        state.world().nations().iter().find_map(|nation| {
            let amount = nation.soldiers_in(hex);
            (amount > 0).then_some((amount, nation.color))
        })
    }

    fn draw_pending_build_preview(&self, state: &GameManager) {
        let Some(build) = state.pending_build() else {
            return;
        };

        let (mx, my) = mouse_position();
        let valid = state.can_place_pending_at_current_target();
        let circle_color = if valid {
            Color::new(0.0, 0.85, 0.25, 0.32)
        } else {
            Color::new(0.9, 0.05, 0.05, 0.32)
        };
        let border_color = if valid {
            Color::new(0.0, 1.0, 0.35, 0.85)
        } else {
            Color::new(1.0, 0.1, 0.1, 0.85)
        };
        let radius = self.inner.scale.x * 0.58;
        let pos = hexx::Vec2::new(mx, my);

        draw_circle(mx, my, radius, circle_color);
        draw_circle_lines(mx, my, radius, 2.0, border_color);
        self.draw_building_icon(build.icon(), pos, WHITE, 0.0, self.inner.scale.x * 0.58);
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
        let font_size = (self.inner.scale.x * 0.55).clamp(10.0, 44.0) as u16;
        let icon_y_offset = self.inner.scale.x * 0.40;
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

    fn draw_banker(&self, state: &GameManager) {
        let Some(hex) = state.banker_hex() else {
            return;
        };

        if state.world().tile_at(hex).is_none() {
            return;
        }

        let pos = self.inner.hex_to_world_pos(hex);
        let radius = (self.inner.scale.x * 0.28).clamp(11.0, 24.0);
        draw_circle(pos.x, pos.y, radius + 3.0, BLACK);
        draw_circle(pos.x, pos.y, radius, Color::from_rgba(230, 210, 85, 255));
        self.draw_building_icon("B", pos, BLACK, 0.0, self.inner.scale.x * 0.42);
    }

    fn draw_attack_arrows(&self, state: &GameManager) {
        for arrow in state.attack_arrows() {
            let from = self.inner.hex_to_world_pos(arrow.from);
            let to = self.inner.hex_to_world_pos(arrow.to);
            let color = match arrow.kind {
                AttackArrowKind::Combat => RED,
                AttackArrowKind::Occupy => BLUE,
            };
            self.draw_arrow(from, to, color);
        }
    }

    fn draw_arrow(&self, from: hexx::Vec2, to: hexx::Vec2, color: Color) {
        let direction = to - from;
        let length = direction.length();
        if length <= 1.0 {
            return;
        }

        let unit = direction / length;
        let start = from + unit * (self.inner.scale.x * 0.35);
        let end = to - unit * (self.inner.scale.x * 0.35);
        let thickness = (self.inner.scale.x * 0.08).clamp(3.0, 8.0);
        draw_line(start.x, start.y, end.x, end.y, thickness, color);

        let tip_size = (self.inner.scale.x * 0.22).clamp(9.0, 20.0);
        let normal = hexx::Vec2::new(-unit.y, unit.x);
        let tip = end;
        let left = end - unit * tip_size + normal * (tip_size * 0.65);
        let right = end - unit * tip_size - normal * (tip_size * 0.65);
        draw_triangle(
            vec2(tip.x, tip.y),
            vec2(left.x, left.y),
            vec2(right.x, right.y),
            color,
        );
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
