//! Battles against computer camps. Pure rules with whole-number maths, so the
//! same drops always give the same fight and tests can replay it. Positions
//! are in thousandths of a tile; time is in ticks of the village's 30 Hz.

use crate::economy::{Kind, Town, Troop, GRID, TROOPS, V7_SHIFT};
use exact_game::*;

/// Ticks per second (the village's HZ).
pub const TPS: u32 = 30;
/// A battle lasts three minutes (Clash), after up to 30 s of scouting: the
/// clock starts at the first drop, or when the scouting time runs out.
pub const BATTLE_TICKS: u32 = 180 * TPS;
pub const SCOUT_TICKS: u32 = 30 * TPS;
/// Hit points and damage are kept in tenths (Clash's Cannon does 5.6 a shot).
pub const HP: i32 = 10;
/// A thousandth of a tile.
pub const MILLI: i64 = 1000;

/// One building in a camp's layout: kind, level, top-left tile, loot held.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub kind: Kind,
    pub level: u8,
    pub x: i32,
    pub z: i32,
    pub gold: u32,
    pub elixir: u32,
}

/// Camps were laid out on the 30-tile map: `V7_SHIFT` keeps them centred on 44.
const fn p(kind: Kind, level: u8, x: i32, z: i32, gold: u32, elixir: u32) -> Plan {
    Plan { kind, level, x: x + V7_SHIFT, z: z + V7_SHIFT, gold, elixir }
}

/// The campaign: four rival strongholds to raid, easiest first. A camp is the
/// same list of placed buildings a player's village becomes (`plans_from_town`),
/// so raiding another player later is the same battle.
pub const CAMPS: [(&str, &[Plan]); 4] = [
    (
        "Bandit Camp",
        &[
            p(Kind::TownHall, 1, 13, 13, 100, 100),
            p(Kind::GoldMine, 1, 8, 13, 150, 0),
            p(Kind::ElixirCollector, 1, 19, 13, 0, 150),
            p(Kind::GoldStorage, 1, 13, 8, 200, 0),
            p(Kind::ElixirStorage, 1, 13, 19, 0, 200),
        ],
    ),
    (
        "Raider Outpost",
        &[
            p(Kind::TownHall, 1, 13, 13, 150, 150),
            p(Kind::Cannon, 1, 13, 9, 0, 0),
            p(Kind::GoldMine, 1, 8, 12, 200, 0),
            p(Kind::ElixirCollector, 1, 19, 12, 0, 200),
            p(Kind::GoldStorage, 1, 9, 17, 300, 0),
            p(Kind::ElixirStorage, 1, 18, 17, 0, 300),
        ],
    ),
    (
        "Rebel Fort",
        &[
            p(Kind::TownHall, 2, 13, 13, 200, 200),
            p(Kind::Cannon, 1, 9, 9, 0, 0),
            p(Kind::Cannon, 1, 18, 18, 0, 0),
            p(Kind::ArcherTower, 1, 18, 9, 0, 0),
            p(Kind::GoldStorage, 2, 9, 18, 500, 0),
            p(Kind::ElixirStorage, 2, 13, 18, 0, 500),
            p(Kind::GoldMine, 2, 5, 13, 250, 0),
            p(Kind::ElixirCollector, 2, 22, 13, 0, 250),
        ],
    ),
    (
        "Warlord's Citadel",
        &[
            p(Kind::TownHall, 3, 13, 13, 300, 300),
            p(Kind::Cannon, 2, 9, 9, 0, 0),
            p(Kind::Cannon, 2, 18, 9, 0, 0),
            p(Kind::ArcherTower, 2, 9, 18, 0, 0),
            p(Kind::ArcherTower, 2, 18, 18, 0, 0),
            p(Kind::GoldStorage, 3, 13, 9, 800, 0),
            p(Kind::ElixirStorage, 3, 13, 18, 0, 800),
            p(Kind::GoldMine, 2, 5, 13, 300, 0),
            p(Kind::ElixirCollector, 2, 22, 13, 0, 300),
        ],
    ),
];

