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
use crate::components::{Bleeding, CausesBleeding};
use crate::map::Map;
use crate::state::{State, RunState};
use crate::{
    components::{
        Position, 
        Renderable, 
        Player, 
        Viewshed, 
        Monster, 
        Name, 
        BlocksTile, 
        CombatStats, 
        WantsToMelee, 
        SufferDamage, 
        Item, 
        ProvidesHealing, 
        InflictsDamage,
        AreaOfEffect,
        Confusion,
        Ranged,
        InBackpack,
        WantsToPickupItem,
        WantsToDropItem,
        Consumable,
        SerializationHelper,
        SerializeMe,
        WantsToUseItem
    }
};

use bracket_lib::prelude::*;
embedded_resource!(TEST, "../resources/test.txt");
    
fn main() -> BError {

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
        

    use bracket_lib::prelude::BTermBuilder;
    
    let mut context = BTermBuilder::simple80x50()
        .with_dimensions(160, 100)
        .with_title("Roguelike Tutorial")
        .build()?;

    
    //context.set_scale(1.1, 50, 30);
    context.with_post_scanlines(true);

    let mut gs = State {
        ecs: World::new(),
        saved_levels :  HashMap::new(), // <-- initialized empty
    };
    gs.ecs.register::<Position>();
    gs.ecs.register::<Renderable>();
    gs.ecs.register::<Player>();
    gs.ecs.register::<Viewshed>();
    gs.ecs.register::<Monster>();
    gs.ecs.register::<Name>();
    gs.ecs.register::<BlocksTile>();
    gs.ecs.register::<CombatStats>();
    gs.ecs.register::<WantsToMelee>();
    gs.ecs.register::<SufferDamage>();
    gs.ecs.register::<Item>();
    gs.ecs.register::<ProvidesHealing>();
    gs.ecs.register::<InflictsDamage>();
    gs.ecs.register::<AreaOfEffect>();
    gs.ecs.register::<Consumable>();
    gs.ecs.register::<Ranged>();
    gs.ecs.register::<InBackpack>();
    gs.ecs.register::<WantsToPickupItem>();
    gs.ecs.register::<WantsToUseItem>();
    gs.ecs.register::<WantsToDropItem>();
    gs.ecs.register::<Confusion>();
    gs.ecs.register::<SimpleMarker<SerializeMe>>();
    gs.ecs.register::<SerializationHelper>();
    gs.ecs.register::<Bleeding>();
    gs.ecs.register::<CausesBleeding>();


    gs.ecs.insert(SimpleMarkerAllocator::<SerializeMe>::new());

    let map : Map = Map::new_map_rooms_and_corridors(1);
    let (player_x, player_y) = map.rooms[0].center();

    let player_entity = spawner::player(&mut gs.ecs, player_x, player_y);

    gs.ecs.insert(RandomNumberGenerator::new());
    for room in map.rooms.iter().skip(1) {
        spawner::spawn_room(&mut gs.ecs, room);
    }

    gs.ecs.insert(crate::resources::TurnCounter::default());
    gs.ecs.insert(crate::resources::BleedTurnStamp::default());    
    gs.ecs.insert(map);
    gs.ecs.insert(Point::new(player_x, player_y));
    gs.ecs.insert(player_entity);
    gs.ecs.insert(RunState::MainMenu{ menu_selection: gui::MainMenuSelection::NewGame });
    gs.ecs.insert(gamelog::GameLog{ entries : vec!["Welcome to Rusty Roguelike".to_string()] });

    main_loop(context, gs)
}
