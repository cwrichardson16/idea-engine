//! Onboarding slice B (ONBOARDING-SPEC B4): the guided tour's world pieces.
//! The page runs the script (its step is kept on the device, `tutStep`); the
//! world only does what the page asks while the tour is on: it locks taps to
//! the one target, says where a world target is on screen, puts the first
//! Ballista beside the Keep, selects what was just placed (so the page's
//! Finish window opens on it), starts the gift raid on Bandit Camp once, plays
//! the short thieves' taunt, and says when a tour job ends. Nothing here is
//! saved: a reload starts with the tour off until the page says `tut on`.

use crate::battle::{plans_from_town, Battle, Plan, CAMPAIGN};
use crate::economy::{Kind, Town, Troop, GRID, SPELLS};
use crate::fight::{self, Fight};
use crate::{now_ms, screen_at, CamView};
use exact_game::*;

/// The gift army the tour's raid on Bandit Camp gets (B3 beat 5, C2 proof 2):
/// per `TROOPS` index. `logic/tests/onboarding_b.rs` proves it 3-stars the
/// camp from every edge tile, in every drop pattern, within 45 s.
pub const GIFT: [u32; 7] = [8, 0, 0, 0, 0, 0, 0];

/// The first Ballista's preset tile (beat 2.3), just east of a new village's Keep.
pub const BALLISTA_SPOT: (i32, i32) = (25, 21);

/// The taunt (beat 3.2): how long it runs, and the thieves' lanes.
pub const TAUNT_MS: u64 = 7000;

/// The live defence (beat 3.2, ONBOARDING-SPEC C1): Nell's three Cutpurses
/// (`TROOPS[3]`, the Looter) attack the village, per `TROOPS` index.
pub const DEFENCE: [u32; 7] = [0, 0, 0, 3, 0, 0, 0];

/// Where they land (C2 proof 1 tuning): on one side of the Ballista, at the
/// legal tile nearest a spot that many tiles out from its middle, one every
/// so many ticks from `DEFEND_START`. Side 0 east, 1 west, 2 south, 3 north,
/// 4 east-north (+x, -z: from the screen's right, the landscape's long way).
/// `logic/tests/onboarding_c.rs` proves, with no building lost and within
/// `DEFEND_LIMIT_TICKS`: every side at `DEFEND_REACH` (inside the bolt's
/// 9-tile reach) for every spacing and start; and the tour's own script, the
/// thieves running in one by one from the hill to the east (`DEFEND_SIDE`,
/// `DEFEND_RUN` tiles out, `DEFEND_SPACING` apart), for every start.
/// Polish 5: they come from the screen's right (side 4), landing 15 tiles
/// out, six beyond the bolt's 9-tile reach, so each runs a few visible steps
/// (about 1.5 s) toward the village before it falls, all of it across the
/// landscape screen; 45 ticks apart keeps the whole fight under 8 s.
pub const DEFEND_SIDE: usize = 4;
pub const DEFEND_REACH: i32 = 7;
pub const DEFEND_RUN: i32 = 15;
pub const DEFEND_SPACING: u32 = 45;
pub const DEFEND_START: u32 = 20;

/// Polish 5: a fallen thief lies still for `DEFEND_FADE_FROM` ticks, then
/// fades out over `DEFEND_FADE_TICKS` (drawing only); the defence ends once
/// the last one is gone (`fight::defend_step` holds that long after the battle).
pub const DEFEND_FADE_FROM: u32 = 15;
pub const DEFEND_FADE_TICKS: u32 = 21;

/// Polish 5: the camera frames the fight this much closer than the home
/// view, never closer than `DEFEND_ZOOM_MIN` (onboarding_c.rs checks the
/// Ballista and every thief stay on a phone's screen).
pub const DEFEND_ZOOM: f32 = 0.7;
pub const DEFEND_ZOOM_MIN: f32 = 0.35;

/// The thieves are scrawny (C2 proof 1 tuning, inside the defence only; the
/// Ballista's own stats are never touched): each lands with this share of a
/// Cutpurse's hit points, one Ballista bolt's worth, so the fight is short.
pub const DEFEND_HP_PCT: i32 = 20;

/// The defence's proven length (12 s) and its hard stop (never stuck: 20 s).
pub const DEFEND_LIMIT_TICKS: u32 = 12 * 30;
pub const DEFEND_MAX_TICKS: u32 = 20 * 30;

