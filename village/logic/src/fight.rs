//! A raid in the world: start it, drop troops where the player taps, step it
//! on the village's 30 Hz tick, and settle the result into the village.
//! The battle itself is never saved: troops leave the army as they are
//! dropped, and loot only arrives when the battle ends.

use crate::battle::*;
use crate::economy::*;
use crate::heroes::{Hero, HEROES};
use exact_game::*;

#[derive(Default, Resource)]
pub struct Fight {
    /// The raid in progress, kept while its result shows.
    pub battle: Option<Battle>,
    /// The troop kind the next tap drops, by `TROOPS` index; from
    /// `TROOPS.len()` on, the spell the next tap casts (by `SPELLS` index
    /// after the troops); after the spells, the hero (by `HEROES` index).
    pub troop: u32,
    /// Thunderbolt bolts drawn this raid (page tests read it).
    pub bolts_drawn: u32,
    pub result: Option<RaidResult>,
    /// Drawn troops, one per battle unit.
    pub units: Vec<Entity>,
    /// What each drawn Footman is playing (`Act`), and where it stood last draw.
    pub acts: Vec<(Act, i64, i64)>,
    /// HP bars over damaged troops and buildings (drawing only).
    pub bars: Vec<Bar>,
    /// Arrows and cannonballs in flight (drawing only).
    pub flying: Vec<Flying>,
    /// Shots drawn this raid, and the battle tick whose shots were last drawn.
    pub shots_drawn: u32,
    pub shots_tick: u32,
    /// Blasts on screen (a Trebuchet stone landing, a trap firing): the
    /// flash, the battle tick it began and how wide it grows.
    pub booms: Vec<(Entity, u32, f32)>,
    /// Blasts drawn this raid (page tests read it).
    pub booms_drawn: u32,
    /// Defences that turn to face their target (quick-fix C).
    pub turrets: Vec<Turret>,
    /// Short-lived effects: muzzle flashes, smoke, hit dust, drop rings and
    /// target crosshairs (drawing only).
    pub puffs: Vec<Puff>,
    /// Each troop's target last tick (index + 1; 0 none), so a new target
    /// shows its crosshair once.
    pub aims: Vec<u32>,
    /// Per drawn troop: it carries a balloon, a basket and a shadow (a
    /// flyer's children), so a slot changing kind is drawn afresh.
    pub flyers: Vec<bool>,
    /// A raid on another player's village (pvp.rs): the server decides its
    /// loot, so its end credits nothing here.
    pub pvp: bool,
    /// Its drops, as the server's log (`finish_raid`'s `drops`).
    pub log: Vec<String>,
    /// The tour's live defence (ONBOARDING-SPEC C1): Nell's Cutpurses attack
    /// the player's own village. Nothing is looted, nothing is recorded, and
    /// the player can't surrender, go home or drop troops; its end only says
    /// `tut defended` (or `tut defence_lost`).
    pub defend: bool,
    /// The defence's scripted drops: (battle tick, x, z), in order; each lands
    /// once its tick comes.
    pub script: Vec<(u32, i32, i32)>,
    /// Ticks the defence has run on since its battle ended (the last thief
    /// fading out, polish 5).
    pub held: u32,
    /// Per drawn troop in the defence: the ticks since it fell (0: standing),
    /// and its opacity (1 solid; a fallen thief fades out, polish 5). Drawing
    /// only; `Village::present` writes the opacity.
    pub fell: Vec<u32>,
    pub fade: Vec<f32>,
}

/// A defence that turns to its target: the parts that turn (the Ballista's
/// crossbow model; the Watchtower's archer), each with its offset and turn
/// from the pivot when aiming along the model's rest direction `base`.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Turret {
    /// The camp building (battle target index).
    pub index: u32,
    pub pivot: Vec3,
    pub base: f32,
    pub yaw: f32,
    pub parts: Vec<Entity>,
    pub offsets: Vec<Vec3>,
    pub turns: Vec<Quat>,
    /// The battle tick it last fired (recoil), 0 never.
    pub fired: u32,
    /// Its muzzle: how far out along the aim, and how high.
    pub reach: f32,
    pub height: f32,
}

/// A short effect: it grows from `from` to `to` scale over `life` ticks,
/// rising `rise`, then is gone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Puff {
    pub entity: Entity,
    pub born: u32,
    pub life: u32,
    pub at: Vec3,
    pub from: f32,
    pub to: f32,
    pub rise: f32,
    /// Its opacity at birth; it fades to nothing over its life (1: stays solid).
    pub alpha: f32,
}

const PI: f32 = std::f32::consts::PI;

/// The turn from `a` to `b` the short way round, in (-pi, pi].
fn turn_between(a: f32, b: f32) -> f32 {
    let mut d = b - a;
    while d > PI {
        d -= 2.0 * PI;
    }
    while d <= -PI {
        d += 2.0 * PI;
    }
    d
}

/// Registers a defence that turns: `parts` with their offsets and turns from
/// `pivot`, the model aiming along yaw `base` at rest; it rests at `rest`.
pub fn add_turret(w: &mut World, index: u32, pivot: Vec3, base: f32, rest: f32, parts: Vec<(Entity, Vec3, Quat)>, reach: f32, height: f32) {
    let t = Turret {
        index,
        pivot,
        base,
        yaw: rest,
        parts: parts.iter().map(|p| p.0).collect(),
        offsets: parts.iter().map(|p| p.1).collect(),
        turns: parts.iter().map(|p| p.2).collect(),
        fired: 0,
        reach,
        height,
    };
    pose_turret(w, &t, 0);
    let mut f = w.resource_mut::<Fight>();
    f.turrets.retain(|o| o.index != index);
    f.turrets.push(t);
}

/// How far a defence is kicked back `age` ticks after a shot: at once, then
/// eased home over a fifth of a second.
fn recoil(age: u32) -> f32 {
    match age {
        0..=1 => 0.2,
        2..=7 => 0.2 * (1.0 - (age - 1) as f32 / 7.0),
        _ => 0.0,
    }
}

fn pose_turret(w: &mut World, t: &Turret, tick: u32) {
    let turn = Quat::from_rotation_y(t.yaw - t.base);
    let aim = Quat::from_rotation_y(t.yaw) * Vec3::Z;
    let back = if t.fired > 0 { recoil(tick.saturating_sub(t.fired)) } else { 0.0 };
    for i in 0..t.parts.len() {
        if let Some(mut tr) = w.get_mut::<Transform>(t.parts[i]) {
            tr.position = t.pivot + turn * t.offsets[i] - aim * back;
            tr.rotation = turn * t.turns[i];
        }
    }
}

fn spawn_puff(w: &mut World, puffs: &mut Vec<Puff>, tick: u32, at: Vec3, mesh: Mesh, look: Material, rot: Quat, (from, to, life, rise): (f32, f32, u32, f32)) {
    let mut t = Transform::at(at.x, at.y, at.z).with_scale(from);
    t.rotation = rot;
    let alpha = look.color[3];
    let entity = w.spawn((t, mesh, look));
    puffs.push(Puff { entity, born: tick, life, at, from, to, rise, alpha });
}

