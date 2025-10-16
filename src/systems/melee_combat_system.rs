use specs::prelude::*;
use bracket_lib::prelude::RandomNumberGenerator;

use crate::gamelog::GameLog;
use crate::components::{
    WantsToMelee, Name, CombatStats, SufferDamage,
    Player, Bleeding, CausesBleeding
};


pub struct MeleeCombatSystem;

impl<'a> System<'a> for MeleeCombatSystem {
    type SystemData = (
        Entities<'a>,                         // 0
        WriteExpect<'a, GameLog>,             // 1
        WriteStorage<'a, WantsToMelee>,       // 2
        ReadStorage<'a, Name>,                // 3
        ReadStorage<'a, CombatStats>,         // 4
        WriteStorage<'a, SufferDamage>,       // 5
        // Bleed test-only additions:
        WriteStorage<'a, Bleeding>,
        ReadStorage<'a, CausesBleeding>,
        ReadStorage<'a, Player>,
        WriteExpect<'a, RandomNumberGenerator>,
    );

    fn run(&mut self, data: Self::SystemData) {
        let (
            entities,
            mut log,
            mut wants_melee,
            names,
            stats,
            mut suffer_damage,
            // NEW: bleeding stores/flags
            mut bleeding_store,
            causes_bleeding,
            player,
            mut rng,
        ) = data;

        // Process all pending melee intents
        for (ent, intent) in (&entities, &wants_melee).join() {
            let attacker = ent;
            let target   = intent.target;

            // Read names (optional)
            let attacker_name = names.get(ent).map(|n| n.name.as_str()).unwrap_or("Something");
            let target_name   = names.get(target).map(|n| n.name.as_str()).unwrap_or("something");

            // Read stats; skip if missing
            let attacker_stats = match stats.get(ent) {
                Some(s) => s,
                None => continue,
            };
            let target_stats = match stats.get(target) {
                Some(s) => s,
                None => continue,
            };

            // Skip if either dead/unconscious
            if attacker_stats.hp <= 0 || target_stats.hp <= 0 {
                continue;
            }

            // Compute damage (your usual formula)
            let damage = i32::max(0, attacker_stats.power - target_stats.defense);
            if damage == 0 {
                log.entries.push(format!("{} is unable to hurt {}.", attacker_name, target_name));
            } else {
                log.entries.push(format!("{} hits {}, for {} hp.", attacker_name, target_name, damage));
                SufferDamage::new_damage(&mut suffer_damage, target, damage);

                // === TEST BLEEDING: only if attacker has CausesBleeding AND target is the Player ===
                if let (Some(cb_flag), Some(_player_tag)) = (causes_bleeding.get(attacker), player.get(target)) {
                    if rng.roll_dice(1, 100) <= cb_flag.chance_percent {
                        // Inclusive ranges; bracket-lib's range is [min, max)
                        let dpt = rng.range(cb_flag.dpt_min, cb_flag.dpt_max + 1);
                        let dur = rng.range(cb_flag.dur_min, cb_flag.dur_max + 1);

                        if let Some(existing) = bleeding_store.get_mut(target) {
                            // Refresh policy: keep the stronger/longer effect
                            existing.damage_per_turn = existing.damage_per_turn.max(dpt);
                            existing.turns_remaining = existing.turns_remaining.max(dur);
                        } else {
                            bleeding_store
                                .insert(target, Bleeding::new(dpt, dur))
                                .expect("Unable to insert Bleeding on player");
                        }

                        log.entries.push(format!(
                            "{} causes {} to start bleeding ({} dmg/turn for {} turns).",
                            attacker_name, target_name, dpt, dur
                        ));
                    }
                }                
                // === END TEST BLEEDING ===
            }

            // Optionally: you may want to log misses, etc., if your hit logic differentiates
            // (If you have to-hit rolls elsewhere, keep this aligned with that flow.)
        }

        // Clear processed intents
        wants_melee.clear();
    }
}