/// The kinds a tour job builds, by key: the page names them in `tut` commands.
pub const TOUR_KINDS: [Kind; 6] = [Kind::Cannon, Kind::GoldStorage, Kind::BuilderHut, Kind::ElixirStorage, Kind::Barracks, Kind::ArmyCamp];

#[derive(Default, Resource)]
pub struct Tut {
    /// The page's tour is running (`tut on|off`).
    pub active: bool,
    /// What a world tap may reach: "" anything (no tour), a kind's key (only a
    /// building of that kind), anything else ("all", "place", "grass") nothing.
    pub lock: String,
    /// The world target whose screen spot the HUD carries: a kind's key, or "".
    pub focus: String,
    /// Where the next new building lifts (beat 2.3's preset tile).
    pub spot: Option<(i32, i32)>,
    /// The tour jobs busy last tick (building ids) and whether troops were
    /// training, for `tut done <key>` when one ends.
    pub busy: Vec<(u32, Kind)>,
    pub training: bool,
    /// The taunt's start (village ms); 0 when none runs. Its drawn thieves.
    pub taunt_from: u64,
    pub thieves: Vec<Entity>,
    /// Whether each drawn thief is running (its clip changes when it stops or starts).
    pub running: Vec<bool>,
    /// The tour's end (12.1): the home view eases a little wider for the
    /// full HUD's reveal; kept for the session (never saved).
    pub wide: bool,
    /// The defence's camera (C1): the tile point it glides to (between the
    /// Ballista and where the thieves land), and the pan it glides back to.
    pub cam_aim: Option<(f32, f32)>,
    pub cam_home: Option<(f32, f32)>,
    /// Polish 5: the zoom it eases back to (the fight is framed closer).
    pub cam_zoom: Option<f32>,
}

/// How much of the way to the defence's framing the camera glides each tick.
pub const DEFEND_GLIDE: f32 = 0.05;

/// How much wider the home view is after the tour's reveal (12.1).
pub const WIDE: f32 = 1.1;

/// Tour facts the page reads (`hud.tut`): read-only, never saved.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct TutHud {
    pub on: bool,
    /// The page's `load` has landed (a kept village is in, or a new one started).
    pub loaded: bool,
    /// Per tour building: 0 none, 1 placed and building, 2 built.
    pub ballista: u32,
    pub treasury: u32,
    pub granary: u32,
    pub barracks: u32,
    pub muster: u32,
    pub lodges: u32,
    /// Bandit Camp's best stars (`stars[0]`).
    pub camp0: u32,
    /// Spearmen trained, and troops waiting in the training queue.
    pub army: u32,
    pub queued: u32,
    /// The world target's spot on screen (CSS px), when `tut focus` names one
    /// that is drawn and on screen.
    pub focus_on: bool,
    pub focus_x: u32,
    pub focus_y: u32,
    /// The taunt is playing.
    pub taunt: bool,
}

pub fn active(w: &World) -> bool {
    w.resource::<Tut>().active
}

/// A world tap, drag or pan is refused: the tour is on and locked to
/// something else. `building` is the kind under the tap (None: empty ground).
pub fn refuses(w: &World, building: Option<Kind>) -> bool {
    let t = w.resource::<Tut>();
    if !t.active || t.lock.is_empty() {
        return false;
    }
    match (Kind::from_key(&t.lock), building) {
        (Some(want), Some(got)) => want != got,
        _ => true,
    }
}

/// Drags and pans: refused whenever the tour locks the world at all.
pub fn locked(w: &World) -> bool {
    let t = w.resource::<Tut>();
    t.active && !t.lock.is_empty()
}

/// Per kind: 0 none, 1 placed and building (level 0), 2 built (a level).
pub fn state_of(town: &Town, kind: Kind) -> u32 {
    let mut s = 0;
    for b in town.buildings.iter().filter(|b| b.kind == kind) {
        s = s.max(if b.level > 0 { 2 } else { 1 });
    }
    s
}

