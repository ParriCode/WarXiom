use hexx::GridEdge;
use hexx::GridVertex;

/// Coste en orden: [Oro, Madera, Piedra, Hierro, Comida].
pub type BuildCost = [u32; 5];

pub const ROAD_ICON: &str = "\u{f07fe}";
pub const SOLDIER_ICON: &str = "\u{f0787}";
pub const ROAD_COST: BuildCost = [0, 2, 2, 0, 0];
pub const SOLDIER_COST: BuildCost = [1, 0, 0, 1, 1];
pub const VILLAGE_COST: BuildCost = [1, 1, 2, 0, 1];

pub const CITY_COST: BuildCost = [6, 2, 3, 0, 6];
pub const CAPITAL_COST: BuildCost = [0, 0, 0, 0, 0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildKind {
    Road,
    Village,
    Soldier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildTarget {
    Edge,
    Vertex,
    Hex,
}

impl BuildKind {
    pub const ALL: [Self; 3] = [Self::Road, Self::Village, Self::Soldier];

    pub fn name(self) -> &'static str {
        match self {
            Self::Road => "Carretera",
            Self::Village => "Villa",
            Self::Soldier => "Soldado",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Road => "Las carreteras permiten expandir el imperio",
            Self::Village => "Crea villas para hacer crecer tu imperio",
            Self::Soldier => "Crear soldado que luche por tu imperio",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Road => ROAD_ICON,
            Self::Village => VillageType::VILLAGE.icon(),
            Self::Soldier => SOLDIER_ICON,
        }
    }

    pub fn cost(self) -> BuildCost {
        match self {
            Self::Road => ROAD_COST,
            Self::Village => VillageType::VILLAGE.cost(),
            Self::Soldier => SOLDIER_COST,
        }
    }

    pub fn target(self) -> BuildTarget {
        match self {
            Self::Road => BuildTarget::Edge,
            Self::Village => BuildTarget::Vertex,
            Self::Soldier => BuildTarget::Hex,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]

pub struct Road {
    // La arista identifica de forma única la posición entre dos hexágonos
    pub edge: GridEdge,
    pub owner_id: usize,
    //    pub pos_center: Vec2,
}

impl Road {
    pub fn new(edge: GridEdge, owner_id: usize) -> Self {
        Self { edge, owner_id }
    }
}

//Enum de los tipos de villa que puede haber, se empieza por el 1 para tener la suma automática y ahorrarse un calculo muy tonto
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VillageType {
    VILLAGE = 1,
    CITY = 2,
    CAPITAL = 3,
}

impl VillageType {
    pub fn icon(&self) -> &'static str {
        match self {
            VillageType::VILLAGE => "\u{f015}",
            VillageType::CITY => "\u{f0d15}",
            VillageType::CAPITAL => "\u{f011a}",
        }
    }

    pub fn cost(&self) -> BuildCost {
        match self {
            VillageType::VILLAGE => VILLAGE_COST,
            VillageType::CITY => CITY_COST,
            VillageType::CAPITAL => CAPITAL_COST,
        }
    }

    pub fn production_amount(&self) -> u32 {
        match self {
            VillageType::VILLAGE => 1,
            VillageType::CITY => 2,
            VillageType::CAPITAL => 3,
        }
    }

    pub fn recruitment_limit(&self) -> u32 {
        match self {
            VillageType::VILLAGE => 1,
            VillageType::CITY => 2,
            VillageType::CAPITAL => 3,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Village {
    pub vertex: GridVertex,
    pub village_type: VillageType,
    pub owner_id: usize,
    pub available_soldiers_recruitment: u32,
}

impl Village {
    pub fn new(vertex: GridVertex, village_type: VillageType, owner_id: usize) -> Self {
        let available_soldiers_recruitment = village_type.recruitment_limit();
        Self {
            vertex,
            village_type,
            owner_id,
            available_soldiers_recruitment,
        }
    }

    pub fn reset_recruitment(&mut self) {
        self.available_soldiers_recruitment = self.village_type.recruitment_limit();
    }
}
