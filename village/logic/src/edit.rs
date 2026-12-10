//! Edit mode in the world (BASE-EDIT-PLAN.md): the `Edit` resource holds the
//! plan being edited (layout.rs has the rules), the HUD commands that drive
//! it, and the HUD rows the page draws (the tray and the layout slots).
use exact_game::*;

use crate::basegen::{Template, TEMPLATES};
use crate::economy::{Building, Kind, Town};
use crate::layout::{clean_name, Layout, Plan, Target, LAYOUT_SLOTS};
use crate::{fight, screens, toast, Lift, Ui};

/// Edit mode: the plan in hand (None: not editing), and the ready-made
/// layouts: how many times each style was tried (the next try's seed, so a
/// second Try gives another variation; not saved) and their previews.
#[derive(Default, Resource)]
pub struct Edit {
    pub plan: Option<Plan>,
    pub tries: [u64; 4],
    pub previews: Vec<Preview>,
}

/// A ready-made layout worked out for a village: what it was worked out
/// for (each piece's id, kind and level; the style; the seed) and its spots
/// (None: no fit).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Preview {
    pub of: Vec<(u32, Kind, u8)>,
    /// The style's index in `TEMPLATES`.
    pub style: u32,
    pub seed: u64,
    pub spots: Option<Vec<(u32, i32, i32)>>,
}

/// A ready-made style's card (1 to 4): its name, whether its next try fits
/// this village, and a tiny top-down map of that try (SVG paths in a
/// `GRID`-wide box: walls, the Keep, defences, the other buildings, traps).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct PresetRow {
    pub index: u32,
    pub name: String,
    pub blurb: String,
    pub ready: bool,
    pub fits: bool,
    pub walls: String,
    pub keep: String,
    pub defenses: String,
    pub others: String,
    pub traps: String,
    /// The map's square view round the layout (tiles): left, top, side.
    pub vx: f64,
    pub vz: f64,
    pub vs: f64,
}

/// A tray card: one kind at one level, how many wait in storage.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct TrayRow {
    pub key: String,
    pub name: String,
    pub pic: String,
    pub level: u32,
    pub count: u32,
}

/// A layout slot's card (slot 1 to 3).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct LayoutRow {
    pub slot: u32,
    pub name: String,
    pub empty: bool,
    /// Buildings it places, and today's buildings it doesn't.
    pub spots: u32,
    pub missing: u32,
}

pub fn editing(w: &World) -> bool {
    w.try_resource::<Edit>().is_some_and(|e| e.plan.is_some())
}

/// The plan in hand, cloned (None: not editing).
pub fn plan(w: &World) -> Option<Plan> {
    w.try_resource::<Edit>().and_then(|e| e.plan.clone())
}

fn set_plan(w: &mut World, plan: Option<Plan>) {
    w.resource_mut::<Edit>().plan = plan;
}

/// Changes the plan in hand (nothing when not editing).
fn with_plan<T>(w: &mut World, f: impl FnOnce(&mut Plan) -> T) -> Option<T> {
    let mut e = w.resource_mut::<Edit>();
    let out = e.plan.as_mut().map(f);
    out
}

/// The village as edit mode draws it: each placed building at its planned
/// spot; those in storage are not drawn. The village itself when not editing.
pub fn drawn_buildings(w: &World) -> Vec<Building> {
    let town = w.resource::<Town>();
    match w.try_resource::<Edit>().and_then(|e| e.plan.as_ref().map(|p| p.spots())) {
        None => town.buildings.clone(),
        Some(spots) => town
            .buildings
            .iter()
            .filter_map(|b| spots.iter().find(|s| s.0 == b.id).map(|&(_, x, z)| Building { x, z, ..b.clone() }))
            .collect(),
    }
}

/// Leaves edit mode without saving (a raid starts, a village loads).
pub fn end(w: &mut World) {
    if w.try_resource::<Edit>().is_some() {
        w.resource_mut::<Edit>().plan = None;
    }
}

/// `layout try 1`..`4`: a style by its card's number.
fn style_arg(arg: &str) -> Option<usize> {
    arg.parse::<usize>().ok().filter(|n| (1..=TEMPLATES.len()).contains(n)).map(|n| n - 1)
}

/// What a ready-made layout is worked out from: the plan in hand when it
/// edits the home base, else the village as it stands.
fn preset_base(w: &World) -> Plan {
    match plan(w) {
        Some(p) if p.target == Target::Home => p,
        _ => Plan::home(&w.resource::<Town>()),
    }
}