/// `tut <verb> …` from the page. Returns whether it was one.
pub fn command(w: &mut World, cmd: &str) -> bool {
    let Some(rest) = cmd.strip_prefix("tut ") else { return false };
    let mut words = rest.split_whitespace();
    let verb = words.next().unwrap_or("");
    let arg = words.next().unwrap_or("");
    match verb {
        "on" => w.resource_mut::<Tut>().active = true,
        "off" => off(w),
        "lock" => w.resource_mut::<Tut>().lock = if arg == "none" { String::new() } else { arg.chars().filter(|c| c.is_ascii_lowercase()).take(20).collect() },
        "focus" => {
            let key = if arg == "grass" || Kind::from_key(arg).is_some() { arg.to_string() } else { String::new() };
            w.resource_mut::<Tut>().focus = key.clone();
            // V-02: a world target under the HUD or off screen comes into view.
            if let Some(kind) = Kind::from_key(&key) {
                let at = w.resource::<Town>().buildings.iter().find(|b| b.kind == kind).map(|b| (b.x, b.z, kind.size()));
                if let Some((x, z, s)) = at {
                    crate::show_tile_pub(w, x as f32 + s as f32 / 2.0, z as f32 + s as f32 / 2.0);
                }
            }
        }
        "spot" => {
            let z = words.next().and_then(|s| s.parse::<i32>().ok());
            w.resource_mut::<Tut>().spot = match (arg.parse::<i32>().ok(), z) {
                (Some(x), Some(z)) if (0..GRID).contains(&x) && (0..GRID).contains(&z) => Some((x, z)),
                _ => None,
            };
        }
        // Resume and the safety net: select the tour building of this kind
        // that is still building, so the Finish window shows it again.
        "select" => {
            if !active(w) {
                return true;
            }
            let Some(kind) = Kind::from_key(arg) else { return true };
            let id = w.resource::<Town>().buildings.iter().find(|b| b.kind == kind && b.busy()).map(|b| b.id);
            if let Some(id) = id {
                crate::select_pub(w, id);
            }
        }
        "raid" => {
            if let Err(why) = raid(w) {
                crate::toast(w, why);
            }
        }
        "defend" => {
            if let Err(why) = defend(w) {
                // The page waits on one of these to go on (it never sticks on 3.2).
                w.emit(format!("tut defence_off {why}"));
            }
        }
        "wide" => {
            if active(w) {
                w.resource_mut::<Tut>().wide = true;
                w.resource_mut::<CamView>().auto = true;
            }
        }
        "taunt" => {
            if active(w) {
                let now = now_ms(w);
                w.resource_mut::<Tut>().taunt_from = now.max(1);
            }
        }
        _ => {}
    }
    true
}

/// The tour ends (done, or a restore code claimed): every lock and focus goes.
pub fn off(w: &mut World) {
    let mut t = w.resource_mut::<Tut>();
    t.active = false;
    t.lock.clear();
    t.focus.clear();
    t.spot = None;
    t.taunt_from = 0;
}

/// Beat 5: the gift raid on Bandit Camp. Only while the tour is on, only
/// before the camp has a star (its loot pays once anyway), and never on top
/// of a raid already running. The army check is skipped: the troops are the
/// gift, not the village's (none are trained yet).
pub fn raid(w: &mut World) -> Result<(), String> {
    if !active(w) {
        return Err("The tour's raid is only for the tour".into());
    }
    if fight::active(w) {
        return Err("Already raiding".into());
    }
    let (taken, levels, stars) = {
        let town = w.resource::<Town>();
        (
            (town.taken_gold.first().copied().unwrap_or(0), town.taken_grain.first().copied().unwrap_or(0)),
            town.army_levels(),
            town.stars.first().copied().unwrap_or(0),
        )
    };
    if stars > 0 {
        return Err(format!("{} is already won", CAMPAIGN[0].name));
    }
    {
        let mut f = w.resource_mut::<Fight>();
        f.battle = Some(Battle::level(0, taken, levels, GIFT.to_vec()).with_spells(vec![0; SPELLS.len()], vec![1; SPELLS.len()]));
        f.pvp = false;
        f.log.clear();
        f.bolts_drawn = 0;
        f.troop = 0;
        f.result = None;
        f.shots_drawn = 0;
        f.shots_tick = 0;
        f.booms_drawn = 0;
        f.aims.clear();
    }
    crate::raid_started(w);
    Ok(())
}

/// The village as the thieves see it: every finished building where it
/// stands, with no gold or grain in any (C1: the defence loots nothing).
pub fn home_plan(town: &Town) -> Vec<Plan> {
    plans_from_town(town).into_iter().map(|p| Plan { gold: 0, elixir: 0, ..p }).collect()
}

