use std::collections::HashMap;
use std::fs;

use bracket_lib::prelude::{embedded_resource, link_resource, main_loop, BError, Point};

use bracket_lib::random::RandomNumberGenerator;
use specs::prelude::*;
use specs::saveload::{SimpleMarker, SimpleMarkerAllocator};

mod components;
mod map;
mod player;
mod rect;
mod gamelog;
mod systems;
mod gui;
mod state;
mod spawner;
mod resources;

use systems::*;
use crate::components::serialization::{SerializationHelper, SerializeMe};
use crate::map::Map;
use crate::state::{State, RunState};
use crate::components::*;

use bracket_lib::prelude::BTermBuilder;
use bracket_lib::prelude::*;

embedded_resource!(TEST, "../resources/test.txt");
    
fn register_entities(ecs: &mut World) {
    ecs.register::<Position>();
    ecs.register::<Renderable>();
    ecs.register::<Player>();
    ecs.register::<Viewshed>();
    ecs.register::<Monster>();
    ecs.register::<Name>();
    ecs.register::<BlocksTile>();
    ecs.register::<CombatStats>();
    ecs.register::<WantsToMelee>();
    ecs.register::<SufferDamage>();
    ecs.register::<Item>();
    ecs.register::<ProvidesHealing>();
    ecs.register::<InflictsDamage>();
    ecs.register::<AreaOfEffect>();
    ecs.register::<Consumable>();
    ecs.register::<Ranged>();
    ecs.register::<InBackpack>();
    ecs.register::<WantsToPickupItem>();
    ecs.register::<WantsToUseItem>();
    ecs.register::<WantsToDropItem>();
    ecs.register::<Confusion>();
    ecs.register::<SimpleMarker<SerializeMe>>();
    ecs.register::<SerializationHelper>();

    ecs.register::<Equippable>();
    ecs.register::<Equipped>();
    ecs.register::<MeleePowerBonus>();
    ecs.register::<DefenseBonus>();
    ecs.register::<WantsToRemoveItem>();    
}


fn create_map_and_spawn_rooms(ecs: &mut World) -> Map {
    let map : Map = Map::new_map_rooms_and_corridors(1);

    ecs.insert(RandomNumberGenerator::new());
    for room in map.rooms.iter().skip(1) {
        spawner::spawn_room(ecs, room);
    }

    map

}

pub fn main() -> BError {

    console_error_panic_hook::set_once();
    
    let file_path = "resources/test.txt";
    link_resource!(TEST, file_path);

    let resource = EMBED.lock().get_resource(file_path.to_string());
    
    match resource {
        None => println!("No resource!"),
        Some(res) => {
            match str::from_utf8(&res) {
                Ok(s) => console::log(format!("Converted &str: {}", s)),
                Err(e) => console::log(format!("Error converting to &str: {}", e)),
            }                
        }
    }
        
    let context = BTermBuilder::simple80x50()
        .with_dimensions(160, 100)
        .with_title("Roguelike Tutorial")
        .build().unwrap();

    
    // TODO: user prefs
    //context.with_post_scanlines(true);

    let mut gs = State {
        ecs: World::new(),
        saved_levels :  HashMap::new(), // <-- initialized empty
    };

    register_entities(&mut gs.ecs);

    gs.ecs.insert(SimpleMarkerAllocator::<SerializeMe>::new());

    let map = create_map_and_spawn_rooms(&mut gs.ecs);

    // let map : Map = Map::new_map_rooms_and_corridors(1);
    let (player_x, player_y) = map.rooms[0].center();
    let player_entity = spawner::player(&mut gs.ecs, player_x, player_y);

    // set some values
    gs.ecs.insert(map);
    gs.ecs.insert(Point::new(player_x, player_y));
    gs.ecs.insert(player_entity);
    gs.ecs.insert(RunState::MainMenu{ menu_selection: gui::MainMenuSelection::NewGame });
    gs.ecs.insert(gamelog::GameLog{ entries : vec!["Welcome to Rusty Roguelike".to_string()] });

    main_loop(context, gs)
}
