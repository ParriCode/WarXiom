use crate::core::builds::{Road, Village, VillageType};
use crate::core::nation::{self, Nation};
use crate::core::tile::{TerrainType, Tile};
use crate::core::{constants, tile};
use egui_macroquad::egui::CollapsingHeader;
use egui_macroquad::egui::epaint::Vertex;
use hexx::{GridEdge, GridVertex, Hex, VertexDirection, layout};
use macroquad::color::Color;
use macroquad::miniquad::date;
use macroquad::rand::gen_range;
use macroquad::rand::srand;
use std::collections::{HashMap, HashSet, VecDeque};
use std::thread::panicking;

pub struct World {
    grid_radius: u32,
    tiles: HashMap<Hex, Tile>,
    land_tiles: Vec<Hex>, //Es posible que esta deba ser elminada luego TODO
    nations: Vec<Nation>,
    villages: HashMap<GridVertex, Village>,
    roads: HashMap<GridEdge, Road>,
}

///
///
///
///
///
impl World {
    /// Crea una nueva instancia del mundo con parámetros por defecto.
    ///
    /// La creación del mundo `World` consta de 3 fases
    ///  1. Generar el mapa pseudo aleatorizado, ( `Tiles` )
    ///  2. Generar Naciones y colocarlas inicialmente  
    /// Inicializa la semilla aleatoria, genera el mapa de terrenos y posiciona las
    /// naciones iniciales en tierra firme.
    pub fn default() -> Self {
        Self::new(2)
    }

    pub fn new(players: usize) -> Self {
        let grid_radius = constants::WORLD_RADIUS;

        // Inicializar semillas
        srand((date::now() * 1000.0) as u64);

        // 1. Generar el mapa base (solo tiles)
        let tiles = Self::generate_tiles(grid_radius);

        // 2. Extraer los hexágonos de tierra
        let land_tiles: Vec<Hex> = tiles
            .values()
            .filter(|t| !t.is_water())
            .map(|t| t.hex())
            .collect();

        // 3. Crear naciones y situar capitales
        let mut villages: HashMap<GridVertex, Village> = HashMap::new();
        let roads: HashMap<GridEdge, Road> = HashMap::new();

        let nations = Self::initialize_nations(players, &land_tiles, &mut villages);
        Self {
            grid_radius,
            tiles,
            land_tiles,
            nations,
            villages,
            roads: roads,
        }
    }

    /// Genera un mapa de celdas (`Tiles`) basado en un radio específico.
    ///
    /// Para la generación del agua he obtado por un algortimo el cual da más probabilidades de generar agua
    /// si los `Tile` ya son agua, de esta forma se favorece  la aparación de accidentes geográficos como
    /// bahías o lagos.
    ///
    /// # Arguments
    /// * `radius` - El radio del mapa hexagonal.
    fn generate_tiles(radius: u32) -> HashMap<Hex, Tile> {
        let mut tiles = HashMap::new();
        let all_hexes: Vec<Hex> = Hex::ZERO.range(radius).collect();

        for hex in all_hexes {
            let terrain = Self::calculate_terrain_at(hex, radius, &tiles);
            let number = Self::generate_tile_number(terrain);

            tiles.insert(hex, Tile::new(hex, terrain, number));
        }
        tiles
    }

    /// Calcula el tipo de terreno para un hexágono específico basado en su ubicación y vecinos.
    ///
    /// Aplica reglas de probabilidad para favorecer la agrupación de biomas de agua.
    /// Los hexágonos en el borde exterior del radio siempre se marcan como agua.
    fn calculate_terrain_at(
        hex: Hex,
        radius: u32,
        current_map: &HashMap<Hex, Tile>,
    ) -> TerrainType {
        //Los hexágonos del borde deben de ser agua
        if hex.distance_to(Hex::ZERO).abs() as u32 == radius {
            return TerrainType::Water;
        }

        let water_neighbors = hex
            .all_neighbors()
            .iter()
            .filter(|n| current_map.get(n).map_or(false, |t| t.is_water()))
            .count();

        let prob = match water_neighbors {
            0 => 10,
            1 => 20,
            2 => 20,
            3 => 30,
            4 => 40,
            5 => 50,
            _ => 100,
        };

        if gen_range(0, 100) < prob {
            TerrainType::Water
        } else {
            match gen_range(0, 5) {
                0 => TerrainType::Quarry,
                1 => TerrainType::Forest,
                2 => TerrainType::GoldMine,
                3 => TerrainType::IronMine,
                _ => TerrainType::Farm,
            }
        }
    }