/// The defence's battle on `town`: no clock, no scouting, three Cutpurses.
pub fn defence_battle(town: &Town) -> Battle {
    let mut b = Battle::on(&home_plan(town), DEFENCE.to_vec(), 0);
    b.untimed = true;
    b
}

/// The finished Ballista's middle (tile units), if the village has one.
pub fn ballista_mid(town: &Town) -> Option<(f32, f32)> {
    town.buildings.iter().find(|b| b.kind == Kind::Cannon && b.level > 0).map(|b| {
        let s = Kind::Cannon.size() as f32 / 2.0;
        (b.x as f32 + s, b.z as f32 + s)
    })
}

/// The scripted drops: (battle tick, x, z) for each Cutpurse in `DEFENCE`,
/// from `side` of the Ballista at `mid`, `spacing` ticks apart from `start`.
/// Each lands on the legal tile nearest its spot (the three spots a tile
/// apart across the line of approach) no further than `reach` tiles from
/// the Ballista. Empty when no tile is legal.
pub fn defence_drops(b: &Battle, mid: (f32, f32), side: usize, reach: i32, spacing: u32, start: u32) -> Vec<(u32, i32, i32)> {
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let (dx, dz) = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (D, -D)][side.min(4)];
    let n = DEFENCE.iter().sum::<u32>();
    let mut out = Vec::new();
    for i in 0..n {
        let across = i as f32 - (n as f32 - 1.0) / 2.0;
        let (px, pz) = (mid.0 + dx * reach as f32 - dz * across, mid.1 + dz * reach as f32 + dx * across);
        let near = (0..GRID)
            .flat_map(|z| (0..GRID).map(move |x| (x, z)))
            .filter(|&(x, z)| b.can_deploy(Troop::Looter, x, z).is_ok())
            // Never beyond `reach` of the Ballista.
            .filter(|&(x, z)| {
                let (ex, ez) = (x as f32 + 0.5 - mid.0, z as f32 + 0.5 - mid.1);
                ex * ex + ez * ez <= (reach * reach) as f32
            })
            .min_by_key(|&(x, z)| {
                let (ex, ez) = (x as f32 + 0.5 - px, z as f32 + 0.5 - pz);
                (((ex * ex + ez * ez) * 100.0) as i64, z, x)
            });
        if let Some((x, z)) = near {
            out.push((start + i * spacing, x, z));
        }
    }
    out
}

/// One scripted thief lands on tile (x, z) of the defence `b`, scrawny
/// (`DEFEND_HP_PCT`). `fight::defend_step` and the proofs both drop this way.
pub fn drop_thief(b: &mut Battle, x: i32, z: i32) -> Result<(), String> {
    b.deploy(Troop::Looter, x, z)?;
    if let Some(u) = b.units.last_mut() {
        u.hp = (u.hp * DEFEND_HP_PCT / 100).max(1);
    }
    Ok(())
}

/// Beat 3.2: the live defence. Only in the tour, with a finished Ballista,
/// and never on top of a raid. The village (`Town`) is not touched: the
/// battle is its copy, with no loot, and its end settles nothing (fight.rs).
pub fn defend(w: &mut World) -> Result<(), String> {
    if !active(w) {
        return Err("tour off".into());
    }
    if fight::active(w) {
        return Err("busy".into());
    }
    let (b, script) = {
        let town = w.resource::<Town>();
        let Some(mid) = ballista_mid(&town) else { return Err("no ballista".into()) };
        let b = defence_battle(&town);
        let script = defence_drops(&b, mid, DEFEND_SIDE, DEFEND_RUN, DEFEND_SPACING, DEFEND_START);
        (b, script)
    };
    if script.is_empty() {
        return Err("no room".into());
    }
    {
        let mut f = w.resource_mut::<Fight>();
        f.battle = Some(b);
        f.defend = true;
        f.held = 0;
        f.script = script;
        f.pvp = false;
        f.log.clear();
        f.bolts_drawn = 0;
        f.troop = Troop::Looter.index() as u32;
        f.result = None;
        f.shots_drawn = 0;
        f.shots_tick = 0;
        f.booms_drawn = 0;
        f.aims.clear();
    }
    // The camera glides to frame the Ballista and the thieves' way in, and
    // back home after (`steer`).
    let aim = {
        let town = w.resource::<Town>();
        let mid = ballista_mid(&town).unwrap_or((0.0, 0.0));
        let f = w.resource::<Fight>();
        let n = f.script.len().max(1) as f32;
        let (sx, sz) = f.script.iter().fold((0.0, 0.0), |(a, b), &(_, x, z)| (a + x as f32 + 0.5, b + z as f32 + 0.5));
        ((mid.0 + sx / n) / 2.0, (mid.1 + sz / n) / 2.0)
    };
    let (home, zoom) = {
        let v = w.resource::<CamView>();
        ((v.pan_x, v.pan_z), v.zoom)
    };
    // Nothing stays in hand (the Ballista selected at its Finish), and the
    // taunt (slice B's stand-in) never plays over it.
    crate::clear_hands(w);
    let mut t = w.resource_mut::<Tut>();
    t.taunt_from = 0;
    t.cam_aim = Some(aim);
    t.cam_home = Some(t.cam_home.unwrap_or(home));
    t.cam_zoom = Some(t.cam_zoom.unwrap_or(zoom));
    Ok(())
}

