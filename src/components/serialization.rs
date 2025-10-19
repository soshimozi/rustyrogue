
use bracket_lib::prelude::FontCharType;
use serde::{Deserialize, Serialize};
use specs::prelude::*;
use specs_derive::*;

use crate::map::Map;


// Serialization helper code. We need to implement ConvertSaveload for each type that contains an
// Entity.

pub struct SerializeMe;

// Special component that exists to help serialize the game data
#[derive(Component, Serialize, Deserialize, Clone)]
pub struct SerializationHelper {
    pub map : Map
}

// Keep it primitive: no Entity, no heavy fields.
#[derive(Clone, Serialize, Deserialize)]
pub struct SavedLevel {
    pub depth: i32,
    pub map: Map,                  // your Map already clones; if it lacks serde, add it just to Map
    pub entities: Vec<SavedEntity>
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedEntity {
    pub pos: SavedPosition,
    pub renderable: Option<SavedRenderable>,
    pub name: Option<String>,
    pub is_monster: bool,
    pub blocks_tile: bool,
    pub is_item: bool,
    pub viewshed_range: Option<i32>,
    pub combat: Option<SavedCombat>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedPosition { pub x: i32, pub y: i32 }

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedRenderable {
    pub glyph: FontCharType,
    // store colors as tuples to avoid needing serde on RGB
    pub fg: (f32, f32, f32),
    pub bg: (f32, f32, f32),
    pub render_order: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedCombat {
    pub max_hp: i32,
    pub hp: i32,
    pub defense: i32,
    pub power: i32,
}