/// A soft little cloud: a few small see-through puffs that drift apart,
/// swell a little and fade (smoke after a shot, dust where it hits).
fn soft_cloud(w: &mut World, puffs: &mut Vec<Puff>, tick: u32, at: Vec3, css: &str, size: f32, life: u32, rise: f32) {
    let spots = [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.12, 0.05, -0.06), Vec3::new(-0.1, 0.08, 0.07)];
    for (i, d) in spots.into_iter().enumerate() {
        let look = Material { roughness: 1.0, ..Material::hex(css) }.alpha(0.55 - 0.1 * i as f32);
        spawn_puff(w, puffs, tick, at + d * size * 4.0, Mesh::sphere(size), look, Quat::IDENTITY, (0.6, 1.5, life - i as u32, rise));
    }
}

/// One HP bar: a dark back and a coloured fill, over troop `index` (`unit`)
/// or building `index`.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Bar {
    pub unit: bool,
    pub index: u32,
    pub back: Entity,
    pub fill: Entity,
}

/// One shot in the air: it leaves `from` at battle tick `born` and lands on
/// `to` `ticks` later, on a low arc.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Flying {
    pub entity: Entity,
    pub from: Vec3,
    pub to: Vec3,
    pub born: u32,
    pub ticks: u32,
    pub ball: bool,
    /// A Trebuchet stone: a high arc.
    pub lob: bool,
}

/// A Footman's clip: walking to its target, swinging at it, or fallen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
pub enum Act {
    #[default]
    Idle,
    Walk,
    Attack,
    Dead,
}

/// The Footman (Troop::Fighter): a mace and shield, art/t1a.glb (owner-approved
/// 2026-12-09, ART chat: TRELLIS.2 from a Gemini drawing, Mixamo clips Idle, Run,
/// Attack, Hit, Death; its texture art/textures/t1a.png). 1 m tall at scale 1.
pub const FOOTMAN_MODEL: &str = "t1a.model";
/// The Dragon Knight (every hero, at home and in a raid): the KayKit Knight
/// (CC0, art/LICENSE-kaykit-adventurers.txt) in its own colours (`hero_skin`).
pub const HERO_MODEL: &str = "knight.model";
/// The other troops' models (KayKit Adventurers Knight, CC0, imported by
/// tools/import_kaykit.py with five clips each; art/LICENSE-kaykit-adventurers.txt):
/// the bare-headed Bowman with a bow, the helmeted, caped Lancer with a lance.
/// About 1 m tall at scale 1, chunky and big-headed; scaled by role, drawing
/// only (the battle's numbers never see it).
pub const BOWMAN_MODEL: &str = "bowman.model";
pub const LANCER_MODEL: &str = "lancer.model";
/// The Cutpurse: a stand-in (the Knight bare-headed and small, a loot sack
/// in the left hand and a short knife in the right) until its Gemini sheet.
pub const CUTPURSE_MODEL: &str = "cutpurse.model";
/// The Sapper: a stand-in (the Knight bare-headed and small, a powder keg
/// held up in the right hand) until its Gemini sheet.
pub const SAPPER_MODEL: &str = "sapper.model";
/// The Balloonist: a stand-in (the Cutpurse, with its sack of bombs, in a
/// wicker basket under a red balloon drawn from shapes, `balloon_parts`)
/// until its Gemini sheet.
pub const BALLOONIST_MODEL: &str = CUTPURSE_MODEL;
/// The Wizard: a stand-in (the Knight bare-headed in its cape, a pointed
/// hat and a staff with a gold orb, tools/import_kaykit.py --props) until
/// its Gemini sheet.
pub const WIZARD_MODEL: &str = "wizard.model";
/// Raid troops are drawn this much bigger than their authored size, so a
/// footman is a figure on an 844×390 phone instead of a 15 px speck.
/// Drawing only: battle numbers never see it. The Footman's Run rate divides
/// by the scale he is actually drawn at, so his feet still match his step.
pub const PHONE_READ: f32 = 1.7;
/// A hero is drawn as its troop model this much bigger: a head taller than
/// the troops round him, still well under a 3x3 building (owner review
/// 2026-12-03: 1.6 read as a blob the size of the Roost).
pub const HERO_SCALE: f32 = 1.3;
/// The hero's colours: the Knight's own atlas recoloured (dark steel plate,
/// a crimson cape and tabard, gold trim; art/textures/knight_dk_texture.png,
/// made from knight_texture.png swatch by swatch). The model has one
/// material, so the look is a texture swap on it, not a tint per part.
pub const HERO_TEXTURE: &str = "knight_dk_texture.tex";

/// The hero's look on one model instance (`Game::present`).
pub fn hero_skin() -> MaterialOverrides {
    MaterialOverrides(vec![MaterialOverride {
        material: 0,
        textures: TextureSlots { base_color: Some(HERO_TEXTURE.into()), ..Default::default() },
        ..Default::default()
    }])
}

/// The drawn battle units that are heroes, for `Game::present`.
pub fn hero_entities(f: &Fight) -> Vec<Entity> {
    let Some(b) = &f.battle else { return Vec::new() };
    f.units.iter().zip(&b.units).filter(|(_, u)| u.hero > 0).map(|(e, _)| *e).collect()
}
/// Where a Mage Tower's orb glows (its bolts leave from there).
pub const MAGE_ORB_Y: f32 = 3.55;
/// How high a flying troop is drawn (world units; drawing only: the
/// battle's numbers never see it), and where arrows at it aim.
pub const FLY_HEIGHT: f32 = 2.6;
/// Where the Balloonist's balloon sits above its basket, and its size.
const BALLOON_UP: f32 = 1.75;
const BALLOON_R: f32 = 0.78;

/// A troop's model, drawn scale and clip names (idle, walk, attack, die).
pub fn troop_look(t: Troop) -> (&'static str, f32, [&'static str; 4]) {
    let (model, scale, clips) = match t {
        // The Footman at 1.6 before `PHONE_READ` (art 1 follow-up, ART chat pick:
        // about 70% of the old Knight's height); it runs (its Run loop is 0.5 s,
        // timed to the walk speed factor below) and swings once a second,
        // its hit every 30 ticks.
        Troop::Fighter => (FOOTMAN_MODEL, 1.6, ["Idle", "Run", "Attack", "Death"]),
        Troop::Archer => (BOWMAN_MODEL, 0.85, ["Idle", "Walking_A", "2H_Ranged_Shoot", "Death_A"]),
        Troop::Brute => (LANCER_MODEL, 1.15, ["2H_Melee_Idle", "Walking_A", "2H_Melee_Attack_Stab", "Death_A"]),
        Troop::Looter => (CUTPURSE_MODEL, 0.7, ["Idle", "Running_A", "1H_Melee_Attack_Stab", "Death_A"]),
        Troop::Sapper => (SAPPER_MODEL, 0.65, ["Idle", "Running_A", "1H_Melee_Attack_Stab", "Death_A"]),
        // It stands in its basket while it drifts; drops a bomb with a swing.
        Troop::Balloon => (BALLOONIST_MODEL, 0.6, ["Idle", "Idle", "1H_Melee_Attack_Stab", "Death_A"]),
        // It casts with a thrust of its staff.
        Troop::Wizard => (WIZARD_MODEL, 0.8, ["Idle", "Walking_A", "1H_Melee_Attack_Stab", "Death_A"]),
    };
    (model, scale * PHONE_READ, clips)
}

