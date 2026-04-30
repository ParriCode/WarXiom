pub const HEX_SIZE: f32 = 40.0;
pub const ROAD_WIDTH: f32 = 0.5;
pub const ROAD_HEIGHT: f32 = 0.25;
pub const VILLAGE_RADIUS: f32 = 0.3;
pub const TILE_NUMBER_SIZE: f32 = 12.0;
pub const WORLD_RADIUS: u32 = 7;

/// Defines the resources available in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Resource {
    Gold = 0,
    Wood = 1,
    Stone = 2,
    Iron = 3,
    Food = 4,
    Water = 5,
}

impl Resource {
    pub const BASIC_COUNT: usize = 5;

    pub fn storage_index(self) -> Option<usize> {
        match self {
            Self::Gold => Some(0),
            Self::Wood => Some(1),
            Self::Stone => Some(2),
            Self::Iron => Some(3),
            Self::Food => Some(4),
            Self::Water => None,
        }
    }

    /// Devuelve el icono de Nerd Font asociado
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Water => "\u{f058c}",
            Self::Gold => "\u{ede8}",   // Icono de Monedas
            Self::Wood => "\u{f1bb}",   // Icono de Árbol
            Self::Stone => "\u{f1a49}", // Icono de Rocas
            Self::Iron => "\u{f124f}",  // Icono de Lingotes
            Self::Food => "\u{f141f}",  // Icono de Comida
        }
    }

    /// Devuelve el nombre para mostrar en la UI
    pub fn name(&self) -> &'static str {
        match self {
            Self::Gold => "Oro",
            Self::Wood => "Madera",
            Self::Stone => "Piedra",
            Self::Iron => "Hierro",
            Self::Food => "Comida",
            Self::Water => "Agua",
        }
    }

    /// Facilita la iteración sobre todos los tipos
    pub fn all() -> [Self; 5] {
        [Self::Gold, Self::Wood, Self::Stone, Self::Iron, Self::Food]
    }
}
