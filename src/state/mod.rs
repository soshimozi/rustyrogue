use bracket_lib::prelude::{BTerm, GameState, Point};
use serde::{Deserialize, Serialize};
use specs::rayon::result;
use specs::{Entity, RunNow};
use specs::prelude::{Join, World, WorldExt};

use crate::components::{BlocksTile, CombatStats, InBackpack, Item, Monster, Name, Player, Ranged, SavedCombat, SavedEntity, SavedLevel, SavedPosition, SavedRenderable, Viewshed, WantsToDropItem, WantsToUseItem};
use crate::{gamelog, spawner};
use crate::gui::{draw_ui, drop_item_menu, main_menu, ranged_target, show_inventory, show_leave, ItemMenuResult, MainMenuResult, YesNoMenuResult};
use crate::player::player_input;
use crate::resources::TurnCounter;
use crate::systems::damage_system::delete_the_dead;
use crate::systems::saveload_system::{self, save_game};
use crate::{
  components::{Position, Renderable}, 
  gui::MainMenuSelection, map::{draw_map, Map}, 
  systems::{
    damage_system::DamageSystem, 
    inventory_system::{
      ItemCollectionSystem, 
      ItemDropSystem, 
      ItemUseSystem}, 
    map_indexing_system::MapIndexingSystem, 
    melee_combat_system::MeleeCombatSystem, 
    monster_ai_system::MonsterAI, 
    visibility_system::VisibilitySystem,
    bleeding_system::BleedingSystem
  }
};

type Depth = i32;

#[derive(PartialEq, Copy, Clone)]
pub enum RunState { AwaitingInput,
    PreRun,
    PlayerTurn,
    MonsterTurn,
    ShowInventory,
    ShowDropItem,
    ShowTargeting { range : i32, item : Entity},
    MainMenu { menu_selection : MainMenuSelection },
    SaveGame,
    GoDownStairs,
    GoUpStairs,
    AskToLeave
}


pub struct State {
    pub ecs: World,
    pub saved_levels: std::collections::HashMap<Depth, SavedLevel>,
}

impl State {
    fn run_systems(&mut self) {
        let mut vis = VisibilitySystem{};
        vis.run_now(&self.ecs);
        let mut mob = MonsterAI{};
        mob.run_now(&self.ecs);
        let mut mapindex = MapIndexingSystem{};
        mapindex.run_now(&self.ecs);
        let mut melee = MeleeCombatSystem{};
        melee.run_now(&self.ecs);

        let mut bleeding = BleedingSystem{};
        bleeding.run_now(&self.ecs);       
        
        let mut damage = DamageSystem{};
        damage.run_now(&self.ecs);
        let mut pickup = ItemCollectionSystem{};
        pickup.run_now(&self.ecs);
        let mut itemuse = ItemUseSystem{};
        itemuse.run_now(&self.ecs);
        let mut drop_items = ItemDropSystem{};
        drop_items.run_now(&self.ecs);

        self.ecs.maintain();
    }
    
}

impl State {
    fn snapshot_current_level(&mut self) -> SavedLevel {
        let entities = self.ecs.entities();

        let player = self.ecs.read_storage::<Player>();
        let in_bp  = self.ecs.read_storage::<InBackpack>();
        let pos    = self.ecs.read_storage::<Position>();
        let rend   = self.ecs.read_storage::<Renderable>();
        let name   = self.ecs.read_storage::<Name>();
        let mons   = self.ecs.read_storage::<Monster>();
        let blocks = self.ecs.read_storage::<BlocksTile>();
        let item   = self.ecs.read_storage::<Item>();
        let vs     = self.ecs.read_storage::<Viewshed>();
        let combat = self.ecs.read_storage::<CombatStats>();

        let (map, depth) = {
            let m = self.ecs.fetch::<crate::map::Map>(); // Fetch<'_, Map>
            let map: crate::map::Map = (*m).clone();     // <-- clone the inner Map, not the Fetch
            let depth = m.depth;
            (map, depth)
        }; // guard dropped here

        let mut out = Vec::new();

        for e in entities.join() {
            // skip player and backpack contents
            if player.get(e).is_some() { continue; }
            if in_bp.get(e).is_some() { continue; }

            if let Some(p) = pos.get(e) {
                let renderable = rend.get(e).map(|r| SavedRenderable {
                    glyph: r.glyph,
                    fg: (r.fg.r, r.fg.g, r.fg.b),
                    bg: (r.bg.r, r.bg.g, r.bg.b),
                    render_order: r.render_order,
                });

                let name_s = name.get(e).map(|n| n.name.clone());

                let viewshed_range = vs.get(e).map(|v| v.range);

                let combat_s = combat.get(e).map(|c| SavedCombat {
                    max_hp: c.max_hp, hp: c.hp, defense: c.defense, power: c.power
                });

                out.push(SavedEntity {
                    pos: SavedPosition { x: p.x, y: p.y },
                    renderable,
                    name: name_s,
                    is_monster: mons.get(e).is_some(),
                    blocks_tile: blocks.get(e).is_some(),
                    is_item: item.get(e).is_some(),
                    viewshed_range,
                    combat: combat_s,
                });
            }
        }

        SavedLevel { depth, map, entities: out }
    }
}

