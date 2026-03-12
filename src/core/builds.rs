use hexx::EdgeDirection;
use hexx::GridEdge;
use hexx::GridVertex;
use hexx::Hex;
use hexx::VertexDirection;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Road {
    // La arista identifica de forma única la posición entre dos hexágonos
    pub edge: GridEdge,
}

impl Road {
    pub fn new(grid: GridEdge) -> Self {
        Self { edge: grid }
    }
}

pub enum VillageType{
    CAPITAL,
    CITY,
    VILLAGE,
}

pub struct Village {
    pub vertex: GridVertex,
    pub village_type : VillageType,
}

impl Village {
    pub fn new(vertex: GridVertex,  village_type : VillageType) -> Self {
        Self { vertex,  village_type}
    }
}
