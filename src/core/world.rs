use crate::core::builds::{Road, Village, VillageType};
use crate::core::constants;
use crate::core::nation::Nation;
use crate::core::tile::{TerrainType, Tile};
use hexx::{GridEdge, GridVertex, Hex};
use macroquad::color::Color;
use macroquad::miniquad::date;
use macroquad::rand::gen_range;
use macroquad::rand::srand;
use std::collections::HashMap;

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
            nations.push(Nation::new_with_id(i, format!("Jugador {}", i + 1), color));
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
    pub fn villages(&self) -> &HashMap<GridVertex, Village> {
        &self.villages
    }

    pub fn roads(&self) -> &HashMap<GridEdge, Road> {
        &self.roads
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

    pub fn can_place_village(&self, _player_id: usize, vertex: GridVertex) -> bool {
        // La ciudad debe situarse en un hexágono de tierra que exista
        // Omitimos _player_id en la lógica base igual que existía antes
        self.tiles.contains_key(&vertex.origin) && !self.villages.contains_key(&vertex)
    }

    pub fn add_village(&mut self, player_id: usize, vertex: GridVertex, village_type: VillageType) {
        let village = Village::new(vertex, village_type, player_id);
        self.villages.insert(vertex, village);
        // Además de añadirla al mundo, añadimos la referencia a la nación
        if player_id < self.nations.len() {
            self.nations[player_id].add_village(vertex);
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
}
