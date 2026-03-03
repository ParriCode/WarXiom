//! # core::<módulo>
//!
//! ## Rol en la arquitectura
//! Este módulo pertenece a **core/** y contiene lógica de dominio.
//! Debe evitar dependencias de render/UI.
//!
//! ## Propósito
//! <Qué parte del dominio modela: mundo, territorio, recursos, etc.>
//!
//! ## Modelo de datos
//! - <Qué structs/enums define y qué significan>
//!
//! ## Reglas e invariantes del dominio
//! - <Ej.: un territorio de agua no puede tener edificios>
//! - <Ej.: una nación solo tiene 1 capital>
//!
//! ## API pública
//! - <Lista de funciones públicas y su intención>
//!
//! ## Persistencia / serialización (si aplica)
//! - <Cómo se guardaría/cargaría, formatos, etc.>
//!
//! ## Testing
//! - Qué testear aquí:
//!   - <Regla 1>
//!   - <Regla 2>

use crate::core::terrain::{Terrain, TerrainType};

pub struct Territory {
    id: u32,
    // nation: String,
    owner: Option<u32>, // ID del jugador dueño del territorio
    soldiers: u32,      // Número de soldados en el territorio
    //number: u32, // Dado que representa la probabilidad de obtener recursos, se asigna un número entre 2 y 12 (excluyendo el 7)
    terrain: TerrainType, // Tipo de terreno del territorio
}

impl Default for Territory {
    fn default() -> Self {
        Self {
            id: 0,
            owner: None,
            soldiers: 0,
            terrain: TerrainType::Forest,
        }
    }
}

impl Territory {
    pub fn new(id: u32, owner: Option<u32>, soldiers: u32, terrain: TerrainType) -> Self {
        if terrain == TerrainType::Water {
            panic!("No se puede crear un territorio de tipo Agua");
        }
        Self {
            id,
            owner,
            soldiers,
            terrain,
        }
    }

    pub fn is_water(&self) -> bool {
        self.terrain == TerrainType::Water
    }

    pub fn owner(&self) -> Option<u32> {
        if self.is_water() { None } else { self.owner }
    }
    pub fn set_owner(&mut self, owner: Option<u32>) {
        self.owner = owner;
    }

    pub fn soldiers(&self) -> u32 {
        self.soldiers
    }

    pub fn set_soldiers(&mut self, soldiers: u32) {
        self.soldiers = soldiers;
    }

    pub fn terrain(&self) -> TerrainType {
        self.terrain
    }
    pub fn set_terrain(&mut self, terrain: TerrainType) {
        self.terrain = terrain;
    }
}
