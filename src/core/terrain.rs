
// core/terrains/terrains.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerrainType {
    Water,
    GoldMine,
    Forest,
    Quarry,
    Iron,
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

impl TerrainType {
    pub fn color_key(self) -> TerrainColorKey {
        match self {
            TerrainType::Water => TerrainColorKey::Water,
            TerrainType::GoldMine => TerrainColorKey::Gold,
            TerrainType::Forest => TerrainColorKey::Forest,
            TerrainType::Quarry => TerrainColorKey::Stone,
            TerrainType::Iron => TerrainColorKey::Iron,
            TerrainType::Farm => TerrainColorKey::Farm,
        }
    }
}


pub struct Terrain{
    pub kind : TerrainType, //kind of terrain 
    number : Option<u32>, //die number for production, for all terrains except water
// soldiers : Option<u32>, //number of soldiers on this terrain, for all terrains except water

}
impl Default for Terrain {
    fn default() -> Self {
        Self {
            kind: TerrainType::Water,
            number: None,
        //    soldiers: None,
        }
    }
}

impl Terrain {
    pub fn new(kind: TerrainType, number: Option<u32>) -> Self {
        let value = match kind {
            TerrainType::Water => None,
            _ => number.or(Some(0)),
        };

        Self { kind , number: value } //number: value, soldiers }
    }

    pub fn is_water(&self) -> bool {
        self.kind == TerrainType::Water
    }

    pub fn kind(&self) -> TerrainType {
        self.kind
    }

    pub fn default_water() -> Self {
        Self {
            kind: TerrainType::Water,
            number: None,
         //   soldiers: None,
        }
    }


    pub fn number(&self) -> Option<u32>{
        self.number

    }

    pub fn set_number(&mut self, number:u32) {
        if self.kind != TerrainType::Water{
            self.number = Some(number);
        }
    }
   // }

  //  pub fn soldiers(&self) -> Option<u32>{
  //      self.soldiers
  //  }

  //  pub fn set_soldiers(&mut self, soldiers: u32){
    //    if self.kind != TerrainType::Water{
  //          self.soldiers = Some(soldiers);

//}
}
