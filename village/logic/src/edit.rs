//! Edit mode in the world (BASE-EDIT-PLAN.md): the `Edit` resource holds the
//! plan being edited (layout.rs has the rules), the HUD commands that drive
//! it, and the HUD rows the page draws (the tray and the layout slots).
use exact_game::*;

use crate::economy::{Building, Kind, Town};
use crate::layout::{clean_name, Layout, Plan, Target, LAYOUT_SLOTS};
use crate::{fight, screens, toast, Lift, Ui};

/// Edit mode: the plan in hand (None: not editing).
#[derive(Default, Resource)]
pub struct Edit {
    pub plan: Option<Plan>,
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
    }
}