fn signature(plan: &Plan) -> Vec<(u32, Kind, u8)> {
    plan.pieces.iter().map(|p| (p.id, p.kind, p.level)).collect()
}

/// Style `i`'s next try for `base`: from the previews when worked out
/// already, else worked out now (and kept for the card).
fn preset_for(w: &mut World, base: &Plan, i: usize) -> Option<Vec<(u32, i32, i32)>> {
    let t = TEMPLATES[i];
    let seed = w.resource::<Edit>().tries[i];
    let of = signature(base);
    let known = w.resource::<Edit>().previews.iter().find(|p| p.style == i as u32 && p.seed == seed && p.of == of).map(|p| p.spots.clone());
    if let Some(spots) = known {
        return spots;
    }
    let spots = base.preset(t, seed);
    let mut e = w.resource_mut::<Edit>();
    e.previews.retain(|p| p.style != i as u32);
    e.previews.push(Preview { of, style: i as u32, seed, spots: spots.clone() });
    spots
}

/// The Layouts window opened: each style's next try worked out for its card.
fn previews(w: &mut World) {
    let base = preset_base(w);
    for i in 0..TEMPLATES.len() {
        preset_for(w, &base, i);
    }
}

/// Try a ready-made style: the generator lays out the village's own pieces
/// and edit mode opens with that plan (one Undo goes back); nothing changes
/// until Save. Each try of a style is another variation.
fn try_preset(w: &mut World, i: usize) -> Result<(), String> {
    if plan(w).is_some_and(|p| p.target != Target::Home && p.dirty()) {
        return Err("Save or cancel your changes first".into());
    }
    let name = TEMPLATES[i].name();
    let mut base = preset_base(w);
    let spots = preset_for(w, &base, i);
    w.resource_mut::<Edit>().tries[i] += 1;
    let Some(spots) = spots else {
        return Err(format!("Your village is too crowded for {name} this time: Try again, or pick another style"));
    };
    base.arrange(&spots)?;
    start(w, base);
    toast(w, format!("{name} layout: look it over, then Save (Undo goes back)"));
    Ok(())
}

fn slot_arg(arg: &str) -> Option<usize> {
    arg.parse::<usize>().ok().filter(|n| (1..=LAYOUT_SLOTS).contains(n)).map(|n| n - 1)
}

fn default_name(i: usize) -> String {
    format!("Layout {}", i + 1)
}

fn start(w: &mut World, plan: Plan) {
    crate::clear_hands(w);
    set_plan(w, Some(plan));
}

/// `edit ...` and `layout ...` commands; false when `cmd` is neither.
pub fn command(w: &mut World, cmd: &str) -> bool {
    let mut words = cmd.split_whitespace();
    let verb = words.next().unwrap_or("");
    if verb != "edit" && verb != "layout" {
        return false;
    }
    if fight::active(w) || !w.resource::<Ui>().loaded {
        return true;
    }
    let what = words.next().unwrap_or("");
    let arg = words.next().unwrap_or("");
    let editing = editing(w);
    let result: Result<(), String> = match (verb, what) {
        ("edit", "") => {
            if !editing {
                let plan = Plan::home(&w.resource::<Town>());
                start(w, plan);
            }
            Ok(())
        }
        (_, _) if verb == "edit" && !editing => Ok(()),
        ("edit", "cancel") => {
            end(w);
            Ok(())
        }
        ("edit", "save") => save(w),
        ("edit", "undo") => {
            with_plan(w, |p| p.undo());
            Ok(())
        }
        ("edit", "clear") => {
            with_plan(w, |p| p.store_all());
            Ok(())
        }
        ("edit", "store") => with_plan(w, |p| p.store(p.selected)).unwrap_or(Ok(())),
        ("edit", "row") => with_plan(w, |p| p.wall_row(p.selected).map(|_| ())).unwrap_or(Ok(())),
        ("edit", "take") => {
            let level = words.next().and_then(|l| l.parse::<u8>().ok()).unwrap_or(0);
            match Kind::from_key(arg) {
                Some(kind) => with_plan(w, |p| p.take(kind, level).map(|_| ())).unwrap_or(Ok(())),
                None => Ok(()),
            }
        }
        ("layout", "copy") => match slot_arg(arg) {
            Some(i) => {
                let mut town = w.resource_mut::<Town>();
                let name = if town.layouts[i].name.is_empty() { default_name(i) } else { town.layouts[i].name.clone() };
                let copy = Layout::of(&town, &name);
                town.layouts[i] = copy;
                drop(town);
                toast(w, format!("Copied your village into {name}"));
                Ok(())
            }
            None => Ok(()),
        },
        ("layout", "name") => match slot_arg(arg) {
            Some(i) => {
                let rest: Vec<&str> = words.collect();
                w.resource_mut::<Town>().layouts[i].name = clean_name(&rest.join(" "));
                Ok(())
            }
            None => Ok(()),
        },
        ("layout", "edit") => match slot_arg(arg) {
            Some(_) if plan(w).is_some_and(|p| p.dirty()) => Err("Save or cancel your changes first".into()),
            Some(i) => {
                let town = w.resource::<Town>().clone();
                start(w, Plan::from_layout(&town, &town.layouts[i], Target::Slot(i as u32)));
                Ok(())
            }
            None => Ok(()),
        },
        ("layout", "presets") => {
            previews(w);
            Ok(())
        }
        ("layout", "try") => match style_arg(arg) {
            Some(i) => try_preset(w, i),
            None => Ok(()),
        },
        ("layout", "apply") => match slot_arg(arg) {
            Some(_) if plan(w).is_some_and(|p| p.dirty()) => Err("Save or cancel your changes first".into()),
            Some(i) if w.resource::<Town>().layouts[i].is_empty() => Err("That layout is empty: copy or edit it first".into()),
            Some(i) => apply(w, i),
            None => Ok(()),
        },
        _ => Ok(()),
    };
    if let Err(why) = result {
        toast(w, why);
    }
    true
}

