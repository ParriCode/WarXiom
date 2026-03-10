
use crate::core::tile::{Tile, TerrainType};
use std::collections::HashMap; // AHashMap es genial, pero HashMap es el estándar si no tienes problemas de rendimiento
use hexx::Hex;
use macroquad::rand::gen_range; // La ruta correcta en Macroquad
use macroquad::rand::srand; // La ruta correcta en Macroquad
use macroquad::miniquad::date;
pub struct World {
    grid_radius: u32,
    tiles: HashMap<Hex, Tile>,
}

impl World {
    pub fn default() -> Self { // En Rust, "default" suele ser sin argumentos, pero "new" es más descriptivo aquí
        let grid_radius = 7;
        let mut tiles : HashMap<Hex, Tile>  = HashMap::new();
        let mut id_counter = 0; // Necesitamos un ID para el constructor de Territory
        //semilla pseudoaleatoria
        let seed = (date::now() * 1000.0) as u64;
        srand(seed);
        
        let mut rng = 0;
        let mut water_probability = 0;

        let mut all_hexes: Vec<Hex> = Hex::ZERO.range(grid_radius).collect();

        for hex in Hex::ZERO.range(grid_radius) {



            let terrain_type : TerrainType;
            if hex.distance_to(Hex::ZERO).abs() as u32 == grid_radius{
                terrain_type = TerrainType::Water;
            }else {
                    // Se calcula la probabilidad de que surja un terreno
                //  Si ese terreno no es agua y además alguna de sus vecinos son agua , se vuelve a calcular
                // ASí al haber agua junta aumenta la probabilidad de que haya un terreno con agua
                // Si tiene vecinos con agua , cuantos más, más aumenta la probabilidad
                let mut neighbour_with_water : u32 = 0; 
                for neighbour_hex in hex.all_neighbors(){
                    if let Some(t) = tiles.get(&neighbour_hex){
                        if t.kind() == TerrainType::Water{
                            neighbour_with_water += 1;
                            
                        }
                    }
                }
                //La probabilidad de que habiendo agua cerca haya más agua incrementa 
                water_probability =  match neighbour_with_water{
                    0 => 10,
                    1 => 20,
                    2 => 20,
                    3 => 30,
                    4 => 40,
                    5 => 50,
                    _ => 100,
                };

                rng = gen_range(0, 100);

                if rng < water_probability {
                    terrain_type = TerrainType::Water;
                }else{
                    rng = gen_range(0, 5); 
                    terrain_type    = match rng {
                        0 => TerrainType::Quarry,
                        1 => TerrainType::Forest,
                        2 => TerrainType::GoldMine,
                        3 => TerrainType::IronMine,
                        _ => TerrainType::Farm,
                    }
                    
                }
            }
            // 2. Calculamos el número (solo si no es agua)
            let number = if terrain_type == TerrainType::Water {
                0 
            } else {
                let mut n = gen_range(2, 13);
                while n == 7 { n = gen_range(2, 13); }
                n
            };

            // 3. Creamos el territorio
            // Asumo que Territory::new(id, owner, soldiers, number, terrain)
            let territory = Tile::new(terrain_type, number);
            tiles.insert(hex, territory);
            id_counter += 1;
        }

        Self {
            grid_radius,
            tiles,
        }
    }
    pub fn for_each_tile<F>(&self, mut f : F )
    where 
        F: FnMut(Hex, &Tile){
            for (hex, tile) in &self.tiles{
                f(*hex, tile);
            }
        }
    pub fn for_each_neightbout_at<F>(&self, hex : Hex ,  f : F )
    where 
        F: Fn(Hex, &Tile){
            for neighboor_hex in hex.all_neighbors(){
                if let Some(tile) = self.tiles.get(&neighboor_hex){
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



    // ... tus otros métodos están bien
}