/// Clash's single-player (goblin) levels 1-31: (Gold, Elixir) each pays
/// (CLASH-NUMBERS-ECONOMY.md section 12, -COMBAT.md section 8).
pub const GOBLIN_LOOT: [(u32, u32); 31] = [
    (500, 500), (500, 500), (1500, 1500), (2500, 2500), (3000, 3000), (4000, 4000), (5000, 5000),
    (8000, 4000), (8000, 8000), (8000, 12000), (10000, 14000), (20000, 10000), (14000, 14000),
    (20000, 10000), (16000, 16000), (17000, 17000), (16000, 20000), (24000, 14000), (20000, 20000),
    (15000, 30000), (24000, 24000), (25000, 25000), (30000, 30000), (35000, 35000), (40000, 40000),
    (45000, 45000), (20000, 80000), (60000, 60000), (70000, 70000), (150000, 2000), (80000, 80000),
];
/// The first goblin level for a Town Hall 1 to 8 player: camp `i` at Keep
/// `k` pays goblin level `GOBLIN_FIRST[k - 1] + i` (Keep 8 has no goblin
/// numbers of its own here, so it reuses the last four).
pub const GOBLIN_FIRST: [usize; 8] = [1, 3, 4, 7, 12, 19, 27, 28];

/// What camp `camp` pays in all (Gold, Elixir) to a raider at Keep `keep`.
pub fn camp_loot(camp: usize, keep: u8) -> (u32, u32) {
    let first = GOBLIN_FIRST[usize::from(keep.clamp(1, 8)) - 1];
    GOBLIN_LOOT[(first + camp - 1).min(GOBLIN_LOOT.len() - 1)]
}

/// Clash's building hit points by level (from 1).
const KEEP_HP: [i32; 8] = [400, 800, 1600, 2000, 2400, 2800, 3300, 3900];
const MINE_HP: [i32; 12] = [75, 150, 300, 400, 500, 550, 600, 660, 720, 780, 860, 960];
const STORE_HP: [i32; 11] = [150, 300, 450, 600, 800, 1000, 1250, 1500, 1700, 1900, 2100];
const BARRACKS_HP: [i32; 10] = [100, 200, 250, 300, 360, 420, 500, 575, 650, 730];
const CAMP_HP: [i32; 6] = [100, 150, 200, 250, 300, 330];
const CANNON_HP: [i32; 10] = [300, 360, 420, 500, 600, 660, 730, 800, 880, 960];
const TOWER_HP: [i32; 10] = [380, 420, 460, 500, 540, 580, 630, 690, 750, 810];
/// Damage per shot in tenths, by level.
const CANNON_SHOT: [i32; 10] = [56, 80, 104, 136, 184, 240, 320, 384, 448, 512];
const TOWER_SHOT: [i32; 10] = [55, 75, 95, 125, 150, 175, 210, 240, 280, 315];
/// Troops by level 1-5 (Laboratory research, not built yet: every troop is
/// level 1 for now): hit points and damage per hit, whole units.
const SPEAR_HP: [i32; 5] = [45, 54, 65, 85, 105];
const SPEAR_HIT: [i32; 5] = [9, 12, 15, 18, 23];
const BOW_HP: [i32; 5] = [22, 26, 29, 33, 40];
const BOW_HIT: [i32; 5] = [8, 10, 13, 16, 20];
const LANCE_HP: [i32; 5] = [400, 500, 600, 700, 900];
const LANCE_HIT: [i32; 5] = [24, 30, 40, 48, 62];

fn at_level<const N: usize>(table: &[i32; N], level: u8) -> i32 {
    table[usize::from(level.clamp(1, N as u8)) - 1]
}

/// Hit points (in tenths) a building of `kind` starts a battle with at `level`.
pub fn building_hp(kind: Kind, level: u8) -> i32 {
    HP * match kind {
        Kind::TownHall => at_level(&KEEP_HP, level),
        Kind::GoldMine | Kind::ElixirCollector => at_level(&MINE_HP, level),
        Kind::GoldStorage | Kind::ElixirStorage => at_level(&STORE_HP, level),
        Kind::Barracks => at_level(&BARRACKS_HP, level),
        Kind::ArmyCamp => at_level(&CAMP_HP, level),
        Kind::BuilderHut => 250,
        Kind::Cannon => at_level(&CANNON_HP, level),
        Kind::ArcherTower => at_level(&TOWER_HP, level),
    }
}