/// While the defence plays: the world point (x, z) the camera glides to.
pub fn defence_aim(w: &World) -> Option<(f32, f32)> {
    if !defending(w) {
        return None;
    }
    let half = GRID as f32 / 2.0;
    w.resource::<Tut>().cam_aim.map(|(x, z)| (x - half, z - half))
}

/// Whether the tour's defence is playing.
pub fn defending(w: &World) -> bool {
    let f = w.resource::<Fight>();
    f.defend && f.battle.is_some()
}

/// Each tick: `tut done <key>` when a tour job ends (by Finish or by time),
/// `tut done training` when the training queue empties.
pub fn step(w: &mut World) {
    if !active(w) {
        let mut t = w.resource_mut::<Tut>();
        t.busy.clear();
        t.training = false;
        return;
    }
    let (busy, training): (Vec<(u32, Kind)>, bool) = {
        let town = w.resource::<Town>();
        (
            town.buildings.iter().filter(|b| b.busy() && TOUR_KINDS.contains(&b.kind)).map(|b| (b.id, b.kind)).collect(),
            !town.queue.is_empty(),
        )
    };
    let (was, was_training) = {
        let t = w.resource::<Tut>();
        (t.busy.clone(), t.training)
    };
    for (id, kind) in &was {
        if !busy.iter().any(|(b, _)| b == id) {
            w.emit(format!("tut done {}", kind.key()));
        }
    }
    if was_training && !training {
        w.emit("tut done training".to_string());
    }
    let mut t = w.resource_mut::<Tut>();
    t.busy = busy;
    t.training = training;
}

/// The facts for `hud.tut`.
pub fn hud(w: &World) -> TutHud {
    let town = w.resource::<Town>();
    let t = w.resource::<Tut>();
    let (focus_on, focus_x, focus_y) = focus_point(w).map_or((false, 0, 0), |(x, y)| (true, x, y));
    TutHud {
        on: t.active,
        loaded: w.resource::<crate::Ui>().loaded,
        ballista: state_of(&town, Kind::Cannon),
        treasury: state_of(&town, Kind::GoldStorage),
        granary: state_of(&town, Kind::ElixirStorage),
        barracks: state_of(&town, Kind::Barracks),
        muster: state_of(&town, Kind::ArmyCamp),
        lodges: town.count(Kind::BuilderHut) as u32,
        camp0: u32::from(town.stars.first().copied().unwrap_or(0)),
        army: town.trained(Troop::Fighter),
        queued: town.queue.len() as u32,
        focus_on,
        focus_x,
        focus_y,
        taunt: t.taunt_from > 0,
    }
}

