use crate::core::builds::{Road, Village, VillageType};
use crate::core::constants;
use crate::core::nation::Nation;
use crate::core::tile::{TerrainType, Tile};
use hexx::{GridEdge, GridVertex, Hex};
use macroquad::color::Color;
use macroquad::miniquad::date;
use macroquad::rand::gen_range;
use macroquad::rand::srand;
use std::collections::{HashMap, HashSet, VecDeque};

pub struct World {
    grid_radius: u32,
    tiles: HashMap<Hex, Tile>,
    land_tiles: Vec<Hex>, //Es posible que esta deba ser elminada luego TODO
    nations: Vec<Nation>,
    villages: HashMap<GridVertex, Village>,
    roads: HashMap<GridEdge, Road>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerritoryClaimOutcome {
    pub claimed: bool,
    pub defeated_player: Option<usize>,
    pub captured_villages: Vec<VillageType>,
}

struct TerritoryVillageTransferOutcome {
    defeated_player: Option<usize>,
    captured_villages: Vec<VillageType>,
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
            Color::from_rgba(0, 188, 255, 255), // Blue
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
    pub fn nations_mut(&mut self) -> &mut Vec<Nation> {
        &mut self.nations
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
        village.reset_recruitment();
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
        self.claim_territory_with_outcome(player_id, hex).claimed
    }

    pub fn claim_territory_with_outcome(
        &mut self,
        player_id: usize,
        hex: Hex,
    ) -> TerritoryClaimOutcome {
        if self.tiles.get(&hex).map_or(true, |tile| tile.is_water()) {
            return TerritoryClaimOutcome {
                claimed: false,
                defeated_player: None,
                captured_villages: Vec::new(),
            };
        }

        let previous_owner = self.tile_owner(hex);
        if let Some(previous_owner) = previous_owner {
            if previous_owner != player_id {
                self.nations[previous_owner].remove_territory(hex);
            }
        }

        if let Some(tile) = self.tiles.get_mut(&hex) {
            tile.set_owner(Some(player_id as u32));
        }
        self.nations[player_id].add_territory(hex);
        let mut defeated_player = None;
        let mut captured_villages = Vec::new();
        if previous_owner != Some(player_id) {
            self.transfer_orphaned_roads_around(hex, player_id);
            let outcome = self.transfer_villages_around(hex, player_id);
            defeated_player = outcome.defeated_player;
            captured_villages = outcome.captured_villages;
        }
        TerritoryClaimOutcome {
            claimed: true,
            defeated_player,
            captured_villages,
        }
    }

    fn transfer_villages_around(
        &mut self,
        hex: Hex,
        new_owner: usize,
    ) -> TerritoryVillageTransferOutcome {
        let vertices = hex.all_vertices();
        let village_keys: Vec<GridVertex> = self
            .villages
            .iter()
            .filter_map(|(village_key, village)| {
                if village.owner_id == new_owner
                    || !vertices
                        .iter()
                        .any(|vertex| village.vertex.equivalent(vertex))
                {
                    return None;
                }

                let old_owner_keeps_village = village.vertex.coordinates().iter().any(|hex| {
                    self.tile_owner(*hex)
                        .map_or(false, |owner| owner == village.owner_id)
                });

                if old_owner_keeps_village {
                    None
                } else {
                    Some(*village_key)
                }
            })
            .collect();

        let mut defeated_player = None;
        let mut captured_villages = Vec::new();
        for village_key in village_keys {
            if let Some((old_owner, village_type, is_home_capital)) =
                self.transfer_village_owner(village_key, new_owner)
            {
                captured_villages.push(village_type);
                if village_type == VillageType::CAPITAL && is_home_capital {
                    self.set_player_defeated(old_owner, new_owner);
                    defeated_player = Some(old_owner);
                }
            }
        }
        TerritoryVillageTransferOutcome {
            defeated_player,
            captured_villages,
        }
    }