    /// Genera un número de producción (estilo Catan) para un tipo de terreno.
    ///
    /// # Returns
    /// * `Some(u32)` con un valor entre 2 y 12 (excluyendo el 7) si es tierra.
    /// * `None` si el terreno es agua.
    fn generate_tile_number(terrain: TerrainType) -> Option<u32> {
        if terrain == TerrainType::Water {
            return None;
        }
        let mut n = gen_range(2, 13);
        while n == 7 {
            n = gen_range(2, 13);
        }
        Some(n)
    }

    /// Inicializa las naciones y coloca sus capitales en posiciones de tierra firme.
    ///
    /// # Panics
    /// Actualmente no maneja el caso donde `land_hexes` esté vacío, lo que podría
    /// causar errores si la generación no produce tierra.
    fn initialize_nations(
        players: usize,
        _land_hexes: &Vec<Hex>,
        _villages: &mut HashMap<GridVertex, Village>,
    ) -> Vec<Nation> {
        let colors = [
            Color::from_rgba(0, 0, 255, 255),   // Blue
            Color::from_rgba(0, 255, 0, 255),   // Green
            Color::from_rgba(255, 0, 0, 255),   // Red
            Color::from_rgba(128, 0, 128, 255), // Purple
            Color::from_rgba(255, 165, 0, 255), // Orange
        ];

        let mut nations = Vec::new();
        for i in 0..players.max(1) {
            let color = colors[i % colors.len()];
            nations.push(Nation::new(i, format!("Jugador {}", i + 1), color));
        }

        nations
    }

    pub fn tiles(&self) -> &HashMap<Hex, Tile> {
        &self.tiles
    }

    /// Ejecuta una clausura (closure) para cada celda del mundo.
    ///
    /// Es la forma preferida de iterar sobre el mapa para renderizado o cálculos globales.
    pub fn for_each_tile<F>(&self, mut f: F)
    where
        F: FnMut(&Tile),
    {
        for tile in self.tiles.values() {
            f(tile);
        }
    }

    pub fn nations(&self) -> &Vec<Nation> {
        &self.nations
    }

    pub fn nation_by_id_opt(&self, id: usize) -> Option<&Nation> {
        self.nations.get(id)
    }

    pub fn nation_by_id_mut_opt(&mut self, id: usize) -> Option<&mut Nation> {
        self.nations.get_mut(id)
    }

    pub fn villages(&self) -> &HashMap<GridVertex, Village> {
        &self.villages
    }

    pub fn roads(&self) -> &HashMap<GridEdge, Road> {
        &self.roads
    }

    pub fn village_at_vertex(&self, vertex: GridVertex) -> Option<&Village> {
        self.villages
            .values()
            .find(|village| village.vertex.equivalent(&vertex))
    }

    pub fn can_upgrade_village(&self, player_id: usize, vertex: GridVertex) -> bool {
        self.village_at_vertex(vertex).map_or(false, |village| {
            village.owner_id == player_id && village.village_type == VillageType::VILLAGE
        })
    }

    pub fn upgrade_village(&mut self, player_id: usize, vertex: GridVertex) -> bool {
        let Some(existing_key) = self
            .villages
            .keys()
            .copied()
            .find(|existing| existing.equivalent(&vertex))
        else {
            return false;
        };

        let Some(village) = self.villages.get_mut(&existing_key) else {
            return false;
        };

        if village.owner_id != player_id || village.village_type != VillageType::VILLAGE {
            return false;
        }

        village.village_type = VillageType::CITY;
        true
    }

    pub fn player_has_port(&self, player_id: usize) -> bool {
        self.villages.values().any(|village| {
            village.owner_id == player_id
                && village
                    .vertex
                    .coordinates()
                    .iter()
                    .any(|hex| self.tiles.get(hex).map_or(false, |tile| tile.is_water()))
        })
    }

    pub fn nation_by_id(&self, id: usize) -> &Nation {
        self.nations.get(id).expect(&format!(
            "Error crítico: La nación con ID {} no existe en el World",
            id
        ))
    }

    pub fn nation_by_id_mut(&mut self, id: usize) -> &mut Nation {
        self.nations.get_mut(id).expect(&format!(
            "Error crítico: La nación con ID {} no existe en el World",
            id
        ))
    }

    /// Itera sobre los vecinos existentes de una coordenada específica.
    ///
    /// Si un vecino se encuentra fuera de los límites del mapa, será ignorado.
    pub fn for_each_neightbout_at<F>(&self, hex: Hex, f: F)
    where
        F: Fn(Hex, &Tile),
    {
        for neighboor_hex in hex.all_neighbors() {
            if let Some(tile) = self.tiles.get(&neighboor_hex) {
                f(neighboor_hex, tile);
            }
        }
    }