/// Where the focused building's middle (a little above the ground) is on screen.
fn focus_point(w: &World) -> Option<(u32, u32)> {
    let t = w.resource::<Tut>();
    if !t.active {
        return None;
    }
    let half = GRID as f32 / 2.0;
    // "grass": in the tour's raid, the legal drop tile nearest the middle (just outside
    // the red line); a building: its centre, in the village.
    let at = if t.focus == "grass" {
        let f = w.resource::<Fight>();
        let b = f.battle.as_ref()?;
        let (x, z) = fight::dev_drop_tile(b, Troop::Fighter)?;
        Vec3::new(x as f32 + 0.5 - half, 0.0, z as f32 + 0.5 - half)
    } else {
        if fight::active(w) {
            return None;
        }
        let kind = Kind::from_key(&t.focus)?;
        let b = w.resource::<Town>().buildings.iter().find(|b| b.kind == kind).map(|b| (b.x, b.z))?;
        let s = kind.size() as f32;
        Vec3::new(b.0 as f32 + s / 2.0 - half, 0.6, b.1 as f32 + s / 2.0 - half)
    };
    let v = w.resource::<CamView>();
    let view = v.view;
    if view.x <= 0.0 || view.y <= 0.0 {
        return None;
    }
    let p = screen_at(view, at, &v)?;
    if p.x < 0.0 || p.y < 0.0 || p.x > view.x || p.y > view.y {
        return None;
    }
    Some((p.x as u32, p.y as u32))
}

/// Where each thief stands at `ms` into the taunt (tile x, z) and its facing:
/// they run in from the east edge toward the Ballista, stop short (its bolt
/// swings their way), then turn and flee off the edge.
pub fn thief_at(i: usize, ms: u64, aim: (f32, f32)) -> (f32, f32, f32, bool) {
    let lane = [-2.5f32, 0.0, 2.5][i.min(2)];
    let (start, stop) = (GRID as f32 + 1.0, aim.0 + 5.5 + (i as f32 - 1.0).abs());
    let z = aim.1 + lane;
    let t = ms as f32 / 1000.0 - i as f32 * 0.25;
    let (run_in, wait, run_out) = (2.2f32, 1.4f32, 2.4f32);
    if t <= 0.0 {
        return (start, z, -std::f32::consts::FRAC_PI_2, true);
    }
    if t < run_in {
        let k = t / run_in;
        return (start + (stop - start) * k, z, -std::f32::consts::FRAC_PI_2, true);
    }
    if t < run_in + wait {
        return (stop, z, -std::f32::consts::FRAC_PI_2, false);
    }
    let k = ((t - run_in - wait) / run_out).min(1.0);
    (stop + (start + 3.0 - stop) * k, z, std::f32::consts::FRAC_PI_2, true)
}

/// The taunt's own draw path (not a battle): three Cutpurses run in, stop
/// short of the Ballista, and flee. Despawned when it ends or the tour stops.
pub fn draw_taunt(w: &mut World) {
    let now = now_ms(w);
    let from = w.resource::<Tut>().taunt_from;
    let over = from == 0 || now >= from + TAUNT_MS || fight::active(w) || !active(w);
    if over {
        let old = std::mem::take(&mut w.resource_mut::<Tut>().thieves);
        for e in old {
            w.despawn(e);
        }
        if from > 0 && now >= from + TAUNT_MS {
            w.resource_mut::<Tut>().taunt_from = 0;
        }
        return;
    }
    w.busy("tour taunt");
    let aim = w
        .resource::<Town>()
        .buildings
        .iter()
        .find(|b| b.kind == Kind::Cannon)
        .map(|b| (b.x as f32 + 1.5, b.z as f32 + 1.5))
        .unwrap_or((BALLISTA_SPOT.0 as f32 + 1.5, BALLISTA_SPOT.1 as f32 + 1.5));
    let (model, scale, [idle, run, ..]) = fight::troop_look(Troop::Looter);
    let half = GRID as f32 / 2.0;
    let (had, was) = {
        let t = w.resource::<Tut>();
        (t.thieves.clone(), t.running.clone())
    };
    let mut ents = Vec::new();
    let mut running = Vec::new();
    for i in 0..3 {
        let (x, z, yaw, moving) = thief_at(i, now - from, aim);
        let mut t = Transform::at(x - half, 0.0, z - half).with_scale(scale);
        t.rotation = Quat::from_rotation_y(yaw);
        let clip = if moving { Animation::play(run) } else { Animation::play(idle) };
        let e = match had.get(i) {
            Some(&e) if w.get::<Transform>(e).is_some() => {
                if let Some(mut tr) = w.get_mut::<Transform>(e) {
                    *tr = t;
                }
                if was.get(i).copied() != Some(moving) {
                    w.insert(e, clip);
                }
                e
            }
            _ => w.spawn((t, Mesh::asset(model), clip)),
        };
        ents.push(e);
        running.push(moving);
    }
    let mut t = w.resource_mut::<Tut>();
    t.thieves = ents;
    t.running = running;
}
