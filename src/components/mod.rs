use specs::prelude::*;
use specs_derive::*;
use bracket_lib::prelude::{FontCharType, Point, RGB};
use serde::{Serialize, Deserialize};
use specs::saveload::{Marker, ConvertSaveload};
use specs::error::NoError;

use crate::map::Map;

#[derive(Component, ConvertSaveload, Clone)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Component, ConvertSaveload, Clone)]
pub struct Renderable {
    pub glyph: FontCharType,
    pub fg: RGB,
    pub bg: RGB,
    pub render_order : i32
}

#[derive(Component, Serialize, Deserialize, Clone)]
pub struct Player {}

#[derive(Component, ConvertSaveload, Clone)]
pub struct Viewshed {
    pub visible_tiles : Vec<Point>,
    pub range : i32,
    pub dirty : bool
}

#[derive(Component, Debug, Serialize, Deserialize, Clone)]
pub struct Monster {}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct Name {
    pub name : String
}

#[derive(Component, Debug, Serialize, Deserialize, Clone)]
pub struct BlocksTile {}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct CombatStats {
    pub max_hp : i32,
    pub hp : i32,
    pub defense : i32,
    pub power : i32
}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct WantsToMelee {
    pub target : Entity
}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct SufferDamage {
    pub amount : Vec<i32>
}

impl SufferDamage {
    pub fn new_damage(store: &mut WriteStorage<SufferDamage>, victim: Entity, amount: i32) {
        if let Some(suffering) = store.get_mut(victim) {
            suffering.amount.push(amount);
        } else {
            let dmg = SufferDamage { amount : vec![amount] };
            store.insert(victim, dmg).expect("Unable to insert damage");
        }
    }
}

#[derive(Component, Debug, Serialize, Deserialize, Clone)]
pub struct Item {}

#[derive(Component, Debug, Serialize, Deserialize, Clone)]
pub struct Consumable {}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct Ranged {
    pub range : i32
}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct InflictsDamage {
    pub damage : i32
}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct AreaOfEffect {
    pub radius : i32
}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct Confusion {
    pub turns : i32
}

#[derive(Component, Debug, ConvertSaveload, Clone)]
pub struct ProvidesHealing {
    pub heal_amount : i32
}

#[derive(Component, Debug, ConvertSaveload)]
pub struct InBackpack {
    pub owner : Entity
}

#[derive(Component, Debug, ConvertSaveload)]
pub struct WantsToPickupItem {
    pub collected_by : Entity,
    pub item : Entity
}

#[derive(Component, Debug, ConvertSaveload)]
pub struct WantsToUseItem {
    pub item : Entity,
    pub target : Option<Point>
}

#[derive(Component, Debug, ConvertSaveload)]
pub struct WantsToDropItem {
    pub item : Entity
}

// Serialization helper code. We need to implement ConvertSaveload for each type that contains an
// Entity.

pub struct SerializeMe;

// Special component that exists to help serialize the game data
#[derive(Component, Serialize, Deserialize, Clone)]
pub struct SerializationHelper {
    pub map : super::map::Map
}

#[derive(Component, Debug, Serialize, Deserialize, Clone)]
pub struct Bleeding {
    /// Damage applied each turn while bleeding
    pub damage_per_turn: i32,
    /// Turns remaining (decremented each tick; remove component when <= 0)
    pub turns_remaining: i32,
}

impl Bleeding {
    pub fn new(damage_per_turn: i32, turns: i32) -> Self {
        Self { damage_per_turn, turns_remaining: turns }
    }
}

#[derive(Component, Debug, Serialize, Deserialize, Clone)]
pub struct CausesBleeding {
    /// % chance (0–100) to inflict bleeding on hit
    pub chance_percent: i32,
    /// Damage per turn range (inclusive)
    pub dpt_min: i32,
    pub dpt_max: i32,
    /// Duration range in turns (inclusive)
    pub dur_min: i32,
    pub dur_max: i32,
}

impl CausesBleeding {
    pub fn new(chance_percent: i32, dpt_min: i32, dpt_max: i32, dur_min: i32, dur_max: i32) -> Self {
        Self { chance_percent, dpt_min, dpt_max, dur_min, dur_max }
    }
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