    pub fn grid_radius(&self) -> u32 {
        self.grid_radius
    }

    pub fn tile_at(&self, hex: Hex) -> Option<&Tile> {
        self.tiles.get(&hex)
    }

    pub fn tile_owner(&self, hex: Hex) -> Option<usize> {
        self.tiles.get(&hex)?.owner().map(|owner| owner as usize)
    }

    pub fn soldiers_at(&self, hex: Hex) -> u32 {
        self.nations
            .iter()
            .map(|nation| nation.soldiers_in(hex))
            .sum()
    }

    pub fn player_soldiers_at(&self, player_id: usize, hex: Hex) -> u32 {
        self.nation_by_id_opt(player_id)
            .map_or(0, |nation| nation.soldiers_in(hex))
    }

    pub fn can_attack_from(&self, player_id: usize, hex: Hex) -> bool {
        self.tile_owner(hex) == Some(player_id) && self.player_soldiers_at(player_id, hex) > 1
    }

    pub fn attack_targets_from(&self, player_id: usize, source: Hex) -> Vec<Hex> {
        if !self.can_attack_from(player_id, source) {
            return Vec::new();
        }

        source
            .all_neighbors()
            .into_iter()
            .filter(|hex| {
                self.tiles.get(hex).map_or(false, |tile| {
                    !tile.is_water() && tile.owner() != Some(player_id as u32)
                })
            })
            .collect()
    }

    pub fn can_attack_target(&self, player_id: usize, source: Hex, target: Hex) -> bool {
        self.attack_targets_from(player_id, source)
            .contains(&target)
    }

    pub fn target_requires_combat(&self, player_id: usize, target: Hex) -> bool {
        self.tile_owner(target)
            .map_or(false, |owner| owner != player_id)
            && self.soldiers_at(target) > 0
    }

    pub fn remove_player_soldiers(&mut self, player_id: usize, hex: Hex, amount: u32) -> bool {
        self.nation_by_id_mut(player_id)
            .remove_soldiers(hex, amount)
    }

    pub fn add_player_soldiers(&mut self, player_id: usize, hex: Hex, amount: u32) -> bool {
        self.nation_by_id_mut(player_id).add_soldiers(&hex, amount)
    }

    pub fn move_player_soldiers(
        &mut self,
        player_id: usize,
        from: Hex,
        to: Hex,
        amount: u32,
    ) -> bool {
        if self.player_soldiers_at(player_id, from) <= amount {
            return false;
        }

        if !self.remove_player_soldiers(player_id, from, amount) {
            return false;
        }

        self.add_player_soldiers(player_id, to, amount)
    }

    pub fn claim_territory(&mut self, player_id: usize, hex: Hex) -> bool {
        if self.tiles.get(&hex).map_or(true, |tile| tile.is_water()) {
            return false;
        }

        if let Some(previous_owner) = self.tile_owner(hex) {
            if previous_owner != player_id {
                self.nations[previous_owner].remove_territory(hex);
            }
        }

        if let Some(tile) = self.tiles.get_mut(&hex) {
            tile.set_owner(Some(player_id as u32));
        }
        self.nations[player_id].add_territory(hex);
        true
    }

    pub fn capture_empty_target(&mut self, player_id: usize, source: Hex, target: Hex) -> bool {
        if !self.can_attack_target(player_id, source, target) {
            return false;
        }
        if self.soldiers_at(target) > 0 {
            return false;
        }
        if self.player_soldiers_at(player_id, source) <= 1 {
            return false;
        }

        self.claim_territory(player_id, target);
        self.move_player_soldiers(player_id, source, target, 1)
    }

    pub fn defender_player_at(&self, target: Hex, attacker_id: usize) -> Option<usize> {
        self.nations
            .iter()
            .find(|nation| nation.id != attacker_id && nation.soldiers_in(target) > 0)
            .map(|nation| nation.id)
    }

    pub fn defender_has_capital_at(&self, defender_id: usize, hex: Hex) -> bool {
        self.nation_by_id_opt(defender_id).map_or(false, |nation| {
            nation
                .villages()
                .first()
                .map_or(false, |capital| capital.coordinates().contains(&hex))
        })
    }

    pub fn reinforcement_targets_from(&self, player_id: usize, source: Hex) -> Vec<Hex> {
        if self.tile_owner(source) != Some(player_id) {
            return Vec::new();
        }

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut targets = Vec::new();
        visited.insert(source);
        queue.push_back(source);

        while let Some(current) = queue.pop_front() {
            for neighbor in current.all_neighbors() {
                if visited.contains(&neighbor) {
                    continue;
                }
                if self.tile_owner(neighbor) != Some(player_id) {
                    continue;
                }

                visited.insert(neighbor);
                queue.push_back(neighbor);
                targets.push(neighbor);
            }
        }

        targets
    }