    fn transfer_village_owner(
        &mut self,
        village_key: GridVertex,
        new_owner: usize,
    ) -> Option<(usize, VillageType, bool)> {
        let village = self.villages.get(&village_key)?;
        let old_owner = village.owner_id;
        if old_owner == new_owner {
            return None;
        }

        let vertex = village.vertex;
        let village_type = village.village_type;
        let is_home_capital = self.nation_by_id_opt(old_owner).map_or(false, |nation| {
            nation
                .villages()
                .first()
                .map_or(false, |capital| capital.equivalent(&vertex))
        });

        let village = self.villages.get_mut(&village_key)?;
        village.owner_id = new_owner;

        if let Some(nation) = self.nation_by_id_mut_opt(old_owner) {
            nation.remove_village(vertex);
        }
        if let Some(nation) = self.nation_by_id_mut_opt(new_owner) {
            nation.add_village(vertex);
        }

        Some((old_owner, village_type, is_home_capital))
    }

    fn transfer_all_resources(&mut self, from_player: usize, to_player: usize) {
        if from_player == to_player
            || from_player >= self.nations.len()
            || to_player >= self.nations.len()
        {
            return;
        }

        let resources = self.nations[from_player].resources;
        self.nations[from_player].resources = [0; 5];

        for (target, amount) in self.nations[to_player].resources.iter_mut().zip(resources) {
            *target = target.saturating_add(amount);
        }
    }

    //tranferir todas las carreteras de un jugador a otro
    fn transfer_all_roads(&mut self, owner: usize, to: usize) {
        if owner == to {
            return;
        }
        let roads = if let Some(nation_owner) = self.nation_by_id_mut_opt(owner) {
            nation_owner.roads.clone()
        } else {
            return;
        };

        for road_key in &roads {
            if let Some(road) = self.roads.get_mut(road_key) {
                road.owner_id = to;
            }
        }

        if let Some(nation_to) = self.nation_by_id_mut_opt(to) {
            for road in roads {
                nation_to.add_road(road);
            }

            if let Some(nation_owner) = self.nation_by_id_mut_opt(owner) {
                nation_owner.roads.clear();
            }
        }
    }

    fn transfer_all_villages(&mut self, owner: usize, to: usize) {
        if owner == to {
            return;
        }

        let village_keys: Vec<GridVertex> = self
            .villages
            .iter()
            .filter_map(|(key, village)| (village.owner_id == owner).then_some(*key))
            .collect();

        for village_key in village_keys {
            self.transfer_village_owner(village_key, to);
        }
    }

    //transferir todos los territorios
    pub fn transfer_all_territories(&mut self, owner: usize, to: usize) {
        if owner == to {
            return;
        }

        let territories = if let Some(nation_owner) = self.nation_by_id_mut_opt(owner) {
            nation_owner.territories.clone()
        } else {
            return;
        };

        for territory in &territories {
            if let Some(tile) = self.tiles.get_mut(territory) {
                tile.set_owner(Some(to as u32));
            }
        }

        if let Some(nation_to) = self.nation_by_id_mut_opt(to) {
            for territory in territories {
                nation_to.add_territory(territory);
            }
            let nation_owner = self.nation_by_id_mut(owner);
            nation_owner.territories.clear();
        }
    }
    //transferir todos los soldados
    pub fn transfer_all_soldiers(&mut self, owner: usize, to: usize) {
        if owner == to {
            return;
        }

        let soldiers = if let Some(nation_owner) = self.nation_by_id_mut_opt(owner) {
            nation_owner.soldiers.clone()
        } else {
            return;
        };

        if let Some(nation_to) = self.nation_by_id_mut_opt(to) {
            for soldier in soldiers {
                nation_to.add_soldiers(&soldier.0, soldier.1);
            }
            let nation_owner = self.nation_by_id_mut(owner);
            nation_owner.soldiers.clear();
        }
    }

