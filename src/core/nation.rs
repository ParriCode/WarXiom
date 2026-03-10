//! # nation.rs
//!
//! ## Propósito
//! Modelar una nación en el juego, incluyendo su nombre, color , territorios controlados e infraestructura.
//!
//! ## Responsabilidades
//! - Mantener información identificativa sobre la nación (nombre, color).
//! - Gestionar los recursos que controla la nación.
//! - Mantener una referencia a los territorios que controla .
//! - TODO Gestionar la infraestructura de la nación.
//!
//! ## No hace / Fuera de alcance
//! - Lógica de combate o producción (esto se maneja en otros módulos).
//! - Interacciones directas con el usuario o renderizado (esto se maneja en el módulo de renderizado).
//! - Quitar y poner territorios esto lo hará el GameManager, la nación solo es una abstracción de un jugador, no es responsable de gestionar su territorio, solo de tener una referencia a él.
//!
//! ## Tipos principales
//! - [`Nation`]: Representa una nación en el juego, con su nombre, color y territorios controlados.
//! - .[`Default`]: Implementación por defecto de una nación (puede ser un estado neutral o vacío).
//!
//! ## Funciones principales
//! - [`new`]: Crea una nueva nación con un nombre, color y territorios iniciales.
//! - [`add_territory`]: Agrega un territorio a la nación.
//! - [`remove_territory`]: Elimina un territorio de la nación.
//! - [`get_territories`]: Devuelve una lista de los territorios controlados
//! - [`get_resources`]: Devuelve los recursos totales controlados por la nación (suma de los recursos de sus territorios).
//! - [`update_resources`]: Actualiza los recursos de la nación en función de los cambios
//! - [`max_soldiers`]: Devuelve la cantidad máxima de soldados que la nación puede reclutar en función de sus territorios e infraestructura.
//! - [`fn_b`]: <Qué hace>
//!
//! ## Flujo / Ciclo de vida (si aplica)
//! 1. Creación de la nación con `new`.
//! 2. Agregar territorios a la nación a medida que el jugador conquista nuevos territorios.
//! 3. Actualizar los recursos de la nación al final de cada turno o cuando ocurran cambios en los territorios.
//! 4. Eliminar territorios si son conquistados por otros jugadores.
//! 5. La nación puede ser eliminada si pierde todos sus territorios o por otras condiciones de victoria/derrota.
//!
//!
//! ## Dependencias
//! - Internas: [`Territory`] (para mantener referencias a los territorios controlados), [`World`] (para acceder a la información del mundo y sus territorios).
//! - Externas: [`hexx::Hex`] (para identificar territorios en el mapa hexagonal), [`AHashMap`] (para almacenar los territorios controlados de manera eficiente).
//!
//! ## Invariantes / Reglas
//! - Una nación no puede controlar territorios de tipo agua.
//! - Una nación solo puede tener un territorio capital
//!
//!
//! ## Notas
//! - La implementación actual es mínima y funcional para la primera demo
//!
//! ## Ejemplos
//! ```no_run
//! use crate::core::nation::Nation;
//!
//! ```
//!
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

use crate::core::builds::Road;
use crate::core::builds::Village;
use egui_macroquad::egui::ahash::AHashMap;
use hexx::GridEdge;
use hexx::GridVertex;
use hexx::Hex;
use std::hash::Hash;

use crate::core::tile::Tile;
pub struct Nation {
    pub name: String,
    pub color: (u8, u8, u8),   // RGB
    pub territories: Vec<Hex>, // Changed from AHashMap to simplify
    pub roads: AHashMap<GridEdge, Road>,
    pub villages: AHashMap<GridVertex, Village>,
}

impl Nation {
    pub fn new(name: String, color: (u8, u8, u8)) -> Self {
        Self {
            name,
            color,
            territories: Vec::new(),
            roads: AHashMap::new(),
            villages: AHashMap::new(),
        }
    }

    pub fn add_territory(&mut self, hex: Hex) {
        if !self.territories.contains(&hex) {
            self.territories.push(hex);
        }
    }

    pub fn remove_territory(&mut self, hex: Hex) {
        self.territories.retain(|&h| h != hex);
    }

    pub fn add_road(&mut self, road: Road) {
        self.roads.insert(road.edge, road);
    }

    pub fn remove_road(&mut self, road: Road) {
        self.roads.remove(&road.edge);
    }

    pub fn add_village(&mut self, village: Village) {
        self.villages.insert(village.vertex, village);
    }

    pub fn remove_village(&mut self, village: Village) {
        self.villages.remove(&village.vertex);
    }
}