impl State {
    fn restore_level_entities(&mut self, saved: &SavedLevel) {
        // remove non-player, non-backpack entities
        let to_delete = self.entities_to_remove_on_level_change();
        for e in to_delete { let _ = self.ecs.delete_entity(e); }

        // swap map
        { *self.ecs.write_resource::<Map>() = saved.map.clone(); }

        // recreate entities
        let entities = self.ecs.entities();
        let mut pos    = self.ecs.write_storage::<Position>();
        let mut rend   = self.ecs.write_storage::<Renderable>();
        let mut name   = self.ecs.write_storage::<Name>();
        let mut mons   = self.ecs.write_storage::<Monster>();
        let mut blocks = self.ecs.write_storage::<BlocksTile>();
        let mut item   = self.ecs.write_storage::<Item>();
        let mut vs     = self.ecs.write_storage::<Viewshed>();
        let mut combat = self.ecs.write_storage::<CombatStats>();

        for s in &saved.entities {
            let e = entities.create();
            pos.insert(e, Position { x: s.pos.x, y: s.pos.y }).ok();

            if let Some(r) = &s.renderable {
                use bracket_lib::prelude::RGB;
                rend.insert(e, Renderable {
                    glyph: r.glyph,
                    fg: RGB::from_f32(r.fg.0, r.fg.1, r.fg.2),
                    bg: RGB::from_f32(r.bg.0, r.bg.1, r.bg.2),
                    render_order: r.render_order,
                }).ok();
            }
            if let Some(n) = &s.name      { name.insert(e, Name { name: n.clone() }).ok(); }
            if s.is_monster                { mons.insert(e, Monster {}).ok(); }
            if s.blocks_tile               { blocks.insert(e, BlocksTile {}).ok(); }
            if s.is_item                   { item.insert(e, Item {}).ok(); }

            if let Some(rng) = s.viewshed_range {
                vs.insert(e, Viewshed { visible_tiles: Vec::new(), range: rng, dirty: true }).ok();
            }
            if let Some(c) = &s.combat {
                combat.insert(e, CombatStats {
                    max_hp: c.max_hp, hp: c.hp, defense: c.defense, power: c.power
                }).ok();
            }
        }
    }
}


impl State {
    fn place_player_on_stairs(&mut self, going_down: bool) {
        // after you’ve swapped/created the target Map in resources:
        let map = self.ecs.read_resource::<Map>().clone();
        let target_idx = if going_down {
            // arriving from above -> stand on the UP stairs
            map.up_stairs_idx()
        } else {
            // arriving from below -> stand on the DOWN stairs
            map.down_stairs_idx()
        }.expect("Stairs tile must exist");

        let (x, y) = map.idx_xy(target_idx);

        // write both the Position component and the Point resource
        let player_entity = *self.ecs.fetch::<Entity>();
        {
            let mut pos_store = self.ecs.write_storage::<Position>();
            if let Some(pp) = pos_store.get_mut(player_entity) { pp.x = x; pp.y = y; }
            let mut p_res = self.ecs.write_resource::<Point>();
            *p_res = Point::new(x, y);
            let mut vs = self.ecs.write_storage::<Viewshed>();
            if let Some(v) = vs.get_mut(player_entity) { v.dirty = true; }
        }
    }

    fn save_current_level(&mut self) {
        let snap = self.snapshot_current_level();
        self.saved_levels.insert(snap.depth, snap);
    }   

