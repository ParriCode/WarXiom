use crate::core::builds::{BuildKind, BuildTarget, ROAD_ICON, SOLDIER_ICON};
use crate::core::constants::*;
use crate::core::game_manager::{AttackArrowKind, GameManager};
use crate::core::tile::Tile;
use crate::render::primitives::{draw_hexagon, terrain_color_mq};
use hexx::*;
use macroquad::prelude::*;

const AVAILABLE_VERTEX_COLOR: Color = Color::new(0.0, 0.0, 0.0, 0.0);

#[derive(Debug, Clone, Copy)]
pub struct MapPointerTarget {
    pub screen_position: macroquad::math::Vec2,
    pub hex: Hex,
    pub vertex: Option<GridVertex>,
    pub edge: Option<GridEdge>,
}

#[derive(Debug, Clone, Copy)]
enum MapPointerTargetKind {
    Hex,
    Vertex,
    Edge,
}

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

    /// Actualiza el layout cuando cambia el tamaño de la ventana o el nivel de zoom.
    /// Recalcula el origen en base al centro de la pantalla y un offset (para paneo),
    /// y ajusta la escala de los hexágonos.
    pub fn update(
        &mut self,
        screen_w: f32,
        screen_h: f32,
        hex_size: f32,
        offset: macroquad::math::Vec2,
    ) {
        // El origen determina dónde se dibuja el centro del mapa (0, 0)
        self.inner.origin = hexx::Vec2::new(screen_w / 2.0 * offset.x, screen_h / 2.0 * offset.y);
        // La escala determina el tamaño visual de cada hexágono individual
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

        // Obtenemos las posiciones absolutas en pantalla de los 6 vértices del hexágono
        let corners = self.inner.hex_corners(hex);
        // Calculamos el radio de colisión basándonos en la constante y el zoom actual
        let village_radious = VILLAGE_RADIUS * self.inner.scale.x;
        let dirs = hexx::VertexDirection::ALL_DIRECTIONS;

        // Iteramos por cada esquina para ver si el ratón está suficientemente cerca de alguna
        for (i, corner) in corners.into_iter().enumerate() {
            // Si la distancia entre el ratón y la esquina es menor al radio definido, hay colisión
            if (mouse_pos - corner).length() <= village_radious {
                return Some(GridVertex {
                    origin: hex,
                    direction: dirs[i],
                });
            }
        }
        return None;
    }

    /// Determina si el ratón se encuentra posicionado sobre alguna de las aristas del hexágono
    /// (zonas donde habitualmente se construyen carreteras).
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
        // Reseteamos el estado actual del "hover"
        self.hover_vertex = None;
        self.hover_edge = None;

        // 1. Intentamos obtener el vértice primero (las intersecciones tienen prioridad)
        if let Some(gv) = self.get_hovered_vertex(mx, my, hex) {
            // Retorno temprano: Si el ratón está sobre un vértice (donde se construyen villas),
            // se prioriza y no se evalúan las aristas para evitar selecciones dobles accidentales.
            self.hover_vertex = Some(gv);
            return (Some(gv), None);
        }

        // 2. Solo si no hay vértice detectado, miramos entonces si el ratón está sobre una arista (carreteras)
        if let Some(ge) = self.get_hovered_edge(mx, my, hex) {
            self.hover_edge = Some(ge);
            return (None, Some(ge));
        }

        // 3. Si el ratón está en el centro del hexágono o no colisiona con bordes, no hay nada
        (None, None)
    }

    /// Traduce una posición de ratón a un hexágono del core.
    pub fn world_pos_to_hex(&self, x: f32, y: f32) -> Hex {
        self.inner.world_pos_to_hex(hexx::Vec2::new(x, y))
    }
    //Dado el puntero y una dirección , obtener el objetivo
    pub fn pointer_map_target(
        &mut self,
        pointer: macroquad::math::Vec2,
        direction: macroquad::math::Vec2,
        state: &GameManager,
    ) -> MapPointerTarget {
        let target = match Self::pointer_target_kind(state) {
            MapPointerTargetKind::Hex => self.directional_hex_target(pointer, direction),
            MapPointerTargetKind::Vertex => self.directional_vertex_target(pointer, direction),
            MapPointerTargetKind::Edge => self.directional_edge_target(pointer, direction),
        };

        self.hover_vertex = target.vertex;
        self.hover_edge = target.edge;
        target
    }

    fn pointer_target_kind(state: &GameManager) -> MapPointerTargetKind {
        match state.map_pointer_target() {
            BuildTarget::Hex => MapPointerTargetKind::Hex,
            BuildTarget::Vertex => MapPointerTargetKind::Vertex,
            BuildTarget::Edge => MapPointerTargetKind::Edge,
        }
    }

    fn nearest_hex_target(&self, pointer: macroquad::math::Vec2) -> MapPointerTarget {
        let hex = self.world_pos_to_hex(pointer.x, pointer.y);
        let pos = self.inner.hex_to_world_pos(hex);
        MapPointerTarget {
            screen_position: vec2(pos.x, pos.y),
            hex,
            vertex: None,
            edge: None,
        }
    }

    fn directional_hex_target(
        &self,
        pointer: macroquad::math::Vec2,
        direction: macroquad::math::Vec2,
    ) -> MapPointerTarget {
        let sample = if direction.length_squared() > 0.0 {
            pointer + direction.normalize() * self.inner.scale.x * 1.18
        } else {
            pointer
        };
        self.nearest_hex_target(sample)
    }

    fn nearest_vertex_target(&self, pointer: macroquad::math::Vec2) -> MapPointerTarget {
        let hex = self.world_pos_to_hex(pointer.x, pointer.y);
        let mouse = hexx::Vec2::new(pointer.x, pointer.y);
        let corners = self.inner.hex_corners(hex);
        let dirs = hexx::VertexDirection::ALL_DIRECTIONS;
        let mut best = (f32::MAX, dirs[0], corners[0]);

        for (i, corner) in corners.into_iter().enumerate() {
            let dist = (mouse - corner).length_squared();
            if dist < best.0 {
                best = (dist, dirs[i], corner);
            }
        }

        MapPointerTarget {
            screen_position: vec2(best.2.x, best.2.y),
            hex,
            vertex: Some(GridVertex {
                origin: hex,
                direction: best.1,
            }),
            edge: None,
        }
    }
    ///Si está seleccionado un vertex , tener ahora las opciones para que el movimiento no sea cuadricular
    fn directional_vertex_target(
        &self,
        pointer: macroquad::math::Vec2,
        direction: macroquad::math::Vec2,
    ) -> MapPointerTarget {
        if direction.length_squared() == 0.0 {
            return self.nearest_vertex_target(pointer);
        }

        let current = self.nearest_vertex_target(pointer);
        let Some(vertex) = current.vertex else {
            return current;
        };

        let dir = direction.normalize();
        let from = current.screen_position;
        let mut best: Option<(f32, GridVertex, macroquad::math::Vec2)> = None;

        for candidate in self.adjacent_vertices(vertex) {
            let pos = self.vertex_screen_position(candidate);
            let Some(score) = self.directional_score(from, pos, dir) else {
                continue;
            };

            if best.map_or(true, |(best_score, _, _)| score < best_score) {
                best = Some((score, candidate, pos));
            }
        }

        if let Some((_, vertex, screen_position)) = best {
            return MapPointerTarget {
                screen_position,
                hex: vertex.origin,
                vertex: Some(vertex),
                edge: None,
            };
        }

        let fallback = self.directional_hex_target(pointer, direction);
        self.nearest_vertex_target(fallback.screen_position)
    }

    fn nearest_edge_target(&self, pointer: macroquad::math::Vec2) -> MapPointerTarget {
        let hex = self.world_pos_to_hex(pointer.x, pointer.y);
        let mouse = hexx::Vec2::new(pointer.x, pointer.y);
        let edges = self.inner.hex_edge_corners(hex);
        let dirs = hexx::EdgeDirection::ALL_DIRECTIONS;
        let mut best = (f32::MAX, dirs[0], hexx::Vec2::ZERO);

        for (i, edge) in edges.into_iter().enumerate() {
            let center = (edge[0] + edge[1]) * 0.5;
            let dist = (mouse - center).length_squared();
            if dist < best.0 {
                best = (dist, dirs[i], center);
            }
        }

        MapPointerTarget {
            screen_position: vec2(best.2.x, best.2.y),
            hex,
            vertex: None,
            edge: Some(GridEdge {
                origin: hex,
                direction: best.1,
            }),
        }
    }

    fn directional_edge_target(
        &self,
        pointer: macroquad::math::Vec2,
        direction: macroquad::math::Vec2,
    ) -> MapPointerTarget {
        if direction.length_squared() == 0.0 {
            return self.nearest_edge_target(pointer);
        }

        let current = self.nearest_edge_target(pointer);
        let Some(edge) = current.edge else {
            return current;
        };

        let dir = direction.normalize();
        let from = current.screen_position;
        let mut best: Option<(f32, GridEdge, macroquad::math::Vec2)> = None;

        for candidate in self.adjacent_edges(edge) {
            let pos = self.edge_screen_position(candidate);
            let Some(score) = self.directional_score(from, pos, dir) else {
                continue;
            };

            if best.map_or(true, |(best_score, _, _)| score < best_score) {
                best = Some((score, candidate, pos));
            }
        }

        if let Some((_, edge, screen_position)) = best {
            return MapPointerTarget {
                screen_position,
                hex: edge.origin,
                vertex: None,
                edge: Some(edge),
            };
        }

        let fallback = self.directional_hex_target(pointer, direction);
        self.nearest_edge_target(fallback.screen_position)
    }
    //Obtener los vertices adyacentes, se debe de tener en cuenta que hay vertices equivalentes 
    fn adjacent_vertices(&self, vertex: GridVertex) -> Vec<GridVertex> {
        let mut candidates = Vec::new();

        for hex in vertex.coordinates() {
            for edge in hex.all_edges() {
                let edge_vertices = edge.vertices();
                if !edge_vertices
                    .iter()
                    .any(|edge_vertex| edge_vertex.equivalent(&vertex))
                {
                    continue;
                }

                for candidate in edge_vertices {
                    if candidate.equivalent(&vertex)
                        || candidates
                            .iter()
                            .any(|existing: &GridVertex| existing.equivalent(&candidate))
                    {
                        continue;
                    }
                    candidates.push(candidate);
                }
            }
        }

        candidates
    }

    fn adjacent_edges(&self, edge: GridEdge) -> Vec<GridEdge> {
        let mut candidates = Vec::new();
        let edge_vertices = edge.vertices();

        for vertex in edge_vertices {
            for hex in vertex.coordinates() {
                for candidate in hex.all_edges() {
                    if candidate.equivalent(&edge)
                        || !candidate
                            .vertices()
                            .iter()
                            .any(|candidate_vertex| candidate_vertex.equivalent(&vertex))
                        || candidates
                            .iter()
                            .any(|existing: &GridEdge| existing.equivalent(&candidate))
                    {
                        continue;
                    }
                    candidates.push(candidate);
                }
            }
        }

        candidates
    }
    //Puntuar direccionalmente 
    fn directional_score(
        &self,
        from: macroquad::math::Vec2,
        to: macroquad::math::Vec2,
        direction: macroquad::math::Vec2,
    ) -> Option<f32> {
        let delta = to - from;
        let distance = delta.length();
        if distance <= 0.5 {
            return None;
        }

        let forward = delta.dot(direction);
        if forward <= self.inner.scale.x * 0.08 {
            return None;
        }

        let alignment = forward / distance;
        if alignment < 0.2 {
            return None;
        }

        let lateral = (delta - direction * forward).length();
        Some(lateral + distance * (1.0 - alignment) * 0.35 + distance * 0.02)
    }

    fn vertex_screen_position(&self, vertex: GridVertex) -> macroquad::math::Vec2 {
        let pos = self.inner.vertex_coordinates(vertex);
        vec2(pos.x, pos.y)
    }

    fn edge_screen_position(&self, edge: GridEdge) -> macroquad::math::Vec2 {
        let edge = self.inner.edge_coordinates(edge);
        let center = (edge[0] + edge[1]) * 0.5;
        vec2(center.x, center.y)
    }

    /// Dibuja todo el mundo utilizando este layout.
    /// ## Ciclo de vida del juego
    //DIBUJADO
    pub fn draw_world(&self, state: &GameManager) {
        // 1. Obtenemos el estado de interacciones del ratón (vértice o arista bajo el cursor)
        let hovered_v = state.hovered_vertex();
        let hovered_e = state.hovered_edge();

        // 2. Iteramos sobre todos los hexágonos (tiles) del mapa para dibujarlos primero (capa base)
        for tile in state.world().tiles().values() {
            let pos = self.inner.hex_to_world_pos(tile.hex());
            //          self.draw_masks(state);

            // 3. Comprobamos el estado de selección del hexágono actual
            let is_tile_selected = state.selected_hex().map_or(false, |h| h == tile.hex());
            let is_reinforce_source = state.reinforce_source().map_or(false, |h| h == tile.hex());
            let is_reinforce_target = state.reinforcement_targets().contains(&tile.hex());
            let is_selected_village_hex = state
                .selected_village_hexes()
                .map_or(false, |hexes| hexes.contains(&tile.hex()));

            // 4. Asignamos el color dependiendo de su rol en el turno actual (refuerzo, objetivo, seleccionado o color normal de terreno)
            let fill = if is_reinforce_source {
                ORANGE
            } else if is_reinforce_target {
                YELLOW
            } else if is_selected_village_hex {
                Color::new(1.0, 0.86, 0.0, 0.55)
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

            // 5. Dibujamos los elementos que van sobre el hexágono base (icono de recurso, número, soldados)
            self.draw_tile_overlay(state, tile, pos);

            //Crear un hexágonos detrás para que haya un hueco ddonde poner la carretera , si el terreno es terrestre lo crea como si fuera tierra
        }

        // 6. Capas superiores: dibujamos en orden los elementos globales y superpuestos al mapa
        self.draw_banker(state); // Marcador del banquero
        self.draw_attack_arrows(state); // Flechas indicando direcciones de ataque
        self.draw_building(state); // Villas y carreteras en todo el mapa
        self.draw_selection(state); // Resaltado interactivo de vértices/aristas ("hover")
        self.draw_pending_build_preview(state); // Previsualización de una construcción al pasar el ratón
        //   self.draw_building(state);
    }

    pub fn draw_victory_overlay(&self, winner_name: &str) -> bool {
        let sw = screen_width();
        let sh = screen_height();

        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.02, 0.03, 0.78));

        let title = "VICTORIA TOTAL";
        let subtitle = format!("{winner_name} ha conquistado todas las capitales");
        let detail = "Warxiom queda bajo un único estandarte.";

        let title_size = 58.0;
        let subtitle_size = 30.0;
        let detail_size = 22.0;
        let center_y = sh * 0.42;

        self.draw_centered_text(title, center_y - 74.0, title_size, GOLD);
        self.draw_centered_text(&subtitle, center_y, subtitle_size, WHITE);
        self.draw_centered_text(&detail, center_y + 42.0, detail_size, LIGHTGRAY);

        let button_w = 180.0;
        let button_h = 48.0;
        let button_x = (sw - button_w) * 0.5;
        let button_y = center_y + 100.0;
        let button = macroquad::prelude::Rect::new(button_x, button_y, button_w, button_h);
        let mouse = mouse_position();
        let hovered = button.contains(vec2(mouse.0, mouse.1));
        let fill = if hovered {
            Color::new(0.20, 0.48, 0.95, 1.0)
        } else {
            Color::new(0.12, 0.32, 0.72, 1.0)
        };

        draw_rectangle(button.x, button.y, button.w, button.h, fill);
        draw_rectangle_lines(button.x, button.y, button.w, button.h, 2.0, SKYBLUE);
        self.draw_centered_text("Salir", button.y + 32.0, 24.0, WHITE);

        hovered && is_mouse_button_pressed(MouseButton::Left)
    }

    fn draw_centered_text(&self, text: &str, y: f32, font_size: f32, color: Color) {
        let text_dims = measure_text(text, None, font_size as u16, 1.0);
        let x = (screen_width() - text_dims.width) * 0.5;
        draw_text(text, x, y, font_size, color);
    }

    /// Obtiene el color del borde de un hexágono.
    /// Si la casilla pertenece a una nación, el borde se pintará del color de la nación.
    /// Si solo está dentro del territorio pero no ocupada directamente, también hereda el color de la nación.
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

    /// Dibuja todos los elementos superpuestos propios de la casilla (iconos de recursos, número y soldados).
    fn draw_tile_overlay(&self, state: &GameManager, tile: &Tile, pos: hexx::Vec2) {
        self.draw_resource_icon(tile, pos);
        self.draw_tile_number(tile, pos);
        self.draw_soldiers_at_hex(state, tile.hex(), pos);
    }

    /// Dibuja el número identificador de la casilla en la esquina superior izquierda.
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

    /// Dibuja una vista previa translúcida del elemento que el jugador está intentando construir en este momento.
    /// Cambia a verde si la posición es válida y a rojo si la posición actual no es un emplazamiento válido para esa construcción.
    fn draw_pending_build_preview(&self, state: &GameManager) {
        let Some(build) = state.pending_build() else {
            return;
        };

        let pos = match build.target() {
            BuildTarget::Hex => state
                .selected_hex()
                .map(|hex| self.inner.hex_to_world_pos(hex)),
            BuildTarget::Vertex => state
                .hovered_vertex()
                .map(|vertex| self.inner.vertex_coordinates(vertex)),
            BuildTarget::Edge => state.hovered_edge().map(|edge| {
                let edge_pos = self.inner.edge_coordinates(edge);
                (edge_pos[0] + edge_pos[1]) * 0.5
            }),
        };
        let pos = pos.unwrap_or_else(|| {
            let (mx, my) = mouse_position();
            hexx::Vec2::new(mx, my)
        });
        let mx = pos.x;
        let my = pos.y;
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

        draw_circle(mx, my, radius, circle_color);
        draw_circle_lines(mx, my, radius, 2.0, border_color);
        self.draw_building_icon(build.icon(), pos, WHITE, 0.0, self.inner.scale.x * 0.58);

        if build == BuildKind::Soldier {
            if let Some((current, max)) = state.pending_recruitment_status() {
                let label = format!("{current}:{max}");
                let font_size = 24.0;
                let dims = measure_text(&label, None, font_size as u16, 1.0);
                let label_x = mx + radius + 8.0;
                let label_y = my - radius - 8.0;
                draw_rectangle(
                    label_x - 6.0,
                    label_y - dims.height - 6.0,
                    dims.width + 12.0,
                    dims.height + 12.0,
                    Color::new(0.02, 0.02, 0.03, 0.82),
                );
                draw_text(&label, label_x, label_y, font_size, WHITE);
            }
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

    /// Dibuja todas las construcciones permanentes en el mapa: villas y carreteras controladas por los jugadores.
    fn draw_building(&self, state: &GameManager) {
        for village in state.world().villages().values() {
            let pos = self.inner.vertex_coordinates(village.vertex);
            let offset_y = -0.2 * self.inner.scale.y;
            let pos_offset = hexx::Vec2::new(pos.x, pos.y + offset_y);

            let color = state.world().nation_by_id(village.owner_id).color;
            let font_size = self.inner.scale.x * 0.7;

            if state.can_show_village_menu()
                && state
                    .selected_village()
                    .map_or(false, |selected| selected.equivalent(&village.vertex))
            {
                draw_circle(
                    pos.x,
                    pos.y,
                    VILLAGE_RADIUS * self.inner.scale.x,
                    Color::new(1.0, 0.86, 0.0, 0.45),
                );
            } else if let Some(hv) = state.hovered_vertex()
                && village.vertex.equivalent(&hv)
            {
                draw_circle(
                    pos.x,
                    pos.y,
                    VILLAGE_RADIUS * self.inner.scale.x,
                    Color::new(color.r, color.g, color.b, 0.5),
                );
            }
            self.draw_building_icon(
                village.village_type.icon(),
                pos_offset,
                color,
                0.0,
                font_size + 1.0, //se suma 1 para hacerlo como más grande y pulsable
            );
        }
        //Hay que rotar la road en función de en donde se encuentra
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

    /// Dibuja el marcador visual (una letra "B" dorada/amarilla) que indica la posición actual del banquero en el tablero.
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

    /// Dibuja todas las flechas que representan los ataques u ocupaciones en curso entre casillas.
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

    /// Función utilitaria que dibuja un icono de texto usando la "Nerd Font".
    /// Se dibuja dos veces para aplicar un contorno oscuro de fondo al icono y asegurar su legibilidad sobre cualquier color.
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
        // Si no hay hexágono seleccionado, abortamos temprano ya que no interactuamos con sus bordes
        let hex = match state.selected_hex() {
            Some(h) => h,
            None => return false,
        };

        // Si el hexágono seleccionado no existe en el mundo (ej. clic fuera de límites), no se dibuja nada
        if !state.world().tiles().contains_key(&hex) {
            return false;
        }

        // --- LÓGICA DE DIBUJADO DE VÉRTICES ("HOVER") ---
        // Si el usuario tiene el ratón sobre un vértice (intersección), lo resaltamos.
        if let Some(hover_vertex) = state.hovered_vertex() {
            // Calculamos la posición en pantalla para colocar el indicador interactivo
            let pos = self.inner.vertex_coordinates(hover_vertex);

            // Buscamos si ya existe una villa construida en ese vértice concreto
            let village = state
                .world()
                .villages()
                .values()
                .find(|village| village.vertex.equivalent(&hover_vertex));

            if village.is_none() {
                // Si existe, dibujamos la villa con el color de su dueño (como feedback visual del hover)
                //  let color = state.world().nation_by_id(village.owner_id).color;
                //  let font_size = self.inner.scale.x * 0.7;
                //  self.draw_building_icon(village.village_type.icon(), pos, color, 0.0, font_size);
                //     } else {
                // Si está vacío, dibujamos un círculo azul translúcido indicando un punto válido para construir
                draw_circle(
                    pos.x,
                    pos.y,
                    VILLAGE_RADIUS * self.inner.scale.x, // Escala adaptativa según el zoom
                    Color::new(0.0, 0.0, 0.5, 1.0),
                );
            }
        }

        // --- LÓGICA DE DIBUJADO DE ARISTAS ("HOVER") ---
        // Misma lógica para cuando el usuario pasa el ratón sobre los bordes (donde van las carreteras)
        if let Some(hover_edge) = state.hovered_edge() {
            let pos = self.inner.edge_coordinates(hover_edge);
            let road = state.world().roads().get(&hover_edge);
            let color: Color;
            // El centro de la arista es el punto medio entre los dos vértices que la componen
            let edge_center = (pos[0] + pos[1]) * 0.5;

            if road.is_some() {
                // Si hay carretera, mostramos su color correspondiente
                color = state.world().nation_by_id(road.unwrap().owner_id).color;
            } else {
                // Si no hay carretera, resaltamos con el color azul interactivo
                color = Color::new(0.0, 0.0, 0.5, 1.0);
            }

            // Calculamos la orientación (rotación) de la elipse visual según la dirección de la arista en el hexágono
            let i = hexx::EdgeDirection::ALL_DIRECTIONS
                .iter()
                .position(|&d| d == hover_edge.direction)
                .unwrap_or(0);

            draw_ellipse(
                edge_center.x,
                edge_center.y,
                ROAD_WIDTH * self.inner.scale.x,
                ROAD_HEIGHT * self.inner.scale.x,
                90.0 + i as f32 * 60.0, // Rotación base + 60 grados por cara
                color,
            );
        }

        // Retorna verdadero si se estaba enfocando algo interactivo
        return state.hovered_vertex().is_some() || state.hovered_edge().is_some();
    }
}
