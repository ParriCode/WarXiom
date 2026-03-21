use hexx::Hex;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerrainType {
    Water,
    GoldMine,
    Forest,
    Quarry,
    IronMine,
    Farm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerrainColorKey {
    Water,
    Gold,
    Forest,
    Stone,
    Iron,
    Farm,
}
/// # resource.rs
/// 
/// Defines the resources available in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Resource {
    Gold = 0,
    Wood = 1,
    Stone = 2,
    Iron = 3,
    Food = 4,
}

impl Resource {
    pub fn all() -> std::slice::Iter<'static, Resource> {
        static RESOURCES: [Resource; 5] = [
            Resource::Gold,
            Resource::Wood,
            Resource::Stone,
            Resource::Iron,
            Resource::Food,
        ];
        RESOURCES.iter()
    }
}


impl TerrainType {
    pub fn color_key(self) -> TerrainColorKey {
        match self {
            TerrainType::Water => TerrainColorKey::Water,
            TerrainType::GoldMine => TerrainColorKey::Gold,
            TerrainType::Forest => TerrainColorKey::Forest,
            TerrainType::Quarry => TerrainColorKey::Stone,
            TerrainType::IronMine => TerrainColorKey::Iron,
            TerrainType::Farm => TerrainColorKey::Farm,
        }
    }

    pub fn to_resource(self) -> Option<Resource> {
        match self {
            TerrainType::GoldMine => Some(Resource::Gold),
            TerrainType::Forest => Some(Resource::Wood),
            TerrainType::Quarry => Some(Resource::Stone),
            TerrainType::IronMine => Some(Resource::Iron),
            TerrainType::Farm => Some(Resource::Food),
            TerrainType::Water => None,
        }
    }
}

/// Tile = (Terrain + Territory) en una sola estructura.
/// Invariantes:
/// - Si `kind == Water` => `number=None`, `owner=None`, `soldiers=0`.
/// - Si `kind != Water` => `number=Some(n)` (idealmente 2..=12 y n != 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    hex: Hex,
    kind: TerrainType,
    number: Option<u32>, // número de producción (None si agua)
    owner: Option<u32>,  // dueño (None si agua o neutral)
    soldiers: u32,       // tropas (0 si agua)
}

impl Default for Tile {
    fn default() -> Self {
        Self::water(Hex::ZERO)
    }
}

impl Tile {
    pub fn new(hex: Hex, kind: TerrainType, number: Option<u32>) -> Self {
        if kind == TerrainType::Water {
            return Self::water(hex);
        } else {
            if number == None {
                panic!("Si el polígono es agua no puede ser None");
            }
        }
        //  debug_assert!(kind != TerrainType::Water, "Usa Tile::water() para agua");
        // Validación recomendada (puedes cambiar a Result si prefieres):
        //  debug_assert!((2..=12).contains(&number) && number != 7, "Número inválido de producción");

        Self {
            hex,
            kind,
            number: number,
            owner: None,
            soldiers: 0,
        }
    }
    /// Crea un tile de agua (sin número, sin dueño, sin tropas).
    ///
    pub fn water(hex: Hex) -> Self {
        Self {
            hex,
            kind: TerrainType::Water,
            number: None,
            owner: None,
            soldiers: 0,
        }
    }

    /// Crea un tile de tierra con número de producción.
    pub fn land(hex: Hex, kind: TerrainType, number: u32) -> Self {
        debug_assert!(kind != TerrainType::Water, "Usa Tile::water() para agua");
        // Validación recomendada (puedes cambiar a Result si prefieres):
        debug_assert!(
            (2..=12).contains(&number) && number != 7,
            "Número inválido de producción"
        );

        Self {
            hex,
            kind,
            number: Some(number),
            owner: None,
            soldiers: 0,
        }
    }

    pub fn hex(&self) -> Hex {
        self.hex
    }

    /// Tipo de terreno.
    pub fn kind(&self) -> TerrainType {
        self.kind
    }

    /// Clave para render (color/material).
    pub fn color_key(&self) -> TerrainColorKey {
        self.kind.color_key()
    }

    pub fn is_water(&self) -> bool {
        self.kind == TerrainType::Water
    }

    /// Número de producción (None si agua).
    pub fn number(&self) -> Option<u32> {
        self.number
    }

    /// Cambia el número solo si NO es agua.
    pub fn set_number(&mut self, number: u32) {
        if self.is_water() {
            return;
        }
        // recomendado validar aquí también
        self.number = Some(number);
    }

    /// Dueño (None si agua o neutral).
    pub fn owner(&self) -> Option<u32> {
        if self.is_water() { None } else { self.owner }
    }

    /// Asigna dueño solo si NO es agua.
    pub fn set_owner(&mut self, owner: Option<u32>) {
        if self.is_water() {
            return;
        }
        self.owner = owner;
    }

    /// Tropas (0 si agua).
    pub fn soldiers(&self) -> u32 {
        if self.is_water() { 0 } else { self.soldiers }
    }

    /// Cambia tropas solo si NO es agua.
    pub fn set_soldiers(&mut self, soldiers: u32) {
        if self.is_water() {
            return;
        }
        self.soldiers = soldiers;
    }

    /// Cambia el tipo de terreno, manteniendo invariantes automáticamente.
    /// - Si lo pones en Water => limpia number/owner/soldiers.
    /// - Si lo pones en tierra y no hay number => pone 0 como placeholder.
    pub fn set_kind(&mut self, kind: TerrainType) {
        self.kind = kind;

        if self.is_water() {
            self.number = None;
            self.owner = None;
            self.soldiers = 0;
        } else if self.number.is_none() {
            self.number = Some(0); // placeholder; mejor asignarlo explícitamente
        }
    }
}