/// Campaign camp `camp` as a raider with Keep level `keep` meets it: every
/// building `keep - 1` levels above its plan (up to what that Keep allows),
/// and Clash's goblin-level loot (`camp_loot`) shared over its buildings in
/// the plan's proportions.
pub fn camp_plan(camp: usize, keep: u8) -> Vec<Plan> {
    let keep = keep.clamp(1, 8);
    let up = keep - 1;
    let camp = camp.min(CAMPS.len() - 1);
    let plan = CAMPS[camp].1;
    let (gold, elixir) = camp_loot(camp, keep);
    let share = |total: u32, weights: Vec<u32>| -> Vec<u32> {
        let sum: u32 = weights.iter().sum();
        let mut out: Vec<u32> = weights.iter().map(|&w| if sum == 0 { 0 } else { total * w / sum }).collect();
        // The rounding remainder goes to the last building that has a share.
        if let Some(last) = weights.iter().rposition(|&w| w > 0) {
            out[last] += total - out.iter().sum::<u32>();
        }
        out
    };
    let golds = share(gold, plan.iter().map(|p| p.gold).collect());
    let elixirs = share(elixir, plan.iter().map(|p| p.elixir).collect());
    plan.iter()
        .enumerate()
        .map(|(i, p)| Plan {
            level: (p.level + up).min(p.kind.max_level_at(keep).max(p.level)),
            gold: golds[i],
            elixir: elixirs[i],
            ..*p
        })
        .collect()
}

/// A defense's (range from its centre in milli-tiles, damage per shot in
/// tenths, ticks between shots): Clash's Cannon 9 tiles every 0.8 s and
/// Archer Tower 10 tiles every 0.5 s, both ground (we have no fliers yet).
pub fn defense(kind: Kind, level: u8) -> Option<(i64, i32, u32)> {
    match kind {
        Kind::Cannon => Some((9 * MILLI, at_level(&CANNON_SHOT, level), TPS * 8 / 10)),
        Kind::ArcherTower => Some((10 * MILLI, at_level(&TOWER_SHOT, level), TPS / 2)),
        _ => None,
    }
}

/// A troop's (hit points, damage per hit, ticks between hits, milli-tiles per tick, reach in milli-tiles) at level 1.
pub fn stats(t: Troop) -> (i32, i32, u32, i64, i64) {
    troop_stats(t, 1)
}

