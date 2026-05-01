use crate::core::constants::Resource;
use egui_macroquad::egui::{ahash::AHashMap, epaint::Vertex};
use hexx::{GridEdge, GridVertex, Hex};
use macroquad::color::Color;

#[derive(PartialEq)]
pub struct Nation {
    // --- IDENTIDAD ---
    pub id: usize,
    pub name: String,
    pub color: Color,

    // --- TERRITORIO ---
    // Un territorio existe si está en el mapa
    pub territories: Vec<Hex>,

    // --- UNIDADES ---
    // Soldados por territorio (clave = Hex)
    pub soldiers: AHashMap<Hex, u32>,

    // --- INFRAESTRUCTURA ---
    pub roads: Vec<GridEdge>,
    pub villages: Vec<GridVertex>,

    // --- ECONOMÍA ---
    pub resources: [u32; 5],
}

impl Nation {
    pub fn new(id: usize, name: String, color: Color) -> Self {
        Self {
            id,
            name,
            color,
            territories: Vec::new(),
            soldiers: AHashMap::new(),
            roads: Vec::new(),
            villages: Vec::new(),
            resources: [100; 5],
        }
    }
    // --- CREATE ---
    pub fn add_territory(&mut self, hex: Hex) {
        if !self.territories.contains(&hex) {
            self.territories.push(hex);
            self.soldiers.entry(hex).or_insert(0); // inicializa soldados
        }
    }

    // --- DELETE ---
    pub fn remove_territory(&mut self, hex: Hex) {
        self.territories.retain(|&h| h != hex);
        self.soldiers.remove(&hex); //quitar también soldados
    }

    // --- READ ---
    pub fn has_territory(&self, hex: &Hex) -> bool {
        self.territories.contains(&hex)
    }

    pub fn all_territories(&self) -> &Vec<Hex> {
        &self.territories
    }
    // --- CREATE / UPDATE ---
    pub fn add_soldiers(&mut self, hex: &Hex, amount: u32) -> bool {
        if self.has_territory(hex) {
            *self.soldiers.entry(*hex).or_insert(0) += amount;
            true
        } else {
            false
        }
    }

    // --- DELETE ---
    pub fn remove_soldiers(&mut self, hex: Hex, amount: u32) -> bool {
        if let Some(current) = self.soldiers.get_mut(&hex) {
            if *current >= amount {
                *current -= amount;
                return true;
            }
        }
        false
    }

    // --- READ ---
    pub fn soldiers_in(&self, hex: Hex) -> u32 {
        *self.soldiers.get(&hex).unwrap_or(&0)
    }

    //CARRETERAS
    // --- CREATE ---
    pub fn add_road(&mut self, edge: GridEdge) -> bool {
        if self.roads.contains(&edge) {
            false
        } else {
            self.roads.push(edge);
            true
        }
    }

    // --- DELETE ---
    pub fn remove_road(&mut self, edge: GridEdge) -> bool {
        let before = self.roads.len();
        self.roads.retain(|e| *e != edge);
        self.roads.len() != before
    }

    // --- READ ---
    pub fn has_road(&self, edge: GridEdge) -> bool {
        self.roads.contains(&edge)
    }

    //VILLAS
    // --- CREATE ---
    pub fn add_village(&mut self, vertex: GridVertex) -> bool {
        if self.villages.contains(&vertex) {
            false
        } else {
            self.villages.push(vertex);
            true
        }
    }

    // --- DELETE ---
    pub fn remove_village(&mut self, vertex: GridVertex) -> bool {
        let before = self.villages.len();
        self.villages.retain(|v| *v != vertex);
        self.villages.len() != before
    }

    // --- READ ---
    pub fn has_village(&self, vertex: GridVertex) -> bool {
        self.villages.contains(&vertex)
    }

    pub fn capital(&self) -> GridVertex {
        self.villages[0]
    }
    pub fn villages(&self) -> &Vec<GridVertex> {
        &self.villages
    }

    // --- READ ---
    pub fn get_resource(&self, resource: Resource) -> u32 {
        resource
            .storage_index()
            .map_or(0, |index| self.resources[index])
    }

    pub fn all_resources(&self) -> [u32; 5] {
        self.resources
    }

    // --- UPDATE ---
    pub fn add_resource(&mut self, resource: Resource, amount: u32) {
        if let Some(index) = resource.storage_index() {
            self.resources[index] = self.resources[index].saturating_add(amount);
        }
    }

    pub fn sub_resource(&mut self, resource: Resource, amount: u32) -> bool {
        let Some(index) = resource.storage_index() else {
            return false;
        };

        if self.resources[index] >= amount {
            self.resources[index] -= amount;
            true
        } else {
            false
        }
    }
    //RECURSOS
    pub fn add_resources(&mut self, amounts: [u32; 5]) {
        for (resource, amount) in self.resources.iter_mut().zip(amounts.iter()) {
            *resource = resource.saturating_add(*amount);
        }
    }

    // --- LOGIC ---
    pub fn can_afford(&self, cost: [u32; 5]) -> bool {
        self.resources.iter().zip(cost.iter()).all(|(a, b)| a >= b)
    }

    pub fn try_pay(&mut self, cost: [u32; 5]) -> bool {
        if self.can_afford(cost) {
            for (resource, cost) in self.resources.iter_mut().zip(cost.iter()) {
                *resource -= *cost;
            }
            true
        } else {
            false
        }
    }
}
