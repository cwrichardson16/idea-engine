//! Base edit mode and saved layouts (BASE-EDIT-PLAN.md; Clash's Layout Editor
//! is the reference). A `Plan` is the village being rearranged: a spot or
//! "in storage" (the tray) for every building it owns. Moving is free and
//! instant; only x and z ever change. A `Layout` is a saved arrangement in
//! one of `LAYOUT_SLOTS` slots: (id, x, z) per building it places.
use crate::host::*;

use crate::basegen::{self, Template};
use crate::economy::{Kind, Town, GRID, KINDS, MAX_LEVEL};

/// How many layout slots a village has (Clash's first three).
pub const LAYOUT_SLOTS: usize = 3;
/// A layout's name: letters, digits and spaces, at most this many.
pub const NAME_MAX: usize = 16;
/// How many steps Undo remembers.
pub const UNDO_MAX: usize = 64;
/// The most walls "place a row" lays at once.
pub const ROW_MAX: usize = 10;

/// The most buildings a village can own (every kind at its top count): no
/// real layout places more (the server flags one that does).
pub fn spots_max() -> usize {
    KINDS.iter().map(|k| k.max_count(MAX_LEVEL)).sum()
}

/// A saved arrangement: its name and where each building it places stands.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Layout {
    pub name: String,
    pub spots: Vec<(u32, i32, i32)>,
}

/// A name as kept: letters, digits and single spaces, trimmed, at most `NAME_MAX`.
pub fn clean_name(s: &str) -> String {
    let kept: String = s.chars().map(|c| if c == '_' { ' ' } else { c }).filter(|c| c.is_ascii_alphanumeric() || *c == ' ').collect();
    let words: Vec<&str> = kept.split_whitespace().collect();
    let mut out = words.join(" ");
    out.truncate(NAME_MAX);
    out.trim_end().to_string()
}

impl Layout {
    /// The live base's places, under `name`.
    pub fn of(town: &Town, name: &str) -> Layout {
        Layout { name: clean_name(name), spots: town.buildings.iter().map(|b| (b.id, b.x, b.z)).collect() }
    }
    pub fn is_empty(&self) -> bool {
        self.spots.is_empty()
    }
    /// Buildings the village owns now that this layout doesn't place.
    pub fn missing(&self, town: &Town) -> usize {
        town.buildings.iter().filter(|b| !self.spots.iter().any(|s| s.0 == b.id)).count()
    }
    /// `name:id.x.z,id.x.z,...` (a space in the name is kept as `_`).
    pub fn encode(&self) -> String {
        if self.name.is_empty() && self.spots.is_empty() {
            return String::new();
        }
        let spots: Vec<String> = self.spots.iter().map(|(id, x, z)| format!("{id}.{x}.{z}")).collect();
        format!("{}:{}", self.name.replace(' ', "_"), spots.join(","))
    }
    /// Reads `encode`'s text leniently: a spot that isn't three numbers is
    /// dropped and the name is cleaned (a layout never makes a village unreadable).
    pub fn decode(text: &str) -> Layout {
        let (name, list) = text.split_once(':').unwrap_or((text, ""));
        let spots = list
            .split(',')
            .filter_map(|s| {
                let mut f = s.split('.');
                let id = f.next()?.parse::<u32>().ok()?;
                let x = f.next()?.parse::<i32>().ok()?;
                let z = f.next()?.parse::<i32>().ok()?;
                f.next().is_none().then_some((id, x, z))
            })
            .collect();
        Layout { name: clean_name(name), spots }
    }
    /// Drops what play can't make: spots for buildings the village doesn't
    /// own, a second spot for one building, spots off the map, and spots
    /// that overlap one kept before them.
    pub fn clean(&mut self, town: &Town) {
        let mut kept: Vec<(u32, Kind, i32, i32)> = Vec::new();
        for &(id, x, z) in &self.spots {
            let Some(b) = town.get(id) else { continue };
            let s = b.kind.size();
            let on_map = (0..=GRID - s).contains(&x) && (0..=GRID - s).contains(&z);
            let twice = kept.iter().any(|k| k.0 == id);
            let over = kept.iter().any(|&(_, k, kx, kz)| overlap((b.kind, x, z), (k, kx, kz)));
            if on_map && !twice && !over {
                kept.push((id, b.kind, x, z));
            }
        }
        self.spots = kept.into_iter().map(|(id, _, x, z)| (id, x, z)).collect();
        self.name = clean_name(&self.name);
    }
}