/// A troop's stats at troop `level` (Clash's tables; hit points and damage
/// in tenths). Speed: Barbarian 2.2, Archer 3.0, Giant 1.5 tiles a second;
/// range 0.4, 3.5 and 1 tile; a hit every 1, 1 and 2 seconds.
pub fn troop_stats(t: Troop, level: u8) -> (i32, i32, u32, i64, i64) {
    let (hp, damage, every, per_sec, reach) = match t {
        Troop::Fighter => (at_level(&SPEAR_HP, level), at_level(&SPEAR_HIT, level), TPS, 2200, 400),
        Troop::Archer => (at_level(&BOW_HP, level), at_level(&BOW_HIT, level), TPS, 3000, 3500),
        Troop::Brute => (at_level(&LANCE_HP, level), at_level(&LANCE_HIT, level), 2 * TPS, 1500, 1000),
    };
    (hp * HP, damage * HP, every, per_sec / i64::from(TPS), reach)
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Target {
    pub kind: Kind,
    pub level: u8,
    pub x: i32,
    pub z: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: u32,
    pub elixir: u32,
    /// Looted on an earlier raid: gives nothing this time.
    pub spent: bool,
    pub cooldown: u32,
    /// The troop (unit index + 1; 0 = none) a defense keeps shooting until it
    /// dies or walks out of range.
    pub aim: u32,
}

impl Target {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    /// The footprint's centre in milli-tiles.
    pub fn centre(&self) -> (i64, i64) {
        let half = i64::from(self.kind.size()) * MILLI / 2;
        (i64::from(self.x) * MILLI + half, i64::from(self.z) * MILLI + half)
    }
    /// Half the footprint, in milli-tiles: troops reach the edge, not the middle.
    pub fn half(&self) -> i64 {
        i64::from(self.kind.size()) * MILLI / 2
    }
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Unit {
    pub troop: Troop,
    pub x: i64,
    pub z: i64,
    pub hp: i32,
    /// Index into the battle's targets.
    pub target: Option<u32>,
    pub cooldown: u32,
}

impl Unit {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
}

/// A ranged hit landed this tick, for drawing only (an arrow or a cannonball
/// flying from `from` to `to`, in milli-tiles). Nothing reads it back: hits
/// and their timing are decided in `step` exactly as without it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Shot {
    pub from_x: i64,
    pub from_z: i64,
    pub to_x: i64,
    pub to_z: i64,
    /// A cannonball (heavy, slow) rather than an arrow.
    pub ball: bool,
}

/// Reach beyond which a troop's hit is a shot, not a swing (milli-tiles).
pub const MELEE_REACH: i64 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Time,
    Wiped,
    Destroyed,
    Surrender,
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Battle {
    pub camp: u32,
    pub targets: Vec<Target>,
    pub units: Vec<Unit>,
    pub tick: u32,
    /// Troops still to drop, per `TROOPS` index.
    pub reserve: Vec<u32>,
    pub gold: u32,
    pub elixir: u32,
    pub over: bool,
    pub deployed: u32,
    /// The attacker's troop level (their Barracks level); 0 counts as 1.
    pub troop_level: u8,
    /// Ranged hits of the last tick, for drawing (cleared every step).
    pub shots: Vec<Shot>,
    /// Ticks spent scouting before the first drop (up to `SCOUT_TICKS`).
    pub scout: u32,
}

/// Distance squared, in milli-tiles squared.
fn d2(ax: i64, az: i64, bx: i64, bz: i64) -> i64 {
    (ax - bx) * (ax - bx) + (az - bz) * (az - bz)
}

impl Battle {
    /// A battle at camp `camp` with `reserve` troops to drop. `looted` marks
    /// buildings (by index in the camp plan) already looted on earlier raids.
    pub fn new(camp: usize, reserve: Vec<u32>, looted: u32) -> Battle {
        Battle::camp(camp, 1, 1, reserve, looted)
    }

    /// A raid on camp `camp` by a player at Keep level `keep` with troop level `troop_level`.
    pub fn camp(camp: usize, keep: u8, troop_level: u8, reserve: Vec<u32>, looted: u32) -> Battle {
        let plan = camp_plan(camp, keep);
        let camp = camp.min(CAMPS.len() - 1) as u32;
        Battle { camp, troop_level, ..Battle::on(&plan, reserve, looted) }
    }

    /// A battle against any layout (a campaign camp or a player's village).
    pub fn on(plan: &[Plan], reserve: Vec<u32>, looted: u32) -> Battle {
        let targets = plan
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let hp = building_hp(b.kind, b.level);
                Target {
                    kind: b.kind,
                    level: b.level,
                    x: b.x,
                    z: b.z,
                    hp,
                    max_hp: hp,
                    gold: b.gold,
                    elixir: b.elixir,
                    spent: looted & (1 << i) != 0,
                    cooldown: 0,
                    aim: 0,
                }
            })
            .collect();
        Battle { targets, reserve, troop_level: 1, ..Battle::default() }
    }

    /// Still scouting: nothing dropped and the 30 s not run out.
    pub fn scouting(&self) -> bool {
        self.deployed == 0 && self.scout < SCOUT_TICKS
    }
    /// Ticks left on the clock shown: scouting time first, then the battle's.
    pub fn ticks_left(&self) -> u32 {
        if self.scouting() {
            SCOUT_TICKS - self.scout
        } else {
            BATTLE_TICKS.saturating_sub(self.tick)
        }
    }
    pub fn destroyed(&self) -> usize {
        self.targets.iter().filter(|t| !t.alive()).count()
    }
    /// Destruction, 0 to 100, by buildings destroyed (the Town Hall counts),
    /// rounded up like Clash.
    pub fn percent(&self) -> u32 {
        (self.destroyed() * 100).div_ceil(self.targets.len().max(1)) as u32
    }
    pub fn town_hall_down(&self) -> bool {
        self.targets.iter().any(|t| t.kind == Kind::TownHall && !t.alive())
    }
    pub fn stars(&self) -> u8 {
        let pct = self.percent();
        let all = self.destroyed() == self.targets.len();
        u8::from(pct >= 50) + u8::from(self.town_hall_down()) + u8::from(all)
    }
    /// Buildings looted in this battle, as a bitmask by plan index.
    pub fn looted_now(&self) -> u32 {
        self.targets
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.alive() && !t.spent)
            .fold(0, |m, (i, _)| m | (1 << i))
    }

    /// Why a troop can't be dropped on tile (x, z): off the map or inside the
    /// red border (one tile around any building).
    pub fn can_deploy(&self, t: Troop, x: i32, z: i32) -> Result<(), String> {
        if self.over {
            return Err("The battle is over".into());
        }
        if !(0..GRID).contains(&x) || !(0..GRID).contains(&z) {
            return Err("Off the map".into());
        }
        if self.reserve.get(t.index()).copied().unwrap_or(0) == 0 {
            return Err(format!("No {} left", t.plural()));
        }
        let blocked = self.targets.iter().any(|b| {
            let s = b.kind.size();
            x >= b.x - 1 && x < b.x + s + 1 && z >= b.z - 1 && z < b.z + s + 1
        });
        if blocked {
            return Err("Too close: drop outside the red border".into());
        }
        Ok(())
    }

    /// Drops one troop on tile (x, z). Each drop lands a little apart from
    /// the last so a crowd doesn't walk as one blob.
    pub fn deploy(&mut self, t: Troop, x: i32, z: i32) -> Result<(), String> {
        self.can_deploy(t, x, z)?;
        self.reserve[t.index()] -= 1;
        let n = i64::from(self.deployed);
        let (dx, dz) = ((n % 5 - 2) * 150, (n / 5 % 5 - 2) * 150);
        let (hp, ..) = troop_stats(t, self.troop_level);
        self.units.push(Unit {
            troop: t,
            x: i64::from(x) * MILLI + MILLI / 2 + dx,
            z: i64::from(z) * MILLI + MILLI / 2 + dz,
            hp,
            target: None,
            cooldown: 0,
        });
        self.deployed += 1;
        Ok(())
    }

    /// The nearest living building this troop wants.
    fn pick(&self, u: &Unit) -> Option<usize> {
        let wants_defense = u.troop == Troop::Brute
            && self.targets.iter().any(|t| t.alive() && t.kind.is_defense());
        self.targets
            .iter()
            .enumerate()
            .filter(|(_, t)| t.alive() && (!wants_defense || t.kind.is_defense()))
            .min_by_key(|(i, t)| {
                let (cx, cz) = t.centre();
                (d2(u.x, u.z, cx, cz), *i)
            })
            .map(|(i, _)| i)
    }

    /// One tick: troops pick, walk and hit; defenses shoot; then check the end.
    pub fn step(&mut self) -> Option<End> {
        if self.over {
            return None;
        }
        self.shots.clear();
        if self.scouting() {
            self.scout += 1;
            return None;
        }
        self.tick += 1;
        // Troops.
        for i in 0..self.units.len() {
            if !self.units[i].alive() {
                continue;
            }
            let still = self.units[i].target.map(|t| t as usize).filter(|&t| self.targets[t].alive());
            let target = match still {
                Some(t) => Some(t),
                None => self.pick(&self.units[i]),
            };
            self.units[i].target = target.map(|t| t as u32);
            let Some(ti) = target else { continue };
            let (_, damage, every, speed, reach) = troop_stats(self.units[i].troop, self.troop_level);
            let (cx, cz) = self.targets[ti].centre();
            let ranged = reach > MELEE_REACH;
            let reach = reach + self.targets[ti].half();
            let u = &mut self.units[i];
            let dist = d2(u.x, u.z, cx, cz).isqrt().max(1);
            if dist > reach {
                let step = speed.min(dist - reach);
                let (mx, mz) = ((cx - u.x) * step / dist, (cz - u.z) * step / dist);
                // Whole-number rounding can leave the last sliver as no move at
                // all; then it is close enough to swing.
                if mx != 0 || mz != 0 {
                    u.x += mx;
                    u.z += mz;
                    u.cooldown = u.cooldown.saturating_sub(1);
                    continue;
                }
            }
            if u.cooldown > 0 {
                u.cooldown -= 1;
                continue;
            }
            u.cooldown = every;
            if ranged {
                self.shots.push(Shot { from_x: u.x, from_z: u.z, to_x: cx, to_z: cz, ball: false });
            }
            let b = &mut self.targets[ti];
            b.hp = (b.hp - damage).max(0);
            if !b.alive() && !b.spent {
                self.gold += b.gold;
                self.elixir += b.elixir;
            }
        }
        // Defenses.
        for bi in 0..self.targets.len() {
            let b = &self.targets[bi];
            if !b.alive() {
                continue;
            }
            let Some((range, damage, every)) = defense(b.kind, b.level) else { continue };
            if b.cooldown > 0 {
                self.targets[bi].cooldown -= 1;
                continue;
            }
            let (cx, cz, aimed, ball) = (b.centre().0, b.centre().1, b.aim, b.kind == Kind::Cannon);
            let in_range = |u: &Unit| u.alive() && d2(u.x, u.z, cx, cz) <= range * range;
            // Keep shooting the same troop while it lives and stays in range.
            let locked = (aimed as usize).checked_sub(1).filter(|&i| self.units.get(i).is_some_and(in_range));
            let aim = locked.or_else(|| {
                self.units
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| in_range(u))
                    .min_by_key(|(i, u)| (d2(u.x, u.z, cx, cz), *i))
                    .map(|(i, _)| i)
            });
            self.targets[bi].aim = aim.map_or(0, |i| i as u32 + 1);
            if let Some(ui) = aim {
                let u = &mut self.units[ui];
                u.hp = (u.hp - damage).max(0);
                let shot = Shot { from_x: cx, from_z: cz, to_x: u.x, to_z: u.z, ball };
                self.shots.push(shot);
                self.targets[bi].cooldown = every;
            }
        }
        self.check_end()
    }

    fn check_end(&mut self) -> Option<End> {
        let end = if self.destroyed() == self.targets.len() {
            Some(End::Destroyed)
        } else if self.tick >= BATTLE_TICKS {
            Some(End::Time)
        } else if self.deployed > 0
            && self.units.iter().all(|u| !u.alive())
            && self.reserve.iter().all(|&n| n == 0)
        {
            Some(End::Wiped)
        } else {
            None
        };
        if end.is_some() {
            self.over = true;
        }
        end
    }

    pub fn surrender(&mut self) {
        self.over = true;
    }

    /// Troops of each kind still standing (they don't come home: used up).
    pub fn alive(&self, t: Troop) -> u32 {
        self.units.iter().filter(|u| u.troop == t && u.alive()).count() as u32
    }
}