    //Transferir la propidedad de una carrertera si ya no es controlada por el dueño
    fn transfer_orphaned_roads_around(&mut self, hex: Hex, new_owner: usize) {
        let edges = hex.all_edges();
        let road_keys: Vec<GridEdge> = self
            .roads
            .iter()
            .filter_map(|(road_key, road)| {
                if road.owner_id == new_owner
                    || !edges.iter().any(|edge| road.edge.equivalent(edge))
                {
                    return None;
                }

                let [hex_a, hex_b] = Self::edge_adjacent_hexes(road.edge);
                let old_owner_keeps_road = self
                    .nation_by_id_opt(road.owner_id)
                    .map_or(false, |nation| {
                        nation.has_territory(&hex_a) || nation.has_territory(&hex_b)
                    });

                if old_owner_keeps_road {
                    None
                } else {
                    Some(*road_key)
                }
            })
            .collect();

        for road_key in road_keys {
            self.transfer_road_owner(road_key, new_owner);
        }
    }

    fn transfer_road_owner(&mut self, road_key: GridEdge, new_owner: usize) -> bool {
        let Some(road) = self.roads.get_mut(&road_key) else {
            return false;
        };

        let old_owner = road.owner_id;
        if old_owner == new_owner {
            return false;
        }

        let edge = road.edge;
        road.owner_id = new_owner;

        if let Some(nation) = self.nation_by_id_mut_opt(old_owner) {
            nation.remove_road(edge);
        }
        if let Some(nation) = self.nation_by_id_mut_opt(new_owner) {
            nation.add_road(edge);
        }

        true
    }

