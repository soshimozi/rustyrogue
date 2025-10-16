use specs::prelude::*;
use crate::{
    components::{Bleeding, Name, SufferDamage},
    gamelog::GameLog,
    resources::{TurnCounter, BleedTurnStamp}
};

pub struct BleedingSystem;

impl<'a> System<'a> for BleedingSystem {
    type SystemData = (
        Entities<'a>,
        WriteStorage<'a, Bleeding>,
        WriteStorage<'a, SufferDamage>,
        ReadStorage<'a, Name>,
        WriteExpect<'a, GameLog>,
        ReadExpect<'a, TurnCounter>,
        WriteExpect<'a, BleedTurnStamp>,        
    );

    fn run(&mut self, (entities, mut bleed, mut suffer, names, mut log, turn, mut stamp): Self::SystemData) {
        // If we've already applied bleeding this global turn, bail out.
        if stamp.0 == turn.0 {
            return;
        }

        let mut to_remove: Vec<(Entity, String)> = Vec::new();

        for (ent, b) in (&entities, &mut bleed).join() {
            // Apply this turn’s bleed as immediate damage
            SufferDamage::new_damage(&mut suffer, ent, b.damage_per_turn);

            // Log ongoing damage
            if let Some(n) = names.get(ent) {
                log.entries.push(format!("{} bleeds for {} damage.", n.name, b.damage_per_turn));
            } else {
                log.entries.push(format!("Something bleeds for {} damage.", b.damage_per_turn));
            }

            // Countdown and collect for removal when expired
            b.turns_remaining -= 1;
            if b.turns_remaining <= 0 {
                let name = names.get(ent)
                    .map(|n| n.name.clone())
                    .unwrap_or_else(|| "Something".to_string());
                to_remove.push((ent, name));
            }
        }

        // Remove expired bleeding and log
        for (e, name) in to_remove {
            bleed.remove(e);
            log.entries.push(format!("{} stops bleeding.", name));
        }

        // Mark that bleeding has been processed for this global turn
        stamp.0 = turn.0;
    }
    
}