    pub fn can_place_village(&self, _player_id: usize, vertex: GridVertex) -> bool {
        // La ciudad debe situarse en un hexágono de tierra que exista
        // Omitimos _player_id en la lógica base igual que existía antes

        // let has_tile  = self.tiles.contains_key(&vertex.origin);
        let is_not_occupied = !self
            .villages
            .values()
            .any(|village| village.vertex.equivalent(&vertex));

        let hexxes = vertex.coordinates();

        let has_land = hexxes.iter().any(|hex| {
            if let Some(tile) = self.tile_at(*hex) {
                !tile.is_water()
            } else {
                false
            }
        });

        return has_land && is_not_occupied && has_land;
    }

    pub fn can_place_capital(&self, _player_id: usize, vertex: GridVertex) -> bool {
        // Obtenemos la nación del jugador que intenta colocar la capital.
        let nation = self.nation_by_id(_player_id);

        // Una nación solo puede colocar su capital inicial si todavía no tiene
        // ningún edificio registrado.
        //
        // Si ya tiene alguna villa/ciudad/capital, significa que se está intentando
        // colocar una capital en un momento inválido del juego.
        if nation.villages().len() > 0 {
            panic!("La nación no debe de tener ningún edificio antes de poner la capital");
        }

        /*
         * Reglas adicionales para colocar una capital:
         *
         * - No debería poder colocarse en una zona donde todos los hexágonos
         *   asociados al vértice sean agua.
         *
         * - No debe haber otra capital en ningún vértice de los hexágonos
         *   que tocan el vértice elegido.
         *
         * Esto se hace para evitar conflictos entre capitales cercanas,
         * especialmente porque después se colocan soldados iniciales alrededor
         * de la capital.
         */

        // Comprobamos si ya existe alguna capital en los vértices de los hexágonos
        // que están conectados al vértice donde se quiere colocar la nueva capital.
        let has_capital_in_adjacent_hexes = vertex
            // Obtenemos los hexágonos relacionados con este vértice.
            .coordinates()
            .iter()
            // Por cada hexágono, obtenemos todos sus vértices.
            .flat_map(|hex| hex.all_vertices())
            // Buscamos si alguno de esos vértices ya contiene una capital.
            .any(|adjacent_vertex| {
                self.villages
                    .values()
                    .any(|village| village.vertex.equivalent(&adjacent_vertex))
            });

        // La capital se puede colocar solo si:
        //
        // 1. El vértice cumple las reglas normales para colocar una villa.
        // 2. No hay ninguna capital en los vértices de los hexágonos adyacentes.
        self.can_place_village(_player_id, vertex) && !has_capital_in_adjacent_hexes
    }

    pub fn add_village(&mut self, player_id: usize, vertex: GridVertex, village_type: VillageType) {
        if village_type == VillageType::CAPITAL {
            panic!("No se puede poner una capital")
        }
        let village = Village::new(vertex, village_type, player_id);
        self.villages.insert(vertex, village);
        // Además de añadirla al mundo, añadimos la referencia a la nación
        if player_id < self.nations.len() {
            self.nations[player_id].add_village(vertex);
        }
    }
    pub fn add_capital(&mut self, player_id: usize, vertex: GridVertex) {
        let nation = self.nation_by_id(player_id);
        if nation.villages().len() > 0 {
            panic!("La nación no debe tener ningún edificio antes de poner la capital")
        }
        let village = Village::new(vertex, VillageType::CAPITAL, player_id);
        self.villages.insert(vertex, village);

        self.nations[player_id].add_village(vertex);
        self.claim_land_around_village(player_id, vertex);
    }

    fn claim_land_around_village(&mut self, player_id: usize, vertex: GridVertex) {
        let land_hexes: Vec<Hex> = vertex
            .coordinates()
            .into_iter()
            .filter(|hex| self.tiles.get(hex).map_or(false, |tile| !tile.is_water()))
            .collect();

        for hex in land_hexes {
            if let Some(tile) = self.tiles.get_mut(&hex) {
                tile.set_owner(Some(player_id as u32));
            }
            self.nations[player_id].add_territory(hex);
        }
    }
    ///Obtener un array de 3 elementos sobre los territorios que se encuentran en la influencia de un villa
    pub fn at_village_tiles(&self, village: &Village) -> [Option<&Tile>; 3] {
        //Esto puede devolver tiles que no son válidos ya que Hexx internamente tiene un malla global, así que hay que filtrarlo
        //Además de que no se debe de tener en cuenta el agua
        let tiles_coordinates_vertex = village.vertex.coordinates();
        let mut village_tiles = [None, None, None];

        for i in 0..3 {
            if let Some(tile) = self.tiles.get(&tiles_coordinates_vertex[i]) {
                if !tile.is_water() {
                    village_tiles[i] = Some(tile);
                }
            }
        }

        village_tiles
    }

