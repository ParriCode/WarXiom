use hexx::EdgeDirection;
use hexx::GridEdge;
use hexx::GridVertex;
use hexx::Hex;
use hexx::VertexDirection;
use crate::core::nation::Nation;
use std::rc::Rc;
use std::cell::RefCell;
#[derive(Debug, Clone, PartialEq, Eq, Hash)]

pub struct Road {
    // La arista identifica de forma única la posición entre dos hexágonos
    pub edge: GridEdge,
    pub owner_id: usize,
}

impl Road {
    pub fn new(edge: GridEdge, owner_id: usize) -> Self {
        Self { edge, owner_id }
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
    pub owner_id : usize,
}

impl Village {
    pub fn new(vertex: GridVertex,  village_type : VillageType , owner_id : usize ) -> Self {
        Self { vertex,  village_type, owner_id }
    }
}