/// Save: the plan onto the home base or into its layout slot, then out of edit mode.
fn save(w: &mut World) -> Result<(), String> {
    let Some(plan) = plan(w) else { return Ok(()) };
    match plan.target {
        Target::Home => {
            plan.apply(&mut w.resource_mut::<Town>())?;
            end(w);
            toast(w, "Village saved");
        }
        Target::Slot(i) => {
            let i = i as usize;
            plan.check_for_save(&w.resource::<Town>())?;
            let mut town = w.resource_mut::<Town>();
            let name = if town.layouts[i].name.is_empty() { default_name(i) } else { town.layouts[i].name.clone() };
            town.layouts[i] = plan.to_layout(&name);
            drop(town);
            end(w);
            toast(w, format!("{name} saved"));
        }
    }
    *w.resource_mut::<Lift>() = Lift::default();
    Ok(())
}

/// Apply slot `i` to the home base: at once when it places everything;
/// else its places come into edit mode with the buildings it lacks in
/// storage, and Save applies it once they are placed.
fn apply(w: &mut World, i: usize) -> Result<(), String> {
    let town = w.resource::<Town>().clone();
    let name = if town.layouts[i].name.is_empty() { default_name(i) } else { town.layouts[i].name.clone() };
    let plan = Plan::from_layout(&town, &town.layouts[i], Target::Home);
    if plan.complete() {
        plan.apply(&mut w.resource_mut::<Town>())?;
        let fresh = Plan::home(&w.resource::<Town>());
        start(w, fresh);
        toast(w, format!("{name} is now your village"));
    } else {
        let n = plan.tray_count();
        start(w, plan);
        let what = if n == 1 { "1 building waits".to_string() } else { format!("{n} buildings wait") };
        toast(w, format!("{name} doesn't place everything you own: {what} in storage. Place them, then Save"));
    }
    Ok(())
}

/// The HUD's edit-mode part: (editing, title, slot, tray, stored, placed,
/// can undo, dirty, why Save is greyed, selected name, walls a row lays).
pub struct EditHud {
    pub editing: bool,
    pub title: String,
    pub slot: u32,
    pub tray: Vec<TrayRow>,
    pub stored: u32,
    pub placed: u32,
    pub undo: bool,
    pub dirty: bool,
    pub reason: String,
    pub selected: String,
    pub row: u32,
    pub layouts: Vec<LayoutRow>,
    pub presets: Vec<PresetRow>,
}

/// A style's one-line description on its card.
fn blurb(t: Template) -> &'static str {
    match t {
        Template::Ring => "A walled box in a ring",
        Template::Compartments => "A wide core of walled rooms",
        Template::Diamond => "Walls in a diamond",
        Template::Vault => "The Keep in its own vault",
    }
}