/// The slots as one save section: exactly `LAYOUT_SLOTS` entries, `;` between.
pub fn encode_slots(slots: &[Layout]) -> String {
    (0..LAYOUT_SLOTS).map(|i| slots.get(i).map(Layout::encode).unwrap_or_default()).collect::<Vec<_>>().join(";")
}

/// The save section back as `LAYOUT_SLOTS` slots (any past the last are dropped).
pub fn decode_slots(text: &str) -> [Layout; LAYOUT_SLOTS] {
    let mut out: [Layout; LAYOUT_SLOTS] = Default::default();
    for (i, part) in text.split(';').take(LAYOUT_SLOTS).enumerate() {
        out[i] = Layout::decode(part);
    }
    out
}

fn overlap(a: (Kind, i32, i32), b: (Kind, i32, i32)) -> bool {
    let (sa, sb) = (a.0.size(), b.0.size());
    a.1 < b.1 + sb && b.1 < a.1 + sa && a.2 < b.2 + sb && b.2 < a.2 + sa
}

/// What an edit session changes: the home base or a layout slot (0-based).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
pub enum Target {
    #[default]
    Home,
    Slot(u32),
}

/// One building in a plan: where it stands, or None while in storage.
#[derive(Clone, Debug, PartialEq, Data)]
pub struct Piece {
    pub id: u32,
    pub kind: Kind,
    pub level: u8,
    pub at: Option<(i32, i32)>,
}

impl Default for Piece {
    fn default() -> Piece {
        Piece { id: 0, kind: Kind::TownHall, level: 0, at: None }
    }
}

/// The village being rearranged (edit mode).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Plan {
    pub target: Target,
    /// Every building the village owns, in the village's order.
    pub pieces: Vec<Piece>,
    /// Each step's places before it, newest last.
    pub undo: Vec<Vec<Option<(i32, i32)>>>,
    /// The piece tapped (0: none).
    pub selected: u32,
    /// The last wall taken out of storage and the way its line runs, so the
    /// next one goes beyond it (Clash: walls follow on).
    pub chain: Option<(u32, (i32, i32))>,
}

/// The four ways a wall line can run, the first tried first.
const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

impl Plan {
    /// The home base as it stands.
    pub fn home(town: &Town) -> Plan {
        let pieces = town.buildings.iter().map(|b| Piece { id: b.id, kind: b.kind, level: b.level, at: Some((b.x, b.z)) }).collect();
        Plan { pieces, ..Plan::default() }
    }

    /// A layout's places for today's village, for `target`: a building it
    /// doesn't place (bought since) waits in storage, and so does one whose
    /// spot is no longer valid.
    pub fn from_layout(town: &Town, layout: &Layout, target: Target) -> Plan {
        let mut plan = Plan { target, ..Plan::default() };
        for b in &town.buildings {
            plan.pieces.push(Piece { id: b.id, kind: b.kind, level: b.level, at: None });
        }
        for &(id, x, z) in &layout.spots {
            if plan.fits(id, x, z).is_ok() {
                if let Some(p) = plan.pieces.iter_mut().find(|p| p.id == id && p.at.is_none()) {
                    p.at = Some((x, z));
                }
            }
        }
        plan
    }

    pub fn piece(&self, id: u32) -> Option<&Piece> {
        self.pieces.iter().find(|p| p.id == id)
    }

    /// The placed piece covering tile (x, z).
    pub fn at(&self, x: i32, z: i32) -> Option<&Piece> {
        self.pieces.iter().find(|p| {
            p.at.is_some_and(|(px, pz)| {
                let s = p.kind.size();
                (px..px + s).contains(&x) && (pz..pz + s).contains(&z)
            })
        })
    }

