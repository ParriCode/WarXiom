use egui_macroquad::egui::ahash::AHashMap;
use hexx::Hex;

use crate::core::territory::Territory;
struct Nation{
    name: String,
    color: (u8, u8, u8), // RGB
    territories : AHashMap<Hex , &Territory>

}