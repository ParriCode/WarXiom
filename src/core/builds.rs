use crate::core::nation::Nation;
use hexx::EdgeDirection;
use hexx::GridEdge;
use hexx::GridVertex;
use hexx::Hex;
use hexx::Vec2;
use hexx::VertexDirection;
use std::cell::RefCell;
use std::rc::Rc;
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

pub enum VillageType {
    CAPITAL,
    CITY,
    VILLAGE,
}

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