/// A player's village as a camp to raid: every finished building where it
/// stands. A fifth of what sits in storage (shared across its storages) and
/// what waits in each mine or collector is up for grabs.
pub fn plans_from_town(town: &Town) -> Vec<Plan> {
    let gold_stores = town.buildings.iter().filter(|b| b.kind == Kind::GoldStorage && b.level > 0).count() as u32;
    let elixir_stores = town.buildings.iter().filter(|b| b.kind == Kind::ElixirStorage && b.level > 0).count() as u32;
    town.buildings
        .iter()
        .filter(|b| b.level > 0)
        .map(|b| {
            let (gold, elixir) = match b.kind {
                Kind::GoldStorage => (town.gold / 5 / gold_stores.max(1), 0),
                Kind::ElixirStorage => (0, town.elixir / 5 / elixir_stores.max(1)),
                Kind::GoldMine => ((b.banked_milli / 1000) as u32 / 2, 0),
                Kind::ElixirCollector => (0, (b.banked_milli / 1000) as u32 / 2),
                _ => (0, 0),
            };
            Plan { kind: b.kind, level: b.level, x: b.x, z: b.z, gold, elixir }
        })
        .collect()
}

/// Sanity: the battle knows every troop kind the army has.
const _: () = assert!(TROOPS.len() == 3 && CAMPS.len() == crate::economy::CAMP_COUNT);