/// A flyer's balloon, basket, ropes, burner and ground shadow, as children
/// of its model (`scale` its drawn scale, `height` how high it flies), so
/// they move and turn with it.
pub(crate) fn balloon_parts(w: &mut World, parent: Entity, scale: f32, height: f32) {
    let k = 1.0 / scale;
    let at = |x: f32, y: f32, z: f32| Transform::at(x * k, y * k, z * k).with_scale(k);
    let parts: Vec<(Transform, Mesh, Material)> = vec![
        // The wicker basket round its legs.
        (at(0.0, 0.22, 0.0), Mesh::cuboid(Vec3::new(0.75, 0.45, 0.75)), Material::hex("#a0702a").rough(0.95)),
        (at(0.0, 0.46, 0.0), Mesh::torus(0.42, 0.05), Material::hex("#6d4c1d").rough(0.9)),
        // The balloon: red with a gold band, and its burner glowing under it.
        (at(0.0, BALLOON_UP, 0.0), Mesh::sphere(BALLOON_R), Material::hex("#c62828").rough(0.6)),
        (at(0.0, BALLOON_UP, 0.0), Mesh::torus(BALLOON_R, 0.07), Material::hex("#f2c94c").rough(0.5)),
        (at(0.0, BALLOON_UP - BALLOON_R + 0.05, 0.0), Mesh::cone(0.3, 0.3), Material::hex("#8e1b1b").rough(0.7)),
        (at(0.0, 0.95, 0.0), Mesh::sphere(0.1), Material::hex("#ffb74d").emissive(1.8, 0.9, 0.2)),
        // A soft shadow on the ground under it.
        (at(0.0, 0.03 - height, 0.0), Mesh::cylinder(0.65, 0.02), Material { roughness: 1.0, ..Material::hex("#000000") }.alpha(0.3)),
    ];
    for (t, mesh, look) in parts {
        w.spawn((t, mesh, look, Parent(parent)));
    }
    // Four ropes, basket corners to the balloon.
    for (x, z) in [(0.33f32, 0.33f32), (-0.33, 0.33), (0.33, -0.33), (-0.33, -0.33)] {
        w.spawn((at(x, 0.95, z), Mesh::cuboid(Vec3::new(0.03, 0.95, 0.03)), Material::hex("#5d4037"), Parent(parent)));
    }
}

/// A hero's model, drawn scale (before `HERO_SCALE`) and clip names (idle,
/// walk, attack, die): the Knight, whatever troop the battle counts him as.
pub fn hero_look() -> (&'static str, f32, [&'static str; 4]) {
    (HERO_MODEL, 0.9 * PHONE_READ, ["Idle", "Walking_A", "1H_Melee_Attack_Stab", "Death_A"])
}

/// A drawn unit's look: a hero's own, else its troop's.
fn unit_look(troop: Troop, hero: bool) -> (&'static str, f32, [&'static str; 4]) {
    if hero {
        hero_look()
    } else {
        troop_look(troop)
    }
}

/// How fast a troop's walk clip plays (1 = as authored): 1.2 for every
/// troop, except the Footman's Run, which was timed for a 0.9 scale at 1.2;
/// drawn bigger his stride covers more ground, so it plays at
/// 1.2 × 0.9 / scale (0.675 at 1.6, the ART chat's rule) or his feet slide.
/// Drawing only: how fast a troop moves is battle.rs's and never changes here.
pub fn walk_rate(model: &str, scale: f32) -> f32 {
    if model == FOOTMAN_MODEL {
        1.2 * FOOTMAN_RUN_SCALE / scale
    } else {
        1.2
    }
}

/// The scale the Footman's Run clip was timed for (at walk rate 1.2).
pub const FOOTMAN_RUN_SCALE: f32 = 0.9;