    pub fn can_place_road(&self, player_id: usize, _capital: GridVertex, edge: GridEdge) -> bool {
        //Comprobar que la carretera no existe aun
        if self.has_road_at(edge) {
            return false;
        }

        //obtener las tiles
        let origin_tile = self.tiles.get(&edge.origin);
        let destination_tile = self.tiles.get(&edge.destination());
        //Checkear que dichos territorios existen
        if origin_tile.is_none() && destination_tile.is_none() {
            return false;
        }
        //checkear que no se constrye en agua
        if origin_tile.map_or(false, |tile| tile.is_water())
            && destination_tile.map_or(false, |tile| tile.is_water())
        {
            return false;
        }
        //checkear que la carretera está conectada a alguna estructura del jugador
        self.edge_is_connected_to_player_network(player_id, edge)
    }

    pub fn add_road(&mut self, player_id: usize, edge: GridEdge) {
        let road = Road::new(edge, player_id);
        self.roads.insert(edge, road);
        // Referencia a la nación
        if player_id < self.nations.len() {
            self.nations[player_id].add_road(edge);
        }
    }

    fn has_road_at(&self, edge: GridEdge) -> bool {
        self.roads
            .keys()
            .any(|existing_edge| existing_edge.equivalent(&edge))
    }

    fn edge_is_connected_to_player_network(&self, player_id: usize, edge: GridEdge) -> bool {
        //Aquí hay que comprobar luego que el territorio está conquistado
        let edge_vertices = edge.vertices();

        let touches_owned_village = self.villages.values().any(|village| {
            village.owner_id == player_id
                && edge_vertices
                    .iter()
                    .any(|edge_vertex| edge_vertex.equivalent(&village.vertex))
        });

        if touches_owned_village {
            return true;
        }

        self.roads.values().any(|road| {
            road.owner_id == player_id
                && road.edge.vertices().iter().any(|road_vertex| {
                    edge_vertices
                        .iter()
                        .any(|edge_vertex| edge_vertex.equivalent(road_vertex))
                })
        })
    }
    //Los soldados iniciales se colocan  después de colozar las primeras capitales y la primera ciudad
    //Se colozan 3 alrededor de la capital y 1 alrededor de la villa

    //Función que determina si una nación puede conquitstar un hex determinado
    pub fn can_be_conquered(&self, nation: &Nation, hex: &Hex) -> bool {
        // 1. ¿Es un sitio donde físicamente se pueden poner soldados?
        if !self.can_place_soldiers(&hex) {
            return false;
        }

        // 2. ¿Ya es nuestro? Si ya está en mis territorios, no lo puedo "reconquistar"
        if nation.all_territories().contains(&hex) {
            return false;
        }

        // Si pasa los filtros anteriores, es conquistable
        true
    }

    //Función que determina si es un determinado hex se puede colocar soldados
    pub fn can_place_soldiers(&self, hex: &Hex) -> bool {
        let op_tile = self.tiles.get(&hex);

        if let Some(tile) = op_tile {
            if !tile.is_water() { true } else { false }
        } else {
            false
        }
    }

    pub fn can_recruit_soldier(&self, player_id: usize, hex: &Hex) -> bool {
        self.can_place_soldiers(hex) && self.nation_by_id(player_id).has_territory(hex)
    }

    //Estos soldados son de la capital
    pub fn put_initial_soldiers(&mut self, player_id: usize) {
        // 🔹 1. recolectar info sin mutar nations

        let hexes_checks: Vec<(Hex, bool)> = {
            let nation = self.nation_by_id(player_id);
            nation
                .capital()
                .coordinates()
                .iter()
                .map(|hex| (*hex, self.can_place_soldiers(hex)))
                .collect()
            // 2. Ahora que 'self' está libre, pedimos la nación mutable
        };

        let nation_mut = self.nation_by_id_mut(player_id);

        // 3. Aplicamos los cambios basados en lo que recolectamos antes
        for (hex, can_place) in hexes_checks {
            if can_place {
                nation_mut.add_soldiers(&hex, 3);
            }
        }
    }
}