    fn entities_to_remove_on_level_change(&mut self) -> Vec<Entity> {
        let entities = self.ecs.entities();
        let player = self.ecs.read_storage::<Player>();
        let backpack = self.ecs.read_storage::<InBackpack>();
        let player_entity = self.ecs.fetch::<Entity>();

        let mut to_delete : Vec<Entity> = Vec::new();
        for entity in entities.join() {
            let mut should_delete = true;

            // don't delete the player
            let p = player.get(entity);
            if let Some(_p) = p {
                should_delete = false;
            }

            // don't delete backpack items
            let bp = backpack.get(entity);
            if let Some(_bp) = bp {
                should_delete = false;
            }

            if should_delete {
                to_delete.push(entity);
            }
        }

        to_delete
    }

    fn goto_next_level(&mut self) {
        // save current level - maybe some kind of bitpacked structure?
        self.save_current_level();

        let next_depth = { self.ecs.read_resource::<Map>().depth + 1 };

        let saved_opt = self.saved_levels.get(&next_depth).cloned();     

        if let Some(saved) = saved_opt {
            self.restore_level_entities(&saved);
        } else {
            let to_delete = self.entities_to_remove_on_level_change();

            for target in to_delete {
                self.ecs.delete_entity(target).expect("Unable to delete entity");
            }

            // Build a new map and place the player
            let worldmap;
            {
                let mut worldmap_resource = self.ecs.write_resource::<Map>();
                let current_depth = worldmap_resource.depth;
                *worldmap_resource = Map::new_map_rooms_and_corridors(current_depth + 1);
                worldmap = worldmap_resource.clone();
            }

            // Spawn bad guys
            for room in worldmap.rooms.iter().skip(1) {
                spawner::spawn_room(&mut self.ecs, room);
            }
        }

        self.place_player_on_stairs(true);

        let player_entity = self.ecs.fetch::<Entity>();

        // Mark the player's visibility as dirty
        let mut viewshed_components = self.ecs.write_storage::<Viewshed>();
        let vs = viewshed_components.get_mut(*player_entity);
        if let Some(vs) = vs {
            vs.dirty = true;
        }        

        // Notify the player and give them some health
        let mut gamelog = self.ecs.fetch_mut::<gamelog::GameLog>();
        gamelog.entries.push("You descend to the next level, and take a moment to heal.".to_string());
        let mut player_health_store = self.ecs.write_storage::<CombatStats>();
        let player_health = player_health_store.get_mut(*player_entity);
        if let Some(player_health) = player_health {
            player_health.hp = i32::max(player_health.hp, player_health.max_hp / 2);
        }        

    }

    fn goto_prev_level(&mut self) -> bool {
        let mut can_leave = false;

        self.save_current_level();

        let prev_depth = { self.ecs.read_resource::<Map>().depth - 1 };

        // Take ownership so the &self borrow from `get` ends here
        let saved_opt = self.saved_levels.get(&prev_depth).cloned();        

        if let Some(saved) = saved_opt {
            can_leave = true;
            self.restore_level_entities(&saved);
            self.place_player_on_stairs(false); // going_down = false
            {
                let mut log = self.ecs.fetch_mut::<gamelog::GameLog>();
                log.entries.push("You ascend the stairs.".to_string());
            }
        } else {
            let mut log = self.ecs.fetch_mut::<gamelog::GameLog>();
            log.entries.push("There’s nowhere to go up from here.".to_string());
        }

        can_leave
    }

}