fn clip(look: (&'static str, f32, [&'static str; 4]), act: Act) -> Animation {
    let (model, scale, [idle, walk, attack, die]) = look;
    match act {
        Act::Idle => Animation::play(idle),
        Act::Walk => Animation::play(walk).speed(walk_rate(model, scale)),
        Act::Attack => Animation::play(attack),
        Act::Dead => Animation::play(die).once(),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct RaidResult {
    pub camp: u32,
    pub stars: u8,
    pub percent: u32,
    /// Loot actually kept (after storage caps).
    pub gold: u32,
    pub elixir: u32,
    pub used: u32,
    /// Loot was won that storage had no room for.
    pub capped: bool,
    /// What didn't fit (won minus kept), so the result can say how much.
    pub lost_gold: u32,
    pub lost_elixir: u32,
}

/// In a raid or looking at its result.
pub fn active(w: &World) -> bool {
    w.resource::<Fight>().battle.is_some()
}

/// Why a raid on `camp` can't start now; Ok when it can.
pub fn can_attack(w: &World, camp: usize) -> Result<(), String> {
    if camp >= CAMPAIGN.len() {
        return Err("No such camp".into());
    }
    if active(w) {
        return Err("Already raiding".into());
    }
    // Win the level before (Clash); the Keep is only a recommendation.
    if !w.resource::<Town>().unlocked(camp) {
        return Err(format!("Win {} first", CAMPAIGN[camp - 1].name));
    }
    if w.resource::<Town>().army.iter().all(|&n| n == 0) {
        return Err("Train troops first: tap Army (the helmet)".into());
    }
    Ok(())
}

/// Battle commands: `attack <camp>`, `troop <index>`, `surrender`, `home`.
/// Returns whether the command was one.
pub fn command(w: &mut World, verb: &str, arg: &str) -> Result<bool, String> {
    match verb {
        "attack" => {
            let camp: usize = arg.parse().map_err(|_| "No such camp".to_string())?;
            can_attack(w, camp)?;
            let town = w.resource::<Town>();
            let reserve = town.army.clone();
            let taken = (
                town.taken_gold.get(camp).copied().unwrap_or(0),
                town.taken_grain.get(camp).copied().unwrap_or(0),
            );
            // Each troop fights at its level researched in the Scholar's Hall
            // (the level's defences keep their own levels).
            let levels = town.army_levels();
            // Brewed spells go too, cast at their researched levels.
            let spells = {
                let mut s = town.spells.clone();
                s.resize(SPELLS.len(), 0);
                s
            };
            let spell_levels = town.spell_levels_now();
            // Recruited heroes join single-player raids (PvP waits for the referee to know heroes).
            let heroes = town.battle_heroes();
            let first = reserve.iter().position(|&n| n > 0).unwrap_or(0) as u32;
            drop(town);
            let mut f = w.resource_mut::<Fight>();
            f.battle = Some(Battle::level(camp, taken, levels, reserve).with_spells(spells, spell_levels).with_heroes(heroes));
            f.pvp = false;
            f.log.clear();
            f.bolts_drawn = 0;
            f.troop = first;
            f.result = None;
            f.shots_drawn = 0;
            f.shots_tick = 0;
            f.booms_drawn = 0;
            f.aims.clear();
            Ok(true)
        }
        "troop" => {
            let i: usize = arg.parse().map_err(|_| "No such troop".to_string())?;
            if i < TROOPS.len() + SPELLS.len() + HEROES.len() {
                w.resource_mut::<Fight>().troop = i as u32;
            }
            Ok(true)
        }
        // `ability <hero key>`: the hero's ability (Dragonfire), once a battle.
        "ability" => {
            let h = Hero::from_key(arg).ok_or_else(|| "No such hero".to_string())?;
            let mut f = w.resource_mut::<Fight>();
            let Some(b) = f.battle.as_mut() else { return Ok(true) };
            let hit = b.use_ability(h)?;
            drop(f);
            let (name, _) = h.ability();
            crate::toast(w, &format!("🔥 {name}! {hit} {} scorched", if hit == 1 { "building" } else { "buildings" }));
            Ok(true)
        }
        // Dev only (page tests): `devkeg x,z` hides an armed Sky Keg on tile
        // (x, z) of the raid in progress (no camp has one: Clash's goblin
        // levels have no Air Bombs), so a test can watch one burst.
        "devkeg" if w.resource::<crate::DevMode>().0 => {
            let mut xz = arg.split(',').map(|n| n.parse::<i32>().ok());
            if let (Some(Some(x)), Some(Some(z))) = (xz.next(), xz.next()) {
                if let Some(b) = w.resource_mut::<Fight>().battle.as_mut() {
                    let hp = building_hp(Kind::AirBomb, 1);
                    b.targets.push(crate::battle::Target { kind: Kind::AirBomb, level: 1, x, z, hp, max_hp: hp, ..crate::battle::Target::default() });
                }
            }
            Ok(true)
        }
        // Dev only (page tests): `devdrop` drops the selected troop (or casts
        // the selected spell) on `dev_drop_tile`: the map's middle
        // where that is free, else the free tile nearest it, so it lands on
        // every camp's layout.
        "devdrop" if w.resource::<crate::DevMode>().0 => {
            let f = w.resource::<Fight>();
            let tile = f.battle.as_ref().and_then(|b| {
                // A hero walks like a Footman: the same free tile.
                let t = TROOPS.get(f.troop as usize).copied().or_else(|| (f.troop as usize >= TROOPS.len() + SPELLS.len()).then_some(Troop::Fighter));
                t.and_then(|t| if f.troop as usize >= TROOPS.len() + SPELLS.len() { dev_drop_any(b, t) } else { dev_drop_tile(b, t) })
            });
            drop(f);
            let (x, z) = tile.unwrap_or(DEV_DROP);
            deploy_at(w, x, z)?;
            Ok(true)
        }
        // The tour's defence (C1): no way out of it, and nothing to settle.
        "surrender" | "home" if w.resource::<Fight>().defend => Ok(true),
        "surrender" => {
            // F-09: nothing sent yet (no troop, hero or spell): the attack is called
            // off, not lost; no result, no trophies or win for the defender.
            let nothing_sent = w.resource::<Fight>().battle.as_ref().is_some_and(|b| !b.over && b.deployed == 0 && b.cast == 0);
            // PvP: one call-off a day once the battle has begun (024); a second is a defeat.
            let begun_pvp = w.resource::<Fight>().pvp && w.resource::<Fight>().battle.as_ref().is_some_and(|b| !b.scouting());
            if nothing_sent && !(begun_pvp && crate::pvp::void_spent(w)) {
                call_off(w);
                return Ok(true);
            }
            let mut f = w.resource_mut::<Fight>();
            let at = f.battle.as_ref().filter(|b| !b.over).map(|b| b.scout + b.tick);
            if let (true, Some(at)) = (f.pvp, at) {
                f.log.push(format!("{{\"at\":{at},\"surrender\":true}}"));
            }
            if let Some(b) = f.battle.as_mut() {
                b.surrender();
            }
            Ok(true)
        }
        "home" => {
            let mut f = w.resource_mut::<Fight>();
            if f.result.is_some() {
                f.battle = None;
                f.result = None;
                f.pvp = false;
                f.log.clear();
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// F-09: a raid surrendered before anything was sent goes home with no result.
/// A campaign level simply closes. Another player's village: while scouting it
/// is left as End leaves it (nothing sent; the raid lapses); once begun, the
/// server is told "no drops" and voids it, once per attacker a day (024).
pub fn call_off(w: &mut World) {
    // Find a Match charged the search cost, which isn't given back (a Revenge is free).
    let searched = w.resource::<Fight>().pvp && !w.resource::<crate::pvp::Pvp>().revenge;
    if w.resource::<Fight>().pvp {
        crate::pvp::call_off(w);
    } else {
        let mut f = w.resource_mut::<Fight>();
        f.battle = None;
        f.result = None;
        f.log.clear();
    }
    crate::toast(w, if searched { CALLED_OFF_SEARCHED } else { CALLED_OFF });
}

pub const CALLED_OFF: &str = "Attack called off: no troops were sent, so nothing is lost.";

/// A searched-for raid called off: only the search cost is spent.
pub const CALLED_OFF_SEARCHED: &str = "Attack called off: no troops were sent. Only the search cost is spent.";

/// Dev drop's first choice: the map's middle (once beside level 1's Ballista).
pub const DEV_DROP: (i32, i32) = (22, 21);

/// Dev only: where Dev drop puts troop `t` on `b`: `DEV_DROP` when `t` may
/// drop there, else the nearest tile it may drop on (ties: smaller z, then
/// smaller x). None when there is none (no `t` left, or the raid is over).
pub fn dev_drop_tile(b: &Battle, t: Troop) -> Option<(i32, i32)> {
    let (cx, cz) = DEV_DROP;
    (0..GRID)
        .flat_map(|z| (0..GRID).map(move |x| (x, z)))
        .filter(|&(x, z)| b.can_deploy(t, x, z).is_ok())
        .min_by_key(|&(x, z)| ((x - cx).pow(2) + (z - cz).pow(2), z, x))
}

/// Dev only: like `dev_drop_tile`, for a hero (ground rules only, no reserve needed).
fn dev_drop_any(b: &Battle, t: Troop) -> Option<(i32, i32)> {
    let mut probe = b.clone();
    probe.reserve = vec![1; TROOPS.len()];
    dev_drop_tile(&probe, t)
}

/// A tap on tile (x, z) during a raid drops the selected troop there.
pub fn deploy_at(w: &mut World, x: i32, z: i32) -> Result<(), String> {
    let mut f = w.resource_mut::<Fight>();
    // The tour's defence: the thieves are the script's, never the player's army.
    if f.defend {
        return Ok(());
    }
    // A hero picked: the tap drops it (once a battle), then the first troop left is picked.
    if let Some(&h) = (f.troop as usize).checked_sub(TROOPS.len() + SPELLS.len()).and_then(|i| HEROES.get(i)) {
        let Some(b) = f.battle.as_mut() else { return Ok(()) };
        if b.heroes.get(h.index()).copied().unwrap_or(0) == 0 {
            return Ok(());
        }
        b.deploy_hero(h, x, z)?;
        if let Some(next) = b.reserve.iter().position(|&n| n > 0) {
            f.troop = next as u32;
        }
        return Ok(());
    }
    // A spell picked: the tap casts it there (Keep 2-5 pack piece 5).
    if let Some(&s) = (f.troop as usize).checked_sub(TROOPS.len()).and_then(|i| SPELLS.get(i)) {
        let Some(b) = f.battle.as_mut() else { return Ok(()) };
        let at = b.scout + b.tick;
        // Out of this spell: it stays picked (greyed), so a stray tap after
        // the last cast does nothing rather than drop a troop.
        if b.spells.get(s.index()).copied().unwrap_or(0) == 0 {
            return Ok(());
        }
        b.cast(s, x, z)?;
        drop(f);
        crate::pvp::log_drop(w, at, "spell", s.key(), x, z);
        w.resource_mut::<Town>().take_spells(s, 1);
        return Ok(());
    }
    let t = TROOPS[(f.troop as usize).min(TROOPS.len() - 1)];
    let Some(b) = f.battle.as_mut() else { return Ok(()) };
    let at = b.scout + b.tick;
    b.deploy(t, x, z)?;
    // Out of this kind: pick the next kind still in reserve.
    if b.reserve[t.index()] == 0 {
        if let Some(next) = b.reserve.iter().position(|&n| n > 0) {
            f.troop = next as u32;
        }
    }
    drop(f);
    crate::pvp::log_drop(w, at, "troop", t.key(), x, z);
    w.resource_mut::<Town>().take_troops(t, 1);
    Ok(())
}

/// One tick of the raid; settles the village once when it ends.
pub fn step(w: &mut World) {
    if w.resource::<Fight>().defend {
        return defend_step(w);
    }
    let mut f = w.resource_mut::<Fight>();
    if f.result.is_some() {
        return;
    }
    let Some(b) = f.battle.as_mut() else { return };
    if !b.over {
        b.step();
    }
    if !b.over {
        drop(f);
        w.busy("battle");
        return;
    }
    let (camp, stars, percent, gold, elixir, used) = (b.camp, b.stars(), b.percent(), b.gold, b.elixir, b.deployed);
    // Another player's village: the server decides the loot (MULTIPLAYER-SPEC
    // 4), never `record_raid` (that is single-player levels' loot).
    if f.pvp {
        drop(f);
        return crate::pvp::ended(w);
    }
    drop(f);
    let (left_gold, left_grain) = w.resource::<Town>().loot_left(camp as usize);
    let (won_gold, won_grain) = (gold.min(left_gold), elixir.min(left_grain));
    let (gold, elixir) = w.resource_mut::<Town>().record_raid(camp as usize, stars, gold, elixir);
    // Some of what the raid took didn't fit: full storage (the result says so,
    // with how much). Only when loot was won and less of it was kept.
    let (lost_gold, lost_elixir) = (won_gold.saturating_sub(gold), won_grain.saturating_sub(elixir));
    let capped = lost_gold > 0 || lost_elixir > 0;
    w.resource_mut::<Fight>().result = Some(RaidResult { camp, stars, percent, gold, elixir, used, capped, lost_gold, lost_elixir });
}

/// One tick of the tour's defence (ONBOARDING-SPEC C1): each scripted thief
/// lands once its tick comes, then the battle steps. Its end is handled here,
/// apart from a raid's (blocking issue 1): no `RaidResult`, no PvP branch, no
/// `record_raid`, so no camp's stars or loot and nothing in the village change.
fn defend_step(w: &mut World) {
    let mut f = w.resource_mut::<Fight>();
    let script = std::mem::take(&mut f.script);
    let Some(b) = f.battle.as_mut() else {
        f.defend = false;
        return;
    };
    let mut left = Vec::new();
    for (at, x, z) in script {
        if at > b.tick {
            left.push((at, x, z));
        } else if crate::tut::drop_thief(b, x, z).is_err() {
            // A drop that can't land (never on the tour's village) leaves the
            // reserve anyway, so the battle can still end.
            if let Some(n) = b.reserve.get_mut(Troop::Looter.index()) {
                *n = n.saturating_sub(1);
            }
        }
    }
    if !b.over {
        b.step();
    }
    // Never stuck: past its time limit the defence simply ends.
    if !b.over && b.tick >= crate::tut::DEFEND_MAX_TICKS {
        b.surrender();
    }
    let (over, held) = (b.over, b.destroyed() == 0);
    f.script = left;
    // Polish 5: once it is over, the last thief still fades out before the
    // defence ends (the battle itself no longer steps).
    if over && f.held < crate::tut::DEFEND_FADE_FROM + crate::tut::DEFEND_FADE_TICKS {
        f.held += 1;
    } else if over {
        f.held = 0;
    }
    if !over || f.held > 0 {
        drop(f);
        w.busy("battle");
        return;
    }
    f.battle = None;
    f.result = None;
    f.log.clear();
    f.script.clear();
    f.defend = false;
    drop(f);
    w.emit(if held { "tut defended" } else { "tut defence_lost" }.to_string());
}

/// An arrow (a Bowman's or a Watchtower's), pointing down +Z like the bolt:
/// a wooden shaft, a dark iron head and pale fletching, the head and the
/// feathers parented to the shaft so they turn with it along the flight.
fn spawn_arrow(w: &mut World, from: Vec3) -> Entity {
    let shaft = w.spawn((Transform::at(from.x, from.y, from.z), Mesh::cuboid(Vec3::new(0.06, 0.06, 0.8)), matte("#8b5a2b")));
    // A cone runs along Y: a quarter turn about X points it down +Z.
    let mut head = Transform::at(0.0, 0.0, 0.47);
    head.rotation = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    w.spawn((head, Mesh::cone(0.075, 0.2), matte("#3a3a3e"), Parent(shaft)));
    for size in [Vec3::new(0.2, 0.02, 0.2), Vec3::new(0.02, 0.2, 0.2)] {
        w.spawn((Transform::at(0.0, 0.0, -0.33), Mesh::cuboid(size), matte("#f2ece0"), Parent(shaft)));
    }
    shaft
}

/// Draws the raid's troops, each an animated model (`troop_look`: walk,
/// attack, die), nudged apart by index so a crowd hitting one building
/// doesn't look like one blob. Call `animation::step` after this.
pub fn draw_units(w: &mut World) {
    let half = GRID as f32 / 2.0;
    let tick = w.resource::<Fight>().battle.as_ref().map_or(0, |b| b.tick);
    let units: Vec<(Troop, i64, i64, bool, Option<(f32, f32)>, u32, bool)> = match &w.resource::<Fight>().battle {
        Some(b) => b
            .units
            .iter()
            .map(|u| {
                let aim = u.target.map(|t| {
                    let (cx, cz) = b.targets[t as usize].centre();
                    (cx as f32 / MILLI as f32 - half, cz as f32 / MILLI as f32 - half)
                });
                (u.troop, u.x, u.z, u.alive(), aim, u.flung, u.hero > 0)
            })
            .collect(),
        None => Vec::new(),
    };
    // A troop a Snare flung rises and spins off for a second, then is gone.
    let fling = |flung: u32| -> Option<f32> {
        if flung == 0 {
            return None;
        }
        let k = tick.saturating_sub(flung) as f32 / TPS as f32;
        Some(if k > 1.0 { -30.0 } else { 0.2 + 9.0 * k + 4.0 * k * k })
    };
    let mut drawn = std::mem::take(&mut w.resource_mut::<Fight>().units);
    let mut acts = std::mem::take(&mut w.resource_mut::<Fight>().acts);
    let mut flyers = std::mem::take(&mut w.resource_mut::<Fight>().flyers);
    while drawn.len() > units.len() {
        let e = drawn.pop().unwrap();
        w.despawn(e);
    }
    acts.truncate(units.len());
    let units_fly: Vec<bool> = units.iter().map(|u| u.0.flies()).collect();
    for (i, (troop, x, z, alive, aim, flung, hero)) in units.into_iter().enumerate() {
        let up = fling(flung);
        let (ox, oz) = ((i * 7 % 5) as f32 * 0.12 - 0.24, (i * 3 % 7) as f32 * 0.08 - 0.24);
        let (px, pz) = (x as f32 / MILLI as f32 - half + ox, z as f32 / MILLI as f32 - half + oz);
        {
            let look = unit_look(troop, hero);
            let (model, scale, _) = look;
            // A hero: the Knight at hero size, in his colours (`hero_skin`).
            let scale = if hero { scale * HERO_SCALE } else { scale };
            let (act, was_x, was_z) = acts.get(i).copied().unwrap_or((Act::Idle, x, z));
            let now = if !alive {
                Act::Dead
            } else if (x, z) != (was_x, was_z) {
                Act::Walk
            } else if aim.is_some() {
                Act::Attack
            } else if act == Act::Walk {
                Act::Idle
            } else {
                act
            };
            // Face the target (the model looks down +Z); the fallen keep their facing.
            let yaw = match aim {
                Some((ax, az)) if alive => Some(exact_game::math::atan2(ax - px, az - pz)),
                _ => None,
            };
            // A flyer drifts above the roofs; shot down, it falls to the ground.
            let fly = troop.flies();
            let y = up.unwrap_or(if fly && alive { FLY_HEIGHT } else { 0.2 });
            // A slot changing kind is drawn afresh, its balloon (or lack of one) with it.
            let fresh = i >= drawn.len() || flyers.get(i).copied().unwrap_or(false) != fly;
            if fresh {
                let mut t = Transform::at(px, y, pz).with_scale(scale);
                if let Some(yaw) = yaw {
                    t.rotation = Quat::from_rotation_y(yaw);
                }
                let e = w.spawn((t, Mesh::asset(model), clip(look, now)));
                if fly {
                    balloon_parts(w, e, scale, FLY_HEIGHT);
                }
                if i < drawn.len() {
                    w.despawn(drawn[i]);
                    drawn[i] = e;
                } else {
                    drawn.push(e);
                }
            } else {
                let e = drawn[i];
                // A slot reused for another kind of troop takes its model.
                let same = w.get::<Mesh>(e).is_some_and(|m| *m == Mesh::asset(model));
                let mut t = w.get_mut::<Transform>(e).unwrap();
                t.position = Vec3::new(px, y, pz);
                t.scale = Vec3::splat(scale);
                if let Some(yaw) = yaw {
                    t.rotation = Quat::from_rotation_y(yaw);
                }
                drop(t);
                if !same {
                    w.insert(e, Mesh::asset(model));
                    w.insert(e, clip(look, now));
                } else if now != act {
                    w.insert(e, clip(look, now));
                }
            }
            let entry = (now, x, z);
            if i < acts.len() {
                acts[i] = entry;
            } else {
                acts.push(entry);
            }
        }
    }
    flyers = units_fly;
    let mut f = w.resource_mut::<Fight>();
    // A fallen troop lies a moment, then fades out and is gone: one way for
    // the tour's defence (polish 5, its own short timing) and every raid
    // (battle round 6: about 2 s, then 1 s).
    let (lie, over) = if f.defend { (crate::tut::DEFEND_FADE_FROM, crate::tut::DEFEND_FADE_TICKS) } else { (BODY_LIE_TICKS, BODY_FADE_TICKS) };
    let mut fell = std::mem::take(&mut f.fell);
    fell.resize(acts.len(), 0);
    let fade: Vec<f32> = acts
        .iter()
        .zip(fell.iter_mut())
        .map(|(a, n)| {
            if a.0 != Act::Dead {
                *n = 0;
                return 1.0;
            }
            *n = n.saturating_add(1);
            body_fade(*n, lie, over)
        })
        .collect();
    f.fell = fell;
    // Gone for good: under the ground, so no shadow or balloon is left either.
    let gone: Vec<Entity> = drawn.iter().zip(&fade).filter(|(_, k)| **k <= 0.0).map(|(e, _)| *e).collect();
    f.fade = fade;
    drop(f);
    for e in gone {
        if let Some(mut t) = w.get_mut::<Transform>(e) {
            t.position.y = -30.0;
        }
    }
    let mut f = w.resource_mut::<Fight>();
    f.units = drawn;
    f.acts = acts;
    f.flyers = flyers;
}

/// Battle round 6 (owner 12-09): a fallen troop in a raid lies still this
/// many draws (2 s), then fades out over `BODY_FADE_TICKS` (1 s), leaving nothing.
pub const BODY_LIE_TICKS: u32 = 2 * TPS;
pub const BODY_FADE_TICKS: u32 = TPS;

/// A fallen troop's opacity `n` draws after it fell: solid while it lies
/// (`lie` draws), then down to nothing over `over` draws.
pub fn body_fade(n: u32, lie: u32, over: u32) -> f32 {
    let k = n.saturating_sub(lie) as f32 / over.max(1) as f32;
    (1.0 - k).clamp(0.0, 1.0)
}

/// Bar sizes in world units: a building's bar is most of its width, a troop's
/// about a tile; both thick enough to read on a phone.
const BAR_H_BUILDING: f32 = 0.5;
const BAR_H_TROOP: f32 = 0.34;
const BAR_W_TROOP: f32 = 1.2;
const BAR_EDGE: f32 = 0.08;

/// Where troop `i` is drawn, in world units (its spot plus the small per-index
/// nudge `draw_units` uses).
fn unit_spot(i: usize, x: i64, z: i64) -> (f32, f32) {
    let half = GRID as f32 / 2.0;
    let (ox, oz) = ((i * 7 % 5) as f32 * 0.12 - 0.24, (i * 3 % 7) as f32 * 0.08 - 0.24);
    (x as f32 / MILLI as f32 - half + ox, z as f32 / MILLI as f32 - half + oz)
}

fn world_xz(x: i64, z: i64) -> (f32, f32) {
    let half = GRID as f32 / 2.0;
    (x as f32 / MILLI as f32 - half, z as f32 / MILLI as f32 - half)
}

/// What wants a bar now: (is a troop, index, centre top in world, width,
/// height, fill 0..1). Only the damaged and still standing.
pub fn wanted_bars(b: &Battle) -> Vec<(bool, u32, Vec3, f32, f32, f32)> {
    let mut out = Vec::new();
    for (i, t) in b.targets.iter().enumerate() {
        if t.alive() && t.hp < t.max_hp {
            let (cx, cz) = t.centre();
            let (x, z) = world_xz(cx, cz);
            let s = t.kind.size() as f32;
            // Just over a painting's top (paint.rs), or over the model.
            let top = crate::paint::top(t.kind, t.level).map_or(1.2 + s * 0.6, |y| y + 0.15);
            out.push((false, i as u32, Vec3::new(x, top, z), s * 0.75, BAR_H_BUILDING, t.hp as f32 / t.max_hp as f32));
        }
    }
    for (i, u) in b.units.iter().enumerate() {
        let (max, ..) = troop_stats(u.troop, b.level_of(u.troop));
        if u.alive() && u.hp < max {
            let (x, z) = unit_spot(i, u.x, u.z);
            let top = match u.troop {
                // Above the big-headed Knight's helmet at the steep camera.
                Troop::Brute => 3.5,
                Troop::Fighter => 2.9,
                Troop::Archer => 2.6,
                Troop::Looter => 2.2,
                Troop::Sapper => 2.1,
                // Over its balloon.
                Troop::Balloon => FLY_HEIGHT + BALLOON_UP * 0.6 + BALLOON_R + 0.5,
                // Over its hat.
                Troop::Wizard => 3.0,
            };
            out.push((true, i as u32, Vec3::new(x, top, z), BAR_W_TROOP, BAR_H_TROOP, u.hp as f32 / max as f32));
        }
    }
    out
}

/// A matte, glow-free colour: emission and shine wash a small bar out to
/// pastel under the village's bright light (seen in the 390×844 shots).
fn matte(css: &str) -> Material {
    Material { roughness: 1.0, ..Material::hex(css) }
}

fn bar_fill_look(unit: bool) -> Material {
    if unit {
        // The player's troops: green.
        matte("#00e04a")
    } else {
        // The enemy's buildings: red.
        matte("#e01010")
    }
}

/// HP bars and shots, drawn from the battle as it stands; nothing here feeds
/// back into the battle. Bars face the camera (they take its rotation).
pub fn draw_fx(w: &mut World, facing: Quat) {
    let (wanted, new_shots, new_blasts, tick, over) = match &w.resource::<Fight>().battle {
        Some(b) => (wanted_bars(b), b.shots.clone(), b.blasts.clone(), b.tick, b.over || w.resource::<Fight>().result.is_some()),
        None => (Vec::new(), Vec::new(), Vec::new(), 0, true),
    };
    let mut booms = std::mem::take(&mut w.resource_mut::<Fight>().booms);
    let wanted = if over { Vec::new() } else { wanted };
    let mut bars = std::mem::take(&mut w.resource_mut::<Fight>().bars);
    let mut flying = std::mem::take(&mut w.resource_mut::<Fight>().flying);

    // Bars: drop those no longer wanted, add new ones, then place them all.
    bars.retain(|bar| {
        let keep = wanted.iter().any(|&(unit, index, ..)| unit == bar.unit && index == bar.index);
        if !keep {
            w.despawn(bar.back);
            w.despawn(bar.fill);
        }
        keep
    });
    let right = facing * Vec3::X;
    let toward = facing * Vec3::Z;
    for &(unit, index, top, width, height, frac) in &wanted {
        let pos = bars.iter().position(|bar| bar.unit == unit && bar.index == index);
        let bar = match pos {
            Some(p) => bars[p].clone(),
            None => {
                let back = w.spawn((
                    Transform::at(top.x, top.y, top.z),
                    Mesh::cuboid(Vec3::new(width, height, 0.04)),
                    matte("#000000"),
                ));
                let inner = Vec3::new(width - 2.0 * BAR_EDGE, height - 2.0 * BAR_EDGE, 0.04);
                let fill = w.spawn((Transform::at(top.x, top.y, top.z), Mesh::cuboid(inner), bar_fill_look(unit)));
                let bar = Bar { unit, index, back, fill };
                bars.push(bar.clone());
                bar
            }
        };
        let frac = frac.clamp(0.01, 1.0);
        let inner_w = width - 2.0 * BAR_EDGE;
        {
            let mut t = w.get_mut::<Transform>(bar.back).unwrap();
            t.position = top;
            t.rotation = facing;
        }
        let mut t = w.get_mut::<Transform>(bar.fill).unwrap();
        // Left-anchored: the fill shrinks toward the bar's left end.
        t.position = top - right * (inner_w * (1.0 - frac) / 2.0) + toward * 0.03;
        t.rotation = facing;
        t.scale = Vec3::new(frac, 1.0, 1.0);
    }

    // Defences turn toward the troop they aim at (smoothly), and kick back
    // when they fire (quick-fix C). Drawing only: the battle aims and hits
    // exactly as without it.
    let fresh = !over && tick != w.resource::<Fight>().shots_tick;
    let mut puffs = std::mem::take(&mut w.resource_mut::<Fight>().puffs);
    let mut turrets = std::mem::take(&mut w.resource_mut::<Fight>().turrets);
    let battle = w.resource::<Fight>().battle.clone();
    if let Some(b) = &battle {
        turrets.retain(|t| b.targets.get(t.index as usize).is_some_and(|x| x.alive()) && t.parts.iter().all(|&e| w.get::<Transform>(e).is_some()));
        for t in turrets.iter_mut() {
            let target = &b.targets[t.index as usize];
            let aimed = (target.aim as usize).checked_sub(1).and_then(|i| b.units.get(i).map(|u| (i, u)));
            if let Some((i, u)) = aimed.filter(|(_, u)| u.alive()) {
                let (ux, uz) = unit_spot(i, u.x, u.z);
                let want = exact_game::math::atan2(ux - t.pivot.x, uz - t.pivot.z);
                let d = turn_between(t.yaw, want);
                // About a quarter second to swing round; never overshoots.
                t.yaw += if d.abs() < 0.02 { d } else { d * 0.35 };
            }
            let (cx, cz) = target.centre();
            if fresh && !over && b.shots.iter().any(|s| !s.lob && (s.from_x, s.from_z) == (cx, cz)) {
                t.fired = tick.max(1);
                let aim = Quat::from_rotation_y(t.yaw) * Vec3::Z;
                let muzzle = t.pivot + aim * t.reach + Vec3::Y * t.height;
                spawn_puff(w, &mut puffs, tick, muzzle, Mesh::sphere(0.16), Material::hex("#fff6c2").emissive(2.0, 1.8, 0.9), Quat::IDENTITY, (0.7, 1.3, 4, 0.0));
                soft_cloud(w, &mut puffs, tick, muzzle + aim * 0.15, "#e4e0d8", 0.09, 12, 0.35);
            }
        }
        for t in &turrets {
            pose_turret(w, t, tick);
        }
    } else {
        turrets.clear();
    }

    // Shots: each ranged hit of a new battle tick takes off now: a wooden
    // bolt from the Ballista, thin arrows from the Watchtower and archers, a
    // stone from the Trebuchet.
    let mut drawn = 0;
    let mut bolts = 0;
    if fresh {
        for s in new_shots.iter().filter(|s| s.magic == 3) {
            // A Thunderbolt bolt: a white-blue shaft from the sky onto the
            // spot, a flash where it lands, both gone in a quarter second.
            let (x, z) = world_xz(s.to_x, s.to_z);
            let jitter = exact_game::math::sin(bolts as f32 * 1.7) * 0.25;
            let shaft = Material::hex("#e3f2fd").emissive(2.4, 2.6, 3.2);
            spawn_puff(w, &mut puffs, tick, Vec3::new(x + jitter, 5.0, z - jitter), Mesh::cuboid(Vec3::new(0.16, 10.0, 0.16)), shaft, Quat::IDENTITY, (1.0, 0.6, 8, 0.0));
            spawn_puff(w, &mut puffs, tick, Vec3::new(x, 0.25, z), Mesh::sphere(1.0), Material::hex("#90caf9").emissive(1.6, 2.0, 3.0).alpha(0.8), Quat::IDENTITY, (0.4, (LIGHTNING_RADIUS as f32 / MILLI as f32) * 0.9, 9, 0.0));
            bolts += 1;
        }
        for s in new_shots.iter().filter(|s| s.magic != 3) {
            let (fx, fz) = world_xz(s.from_x, s.from_z);
            let (tx, tz) = world_xz(s.to_x, s.to_z);
            let tower = turrets.iter().find(|t| battle.as_ref().is_some_and(|b| b.targets[t.index as usize].centre() == (s.from_x, s.from_z)));
            // A turning defence shoots from its muzzle; the Trebuchet from its
            // sling; a troop's arrow from its bow.
            let from = match tower {
                Some(t) => {
                    let dir = Vec3::new(tx - t.pivot.x, 0.0, tz - t.pivot.z).normalize_or_zero();
                    t.pivot + dir * t.reach + Vec3::Y * t.height
                }
                None => Vec3::new(fx, if s.lob { 2.6 } else if s.magic == 1 { MAGE_ORB_Y } else { 1.3 }, fz),
            };
            // An arrow at a flyer climbs up to its basket.
            let to = Vec3::new(tx, if s.lob { 0.2 } else if s.air { FLY_HEIGHT + 0.3 } else { 0.9 }, tz);
            // Bolts fly 16 tiles a second, arrows 14; a stone lands when
            // battle.rs says it does. At least a tenth of a second in the air,
            // so a point-blank shot is seen but never hangs on a troop.
            let speed = if s.ball { 16.0 } else { 14.0 };
            let ticks = if s.lob { s.ticks.max(1) } else { ((from.distance(to) / speed * TPS as f32) as u32).clamp(3, 40) };
            let entity = if s.lob {
                w.spawn((Transform::at(from.x, from.y, from.z), Mesh::sphere(0.5), Material::hex("#4a4540").emissive(0.6, 0.35, 0.1)))
            } else if s.magic > 0 {
                // A Mage Tower's violet bolt; a Wizard's fireball.
                let look = if s.magic == 1 { Material::hex("#c89bff").emissive(1.4, 0.7, 2.2) } else { Material::hex("#ffb347").emissive(2.2, 0.9, 0.2) };
                w.spawn((Transform::at(from.x, from.y, from.z), Mesh::sphere(if s.magic == 1 { 0.32 } else { 0.24 }), look))
            } else if s.ball {
                w.spawn((Transform::at(from.x, from.y, from.z), Mesh::cuboid(Vec3::new(0.09, 0.09, 1.1)), matte("#7a4a22")))
            } else {
                spawn_arrow(w, from)
            };
            flying.push(Flying { entity, from, to, born: tick, ticks, ball: s.ball, lob: s.lob });
            drawn += 1;
        }
    }
    let arc = |fly: &Flying, k: f32| {
        // A Trebuchet stone climbs high over walls before it drops; bolts fly flat.
        let lift = if fly.lob { 6.0 } else if fly.ball { 0.35 } else { 0.6 } * 4.0 * k * (1.0 - k);
        fly.from.lerp(fly.to, k) + Vec3::Y * lift
    };
    let mut landed = Vec::new();
    flying.retain(|fly| {
        let age = tick.saturating_sub(fly.born);
        let keep = !over && age < fly.ticks;
        if !keep {
            if !over && !fly.lob {
                landed.push(fly.to);
            }
            w.despawn(fly.entity);
        }
        keep
    });
    for fly in &flying {
        let k = (tick.saturating_sub(fly.born) as f32 / fly.ticks as f32).clamp(0.0, 1.0);
        let at = arc(fly, k);
        let ahead = arc(fly, (k + 0.05).min(1.05));
        let mut t = w.get_mut::<Transform>(fly.entity).unwrap();
        t.position = at;
        if !fly.lob {
            // A bolt or arrow points along its flight.
            t.rotation = Quat::from_rotation_arc(Vec3::Z, (ahead - at).normalize_or_zero());
        }
    }
    // A small puff of dust where each bolt or arrow hits.
    for at in landed {
        soft_cloud(w, &mut puffs, tick, at, "#e8dcc4", 0.06, 8, 0.2);
    }

    // Each troop dropped: a white ring flashes on the ground where it lands;
    // each new target a troop picks: an orange crosshair pops on it (Clash).
    let mut aims = std::mem::take(&mut w.resource_mut::<Fight>().aims);
    if let Some(b) = battle.as_ref().filter(|_| !over) {
        for (i, u) in b.units.iter().enumerate() {
            if i >= aims.len() {
                let (x, z) = unit_spot(i, u.x, u.z);
                spawn_puff(w, &mut puffs, tick, Vec3::new(x, 0.06, z), Mesh::ring(0.4, 0.58), Material::hex("#ffffff").emissive(1.5, 1.5, 1.5), Quat::IDENTITY, (0.8, 2.0, 14, 0.0));
                aims.push(0);
            }
            let now = u.target.map_or(0, |t| t + 1);
            if now != aims[i] && now > 0 && u.alive() {
                let target = &b.targets[(now - 1) as usize];
                let (cx, cz) = target.centre();
                let (x, z) = world_xz(cx, cz);
                let at = Vec3::new(x, 1.0 + target.kind.size() as f32 * 0.35, z);
                // One crosshair on a building at a time.
                let shown = puffs.iter().any(|p| p.life == 15 && p.at == at);
                if !shown {
                    let look = || Material::hex("#ff5a00").emissive(1.0, 0.3, 0.0);
                    spawn_puff(w, &mut puffs, tick, at, Mesh::ring(0.5, 0.62), look(), facing * Quat::from_rotation_x(PI / 2.0), (1.4, 0.7, 15, 0.0));
                    for bar in [Vec3::new(1.5, 0.1, 0.05), Vec3::new(0.1, 1.5, 0.05)] {
                        spawn_puff(w, &mut puffs, tick, at, Mesh::cuboid(bar), look(), facing, (1.4, 0.7, 15, 0.0));
                    }
                }
            }
            aims[i] = now;
        }
    }
    puffs.retain(|p| {
        let keep = battle.is_some() && tick.saturating_sub(p.born) < p.life && tick >= p.born;
        if !keep {
            w.despawn(p.entity);
        }
        keep
    });
    for p in &puffs {
        let k = tick.saturating_sub(p.born) as f32 / p.life as f32;
        if let Some(mut t) = w.get_mut::<Transform>(p.entity) {
            t.scale = Vec3::splat(p.from + (p.to - p.from) * k);
            t.position = p.at + Vec3::Y * p.rise * k;
        }
        if p.alpha < 1.0 {
            if let Some(mut m) = w.get_mut::<Material>(p.entity) {
                m.color[3] = p.alpha * (1.0 - k);
            }
        }
    }
    {
        let mut f = w.resource_mut::<Fight>();
        f.puffs = puffs;
        f.turrets = turrets;
        f.aims = aims;
    }

    // Blasts: a flash that swells over a third of a second and is gone.
    let mut new_booms = 0;
    if fresh {
        for b in &new_blasts {
            let (x, z) = world_xz(b.x, b.z);
            let colour = match b.kind {
                Kind::SpringTrap => "#d7ccc8",
                // A Sky Keg bursts pale blue in the air, among the flyers.
                Kind::AirBomb => "#81d4fa",
                // A Mage Tower's bolt bursts violet.
                Kind::MageTower => "#b388ff",
                _ => "#ff9100",
            };
            let y = if b.kind == Kind::AirBomb { FLY_HEIGHT } else { 0.3 };
            let e = w.spawn((Transform::at(x, y, z).with_scale(0.2), Mesh::sphere(1.0), if b.kind == Kind::MageTower { Material::hex(colour).emissive(1.2, 0.6, 2.0) } else { Material::hex(colour).emissive(1.6, 0.7, 0.1) }));
            booms.push((e, tick, (b.radius as f32 / MILLI as f32).max(0.6)));
            new_booms += 1;
        }
    }
    booms.retain(|&(e, born, _)| {
        let keep = !over && tick.saturating_sub(born) <= TPS / 3;
        if !keep {
            w.despawn(e);
        }
        keep
    });
    for &(e, born, r) in &booms {
        let k = (tick.saturating_sub(born) as f32 / (TPS / 3) as f32).clamp(0.0, 1.0);
        if let Some(mut t) = w.get_mut::<Transform>(e) {
            t.scale = Vec3::splat(r * (0.3 + 0.7 * k));
            // (A Sky Keg bursts up among the flyers: it stays there.)
            if t.position.y < 1.0 {
                t.position.y = 0.3 * (1.0 - k);
            }
        }
    }
    let mut f = w.resource_mut::<Fight>();
    f.bolts_drawn += bolts;
    f.bars = bars;
    f.flying = flying;
    f.booms = booms;
    f.booms_drawn += new_booms;
    if fresh {
        f.shots_tick = tick;
        f.shots_drawn += drawn;
    }
}