    /// Why piece `id` can't stand with its top-left at (x, z): every kind
    /// follows the same rule (on the map, nothing else under it).
    pub fn fits(&self, id: u32, x: i32, z: i32) -> Result<(), String> {
        let p = self.piece(id).ok_or("No such building")?;
        let s = p.kind.size();
        if x < 0 || z < 0 || x + s > GRID || z + s > GRID {
            return Err("Off the edge".into());
        }
        let blocked = self.pieces.iter().any(|o| o.id != id && o.at.is_some_and(|(ox, oz)| overlap((p.kind, x, z), (o.kind, ox, oz))));
        if blocked {
            return Err("Something is in the way".into());
        }
        Ok(())
    }

    fn places(&self) -> Vec<Option<(i32, i32)>> {
        self.pieces.iter().map(|p| p.at).collect()
    }

    fn remember(&mut self) {
        let now = self.places();
        self.undo.push(now);
        if self.undo.len() > UNDO_MAX {
            self.undo.remove(0);
        }
    }

    fn set(&mut self, id: u32, at: Option<(i32, i32)>) {
        if let Some(p) = self.pieces.iter_mut().find(|p| p.id == id) {
            p.at = at;
        }
    }

    /// Puts piece `id` (on the map or from storage) at (x, z). Refused, nothing changes.
    pub fn put(&mut self, id: u32, x: i32, z: i32) -> Result<(), String> {
        self.fits(id, x, z)?;
        if self.piece(id).and_then(|p| p.at) == Some((x, z)) {
            return Ok(());
        }
        self.remember();
        self.set(id, Some((x, z)));
        Ok(())
    }

    /// Sends piece `id` to storage.
    pub fn store(&mut self, id: u32) -> Result<(), String> {
        let p = self.piece(id).ok_or("No such building")?;
        if p.at.is_none() {
            return Ok(());
        }
        self.remember();
        self.set(id, None);
        if self.selected == id {
            self.selected = 0;
        }
        if self.chain.is_some_and(|c| c.0 == id) {
            self.chain = None;
        }
        Ok(())
    }

    /// Remove all: everything to storage (one Undo brings it all back).
    pub fn store_all(&mut self) {
        if self.pieces.iter().all(|p| p.at.is_none()) {
            return;
        }
        self.remember();
        for p in &mut self.pieces {
            p.at = None;
        }
        self.selected = 0;
        self.chain = None;
    }