/// The style cards, from the previews worked out for today's village.
fn preset_rows(w: &World) -> Vec<PresetRow> {
    let e = w.resource::<Edit>();
    let base = preset_base(w);
    let of = signature(&base);
    TEMPLATES
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let mut row = PresetRow { index: i as u32 + 1, name: t.name().into(), blurb: blurb(t).into(), ..PresetRow::default() };
            let Some(p) = e.previews.iter().find(|p| p.style == i as u32 && p.seed == e.tries[i] && p.of == of) else { return row };
            row.ready = true;
            let Some(spots) = &p.spots else { return row };
            row.fits = true;
            let (mut x0, mut z0, mut x1, mut z1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
            for &(id, x, z) in spots {
                let Some(piece) = base.piece(id) else { continue };
                let s = piece.kind.size();
                (x0, z0, x1, z1) = (x0.min(x), z0.min(z), x1.max(x + s), z1.max(z + s));
                let path = if piece.kind == Kind::Wall {
                    &mut row.walls
                } else if piece.kind.is_trap() {
                    &mut row.traps
                } else if piece.kind == Kind::TownHall {
                    &mut row.keep
                } else if piece.kind.is_defense() {
                    &mut row.defenses
                } else {
                    &mut row.others
                };
                // A building drawn a little inside its footprint, so neighbours read apart.
                let (inset, side) = if s > 1 { (0.3, f64::from(s) - 0.6) } else { (0.0, 1.0) };
                path.push_str(&format!("M{} {}h{side}v{side}h-{side}z", f64::from(x) + inset, f64::from(z) + inset));
            }
            // A small village fills its card too: the view is the layout and a 2-tile margin, 16 tiles at least.
            if x0 <= x1 {
                let side = (x1 - x0).max(z1 - z0).max(12) + 4;
                row.vs = f64::from(side);
                row.vx = f64::from(x0 + x1) / 2.0 - row.vs / 2.0;
                row.vz = f64::from(z0 + z1) / 2.0 - row.vs / 2.0;
            }
            row
        })
        .collect()
}

pub fn hud(w: &World) -> EditHud {
    let town = w.resource::<Town>();
    let layouts = town
        .layouts
        .iter()
        .enumerate()
        .map(|(i, l)| LayoutRow {
            slot: i as u32 + 1,
            name: if l.name.is_empty() { default_name(i) } else { l.name.clone() },
            empty: l.is_empty(),
            spots: l.spots.len() as u32,
            missing: if l.is_empty() { 0 } else { l.missing(&town) as u32 },
        })
        .collect();
    let Some(plan) = w.try_resource::<Edit>().and_then(|e| e.plan.clone()) else {
        return EditHud {
            editing: false,
            title: String::new(),
            slot: 0,
            tray: Vec::new(),
            stored: 0,
            placed: 0,
            undo: false,
            dirty: false,
            reason: String::new(),
            selected: String::new(),
            row: 0,
            layouts,
            presets: Vec::new(),
        };
    };
    let mut tray: Vec<TrayRow> = Vec::new();
    for p in plan.tray() {
        if let Some(r) = tray.iter_mut().find(|r| r.key == p.kind.key() && r.level == u32::from(p.level)) {
            r.count += 1;
            continue;
        }
        tray.push(TrayRow { key: p.kind.key().into(), name: p.kind.name().into(), pic: screens::pic(p.kind).into(), level: u32::from(p.level), count: 1 });
    }
    let (title, slot) = match plan.target {
        Target::Home => ("Edit village".to_string(), 0),
        Target::Slot(i) => {
            let i = i as usize;
            let l = &town.layouts[i];
            (format!("Edit layout: {}", if l.name.is_empty() { default_name(i) } else { l.name.clone() }), i as u32 + 1)
        }
    };
    let selected = plan.piece(plan.selected).filter(|p| p.at.is_some()).map(|p| p.kind.name().to_string()).unwrap_or_default();
    let row = plan.row_room(plan.selected).map_or(0, |r| r.1 as u32);
    EditHud {
        editing: true,
        title,
        slot,
        stored: plan.tray_count() as u32,
        placed: plan.placed() as u32,
        undo: plan.dirty(),
        dirty: plan.dirty(),
        reason: plan.check_for_save(&town).err().unwrap_or_default(),
        selected,
        row,
        tray,
        layouts,
        presets: preset_rows(w),
    }
}
