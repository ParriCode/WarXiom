use hexx::GridEdge;
use hexx::GridVertex;

pub const ROAD_ICON: &str = "\u{f07fe}";
pub const SOLDIER_ICON: &str = "\u{f0787}";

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
#[derive(Clone, Copy, PartialEq, Debug)]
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
}
#[derive(Clone, Copy)]
pub struct Village {
    pub vertex: GridVertex,
    pub village_type: VillageType,
    pub owner_id: usize,
}

impl Village {
    pub fn new(vertex: GridVertex, village_type: VillageType, owner_id: usize) -> Self {
        Self {
            vertex,
            village_type,
            owner_id,
        }
    }
}