impl GameState for State {
    fn tick(&mut self, ctx : &mut BTerm) {
        let mut newrunstate;
        {
            let runstate = self.ecs.fetch::<RunState>();
            newrunstate = *runstate;
        }

        ctx.cls();

        match newrunstate {
            RunState::MainMenu{..} => {}
            _ => {
                draw_map(&self.ecs, ctx);

                {
                    let positions = self.ecs.read_storage::<Position>();
                    let renderables = self.ecs.read_storage::<Renderable>();
                    let map = self.ecs.fetch::<Map>();

                    let mut data = (&positions, &renderables).join().collect::<Vec<_>>();
                    data.sort_by(|&a, &b| b.1.render_order.cmp(&a.1.render_order) );
                    for (pos, render) in data.iter() {
                        let idx = map.xy_idx(pos.x, pos.y);
                        if map.visible_tiles[idx] { ctx.set(pos.x, pos.y, render.fg, render.bg, render.glyph) }
                    }

                    draw_ui(&self.ecs, ctx);
                }
            }
        }

        match newrunstate {
            RunState::PreRun => {
                self.run_systems();
                self.ecs.maintain();
                newrunstate = RunState::AwaitingInput;
            }
            RunState::AwaitingInput => {
                newrunstate = player_input(self, ctx);
            }
            RunState::PlayerTurn => {
                self.run_systems();
                self.ecs.maintain();

                let mut tc = self.ecs.write_resource::<TurnCounter>();
                tc.0 = tc.0.wrapping_add(1);
                
                newrunstate = RunState::MonsterTurn;
            }
            RunState::MonsterTurn => {
                self.run_systems();
                self.ecs.maintain();
                newrunstate = RunState::AwaitingInput;
            }
            RunState::AskToLeave => {
                let result = show_leave(self, ctx);
                match result {
                    YesNoMenuResult::Cancel => newrunstate = RunState::AwaitingInput,
                    YesNoMenuResult::Yes => { 
                         { ::std::process::exit(0); }
                    }
                    YesNoMenuResult::No => { 
                         { newrunstate = RunState::AwaitingInput; }
                    }

                    _ => {}
                }
                
            }
            RunState::ShowInventory => {
                let result = show_inventory(self, ctx);
                match result.0 {
                    ItemMenuResult::Cancel => newrunstate = RunState::AwaitingInput,
                    ItemMenuResult::NoResponse => {}
                    ItemMenuResult::Selected => {
                        let item_entity = result.1.unwrap();
                        let is_ranged = self.ecs.read_storage::<Ranged>();
                        let is_item_ranged = is_ranged.get(item_entity);
                        if let Some(is_item_ranged) = is_item_ranged {
                            newrunstate = RunState::ShowTargeting{ range: is_item_ranged.range, item: item_entity };
                        } else {
                            let mut intent = self.ecs.write_storage::<WantsToUseItem>();
                            intent.insert(*self.ecs.fetch::<Entity>(), WantsToUseItem{ item: item_entity, target: None }).expect("Unable to insert intent");
                            newrunstate = RunState::PlayerTurn;
                        }
                    }
                }
            }
            RunState::ShowDropItem => {
                let result = drop_item_menu(self, ctx);
                match result.0 {
                    ItemMenuResult::Cancel => newrunstate = RunState::AwaitingInput,
                    ItemMenuResult::NoResponse => {}
                    ItemMenuResult::Selected => {
                        let item_entity = result.1.unwrap();
                        let mut intent = self.ecs.write_storage::<WantsToDropItem>();
                        intent.insert(*self.ecs.fetch::<Entity>(), WantsToDropItem{ item: item_entity }).expect("Unable to insert intent");
                        newrunstate = RunState::PlayerTurn;
                    }
                }
            }
            RunState::ShowTargeting{range, item} => {
                let result = ranged_target(self, ctx, range);
                match result.0 {
                    ItemMenuResult::Cancel => newrunstate = RunState::AwaitingInput,
                    ItemMenuResult::NoResponse => {}
                    ItemMenuResult::Selected => {
                        let mut intent = self.ecs.write_storage::<WantsToUseItem>();
                        intent.insert(*self.ecs.fetch::<Entity>(), WantsToUseItem{ item, target: result.1 }).expect("Unable to insert intent");
                        newrunstate = RunState::PlayerTurn;
                    }
                }
            }
            RunState::MainMenu{ .. } => {
                let result = main_menu(self, ctx);
                match result {
                    MainMenuResult::NoSelection{ selected } => newrunstate = RunState::MainMenu{ menu_selection: selected },
                    MainMenuResult::Selected{ selected } => {
                        match selected {
                            MainMenuSelection::NewGame => newrunstate = RunState::PreRun,
                            MainMenuSelection::LoadGame => {
                                saveload_system::load_game(&mut self.ecs);
                                newrunstate = RunState::AwaitingInput;
                                saveload_system::delete_save();
                            }
                            MainMenuSelection::Quit => { ::std::process::exit(0); }
                        }
                    }
                }
            }
            RunState::SaveGame => {
                save_game(&mut self.ecs);
                newrunstate = RunState::MainMenu{ menu_selection : MainMenuSelection::Quit };
            }
            RunState::GoDownStairs => {
                self.goto_next_level();
                newrunstate = RunState::PreRun;
            }
            RunState::GoUpStairs => {

                if !self.goto_prev_level() {
                    newrunstate = RunState::AskToLeave;
                }
                else {
                    newrunstate = RunState::PreRun;
                }
            }
        }

        {
            let mut runwriter = self.ecs.write_resource::<RunState>();
            *runwriter = newrunstate;
        }
        delete_the_dead(&mut self.ecs);
    }
}