    /// Steps back one change; false when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(before) = self.undo.pop() else { return false };
        for (p, at) in self.pieces.iter_mut().zip(before) {
            p.at = at;
        }
        if self.piece(self.selected).is_none_or(|p| p.at.is_none()) {
            self.selected = 0;
        }
        self.chain = None;
        true
    }

    pub fn tray(&self) -> impl Iterator<Item = &Piece> {
        self.pieces.iter().filter(|p| p.at.is_none())
    }
    pub fn tray_count(&self) -> usize {
        self.tray().count()
    }
    pub fn placed(&self) -> usize {
        self.pieces.len() - self.tray_count()
    }
    /// Every building placed: the only time Save works.
    pub fn complete(&self) -> bool {
        self.tray_count() == 0
    }
    pub fn dirty(&self) -> bool {
        !self.undo.is_empty()
    }

    /// The free spot for a `kind` nearest the middle, a tile of path round it
    /// when there is room, else anywhere it fits.
    fn free_spot(&self, id: u32, kind: Kind) -> Option<(i32, i32)> {
        let s = kind.size();
        let mid = (GRID - s) / 2;
        let mut spots: Vec<(i32, i32)> = (0..=GRID - s).flat_map(|z| (0..=GRID - s).map(move |x| (x, z))).collect();
        spots.sort_by_key(|&(x, z)| ((x - mid).abs().max((z - mid).abs()), z, x));
        let roomy = |x: i32, z: i32| {
            !self.pieces.iter().any(|o| {
                o.id != id
                    && o.at.is_some_and(|(ox, oz)| {
                        let os = o.kind.size();
                        x < ox + os + 1 && ox < x + s + 1 && z < oz + os + 1 && oz < z + s + 1
                    })
            })
        };
        spots.iter().copied().find(|&(x, z)| roomy(x, z)).or_else(|| spots.into_iter().find(|&(x, z)| self.fits(id, x, z).is_ok()))
    }

    /// Takes one `kind` at `level` out of storage onto the map (selected):
    /// a wall goes beyond the last wall taken out, carrying on its line;
    /// anything else on the free spot nearest the middle. Its id.
    pub fn take(&mut self, kind: Kind, level: u8) -> Result<u32, String> {
        let id = self.tray().find(|p| p.kind == kind && p.level == level).map(|p| p.id).ok_or("None in storage")?;
        let mut spot = None;
        if kind == Kind::Wall {
            if let Some((last, dir)) = self.chain {
                if let Some((lx, lz)) = self.piece(last).and_then(|p| p.at) {
                    let ways = std::iter::once(dir).chain(DIRS.iter().copied().filter(|d| *d != dir));
                    for (dx, dz) in ways {
                        if self.fits(id, lx + dx, lz + dz).is_ok() {
                            spot = Some(((lx + dx, lz + dz), (dx, dz)));
                            break;
                        }
                    }
                }
            }
        }
        let (at, dir) = match spot {
            Some(s) => s,
            None => (self.free_spot(id, kind).ok_or("No room on the map")?, (1, 0)),
        };
        self.put(id, at.0, at.1)?;
        self.selected = id;
        if kind == Kind::Wall {
            self.chain = Some((id, dir));
        }
        Ok(id)
    }

    /// The way and length of the longest free straight run (up to `ROW_MAX`
    /// and the walls in storage) from wall `from`: what `wall_row` lays.
    pub fn row_room(&self, from: u32) -> Option<((i32, i32), usize)> {
        let p = self.piece(from)?;
        if p.kind != Kind::Wall {
            return None;
        }
        let (x, z) = p.at?;
        let walls: Vec<u32> = self.tray().filter(|p| p.kind == Kind::Wall).map(|p| p.id).collect();
        let most = walls.len().min(ROW_MAX);
        let probe = *walls.first()?;
        let mut best: Option<((i32, i32), usize)> = None;
        for d in DIRS {
            let n = (1..=most as i32).take_while(|&i| self.fits(probe, x + d.0 * i, z + d.1 * i).is_ok()).count();
            if n > 0 && best.is_none_or(|b| n > b.1) {
                best = Some((d, n));
            }
        }
        best
    }

    /// Place a row: lays walls from storage in a straight line from wall
    /// `from`, the way with the most room (one Undo takes the row back). How many.
    pub fn wall_row(&mut self, from: u32) -> Result<usize, String> {
        let ((dx, dz), n) = self.row_room(from).ok_or("No room for a row")?;
        let (x, z) = self.piece(from).and_then(|p| p.at).ok_or("No such building")?;
        let ids: Vec<u32> = self.tray().filter(|p| p.kind == Kind::Wall).take(n).map(|p| p.id).collect();
        self.remember();
        for (i, id) in ids.iter().enumerate() {
            let k = i as i32 + 1;
            self.set(*id, Some((x + dx * k, z + dz * k)));
        }
        if let Some(&last) = ids.last() {
            self.selected = last;
            self.chain = Some((last, (dx, dz)));
        }
        Ok(ids.len())
    }

    /// Why this plan can't be saved onto `town` now: something in storage,
    /// or the village changed underneath (a building it doesn't know, or
    /// one it has that the village no longer does).
    pub fn check(&self, town: &Town) -> Result<(), String> {
        let n = self.tray_count();
        if n > 0 {
            return Err(format!("Place all first: {n} in storage"));
        }
        let same = self.pieces.len() == town.buildings.len() && town.buildings.iter().all(|b| self.piece(b.id).is_some_and(|p| p.kind == b.kind));
        if !same {
            return Err("Your village changed: edit it again".into());
        }
        for p in &self.pieces {
            let (x, z) = p.at.ok_or("Place all first")?;
            self.fits(p.id, x, z)?;
        }
        Ok(())
    }

    /// V-07: a saved layout (not the village itself) may leave pieces in storage
    /// (Clash allows partial layouts): the village must still be the same and
    /// every placed piece must fit; applying it later puts the rest in storage.
    pub fn check_partial(&self, town: &Town) -> Result<(), String> {
        let same = self.pieces.len() == town.buildings.len() && town.buildings.iter().all(|b| self.piece(b.id).is_some_and(|p| p.kind == b.kind));
        if !same {
            return Err("Your village changed: edit it again".into());
        }
        for p in &self.pieces {
            if let Some((x, z)) = p.at {
                self.fits(p.id, x, z)?;
            }
        }
        Ok(())
    }

    /// The rule Save uses: the village must place everything; a layout slot may be partial.
    pub fn check_for_save(&self, town: &Town) -> Result<(), String> {
        match self.target {
            Target::Home => self.check(town),
            Target::Slot(_) => self.check_partial(town),
        }
    }

    /// Where each building stands under this plan (placed ones only).
    pub fn spots(&self) -> Vec<(u32, i32, i32)> {
        self.pieces.iter().filter_map(|p| p.at.map(|(x, z)| (p.id, x, z))).collect()
    }

    /// Moves the home base's buildings to this plan's places. Only x and z
    /// change (levels, timers, loot and everything a battle reads stay).
    /// All or nothing.
    pub fn apply(&self, town: &mut Town) -> Result<(), String> {
        self.check(town)?;
        let mut next = town.clone();
        for b in &mut next.buildings {
            if let Some((x, z)) = self.piece(b.id).and_then(|p| p.at) {
                b.x = x;
                b.z = z;
            }
        }
        if !next.valid() {
            return Err("That layout doesn't fit".into());
        }
        town.buildings = next.buildings;
        Ok(())
    }

    /// This plan as a layout slot's places.
    pub fn to_layout(&self, name: &str) -> Layout {
        Layout { name: clean_name(name), spots: self.spots() }
    }

    /// A ready-made layout (`basegen`) for this plan's pieces in `template`'s
    /// style, varied by `seed`: a spot for every piece, each exactly once.
    /// Buildings and traps go in the plan's order; walls take the wall spots
    /// nearest the Keep first, the highest level first (each piece keeps its
    /// own level: only where it stands changes). None when the generator
    /// finds no fit (a very crowded village) or gives up.
    pub fn preset(&self, template: Template, seed: u64) -> Option<Vec<(u32, i32, i32)>> {
        let builds: Vec<&Piece> = self.pieces.iter().filter(|p| p.kind != Kind::Wall && !p.kind.is_trap()).collect();
        let traps: Vec<&Piece> = self.pieces.iter().filter(|p| p.kind.is_trap()).collect();
        let mut walls: Vec<&Piece> = self.pieces.iter().filter(|p| p.kind == Kind::Wall).collect();
        walls.sort_by_key(|p| (std::cmp::Reverse(p.level), p.id));
        let kinds: Vec<Kind> = builds.iter().map(|p| p.kind).collect();
        let trap_kinds: Vec<Kind> = traps.iter().map(|p| p.kind).collect();
        let l = basegen::layout(&kinds, walls.len(), &trap_kinds, template, seed)?;
        if l.buildings.len() != builds.len() || l.walls.len() != walls.len() || l.traps.len() != traps.len() {
            return None;
        }
        let mut out = Vec::with_capacity(self.pieces.len());
        out.extend(builds.iter().zip(&l.buildings).map(|(p, &(x, z))| (p.id, x, z)));
        out.extend(walls.iter().zip(&l.walls).map(|(p, &(x, z))| (p.id, x, z)));
        out.extend(traps.iter().zip(&l.traps).map(|(p, &(x, z))| (p.id, x, z)));
        Some(out)
    }

    /// Puts every piece at `spots` as one step (one Undo takes it back).
    /// Refused, nothing changes, unless it places every piece exactly once
    /// and nothing overlaps or leaves the map.
    pub fn arrange(&mut self, spots: &[(u32, i32, i32)]) -> Result<(), String> {
        let mut next = self.clone();
        for p in &mut next.pieces {
            p.at = None;
        }
        for &(id, x, z) in spots {
            if next.piece(id).is_none_or(|p| p.at.is_some()) {
                return Err("That layout doesn't fit".into());
            }
            next.fits(id, x, z)?;
            next.set(id, Some((x, z)));
        }
        if !next.complete() {
            return Err("That layout doesn't fit".into());
        }
        self.remember();
        for (p, q) in self.pieces.iter_mut().zip(&next.pieces) {
            p.at = q.at;
        }
        self.selected = 0;
        self.chain = None;
        Ok(())
    }
}