    fn edge_adjacent_hexes(edge: GridEdge) -> [Hex; 2] {
        [edge.origin, edge.destination()]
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
        self.villages.values().any(|village| {
            village.owner_id == defender_id
                && village.village_type == VillageType::CAPITAL
                && village.vertex.coordinates().contains(&hex)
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

        if !is_not_occupied {
            return false;
        }

        let hexxes = vertex.coordinates();

        let has_land = hexxes.iter().any(|hex| {
            if let Some(tile) = self.tile_at(*hex) {
                !tile.is_water()
            } else {
                false
            }
        });

        if !has_land {
            return false;
        }

        //sino tiene carreteras la norma de que la villa debe estar en una no incurre
        let nation = self.nation_by_id(_player_id);
        if nation.roads.len() == 0 {
            return true;
        }
        //La villa debe estar conectada  la capital

        //consultar si en las carreteras de la nación incluye ak vertice donde se quiere colocar la nueva villa
        if !self.is_village_connected(_player_id, vertex) {
            return false;
        }

        return true;
    }

    pub fn player_has_village(&self, player_id: usize, village: &Village) -> bool {
        let nation = self.nation_by_id(player_id);
        nation.villages.contains(&village.vertex)
    }
    //conover si un hex está conectado a una village por medio de carreteras
    pub fn is_hex_connected_to_village(&self, player_id: usize, hex: Hex) -> bool {
        hex.all_vertices()
            .into_iter()
            .any(|vertex| self.is_village_connected(player_id, vertex))
    }

    //Conocer si un vertice está conectado a una ciudad por medio de carreteras
    pub fn is_village_connected(&self, player_id: usize, vertex: GridVertex) -> bool {
        let nation = match self.nation_by_id_opt(player_id) {
            Some(p) => p,
            None => return false,
        };

        let mut visited: Vec<GridVertex> = Vec::new();
        let mut queue: VecDeque<GridVertex> = VecDeque::new();

        visited.push(vertex);
        queue.push_back(vertex);

        while let Some(current) = queue.pop_front() {
            if let Some(v) = self.village_at_vertex(current) {
                if self.player_has_village(player_id, v) {
                    return true;
                }
            }

            //ahora recorrer las carreteras
            for road in &nation.roads {
                let [a, b] = road.vertices();

                // current == a, entonces podemos ir a b
                if a.equivalent(&current) {
                    if !visited.iter().any(|v| v.equivalent(&b)) {
                        visited.push(b);
                        queue.push_back(b);
                    }
                }

                // current == b, entonces podemos ir a a
                if b.equivalent(&current) {
                    if !visited.iter().any(|v| v.equivalent(&a)) {
                        visited.push(a);
                        queue.push_back(a);
                    }
                }
            }
        }

        false
    }

    //Obtener las villages conectadas
    pub fn get_conected_villages(&self, player_id: usize, vertex: GridVertex) -> Vec<Village> {
        let mut conected_villages = Vec::new();

        let nation = match self.nation_by_id_opt(player_id) {
            Some(p) => p,
            None => return conected_villages,
        };

        let mut visited: Vec<GridVertex> = Vec::new();
        let mut queue: VecDeque<GridVertex> = VecDeque::new();

        visited.push(vertex);
        queue.push_back(vertex);

        while let Some(current) = queue.pop_front() {
            if let Some(v) = self.village_at_vertex(vertex) {
                if self.player_has_village(player_id, v) {
                    conected_villages.push(v.clone());
                }
            }

            //ahora recorrer las carreteras
            for road in &nation.roads {
                let [a, b] = road.vertices();

                // current == a, entonces podemos ir a b
                if a.equivalent(&current) {
                    if !visited.iter().any(|v| v.equivalent(&b)) {
                        visited.push(b);
                        queue.push_back(b);
                    }
                }

                // current == b, entonces podemos ir a a
                if b.equivalent(&current) {
                    if !visited.iter().any(|v| v.equivalent(&a)) {
                        visited.push(a);
                        queue.push_back(a);
                    }
                }
            }
        }

        conected_villages
    }

    pub fn get_conected_villages_from_hex(&self, player_id: usize, hex: Hex) -> Vec<Village> {
        let mut conected_villages: Vec<Village> = Vec::new();

        let nation = match self.nation_by_id_opt(player_id) {
            Some(p) => p,
            None => return conected_villages,
        };

        let mut visited: Vec<GridVertex> = Vec::new();
        let mut queue: VecDeque<GridVertex> = VecDeque::new();

        // Empezamos desde todos los vértices del hex
        for vertex in hex.all_vertices() {
            if !visited.iter().any(|v| v.equivalent(&vertex)) {
                visited.push(vertex);
                queue.push_back(vertex);
            }
        }

        while let Some(current) = queue.pop_front() {
            // Si en este vértice hay una village del jugador, la añadimos
            if let Some(village) = self.village_at_vertex(current) {
                if self.player_has_village(player_id, village) {
                    // Evitar meter la misma village varias veces
                    let already_added = conected_villages
                        .iter()
                        .any(|v| v.vertex.equivalent(&village.vertex));

                    if !already_added {
                        conected_villages.push(village.clone());
                    }
                }
            }

            // Recorremos carreteras del jugador
            for road in &nation.roads {
                let [a, b] = road.vertices();

                if a.equivalent(&current) {
                    if !visited.iter().any(|v| v.equivalent(&b)) {
                        visited.push(b);
                        queue.push_back(b);
                    }
                }

                if b.equivalent(&current) {
                    if !visited.iter().any(|v| v.equivalent(&a)) {
                        visited.push(a);
                        queue.push_back(a);
                    }
                }
            }
        }

        conected_villages
    }

    pub fn available_recruitment_from_hex(&self, player_id: usize, hex: Hex) -> u32 {
        if self.tile_owner(hex) != Some(player_id) {
            return 0;
        }

        self.get_conected_villages_from_hex(player_id, hex)
            .iter()
            .map(|village| village.available_soldiers_recruitment)
            .sum()
    }

    pub fn consume_recruitment_from_hex(&mut self, player_id: usize, hex: Hex, amount: u32) -> u32 {
        if amount == 0 || self.tile_owner(hex) != Some(player_id) {
            return 0;
        }

        let connected_villages = self.get_conected_villages_from_hex(player_id, hex);
        let mut remaining = amount;
        let mut consumed = 0;

        for connected_village in connected_villages {
            if remaining == 0 {
                break;
            }

            let Some(village_key) = self
                .villages
                .keys()
                .copied()
                .find(|key| key.equivalent(&connected_village.vertex))
            else {
                continue;
            };

            let Some(village) = self.villages.get_mut(&village_key) else {
                continue;
            };

            if village.owner_id != player_id {
                continue;
            }

            let take = remaining.min(village.available_soldiers_recruitment);
            village.available_soldiers_recruitment -= take;
            remaining -= take;
            consumed += take;
        }

        consumed
    }

    pub fn reset_recruitment_for_player(&mut self, player_id: usize) {
        for village in self.villages.values_mut() {
            if village.owner_id == player_id {
                village.reset_recruitment();
            }
        }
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

        //checkear que pertenecen al jugador
        let origin_from_player = self.tile_owner(edge.origin) == Some(player_id);
        let destination_from_player = self.tile_owner(edge.destination()) == Some(player_id);

        if !(origin_from_player || destination_from_player) {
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
        self.can_place_soldiers(hex)
            && self.nation_by_id(player_id).has_territory(hex)
            && self.available_recruitment_from_hex(player_id, *hex) > 0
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

    pub fn player_has_capital(&self, player_id: usize) -> bool {
        self.villages.values().any(|village| {
            village.owner_id == player_id && village.village_type == VillageType::CAPITAL
        })
    }

    pub fn active_player_ids(&self) -> Vec<usize> {
        self.nations
            .iter()
            .filter_map(|nation| self.player_has_capital(nation.id).then_some(nation.id))
            .collect()
    }

    pub fn sole_surviving_player(&self) -> Option<usize> {
        let active_players = self.active_player_ids();
        (active_players.len() == 1).then_some(active_players[0])
    }

    pub fn set_player_defeated(&mut self, player_id: usize, by: usize) {
        self.transfer_all_resources(player_id, by);
        self.transfer_all_roads(player_id, by);
        self.transfer_all_villages(player_id, by);
        self.transfer_all_territories(player_id, by);
        self.transfer_all_soldiers(player_id, by);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nation(id: usize) -> Nation {
        Nation::new(
            id,
            format!("Jugador {}", id + 1),
            Color::new(id as f32, 0.0, 0.0, 1.0),
        )
    }

    fn world_with_owned_road(
        target: Hex,
        edge: GridEdge,
        road_owner: usize,
        road_owner_keeps_adjacent: bool,
    ) -> World {
        let adjacent = edge.destination();
        let mut tiles = HashMap::new();
        let mut target_tile = Tile::land(target, TerrainType::Farm, 6);
        target_tile.set_owner(Some(road_owner as u32));
        tiles.insert(target, target_tile);

        let mut adjacent_tile = Tile::land(adjacent, TerrainType::Forest, 8);
        if road_owner_keeps_adjacent {
            adjacent_tile.set_owner(Some(road_owner as u32));
        }
        tiles.insert(adjacent, adjacent_tile);

        let mut old_owner = nation(road_owner);
        old_owner.add_territory(target);
        if road_owner_keeps_adjacent {
            old_owner.add_territory(adjacent);
        }
        old_owner.add_road(edge);

        let mut roads = HashMap::new();
        roads.insert(edge, Road::new(edge, road_owner));

        World {
            grid_radius: 1,
            tiles,
            land_tiles: vec![target, adjacent],
            nations: vec![old_owner, nation(1)],
            villages: HashMap::new(),
            roads,
        }
    }

    fn world_with_owned_village(
        target: Hex,
        vertex: GridVertex,
        old_owner_has_extra_village: bool,
        village_type: VillageType,
    ) -> World {
        let mut tiles = HashMap::new();
        let mut target_tile = Tile::land(target, TerrainType::Farm, 6);
        target_tile.set_owner(Some(0));
        tiles.insert(target, target_tile);

        let mut old_owner = nation(0);
        old_owner.add_territory(target);
        old_owner.add_village(vertex);
        old_owner.resources = [2, 3, 5, 7, 11];

        let mut villages = HashMap::new();
        villages.insert(vertex, Village::new(vertex, village_type, 0));

        if old_owner_has_extra_village {
            let target_vertices = target.all_vertices();
            let extra_vertex = target
                .all_neighbors()
                .into_iter()
                .flat_map(|neighbor| neighbor.all_vertices())
                .find(|candidate| {
                    !target_vertices
                        .iter()
                        .any(|vertex| vertex.equivalent(candidate))
                })
                .expect("expected an extra vertex outside target");
            old_owner.add_village(extra_vertex);
            villages.insert(
                extra_vertex,
                Village::new(extra_vertex, VillageType::VILLAGE, 0),
            );
        }

        let mut new_owner = nation(1);
        new_owner.resources = [0; 5];

        World {
            grid_radius: 1,
            tiles,
            land_tiles: vec![target],
            nations: vec![old_owner, new_owner],
            villages,
            roads: HashMap::new(),
        }
    }

    fn world_with_recruitment_network() -> (World, Hex) {
        let hex = Hex::ZERO;
        let edge = hex.all_edges()[0];
        let [village_vertex, city_vertex] = edge.vertices();

        let mut tiles = HashMap::new();
        let mut tile = Tile::land(hex, TerrainType::Farm, 6);
        tile.set_owner(Some(0));
        tiles.insert(hex, tile);

        let mut player = nation(0);
        player.resources = [100; 5];
        player.add_territory(hex);
        player.add_village(village_vertex);
        player.add_village(city_vertex);
        player.add_road(edge);

        let mut villages = HashMap::new();
        villages.insert(
            village_vertex,
            Village::new(village_vertex, VillageType::VILLAGE, 0),
        );
        villages.insert(city_vertex, Village::new(city_vertex, VillageType::CITY, 0));

        let mut roads = HashMap::new();
        roads.insert(edge, Road::new(edge, 0));

        (
            World {
                grid_radius: 1,
                tiles,
                land_tiles: vec![hex],
                nations: vec![player, nation(1)],
                villages,
                roads,
            },
            hex,
        )
    }

    #[test]
    fn claim_territory_transfers_road_when_old_owner_no_longer_touches_it() {
        let target = Hex::ZERO;
        let edge = target.all_edges()[0];
        let mut world = world_with_owned_road(target, edge, 0, false);

        assert!(world.claim_territory(1, target));

        assert_eq!(world.roads.get(&edge).map(|road| road.owner_id), Some(1));
        assert!(!world.nation_by_id(0).roads.contains(&edge));
        assert!(world.nation_by_id(1).roads.contains(&edge));
    }

    #[test]
    fn claim_territory_keeps_road_when_old_owner_still_touches_it() {
        let target = Hex::ZERO;
        let edge = target.all_edges()[0];
        let mut world = world_with_owned_road(target, edge, 0, true);

        assert!(world.claim_territory(1, target));

        assert_eq!(world.roads.get(&edge).map(|road| road.owner_id), Some(0));
        assert!(world.nation_by_id(0).roads.contains(&edge));
        assert!(!world.nation_by_id(1).roads.contains(&edge));
    }

    #[test]
    fn claim_territory_keeps_village_when_old_owner_still_touches_vertex() {
        let target = Hex::ZERO;
        let vertex = target.all_vertices()[0];
        let retained_hex = vertex
            .coordinates()
            .into_iter()
            .find(|hex| *hex != target)
            .expect("expected another hex around vertex");
        let mut world = world_with_owned_village(target, vertex, false, VillageType::CITY);
        let mut retained_tile = Tile::land(retained_hex, TerrainType::Forest, 8);
        retained_tile.set_owner(Some(0));
        world.tiles.insert(retained_hex, retained_tile);
        world.nation_by_id_mut(0).add_territory(retained_hex);

        let outcome = world.claim_territory_with_outcome(1, target);

        assert!(outcome.claimed);
        assert_eq!(outcome.defeated_player, None);
        assert!(outcome.captured_villages.is_empty());
        let village = world.villages.get(&vertex).expect("village should exist");
        assert_eq!(village.owner_id, 0);
        assert!(world.nation_by_id(0).villages().contains(&vertex));
        assert!(!world.nation_by_id(1).villages().contains(&vertex));
    }

    #[test]
    fn claim_city_reports_captured_city() {
        let target = Hex::ZERO;
        let vertex = target.all_vertices()[0];
        let mut world = world_with_owned_village(target, vertex, true, VillageType::CITY);

        let outcome = world.claim_territory_with_outcome(1, target);

        assert!(outcome.claimed);
        assert_eq!(outcome.defeated_player, None);
        assert_eq!(outcome.captured_villages, vec![VillageType::CITY]);
    }

    #[test]
    fn claim_territory_transfers_village_to_last_arriving_player() {
        let target = Hex::ZERO;
        let vertex = target.all_vertices()[0];
        let mut world = world_with_owned_village(target, vertex, true, VillageType::CAPITAL);
        let extra_vertex = world
            .nation_by_id(0)
            .villages()
            .iter()
            .copied()
            .find(|candidate| !candidate.equivalent(&vertex))
            .expect("expected an extra village");

        assert!(world.claim_territory(1, target));

        let village = world.villages.get(&vertex).expect("village should exist");
        assert_eq!(village.owner_id, 1);
        assert_eq!(village.village_type, VillageType::CAPITAL);
        assert!(!world.nation_by_id(0).villages().contains(&vertex));
        assert!(world.nation_by_id(1).villages().contains(&vertex));
        assert_eq!(
            world.villages.get(&extra_vertex).map(|v| v.owner_id),
            Some(1)
        );
        assert_eq!(world.nation_by_id(0).resources, [0; 5]);
        assert_eq!(world.nation_by_id(1).resources, [2, 3, 5, 7, 11]);
    }

    #[test]
    fn claim_territory_inherits_resources_when_last_village_is_taken() {
        let target = Hex::ZERO;
        let vertex = target.all_vertices()[0];
        let mut world = world_with_owned_village(target, vertex, false, VillageType::CAPITAL);

        assert!(world.claim_territory(1, target));

        assert_eq!(world.nation_by_id(0).resources, [0; 5]);
        assert_eq!(world.nation_by_id(1).resources, [2, 3, 5, 7, 11]);
    }

    #[test]
    fn claim_non_capital_village_does_not_defeat_player() {
        let target = Hex::ZERO;
        let vertex = target.all_vertices()[0];
        let mut world = world_with_owned_village(target, vertex, false, VillageType::VILLAGE);

        let outcome = world.claim_territory_with_outcome(1, target);

        assert!(outcome.claimed);
        assert_eq!(outcome.defeated_player, None);
        assert_eq!(outcome.captured_villages, vec![VillageType::VILLAGE]);
        assert_eq!(world.nation_by_id(0).resources, [2, 3, 5, 7, 11]);
        assert_eq!(world.nation_by_id(1).resources, [0; 5]);
    }

    #[test]
    fn available_recruitment_from_hex_sums_connected_villages() {
        let (world, hex) = world_with_recruitment_network();

        assert_eq!(world.available_recruitment_from_hex(0, hex), 3);
    }

    #[test]
    fn consume_recruitment_from_hex_spends_connected_pool() {
        let (mut world, hex) = world_with_recruitment_network();

        assert_eq!(world.consume_recruitment_from_hex(0, hex, 2), 2);
        assert_eq!(world.available_recruitment_from_hex(0, hex), 1);
        assert_eq!(world.consume_recruitment_from_hex(0, hex, 10), 1);
        assert_eq!(world.available_recruitment_from_hex(0, hex), 0);
    }

    #[test]
    fn disconnected_hex_has_no_recruitment() {
        let (mut world, _) = world_with_recruitment_network();
        let disconnected_hex = Hex::new(2, 0);
        let mut tile = Tile::land(disconnected_hex, TerrainType::Forest, 8);
        tile.set_owner(Some(0));
        world.tiles.insert(disconnected_hex, tile);
        world.nation_by_id_mut(0).add_territory(disconnected_hex);

        assert_eq!(world.available_recruitment_from_hex(0, disconnected_hex), 0);
        assert_eq!(
            world.consume_recruitment_from_hex(0, disconnected_hex, 2),
            0
        );
    }
}
