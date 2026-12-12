//! Clash of C____, slice 1: the village. Rules live in `economy`; this file
//! draws them, turns taps and HUD buttons into rule calls, and keeps village
//! time (world time plus time spent away).

pub mod basegen;
pub mod battle;
pub mod bots;
pub mod camps;
pub mod economy;
pub mod heroes;
pub mod fight;
pub mod referee;
pub mod cloud;
pub mod friends;
pub mod dlog;
pub mod pvp;
pub mod sfx;
pub mod roost;
pub mod layout;
pub mod edit;
pub mod look;
pub mod paint;
mod paint_cards;
mod paint_masks;
pub mod screens;
pub mod tut;

/// Dev shortcuts (`dev …`, the test `review`) only work after a `devmode on`
/// message, which only page tests and local agents send (the page has no
/// switch for players). Not saved: off on every fresh start.
#[derive(Default, Resource)]
pub struct DevMode(pub bool);

/// `?demo=full-base` (the page posts `demo fullbase`). A look at a full
/// walled base with the kit models and a line of troops. Drawing and this
/// session only: nothing is saved or uploaded, and a new game is unchanged
/// until the page asks. Off in a release build.
#[derive(Default, Resource)]
pub struct FullBaseDemo {
    pub on: bool,
    pub units: Vec<Entity>,
    pub hero: Option<Entity>,
}

/// A production-trust (release, deploy) build: `tools/release-build.sh` builds
/// with `EXACT_UPDATE_TRUST=production`. There `devmode on` is ignored, so a
/// player's stored `devHarness` (or anyone's posted message) never shows or
/// honours the dev shortcuts.
pub const RELEASE: bool = release_trust(option_env!("EXACT_UPDATE_TRUST"));

/// True for exactly "production" (const, so the check is made at compile time).
pub const fn release_trust(trust: Option<&str>) -> bool {
    let Some(t) = trust else { return false };
    let (a, b) = (t.as_bytes(), b"production");
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether a `devmode <arg>` message turns dev shortcuts on in this build.
pub const fn dev_allowed(release: bool, arg_on: bool) -> bool {
    arg_on && !release
}

/// The player's offset from UTC in minutes (the page sends `tz <minutes>`), for the 4 am review day.
#[derive(Default, Resource)]
pub struct Tz(pub i64);

/// Real Unix time in ms, from the host clock the world has seen (0 before it has seen one).
pub fn wall_ms(w: &World) -> u64 {
    let c = w.resource::<Clock>();
    if c.epoch <= 0.0 {
        return 0;
    }
    let ms = c.epoch + (w.tick().saturating_sub(c.epoch_tick)) as f64 * 1000.0 / f64::from(w.hz());
    ms.max(0.0) as u64
}

/// Applies one study reward here as if the server had sent it (the dev
/// `review` button: +1 Knowledge) and tells the player.
pub fn study(w: &mut World, kind: &str, n: u32) {
    let day = economy::review_day(wall_ms(w), w.resource::<Tz>().0);
    let now = now_ms(w);
    let said = w.resource_mut::<Town>().apply_study(kind, n, day, now);
    if !said.is_empty() {
        toast(w, said);
    }
}

use economy::{Kind, Pay, Res, Spell, Town, Troop, GRID, KINDS, SPELLS, TROOPS};
use exact_game::*;

#[derive(Default, Args)]
pub struct Options {
    pub seed: u64,
    #[live]
    pub paused: bool,
    #[restart]
    pub restart: bool,
    /// The host's Unix time (ms) at clock zero; a jump means time passed away.
    #[live]
    pub epoch: f64,
    /// The newest answer from the network (village/data's `supa`), one line.
    #[live]
    pub net: String,
    /// Display pixels per CSS point (the page's `devicePixelRatio`; 0 before
    /// it says), so the world is drawn at most `RENDER_PX` pixels per point.
    #[live]
    pub dpr: f32,
    /// The device's GPU tier (`low`, `mid`, `high`; empty before the page says):
    /// a computer's gets ambient occlusion and sharper shadows (look::quality).
    #[live]
    pub tier: String,
}

/// The world is drawn at most this many device pixels per CSS point: a phone
/// (3 per point) or a Retina Mac (2) draws far fewer pixels for a picture
/// that looks the same at arm's length; the HUD stays sharp (it is the page's).
pub const RENDER_PX: f32 = 1.5;

#[derive(Default, Resource)]
pub struct SaveContract {
    pub version: u32,
}
/// The save contract (economy.rs): written into every save, and the world
/// snapshot's version too.
pub use economy::SAVE_CONTRACT;

/// Village time: world time plus every span spent away.
#[derive(Default, Resource)]
pub struct Clock {
    pub offline_ms: u64,
    pub epoch: f64,
    pub epoch_tick: u64,
}

/// What the player is doing: placing a new building (and where its ghost
/// sits), or looking at a selected one.
#[derive(Default, Resource)]
pub struct Ui {
    /// The kind being placed, by key; empty when not placing.
    pub placing: String,
    pub ghost_x: i32,
    pub ghost_z: i32,
    /// The selected building's id; 0 for none.
    pub selected: u32,
    /// The building being moved (Move pressed; owner's flow 2026-12-01): it
    /// floats over (move_x, move_z) until ✓ places it there or ✗ puts it
    /// back. Letting go of a drag never drops it. 0 when not moving.
    pub moving: u32,
    pub move_x: i32,
    pub move_z: i32,
    /// A wall row lifted whole (Select row, then Move; Clash): its ids, with
    /// `moving` the wall it hangs from. Empty when one building moves.
    pub move_row: Vec<u32>,
    /// Quarter turns given to a lifted wall row while it floats (Rotate,
    /// owner 2026-12-03 #11): its walls keep their shape turned this many
    /// times about the one it hangs from. 0 when nothing turned.
    pub move_turn: u8,
    /// Until when (village ms) a raid's no-drop mask shows bright: a drop
    /// refused for being too close flashes it.
    pub mask_flash_until: u64,
    /// Clash's border (owner, art 1b): when (village ms) the raid's first drop
    /// landed (0: none yet), after which the mask fades out, and when a drop
    /// was last refused for the mask, which shows it again for a while.
    pub mask_drop_at: u64,
    pub mask_tap_at: u64,
    pub toast: String,
    pub toast_until: u64,
    /// Wave 4: a chest's opening moment is on screen (the world sent `chest …`,
    /// the page sends `chest done` when the last one is collected). Toasts wait
    /// under it (one said meanwhile shows in full once it closes): the chest's
    /// name is never covered.
    pub chest_open: bool,
    pub toast_held: bool,
    /// Wave 4: toasts said while another was fresh (on screen under
    /// TOAST_MIN_MS) or waiting under the chest, shown one after another.
    pub toast_queue: Vec<String>,
    /// The player's last actions, by name only (the first word of each HUD
    /// command: `buy`, `upgrade`, `attack`; never its arguments or any text),
    /// newest last, at most `ACTIONS_KEPT`. Feedback reports carry them.
    pub actions: Vec<String>,
    /// True once the page has sent what it kept (or that it kept nothing);
    /// saving waits for this so a fresh world never overwrites the real village.
    pub loaded: bool,
    /// The page kept a save this build can't read. Nothing is saved or uploaded
    /// over it (locally or to the cloud) until a readable village loads.
    pub load_failed: bool,
    /// The Gold and Grain the HUD shows: they roll toward the real amounts
    /// (about half a second), so collecting and spending visibly count.
    pub shown_gold: u32,
    pub shown_elixir: u32,
    pub shown_set: bool,
    /// The last collect's flight to the HUD bar (`screens::Fly`): its count,
    /// resource, start on screen, amount and when it began.
    pub fly_seq: u32,
    pub fly_res: String,
    pub fly_x: u32,
    pub fly_y: u32,
    pub fly_n: u32,
    pub fly_from: u64,
    /// The result screen's numbers, counting up from 0.
    pub result_gold: u32,
    pub result_elixir: u32,
    pub result_percent: u32,
    /// Raid state last tick, and when it last changed (the cloud wipe).
    pub was_raiding: bool,
    pub wipe_from: u64,
    /// The selection and whether its timer ran, last tick: when either
    /// changes (or a raid starts) the page closes its windows.
    pub last_sel: u32,
    pub last_sel_busy: bool,
    /// The ✓/✗ pair's spot on screen (`Hud::place_x`).
    pub place_x: u32,
    pub place_y: u32,
    /// Walls (step 5.5): the row Select Row picked (ids along the line; the
    /// selected wall is one of them), and while laying a chain the last wall
    /// placed and the way the chain runs, so the next is offered beyond it.
    pub row: Vec<u32>,
    pub chain: Option<(i32, i32)>,
    pub chain_dir: (i32, i32),
    /// The army taken into the last raid this session, per `TROOPS` index
    /// ("Train last army" queues what is missing from it).
    pub last_army: Vec<u32>,
    /// Stars won in this raid so far, how many have popped, and when the
    /// last one did (quick-fix G).
    pub stars_seen: u8,
    pub star_seq: u32,
    pub star_word: String,
    pub star_from: u64,
    /// The "Get N gold" popup (step 5.6): what the missing resources are
    /// for ("upgrade", "row" or a kind's key); empty when it is closed.
    pub get_for: String,
}

/// One tick of a rolling counter toward `to`: a third of the way, at least 1.
pub fn roll(shown: u32, to: u32) -> u32 {
    if shown < to {
        shown + (to - shown).div_ceil(3)
    } else {
        shown - (shown - to).div_ceil(3)
    }
}

/// One tick of a slower count toward `to` (an eighth of the way, and at least a
/// 30th of `to`, so a big number lands on its exact value in about half a second
/// instead of crawling the last few units: wave 4, the result card read 17 992
/// while the loot toast said 18 000).
pub fn roll_slow(shown: u32, to: u32) -> u32 {
    if shown < to {
        (shown + (to - shown).div_ceil(8).max(to.div_ceil(30))).min(to)
    } else {
        to
    }
}

/// Rolls the HUD's Gold and Grain toward the village's (snaps the first time).
fn roll_counters(w: &mut World) {
    let (gold, elixir) = {
        let t = w.resource::<Town>();
        (t.gold, t.elixir)
    };
    let result = w.resource::<fight::Fight>().result.as_ref().map(|r| (r.gold, r.elixir, r.percent));
    let mut ui = w.resource_mut::<Ui>();
    // The result screen counts its loot and damage up from 0 (about a second).
    match result {
        Some((g, e, p)) => {
            ui.result_gold = roll_slow(ui.result_gold, g);
            ui.result_elixir = roll_slow(ui.result_elixir, e);
            ui.result_percent = roll_slow(ui.result_percent, p);
        }
        None => (ui.result_gold, ui.result_elixir, ui.result_percent) = (0, 0, 0),
    }
    if ui.shown_set {
        ui.shown_gold = roll(ui.shown_gold, gold);
        ui.shown_elixir = roll(ui.shown_elixir, elixir);
    } else {
        (ui.shown_gold, ui.shown_elixir, ui.shown_set) = (gold, elixir, true);
    }
}

/// What the player sees while a kept save can't be read.
pub const LOAD_FAILED: &str = "⚠️ Your saved village couldn't be read. It is kept safe and nothing will be saved over it: reload, or send a bug report.";

/// What is drawn for each building, so it is redrawn only when it changes.
/// Where the camera looks (pan, in tiles from the default spot) and how far
/// back it sits (zoom: 1 is the default, smaller is closer).
#[derive(Clone, Default, Resource)]
pub struct CamView {
    pub pan_x: f32,
    pub pan_z: f32,
    pub zoom: f32,
    /// How far back the screen's shape needs the camera (1 at FRAME_ASPECT
    /// or wider; 0 is read as 1).
    pub fit: f32,
    /// While dragging: the pointer and the ground point it grabbed.
    pub grab: Option<(u64, Vec3)>,
    /// The zoom follows the village's size (close for a small village, easing
    /// out as it grows) until the player zooms by hand.
    pub auto: bool,
    /// The canvas size the camera was last framed for (CSS points).
    pub view: Vec2,
    /// The drag the latest tick followed: pointer, the position it consumed
    /// and how far it moved this tick (zero once still), for `PointerPan`.
    pub follow: Option<(u64, Vec2, Vec2)>,
    /// The pointer position the drag last consumed.
    pub last: Vec2,
    /// The pan over the drag's last ticks (tick, x, z), for the glide.
    pub trail: Vec<(u64, f32, f32)>,
    /// The glide after a flick, in tiles per second; it slows to a stop.
    pub vel: Vec2,
    /// Two fingers: their distance and the zoom when they went down, and the
    /// ground point under their midpoint (it stays under it).
    pub pinch: Option<(f32, f32, Vec3)>,
    /// A pinch happened in this gesture: its fingers' lifts are not taps,
    /// and the finger left down pans from where it is, not where it pressed.
    pub pinched: bool,
    /// Something on screen moves (a finger down, a glide, a raid, a building
    /// settling): drawn at 60 a second, else 30 (`Game::max_fps`).
    pub active: bool,
    /// In a raid at the last tick: going in or coming home the view jumps
    /// (behind the clouds) to the new place's own framing.
    pub raid_was: bool,
    /// The title's slow drift (onboarding A2, `drift on|off`): on while a new
    /// player's village shows behind the title. Never saved.
    pub drift_on: bool,
    /// How much of the drift shows (0 to 1): it eases in over DRIFT_IN_S and
    /// home over DRIFT_OUT_S once off, so the camera never jumps.
    pub drift_w: f32,
    /// Seconds of drift so far (the drift's own clock, from the world's ticks).
    pub drift_t: f32,
}

impl CamView {
    pub fn home() -> Self {
        CamView { pan_x: 0.0, pan_z: 0.0, zoom: 1.0, fit: 1.0, auto: true, ..CamView::default() }
    }
    /// The drift's offset now: pan (tiles, x and z) and a zoom factor. Zero
    /// pan and a factor of 1 when the drift is off and home.
    pub fn drift(&self) -> (f32, f32, f32) {
        if self.drift_w <= 0.0 {
            return (0.0, 0.0, 1.0);
        }
        // Smoothstep, so it eases in and settles home without a jolt.
        let k = self.drift_w.clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let a = self.drift_t * std::f32::consts::TAU / DRIFT_PERIOD_S;
        // About a 3-tile ellipse around home, and a slight breathe of the zoom.
        let (sin, cos) = (exact_game::math::sin, exact_game::math::cos);
        (k * 1.5 * sin(a), k * 1.0 * (1.0 - cos(a)), 1.0 + k * (TITLE_PULL + 0.035 * sin(2.0 * a)))
    }
}

/// The title's drift: one loop of its ellipse (seconds), and how long it takes
/// to fade in and to ease home after `drift off`.
pub const DRIFT_PERIOD_S: f32 = 40.0;
/// The title pulls the camera back this much (so the trees and river round the plot show).
pub const TITLE_PULL: f32 = 0.25;
pub const DRIFT_IN_S: f32 = 3.0;
pub const DRIFT_OUT_S: f32 = 0.6;

/// A press that stays within this of where it went down (CSS pixels) is a
/// tap; past it, the press is decided once: a carry if it began on a
/// building, else a pan, and it never switches mid-gesture.
pub const TAP: f32 = 7.0;
/// How high a carried building floats, in tiles; a blocked one floats higher
/// so it never hides inside what is in the way.
pub const CARRY_LIFT: f32 = 0.7;
pub const BLOCKED_LIFT: f32 = 2.2;

/// A building pressed on by a finger (or the mouse). Once the pointer moves
/// past the tap distance it lifts and follows the pointer between tiles; let
/// go, it lands on the tile under it if it fits there, else it goes back.
/// A press on empty ground pans the camera instead; a raid carries nothing.
#[derive(Default, Resource)]
pub struct Lift {
    /// The pointer that pressed on it; None when nothing is pressed on.
    pub pointer: Option<u64>,
    /// The building carried; 0 for the ghost of a new one from the Shop.
    pub id: u32,
    /// From the footprint's top-left corner to the ground point pressed, in tiles.
    pub grip: Vec2,
    /// True once the pointer moved past the tap distance.
    pub lifted: bool,
    /// The footprint's top-left now, in tiles: between tiles while carried.
    pub at: Vec2,
    /// The tile it would land on, and whether it fits there.
    pub tile: (i32, i32),
    pub fits: bool,
    /// The footprint's tile when pressed: a cancelled carry puts it back here.
    pub from: (i32, i32),
}

/// The closest a village's own zoom gets (a new village), and the furthest
/// (buildings out to the plot's edge).
pub const ZOOM_SMALL: f32 = 0.55;
/// Frames the whole 44-tile plot (0.92 framed the old 30-tile one).
pub const ZOOM_GROWN: f32 = 0.92 * look::S;

/// The home zoom for a village: framed on how far its buildings reach from
/// the plot's centre, so a small village fills the screen like a grown one.
pub fn zoom_for(town: &Town) -> f32 {
    zoom_to_fit(town.buildings.iter().map(|b| (b.x, b.z, b.kind.size())))
}

/// The zoom that frames buildings given as (tile x, tile z, size): their
/// reach from the plot's centre plus a margin, over the reach zoom 1 frames.
pub fn zoom_to_fit(parts: impl Iterator<Item = (i32, i32, i32)>) -> f32 {
    let half = GRID as f32 / 2.0;
    let reach = parts
        .map(|(x, z, s)| {
            let (x0, z0) = (x as f32 - half, z as f32 - half);
            let s = s as f32;
            x0.abs().max((x0 + s).abs()).max(z0.abs()).max((z0 + s).abs())
        })
        .fold(0.0f32, f32::max);
    // A new village (reach 7) is framed close; from there the view eases out
    // until buildings at the plot's edge still fit, walls and all.
    let t = ((reach - 7.0) / (half - 7.0)).clamp(0.0, 1.0);
    ZOOM_SMALL + (ZOOM_GROWN - ZOOM_SMALL) * t
}

/// How close a brand-new village sits on a wide landscape phone (844×390).
/// At the 40° camera that village is about 36% of the 844 px width; 0.40
/// brings it to about 55% and fills the 390 px height. Closer than that
/// (a literal 70% of the width) pushes the roofs off the short screen.
/// A grown village stays on `zoom_for`, so a full base still fits.
pub const PHONE_CLOSE: f32 = 0.40;

/// A short, very wide screen: 844×390 (2.16:1). 667×375 is 1.78:1 and stays
/// on the desktop framing. A wide desktop is tall enough that this stays off.
pub fn wide_phone(view: Vec2) -> bool {
    view.y > 0.0 && view.y <= 500.0 && view.x >= view.y * 2.0
}

/// The camera's target zoom: a raid frames its camp (`raid_fit`, from
/// `zoom_to_fit`) a little closer; home is the village's own zoom (`home`,
/// from `zoom_for`). A wide phone pulls only the close end in (`PHONE_CLOSE`).
pub fn frame_target(raid_fit: Option<f32>, home: f32, view: Vec2) -> f32 {
    match raid_fit {
        Some(fit) => fit * 0.92,
        None if wide_phone(view) => {
            let t = ((home - ZOOM_SMALL) / (ZOOM_GROWN - ZOOM_SMALL)).clamp(0.0, 1.0);
            PHONE_CLOSE + (home - PHONE_CLOSE) * t
        }
        None => home,
    }
}

/// How far (in world units along each axis) a grown village's look point eases
/// away from the camera so the village sits below the top HUD (V-16).
pub const HUD_DROP: f32 = 2.5;

pub const PAN_LIMIT: f32 = 12.0 * look::S;
pub const ZOOM_MIN: f32 = 0.38;
pub const ZOOM_MAX: f32 = 1.2 * look::S;

/// The camera's pose for a view.
pub fn camera_pose(v: &CamView) -> Transform {
    // Seen at 40° down, the ground runs much further up the screen than down
    // it, so the look point slides toward the camera in step with the zoom:
    // the plot (walls, near corner and all) then sits mid-screen at any zoom
    // (measured: tests/sim.rs, the_whole_village_fits_the_screen_at_home_zoom).
    // V-16: a grown village drops a little further down the screen (the look
    // point eases away from the camera), so its far corner clears the top HUD;
    // the default zoom (1) and closer are framed as before.
    let grown = ((v.zoom - 1.0) / (ZOOM_GROWN - 1.0)).clamp(0.0, 1.0);
    let slide = (9.5 * v.zoom - 3.7).max(0.0) - HUD_DROP * grown;
    let (dx, dz, dzoom) = v.drift();
    let look = Vec3::new(LOOK.x + slide + v.pan_x + dx, 0.0, LOOK.z + slide + v.pan_z + dz);
    let fit = if v.fit > 0.0 { v.fit } else { 1.0 };
    let eye = look + (EYE - LOOK) * v.zoom * fit * dzoom;
    Transform::at(eye.x, eye.y, eye.z).looking_at(look, Vec3::Y)
}

#[derive(Clone, Default, PartialEq, Data)]
pub struct Drawn {
    pub id: u32,
    pub sig: String,
    pub parts: Vec<Entity>,
    /// The footprint centre its parts were spawned around (world x, z).
    pub home: Vec2,
    /// How far its parts are shifted from there now (carried, settling or lifted).
    pub shift: Vec3,
}
#[derive(Default, Resource)]
pub struct Shown {
    pub buildings: Vec<Drawn>,
    /// The new building's ghost, drawn like a building that moves.
    pub ghost: Drawn,
    pub ghost_sig: String,
    /// The green (fits) or red (blocked) footprint under a ghost or a carried
    /// building, on the tile it would drop on.
    pub pad: Vec<Entity>,
    pub pad_sig: String,
    pub pad_at: Vec3,
    /// A raid's no-drop mask: one strip per run of blocked tiles in a row,
    /// each tile once (no stacked, z-fighting squares).
    pub mask: Vec<Entity>,
    pub mask_sig: String,
    /// The buildings drawn see-through while one is placed or moved.
    pub faded: Vec<u32>,
    /// Whether the grid shows its tile lines (only while placing).
    pub grid_lines: bool,
    pub hud: Hud,
    /// The last save sent to the page, and when.
    pub last_save: String,
    pub last_save_ms: u64,
    /// The masons out of their Lodges: at work, or walking (step 5.6).
    pub masons: Vec<Walker>,
    /// The Dragon Knight wandering round his Roost (`draw_home_hero`), and
    /// whether he was drawn walking (his clip changes with it).
    pub hero: Option<Entity>,
    pub hero_walking: bool,
    /// Painted buildings drawing their stand-in (the old 3D model) for a
    /// moment before they name their painting: the entity, its painting's
    /// model and the tick it swaps at. The renderer keeps drawing the
    /// stand-in until the painting can draw (its texture arrived), and for
    /// good if it never can, so a building never shows blank.
    pub swaps: Vec<(Entity, String, u64)>,
}

/// Ticks a new painted building shows its stand-in before naming its
/// painting: long enough for a frame to draw the stand-in, so the renderer
/// has it to fall back on.
const SWAP_TICKS: u64 = 2;

/// The save format's version; a save of another version is ignored.
pub const SAVE_PREFIX: &str = "v2";
/// Even with no changes, re-save this often so time away is measured well.
pub const SAVE_EVERY_MS: u64 = 10_000;

/// A Build list row for an upgrade that can start now (owner 2026-12-03
/// #4): affordable, a mason free (when it takes time), the Keep allows it.
/// Buildings of one kind and level share a row (`count`); Upgrade picks `id`.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct UpRow {
    pub id: u32,
    pub key: String,
    pub name: String,
    pub level: u32,
    pub count: u32,
    pub cost: u32,
    /// "gold" or "elixir".
    pub res: String,
    pub pic: String,
    pub time: String,
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct ShopRow {
    pub key: String,
    pub name: String,
    pub cost: u32,
    /// "gold" or "elixir".
    pub res: String,
    pub secs: u32,
    pub owned: u32,
    pub max: u32,
    /// Why it can't be bought now; empty when it can.
    pub reason: String,
    /// `secs` for people ("2m 30s").
    pub time: String,
    /// The Build list's section: "suggested" (more can be built now) or "other".
    pub group: String,
    /// How much more of `res` it needs (0 when affordable): the price shows red.
    pub short: u32,
    /// Its picture (assets/icons/b-<pic>.png).
    pub pic: String,
    /// "1/2 built", "At limit" or "Needs Keep N".
    pub status: String,
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Selected {
    pub id: u32,
    pub name: String,
    pub level: u32,
    pub max_level: u32,
    /// Seconds left on its builder's timer; 0 when idle.
    pub left: u32,
    /// What is waiting to be collected, and its resource.
    pub waiting: u32,
    pub res: String,
    pub upgrade_cost: u32,
    pub upgrade_res: String,
    pub upgrade_secs: u32,
    pub upgrade_reason: String,
    pub skip_gems: u32,
    pub skip_knowledge: u32,
    /// `left` and `upgrade_secs` for people.
    pub left_time: String,
    pub upgrade_time: String,
    /// Step 5.3: the kind's key and picture, its own button ("collect",
    /// "train", "army" or ""), how much of the upgrade's resource is missing,
    /// the upgrade window's before → after rows and unlocks, and the Info
    /// window's rows and line.
    pub key: String,
    pub pic: String,
    pub action: String,
    pub short: u32,
    pub can_upgrade: bool,
    pub upgrade_rows: Vec<screens::StatRow>,
    pub unlocks: Vec<String>,
    pub info_rows: Vec<screens::StatRow>,
    pub blurb: String,
    /// Walls (step 5.5): how many walls Select Row picked (0 until it is
    /// pressed), Upgrade Row's one price, its resource, how much is
    /// missing, why it can't (empty when it can), and why Rotate Row can't.
    pub row: u32,
    pub row_cost: u32,
    pub row_res: String,
    pub row_short: u32,
    pub row_reason: String,
    pub rotate_reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct TrainRow {
    pub key: String,
    pub name: String,
    pub cost: u32,
    pub secs: u32,
    pub housing: u32,
    pub count: u32,
    /// Why it can't be trained now; empty when it can.
    pub reason: String,
    /// `secs` for people.
    pub time: String,
    /// Not yet unlocked: the Barracks is below `unlock` (Clash greys it out
    /// with the level that brings it).
    pub locked: bool,
    pub unlock: u32,
    /// The troop's researched level (the army card's badge).
    pub level: u32,
    /// Grain still missing to train one (0 when enough), and what buys it.
    pub short: u32,
    pub short_gems: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct CampRow {
    pub index: u32,
    pub name: String,
    /// Best stars won here, 0 to 3.
    pub stars: u32,
    pub defenses: u32,
    /// Why it can't be attacked now; empty when it can.
    pub reason: String,
    /// The Keep recommended for it (never required).
    pub keep: u32,
    /// Loot not yet taken (0 and 0 once all of it is).
    pub gold: u32,
    pub grain: u32,
    /// Padlocked: the level before isn't won yet.
    pub locked: bool,
    /// The level to play next (the map's banner).
    pub next: bool,
    /// The map label it sits under; `region_start` on its first level.
    pub region: String,
    pub region_start: bool,
    /// Across the map (% of its width), and the level before's (the path)
    /// and after's (the card keeps clear of both).
    pub x: u32,
    pub prev_x: u32,
    pub next_x: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct DeployRow {
    pub index: u32,
    pub name: String,
    /// Still to drop in this raid.
    pub count: u32,
    pub selected: bool,
    /// A spell (cast where the next tap lands) rather than a troop; its
    /// button's test id ("troop-3", "spell-0").
    pub spell: bool,
    pub tid: String,
}

/// A hero on the Heroes screen (only playable kinds are listed; the
/// disabled roster entries stay hidden).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct HeroRow {
    pub key: String,
    pub name: String,
    pub role: String,
    /// 0: not recruited yet.
    pub level: u32,
    /// The highest level this Keep allows, and the top level.
    pub cap: u32,
    pub max: u32,
    /// Lore for the next level (0 to recruit); why it can't happen now ("" when it can).
    pub cost: u32,
    pub reason: String,
    pub unlock_keep: u32,
    pub locked: bool,
    /// Hit points and damage a second, now and at the next level.
    pub hp: u32,
    pub dps: u32,
    pub next_hp: u32,
    pub next_dps: u32,
    pub ability: String,
    pub ability_text: String,
    pub ability_damage: u32,
    /// Which look he wears, 1 to 6: a new one every 10 levels (art comes later).
    pub look: u32,
}

/// A daily card chest in the study panel.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct CardChestRow {
    pub name: String,
    pub cards: u32,
    pub lore: u32,
    /// Opened today.
    pub done: bool,
    /// A Pro-only tier this player can't open.
    pub pro: bool,
    pub tid: String,
}

/// A spell in the army window's Spells part (Keep 2-5 pack piece 5).
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct SpellRow {
    pub key: String,
    pub name: String,
    pub level: u32,
    pub cost: u32,
    pub housing: u32,
    pub count: u32,
    pub reason: String,
    pub time: String,
    /// Grain still missing to brew one (0 when enough), and what buys it.
    pub short: u32,
    pub short_gems: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Hud {
    /// The network request out now (village/data reads it); "" when none.
    pub ask: String,
    /// Feedback: reports waiting to go (queued or out now), what the panel says
    /// while they wait for a connection ("" when none), and how many the server
    /// took this session.
    pub feedback_waiting: u32,
    pub feedback_note: String,
    pub feedback_sent: u32,
    /// The feedback queue is full (offline, earlier reports waiting): the panel
    /// keeps the draft and says so instead of sending.
    pub feedback_full: bool,
    /// The last report number given, taken by the server, and refused (with why).
    pub feedback_queued: u32,
    pub feedback_ok_id: u32,
    pub feedback_refused_id: u32,
    pub feedback_refused: String,
    /// Dev shortcuts are on (only a `devmode on` message from a test or a
    /// local agent turns them on; the page never sends one).
    pub dev: bool,
    /// Cloud save status for the player.
    pub cloud: String,
    /// This village moved to another device (M-03): the page blocks play with a card.
    pub moved: bool,
    /// This account's one-time restore code, once asked for.
    pub restore_code: String,
    /// The erase window's line: "" (nothing yet), "Erasing…", or why nothing was erased.
    pub erase_note: String,
    pub gold: u32,
    /// The rolling Gold and Grain the HUD's bars show (`Ui::shown_gold`).
    pub gold_shown: u32,
    pub elixir_shown: u32,
    pub gold_cap: u32,
    pub elixir: u32,
    pub elixir_cap: u32,
    pub gems: u32,
    pub knowledge: u32,
    /// How full Gold and Grain storage are, 0 to 100 (the bars' fill).
    pub gold_pct: u32,
    pub elixir_pct: u32,
    /// Stars won across the campaign camps (the trophy tile until PvP trophies).
    pub trophies: u32,
    /// The study streak and power-hour seconds left.
    pub streak: u32,
    pub power_secs: u32,
    /// The study panel (the server's Anki state): read yet, linked, the pairing
    /// code once made, "counted X of Y minutes", the queue, why minutes didn't
    /// count, and any error.
    pub anki_fetched: bool,
    pub anki_linked: bool,
    pub anki_code: String,
    pub anki_counted: String,
    pub anki_queue: String,
    pub anki_gap: String,
    pub anki_error: String,
    /// Today's limit in counted minutes from the server (90 free, 180 Pro; 0 = not read yet).
    pub anki_cap: u32,
    /// Cards (v19): today's counted cards, the line about the next card chest, and the chests.
    pub anki_cards: u32,
    pub anki_card_next: String,
    pub card_chests: Vec<CardChestRow>,
    /// Lore, XP and the player's level: XP into this level and what the next needs.
    pub lore: u32,
    pub xp: u32,
    pub player_level: u32,
    pub level_xp: u32,
    pub level_need: u32,
    pub level_pct: u32,
    /// The Heroes screen: shown from the first hero's unlock Keep.
    pub heroes_open: bool,
    pub heroes: Vec<HeroRow>,
    /// In a raid: the dropped hero's ability (key, name; "" when no hero is
    /// out) and why it can't be used now ("" when it can).
    pub raid_ability_key: String,
    pub raid_ability: String,
    pub raid_ability_reason: String,
    pub builders_free: u32,
    pub builders: u32,
    /// Every Mason's Lodge there can be is built (wave 4: no "build one more" then).
    pub lodges_all: bool,
    pub town_hall: u32,
    /// The name of what is being placed; empty when not placing.
    pub placing: String,
    /// The name of the building being moved; empty when not moving.
    pub moving: String,
    /// Why the ghost can't go where it is; empty when it can.
    pub place_reason: String,
    /// Where the ✓/✗ pair floats: just above the ghost or the moved building
    /// (CSS pixels, its bottom centre); follows it as it is dragged.
    pub place_x: u32,
    pub place_y: u32,
    pub shop: Vec<ShopRow>,
    /// Upgrades that can start now, for the Build list (owner 2026-12-03 #4).
    pub ups: Vec<UpRow>,
    /// Buildings drawn see-through while one is placed or moved (#10).
    pub faded: u32,
    /// A lifted wall row floats: Rotate turns it (#11).
    pub move_rotate: bool,
    pub has_selected: bool,
    pub selected: Selected,
    pub toast: String,
    pub has_barracks: bool,
    pub army: Vec<TrainRow>,
    pub housing_used: u32,
    pub housing_cap: u32,
    /// Names of queued troops, the first one training.
    pub queue: Vec<String>,
    /// The queue as runs of one troop, for the army window's queue row.
    pub queue_rows: Vec<screens::QueueRow>,
    /// The Chapel's queue the same way.
    pub brew_rows: Vec<screens::QueueRow>,
    pub training_left: u32,
    /// The name of the troop training now; empty when none.
    pub training: String,
    pub campaign: Vec<CampRow>,
    /// Stars won on the single-player map, of 3 a level.
    pub campaign_stars: u32,
    pub campaign_stars_max: u32,
    /// The level to play next (0-based): the map opens on it.
    pub campaign_next: u32,
    /// The level being raided (0-based), during a raid and its result.
    pub raid_level: u32,
    /// The raid has a clock (between players); single-player levels don't.
    pub raid_timed: bool,
    /// In a raid (including its result screen). Never during the tour's
    /// defence, which is `defending` instead (ONBOARDING-SPEC C1).
    pub raiding: bool,
    /// The tour's live defence is playing: the page hides its HUD (a cinematic).
    pub defending: bool,
    pub raid_camp: String,
    /// Scouting before the first drop: `raid_secs` counts the 30 s down.
    pub raid_scouting: bool,
    pub raid_secs: u32,
    pub raid_percent: u32,
    /// Wall pieces down in this raid (a Sapper's work; page tests read it).
    pub raid_walls_down: u32,
    /// Flying troops alive inside the camp's wall line (its standing walls'
    /// bounding box): Balloonists that flew over (page tests read it).
    pub raid_over_walls: u32,
    pub raid_stars: u32,
    pub raid_gold: u32,
    pub raid_elixir: u32,
    /// Loot still standing in the camp (not yet taken, not looted before).
    pub raid_left_gold: u32,
    pub raid_left_elixir: u32,
    pub deploy: Vec<DeployRow>,
    /// The Chapel (Keep 2-5 pack piece 5): its spells, space used and held,
    /// the brewing queue (names), the one brewing and its time left, and
    /// Finish now's price and the whole queue's time left.
    pub has_chapel: bool,
    pub spells: Vec<SpellRow>,
    pub spell_used: u32,
    pub spell_cap: u32,
    pub spell_queue: Vec<String>,
    pub brewing: String,
    pub brewing_time: String,
    pub brew_gems: u32,
    pub brew_left: String,
    pub spells_ready: u32,
    /// In a raid: hit points (whole units) the buildings have lost, spells
    /// cast, Thunderbolt bolts drawn, and Sky Kegs gone off.
    pub raid_damage: u32,
    pub raid_cast: u32,
    /// F-09: troops, heroes and spells sent so far (0: Surrender calls it off).
    pub raid_sent: u32,
    /// F-09: a PvP raid under way and today's call-off already used: Surrender is a defeat.
    pub raid_void_spent: bool,
    pub raid_bolts_drawn: u32,
    pub raid_sky_kegs: u32,
    /// The no-drop mask as drawn: tiles covered, strips, tiles covered more
    /// than once (always 0: the old per-building squares stacked), and
    /// whether it flashes bright after a refused drop. 0/false while hidden.
    pub raid_mask: u32,
    pub raid_mask_strips: u32,
    pub raid_mask_overlap: u32,
    pub raid_mask_flash: bool,
    /// How much of the no-drop mask shows (1 whole, 0 faded out: after the
    /// raid's first drop, and again after a refused one's hold; art 1b).
    pub raid_mask_alpha: f32,
    /// Battle round 6: the straight runs of the no-drop outline (0: none drawn).
    pub raid_mask_edges: u32,
    pub has_result: bool,
    pub result_stars: u32,
    pub result_percent: u32,
    pub result_gold: u32,
    pub result_elixir: u32,
    pub result_used: u32,
    /// Storage had no room for some of the loot won (the result says why).
    pub result_capped: bool,
    /// How much of the loot won didn't fit (0 when it all did).
    pub result_lost_gold: u32,
    pub result_lost_elixir: u32,
    /// `power_secs`, `training_left` and `raid_secs` for people.
    pub power_time: String,
    pub training_time: String,
    /// Crowns (or Knowledge) to finish the whole training queue now (0: none).
    pub train_gems: u32,
    /// Time until the whole queue is trained.
    pub train_left: String,
    pub raid_time: String,
    /// Step 3's readable battle, for page tests: HP bars shown; for the first
    /// one, its battle.rs HP fraction and the drawn fill's width (both in
    /// thousandths) and the ±5% window the fill must sit in; shots in the air
    /// now and drawn this raid.
    pub raid_bars: u32,
    pub raid_bar_hp: u32,
    pub raid_bar_fill: u32,
    pub raid_bar_lo: u32,
    pub raid_bar_hi: u32,
    pub raid_shots: u32,
    pub raid_shots_drawn: u32,
    /// Step 5.3: the masons' jobs (soonest first), how many producers show a
    /// collect bubble, the coins flying to the bar, the buildings with a
    /// sleeping mason ("Z"), and the result's loot and damage counting up.
    pub jobs: Vec<screens::Job>,
    /// The job that ends first (the masons-busy dialog's finish-now offer).
    pub soonest: screens::Job,
    pub ready: u32,
    pub fly: screens::Fly,
    /// The flight as a list of 0 or 1, keyed by its count (each collect is new).
    pub flies: Vec<screens::Fly>,
    /// What the producers make an hour (the resource bars' tooltip).
    pub gold_per_hour: u32,
    pub elixir_per_hour: u32,
    /// Clouds sweep over the screen going into a raid and coming home.
    pub wipe: bool,
    pub idle: Vec<u32>,
    /// Input 1: a building's name label ("Ballista · Lv 3"; "" none) and its
    /// box's top-left corner (CSS px), placed clear of the HUD (`Tip`).
    pub tip_text: String,
    pub tip_x: f32,
    pub tip_y: f32,
    pub result_gold_shown: u32,
    pub result_elixir_shown: u32,
    pub result_percent_shown: u32,
    /// Traps sprung in a raid and waiting to be re-armed ("Re-arm all").
    pub sprung: u32,
    /// Step 5.5 research: the Scholar's Hall's level (0 without one), the
    /// Research window's rows, and the research running: its troop's name
    /// (empty when none), the level it reaches, time left (seconds and for
    /// people), how far along (0 to 100), its Crowns to finish now, and
    /// the Grain a cancel gives back (half).
    pub hall_level: u32,
    pub research: Vec<screens::ResearchRow>,
    pub researching: String,
    pub research_level: u32,
    pub research_left: u32,
    pub research_time: String,
    pub research_pct: u32,
    pub research_gems: u32,
    pub research_refund: u32,
    /// Producers showing a collect bubble over their roof (quick-fix A).
    pub bubbles: Vec<Bubble>,
    /// The army (quick-fix I/J): housing of troops ready, how many troops
    /// are still training (troops, not housing), whether there's room left to fill (the red "!"), and whether
    /// "Train last army" has anything to queue (its grain cost).
    pub army_ready: u32,
    pub army_training: u32,
    pub army_short: bool,
    pub last_army: bool,
    pub last_army_cost: u32,
    pub last_army_reason: String,
    /// A star won in a raid pops mid-screen with its word, then flies to the
    /// star count (quick-fix G): counts stars won, so each is new.
    pub star_seq: u32,
    pub star_word: String,
    pub star_go: bool,
    /// Step 5.6: the "Get N gold" popup (`n` 0 while closed) and the
    /// Store's Resources offers.
    pub offer: screens::Offer,
    pub fills: Vec<screens::FillRow>,
    /// PvP (MULTIPLAYER-SPEC 4, slice S1b). `pvp_on`: the server has it
    /// (its `get_state` carries the `pvp` block); nothing PvP shows without.
    pub pvp_on: bool,
    /// Find a Match's Gold (by this Keep), a search out now, and this
    /// player's trophies.
    pub pvp_cost: u32,
    pub pvp_searching: bool,
    pub pvp_trophies: u32,
    /// Hours of shield left, rounded up (0: none): the HUD's shield badge.
    pub pvp_shield_h: u32,
    /// The raid in hand is another player's village: its owner's Keep and
    /// trophies, the trophies a win offers and a loss costs.
    pub pvp: bool,
    pub pvp_keep: u32,
    pub pvp_their_trophies: u32,
    pub pvp_win: u32,
    pub pvp_lose: u32,
    /// The result waits for the server; then the trophies it gave (signed).
    pub pvp_waiting: bool,
    pub result_trophies: i32,
    /// "You were raided": what was lost.
    pub raided: bool,
    pub raided_gold: u32,
    pub raided_grain: u32,
    /// Edit mode (BASE-EDIT-PLAN.md): on, its title, the layout slot edited
    /// (0: the home base), the tray's cards, how many pieces wait in storage
    /// and stand placed, whether Undo has a step, why Save is greyed ("" when
    /// it can save), the selected piece's name, and how many walls "place a
    /// row" would lay from it (0: none).
    pub editing: bool,
    pub edit_title: String,
    pub edit_slot: u32,
    pub edit_tray: Vec<edit::TrayRow>,
    pub edit_stored: u32,
    pub edit_placed: u32,
    pub edit_undo: bool,
    pub edit_reason: String,
    pub edit_selected: String,
    pub edit_row: u32,
    /// The layout slots' cards (always three).
    pub layouts: Vec<edit::LayoutRow>,
    /// The ready-made styles' cards (four while editing, each with a tiny
    /// map of its next try once the Layouts window worked them out).
    pub presets: Vec<edit::PresetRow>,
    /// The friends board (friends.rs): read once, my friend code, me and my
    /// friends ranked by trophies and by this week's study minutes, requests
    /// waiting on me and mine waiting on them (names only), what the panel
    /// says about the last action, and whether an action is still going.
    pub friends_fetched: bool,
    pub friend_code: String,
    pub friends: Vec<friends::FriendRow>,
    pub friends_study: Vec<friends::FriendRow>,
    pub friend_in: Vec<friends::FriendReq>,
    pub friend_out: Vec<friends::FriendReq>,
    pub friend_note: String,
    pub friend_busy: bool,
    /// The defense log (dlog.rs, migration 022): read once, its rows, what it
    /// says when it can't load, and the button's badge (defenses not seen yet).
    pub log_fetched: bool,
    pub log_rows: Vec<dlog::LogRow>,
    pub log_note: String,
    pub log_unseen: u32,
    /// The raid in hand is a Revenge (no Next).
    pub pvp_revenge: bool,
    /// This build's stamp (Settings): the commit of a release build, else "dev".
    pub build: String,
    /// Onboarding B: the tour's facts (tut.rs).
    pub tut: tut::TutHud,
}

/// A producer's collect bubble: which building, and gold or grain.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Bubble {
    pub id: u32,
    pub res: String,
}

/// A duration for people: "45s", "2m 30s" (under 10 minutes), "12m",
/// "1h 20m", "2d 3h". Timers now run hours, so raw seconds won't do.
pub fn duration(secs: u64) -> String {
    let (d, h, m, s) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60, secs % 60);
    let pair = |a: u64, ua: &str, b: u64, ub: &str| if b == 0 { format!("{a}{ua}") } else { format!("{a}{ua} {b}{ub}") };
    match secs {
        0..60 => format!("{s}s"),
        60..600 => pair(m, "m", s, "s"),
        600..3600 => format!("{m}m"),
        3600..86_400 => pair(h, "h", m, "m"),
        _ => pair(d, "d", h, "h"),
    }
}

pub const HZ: u32 = 30;
/// Where the camera sits and looks; picking uses the same numbers.
/// A corner-on ("diamond") view like the target: 40° down, 45° round, a 30°
/// lens. At zoom 1 the island spans the screen's width with its left and
/// right corners just in frame; the look point sits behind the plot's centre,
/// so the centre is a little below the screen's and the near corner (and the
/// river's end) runs off the bottom, as in the target.
pub const EYE: Vec3 = Vec3::new(-1.5 + 32.0, 38.0, -1.5 + 32.0);
pub const LOOK: Vec3 = Vec3::new(-1.5, 0.0, -1.5);
pub const FOV_Y: f32 = 30.0;
/// The screen shape the home view is framed for: a village seen corner-on is
/// about 1.6 times as wide as tall on screen, so wider screens are framed by
/// height (the same at any width) and only narrower ones step back.
pub const FRAME_ASPECT: f32 = 1.6;

/// The camera's lens; the drawn camera and picking share it.
pub fn lens() -> Camera {
    Camera {
        fov_y_degrees: FOV_Y,
        ..Camera::default()
    }
}

pub struct Village;
impl Game for Village {
    const ID: &'static str = "village";
    const HZ: u32 = HZ;
    const STREAMED: &'static [&'static str] = MODELS;
    const ASSETS: &'static [&'static str] = ANIMATED;
    type Args = Options;

    fn present(p: &mut Present<'_>, _: &Options) {
        look::present(p);
        // The painted buildings' hinged cards (paint.rs), built when first shown.
        let mut cards: Vec<&'static paint::Card> = Vec::new();
        p.for_each::<Mesh>(|_, m| {
            if let Mesh::Asset(name) = m {
                if let Some(c) = paint::by_name(name) {
                    if !cards.contains(&c) {
                        cards.push(c);
                    }
                }
            }
        });
        for c in cards {
            let _ = p.cosmetic_model(&paint::name(c), || paint::model(c));
        }
        // A painting being placed or carried where it doesn't fit goes red
        // (its own pad hides most of the red footprint under it).
        let blocked: Vec<Entity> = p.resource::<Shown>().map_or_else(Vec::new, |s| {
            if !s.pad_sig.ends_with("false") {
                return Vec::new();
            }
            let lifted = s.buildings.iter().filter(|d| !s.faded.contains(&d.id)).flat_map(|d| d.parts.iter().copied());
            s.ghost.parts.iter().copied().chain(lifted).collect()
        });
        for e in blocked {
            if p.get::<Mesh>(e).is_some_and(|m| matches!(&*m, Mesh::Asset(n) if n.starts_with("paint_"))) {
                let lift = 1.0 / paint::EXPOSURE;
                p.insert(e, MaterialOverrides(vec![MaterialOverride { material: 0, color: Some([lift, 0.55, 0.5, 1.0]), ..Default::default() }]));
            }
        }
        // The Dragon Knight in his own colours, at home and in a raid.
        let mut heroes: Vec<Entity> = p.resource::<fight::Fight>().map_or_else(Vec::new, |f| fight::hero_entities(&f));
        heroes.extend(p.resource::<Shown>().and_then(|s| s.hero));
        heroes.extend(p.resource::<FullBaseDemo>().and_then(|d| d.hero));
        for e in heroes {
            p.insert(e, fight::hero_skin());
        }
        // The tour's defence (polish 5): a fallen thief fades out.
        let fading: Vec<(Entity, f32)> = p.resource::<fight::Fight>().map_or_else(Vec::new, |f| {
            f.units.iter().zip(&f.fade).filter(|(_, k)| **k < 1.0).map(|(e, k)| (*e, *k)).collect()
        });
        for (e, k) in fading {
            p.insert(e, Opacity(k));
        }
        // Placing or moving (owner 2026-12-03 #10): everything else goes
        // see-through, so the piece in hand can go exactly where it is wanted.
        let faded: Vec<Entity> = p.resource::<Shown>().map_or_else(Vec::new, |s| {
            let ids = s.faded.clone();
            s.buildings.iter().filter(|d| ids.contains(&d.id)).flat_map(|d| d.parts.clone()).collect()
        });
        for e in faded {
            p.insert(e, Opacity(FADED));
        }
        // The map stays under the finger between ticks (see `steer`).
        let pan = p.resource::<CamView>().and_then(|v| pointer_pan(&v));
        if let (Some(pan), Some(camera)) = (pan, p.named("camera")) {
            p.insert(camera, pan);
        }
    }

    fn render_scale(args: &Options) -> f32 {
        if args.dpr > 0.0 {
            (RENDER_PX / args.dpr).clamp(0.25, 1.0)
        } else {
            AUTO_RENDER_SCALE
        }
    }

    /// 60 frames a second while anything moves, 30 (the tick rate: nothing
    /// is lost) at rest. `render_idle` would stop drawing altogether, but it
    /// also stops world time while idle, and village timers run on it.
    fn max_fps(w: &World, _: &Options) -> u32 {
        if w.try_resource::<CamView>().is_some_and(|v| v.active) {
            60
        } else {
            30
        }
    }

    fn restorable(saved: &World) -> Result<(), String> {
        match saved.try_resource::<SaveContract>().map(|c| c.version) {
            Some(SAVE_CONTRACT) => Ok(()),
            found => Err(format!(
                "its save contract is {found:?}; this build reads version {SAVE_CONTRACT}"
            )),
        }
    }

    fn setup(w: &mut World, args: &Options) {
        w.reseed(args.seed);
        w.insert_resource(SaveContract {
            version: SAVE_CONTRACT,
        });
        // The look (look.rs): sky, sun, the floating island and its border.
        look::environment(w);
        look::island(w);
        w.spawn_named(
            "grid",
            (
                Transform::default(),
                Mesh::plane(GRID as f32, GRID as f32),
                look::grid_look(),
                Visible(false),
            ),
        );
        let town = Town::new();
        let start = CamView { zoom: zoom_for(&town), ..CamView::home() };
        w.spawn_named(
            "camera",
            (
                camera_pose(&start),
                lens(),
            ),
        );
        w.insert_resource(town);
        w.insert_resource(Clock::default());
        w.insert_resource(Ui::default());
        w.insert_resource(start);
        w.insert_resource(Shown::default());
        w.insert_resource(SiteLabels::default());
        w.insert_resource(Lift::default());
        w.insert_resource(Hold::default());
        w.insert_resource(Tip::default());
        w.insert_resource(Repeat::default());
        w.insert_resource(edit::Edit::default());
        w.insert_resource(fight::Fight::default());
        w.insert_resource(DevMode::default());
        w.insert_resource(FullBaseDemo::default());
        w.insert_resource(Tz::default());
        w.insert_resource(cloud::Cloud::default());
        w.insert_resource(friends::Friends::default());
        w.insert_resource(pvp::Pvp::default());
        w.insert_resource(dlog::Log::default());
        w.insert_resource(sfx::Sfx::default());
        w.insert_resource(tut::Tut::default());
        sfx::define(w);
        draw(w);
    }

    fn paused(args: &Options) -> bool {
        args.paused
    }

    fn tick(w: &mut World, input: &Input, args: &Options) {
        observe_epoch(w, args.epoch);
        if args.tier == "high" && w.resource::<Shadows>().resolution != 4096 {
            look::quality(w, true);
        }
        let now = now_ms(w);
        let finished = w.resource_mut::<Town>().settle(now);
        let before = sound_marks(w);
        let mut loaded = false;
        let commands: Vec<String> = input.messages().iter().map(|m| m.to_string()).collect();
        for cmd in commands {
            note_action(w, &cmd);
            if let Some(rest) = cmd.strip_prefix("load") {
                load(w, rest.trim());
                loaded = true;
            } else {
                command(w, &cmd);
            }
        }
        repeat_step(w);
        let (mut owned, mut dropped) = carry(w, input);
        // Input 1: a finger held on the battlefield keeps dropping the picked
        // troop; it never pans, and its lift is not a tap.
        let held = deploy_hold(w, input);
        owned.extend(&held);
        dropped.extend(&held);
        steer(w, input, &owned);
        tip_step(w, input, &owned);
        // A village that moved away takes no taps (M-03; the page blocks it too).
        if !moved_away(w) {
            taps(w, input, &dropped);
        }
        fight::step(w);
        pvp::step(w);
        tut::step(w);
        if !loaded {
            sounds_for(w, before, sound_marks(w), finished);
        }
        roll_counters(w);
        save(w);
        cloud::step(w, &args.net);
        toasts_step(w);
        sfx::step(w);
        if w.resource::<Town>().builders_busy() > 0 {
            w.busy("builders at work");
        }
        if !w.resource::<Shown>().masons.is_empty() {
            w.busy("masons walking");
        }
        if w.resource::<Town>().researching() {
            w.busy("research running");
        }
        draw(w);
    }
}

/// What the tick's sounds compare before and after it: masons busy, a battle
/// result showing, troops and spells dropped so far.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Marks {
    busy: usize,
    result: bool,
    drops: u32,
}

fn sound_marks(w: &World) -> Marks {
    let f = w.resource::<fight::Fight>();
    Marks {
        busy: w.resource::<Town>().builders_busy(),
        result: f.result.is_some(),
        drops: f.battle.as_ref().map_or(0, |b| b.deployed + b.cast),
    }
}

/// The game's own sounds (sfx.rs), from what this tick changed: a build started
/// (more masons busy) or finished (a timer ended, or Finish now), troops landed,
/// a battle ended (victory with a star, else defeat).
fn sounds_for(w: &mut World, a: Marks, b: Marks, finished: usize) {
    if finished > 0 || b.busy < a.busy {
        sfx::build_done(w);
    } else if b.busy > a.busy {
        sfx::build_started(w);
    }
    if b.drops > a.drops {
        sfx::deploy(w);
    }
    if b.result && !a.result {
        let won = w.resource::<fight::Fight>().result.as_ref().is_some_and(|r| r.stars > 0);
        if won {
            sfx::victory(w);
        } else {
            sfx::defeat(w);
        }
    }
}

/// This build, for feedback reports: the git commit a release build was made
/// from (tools/release-build.sh sets STONEHAVEN_BUILD), else "dev".
pub const BUILD: &str = match option_env!("STONEHAVEN_BUILD") {
    Some(b) => b,
    None => "dev",
};
/// How many recent actions a feedback report carries.
pub const ACTIONS_KEPT: usize = 20;
/// Messages the page sends by itself (not the player's doing), left out of the action log.
const NOT_ACTIONS: [&str; 15] = ["load", "cred", "tz", "pvpkeep", "devmode", "kept", "feedback", "sfx", "sound", "music", "chest", "trophies", "pvpvoid", "drift", "tut"];

/// The single spot every HUD command passes (the tick's message loop): keeps
/// its name, only the first word, letters, digits, `_` and `-`, at most 20.
fn note_action(w: &mut World, cmd: &str) {
    let verb: String = cmd
        .split_whitespace()
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(20)
        .collect::<String>()
        .to_ascii_lowercase();
    if verb.is_empty() || NOT_ACTIONS.contains(&verb.as_str()) {
        return;
    }
    let mut ui = w.resource_mut::<Ui>();
    ui.actions.push(verb);
    let n = ui.actions.len();
    if n > ACTIONS_KEPT {
        ui.actions.drain(..n - ACTIONS_KEPT);
    }
}

/// Keeps only `[a-z0-9_-]` (and `x` for sizes), at most `max`: page-given words never carry anything else.
fn tag(s: &str, max: usize) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(max)
        .collect::<String>()
        .to_ascii_lowercase()
}

/// The auto-context a feedback report carries (a JSON object, a few hundred
/// bytes): build, Keep level, screen, GPU tier, screen size, save contract, the
/// cloud step and the last actions by name. Never card contents or typed text.
pub fn feedback_meta(w: &World, screen: &str, size: &str, tier: &str) -> String {
    let keep = w.resource::<Town>().town_hall_level();
    let actions: Vec<String> = w.resource::<Ui>().actions.iter().map(|a| format!("\"{}\"", tag(a, 20))).collect();
    let step = format!("{:?}", w.resource::<cloud::Cloud>().step).to_ascii_lowercase();
    format!(
        "{{\"build\":\"{}\",\"keep\":{keep},\"screen\":\"{}\",\"gpu_tier\":\"{}\",\"screen_size\":\"{}\",\"save_contract\":{SAVE_CONTRACT},\"cloud\":\"{step}\",\"actions\":[{}]}}",
        tag(BUILD, 40),
        tag(screen, 24),
        tag(tier, 12),
        tag(size, 12),
        actions.join(",")
    )
}

/// `feedback <kind> <w>x<h> <gpu tier> <screen> <text>`: the lightbulb panel's Send.
fn feedback(w: &mut World, rest: &str) {
    let mut f = rest.splitn(5, ' ');
    let (Some(kind), Some(size), Some(tier), Some(screen), Some(text)) = (f.next(), f.next(), f.next(), f.next(), f.next())
    else {
        return;
    };
    let meta = feedback_meta(w, screen, size, tier);
    cloud::queue_feedback(w, kind, text, meta);
}

/// Village milliseconds: world time plus time away.
pub fn now_ms(w: &World) -> u64 {
    w.tick() * 1000 / u64::from(w.hz()) + w.resource::<Clock>().offline_ms
}

/// Lets `ms` pass at once, as if the player had been away.
pub fn away(w: &mut World, ms: u64) {
    w.resource_mut::<Clock>().offline_ms += ms;
    let now = now_ms(w);
    w.resource_mut::<Town>().settle(now);
}

/// Sends the village to the page to keep, when it changed or every few
/// seconds. Format: `save v1|<village ms>|<town>`; the page appends
/// `@<real wall-clock ms>` when it keeps it.
fn save(w: &mut World) {
    // The full-base preview must not write over the village the page kept.
    if w.resource::<FullBaseDemo>().on {
        return;
    }
    let blocked = {
        let ui = w.resource::<Ui>();
        !ui.loaded || ui.load_failed
    };
    if blocked {
        return;
    }
    let now = now_ms(w);
    let town = w.resource::<Town>().encode();
    let (changed, due) = {
        let s = w.resource::<Shown>();
        let old_town = s.last_save.rsplit('|').next().unwrap_or("");
        (old_town != town, now >= s.last_save_ms + SAVE_EVERY_MS)
    };
    if !changed && !due {
        return;
    }
    let text = format!("save {SAVE_PREFIX}|{now}|{town}");
    w.emit(text.clone());
    let wall = wall_ms(w);
    cloud::kept(w, &format!("{SAVE_PREFIX}|{now}|{town}@{wall}"));
    let mut s = w.resource_mut::<Shown>();
    s.last_save = text;
    s.last_save_ms = now;
}

/// Restores what the page kept. The page sends `<real wall ms now>` and then
/// what it kept, `v1|<village ms>|<town>@<real wall ms then>` (or nothing).
/// The real time between the two is time away. Nothing kept starts fresh.
/// Something kept that can't be read also plays a fresh village, but never
/// saves or uploads over the kept text (`Ui::load_failed`); returns whether a
/// village loaded.
pub fn load(w: &mut World, text: &str) -> bool {
    w.resource_mut::<Ui>().loaded = true;
    let mut parts = text.splitn(2, ' ');
    let wall_now: f64 = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
    let kept = parts.next().unwrap_or("").trim();
    if kept.is_empty() {
        fresh_from_now(w);
        return false;
    }
    let Some((then, wall_then, town)) = read_kept(kept) else {
        w.resource_mut::<Ui>().load_failed = true;
        // The cloud copy (if any) may be readable: take it whatever its time.
        w.resource_mut::<cloud::Cloud>().take_cloud = true;
        toast(w, LOAD_FAILED);
        return false;
    };
    w.resource_mut::<cloud::Cloud>().local_wall = wall_then;
    w.resource_mut::<Ui>().load_failed = false;
    w.insert_resource(town);
    // Continue village time from where it stopped, then add the real time away.
    let tick_ms = w.tick() * 1000 / u64::from(w.hz());
    w.resource_mut::<Clock>().offline_ms = then.saturating_sub(tick_ms);
    let gap = wall_now - wall_then;
    if gap >= 1000.0 && gap.is_finite() {
        away(w, gap as u64);
    }
    let mut ui = w.resource_mut::<Ui>();
    ui.selected = 0;
    ui.moving = 0;
    ui.move_row.clear();
    ui.placing.clear();
    // The HUD's Gold and Grain show the loaded village's at once: no count up
    // from the fresh village's 750 (onboarding B: a title restore's flash).
    ui.shown_set = false;
    drop(ui);
    // A village that arrives mid-carry (the cloud's copy adopted) drops
    // nothing: what was carried may not exist in it. An edit in hand ends
    // unsaved for the same reason (its plan is of the old village).
    *w.resource_mut::<Lift>() = Lift::default();
    edit::end(w);
    true
}

/// Onboarding A4: a new player's village ran behind the title before Play
/// (its Keep trickling into storage, its Mint and Farm filling). Nothing was
/// kept, so the village starts now: a village still as `Town::new` made it
/// (whatever time ran) is made again with every clock marked now; any other
/// (a test's) keeps its buildings, with every idle production clock marked now
/// and nothing banked. Only the nothing-kept `load` comes here, never the
/// unreadable-kept path. The save format is unchanged.
pub fn fresh_from_now(w: &mut World) {
    let now = now_ms(w);
    let untouched = {
        let t = w.resource::<Town>();
        let mut a = t.clone();
        let mut b = Town::new();
        for x in a.buildings.iter_mut().chain(b.buildings.iter_mut()) {
            x.mark = 0;
            x.banked_milli = 0;
        }
        (a.gold, a.elixir) = (b.gold, b.elixir);
        a == b
    };
    if untouched {
        let mut town = Town::new();
        for b in &mut town.buildings {
            b.mark = now;
        }
        w.insert_resource(town);
        return;
    }
    let mut t = w.resource_mut::<Town>();
    for b in &mut t.buildings {
        if !b.busy() && b.mark < now && b.mark != economy::TRICKLE_PAUSED {
            b.mark = now;
            b.banked_milli = 0;
        }
    }
}

/// A kept save `v1|<village ms>|<town>@<wall ms>` (or v2) read back: the
/// village time, the wall time it was kept, and the village.
pub fn read_kept(kept: &str) -> Option<(u64, f64, Town)> {
    let (body, wall_then) = kept.rsplit_once('@')?;
    let mut f = body.splitn(3, '|');
    // v1 saves (no army) still load; Town::decode reads every format.
    let (Some("v1" | "v2"), Some(then), Some(town)) = (f.next(), f.next(), f.next()) else {
        return None;
    };
    Some((then.parse::<u64>().ok()?, wall_then.parse::<f64>().ok()?, Town::decode(town)?))
}

/// A later session's wall clock, ahead of what this world believes, is time away.
fn observe_epoch(w: &mut World, epoch: f64) {
    if epoch <= 0.0 {
        return;
    }
    let (seen, seen_tick) = {
        let c = w.resource::<Clock>();
        (c.epoch, c.epoch_tick)
    };
    if seen == epoch {
        return;
    }
    if seen > 0.0 {
        let believed =
            seen + (w.tick() - seen_tick.min(w.tick())) as f64 * 1000.0 / f64::from(w.hz());
        let gap = epoch - believed;
        if gap >= 1000.0 {
            away(w, gap as u64);
        }
    }
    let tick = w.tick();
    let mut c = w.resource_mut::<Clock>();
    c.epoch = epoch;
    c.epoch_tick = tick;
}

/// A drop the battle refused: say why, and when it was too close to a
/// building, flash the no-drop mask so the player sees where they can't.
fn refused_drop(w: &mut World, why: String) {
    // F-08: the battle's own word for a tile off its grid, said as the player needs it.
    let why = if why == "Off the map" { TOO_FAR.to_string() } else { why };
    if why.starts_with("Too close") || why.starts_with("Too far") {
        let now = now_ms(w);
        let mut ui = w.resource_mut::<Ui>();
        ui.mask_flash_until = now + MASK_FLASH_MS;
        ui.mask_tap_at = now;
    }
    toast(w, why);
}

/// How see-through the other buildings are while one is placed or moved
/// (their opacity; Batch A1, owner 12-10: a bit subtler than 0.35).
pub const FADED: f32 = 0.55;

/// How long a refused drop shows the no-drop mask bright.
pub const MASK_FLASH_MS: u64 = 1200;
/// Clash's border (owner, art 1b): the mask shows until the raid's first drop,
/// then fades out over `MASK_FADE_MS`; a refused drop shows it whole again for
/// `MASK_HOLD_MS` (each refusal starts that again), then it fades out again.
pub const MASK_HOLD_MS: u64 = 2000;
pub const MASK_FADE_MS: u64 = 500;

/// How much of the no-drop mask shows now (1 whole, 0 hidden): whole before
/// the raid's first drop, `dropped_at` and `tapped_at` as `Ui::mask_drop_at`
/// and `Ui::mask_tap_at`. Drawing only: drops are refused in the mask either way.
pub fn mask_alpha(now: u64, dropped_at: u64, tapped_at: u64) -> f32 {
    if dropped_at == 0 {
        return 1.0;
    }
    let left = |from: u64, hold: u64| -> f32 {
        if from == 0 || now < from {
            return if from == 0 { 0.0 } else { 1.0 };
        }
        let t = now - from;
        if t <= hold {
            1.0
        } else if t >= hold + MASK_FADE_MS {
            0.0
        } else {
            1.0 - (t - hold) as f32 / MASK_FADE_MS as f32
        }
    };
    left(dropped_at, 0).max(left(tapped_at, MASK_HOLD_MS))
}

/// The raid's mask alpha now (`mask_alpha`), noting its first drop's time.
fn raid_mask_alpha(w: &mut World, now: u64) -> f32 {
    let dropped = w.resource::<fight::Fight>().battle.as_ref().is_some_and(|b| !b.units.is_empty());
    let mut ui = w.resource_mut::<Ui>();
    if !dropped {
        ui.mask_drop_at = 0;
    } else if ui.mask_drop_at == 0 {
        ui.mask_drop_at = now.max(1);
    }
    mask_alpha(now, ui.mask_drop_at, ui.mask_tap_at)
}

/// A raid's no-drop tiles, each once, by row then column: exactly the tiles
/// `Battle::can_deploy` refuses as too close (`battle::no_drop_grid`: every
/// building's and standing wall's footprint and the ring round it; a hidden
/// trap never blocks). Drawing only: the rule lives in battle.rs.
pub fn no_drop_tiles(targets: &[battle::Target]) -> Vec<(i32, i32)> {
    let on = battle::no_drop_grid(targets);
    field_tiles().filter(|&(x, z)| on[battle::field_index(x, z)]).collect()
}

/// Every battlefield tile (the plot and the drop strip round it), by row then column.
pub fn field_tiles() -> impl Iterator<Item = (i32, i32)> {
    let span = -battle::STRIP..GRID + battle::STRIP;
    span.clone().flat_map(move |z| span.clone().map(move |x| (x, z)))
}

/// Battle round 6: the no-drop area's outline, merged. Every tile side
/// between a no-drop tile and a free one (or the battlefield's edge: the
/// drop strip's outer edge, never the plot's), joined into
/// straight runs: (`along_x`, line, first, length). A run along x lies on the
/// line z = `line` from x = `first`; one along z on x = `line` from z = `first`.
/// One outline round the whole area: no edge inside it, none twice.
pub fn mask_outline(strips: &[(i32, i32, i32)]) -> Vec<(bool, i32, i32, i32)> {
    let (lo, hi) = (-battle::STRIP, GRID + battle::STRIP);
    let mut on = vec![false; (battle::FIELD * battle::FIELD) as usize];
    for &(x, z, n) in strips {
        for t in x..x + n {
            on[battle::field_index(t, z)] = true;
        }
    }
    let at = |x: i32, z: i32| battle::on_field(x, z) && on[battle::field_index(x, z)];
    let mut out: Vec<(bool, i32, i32, i32)> = Vec::new();
    for along_x in [true, false] {
        for line in lo..=hi {
            let mut run: Option<(i32, i32)> = None;
            for k in lo..=hi {
                // Along x: the side between rows line - 1 and line at column k;
                // along z: between columns line - 1 and line at row k.
                let edge = k < hi && if along_x { at(k, line) != at(k, line - 1) } else { at(line, k) != at(line - 1, k) };
                match (edge, run) {
                    (true, None) => run = Some((k, 1)),
                    (true, Some((s, n))) => run = Some((s, n + 1)),
                    (false, Some((s, n))) => {
                        out.push((along_x, line, s, n));
                        run = None;
                    }
                    (false, None) => {}
                }
            }
        }
    }
    out
}

/// How wide the red outline is drawn (tiles).
pub const MASK_LINE: f32 = 0.12;

/// The mask's strips: each run of side-by-side tiles in a row as
/// (first x, z, length). Strips never overlap; together they cover each tile once.
pub fn mask_strips(tiles: &[(i32, i32)]) -> Vec<(i32, i32, i32)> {
    let mut out: Vec<(i32, i32, i32)> = Vec::new();
    for &(x, z) in tiles {
        match out.last_mut() {
            Some(last) if last.1 == z && last.0 + last.2 == x => last.2 += 1,
            _ => out.push((x, z, 1)),
        }
    }
    out
}

/// The raid's mask now: its strips and whether it flashes bright, or None
/// when it is hidden (no raid, the battle over, or a spell picked: a spell
/// casts anywhere).
pub fn raid_mask(w: &World, now: u64) -> Option<(Vec<(i32, i32, i32)>, bool)> {
    let f = w.resource::<fight::Fight>();
    let b = f.battle.as_ref()?;
    let spell = (f.troop as usize) >= TROOPS.len() && (f.troop as usize) < TROOPS.len() + SPELLS.len();
    if b.over || spell || f.defend {
        return None;
    }
    let flash = now < w.resource::<Ui>().mask_flash_until;
    Some((mask_strips(&no_drop_tiles(&b.targets)), flash))
}

/// The no-drop mask's faint red wash: the no-drop tiles minus every
/// building's and wall's own footprint (never a trap's), as `mask_strips`. Batch A12
/// (owner 12-10, red diagonal stripes on buildings mid-raid): the wash lay at
/// the painted buildings' pad height (`paint::PAD_Y`) right under each
/// painting's ground quad, so the two fought for the same depth and the red
/// showed through the painting in diagonal stripes. It now never lies under
/// a building at all, and sits a little below the pads. Drawing only.
pub fn wash_strips(targets: &[battle::Target]) -> Vec<(i32, i32, i32)> {
    let mut under = vec![false; (battle::FIELD * battle::FIELD) as usize];
    for t in targets {
        // A hidden trap leaves no hole (that would show where it is).
        if t.kind.is_trap() {
            continue;
        }
        let s = t.kind.size();
        for z in t.z.max(-battle::STRIP)..(t.z + s).min(GRID + battle::STRIP) {
            for x in t.x.max(-battle::STRIP)..(t.x + s).min(GRID + battle::STRIP) {
                under[battle::field_index(x, z)] = true;
            }
        }
    }
    let tiles: Vec<(i32, i32)> = no_drop_tiles(targets).into_iter().filter(|&(x, z)| !under[battle::field_index(x, z)]).collect();
    mask_strips(&tiles)
}

/// The wash's height: over the grass and the 3D buildings' bases (0.012),
/// under the painted pads (`paint::PAD_Y`) and the outline (0.03).
pub const WASH_Y: f32 = 0.014;

/// Draws the no-drop mask: a very faint red wash over the area and one
/// merged red outline round it (Clash's border), just over the ground; both
/// bright for a moment after a refused drop. Redrawn only when it changes.
fn draw_mask(w: &mut World, now: u64) {
    let shown = raid_mask_alpha(w, now);
    // Faded right out: nothing drawn (drops are still refused there).
    let mask = raid_mask(w, now).filter(|_| shown > 0.0);
    // In twentieths, so a fade redraws it a few times, not every frame.
    let k = (shown * 20.0).round() / 20.0;
    let sig = match &mask {
        Some((strips, flash)) => format!("{flash}{k}{strips:?}"),
        None => String::new(),
    };
    if w.resource::<Shown>().mask_sig == sig {
        return;
    }
    let old = std::mem::take(&mut w.resource_mut::<Shown>().mask);
    for e in old {
        w.despawn(e);
    }
    let mut parts = Vec::new();
    if let Some((strips, flash)) = mask {
        let half = GRID as f32 / 2.0;
        let (alpha, glow) = if flash { (0.32, 0.4) } else { (0.1, 0.12) };
        let alpha = alpha * k;
        let wash = w.resource::<fight::Fight>().battle.as_ref().map(|b| wash_strips(&b.targets)).unwrap_or_default();
        for &(x, z, n) in &wash {
            let cx = x as f32 + n as f32 / 2.0 - half;
            let cz = z as f32 + 0.5 - half;
            parts.push(w.spawn((
                Transform::at(cx, WASH_Y, cz),
                Mesh::plane(n as f32, 1.0),
                Material::hex("#e53935").emissive(glow, 0.03, 0.03).alpha(alpha),
            )));
        }
        let (line_alpha, line_glow) = if flash { (1.0, 0.8) } else { (0.85, 0.45) };
        let line_alpha = line_alpha * k;
        for (along_x, line, first, n) in mask_outline(&strips) {
            let (len, at) = (n as f32 + MASK_LINE, first as f32 + n as f32 / 2.0 - half);
            let (cx, cz, sx, sz) = if along_x { (at, line as f32 - half, len, MASK_LINE) } else { (line as f32 - half, at, MASK_LINE, len) };
            parts.push(w.spawn((
                Transform::at(cx, 0.03, cz),
                Mesh::plane(sx, sz),
                Material::hex("#ff3b30").emissive(line_glow, 0.05, 0.04).alpha(line_alpha),
            )));
        }
    }
    let mut shown = w.resource_mut::<Shown>();
    shown.mask = parts;
    shown.mask_sig = sig;
}

pub fn toast(w: &mut World, msg: impl Into<String>) {
    let now = now_ms(w);
    let msg = msg.into();
    let raiding = fight::active(w);
    let mut ui = w.resource_mut::<Ui>();
    // Wave 4: one toast lane, a queue. Under the chest moment a different line
    // waits its turn. Otherwise the newest line (the answer to what the player
    // just did) shows at once, and one it cut short before its least time goes
    // back to the head of the queue, so it still gets read. The same line just
    // stays longer.
    let fresh = !ui.toast.is_empty() && now < ui.toast_until && now < ui.toast_until.saturating_sub(TOAST_MS) + TOAST_MIN_MS;
    let waiting = ui.toast_held && ui.chest_open && !raiding;
    if waiting && ui.toast != msg {
        if !ui.toast_queue.contains(&msg) && ui.toast_queue.len() < TOAST_QUEUE {
            ui.toast_queue.push(msg);
        }
        return;
    }
    if fresh && ui.toast != msg {
        let cut = std::mem::take(&mut ui.toast);
        ui.toast_queue.retain(|m| *m != cut && *m != msg);
        ui.toast_queue.insert(0, cut);
        ui.toast_queue.truncate(TOAST_QUEUE);
    }
    ui.toast = msg;
    ui.toast_until = now + TOAST_MS;
    // The chest moment shows only at home; a toast said under it waits for it.
    ui.toast_held = ui.chest_open && !raiding;
}

/// How long a toast shows, the least it shows before a queued one takes its
/// place, and how many wait at most (wave 4).
pub const TOAST_MS: u64 = 2500;
pub const TOAST_MIN_MS: u64 = 1200;
pub const TOAST_QUEUE: usize = 3;

/// Each tick: the next queued toast, once the one showing has had its time
/// (never while the chest moment holds them).
fn toasts_step(w: &mut World) {
    let now = now_ms(w);
    let raiding = fight::active(w);
    let mut ui = w.resource_mut::<Ui>();
    if ui.toast_queue.is_empty() || (ui.chest_open && !raiding) {
        return;
    }
    let shown_for = now.saturating_sub(ui.toast_until.saturating_sub(TOAST_MS));
    if now >= ui.toast_until || shown_for >= TOAST_MIN_MS {
        let next = ui.toast_queue.remove(0);
        ui.toast = next;
        ui.toast_until = now + TOAST_MS;
        ui.toast_held = false;
    }
}

/// The chest moment opened (the world told the page `chest …`) or closed (`chest done`).
pub fn chest_moment(w: &mut World, open: bool) {
    let now = now_ms(w);
    let mut ui = w.resource_mut::<Ui>();
    ui.chest_open = open;
    // A toast still showing when the chest opens waits too.
    if open && now < ui.toast_until {
        ui.toast_held = true;
    }
    if !open && ui.toast_held {
        ui.toast_held = false;
        ui.toast_until = now + TOAST_MS;
    }
}

/// A raid starts (a level or another player's village) with nothing
/// placed or selected; its army is the one "Train last army" brings back.
pub fn raid_started(w: &mut World) {
    let army = w.resource::<Town>().army.clone();
    {
        let mut ui = w.resource_mut::<Ui>();
        ui.last_army = army;
        ui.stars_seen = 0;
    }
    clear_hands(w);
    edit::end(w);
}

/// The full-base preview: a Keep 7 bot village (walls, upgraded buildings,
/// defences) plus one of every troop and the hero standing in the near
/// foreground. The page asks with `demo fullbase` from `?demo=full-base`.
fn full_base_demo(w: &mut World, now: u64) {
    edit::end(w);
    clear_hands(w);
    {
        let mut town = w.resource_mut::<Town>();
        bots::dev_village(&mut town, 7, now);
        town.dev_rich();
        town.dev_mixed(now);
    }
    w.resource_mut::<FullBaseDemo>().on = true;
    let zoom = zoom_for(&w.resource::<Town>());
    let pose = {
        let mut v = w.resource_mut::<CamView>();
        v.zoom = zoom;
        v.auto = true;
        v.pan_x = 0.0;
        v.pan_z = 0.0;
        camera_pose(&v)
    };
    *w.require_mut::<Transform>("camera") = pose;
    draw(w);
    parade(w);
}

/// Eight spots in the near foreground (toward the camera, +x and +z), so the
/// troops read in front of the base on a landscape phone.
fn parade_spots() -> Vec<(f32, f32)> {
    let dist = 11.0;
    let right = std::f32::consts::FRAC_1_SQRT_2;
    (0..8)
        .map(|i| {
            let along = (i as f32 - 3.5) * 1.7;
            (dist * right + along * right, dist * right - along * right)
        })
        .collect()
}

/// One of each troop, and the hero at the head of the line. Drawing only.
fn parade(w: &mut World) {
    let old = {
        let mut demo = w.resource_mut::<FullBaseDemo>();
        demo.hero = None;
        std::mem::take(&mut demo.units)
    };
    for e in old {
        w.despawn(e);
    }
    let yaw = std::f32::consts::FRAC_PI_4;
    let mut units = Vec::new();
    let mut hero = None;
    for (i, (px, pz)) in parade_spots().into_iter().enumerate() {
        if i == 0 {
            let (model, scale, clips) = fight::hero_look();
            let scale = scale * fight::HERO_SCALE;
            let mut t = Transform::at(px, 0.0, pz).with_scale(scale);
            t.rotation = Quat::from_rotation_y(yaw);
            let e = w.spawn((t, Mesh::asset(model), Animation::play(clips[0])));
            hero = Some(e);
            units.push(e);
        } else {
            let troop = TROOPS[i - 1];
            let (model, scale, clips) = fight::troop_look(troop);
            let y = if troop.flies() { fight::FLY_HEIGHT } else { 0.0 };
            let mut t = Transform::at(px, y, pz).with_scale(scale);
            t.rotation = Quat::from_rotation_y(yaw);
            let e = w.spawn((t, Mesh::asset(model), Animation::play(clips[0])));
            if troop.flies() {
                fight::balloon_parts(w, e, scale, fight::FLY_HEIGHT);
            }
            units.push(e);
        }
    }
    let mut demo = w.resource_mut::<FullBaseDemo>();
    demo.units = units;
    demo.hero = hero;
}

pub(crate) fn clear_hands(w: &mut World) {
    let mut ui = w.resource_mut::<Ui>();
    ui.placing.clear();
    ui.selected = 0;
    ui.moving = 0;
    ui.move_row.clear();
    ui.row.clear();
    ui.chain = None;
    ui.get_for.clear();
    drop(ui);
    *w.resource_mut::<Lift>() = Lift::default();
}

/// This device's village moved to another one by a restore code (`cloud::Step::Moved`).
pub fn moved_away(w: &World) -> bool {
    w.resource::<cloud::Cloud>().step == cloud::Step::Moved
}

/// One HUD command: `buy goldmine`, `place`, `cancel`, `upgrade`, `collect`,
/// `collectall`, `skip gems`, `skip knowledge`, `review`, `away 60`, `tap 12 7`.
pub fn command(w: &mut World, cmd: &str) {
    // Input 1: `repeat train <troop>` / `repeat brew <spell>` (a Train Army card
    // pressed) queues one now and repeats while held; `repeat off` (released)
    // stops it. Any other command (but a click's sound) stops it too.
    if let Some(rest) = cmd.strip_prefix("repeat ") {
        return repeat_start(w, rest.trim());
    }
    let verb = cmd.split_whitespace().next().unwrap_or("");
    if !NOT_ACTIONS.contains(&verb) && w.try_resource::<Repeat>().is_some_and(|r| !r.cmd.is_empty()) {
        *w.resource_mut::<Repeat>() = Repeat::default();
    }
    // `cred <email> <password>`: two words, so read before the one-word parse.
    if let Some(rest) = cmd.strip_prefix("cred ") {
        return cloud::set_cred(w, rest);
    }
    if let Some(rest) = cmd.strip_prefix("feedback ") {
        return feedback(w, rest);
    }
    // Settings' old "Report a bug" (kept for any page that still sends it): a broken report.
    if let Some(text) = cmd.strip_prefix("bug ") {
        let meta = feedback_meta(w, "settings", "", "");
        cloud::queue_feedback(w, "broken", text, meta);
        return;
    }
    if cmd == "chest done" {
        return chest_moment(w, false);
    }
    // Onboarding A2: the title's slow camera drift behind a new player's
    // village (`drift on`), and home again at Play (`drift off`).
    if cmd == "drift on" || cmd == "drift off" {
        w.resource_mut::<CamView>().drift_on = cmd == "drift on";
        return;
    }
    // Settings' "Erase my data": the confirm window opening clears its old line.
    if cmd == "erase clear" {
        let mut c = w.resource_mut::<cloud::Cloud>();
        if c.erase_note != cloud::ERASING {
            c.erase_note.clear();
        }
        return;
    }
    // The page kept an erase that went out before it was closed (`erasePending`).
    if cmd == "erase pending" {
        let mut c = w.resource_mut::<cloud::Cloud>();
        c.erase_sent = true;
        c.erase_unsure = true;
        return;
    }
    if let Some(word) = cmd.strip_prefix("erase ") {
        return cloud::ask_erase(w, word.trim());
    }
    if cmd == "restorecode" {
        return cloud::ask_code(w);
    }
    // Sound (sfx.rs): the Settings switches and a button's tap.
    if sfx::command(w, cmd) {
        return;
    }
    if let Some(code) = cmd.strip_prefix("restore ") {
        return cloud::claim(w, code);
    }
    // M-03: this village moved to another device (a restore code). Play here would
    // be lost, so nothing changes the village any more: the page shows a blocking
    // card (Reload, or a restore code). Only the page's own messages still land.
    if moved_away(w) && !matches!(cmd.split_whitespace().next().unwrap_or(""), "tz" | "devmode" | "kept" | "pvpkeep" | "trophies" | "pvpvoid") {
        return;
    }
    if cmd == "anki link" {
        return cloud::ask_anki_code(w);
    }
    if let Some(token) = cmd.strip_prefix("anki claim ") {
        return cloud::claim_anki(w, token);
    }
    // Onboarding B: the guided tour's world pieces (tut.rs).
    if tut::command(w, cmd) {
        return;
    }
    if friends::command(w, cmd) {
        return;
    }
    if dlog::command(w, cmd) {
        return;
    }
    if cmd == "study open" || cmd == "study close" {
        return cloud::watch_anki(w, cmd == "study open");
    }
    if pvp::command(w, cmd) {
        return;
    }
    if edit::command(w, cmd) {
        return;
    }
    let now = now_ms(w);
    let mut words = cmd.split_whitespace();
    let verb = words.next().unwrap_or("");
    let arg = words.next().unwrap_or("");
    // V-12: no raid while a building floats (placed or moved): finish it first.
    if verb == "attack" && (w.resource::<Ui>().moving != 0 || !w.resource::<Ui>().placing.is_empty()) {
        return toast(w, "Place or cancel the building you're moving first");
    }
    match fight::command(w, verb, arg) {
        Err(why) => return toast(w, why),
        Ok(true) => {
            if verb == "attack" {
                raid_started(w);
            } else {
                clear_hands(w);
            }
            return;
        }
        // During a raid, village commands (buy, upgrade, skip…) do nothing;
        // a tap drops the selected troop.
        Ok(false) if fight::active(w) => {
            if verb == "tap" {
                let z = words.next().and_then(|s| s.parse().ok());
                if let (Ok(x), Some(z)) = (arg.parse(), z) {
                    if let Err(why) = fight::deploy_at(w, x, z) {
                        refused_drop(w, why);
                    }
                }
            }
            return;
        }
        Ok(false) => {}
    }
    let selected = w.resource::<Ui>().selected;
    let pay_of = |word: &str| if word == "knowledge" { Pay::Knowledge } else { Pay::Gems };
    match verb {
        "buy" => {
            let Some(kind) = Kind::from_key(arg) else { return };
            lift_new(w, kind);
        }
        // Step 5.6, buy what you're missing: `getfor upgrade|row|<kind>`
        // opens the "Get N gold" popup; `getpay gems|knowledge` buys exactly
        // what is short and carries on (the upgrade starts, the new building
        // lifts); `getclose` closes it.
        "getfor" => {
            let offer = offer_for(&w.resource::<Town>(), selected, &w.resource::<Ui>().row, arg);
            // V-11: an offer that can't be bought (storage can't hold it) says why at
            // once instead of opening a popup of greyed 0/0 buttons.
            match offer {
                Some(o) if !o.reason.is_empty() => toast(w, o.reason),
                Some(o) if o.n > 0 => w.resource_mut::<Ui>().get_for = arg.into(),
                _ => {}
            }
        }
        "getclose" => w.resource_mut::<Ui>().get_for.clear(),
        "getpay" => {
            let what = std::mem::take(&mut w.resource_mut::<Ui>().get_for);
            let Some((r, n)) = missing(&w.resource::<Town>(), selected, &w.resource::<Ui>().row, &what) else { return };
            let bought = w.resource_mut::<Town>().buy_resource(r, n, pay_of(arg));
            if let Err(why) = bought {
                w.resource_mut::<Ui>().get_for = what;
                return toast(w, why);
            }
            carry_on(w, &what, now);
        }
        // The Store's Resources tab: `fill gold|grain gems|knowledge 10|50|100`.
        "fill" => {
            let r = if arg == "gold" { Res::Gold } else { Res::Elixir };
            let pay = pay_of(words.next().unwrap_or(""));
            let pct = words.next().and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
            let n = w.resource::<Town>().fill_amount(r, pct);
            let done = n.and_then(|n| w.resource_mut::<Town>().buy_resource(r, n, pay).map(|_| n));
            match done {
                Ok(n) => toast(w, format!("+{} {}", screens::num(u64::from(n)), if r == Res::Gold { "gold" } else { "grain" })),
                Err(why) => toast(w, why),
            }
        }
        // All masons busy (Clash): `busystart upgrade|<kind> gems|knowledge`
        // finishes the job that ends soonest and starts this one, one charge.
        "busystart" => {
            let pay = pay_of(words.next().unwrap_or(""));
            if arg == "upgrade" {
                let done = w.resource_mut::<Town>().finish_soonest_then(now, pay, |t| t.upgrade(selected, now));
                if let Err(why) = done {
                    toast(w, why);
                }
            } else if let Some(kind) = Kind::from_key(arg) {
                let done = w.resource_mut::<Town>().finish_soonest_then(now, pay, |t| t.can_buy(kind));
                match done {
                    Ok(()) => lift_new(w, kind),
                    Err(why) => toast(w, why),
                }
            }
        }
        // The Move button: the selected building lifts where it stands.
        "lift" => {
            let at = w.resource::<Town>().get(selected).map(|b| (b.x, b.z));
            let placing = !w.resource::<Ui>().placing.is_empty();
            if let (Some((x, z)), false) = (at, placing) {
                let mut ui = w.resource_mut::<Ui>();
                // After Select row the whole row lifts as one piece.
                ui.move_row = if ui.row.len() > 1 && ui.row.contains(&selected) { std::mem::take(&mut ui.row) } else { Vec::new() };
                ui.row.clear();
                ui.moving = selected;
                ui.move_x = x;
                ui.move_z = z;
                ui.move_turn = 0;
                // Batch A5 (owner 12-10): Move never pans or recentres the map (it
                // used to, V-02, whenever the building sat outside the screen's middle).
            }
        }
        // Rotate while a lifted wall row floats (owner 2026-12-03 #11): a
        // quarter turn about its middle. It may land on something (then ✓
        // greys with why, as for a drag); off the map it refuses.
        "rotatemove" => {
            let (id, x, z, turn, row) = {
                let ui = w.resource::<Ui>();
                (ui.moving, ui.move_x, ui.move_z, ui.move_turn, ui.move_row.clone())
            };
            if id == 0 || row.len() < 2 {
                return;
            }
            let spot = w.resource::<Town>().turn_row_spot(&row, id, x, z, turn);
            match spot {
                Ok((nx, nz)) => {
                    let mut ui = w.resource_mut::<Ui>();
                    ui.move_turn = (turn + 1) % 4;
                    ui.move_x = nx;
                    ui.move_z = nz;
                }
                Err(why) => toast(w, format!("Can't turn it: {}", why.to_lowercase())),
            }
        }
        // ✓ while moving: the building lands where it floats, if it fits.
        "place" if w.resource::<Ui>().moving != 0 => {
            let (id, x, z, turn) = {
                let ui = w.resource::<Ui>();
                (ui.moving, ui.move_x, ui.move_z, ui.move_turn)
            };
            let row = w.resource::<Ui>().move_row.clone();
            let moved = if row.is_empty() {
                w.resource_mut::<Town>().move_to(id, x, z)
            } else {
                w.resource_mut::<Town>().move_row_turned(&row, id, x, z, turn)
            };
            match moved {
                Ok(()) => {
                    w.resource_mut::<Ui>().moving = 0;
                    w.resource_mut::<Ui>().move_row.clear();
                    *w.resource_mut::<Lift>() = Lift::default();
                    // The view stays put under the player's hand: a village
                    // rearranged by hand no longer eases its zoom to fit.
                    w.resource_mut::<CamView>().auto = false;
                }
                Err(why) => toast(w, format!("Can't go there: {}", why.to_lowercase())),
            }
        }
        "place" => {
            let (key, x, z) = {
                let ui = w.resource::<Ui>();
                (ui.placing.clone(), ui.ghost_x, ui.ghost_z)
            };
            let Some(kind) = Kind::from_key(&key) else { return };
            let tour = tut::active(w);
            let placed = w.resource_mut::<Town>().place(kind, x, z, now);
            match placed {
                // Walls keep chaining (Clash): the next piece waits lifted
                // beside the last, the way the chain runs, until ✗ or the
                // Keep's limit.
                Ok(_) if kind == Kind::Wall => {
                    let (last, dir) = {
                        let ui = w.resource::<Ui>();
                        (ui.chain, ui.chain_dir)
                    };
                    let dir = match last {
                        Some((lx, lz)) if (x - lx).abs() + (z - lz).abs() == 1 => (x - lx, z - lz),
                        _ => dir,
                    };
                    // Why the chain ends here, if it does: the Keep's limit, or no room.
                    let (next, why) = {
                        let town = w.resource::<Town>();
                        let th = town.town_hall_level();
                        let (have, max) = (town.count(kind), kind.max_count(th));
                        match town.can_buy(kind) {
                            Err(_) if have >= max && max >= kind.max_count(economy::MAX_LEVEL) => (None, format!("Wall limit reached ({have}/{max})")),
                            Err(_) if have >= max => (None, format!("Wall limit reached ({have}/{max}): upgrade the Keep for more")),
                            Err(e) => (None, e),
                            Ok(()) => match town.next_wall_spot(x, z, dir) {
                                Some(spot) => (Some(spot), String::new()),
                                None => (None, "No room beside the last wall: drag it somewhere free".into()),
                            },
                        }
                    };
                    let mut ui = w.resource_mut::<Ui>();
                    ui.selected = 0;
                    match next {
                        Some((nx, nz)) => {
                            ui.chain = Some((x, z));
                            ui.chain_dir = (nx - x, nz - z);
                            ui.ghost_x = nx;
                            ui.ghost_z = nz;
                        }
                        None => {
                            ui.placing.clear();
                            ui.chain = None;
                        }
                    }
                    drop(ui);
                    *w.resource_mut::<Lift>() = Lift::default();
                    if !why.is_empty() {
                        toast(w, why);
                    }
                }
                Ok(id) => {
                    let mut ui = w.resource_mut::<Ui>();
                    ui.placing.clear();
                    // Nothing is selected after placing, so a double-click on
                    // Place can't land on "Finish now" and spend gems. The tour
                    // (onboarding B) selects it: its next step is that Finish window.
                    ui.selected = if tour { id } else { 0 };
                    drop(ui);
                    *w.resource_mut::<Lift>() = Lift::default();
                }
                Err(why) => toast(w, why),
            }
        }
        // `move <id> <x> <z>`: what a drag does on release, for checks and agents.
        "move" => {
            let mut rest = words.map(|s| s.parse::<i32>().ok());
            let id = arg.parse::<u32>().ok();
            if let (Some(id), Some(Some(x)), Some(Some(z))) = (id, rest.next(), rest.next()) {
                let moved = w.resource_mut::<Town>().move_to(id, x, z);
                if let Err(why) = moved {
                    toast(w, why);
                }
            }
        }
        // ✗ while moving: it goes back where it stands, still selected.
        "cancel" if w.resource::<Ui>().moving != 0 => {
            w.resource_mut::<Ui>().moving = 0;
            w.resource_mut::<Ui>().move_row.clear();
            *w.resource_mut::<Lift>() = Lift::default();
        }
        // The tour's ✓ step: ✗ is refused (the page dims and disables it too).
        "cancel" if tut::locked(w) && !w.resource::<Ui>().placing.is_empty() => {}
        "cancel" => {
            let mut ui = w.resource_mut::<Ui>();
            ui.placing.clear();
            ui.chain = None;
            ui.row.clear();
            ui.selected = 0;
            drop(ui);
            *w.resource_mut::<Lift>() = Lift::default();
        }
        "upgrade" => {
            // `upgrade <id>` names the building the window showed, so it can
            // never upgrade a different one; bare `upgrade` is the selection.
            let id = arg.parse::<u32>().unwrap_or(selected);
            let done = w.resource_mut::<Town>().upgrade(id, now);
            if let Err(why) = done {
                toast(w, why);
            }
        }
        // Walls (step 5.5): Select Row picks the straight run through the
        // selected wall; Upgrade Row raises it all at once for one price;
        // Rotate Row turns it a quarter about the selected wall.
        "selectrow" => {
            let row = w.resource::<Town>().wall_row(selected);
            w.resource_mut::<Ui>().row = row;
        }
        "upgraderow" => {
            let row = w.resource::<Ui>().row.clone();
            let done = w.resource_mut::<Town>().upgrade_row(&row);
            if let Err(why) = done {
                toast(w, why);
            }
        }
        "rotaterow" => {
            let row = w.resource::<Ui>().row.clone();
            let done = w.resource_mut::<Town>().rotate_row(&row, selected);
            match done {
                Ok(()) => w.resource_mut::<CamView>().auto = false,
                Err(why) => toast(w, format!("Can't turn it: {}", why.to_lowercase())),
            }
        }
        // Clash's "Rearm all" (on a trap or the Keep): free.
        "rearm" => {
            let n = w.resource_mut::<Town>().rearm_all();
            if n > 0 {
                toast(w, format!("{n} {} re-armed", if n == 1 { "trap" } else { "traps" }));
            }
        }
        "collect" => {
            let full = storage_full(&w.resource::<Town>(), selected, now);
            let got = w.resource_mut::<Town>().collect(selected, now);
            fly(w, selected, got);
            // V-08: something waits but the storage is full: say so (Clash).
            if got == 0 {
                if let Some(r) = full {
                    toast(w, full_line(r));
                }
            }
        }
        "collectall" => {
            // Each producer's coins fly; the biggest haul's flight shows.
            let ids: Vec<u32> = w.resource::<Town>().buildings.iter().map(|b| b.id).collect();
            let full = ids.iter().find_map(|&id| storage_full(&w.resource::<Town>(), id, now));
            let mut best = (0, 0);
            for id in ids {
                let got = w.resource_mut::<Town>().collect(id, now);
                if got > best.1 {
                    best = (id, got);
                }
            }
            fly(w, best.0, best.1);
            if best.1 == 0 {
                if let Some(r) = full {
                    toast(w, full_line(r));
                }
            }
        }
        // `finish <id> [knowledge]`: the "Finish now?" window's finish, for
        // that building (Crowns unless Knowledge is named).
        "finish" => {
            let Ok(id) = arg.parse::<u32>() else { return };
            let pay = pay_of(words.next().unwrap_or(""));
            let done = w.resource_mut::<Town>().skip(id, now, pay);
            if let Err(why) = done {
                toast(w, why);
            }
        }
        "skip" => {
            let pay = if arg == "gems" { Pay::Gems } else { Pay::Knowledge };
            let done = w.resource_mut::<Town>().skip(selected, now, pay);
            if let Err(why) = done {
                toast(w, why);
            }
        }
        "devmode" => w.resource_mut::<DevMode>().0 = dev_allowed(RELEASE, arg == "on"),
        // Look preview (`?demo=full-base`). Not a dev cheat: no dev buttons,
        // and a release build ignores it. It does not save.
        "demo" if arg == "fullbase" && !RELEASE => full_base_demo(w, now),
        // Heroes: `heroup <key>` recruits a hero (free) or levels it with Lore (instant, no mason).
        "heroup" => {
            let Some(h) = heroes::Hero::from_key(arg) else { return };
            let done = w.resource_mut::<Town>().level_hero(h);
            match done {
                Ok(1) => toast(w, format!("🛡️ The {} joins your village!", h.name())),
                Ok(l) => toast(w, format!("🛡️ {} is now level {l}", h.name())),
                Err(why) => toast(w, why),
            }
        }
        "review" | "dev" if !w.resource::<DevMode>().0 => {}
        "review" => study(w, "knowledge", 1),
        "tz" => {
            if let Ok(m) = arg.parse::<i64>() {
                w.resource_mut::<Tz>().0 = m.clamp(-14 * 60, 14 * 60);
            }
        }
        "train" => {
            let Some(t) = Troop::from_key(arg) else { return };
            let done = w.resource_mut::<Town>().train(t, now);
            if let Err(why) = done {
                toast(w, why);
            }
        }
        // Step 5.5 research, in the Scholar's Hall: `research <troop>`
        // starts one; `researchfinish` pays Crowns; `researchcancel` gives
        // half the Grain back.
        "research" => {
            let done = match (Troop::from_key(arg), Spell::from_key(arg)) {
                (Some(t), _) => w.resource_mut::<Town>().start_research(t, now),
                (None, Some(sp)) => w.resource_mut::<Town>().start_spell_research(sp, now),
                _ => return,
            };
            if let Err(why) = done {
                toast(w, why);
            }
        }
        // Keep 2-5 pack piece 5, the Chapel: `brew <spell>` queues one,
        // `unbrew <i>` takes queued spell i out (refunded), `brewfinish
        // gems|knowledge` finishes the whole brewing queue now.
        "brew" => {
            let Some(sp) = Spell::from_key(arg) else { return };
            let done = w.resource_mut::<Town>().brew(sp, now);
            if let Err(why) = done {
                toast(w, why);
            }
        }
        "unbrew" => {
            if let Ok(i) = arg.parse::<usize>() {
                let _ = w.resource_mut::<Town>().cancel_brew(i, now);
            }
        }
        "brewfinish" => {
            let done = w.resource_mut::<Town>().finish_brewing(now, pay_of(arg));
            if let Err(why) = done {
                toast(w, why);
            }
        }
        // Finish the whole training queue now: `trainfinish gems|knowledge`.
        "trainfinish" => {
            let done = w.resource_mut::<Town>().finish_training(now, pay_of(arg));
            if let Err(why) = done {
                toast(w, why);
            }
        }
        "researchfinish" => {
            let done = w.resource_mut::<Town>().finish_research_with(now, pay_of(arg));
            if let Err(why) = done {
                toast(w, why);
            }
        }
        "researchcancel" => {
            let done = w.resource_mut::<Town>().cancel_research(now);
            match done {
                Ok(n) => toast(w, format!("Research stopped: {} grain back", screens::num(u64::from(n)))),
                Err(why) => toast(w, why),
            }
        }
        "trainlast" => {
            let last = w.resource::<Ui>().last_army.clone();
            let plan = last_army_plan(&w.resource::<Town>(), &last);
            if plan.is_empty() {
                return toast(w, "Your army is already the last one");
            }
            for t in plan {
                let done = w.resource_mut::<Town>().train(t, now);
                if let Err(why) = done {
                    return toast(w, why);
                }
            }
        }
        // A blocked upgrade's Go (quick-fix J): select the Keep it waits for.
        "gokeep" => {
            let keep = w.resource::<Town>().buildings.iter().find(|b| b.kind == Kind::TownHall).map(|b| b.id);
            if let Some(id) = keep {
                let mut ui = w.resource_mut::<Ui>();
                ui.selected = id;
                ui.row.clear();
            }
        }
        "untrain" => {
            if let Ok(i) = arg.parse::<usize>() {
                let _ = w.resource_mut::<Town>().cancel_training(i, now);
            }
        }
        // Dev-only shortcuts so checks can reach Town Hall 2-3 content.
        "dev" => match arg {
            "rich" => w.resource_mut::<Town>().dev_rich(),
            "th" => w.resource_mut::<Town>().dev_town_hall(now),
            "army" => w.resource_mut::<Town>().dev_army(now),
            "spring" => w.resource_mut::<Town>().dev_spring(),
            "camps" => w.resource_mut::<Town>().dev_camps(),
            "bowmen" => w.resource_mut::<Town>().dev_bowmen(now),
            "mixed" => w.resource_mut::<Town>().dev_mixed(now),
            "lore" => w.resource_mut::<Town>().lore += 500,
            "xp" => w.resource_mut::<Town>().xp += 1234,
            // A bot's whole village at Keep 3 or 7 (screenshots of big bases).
            "keep3" | "keep7" => {
                let keep = if arg == "keep3" { 3 } else { 7 };
                edit::end(w);
                clear_hands(w);
                bots::dev_village(&mut w.resource_mut::<Town>(), keep, now);
            }
            _ => {}
        },
        "away" => {
            if let Ok(s) = arg.parse::<u64>() {
                away(w, s * 1000);
            }
        }
        // `select <id>`: the Build list's Upgrade picks that building (no
        // collecting), so the upgrade window can open on it.
        "select" => {
            if let Some(id) = arg.parse::<u32>().ok().filter(|&id| w.resource::<Town>().get(id).is_some()) {
                let busy = w.resource::<Town>().get(id).is_some_and(|b| b.busy());
                let mut ui = w.resource_mut::<Ui>();
                ui.selected = id;
                ui.row.clear();
                // Picked on purpose with its window: the selection change
                // must not close the window the page is opening for it.
                ui.last_sel = id;
                ui.last_sel_busy = busy;
            }
        }
        // A collect bubble's tap: the same as tapping its building.
        "tapbuilding" => {
            if let Ok(id) = arg.parse::<u32>() {
                tap_building(w, id);
            }
        }
        "tap" => {
            let z = words.next().and_then(|s| s.parse().ok());
            if let (Ok(x), Some(z)) = (arg.parse(), z) {
                tap_tile(w, x, z);
            }
        }
        _ => {}
    }
}

/// A producer with at least one whole unit waiting whose storage has no room: its resource.
fn storage_full(town: &Town, id: u32, now: u64) -> Option<Res> {
    let b = town.get(id)?;
    let (r, _, _) = b.kind.production(b.level)?;
    (b.waiting_in(now, town.power()) >= 1 && town.room(r) == 0).then_some(r)
}

/// What a collect at the cap says (V-08).
fn full_line(r: Res) -> String {
    match r {
        Res::Gold => "Storage full: spend some gold, or build or upgrade a Treasury".into(),
        _ => "Storage full: spend some grain, or build or upgrade a Granary".into(),
    }
}

/// A new building from the Build list: it lifts near the Keep, waiting for
/// ✓ (or ✗), unless it can't be bought now.
fn lift_new(w: &mut World, kind: Kind) {
    let can = w.resource::<Town>().can_buy(kind);
    if let Err(why) = can {
        return toast(w, why);
    }
    // V-02: the free spot nearest where the screen's middle looks (the grid's
    // middle when there is no screen yet), then the camera brings it into view.
    let near = view_focus(w);
    // The tour's first Ballista lifts on its preset tile (the free spot nearest it).
    let near = match w.resource::<tut::Tut>().spot {
        Some((x, z)) if tut::active(w) => Some((x as f32 + kind.size() as f32 / 2.0, z as f32 + kind.size() as f32 / 2.0)),
        _ => near,
    };
    let town = w.resource::<Town>();
    let spot = match near {
        Some((cx, cz)) => town.free_spot_near(kind, cx, cz),
        None => town.free_spot(kind),
    };
    let (x, z) = spot.unwrap_or(((GRID - kind.size()) / 2, 0));
    drop(town);
    let half = kind.size() as f32 / 2.0;
    show_tile(w, x as f32 + half, z as f32 + half);
    let mut ui = w.resource_mut::<Ui>();
    ui.placing = kind.key().into();
    ui.ghost_x = x;
    ui.ghost_z = z;
    ui.selected = 0;
    ui.moving = 0;
    ui.move_row.clear();
    ui.row.clear();
    ui.chain = None;
    ui.chain_dir = (1, 0);
    ui.get_for.clear();
    drop(ui);
    *w.resource_mut::<Lift>() = Lift::default();
}

/// What is short for `what` ("upgrade": the selected building's next level;
/// "row": the selected wall row; else a kind's key: buying one): the
/// resource and how much more is needed (0 when there's enough). None when
/// there is nothing to buy for (no selection, at the top, not a kind).
pub fn missing(town: &Town, selected: u32, row: &[u32], what: &str) -> Option<(Res, u32)> {
    let (r, cost) = match what {
        "upgrade" => {
            let b = town.get(selected)?;
            if b.level >= b.kind.max_level() {
                return None;
            }
            b.kind.cost(b.level + 1)
        }
        "row" => town.row_cost(row).ok()?,
        key if key.contains(':') => (Res::Elixir, grain_job_cost(town, key)?),
        key => town.price(Kind::from_key(key)?),
    };
    Some((r, screens::short(town, r, cost)))
}

/// A grain job the popup can cover (owner 2026-12-03): `train:<troop>`,
/// `research:<troop or spell>` or `brew:<spell>`. Its grain price now, or
/// None for anything else (an unknown key, a top level).
pub fn grain_job_cost(town: &Town, key: &str) -> Option<u32> {
    let (verb, k) = key.split_once(':')?;
    match verb {
        "train" => Some(town.train_cost(Troop::from_key(k)?)),
        "research" => match (Troop::from_key(k), Spell::from_key(k)) {
            (Some(t), _) => Some(t.research(town.troop_level(t) + 1)?.0),
            (None, Some(sp)) => Some(sp.research(town.spell_level(sp) + 1)?.0),
            _ => None,
        },
        "brew" => {
            let sp = Spell::from_key(k)?;
            Some(sp.cost(town.spell_level(sp)))
        }
        _ => None,
    }
}

/// Starts grain job `key` (see `grain_job_cost`).
pub fn start_grain_job(town: &mut Town, key: &str, now: u64) -> Result<(), String> {
    let (verb, k) = key.split_once(':').ok_or("Nothing to start")?;
    match (verb, Troop::from_key(k), Spell::from_key(k)) {
        ("train", Some(t), _) => town.train(t, now),
        ("research", Some(t), _) => town.start_research(t, now),
        ("research", None, Some(sp)) => town.start_spell_research(sp, now),
        ("brew", _, Some(sp)) => town.brew(sp, now),
        _ => Err("Nothing to start".into()),
    }
}

/// Why grain job `key` can't start even with the grain it lacks (the
/// Barracks level, a full queue, research already running…), or Ok when
/// only grain is missing: checked on a copy given exactly the price.
pub fn grain_job_blocked(town: &Town, key: &str) -> Result<(), String> {
    let cost = grain_job_cost(town, key).ok_or("Max level")?;
    let mut t = town.clone();
    t.elixir = t.elixir.max(cost);
    let (verb, k) = key.split_once(':').ok_or("Nothing to start")?;
    match (verb, Troop::from_key(k), Spell::from_key(k)) {
        ("train", Some(tr), _) => t.can_train(tr),
        ("research", Some(tr), _) => t.can_research(tr),
        ("research", None, Some(sp)) => t.can_research_spell(sp),
        ("brew", _, Some(sp)) => t.can_brew(sp),
        _ => Err("Nothing to start".into()),
    }
}

/// The popup's offer for `what`: what is short, its price, or why not.
pub fn offer_for(town: &Town, selected: u32, row: &[u32], what: &str) -> Option<screens::Offer> {
    // A grain job blocked by something grain can't fix is not for sale.
    if what.contains(':') {
        if let Err(why) = grain_job_blocked(town, what) {
            return Some(screens::Offer { what: what.into(), reason: why, ..Default::default() });
        }
    }
    let (r, n) = missing(town, selected, row, what)?;
    let res = match r {
        Res::Gold => "gold",
        Res::Elixir => "grain",
        Res::Gems => {
            return Some(screens::Offer { what: what.into(), reason: format!("Need {} more Crowns", screens::num(u64::from(n))), ..Default::default() });
        }
    };
    let (price, reason) = match town.resource_offer(r, n) {
        Ok(p) => (p, String::new()),
        Err(why) => (0, why),
    };
    Some(screens::Offer { what: what.into(), res: res.into(), n, gems: price, knowledge: price, reason })
}

/// After buying what was missing, the action it was for goes on (Clash):
/// the upgrade starts, the wall row goes up, the new building lifts. With
/// every mason busy the page opens the masons-busy prompt for it instead.
fn carry_on(w: &mut World, what: &str, now: u64) {
    let selected = w.resource::<Ui>().selected;
    let needs_mason = |t: &Town| match what {
        "upgrade" => t.get(selected).is_some_and(|b| b.kind.build_secs(b.level + 1) > 0),
        "row" => false,
        key if key.contains(':') => false,
        key => Kind::from_key(key).is_some_and(|k| k.build_secs(1) > 0),
    };
    let busy = {
        let t = w.resource::<Town>();
        needs_mason(&t) && t.builders_free() == 0
    };
    if busy {
        w.emit(format!("open busy {what}"));
        return;
    }
    let done = match what {
        "upgrade" => w.resource_mut::<Town>().upgrade(selected, now),
        "row" => {
            let row = w.resource::<Ui>().row.clone();
            w.resource_mut::<Town>().upgrade_row(&row)
        }
        key if key.contains(':') => start_grain_job(&mut w.resource_mut::<Town>(), key, now),
        key => {
            if let Some(kind) = Kind::from_key(key) {
                lift_new(w, kind);
            }
            Ok(())
        }
    };
    match done {
        // The confirm window under the popup has done its job.
        Ok(()) if what == "upgrade" || what == "row" => w.emit("close windows".to_string()),
        Ok(()) => {}
        Err(why) => toast(w, why),
    }
}

/// Collects building `id` and every other producer of the same resource
/// (all Mints, or all Farms); returns the total. A building that makes
/// nothing collects only itself (nothing).
pub fn collect_like(w: &mut World, id: u32, now: u64) -> u32 {
    let ids: Vec<u32> = {
        let town = w.resource::<Town>();
        let res = town.get(id).and_then(|b| b.kind.production(b.level.max(1))).map(|p| p.0);
        match res {
            Some(r) => town
                .buildings
                .iter()
                .filter(|b| b.id == id || b.kind.production(b.level.max(1)).is_some_and(|p| p.0 == r))
                .map(|b| b.id)
                .collect(),
            None => vec![id],
        }
    };
    let got: u32 = ids.into_iter().map(|i| w.resource_mut::<Town>().collect(i, now)).sum();
    if got > 0 {
        sfx::collect(w);
    }
    got
}

/// A tap on tile (x, z): move the ghost there while placing; otherwise
/// select what's there and collect from it.
pub fn tap_tile(w: &mut World, x: i32, z: i32) {
    // Onboarding B: while the tour locks the world, only its target building answers.
    if tut::locked(w) {
        let kind = w.resource::<Town>().at(x, z).map(|b| b.kind);
        if tut::refuses(w, kind) {
            return;
        }
    }
    let now = now_ms(w);
    let placing = Kind::from_key(&w.resource::<Ui>().placing);
    if let Some(kind) = placing {
        let s = kind.size();
        let mut ui = w.resource_mut::<Ui>();
        ui.ghost_x = (x - s / 2).clamp(0, GRID - s);
        ui.ghost_z = (z - s / 2).clamp(0, GRID - s);
        return;
    }
    // Moving: a tap on the ground moves the floating building there too.
    let moving = w.resource::<Ui>().moving;
    if let Some(kind) = w.resource::<Town>().get(moving).map(|b| b.kind) {
        let s = kind.size();
        let mut ui = w.resource_mut::<Ui>();
        ui.move_x = (x - s / 2).clamp(0, GRID - s);
        ui.move_z = (z - s / 2).clamp(0, GRID - s);
        return;
    }
    let hit = w.resource::<Town>().at(x, z).map(|b| b.id).unwrap_or(0);
    if hit != 0 {
        let full = {
            let town = w.resource::<Town>();
            let (gc, ec) = town.caps();
            town.get(hit).is_some_and(|b| match b.kind.production(b.level) {
                Some((Res::Gold, ..)) => town.gold >= gc && b.waiting_in(now, town.power()) > 0,
                Some((Res::Elixir, ..)) => town.elixir >= ec && b.waiting_in(now, town.power()) > 0,
                _ => false,
            })
        };
        // One tap collects every Mint (or every Farm) at once (owner
        // 2026-12-03 #1): one flight, from the tapped one, with the total.
        let got = collect_like(w, hit, now);
        if full {
            toast(w, "Storage full: build or upgrade storage");
        }
        fly(w, hit, got);
    }
    let mut ui = w.resource_mut::<Ui>();
    if ui.selected != hit || !ui.row.contains(&hit) {
        ui.row.clear();
    }
    ui.selected = hit;
}

/// A flick's glide loses this share of its speed each tick: e^(-1/(HZ·0.33 s)),
/// a time constant of a third of a second at any frame rate (the renderer
/// interpolates the ticks).
const GLIDE_KEEP: f32 = 0.904;
/// Below this (tiles per second) a glide stops.
const GLIDE_STOP: f32 = 0.4;

/// Drag pans the camera, locked to the finger (the ground point pressed
/// stays under it; `PointerPan` draws the newest finger position between
/// ticks); a flick glides on and slows to a stop. Two fingers pinch-zoom
/// about their midpoint; the wheel (or a trackpad pinch) zooms. All stay in
/// bounds. Pointers carrying a building (`owned`) never pan, and while one
/// is carrying no other finger pans either, so a carry and the camera never fight.
fn steer(w: &mut World, input: &Input, owned: &[u64]) {
    let carrying = !owned.is_empty();
    let view = input.viewport();
    // The tour's locked world (onboarding B): no pans or zooms by hand.
    let locked = tut::locked(w);
    let wheel = if locked { 0.0 } else { input.wheel().y };
    let tick = w.tick();
    let dt = 1.0 / HZ as f32;
    // A raid starts close, framed on the camp (Clash: it fills the screen);
    // home is the village's own framing.
    // The tour's defence is at home: no raid framing (C1); the camera glides
    // toward the fight and, once it's over, back to where it was.
    let raid = fight::active(w) && !tut::defending(w);
    let defend_aim = tut::defence_aim(w);
    let cam_home = if defend_aim.is_none() { w.resource::<tut::Tut>().cam_home } else { None };
    // Polish 5: the zoom it had before the defence (the fight is framed
    // closer, `DEFEND_ZOOM`, and eases back to it after).
    let cam_zoom = w.resource::<tut::Tut>().cam_zoom;
    if let Some(h) = cam_home {
        let at = {
            let v = w.resource::<CamView>();
            (v.pan_x, v.pan_z, v.zoom)
        };
        if (at.0, at.1) == h && cam_zoom.is_none_or(|z| at.2 == z) {
            let mut t = w.resource_mut::<tut::Tut>();
            t.cam_home = None;
            t.cam_zoom = None;
        }
    }
    let defend_zoom = match (defend_aim.is_some(), cam_zoom) {
        // A scripted shot (no pinch can reach it): it may come closer than a hand's ZOOM_MIN.
        (true, Some(z)) => Some((z * tut::DEFEND_ZOOM).max(tut::DEFEND_ZOOM_MIN)),
        (false, Some(z)) if cam_home.is_some() => Some(z),
        _ => None,
    };
    let raid_fit = w.resource::<fight::Fight>().battle.as_ref().filter(|_| raid).map(|b| zoom_to_fit(b.targets.iter().filter(|t| !t.kind.is_trap()).map(|t| (t.x, t.z, t.kind.size()))));
    // The tour's end (12.1) eases the home view a little wider.
    let wide = if w.resource::<tut::Tut>().wide { tut::WIDE } else { 1.0 };
    let target = frame_target(raid_fit, (zoom_for(&w.resource::<Town>()) * wide).min(ZOOM_MAX), view);
    let pressed = input.pointers().iter().any(|p| p.down);
    let fingers: Vec<PointerContact> = if carrying || locked {
        Vec::new()
    } else {
        input.pointers().iter().filter(|p| p.down).cloned().collect()
    };
    let pose = {
        let mut v = w.resource_mut::<CamView>();
        let before = (v.pan_x, v.pan_z, v.zoom, v.fit, v.drift_w, v.drift_t);
        v.follow = None;
        // The title's drift (onboarding A2): eases in, loops, and eases home once off.
        if v.drift_on {
            v.drift_w = (v.drift_w + dt / DRIFT_IN_S).min(1.0);
            v.drift_t += dt;
        } else if v.drift_w > 0.0 {
            v.drift_w = (v.drift_w - dt / DRIFT_OUT_S).max(0.0);
            v.drift_t += dt;
        }
        if !pressed && input.pointer_events().is_empty() {
            v.pinched = false;
        }
        // Narrower than the framed landscape: step back so the island still fits.
        if view.x > 0.0 && view.y > 0.0 {
            v.fit = (FRAME_ASPECT / (view.x / view.y)).clamp(1.0, 2.6);
            v.view = view;
        }
        if pressed {
            v.vel = Vec2::ZERO;
        }
        // Into a raid or back home: start at that place's framing, centred.
        if v.raid_was != raid {
            v.raid_was = raid;
            v.auto = true;
            v.pan_x = 0.0;
            v.pan_z = 0.0;
            v.vel = Vec2::ZERO;
            v.grab = None;
            v.pinch = None;
            v.trail.clear();
            v.zoom = target;
        }
        v.active = pressed || raid || v.vel != Vec2::ZERO || (v.auto && v.zoom != target) || defend_zoom.is_some_and(|z| v.zoom != z);
        // Two fingers: zoom by how far apart they are, about their midpoint.
        if fingers.len() >= 2 {
            let (a, b) = (fingers[0].position, fingers[1].position);
            let mid = (a + b) / 2.0;
            let apart = a.distance(b).max(1.0);
            v.grab = None;
            v.trail.clear();
            v.pinched = true;
            match v.pinch {
                None => v.pinch = ground_at(view, mid, &v).map(|g| (apart, v.zoom, g)),
                Some((apart0, zoom0, g)) => {
                    v.zoom = (zoom0 * apart0 / apart).clamp(ZOOM_MIN, ZOOM_MAX);
                    v.auto = false;
                    if let Some(now) = ground_at(view, mid, &v) {
                        v.pan_x += g.x - now.x;
                        v.pan_z += g.z - now.z;
                    }
                }
            }
        } else {
            v.pinch = None;
        }
        // A drag that ended this tick (even one whole press-move-release inside
        // one tick) finishes with its ground point under where the finger let go,
        // and a flick glides on.
        let mut ended = Vec::new();
        for e in input.pointer_events() {
            if e.phase != PointerPhase::Up && e.phase != PointerPhase::Cancel {
                continue;
            }
            ended.push(e.id);
            if carrying || fingers.len() >= 2 || e.phase == PointerPhase::Cancel {
                if v.grab.map(|(id, _)| id) == Some(e.id) {
                    v.grab = None;
                }
                continue;
            }
            let origin = input
                .pointers()
                .iter()
                .find(|p| p.id == e.id)
                .map_or(e.position, |p| p.press_origin);
            if origin.distance(e.position) <= TAP && v.grab.map(|(id, _)| id) != Some(e.id) {
                continue;
            }
            let grabbed = match v.grab {
                Some((id, g)) if id == e.id => Some(g),
                _ if v.pinched => None,
                _ => ground_at(view, origin, &v),
            };
            if let (Some(g), Some(now)) = (grabbed, ground_at(view, e.position, &v)) {
                v.pan_x += g.x - now.x;
                v.pan_z += g.z - now.z;
                let moved = e.position - v.last;
                v.follow = Some((e.id, e.position, moved));
                // The glide: the pan's speed over the last tenth of a second.
                let (px, pz) = (v.pan_x, v.pan_z);
                v.trail.push((tick, px, pz));
                let window = u64::from(HZ / 10).max(1);
                if let Some(&(t0, x0, z0)) = v.trail.iter().find(|(t, ..)| tick - t <= window) {
                    if tick > t0 {
                        let span = (tick - t0) as f32 * dt;
                        v.vel = Vec2::new(px - x0, pz - z0) / span;
                    }
                }
            }
            v.grab = None;
            v.trail.clear();
        }
        // The ground point grabbed at the press stays under the finger.
        let drag = fingers
            .iter()
            .find(|p| fingers.len() == 1 && !ended.contains(&p.id) && (p.press_origin.distance(p.position) > TAP || v.pinched))
            .cloned();
        match drag {
            Some(p) => {
                if v.grab.map(|(id, _)| id) != Some(p.id) {
                    // After a pinch, the finger left down pans from where it is.
                    let from = if v.pinched { p.position } else { p.press_origin };
                    v.grab = ground_at(view, from, &v).map(|g| (p.id, g));
                    v.last = from;
                    v.trail.clear();
                }
                if let (Some((_, g)), Some(now)) = (v.grab, ground_at(view, p.position, &v)) {
                    v.pan_x += g.x - now.x;
                    v.pan_z += g.z - now.z;
                }
                let moved = p.position - v.last;
                v.last = p.position;
                v.follow = Some((p.id, p.position, moved));
                let (px, pz) = (v.pan_x, v.pan_z);
                v.trail.push((tick, px, pz));
                let keep = u64::from(HZ / 10).max(1) + 1;
                v.trail.retain(|(t, ..)| tick - t <= keep);
            }
            None if fingers.len() < 2 => v.grab = None,
            None => {}
        }
        // The glide after a flick.
        if !pressed && v.vel != Vec2::ZERO {
            let step = v.vel * dt;
            v.pan_x += step.x;
            v.pan_z += step.y;
            v.vel *= GLIDE_KEEP;
            if v.vel.length() < GLIDE_STOP {
                v.vel = Vec2::ZERO;
            }
        }
        if wheel != 0.0 {
            v.zoom = (v.zoom * (1.0 + wheel * 0.0015)).clamp(ZOOM_MIN, ZOOM_MAX);
            v.auto = false;
        } else if let Some(z) = defend_zoom {
            // The tour's defence: ease in on the fight, then back out.
            let d = z - v.zoom;
            v.zoom = if d.abs() < 0.002 { z } else { v.zoom + d * 0.06 };
        } else if v.auto && !pressed && v.grab.is_none() && v.zoom != target {
            // Ease (about a second) toward the village's own zoom.
            let d = target - v.zoom;
            v.zoom = if d.abs() < 0.002 { target } else { v.zoom + d * 0.08 };
        }
        // The tour's defence: glide to frame the fight, then back home.
        if let Some((ax, az)) = defend_aim {
            if let Some(g) = ground_at(view, focus_px(view), &v) {
                v.pan_x += (ax - g.x) * tut::DEFEND_GLIDE;
                v.pan_z += (az - g.z) * tut::DEFEND_GLIDE;
            }
        } else if let Some((hx, hz)) = cam_home {
            let (dx, dz) = (hx - v.pan_x, hz - v.pan_z);
            if dx.abs() + dz.abs() < 0.01 {
                (v.pan_x, v.pan_z) = (hx, hz);
            } else {
                v.pan_x += dx * 0.08;
                v.pan_z += dz * 0.08;
            }
        }
        let (cx, cz) = (v.pan_x.clamp(-PAN_LIMIT, PAN_LIMIT), v.pan_z.clamp(-PAN_LIMIT, PAN_LIMIT));
        // A glide stops at the edge.
        if cx != v.pan_x {
            v.vel.x = 0.0;
        }
        if cz != v.pan_z {
            v.vel.y = 0.0;
        }
        v.pan_x = cx;
        v.pan_z = cz;
        if before == (v.pan_x, v.pan_z, v.zoom, v.fit, v.drift_w, v.drift_t) {
            return;
        }
        (camera_pose(&v), (before.3 != v.fit).then_some(v.fit))
    };
    let (pose, refit) = pose;
    if let Some(fit) = refit {
        look::fog_for(w, fit);
    }
    *w.require_mut::<Transform>("camera") = pose;
}

/// The camera's `PointerPan` for the drag the latest tick followed: the
/// renderer adds the finger's newer motion between ticks, through the camera
/// move per canvas point there (the ground's local mapping), within the pan
/// limits, so the map stays under the finger at the display's rate.
pub fn pointer_pan(v: &CamView) -> Option<PointerPan> {
    let (pointer, position, delta) = v.follow?;
    let at = ground_at(v.view, position, v)?;
    let right = ground_at(v.view, position + Vec2::X, v)?;
    let down = ground_at(v.view, position + Vec2::Y, v)?;
    let corner = |p: f32| camera_pose(&CamView { pan_x: p, pan_z: p, ..v.clone() }).position;
    let (lo, hi) = (corner(-PAN_LIMIT), corner(PAN_LIMIT));
    Some(PointerPan {
        pointer,
        position,
        delta,
        horizontal: at - right,
        vertical: at - down,
        bounds: Some([
            Vec3::new(lo.x.min(hi.x), f32::NEG_INFINITY, lo.z.min(hi.z)),
            Vec3::new(lo.x.max(hi.x), f32::INFINITY, lo.z.max(hi.z)),
        ]),
    })
}

/// Presses on buildings: lifts, carries and drops them (see `Lift`). Returns
/// the pointers a carry owns this tick (the camera leaves them alone) and
/// those that dropped a carried building (they are not taps either).
fn carry(w: &mut World, input: &Input) -> (Vec<u64>, Vec<u64>) {
    let view = input.viewport();
    // The tour's locked world (onboarding B): nothing is carried.
    if fight::active(w) || tut::locked(w) {
        *w.resource_mut::<Lift>() = Lift::default();
        return (Vec::new(), Vec::new());
    }
    let (mut owned, mut dropped) = (Vec::new(), Vec::new());
    let origin_of = |id: u64, or: Vec2| input.pointers().iter().find(|p| p.id == id).map_or(or, |p| p.press_origin);
    for e in input.pointer_events() {
        match e.phase {
            PointerPhase::Down => {
                // One finger carries. A finger that joins another (a pinch)
                // never starts a carry, and a second finger cancels a carry:
                // nothing drops, the building goes back, and the two fingers
                // pinch the camera instead.
                let others = input.pointers().iter().any(|p| p.down && p.id != e.id);
                let held = w.resource::<Lift>().pointer;
                if held.is_some_and(|id| id != e.id) {
                    cancel_carry(w);
                } else if held.is_none() && !others {
                    press(w, view, e.id, e.position);
                }
            }
            PointerPhase::Up | PointerPhase::Cancel => {
                if w.resource::<Lift>().pointer != Some(e.id) {
                    continue;
                }
                owned.push(e.id);
                let moved = w.resource::<Lift>().lifted || origin_of(e.id, e.position).distance(e.position) > TAP;
                // Edit mode: let go, it lands on the tile under it if it fits
                // there, goes to storage over the tray, else goes back.
                if edit::editing(w) {
                    if moved && e.phase == PointerPhase::Up {
                        follow(w, view, e.position);
                        let l = std::mem::take(&mut *w.resource_mut::<Lift>());
                        let mut ed = w.resource_mut::<edit::Edit>();
                        if let Some(plan) = ed.plan.as_mut() {
                            if over_tray(view, e.position) {
                                let _ = plan.store(l.id);
                            } else if l.fits {
                                let _ = plan.put(l.id, l.tile.0, l.tile.1);
                                plan.selected = l.id;
                            }
                        }
                        dropped.push(e.id);
                    } else {
                        if moved {
                            dropped.push(e.id);
                        }
                        *w.resource_mut::<Lift>() = Lift::default();
                    }
                    continue;
                }
                // Letting go never drops it: it floats where it was let go
                // until ✓ or ✗.
                if moved && e.phase == PointerPhase::Up {
                    follow(w, view, e.position);
                }
                if moved {
                    dropped.push(e.id);
                }
                if e.phase == PointerPhase::Cancel {
                    // The system took the touch: as if it never moved.
                    cancel_carry(w);
                } else {
                    *w.resource_mut::<Lift>() = Lift::default();
                }
            }
            PointerPhase::Move => {}
        }
    }
    let held = w.resource::<Lift>().pointer;
    if let Some(id) = held {
        match input.pointers().iter().find(|p| p.id == id && p.down) {
            Some(p) => {
                owned.push(id);
                let lifted = w.resource::<Lift>().lifted;
                if lifted || p.press_origin.distance(p.position) > TAP {
                    follow(w, view, p.position);
                }
            }
            // The contact went away without an edge (focus lost): put it back.
            None => cancel_carry(w),
        }
    }
    (owned, dropped)
}

/// A press at `at`: on a building (or, while placing, on the new building's
/// ghost) it may become a carry; anywhere else it is the camera's.
fn press(w: &mut World, view: Vec2, pointer: u64, at: Vec2) {
    let (ground, tile) = {
        let v = w.resource::<CamView>();
        match (ground_at(view, at, &v), tile_at(view, at, &v)) {
            (Some(g), Some(t)) => (g, t),
            _ => return,
        }
    };
    // Edit mode: any placed piece can be pressed and carried.
    if let Some(plan) = edit::plan(w) {
        let Some(p) = plan.at(tile.0, tile.1) else { return };
        let (id, (x, z)) = (p.id, p.at.unwrap_or_default());
        let half = GRID as f32 / 2.0;
        *w.resource_mut::<Lift>() = Lift {
            pointer: Some(pointer),
            id,
            grip: Vec2::new(ground.x + half - x as f32, ground.z + half - z as f32),
            lifted: false,
            at: Vec2::new(x as f32, z as f32),
            tile: (x, z),
            fits: true,
            from: (x, z),
        };
        return;
    }
    let held = {
        let ui = w.resource::<Ui>();
        match Kind::from_key(&ui.placing) {
            // While placing, only the ghost can be carried.
            Some(kind) => {
                let s = kind.size();
                let on = (ui.ghost_x..ui.ghost_x + s).contains(&tile.0) && (ui.ghost_z..ui.ghost_z + s).contains(&tile.1);
                on.then_some((0, ui.ghost_x, ui.ghost_z))
            }
            // Only a building being moved (Move pressed) can be dragged; a
            // drag that starts anywhere else, on a building or not, pans.
            None => w.resource::<Town>().get(ui.moving).and_then(|b| {
                let s = b.kind.size();
                // A lifted row is grabbed by any of its walls.
                let spots: Vec<(i32, i32)> = if ui.move_row.is_empty() {
                    vec![(ui.move_x, ui.move_z)]
                } else {
                    let town = w.resource::<Town>();
                    town.row_moved_turned(&ui.move_row, b.id, ui.move_x, ui.move_z, ui.move_turn).unwrap_or_default().into_iter().map(|(_, x, z)| (x, z)).collect()
                };
                let on = spots.iter().any(|&(x, z)| (x..x + s).contains(&tile.0) && (z..z + s).contains(&tile.1));
                on.then_some((b.id, ui.move_x, ui.move_z))
            }),
        }
    };
    let Some((id, x, z)) = held else { return };
    let half = GRID as f32 / 2.0;
    *w.resource_mut::<Lift>() = Lift {
        pointer: Some(pointer),
        id,
        grip: Vec2::new(ground.x + half - x as f32, ground.z + half - z as f32),
        lifted: false,
        at: Vec2::new(x as f32, z as f32),
        tile: (x, z),
        fits: true,
        from: (x, z),
    };
}

/// Drops nothing: the carried building goes back to where it was pressed
/// (a Shop ghost back to its tile too), and the carry ends.
fn cancel_carry(w: &mut World) {
    let l = std::mem::take(&mut *w.resource_mut::<Lift>());
    if l.pointer.is_some() {
        let mut ui = w.resource_mut::<Ui>();
        if l.id == 0 {
            ui.ghost_x = l.from.0;
            ui.ghost_z = l.from.1;
        } else if ui.moving == l.id {
            ui.move_x = l.from.0;
            ui.move_z = l.from.1;
        }
    }
}

/// The edit tray's band along the bottom of the screen (CSS pixels): it is
/// `EDIT_TRAY` tall (a third more on a big screen, as the page draws it).
pub const EDIT_TRAY: f32 = 84.0;
pub fn tray_top(view: Vec2) -> f32 {
    let big = view.x >= 1100.0 && view.y >= 700.0;
    view.y - if big { EDIT_TRAY * 1.55 } else { EDIT_TRAY }
}

/// Whether screen point `at` is over the edit tray.
pub fn over_tray(view: Vec2, at: Vec2) -> bool {
    at.y >= tray_top(view)
}

/// Moves the carried building under the pointer at `at`: smoothly between
/// tiles, kept over the plot, with the tile it would land on and whether it fits.
fn follow(w: &mut World, view: Vec2, at: Vec2) {
    let (id, grip) = {
        let l = w.resource::<Lift>();
        (l.id, l.grip)
    };
    let kind = if id == 0 {
        Kind::from_key(&w.resource::<Ui>().placing)
    } else {
        w.resource::<Town>().get(id).map(|b| b.kind)
    };
    let Some(kind) = kind else { return };
    let Some(g) = ground_at(view, at, &w.resource::<CamView>()) else { return };
    let half = GRID as f32 / 2.0;
    let edge = (GRID - kind.size()) as f32;
    let spot = Vec2::new(g.x + half - grip.x, g.z + half - grip.y).clamp(Vec2::ZERO, Vec2::splat(edge));
    let tile = (spot.x.round() as i32, spot.y.round() as i32);
    let plan = edit::plan(w);
    let fits = if let Some(plan) = plan {
        plan.fits(id, tile.0, tile.1).is_ok() && !over_tray(view, at)
    } else {
        let town = w.resource::<Town>();
        let ui = w.resource::<Ui>();
        if id == 0 {
            town.can_place(kind, tile.0, tile.1)
        } else if !ui.move_row.is_empty() && ui.moving == id {
            town.can_move_row_turned(&ui.move_row, id, tile.0, tile.1, ui.move_turn)
        } else {
            town.can_move(id, tile.0, tile.1)
        }
        .is_ok()
    };
    {
        let mut ui = w.resource_mut::<Ui>();
        if id == 0 {
            ui.ghost_x = tile.0;
            ui.ghost_z = tile.1;
        } else if ui.moving == id {
            ui.move_x = tile.0;
            ui.move_z = tile.1;
        }
    }
    let mut l = w.resource_mut::<Lift>();
    l.lifted = true;
    l.at = spot;
    l.tile = tile;
    l.fits = fits;
}

/// Turns pointer taps on the world into tile taps. A press that moved more
/// than a few pixels is a drag, not a tap.
fn taps(w: &mut World, input: &Input, dropped: &[u64]) {
    // The fingers of a pinch are not taps.
    if w.resource::<CamView>().pinched {
        return;
    }
    let view = input.viewport();
    for e in input.pointer_events() {
        if e.phase != PointerPhase::Up || dropped.contains(&e.id) {
            continue;
        }
        let origin = input
            .pointers()
            .iter()
            .find(|p| p.id == e.id)
            .map_or(e.position, |p| p.press_origin);
        if origin.distance(e.position) > TAP {
            continue;
        }
        // Edit mode: a tap selects the piece there (empty ground: none).
        if edit::editing(w) {
            let hit = tile_at(view, e.position, &w.resource::<CamView>());
            let mut ed = w.resource_mut::<edit::Edit>();
            if let Some(plan) = ed.plan.as_mut() {
                plan.selected = hit.and_then(|(x, z)| plan.at(x, z)).map_or(0, |p| p.id);
            }
            continue;
        }
        // A collect bubble floats over its roof, away from the tiles under
        // the building: a tap on it is a tap on the building. Not while a
        // building is being placed or moved: that tap picks a tile.
        let placing_or_moving = {
            let ui = w.resource::<Ui>();
            !ui.placing.is_empty() || ui.moving != 0
        };
        if !fight::active(w) && !placing_or_moving {
            if let Some(id) = bubble_at(w, e.position) {
                tap_building(w, id);
                continue;
            }
            // A painting stands well above its tiles: a tap on what it draws
            // is a tap on it (the front-most), unless the tapped tile's own
            // building stands nearer the camera.
            if let Some((id, depth)) = card_at(w, e.position) {
                let tile = tile_at(view, e.position, &w.resource::<CamView>());
                let nearer = tile.and_then(|(x, z)| w.resource::<Town>().at(x, z).map(|b| (b.id, b.kind, b.x, b.z))).filter(|&(other, kind, x, z)| {
                    let (cx, cz) = centre(x, z, kind.size());
                    other != id && Vec3::new(cx, 0.0, cz).dot(Vec3::from(paint::BACK)) > depth
                });
                if nearer.is_none() {
                    tap_building(w, id);
                    continue;
                }
            }
        }
        // A raid's battlefield runs past the plot (the drop strip).
        let hit = if fight::active(w) { field_tile_at } else { tile_at }(view, e.position, &w.resource::<CamView>());
        // V-15: a wall is one thin tile drawn standing up, so a tap on it often
        // lands on the empty tile behind: an empty tap near a wall picks it.
        if !fight::active(w) && !placing_or_moving && hit.map_or(true, |(x, z)| w.resource::<Town>().at(x, z).is_none()) {
            if let Some(id) = wall_near(w, e.position) {
                tap_building(w, id);
                continue;
            }
        }
        if let Some((x, z)) = hit {
            if fight::active(w) {
                // The second click of a double-click on a camp in the raid list
                // lands on the battlefield: a raid ignores taps for its first
                // third of a second, so it never costs a troop.
                let fresh = w.resource::<fight::Fight>().battle.as_ref().is_some_and(|b| b.tick + b.scout < 10);
                if fresh {
                    continue;
                }
                if let Err(why) = fight::deploy_at(w, x, z) {
                    refused_drop(w, why);
                }
            } else {
                tap_tile(w, x, z);
            }
        } else if fight::active(w) {
            // F-08: grass beyond the battlefield (off its grid) takes no drop: say so
            // and show where troops can go, as Clash shows its no-deploy zone.
            let live = w.resource::<fight::Fight>().battle.as_ref().is_some_and(|b| !b.over && b.tick + b.scout >= 10);
            if live {
                refused_drop(w, TOO_FAR.into());
            }
        }
    }
}

/// Input 1 (owner): hold to deploy. How often a held finger drops the picked
/// troop (world milliseconds), and how far apart (tiles) drops along a moving
/// finger's path are at least.
pub const HOLD_EVERY_MS: f64 = 120.0;
pub const HOLD_SPACING: f32 = 0.5;
/// The second drop waits until the press has lasted longer than a slow tap
/// (a tap of up to a quarter second drops exactly one).
pub const HOLD_START_MS: f64 = 250.0;
/// The first drop waits two ticks while the finger stays down, so a second
/// finger joining (a pinch) costs nothing; a tap lifted sooner drops at its lift.
pub const HOLD_FIRST_MS: f64 = 60.0;

/// A finger (or the mouse) held on the battlefield with a troop picked: the
/// first drop lands at once, then one every `HOLD_EVERY_MS` until the finger
/// lifts or that troop runs out. Each drop is an ordinary `fight::deploy_at`
/// (the referee sees single drops). Never saved.
#[derive(Clone, Debug, Default, Resource)]
pub struct Hold {
    /// The pointer holding (None: no hold).
    pub id: Option<u64>,
    /// The troop it drops (`Fight::troop`); a different pick ends the drops.
    pub troop: u32,
    /// World ms when the next drop is due.
    pub next_ms: f64,
    /// Where (ground) the last drop was tried.
    pub last: Option<Vec3>,
    /// The finger has moved past a tap's reach since the press.
    pub moved: bool,
    /// World ms the finger last moved.
    pub moved_ms: f64,
    /// A refused spot has already said why (once a hold).
    pub warned: bool,
    /// No more drops this hold (that troop ran out or another was picked).
    pub done: bool,
    /// Troops this hold dropped.
    pub drops: u32,
    /// The first drop was tried (the stream then waits `HOLD_START_MS`).
    pub tried: bool,
}

/// Whether a press now starts a hold: a live raid (not the tour's defence)
/// with a troop (not a spell or hero) picked and some left.
fn hold_ready(w: &World) -> bool {
    let f = w.resource::<fight::Fight>();
    if f.defend || f.result.is_some() {
        return false;
    }
    let Some(b) = f.battle.as_ref() else { return false };
    let t = f.troop as usize;
    !b.over && t < TROOPS.len() && b.reserve.get(t).copied().unwrap_or(0) > 0
}

/// One tick of hold to deploy; returns the pointer it owns (the camera leaves
/// it alone and its lift is no tap). A press off the battlefield's grid, with
/// a spell or hero picked, or with no troops left, is no hold: it pans and
/// taps as before.
fn deploy_hold(w: &mut World, input: &Input) -> Vec<u64> {
    let view = input.viewport();
    let now = w.tick() as f64 * 1000.0 / f64::from(HZ);
    let tick_ms = 1000.0 / f64::from(HZ);
    if !fight::active(w) {
        if w.resource::<Hold>().id.is_some() {
            *w.resource_mut::<Hold>() = Hold::default();
        }
        return Vec::new();
    }
    // A press starts a hold: one finger down, on the battlefield's grid.
    if w.resource::<Hold>().id.is_none() && hold_ready(w) {
        let down = input.pointers().iter().filter(|p| p.down).count();
        for e in input.pointer_events() {
            if e.phase != PointerPhase::Down || down > 1 || w.resource::<CamView>().pinched {
                continue;
            }
            if field_tile_at(view, e.position, &w.resource::<CamView>()).is_none() {
                continue;
            }
            let troop = w.resource::<fight::Fight>().troop;
            *w.resource_mut::<Hold>() = Hold { id: Some(e.id), troop, next_ms: now + HOLD_FIRST_MS, moved_ms: now, ..Hold::default() };
            break;
        }
    }
    let Some(id) = w.resource::<Hold>().id else { return Vec::new() };
    let Some(p) = input.pointers().iter().find(|p| p.id == id).cloned() else {
        *w.resource_mut::<Hold>() = Hold::default();
        return Vec::new();
    };
    // A second finger down: it's a pinch, not a hold. The hold ends and lets
    // the fingers go, so the camera zooms and their lifts are no taps.
    // Only while the holding finger is still down: lifted this tick, it ends
    // through the lift below (kept from taps, so it never drops twice).
    if p.down && input.pointers().iter().any(|q| q.down && q.id != id) {
        *w.resource_mut::<Hold>() = Hold::default();
        return Vec::new();
    }
    let ground = ground_at(view, p.position, &w.resource::<CamView>());
    {
        let mut h = w.resource_mut::<Hold>();
        if p.press_origin.distance(p.position) > TAP {
            h.moved = true;
        }
        if p.delta != Vec2::ZERO {
            h.moved_ms = now;
        }
    }
    // Lifted this tick: a press that hasn't dropped yet (a quick tap) drops its
    // one now, never another of the stream.
    let due = {
        let h = w.resource::<Hold>();
        !h.done && if p.down { now + 0.5 >= h.next_ms } else { !h.tried }
    };
    // The battle ignores drops for its first third of a second (a double-click's
    // second click on the raid list lands here): the hold waits.
    let fresh = w.resource::<fight::Fight>().battle.as_ref().is_some_and(|b| b.tick + b.scout < 10);
    if due && fresh {
        w.resource_mut::<Hold>().next_ms = now;
    } else if due {
        let (troop, spaced) = {
            let h = w.resource::<Hold>();
            // Along a moving finger's path, drops keep HOLD_SPACING apart; a
            // finger held still streams on the spot.
            let still = now - h.moved_ms >= HOLD_EVERY_MS;
            let near = matches!((h.last, ground), (Some(a), Some(g)) if a.distance(g) < HOLD_SPACING);
            (h.troop, !h.moved || still || !near)
        };
        let picked = w.resource::<fight::Fight>().troop;
        if picked != troop || !hold_ready(w) {
            w.resource_mut::<Hold>().done = true;
        } else if spaced {
            let tile = field_tile_at(view, p.position, &w.resource::<CamView>());
            let result = match tile {
                Some((x, z)) => fight::deploy_at(w, x, z),
                None => Err(TOO_FAR.to_string()),
            };
            let warn = {
                let mut h = w.resource_mut::<Hold>();
                let first = !h.tried;
                h.tried = true;
                h.last = ground;
                // A late tick never bursts: the next drop is a full step on.
                if now - h.next_ms > tick_ms {
                    h.next_ms = now;
                }
                // The stream starts once the press is longer than a tap (a tap
                // drops exactly one), then runs at HOLD_EVERY_MS.
                h.next_ms += if first { HOLD_START_MS } else { HOLD_EVERY_MS };
                match &result {
                    Ok(()) => {
                        h.drops += 1;
                        None
                    }
                    Err(why) if !h.warned => {
                        h.warned = true;
                        Some(why.clone())
                    }
                    Err(_) => None,
                }
            };
            if let Some(why) = warn {
                refused_drop(w, why);
            }
            // Out of that troop (deploy_at picked the next kind): this hold is done.
            if w.resource::<fight::Fight>().troop != troop || !hold_ready(w) {
                w.resource_mut::<Hold>().done = true;
            }
        }
    }
    if !p.down {
        *w.resource_mut::<Hold>() = Hold::default();
    }
    vec![id]
}

/// Input 1 (owner): a building's small name label ("Ballista · Lv 3"), at home
/// and in edit mode: while the mouse hovers it, and for `TIP_MS` after a tap
/// or press on it (a phone). Never over the HUD. Never saved.
pub const TIP_MS: u64 = 2000;
/// The label's text size (CSS px), on a phone and on a big screen (app.contract's `big`).
pub const TIP_PX: f32 = 13.0;
pub const TIP_PX_BIG: f32 = 15.0;

#[derive(Clone, Debug, Default, Resource)]
pub struct Tip {
    /// The building under the hovering mouse.
    pub hover: Option<u32>,
    /// The building last tapped or pressed, and until when (village ms) its label shows.
    pub tap: Option<u32>,
    pub until: u64,
    /// What shows now ("" none) and its box's top-left corner (CSS px).
    pub text: String,
    pub x: f32,
    pub y: f32,
}

/// The building drawn under screen point `p` (CSS px): its painting, else its
/// tiles (in edit mode, the plan's tiles).
pub fn building_under(w: &World, p: Vec2) -> Option<u32> {
    if let Some((id, _)) = card_at(w, p) {
        return Some(id);
    }
    let v = w.resource::<CamView>();
    let (x, z) = tile_at(v.view, p, &v)?;
    match edit::plan(w) {
        Some(plan) => plan.at(x, z).map(|pc| pc.id),
        None => w.resource::<Town>().at(x, z).map(|b| b.id),
    }
}

/// The label's words for building `id`.
pub fn tip_text(w: &World, id: u32) -> Option<String> {
    let b = w.resource::<Town>().get(id).cloned()?;
    Some(if b.level == 0 { format!("{} · building", b.kind.name()) } else { format!("{} · Lv {}", b.kind.name(), b.level) })
}

/// The screen rectangles the label keeps out of: the HUD's lanes at home, the
/// wood bar and the storage tray in edit mode (app.contract's sizes, with room
/// for a wrapped bar on a phone).
fn tip_zones(view: Vec2, editing: bool) -> Vec<[f32; 4]> {
    if !editing {
        return hud_zones(view);
    }
    let big = view.x >= 1100.0 && view.y >= 700.0;
    let (bar, tray) = if big { (96.0, 142.0) } else { (70.0, 96.0) };
    vec![[0.0, 0.0, view.x, bar], [0.0, view.y - tray, view.x, view.y]]
}

/// Where the label for building `id` goes (top-left, CSS px), clear of `zones`:
/// over the building, else under it, else slid down the screen; None when no spot is clear.
fn tip_spot(w: &World, id: u32, text: &str, zones: &[[f32; 4]]) -> Option<(f32, f32)> {
    let v = w.resource::<CamView>().clone();
    let view = v.view;
    if view.x <= 0.0 || view.y <= 0.0 {
        return None;
    }
    let big = view.x >= 1100.0 && view.y >= 700.0;
    let px = if big { TIP_PX_BIG } else { TIP_PX };
    // A generous width (bold text) and the pill's height, so the box never undercounts.
    let wd = text.chars().count() as f32 * px * 0.64 + 24.0;
    let ht = px * 1.25 + 10.0;
    let b = w.resource::<Town>().get(id).cloned()?;
    let centre = w.resource::<Shown>().buildings.iter().find(|d| d.id == id).map(|d| Vec3::new(d.home.x, 0.0, d.home.y) + d.shift)?;
    let top = screen_at(view, centre + Vec3::Y * label_height(b.kind, b.level), &v)?;
    let foot = screen_at(view, centre, &v)?;
    let clear = |x: f32, y: f32| -> Option<(f32, f32)> {
        let x = x.clamp(8.0, (view.x - 8.0 - wd).max(8.0));
        let r = [x, y, x + wd, y + ht];
        (y >= 4.0 && y + ht <= view.y - 4.0 && !zones.iter().any(|z| overlaps(*z, r))).then_some((x, y))
    };
    let x = top.x - wd / 2.0;
    if let Some(at) = clear(x, top.y - ht - 4.0).or_else(|| clear(x, foot.y + 12.0)) {
        return Some(at);
    }
    let mut y = top.y - ht - 4.0;
    while y < view.y {
        if let Some(at) = clear(x, y) {
            return Some(at);
        }
        y += 8.0;
    }
    None
}

/// One tick of the name label. `owned`: pointers a carry (or a raid hold) owns.
fn tip_step(w: &mut World, input: &Input, owned: &[u64]) {
    let now = now_ms(w);
    let editing = edit::editing(w);
    let off = fight::active(w) || moved_away(w) || tut::locked(w) || {
        let ui = w.resource::<Ui>();
        !ui.placing.is_empty() || ui.moving != 0 || !ui.loaded
    };
    // A piece in hand (edit mode lifts on the press): no label while it is
    // carried, but a press that lifts and lets go where it was is a tap.
    let carrying = !owned.is_empty();
    if off {
        let mut t = w.resource_mut::<Tip>();
        if t.text.is_empty() && t.hover.is_none() && t.tap.is_none() {
            return;
        }
        *t = Tip::default();
        return;
    }
    // A mouse moving with no button down (a touch never hovers): the building under it.
    if let Some(p) = input.pointer() {
        let edge = input.pointer_events().iter().any(|e| e.id == p.id);
        if p.down {
            w.resource_mut::<Tip>().hover = None;
        } else if p.delta != Vec2::ZERO && !edge {
            let under = building_under(w, p.position);
            w.resource_mut::<Tip>().hover = under;
        }
    }
    // A press on a building shows its label while held and TIP_MS after; a drag (a pan) hides it.
    for e in input.pointer_events() {
        if e.phase == PointerPhase::Down && input.pointers().iter().filter(|p| p.down || p.id == e.id).count() == 1 {
            let under = building_under(w, e.position);
            let mut t = w.resource_mut::<Tip>();
            t.tap = under;
            t.until = now + TIP_MS;
        }
    }
    let held = {
        let t = w.resource::<Tip>();
        t.tap.and_then(|_| input.pointers().iter().find(|p| p.down))
    };
    if let Some(p) = held {
        let mut t = w.resource_mut::<Tip>();
        if p.press_origin.distance(p.position) > TAP || input.pointers().iter().filter(|p| p.down).count() > 1 {
            t.tap = None;
        } else {
            t.until = now + TIP_MS;
        }
    }
    let (hover, tap, until) = {
        let t = w.resource::<Tip>();
        (t.hover, t.tap, t.until)
    };
    let tap = tap.filter(|_| now < until);
    // At home a tapped building is selected and its name tag shows: no second label for it.
    let selected = if editing { 0 } else { w.resource::<Ui>().selected };
    let show = tap.or(hover).filter(|&id| id != selected && !carrying);
    let spot = show.and_then(|id| {
        let text = tip_text(w, id)?;
        let zones = tip_zones(w.resource::<CamView>().view, editing);
        tip_spot(w, id, &text, &zones).map(|(x, y)| (text, x, y))
    });
    let mut t = w.resource_mut::<Tip>();
    if tap.is_none() {
        t.tap = None;
    }
    match spot {
        Some((text, x, y)) => {
            t.text = text;
            t.x = x;
            t.y = y;
        }
        None => t.text.clear(),
    }
}

/// Input 1 (owner): a Train Army card held down keeps queuing its troop (or
/// spell): one at the press, then after `REPEAT_START_MS` one every
/// `REPEAT_EVERY_MS`, a little quicker each time (down to `REPEAT_FASTEST_MS`),
/// until the release, or a refusal (camps full, no grain), whose usual line
/// shows once. `REPEAT_MAX_MS` stops a hold whose release never came.
pub const REPEAT_START_MS: f64 = 350.0;
pub const REPEAT_EVERY_MS: f64 = 120.0;
pub const REPEAT_FASTEST_MS: f64 = 70.0;
pub const REPEAT_QUICKER: f64 = 0.94;
pub const REPEAT_MAX_MS: f64 = 15_000.0;

#[derive(Clone, Debug, Default, Resource)]
pub struct Repeat {
    /// The command repeated ("train fighter", "brew bolt"); "" none.
    pub cmd: String,
    /// World ms: the next one, the gap after it, and when the hold gives up.
    pub next: f64,
    pub every: f64,
    pub until: f64,
    /// How many this hold queued.
    pub done: u32,
}

/// One more of `cmd` ("train <troop>" or "brew <spell>"); its refusal, if any.
fn repeat_once(w: &mut World, cmd: &str) -> Result<(), String> {
    let now = now_ms(w);
    let (verb, arg) = cmd.split_once(' ').unwrap_or((cmd, ""));
    match verb {
        "train" => {
            let t = Troop::from_key(arg).ok_or("No such troop")?;
            w.resource_mut::<Town>().train(t, now)
        }
        "brew" => {
            let sp = Spell::from_key(arg).ok_or("No such spell")?;
            w.resource_mut::<Town>().brew(sp, now)
        }
        _ => Err(String::new()),
    }
}

/// `repeat <cmd>` and `repeat off`.
fn repeat_start(w: &mut World, rest: &str) {
    *w.resource_mut::<Repeat>() = Repeat::default();
    if rest == "off" || !(rest.starts_with("train ") || rest.starts_with("brew ")) {
        return;
    }
    note_action(w, rest);
    let now = w.tick() as f64 * 1000.0 / f64::from(HZ);
    match repeat_once(w, rest) {
        Ok(()) => *w.resource_mut::<Repeat>() = Repeat { cmd: rest.to_string(), next: now + REPEAT_START_MS, every: REPEAT_EVERY_MS, until: now + REPEAT_MAX_MS, done: 1 },
        Err(why) if !why.is_empty() => toast(w, why),
        Err(_) => {}
    }
}

/// Each tick: the held card's next one, when due.
fn repeat_step(w: &mut World) {
    let now = w.tick() as f64 * 1000.0 / f64::from(HZ);
    let r = w.resource::<Repeat>().clone();
    if r.cmd.is_empty() || now + 0.5 < r.next {
        return;
    }
    if now > r.until || fight::active(w) {
        *w.resource_mut::<Repeat>() = Repeat::default();
        return;
    }
    match repeat_once(w, &r.cmd) {
        Ok(()) => {
            let tick_ms = 1000.0 / f64::from(HZ);
            let mut r = w.resource_mut::<Repeat>();
            r.done += 1;
            if now - r.next > tick_ms {
                r.next = now;
            }
            r.next += r.every;
            r.every = (r.every * REPEAT_QUICKER).max(REPEAT_FASTEST_MS);
        }
        Err(why) => {
            *w.resource_mut::<Repeat>() = Repeat::default();
            if !why.is_empty() {
                toast(w, why);
            }
        }
    }
}

/// F-08: a raid tap that lands off the battlefield.
pub const TOO_FAR: &str = "Too far: drop troops near the red line";

/// The wall a tap at screen point `p` (CSS px) most likely meant, when the
/// tile under it is empty (V-15): the nearest wall tile a few pixels below or
/// beside the tap (a wall's drawing stands up from its tile, over the ones
/// behind it), within about 20 px.
pub fn wall_near(w: &World, p: Vec2) -> Option<u32> {
    let v = w.resource::<CamView>();
    let town = w.resource::<Town>();
    const TRY: [(f32, f32); 11] = [(0.0, 7.0), (0.0, 13.0), (-7.0, 7.0), (7.0, 7.0), (0.0, 19.0), (-9.0, 0.0), (9.0, 0.0), (-8.0, 14.0), (8.0, 14.0), (0.0, -6.0), (0.0, 24.0)];
    TRY.iter().find_map(|&(dx, dy)| {
        let (x, z) = tile_at(v.view, p + Vec2::new(dx, dy), &v)?;
        town.at(x, z).filter(|b| b.kind == Kind::Wall).map(|b| b.id)
    })
}

/// A tap on building `id`, wherever it is: as tapping its tiles (collect
/// and select). Nothing for an unknown id.
pub fn tap_building(w: &mut World, id: u32) {
    let spot = w.resource::<Town>().get(id).map(|b| (b.x, b.z));
    if let Some((x, z)) = spot {
        tap_tile(w, x, z);
    }
}

/// The front-most painted building whose painting draws something at screen
/// point `p` (CSS pixels), and how near the camera its footprint's centre is
/// (along `paint::BACK`). Its silhouette, to a cell (`paint::opaque`), not
/// its tiles: a painting stands well above them.
pub fn card_at(w: &World, p: Vec2) -> Option<(u32, f32)> {
    let v = w.resource::<CamView>();
    let view = v.view;
    if view.x <= 0.0 || view.y <= 0.0 {
        return None;
    }
    let back = Vec3::from(paint::BACK);
    let town = w.resource::<Town>();
    let mut best: Option<(u32, f32)> = None;
    for d in &w.resource::<Shown>().buildings {
        let Some(b) = town.get(d.id) else { continue };
        if b.level == 0 {
            continue;
        }
        let Some(c) = paint::card(b.kind, b.level) else { continue };
        let centre = Vec3::new(d.home.x, 0.0, d.home.y) + d.shift;
        let depth = centre.dot(back);
        if best.is_some_and(|(_, near)| near >= depth) {
            continue;
        }
        let corners = paint::corners(c);
        let Some(at): Option<Vec<Vec2>> = corners.iter().map(|(q, _)| screen_at(view, centre + Vec3::from(*q), &v)).collect() else { continue };
        let hit = paint::TRIANGLES.iter().any(|t| {
            let (a, b2, c2) = (at[t[0]], at[t[1]], at[t[2]]);
            let den = (b2.y - c2.y) * (a.x - c2.x) + (c2.x - b2.x) * (a.y - c2.y);
            if den.abs() < 1e-6 {
                return false;
            }
            let l0 = ((b2.y - c2.y) * (p.x - c2.x) + (c2.x - b2.x) * (p.y - c2.y)) / den;
            let l1 = ((c2.y - a.y) * (p.x - c2.x) + (a.x - c2.x) * (p.y - c2.y)) / den;
            let l2 = 1.0 - l0 - l1;
            if l0 < 0.0 || l1 < 0.0 || l2 < 0.0 {
                return false;
            }
            let (u0, u1, u2) = (corners[t[0]].1, corners[t[1]].1, corners[t[2]].1);
            paint::opaque(c, l0 * u0[0] + l1 * u1[0] + l2 * u2[0], l0 * u0[1] + l1 * u1[1] + l2 * u2[1])
        });
        if hit {
            best = Some((d.id, depth));
        }
    }
    best
}

/// The least a collect bubble's tap target is, each way, in CSS px (wave 4).
pub const BUBBLE_HIT_PX: f32 = 44.0;

/// The building whose collect bubble is under screen point `p` (CSS
/// pixels), if any: the bubble's drawn box (as `place_labels` measures it)
/// with a few pixels' slack for a finger, and never less than
/// `BUBBLE_HIT_PX` square round its middle.
pub fn bubble_at(w: &World, p: Vec2) -> Option<u32> {
    const SLACK: f32 = 8.0;
    let v = w.resource::<CamView>();
    let view = v.view;
    if view.x <= 0.0 || view.y <= 0.0 {
        return None;
    }
    let right = camera_pose(&v).rotation * Vec3::X;
    for d in &w.resource::<Shown>().buildings {
        for &e in &d.parts {
            let Some(placed) = w.get::<Placed>(e) else { continue };
            let CanvasChild::Name(name) = &placed.child else { continue };
            if !name.starts_with("bubble-") {
                continue;
            }
            let Some(at) = w.get::<Transform>(e).map(|t| t.position) else { continue };
            let (Some(a), Some(b)) = (screen_at(view, at, &v), screen_at(view, at + right * placed.width, &v)) else { continue };
            let wpx = a.distance(b);
            // Wave 4: at least 44 x 44 px round the bubble's middle, however far
            // out the camera is (a finger's size).
            let (cx, cy) = (a.x, a.y - wpx * 0.575);
            let half_w = (wpx / 2.0 + SLACK).max(BUBBLE_HIT_PX / 2.0);
            let half_h = (wpx * 0.575 + SLACK).max(BUBBLE_HIT_PX / 2.0);
            let r = [cx - half_w, cy - half_h, cx + half_w, cy + half_h];
            if (r[0]..=r[2]).contains(&p.x) && (r[1]..=r[3]).contains(&p.y) {
                return Some(d.id);
            }
        }
    }
    None
}

/// Where on the screen a new or moved building should sit: the middle, a little
/// low (the HUD's bars take the top), in CSS pixels.
fn focus_px(view: Vec2) -> Vec2 {
    Vec2::new(view.x / 2.0, view.y * 0.55)
}

/// The tile point (in tiles from the grid's corner) at the screen's focus, if
/// there is a screen and it looks at the ground.
fn view_focus(w: &World) -> Option<(f32, f32)> {
    let v = w.resource::<CamView>();
    let g = ground_at(v.view, focus_px(v.view), &v)?;
    let half = GRID as f32 / 2.0;
    Some(((g.x + half).clamp(0.0, GRID as f32), (g.z + half).clamp(0.0, GRID as f32)))
}

/// `show_tile` for the tour (tut.rs).
pub fn show_tile_pub(w: &mut World, tx: f32, tz: f32) {
    show_tile(w, tx, tz);
}

/// Selects building `id` as the Build list's `select` does (tut.rs: resume's Finish window).
pub fn select_pub(w: &mut World, id: u32) {
    let busy = w.resource::<Town>().get(id).is_some_and(|b| b.busy());
    let mut ui = w.resource_mut::<Ui>();
    ui.selected = id;
    ui.row.clear();
    ui.last_sel = id;
    ui.last_sel_busy = busy;
}

/// V-02: brings the tile point (`tx`, `tz`) into view: when it shows under the
/// HUD's bands or off screen, the camera pans so it sits at the screen's focus.
fn show_tile(w: &mut World, tx: f32, tz: f32) {
    let half = GRID as f32 / 2.0;
    let target = Vec3::new(tx - half, 0.0, tz - half);
    let mut v = w.resource_mut::<CamView>();
    let view = v.view;
    if view.x <= 0.0 || view.y <= 0.0 {
        return;
    }
    // The safe part of the screen: clear of the top bars (and the ✓/✗ pair above
    // the piece), the side buttons and the bottom row.
    let safe = [view.x * 0.18, view.y * 0.38, view.x * 0.82, view.y * 0.78];
    if let Some(p) = screen_at(view, target, &v) {
        if p.x >= safe[0] && p.x <= safe[2] && p.y >= safe[1] && p.y <= safe[3] {
            return;
        }
    }
    let Some(g) = ground_at(view, focus_px(view), &v) else { return };
    v.pan_x += target.x - g.x;
    v.pan_z += target.z - g.z;
    v.vel = Vec2::ZERO;
    v.trail.clear();
    // The drawn camera too: `steer` writes it only when its own tick moves the
    // view, and this pan lands before it takes its "before".
    let pose = camera_pose(&v);
    drop(v);
    *w.require_mut::<Transform>("camera") = pose;
}

/// The grid tile under a point on the screen (CSS pixels), if any.
pub fn tile_at(view: Vec2, p: Vec2, v: &CamView) -> Option<(i32, i32)> {
    let hit = ground_at(view, p, v)?;
    let half = GRID as f32 / 2.0;
    let (x, z) = ((hit.x + half).floor() as i32, (hit.z + half).floor() as i32);
    (0..GRID).contains(&x).then_some(())?;
    (0..GRID).contains(&z).then_some(())?;
    Some((x, z))
}

/// A raid's tile under a point on the screen: as `tile_at`, the drop strip
/// round the plot too (`battle::on_field`). Raid taps and holds only; home
/// and edit mode stay on the plot.
pub fn field_tile_at(view: Vec2, p: Vec2, v: &CamView) -> Option<(i32, i32)> {
    let hit = ground_at(view, p, v)?;
    let half = GRID as f32 / 2.0;
    let (x, z) = ((hit.x + half).floor() as i32, (hit.z + half).floor() as i32);
    battle::on_field(x, z).then_some((x, z))
}

/// The point on the ground (y = 0) under a point on the screen, if any.
pub fn ground_at(view: Vec2, p: Vec2, v: &CamView) -> Option<Vec3> {
    if view.x <= 0.0 || view.y <= 0.0 {
        return None;
    }
    let cam = camera_pose(v);
    let pose = Mat4::from_rotation_translation(cam.rotation, cam.position);
    let inverse = lens().matrix(view).inverse();
    let ndc = Vec3::new(p.x / view.x * 2. - 1., 1. - p.y / view.y * 2., 0.);
    let near = inverse.project_point3(ndc);
    let far = inverse.project_point3(ndc.with_z(1.));
    let origin = pose.transform_point3(Vec3::ZERO);
    let dir = pose.transform_vector3(far - near).normalize();
    if dir.y >= -1e-4 {
        return None;
    }
    let t = -origin.y / dir.y;
    Some(origin + dir * t)
}

/// Where a world point shows on the screen (CSS pixels), if in front.
pub fn screen_at(view: Vec2, p: Vec3, v: &CamView) -> Option<Vec2> {
    if view.x <= 0.0 || view.y <= 0.0 {
        return None;
    }
    let cam = camera_pose(v);
    let pose = Mat4::from_rotation_translation(cam.rotation, cam.position);
    let clip = lens().matrix(view) * pose.inverse() * p.extend(1.0);
    if clip.w <= 1e-4 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    Some(Vec2::new((ndc.x + 1.0) / 2.0 * view.x, (1.0 - ndc.y) / 2.0 * view.y))
}

/// Coins (or grain) fly from building `id` to the HUD bar: `got` of `res`.
fn fly(w: &mut World, id: u32, got: u32) {
    if got == 0 {
        return;
    }
    let Some((kind, x, z, level)) = w.resource::<Town>().get(id).map(|b| (b.kind, b.x, b.z, b.level)) else { return };
    let Some((res, ..)) = kind.production(level.max(1)) else { return };
    let (cx, cz) = centre(x, z, kind.size());
    let at = {
        let v = w.resource::<CamView>();
        screen_at(v.view, Vec3::new(cx, 2.0, cz), &v).unwrap_or(v.view / 2.0)
    };
    let now = now_ms(w);
    let mut ui = w.resource_mut::<Ui>();
    ui.fly_seq += 1;
    ui.fly_res = res_name(res);
    ui.fly_x = at.x.max(0.0) as u32;
    ui.fly_y = at.y.max(0.0) as u32;
    ui.fly_n = got;
    ui.fly_from = now;
}

/// The world position of a footprint's centre.
fn centre(x: i32, z: i32, size: i32) -> (f32, f32) {
    let half = GRID as f32 / 2.0;
    (
        x as f32 + size as f32 / 2.0 - half,
        z as f32 + size as f32 / 2.0 - half,
    )
}

/// The custom Blender building set, walls, trees and rocks (art/custom/,
/// made by tools/blender/). Streamed: nothing a tick reads.
pub const MODELS: &[&str] = &[
    "keep_1.model",
    "keep_2.model",
    "keep_3.model",
    "mint.model",
    "farm.model",
    "treasury.model",
    "granary.model",
    "lodge.model",
    "barracks.model",
    "muster.model",
    "ballista_base.model",
    "ballista_top.model",
    "watchtower.model",
    "wall_straight.model",
    "wall_corner.model",
    "wall_post.model",
    "tree_1.model",
    "tree_2.model",
    "tree_3.model",
    "rock_1.model",
    "rock_2.model",
    "rock_3.model",
    "kit_keep_1.model",
    "kit_keep_2.model",
    "kit_keep_3.model",
    "kit_hall_1.model",
    "kit_hall_2.model",
    "kit_hall_3.model",
    "kit_hut.model",
    "kit_tower_1.model",
    "kit_tower_2.model",
    "kit_tower_3.model",
    "kit_cannon_base.model",
    "kit_cannon_1.model",
    "kit_cannon_2.model",
    "kit_cannon_3.model",
    "kit_wall_run.model",
    "kit_wall_post.model",
    STAND_IN_BLOCK,
];

/// The plain stand-in a painted kind with no 3D model of its own (Trebuchet,
/// Scholar's Hall, Mage Tower, Chapel: all 3x3) draws until its painting
/// arrives: art/custom/stand_in_block.glb (tools/stand_in_block.py), streamed
/// like the set's models. Not a cosmetic model: one named the tick its
/// building spawned was asked of the host before the present registered it.
pub const STAND_IN_BLOCK: &str = "stand_in_block.model";

/// Models a tick animates, so setup waits for them (`Game::ASSETS`): the
/// KayKit Knight (CC0, art/LICENSE-kaykit-adventurers.txt), drawn as the
/// Dragon Knight, with its clips stripped to `KNIGHT_CLIPS` by
/// tools/import_kaykit.py; the troops built on it; and the Footman (t1a).
pub const ANIMATED: &[&str] = &["knight.model", "bowman.model", "lancer.model", "cutpurse.model", "sapper.model", "wizard.model", "t1a.model"];
pub const KNIGHT_CLIPS: &[&str] = &["Idle", "Walking_A", "1H_Melee_Attack_Stab", "Hit_A", "Death_A"];
/// The Footman (art/t1a.glb, ART chat 2026-12-09): Mixamo clips, Run a 0.5 s loop (run A4, 2026-12-10),
/// Attack 1 s (one swing per hit).
pub const FOOTMAN_CLIPS: &[&str] = &["Idle", "Run", "Attack", "Hit", "Death"];
/// The Bowman (the Knight bare-headed with a bow, tools/import_kaykit.py --props).
pub const BOWMAN_CLIPS: &[&str] = &["Idle", "Walking_A", "2H_Ranged_Shoot", "Hit_A", "Death_A"];
/// The Lancer (the Knight with helmet, cape and a lance).
pub const LANCER_CLIPS: &[&str] = &["2H_Melee_Idle", "Walking_A", "2H_Melee_Attack_Stab", "Hit_A", "Death_A"];
/// The Cutpurse (the Knight small and bare-headed, a sack and a knife): it runs.
pub const CUTPURSE_CLIPS: &[&str] = &["Idle", "Running_A", "1H_Melee_Attack_Stab", "Hit_A", "Death_A"];
/// The Sapper (the Knight small and bare-headed, a powder keg): it runs.
pub const SAPPER_CLIPS: &[&str] = &["Idle", "Running_A", "1H_Melee_Attack_Stab", "Hit_A", "Death_A"];
/// The Wizard (the Knight bare-headed in its cape, a pointed hat and a staff): it walks.
pub const WIZARD_CLIPS: &[&str] = &["Idle", "Walking_A", "1H_Melee_Attack_Stab", "Hit_A", "Death_A"];

/// The model pieces for a kind: (model, x and z offset from the footprint's
/// centre in tiles, scale, yaw).
fn kit_band(level: u8, names: [&'static str; 3]) -> &'static str {
    names[match level {
        0..=3 => 0,
        4..=6 => 1,
        _ => 2,
    }]
}

fn pieces(kind: Kind, level: u8, _enemy: bool) -> Vec<(&'static str, f32, f32, f32, f32)> {
    // The custom Blender set (tools/blender/README.md): 1 tile = 1 unit, origin
    // at the footprint centre, drawn at scale 1 and never turned (their
    // back faces are dropped for this camera).
    // Each scaled so its widest side nearly fills the footprint, as the
    // target's buildings do (widths measured from the exported glbs).
    let (name, k) = match kind {
        // Chunky-toy kit (art/kit, tools/import_chunky.py): already fitted to
        // the footprint, so the old squash-and-scale is 1.
        Kind::TownHall => (kit_band(level, ["kit_keep_1.model", "kit_keep_2.model", "kit_keep_3.model"]), 1.0),
        Kind::GoldMine => ("mint.model", 1.0),
        Kind::ElixirCollector => ("farm.model", 1.02),
        Kind::GoldStorage => ("treasury.model", 1.1),
        Kind::ElixirStorage => ("granary.model", 1.06),
        Kind::BuilderHut => ("kit_hut.model", 1.0),
        Kind::Barracks => (kit_band(level, ["kit_hall_1.model", "kit_hall_2.model", "kit_hall_3.model"]), 1.0),
        Kind::ArmyCamp => ("muster.model", 1.04),
        // The pad stays put; the weapon (index 2, with the yard at 0) yaws.
        Kind::Cannon => {
            let weapon = kit_band(level, ["kit_cannon_1.model", "kit_cannon_2.model", "kit_cannon_3.model"]);
            return vec![("kit_cannon_base.model", 0.0, 0.0, 1.0, 0.0), (weapon, 0.0, 0.0, 1.0, 0.0)];
        }
        Kind::ArcherTower => (kit_band(level, ["kit_tower_1.model", "kit_tower_2.model", "kit_tower_3.model"]), 1.0),
        Kind::Wall => ("kit_wall_post.model", 1.0),
        // No models yet (art pass): drawn from shapes (`spawn_trebuchet`, `spawn_trap`).
        // The Scholar's Hall too (`spawn_hall`), the Skyguard (`spawn_skyguard`)
        // and the Mage Tower (`spawn_mage_tower`).
        // The Chapel (`spawn_chapel`) and the Sky Keg (`spawn_trap`) too.
        Kind::Mortar | Kind::Bomb | Kind::SpringTrap | Kind::GiantBomb | Kind::Lab | Kind::AirDefense | Kind::MageTower | Kind::Chapel | Kind::AirBomb | Kind::Roost => return Vec::new(),
    };
    vec![(name, 0.0, 0.0, k, 0.0)]
}

fn colour(kind: Kind) -> &'static str {
    match kind {
        Kind::TownHall => "#b5651d",
        Kind::GoldMine => "#d4a017",
        Kind::ElixirCollector => "#a24bc4",
        Kind::GoldStorage => "#f1c232",
        Kind::ElixirStorage => "#c27ba0",
        Kind::BuilderHut => "#8d6e63",
        Kind::Barracks => "#9e3b2e",
        Kind::ArmyCamp => "#7a6a4f",
        Kind::Cannon => "#555b63",
        Kind::ArcherTower => "#8a7f72",
        Kind::Wall => "#d8c3a0",
        Kind::Mortar => "#8d8a84",
        Kind::Bomb | Kind::GiantBomb => "#6d4325",
        Kind::SpringTrap => "#9e9e9e",
        Kind::Lab => "#3f6fb5",
        Kind::AirDefense => "#2f5d8a",
        Kind::MageTower => "#6a3fa0",
        Kind::Chapel => "#3d7fc4",
        Kind::AirBomb => "#4fa3d9",
        Kind::Roost => "#a3221a",
    }
}

/// The Trebuchet from shapes until it has a model (art pass): a stone
/// footing, a timber A-frame, the throwing arm cocked back with its
/// counterweight, and a stone in the sling.
fn spawn_trebuchet(w: &mut World, cx: f32, cz: f32, busy: bool) -> Vec<Entity> {
    let wood = "#7b5230";
    let mut parts = vec![
        w.spawn((Transform::at(cx, 0.006, cz), Mesh::cuboid(Vec3::new(2.9, 0.012, 2.9)), Material::hex("#d9b77a").rough(1.0))),
        w.spawn((Transform::at(cx, 0.25, cz), Mesh::cuboid(Vec3::new(2.4, 0.5, 2.4)), Material::hex("#8d8a84").rough(0.95))),
        w.spawn((Transform::at(cx, 0.56, cz), Mesh::cuboid(Vec3::new(2.0, 0.12, 2.0)), Material::hex("#a39f97").rough(0.95))),
    ];
    // Two A-frames, one each side of the arm.
    for dx in [-0.55f32, 0.55] {
        for dz in [-0.45f32, 0.45] {
            let mut t = Transform::at(cx + dx, 1.45, cz + dz * 0.6);
            t.rotation = Quat::from_rotation_x(-dz.signum() * 0.32);
            parts.push(w.spawn((t, Mesh::cuboid(Vec3::new(0.16, 1.9, 0.16)), Material::hex(wood).rough(0.9))));
        }
    }
    parts.push(w.spawn((Transform::at(cx, 2.3, cz), Mesh::cuboid(Vec3::new(1.4, 0.14, 0.14)), Material::hex("#4e3420"))));
    // The arm, cocked: the sling end low toward +z, the counterweight up.
    let tilt = 0.75f32;
    let mut arm = Transform::at(cx, 2.3, cz);
    arm.rotation = Quat::from_rotation_x(tilt);
    parts.push(w.spawn((arm, Mesh::cuboid(Vec3::new(0.15, 0.15, 3.2)), Material::hex(wood).rough(0.9))));
    // sin and cos of the tilt (0.75 rad; the determinism lint bars f32::sin).
    let (s, c) = (0.6816f32, 0.7317f32);
    // Along the arm's local +z: (0, -sin, cos) after the turn about x.
    let at = |d: f32| Vec3::new(cx, 2.3 - s * d, cz + c * d);
    let cw = at(-1.25);
    parts.push(w.spawn((Transform::at(cw.x, cw.y, cw.z), Mesh::cuboid(Vec3::new(0.62, 0.62, 0.62)), Material::hex("#5f5b55").rough(0.9))));
    let st = at(1.45);
    parts.push(w.spawn((Transform::at(st.x, st.y.max(0.75), st.z), Mesh::sphere(0.22), Material::hex("#6f6a62").rough(0.9))));
    if busy {
        site(w, &mut parts, cx, cz, 3.0);
    }
    parts
}

/// The Scholar's Hall from shapes until it has a model (art pass): a stone
/// footing, a pale stone hall with a slate roof, and a round study tower
/// with a blue dome and a brass telescope; higher levels raise the tower.
fn spawn_hall(w: &mut World, cx: f32, cz: f32, level: u8, busy: bool, ghost: Option<bool>) -> Vec<Entity> {
    let tint = |hex: &str| match ghost {
        Some(true) => "#7ee787".to_string(),
        Some(false) => "#ff6b6b".to_string(),
        None => hex.to_string(),
    };
    let up = 0.12 * f32::from(level.clamp(1, 6) - 1);
    let mut parts = vec![
        w.spawn((Transform::at(cx, 0.006, cz), Mesh::cuboid(Vec3::new(2.9, 0.012, 2.9)), Material::hex("#d9b77a").rough(1.0))),
        w.spawn((Transform::at(cx, 0.15, cz), Mesh::cuboid(Vec3::new(2.6, 0.3, 2.6)), Material::hex(&tint("#8d8a84")).rough(0.95))),
        // The hall: pale stone walls, a dark slate roof.
        w.spawn((Transform::at(cx - 0.35, 0.85, cz + 0.3), Mesh::cuboid(Vec3::new(1.7, 1.1, 1.7)), Material::hex(&tint("#e6dcc4")).rough(0.9))),
        // The study tower.
        w.spawn((Transform::at(cx + 0.55, 1.2 + up / 2.0, cz - 0.55), Mesh::cylinder(0.62, 2.1 + up), Material::hex(&tint("#d8ccb0")).rough(0.9))),
        w.spawn((Transform::at(cx + 0.55, 2.3 + up, cz - 0.55), Mesh::cylinder(0.7, 0.12), Material::hex(&tint("#8d8a84")))),
        w.spawn((Transform::at(cx + 0.55, 2.4 + up, cz - 0.55), Mesh::sphere(0.58), Material::hex(&tint(colour(Kind::Lab))).rough(0.4))),
    ];
    // A pitched slate roof over the hall, ridge along z.
    for (dx, tilt) in [(-0.42f32, 0.55f32), (0.42, -0.55)] {
        let mut roof = Transform::at(cx - 0.35 + dx, 1.66, cz + 0.3);
        roof.rotation = Quat::from_rotation_z(tilt);
        parts.push(w.spawn((roof, Mesh::cuboid(Vec3::new(1.1, 0.1, 1.9)), Material::hex(&tint("#4a5a73")).rough(0.8))));
    }
    // A brass telescope out of the dome, and a lit window.
    let mut scope = Transform::at(cx + 0.85, 2.75 + up, cz - 0.85);
    scope.rotation = Quat::from_rotation_x(-0.6);
    parts.push(w.spawn((scope, Mesh::cylinder(0.08, 0.7), Material::hex("#c9a23a").rough(0.3))));
    parts.push(w.spawn((Transform::at(cx - 0.35, 0.95, cz + 1.16), Mesh::cuboid(Vec3::new(0.4, 0.5, 0.04)), Material::hex("#ffd36b").emissive(1.2, 0.9, 0.3))));
    if busy {
        site(w, &mut parts, cx, cz, 3.0);
    }
    parts
}

/// The Chapel (Clash's Spell Factory) from shapes until the art pass: a
/// stone footing, a pale nave under a blue slate roof, a square bell tower
/// with a blue spire, and a glowing blue round window (the spells brewing).
/// Higher levels gild the spire's tip.
fn spawn_chapel(w: &mut World, cx: f32, cz: f32, level: u8, busy: bool) -> Vec<Entity> {
    let blue = colour(Kind::Chapel);
    let mut parts = vec![
        w.spawn((Transform::at(cx, 0.006, cz), Mesh::cuboid(Vec3::new(2.9, 0.012, 2.9)), Material::hex("#d9b77a").rough(1.0))),
        w.spawn((Transform::at(cx, 0.15, cz), Mesh::cuboid(Vec3::new(2.6, 0.3, 2.6)), Material::hex("#8d8a84").rough(0.95))),
        // The nave, its long side toward the camera.
        w.spawn((Transform::at(cx - 0.25, 0.95, cz + 0.2), Mesh::cuboid(Vec3::new(2.0, 1.3, 1.5)), Material::hex("#efe6d2").rough(0.9))),
        // The bell tower and its spire.
        w.spawn((Transform::at(cx + 0.85, 1.45, cz - 0.6), Mesh::cuboid(Vec3::new(0.8, 2.3, 0.8)), Material::hex("#e3d8bf").rough(0.9))),
        w.spawn((Transform::at(cx + 0.85, 2.65, cz - 0.6), Mesh::cuboid(Vec3::new(0.92, 0.12, 0.92)), Material::hex("#8d8a84"))),
        w.spawn((Transform::at(cx + 0.85, 3.3, cz - 0.6), Mesh::cone(0.6, 1.3), Material::hex(blue).rough(0.55))),
        // A bell in the tower's open top, and a glowing round window.
        w.spawn((Transform::at(cx + 0.85, 2.3, cz - 0.19), Mesh::sphere(0.17), Material::hex("#c9a23a").rough(0.3))),
        w.spawn((Transform::at(cx - 0.25, 1.15, cz + 0.96), Mesh::cylinder(0.3, 0.04), Material::hex("#8fd3ff").emissive(0.8, 1.6, 2.4))),
    ];
    // The round window faces the camera (a disc stood up).
    if let Some(&win) = parts.last() {
        if let Some(mut t) = w.get_mut::<Transform>(win) {
            t.rotation = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        }
    }
    // A pitched blue roof over the nave, ridge along x.
    for (dz, tilt) in [(-0.4f32, -0.6f32), (0.4, 0.6)] {
        let mut roof = Transform::at(cx - 0.25, 1.85, cz + 0.2 + dz);
        roof.rotation = Quat::from_rotation_x(tilt);
        parts.push(w.spawn((roof, Mesh::cuboid(Vec3::new(2.2, 0.1, 1.0)), Material::hex(blue).rough(0.7))));
    }
    if level >= 2 {
        parts.push(w.spawn((Transform::at(cx + 0.85, 4.05, cz - 0.6), Mesh::sphere(0.13), Material::hex("#f2c94c").rough(0.3))));
    }
    if busy {
        site(w, &mut parts, cx, cz, 3.0);
    }
    parts
}

/// The Dragon Roost (DRAGON-ROOST-PLAN.md) from shapes, in the low-poly
/// style of the other shape-built buildings: a dark stone footing, two
/// horned dark-stone pillars holding a timber perch, a small red dragon
/// perched on it, a red banner with a gold diamond hanging from it, a straw
/// nest with two glowing eggs in front, and a fire bowl.
fn spawn_roost(w: &mut World, cx: f32, cz: f32, busy: bool) -> Vec<Entity> {
    let stone = "#6f675e";
    let red = ROOST_RED;
    let back = cz - 0.55;
    let mut parts = vec![
        w.spawn((Transform::at(cx, 0.006, cz), Mesh::cuboid(Vec3::new(2.9, 0.012, 2.9)), Material::hex("#d9b77a").rough(1.0))),
        w.spawn((Transform::at(cx, 0.17, cz), Mesh::cylinder(1.38, 0.34), Material::hex("#8e8273").rough(0.95))),
        w.spawn((Transform::at(cx, 0.36, cz), Mesh::cylinder(1.18, 0.06), Material::hex("#a99d8b").rough(0.95))),
        // The perch: a dark timber beam across two pillars.
        w.spawn((Transform::at(cx, 2.55, back), Mesh::cuboid(Vec3::new(2.3, 0.26, 0.34)), Material::hex("#5e4636").rough(0.9))),
        // The banner under the beam: red cloth, gold hems.
        w.spawn((Transform::at(cx, 1.78, back + 0.2), Mesh::cuboid(Vec3::new(0.86, 1.25, 0.05)), Material::hex(red).rough(0.8))),
        w.spawn((Transform::at(cx, 1.2, back + 0.23), Mesh::cuboid(Vec3::new(0.86, 0.09, 0.05)), Material::hex("#e0b03a").rough(0.4))),
        w.spawn((Transform::at(cx, 2.35, back + 0.23), Mesh::cuboid(Vec3::new(0.86, 0.09, 0.05)), Material::hex("#e0b03a").rough(0.4))),
        // The nest in front: straw, and two eggs warm with dragonfire.
        w.spawn((Transform::at(cx + 0.15, 0.47, cz + 0.6), Mesh::torus(0.5, 0.16), Material::hex("#a07a3a").rough(1.0))),
        w.spawn((Transform::at(cx + 0.15, 0.42, cz + 0.6), Mesh::cylinder(0.42, 0.08), Material::hex("#7d5a26").rough(1.0))),
        w.spawn((Transform::at(cx + 0.02, 0.6, cz + 0.55), Mesh::sphere(0.17), Material::hex("#e8742a").emissive(1.4, 0.45, 0.1))),
        w.spawn((Transform::at(cx + 0.3, 0.58, cz + 0.68), Mesh::sphere(0.15), Material::hex("#4fb08a").emissive(0.2, 0.9, 0.5))),
        // A fire bowl at the front corner.
        w.spawn((Transform::at(cx + 1.0, 0.55, cz + 0.95), Mesh::cylinder(0.12, 0.4), Material::hex("#4f4943").rough(0.7))),
        w.spawn((Transform::at(cx + 1.0, 0.8, cz + 0.95), Mesh::cylinder(0.26, 0.14), Material::hex("#4f4943").rough(0.7))),
        w.spawn((Transform::at(cx + 1.0, 1.0, cz + 0.95), Mesh::cone(0.18, 0.36), Material::hex("#ff9a3c").emissive(2.2, 0.9, 0.2))),
    ];
    for dx in [-0.9f32, 0.9] {
        // A dark stone pillar, its cap, and a pale horn curling outward.
        parts.push(w.spawn((Transform::at(cx + dx, 1.4, back), Mesh::cuboid(Vec3::new(0.5, 2.3, 0.5)), Material::hex(stone).rough(0.9))));
        parts.push(w.spawn((Transform::at(cx + dx, 2.62, back), Mesh::cuboid(Vec3::new(0.62, 0.16, 0.62)), Material::hex("#4f4943").rough(0.9))));
        let mut horn = Transform::at(cx + dx * 1.08, 3.0, back);
        horn.rotation = Quat::from_rotation_z(-dx.signum() * 0.4);
        parts.push(w.spawn((horn, Mesh::cone(0.16, 0.62), Material::hex("#e8dcc0").rough(0.6))));
    }
    // The banner's diamond (a square turned on its corner).
    let mut gem = Transform::at(cx, 1.85, back + 0.24);
    gem.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4);
    parts.push(w.spawn((gem, Mesh::cuboid(Vec3::new(0.32, 0.32, 0.04)), Material::hex("#f2c94c").rough(0.35))));
    // The dragon on the perch, looking out toward the camera: body, neck and
    // head, a horn each side, wings raised, a tail hanging behind the beam.
    let (dx, top) = (0.35f32, 2.68f32);
    parts.push(w.spawn((Transform::at(cx + dx, top + 0.2, back).with_scale(Vec3::new(0.32, 0.26, 0.4)), Mesh::sphere(1.0), Material::hex(red).rough(0.7))));
    let mut neck = Transform::at(cx + dx, top + 0.42, back + 0.22);
    neck.rotation = Quat::from_rotation_x(0.6);
    parts.push(w.spawn((neck, Mesh::cuboid(Vec3::new(0.16, 0.34, 0.16)), Material::hex(red).rough(0.7))));
    parts.push(w.spawn((Transform::at(cx + dx, top + 0.58, back + 0.36), Mesh::cuboid(Vec3::new(0.24, 0.2, 0.3)), Material::hex(red).rough(0.7))));
    parts.push(w.spawn((Transform::at(cx + dx, top + 0.53, back + 0.54), Mesh::cuboid(Vec3::new(0.16, 0.12, 0.14)), Material::hex("#8a3028").rough(0.7))));
    for side in [-1.0f32, 1.0] {
        let mut h = Transform::at(cx + dx + side * 0.08, top + 0.74, back + 0.3);
        h.rotation = Quat::from_rotation_x(-0.5);
        parts.push(w.spawn((h, Mesh::cone(0.04, 0.18), Material::hex("#e8dcc0"))));
        let mut wing = Transform::at(cx + dx + side * 0.36, top + 0.45, back - 0.02);
        wing.rotation = Quat::from_rotation_z(side * 0.75);
        parts.push(w.spawn((wing, Mesh::cuboid(Vec3::new(0.5, 0.04, 0.42)), Material::hex("#6e2a22").rough(0.8))));
        parts.push(w.spawn((Transform::at(cx + dx + side * 0.1, top + 0.6, back + 0.5), Mesh::sphere(0.03), Material::hex("#ffd36b").emissive(1.6, 1.2, 0.3))));
    }
    let mut tail = Transform::at(cx + dx - 0.05, top - 0.05, back - 0.32);
    tail.rotation = Quat::from_rotation_x(-0.7);
    parts.push(w.spawn((tail, Mesh::cuboid(Vec3::new(0.1, 0.1, 0.5)), Material::hex(red).rough(0.7))));
    if busy {
        site(w, &mut parts, cx, cz, 3.0);
    }
    parts
}

/// The Mage Tower (Clash's Wizard Tower) from shapes until the art pass:
/// a stone footing, a squat dark-stone tower narrowing to a violet-trimmed
/// parapet, a pointed violet roof on four posts, and under it a glowing orb
/// its bolts fly from (`fight::MAGE_ORB_Y`). Higher levels raise a gold band.
fn spawn_mage_tower(w: &mut World, cx: f32, cz: f32, level: u8, busy: bool) -> Vec<Entity> {
    let stone = "#5b5866";
    let trim = colour(Kind::MageTower);
    let orb = fight::MAGE_ORB_Y;
    let mut parts = vec![
        w.spawn((Transform::at(cx, 0.006, cz), Mesh::cuboid(Vec3::new(2.9, 0.012, 2.9)), Material::hex("#d9b77a").rough(1.0))),
        w.spawn((Transform::at(cx, 0.2, cz), Mesh::cylinder(1.35, 0.4), Material::hex("#7d7a84").rough(0.95))),
        // The tower: a wide base, a narrower shaft, a parapet ring.
        w.spawn((Transform::at(cx, 1.0, cz), Mesh::cylinder(1.05, 1.3), Material::hex(stone).rough(0.9))),
        w.spawn((Transform::at(cx, 2.1, cz), Mesh::cylinder(0.85, 0.95), Material::hex("#4c4957").rough(0.9))),
        w.spawn((Transform::at(cx, 2.66, cz), Mesh::cylinder(1.0, 0.18), Material::hex(trim).rough(0.6))),
        // A lit arrow slit facing the camera.
        w.spawn((Transform::at(cx, 1.3, cz + 1.04), Mesh::cuboid(Vec3::new(0.16, 0.5, 0.04)), Material::hex("#d1a8ff").emissive(1.0, 0.6, 1.8))),
        // The roof on its posts, and the orb under it.
        w.spawn((Transform::at(cx, 4.35, cz), Mesh::cone(0.95, 1.1), Material::hex(trim).rough(0.55))),
        w.spawn((Transform::at(cx, 3.82, cz), Mesh::cylinder(1.0, 0.1), Material::hex("#3d2a5c").rough(0.7))),
        w.spawn((Transform::at(cx, orb, cz), Mesh::sphere(0.34), Material::hex("#c89bff").emissive(1.3, 0.7, 2.2))),
    ];
    for (dx, dz) in [(0.7f32, 0.7f32), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)] {
        parts.push(w.spawn((Transform::at(cx + dx, 3.25, cz + dz), Mesh::cuboid(Vec3::new(0.14, 1.1, 0.14)), Material::hex("#4c4957").rough(0.9))));
    }
    if level >= 3 {
        // A gold band round the shaft from level 3.
        parts.push(w.spawn((Transform::at(cx, 1.7, cz), Mesh::torus(0.9, 0.06), Material::hex("#f2c94c").rough(0.4))));
    }
    if busy {
        site(w, &mut parts, cx, cz, 3.0);
    }
    parts
}

/// The Skyguard's blue trim and the Roost's red, in the paintings' muted
/// slate blue and brick red (the 3D defences stand among the paintings).
const SKYGUARD_BLUE: &str = "#55688f";
const ROOST_RED: &str = "#a8423a";

/// The Skyguard's launcher sits this high, on top of its tower.
const SKYGUARD_DECK: f32 = 2.05;
/// The launcher at rest aims toward the camera's side of the map.
const SKYGUARD_REST: f32 = std::f32::consts::FRAC_PI_4;

/// The Skyguard (Clash's Air Defense) from shapes until the art pass: a
/// stone footing, a round stone tower with a timber deck and a blue roof
/// ring, and on top a great crossbow tilted up at the sky (`skyguard_bow`,
/// last, so a raid can turn it). Higher levels raise the tower a little.
fn spawn_skyguard(w: &mut World, cx: f32, cz: f32, level: u8, busy: bool, ghost: Option<bool>) -> Vec<Entity> {
    let tint = |hex: &str| match ghost {
        Some(true) => "#7ee787".to_string(),
        Some(false) => "#ff6b6b".to_string(),
        None => hex.to_string(),
    };
    let up = skyguard_rise(level);
    let mut parts = vec![
        w.spawn((Transform::at(cx, 0.006, cz), Mesh::cuboid(Vec3::new(2.9, 0.012, 2.9)), Material::hex("#d9b77a").rough(1.0))),
        w.spawn((Transform::at(cx, 0.15, cz), Mesh::cuboid(Vec3::new(2.5, 0.3, 2.5)), Material::hex(&tint("#a99d8b")).rough(0.95))),
        // The tower, a little narrower at the top.
        w.spawn((Transform::at(cx, 0.3 + (1.2 + up) / 2.0, cz), Mesh::cylinder(0.95, 1.2 + up), Material::hex(&tint("#cfc3ae")).rough(0.9))),
        w.spawn((Transform::at(cx, 1.5 + up + 0.2, cz), Mesh::cylinder(0.85, 0.4), Material::hex(&tint("#b9ad98")).rough(0.9))),
        // The deck and its blue ring.
        w.spawn((Transform::at(cx, SKYGUARD_DECK + up - 0.1, cz), Mesh::cylinder(1.05, 0.14), Material::hex(&tint("#8a6a4e")).rough(0.85))),
        w.spawn((Transform::at(cx, SKYGUARD_DECK + up - 0.2, cz), Mesh::torus(1.0, 0.07), Material::hex(&tint(SKYGUARD_BLUE)).rough(0.5))),
    ];
    // Four merlons round the deck.
    for (dx, dz) in [(0.8f32, 0.0f32), (-0.8, 0.0), (0.0, 0.8), (0.0, -0.8)] {
        parts.push(w.spawn((Transform::at(cx + dx, SKYGUARD_DECK + up + 0.12, cz + dz), Mesh::cuboid(Vec3::new(0.28, 0.3, 0.28)), Material::hex(&tint("#b9ad98")).rough(0.9))));
    }
    for (e, ..) in skyguard_bow(w, cx, cz, level, SKYGUARD_REST) {
        parts.push(e);
    }
    if busy {
        site(w, &mut parts, cx, cz, 3.0);
    }
    parts
}

/// How much a Skyguard's tower rises with its level.
fn skyguard_rise(level: u8) -> f32 {
    0.1 * f32::from(level.clamp(1, 6) - 1)
}

/// The Skyguard's great crossbow facing `yaw`: a turntable, a stock tilted
/// up, the bow arms and a bolt. Each part with its offset and turn from the
/// deck centre when facing +z (for `fight::add_turret`). `SKYGUARD_BOW_PARTS` parts.
fn skyguard_bow(w: &mut World, cx: f32, cz: f32, level: u8, yaw: f32) -> Vec<(Entity, Vec3, Quat)> {
    let pivot = Vec3::new(cx, SKYGUARD_DECK + skyguard_rise(level), cz);
    let turn = Quat::from_rotation_y(yaw);
    // Tilted 0.6 rad up: along its local +z is (0, sin, cos) (the
    // determinism lint bars f32::sin, so the numbers are written out).
    let tilt = Quat::from_rotation_x(-0.6);
    let (s, c) = (0.5646f32, 0.8253f32);
    let along = |d: f32, lift: f32| Vec3::new(0.0, 0.35 + s * d + lift, c * d);
    let shapes: [(Vec3, Quat, Mesh, Material); SKYGUARD_BOW_PARTS] = [
        (Vec3::new(0.0, 0.08, 0.0), Quat::IDENTITY, Mesh::cylinder(0.5, 0.16), Material::hex("#6b625a").rough(0.8)),
        (along(0.0, 0.0), tilt, Mesh::cuboid(Vec3::new(0.22, 0.2, 1.5)), Material::hex("#8a6a4e").rough(0.85)),
        (along(0.5, 0.0), tilt, Mesh::cuboid(Vec3::new(1.5, 0.12, 0.12)), Material::hex("#5e4636").rough(0.8)),
        (along(0.1, 0.16), tilt, Mesh::cuboid(Vec3::new(0.08, 0.08, 1.3)), Material::hex("#cfd8dc").rough(0.4)),
        (along(0.82, 0.16), tilt * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), Mesh::cone(0.1, 0.22), Material::hex(SKYGUARD_BLUE).rough(0.5)),
    ];
    shapes
        .into_iter()
        .map(|(off, rot, mesh, look)| {
            let at = pivot + turn * off;
            let mut t = Transform::at(at.x, at.y, at.z);
            t.rotation = turn * rot;
            (w.spawn((t, mesh, look)), off, rot)
        })
        .collect()
}
const SKYGUARD_BOW_PARTS: usize = 5;

/// A trap from shapes. Armed (the owner's small marker): a Powder Keg is a
/// little banded barrel with a fuse, a Great Keg a big one, a Snare a steel
/// plate with its coiled spring. Sprung: a scorch mark, or the spring loose.
fn spawn_trap(w: &mut World, kind: Kind, cx: f32, cz: f32, armed: bool, busy: bool) -> Vec<Entity> {
    let mut parts = Vec::new();
    match (kind, armed) {
        (Kind::SpringTrap, _) => {
            parts.push(w.spawn((Transform::at(cx, 0.03, cz), Mesh::cylinder(0.38, 0.06), Material::hex("#8f8f8f").rough(0.5))));
            let y = if armed { 0.1 } else { 0.32 };
            for k in 0..3 {
                parts.push(w.spawn((Transform::at(cx, y + k as f32 * if armed { 0.04 } else { 0.12 }, cz), Mesh::torus(0.2, 0.04), Material::hex("#cfcfcf").rough(0.3))));
            }
            if armed {
                parts.push(w.spawn((Transform::at(cx, 0.2, cz), Mesh::cylinder(0.16, 0.03), Material::hex("#7b5230"))));
            }
        }
        (Kind::AirBomb, true) => {
            // A small keg on a post with a pale-blue kite above it (Clash's
            // Air Bomb hangs in the air).
            parts.push(w.spawn((Transform::at(cx, 0.35, cz), Mesh::cylinder(0.04, 0.7), Material::hex("#7b5230"))));
            parts.push(w.spawn((Transform::at(cx, 0.8, cz), Mesh::cylinder(0.2, 0.3), Material::hex("#6d4325").rough(0.85))));
            parts.push(w.spawn((Transform::at(cx, 0.8, cz), Mesh::torus(0.2, 0.03), Material::hex("#3b3b3b"))));
            let mut kite = Transform::at(cx, 1.3, cz);
            kite.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4);
            parts.push(w.spawn((kite, Mesh::cuboid(Vec3::new(0.36, 0.36, 0.04)), Material::hex(colour(Kind::AirBomb)).rough(0.6))));
        }
        (_, true) => {
            let (r, h) = if kind == Kind::GiantBomb { (0.55, 0.75) } else { (0.24, 0.4) };
            parts.push(w.spawn((Transform::at(cx, h / 2.0, cz), Mesh::cylinder(r, h), Material::hex("#6d4325").rough(0.85))));
            for y in [h * 0.25, h * 0.75] {
                parts.push(w.spawn((Transform::at(cx, y, cz), Mesh::torus(r, 0.035), Material::hex("#3b3b3b"))));
            }
            parts.push(w.spawn((Transform::at(cx, h + 0.1, cz), Mesh::cylinder(0.03, 0.2), Material::hex("#e8d9b0"))));
        }
        (_, false) => {
            let r = if kind == Kind::GiantBomb { 0.9 } else { 0.45 };
            parts.push(w.spawn((Transform::at(cx, 0.012, cz), Mesh::cylinder(r, 0.02), Material::hex("#3a2e26").rough(1.0))));
        }
    }
    if busy {
        site(w, &mut parts, cx, cz, kind.size() as f32);
    }
    parts
}

/// Spawns one building's parts: a stone base, a body that grows with level,
/// a roof, a yellow scaffold cap while builders work, and a glowing bubble
/// when there's plenty to collect.
fn spawn_building(w: &mut World, kind: Kind, x: i32, z: i32, level: u8, busy: bool, ready: bool, ghost: Option<bool>, enemy: bool) -> Vec<Entity> {
    let s = kind.size() as f32;
    let (cx, cz) = centre(x, z, kind.size());
    // A first build (level 0): not there yet, only its site (Clash).
    if busy && level == 0 && kind != Kind::Wall {
        return new_site(w, cx, cz, s);
    }
    // Painted kinds (paint.rs): the painting's hinged card on its own pad. A
    // ghost is the real thing too (the green or red footprint under it says
    // whether it fits).
    // The chunky kit draws these in 3D. Their paintings stay in the catalogue
    // (menus, `paint::card`) but the village shows the model.
    let chunky = matches!(kind, Kind::TownHall | Kind::Barracks | Kind::BuilderHut);
    if let Some(c) = paint::card(kind, level.max(1)).filter(|_| !chunky) {
        // First its stand-in (`Shown::swaps`): the kind's 3D model, or a
        // plain block for the kinds without one.
        let stand = pieces(kind, level.max(1), enemy).first().map_or_else(|| STAND_IN_BLOCK.to_string(), |p| p.0.to_string());
        let e = w.spawn((Transform::at(cx, 0.0, cz), Mesh::asset(stand)));
        let due = w.tick() + SWAP_TICKS;
        w.resource_mut::<Shown>().swaps.push((e, paint::name(c), due));
        let mut parts = vec![e];
        if busy {
            // The next level's painting, hidden: its texture loads while the
            // masons work, so the upgraded building never draws blank.
            if let Some(next) = paint::model_name(kind, level + 1).filter(|n| paint::model_name(kind, level).as_ref() != Some(n)) {
                parts.push(w.spawn((Transform::at(cx, 0.0, cz), Mesh::asset(next), Visible(false))));
            }
            site(w, &mut parts, cx, cz, s);
        }
        let _ = (ready, ghost, enemy);
        return parts;
    }
    if kind == Kind::Mortar {
        return spawn_trebuchet(w, cx, cz, busy);
    }
    if kind == Kind::Lab {
        // Like the other buildings, its ghost is the real thing (the pad says green or red).
        return spawn_hall(w, cx, cz, level, busy, None);
    }
    if kind == Kind::AirDefense {
        return spawn_skyguard(w, cx, cz, level, busy, None);
    }
    if kind == Kind::MageTower {
        return spawn_mage_tower(w, cx, cz, level, busy);
    }
    if kind == Kind::Chapel {
        return spawn_chapel(w, cx, cz, level, busy);
    }
    if kind == Kind::Roost {
        return spawn_roost(w, cx, cz, busy);
    }
    if kind.is_trap() {
        // The owner's village and ghosts show the trap armed (`spawn_trap`
        // is called directly for sprung ones).
        return spawn_trap(w, kind, cx, cz, true, busy);
    }
    let mut parts = Vec::new();
    let tint = |hex: &str| match ghost {
        Some(true) => "#7ee787".to_string(),
        Some(false) => "#ff6b6b".to_string(),
        None => hex.to_string(),
    };
    // A blocked ghost floats above what's in the way (draw lifts it), so it can't hide inside it.
    let lift = 0.0;
    // Finished buildings draw their models on a thin dirt yard; ghosts and
    // first builds keep plain shapes on a packed-earth plot.
    // A first build (level 0) shows the real building inside its fence (step 5.3).
    // The Shop's ghost is the real building too, lifted (its pad says green or red).
    let models = pieces(kind, level.max(1), enemy);
    if models.is_empty() {
        let plot = if kind == Kind::TownHall { "#cbbba0" } else { "#d6bb8a" };
        parts.push(w.spawn((
            Transform::at(cx, lift + 0.05, cz),
            Mesh::cuboid(Vec3::new(s - 0.25, 0.1, s - 0.25)),
            Material::hex(&tint(plot)).rough(1.0),
        )));
    } else {
        // A thin dirt yard just under the model, a little past its walls.
        parts.push(w.spawn((
            Transform::at(cx, 0.006, cz),
            Mesh::cuboid(Vec3::new(s - 0.1, 0.012, s - 0.1)),
            Material::hex("#d9b77a").rough(1.0),
        )));
    }
    if !models.is_empty() {
        for (name, dx, dz, k, yaw) in models {
            // Towers and the castle drawn squatter (and the castle wider), like the target.
            let (wide, tall) = (1.0, 1.0);
            let mut t = Transform::at(cx + dx, 0.012, cz + dz).with_scale(Vec3::new(k * wide, k * tall, k * wide));
            t.rotation = Quat::from_rotation_y(yaw);
            parts.push(w.spawn((t, Mesh::asset(name))));
        }
        if kind == Kind::ArcherTower {
            // An archer on the deck, bow in hand (turns to its target in a raid).
            for (e, ..) in archer(w, cx, cz, ARCHER_REST, tower_deck(level)) {
                parts.push(e);
            }
        }
        if busy {
            site(w, &mut parts, cx, cz, s);
        }
        // (A full producer's collect bubble is a HUD child over its roof, `draw`.)
        let _ = ready;
        return parts;
    }
    let h = if level == 0 { 0.35 } else { 0.5 + 0.45 * f32::from(level) };
    let body = if level == 0 { "#bdb5a6" } else { colour(kind) };
    parts.push(w.spawn((
        Transform::at(cx, lift + 0.2 + h / 2.0, cz),
        Mesh::cuboid(Vec3::new(s - 0.7, h, s - 0.7)),
        Material::hex(&tint(body)),
    )));
    if level > 0 {
        parts.push(w.spawn((
            Transform::at(cx, lift + 0.2 + h + 0.2, cz),
            Mesh::cuboid(Vec3::new(s - 0.4, 0.4, s - 0.4)),
            Material::hex(&tint("#6d4c41")),
        )));
    }
    if busy {
        site(w, &mut parts, cx, cz, s);
    }
    parts
}

/// The Watchtower's deck for a kit band (tools/import_chunky.py heights:
/// the walkway sits just under that band's roof).
fn tower_deck(level: u8) -> f32 {
    match level {
        0..=3 => 1.85,
        4..=6 => 2.25,
        _ => 2.6,
    }
}
/// The archer at rest faces the camera's side of the map.
const ARCHER_REST: f32 = std::f32::consts::FRAC_PI_4;
/// The Ballista model's bolt points this way at yaw 0 (tools/blender: turned
/// -45 degrees, toward the camera's left).
const BALLISTA_AIM: f32 = -std::f32::consts::FRAC_PI_4;
/// Which of a built Ballista's parts turns (`spawn_building`: 0 the yard,
/// 1 the platform, ballista_base; 2 the crossbow, ballista_top).
pub const BALLISTA_TOP: usize = 2;

/// The Watchtower's archer facing `yaw`: a green tunic, a face, a bow held
/// out in front. Each part with its offset and turn from the deck centre
/// when facing +z (for `fight::add_turret`).
fn archer(w: &mut World, cx: f32, cz: f32, yaw: f32, deck: f32) -> Vec<(Entity, Vec3, Quat)> {
    let pivot = Vec3::new(cx, deck, cz);
    let turn = Quat::from_rotation_y(yaw);
    let shapes: [(Vec3, Quat, Mesh, Material); 4] = [
        (Vec3::new(0.0, 0.24, 0.0), Quat::IDENTITY, Mesh::capsule(0.11, 0.36), Material::hex("#3f7a3a")),
        (Vec3::new(0.0, 0.52, 0.0), Quat::IDENTITY, Mesh::sphere(0.11), Material::hex("#f2c9a0")),
        (Vec3::new(0.0, 0.6, -0.02), Quat::IDENTITY, Mesh::cone(0.12, 0.14), Material::hex("#2e5a2a")),
        (Vec3::new(0.0, 0.36, 0.2), Quat::IDENTITY, Mesh::cuboid(Vec3::new(0.05, 0.6, 0.05)), Material::hex("#7b5230").rough(0.8)),
    ];
    shapes
        .into_iter()
        .map(|(off, rot, mesh, look)| {
            let at = pivot + turn * off;
            let mut t = Transform::at(at.x, at.y, at.z);
            t.rotation = turn * rot;
            (w.spawn((t, mesh, look)), off, rot)
        })
        .collect()
}

/// Which sides of tile (x, z) touch another wall: 1 = +x, 2 = -x, 4 = +z, 8 = -z.
fn joins(walls: &[(i32, i32)], x: i32, z: i32) -> u8 {
    let has = |a: i32, b: i32| walls.contains(&(a, b));
    u8::from(has(x + 1, z)) | u8::from(has(x - 1, z)) << 1 | u8::from(has(x, z + 1)) << 2 | u8::from(has(x, z - 1)) << 3
}

/// One wall piece, joined to its neighbours like the reference game's: a
/// post where the wall ends, turns or branches (none mid-run), and a
/// straight section from its centre to each neighbour on +x and +z (each
/// neighbour on -x or -z draws the section back to it). The set's
/// `wall_straight` runs along x; turned a quarter it runs along z.
/// A destroyed building in a raid (drawing only): a scorched pad, darker at
/// its heart, and a few low stone chunks in the paintings' warm stone, with a
/// charred beam and a roof tile among them. Laid out from the tile, so the
/// same ruin always looks the same. `s` is the footprint's side in tiles.
fn spawn_rubble(w: &mut World, cx: f32, cz: f32, s: f32, x: i32, z: i32) -> Vec<Entity> {
    let mut parts = vec![
        w.spawn((Transform::at(cx, 0.008, cz), Mesh::cuboid(Vec3::new(s - 0.35, 0.016, s - 0.35)), Material::hex("#54463a").rough(1.0))),
        w.spawn((Transform::at(cx, 0.018, cz), Mesh::cuboid(Vec3::new(s - 1.0, 0.016, s - 1.0)), Material::hex("#3e322a").rough(1.0))),
    ];
    // A small fixed hash of the tile and the chunk: 0 to 1.
    let r = |k: u32| -> f32 {
        let h = (x as u32).wrapping_mul(73_856_093) ^ (z as u32).wrapping_mul(19_349_663) ^ k.wrapping_mul(83_492_791);
        let h = h ^ (h >> 13);
        (h.wrapping_mul(0x5bd1_e995) >> 8) as f32 / (1u32 << 24) as f32
    };
    const LOOKS: [&str; 6] = ["#b7a184", "#9c8a70", "#c9b494", "#857360", "#5a3d26", "#a2513a"];
    let n = 4 + 2 * s as u32;
    let reach = (s - 1.1) / 2.0;
    for k in 0..n {
        let (a, b, c, d) = (r(k * 4), r(k * 4 + 1), r(k * 4 + 2), r(k * 4 + 3));
        let (px, pz) = (cx + (a * 2.0 - 1.0) * reach, cz + (b * 2.0 - 1.0) * reach);
        // Mostly stone; the fifth a charred beam, the sixth a roof tile.
        let look = LOOKS[(k as usize) % LOOKS.len()];
        let size = if look == "#5a3d26" {
            Vec3::new(0.7 + 0.3 * c, 0.1, 0.12)
        } else {
            let e = 0.3 + 0.34 * c;
            Vec3::new(e, e * (0.55 + 0.3 * d), e * (0.8 + 0.3 * d))
        };
        let mut t = Transform::at(px, size.y * 0.4, pz);
        t.rotation = Quat::from_rotation_y(d * 6.0) * Quat::from_rotation_x((c - 0.5) * 0.7) * Quat::from_rotation_z((a - 0.5) * 0.5);
        parts.push(w.spawn((t, Mesh::cuboid(size), Material::hex(look).rough(0.95))));
    }
    parts
}

fn spawn_wall(w: &mut World, x: i32, z: i32, joins: u8) -> Vec<Entity> {
    let (cx, cz) = centre(x, z, 1);
    let mut parts = Vec::new();
    let through = joins == 0b0011 || joins == 0b1100;
    if !through {
        parts.push(w.spawn((Transform::at(cx, 0.0, cz), Mesh::asset("kit_wall_post.model"))));
    }
    if joins & 1 != 0 {
        parts.push(w.spawn((Transform::at(cx + 0.5, 0.0, cz), Mesh::asset("kit_wall_run.model"))));
    }
    if joins & 4 != 0 {
        let mut t = Transform::at(cx, 0.0, cz + 0.5);
        t.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        parts.push(w.spawn((t, Mesh::asset("kit_wall_run.model"))));
    }
    parts
}

/// A mason (step 5.6, Clash's builders; drawing only): he lives in his
/// Mason's Lodge, walks out to his job when it starts, hammers just outside
/// its rope fence, and walks home when it ends. His parts are his own (not
/// the building's), placed each tick from village time, so a redraw, a
/// reload or time away puts him where he belongs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Data)]
pub struct Walker {
    /// The building he works on; 0 once he is walking home.
    pub job: u32,
    /// His Lodge.
    pub home: u32,
    pub body: Entity,
    pub face: Entity,
    pub cap: Entity,
    pub handle: Entity,
    pub head: Entity,
    /// Where he stands now (ground level).
    pub at: Vec3,
    /// Walking home: from where, and since when (village ms).
    pub from: Vec3,
    pub since: u64,
}

/// Tiles a mason walks a second.
const MASON_SPEED: f32 = 3.0;

/// How long a walk from `a` to `b` takes (village ms).
fn walk_ms(a: Vec3, b: Vec3) -> u64 {
    ((a.distance(b) / MASON_SPEED * 1000.0) as u64).clamp(400, 9000)
}

/// Where a mason hammers at a building on tile (x, z): just outside its
/// rope fence, on the side facing the camera; and the point he faces.
fn work_spot(kind: Kind, x: i32, z: i32) -> (Vec3, Vec3) {
    let (cx, cz) = centre(x, z, kind.size());
    let half = kind.size() as f32 / 2.0;
    (Vec3::new(cx + half + 0.32, 0.0, cz + half * 0.35), Vec3::new(cx, 0.0, cz))
}

/// How long a mason hammers at each stop round a site (village ms).
const HAMMER_MS: u64 = 2600;

/// Where a mason is `t` ms after reaching a site (Clash: he goes round the
/// building, stopping on each side to hammer, then moves on): the ring of
/// eight points just outside its rope fence, mid-sides (where he hammers)
/// and corners (which he walks round), starting at `work_spot`'s side.
/// (position, yaw, hammering).
fn round_site(kind: Kind, x: i32, z: i32, t: u64) -> (Vec3, f32, bool) {
    let (cx, cz) = centre(x, z, kind.size());
    let r = kind.size() as f32 / 2.0 + 0.32;
    let c = Vec3::new(cx, 0.0, cz);
    // Mid +x, corner, mid +z, corner, mid -x, corner, mid -z, corner.
    let ring: [Vec3; 8] = [
        work_spot(kind, x, z).0 - c,
        Vec3::new(r, 0.0, r),
        Vec3::new(0.2, 0.0, r),
        Vec3::new(-r, 0.0, r),
        Vec3::new(-r, 0.0, 0.0),
        Vec3::new(-r, 0.0, -r),
        Vec3::new(0.0, 0.0, -r),
        Vec3::new(r, 0.0, -r),
    ]
    .map(|p| c + p);
    let legs: Vec<u64> = (0..8).map(|i| walk_ms(ring[i], ring[(i + 1) % 8])).collect();
    let cycle: u64 = legs.iter().sum::<u64>() + 4 * HAMMER_MS;
    let mut left = t % cycle.max(1);
    for i in 0..8 {
        if i % 2 == 0 {
            if left < HAMMER_MS {
                let p = ring[i];
                return (p, exact_game::math::atan2(c.x - p.x, c.z - p.z), true);
            }
            left -= HAMMER_MS;
        }
        let (a, b) = (ring[i], ring[(i + 1) % 8]);
        if left < legs[i] {
            let k = left as f32 / legs[i] as f32;
            return (a.lerp(b, k), exact_game::math::atan2(b.x - a.x, b.z - a.z), false);
        }
        left -= legs[i];
    }
    (ring[0], 0.0, true)
}

/// A Lodge's door, where its mason comes and goes.
fn lodge_door(x: i32, z: i32) -> Vec3 {
    let (cx, cz) = centre(x, z, Kind::BuilderHut.size());
    Vec3::new(cx + 0.35, 0.0, cz + 1.25)
}

/// A mason's parts (blue tunic, face, orange cap, mallet), placed by `pose`.
fn spawn_mason(w: &mut World, job: u32, home: u32, at: Vec3) -> Walker {
    let body = w.spawn((Transform::at(at.x, 0.32, at.z), Mesh::capsule(0.16, 0.6), Material::hex("#3d6fb6")));
    let face = w.spawn((Transform::at(at.x, 0.74, at.z), Mesh::sphere(0.14), Material::hex("#f2c9a0")));
    let cap = w.spawn((Transform::at(at.x, 0.86, at.z), Mesh::cone(0.16, 0.16), Material::hex("#f08a2c")));
    let handle = w.spawn((Transform::at(at.x, 0.6, at.z), Mesh::cuboid(Vec3::new(0.05, 0.05, 0.36)), Material::hex("#7b5230").rough(0.9)));
    let head = w.spawn((Transform::at(at.x, 0.6, at.z), Mesh::cuboid(Vec3::new(0.1, 0.2, 0.1)), Material::hex("#5f5b55").rough(0.6)));
    Walker { job, home, body, face, cap, handle, head, at, from: at, since: 0 }
}

/// Puts a mason at `at` facing `yaw`: hammering (the mallet raised slowly,
/// brought down fast, about two blows a second, from `tick`) or walking
/// (a little bob each step, the mallet over his shoulder).
fn pose(w: &mut World, m: &Walker, at: Vec3, yaw: f32, hammering: bool, tick: u64) {
    let bob = if hammering { 0.0 } else { 0.05 * exact_game::math::sin(tick as f32 * 0.7).abs() };
    for (e, y) in [(m.body, 0.32), (m.face, 0.74), (m.cap, 0.86)] {
        if let Some(mut t) = w.get_mut::<Transform>(e) {
            t.position = Vec3::new(at.x, y + bob, at.z);
        }
    }
    let t = (tick % 18) as f32 / 18.0;
    // 0.55 rad: the head down in front of him; -1.1: raised over his shoulder.
    let a = if !hammering {
        -1.0
    } else if t < 0.7 {
        0.55 - 1.65 * (t / 0.7)
    } else {
        -1.1 + 1.65 * ((t - 0.7) / 0.3)
    };
    let turn = Quat::from_rotation_y(yaw);
    let rot = turn * Quat::from_rotation_x(a);
    let pivot = Vec3::new(at.x, 0.32 + bob, at.z) + turn * Vec3::new(0.0, 0.24, 0.18);
    let d = rot * Vec3::Z;
    if let Some(mut t) = w.get_mut::<Transform>(m.handle) {
        t.position = pivot + d * 0.16;
        t.rotation = rot;
    }
    if let Some(mut t) = w.get_mut::<Transform>(m.head) {
        t.position = pivot + d * 0.36;
        t.rotation = rot;
    }
    if let Some(mut tr) = w.get_mut::<Transform>(m.body) {
        tr.rotation = turn;
    }
}

fn despawn_mason(w: &mut World, m: &Walker) {
    for e in [m.body, m.face, m.cap, m.handle, m.head] {
        w.despawn(e);
    }
}

/// Each tick (drawing only): a mason for every job, out from his Lodge and
/// hammering; one whose job ended walks home and goes in. None in a raid.
fn draw_masons(w: &mut World, now: u64, raiding: bool) {
    let mut ms = std::mem::take(&mut w.resource_mut::<Shown>().masons);
    if raiding {
        for m in &ms {
            despawn_mason(w, m);
        }
        return;
    }
    let homes = screens::mason_homes(&w.resource::<Town>());
    for m in ms.iter_mut().filter(|m| m.job != 0) {
        match homes.iter().find(|(job, _)| *job == m.job) {
            Some(&(_, home)) => m.home = home,
            None => {
                m.job = 0;
                m.from = m.at;
                m.since = now;
            }
        }
    }
    for &(job, home) in &homes {
        if !ms.iter().any(|m| m.job == job) {
            let door = w.resource::<Town>().get(home).map_or(Vec3::ZERO, |h| lodge_door(h.x, h.z));
            ms.push(spawn_mason(w, job, home, door));
        }
    }
    let tick = w.tick();
    let mut keep = Vec::new();
    for mut m in ms {
        let door = w.resource::<Town>().get(m.home).map(|h| lodge_door(h.x, h.z));
        let job = w.resource::<Town>().get(m.job).map(|b| (work_spot(b.kind, b.x, b.z), b.started_at));
        let (at, yaw, hammering) = match (job, door) {
            (Some(((spot, face), started)), door) => {
                let door = door.unwrap_or(spot);
                let dur = walk_ms(door, spot);
                let gone = now.saturating_sub(started);
                if gone < dur && door.distance(spot) > 0.01 {
                    let k = gone as f32 / dur as f32;
                    (door.lerp(spot, k), exact_game::math::atan2(spot.x - door.x, spot.z - door.z), false)
                } else {
                    // At work: round the site, hammering at each side.
                    let _ = face;
                    let b = w.resource::<Town>().get(m.job).map(|b| (b.kind, b.x, b.z));
                    match b {
                        Some((kind, bx, bz)) => round_site(kind, bx, bz, gone - dur.min(gone)),
                        None => (spot, 0.0, true),
                    }
                }
            }
            (None, Some(door)) => {
                let dur = walk_ms(m.from, door);
                let gone = now.saturating_sub(m.since);
                if gone >= dur || m.from.distance(door) < 0.01 {
                    despawn_mason(w, &m);
                    continue;
                }
                let k = gone as f32 / dur as f32;
                (m.from.lerp(door, k), exact_game::math::atan2(door.x - m.from.x, door.z - m.from.z), false)
            }
            (None, None) => {
                despawn_mason(w, &m);
                continue;
            }
        };
        m.at = at;
        pose(w, &m, at, yaw, hammering, tick);
        keep.push(m);
    }
    w.resource_mut::<Shown>().masons = keep;
}

/// Each tick (drawing only): the Dragon Knight round his Roost, where
/// `roost::pose` says (stateless: from the village and its clock), idling or
/// walking with the knight model's own clips, at hero size. None in a raid,
/// before he is recruited, or without a Roost. Taps go through him to the
/// ground (taps pick tiles, never models).
fn draw_home_hero(w: &mut World, now: u64, raiding: bool) {
    let pose = if raiding { None } else { roost::pose(&w.resource::<Town>(), now) };
    let (had, was_walking) = {
        let sh = w.resource::<Shown>();
        (sh.hero, sh.hero_walking)
    };
    let Some(p) = pose else {
        if let Some(e) = had {
            w.despawn(e);
            w.resource_mut::<Shown>().hero = None;
        }
        return;
    };
    let (model, scale, [idle, walk, ..]) = fight::hero_look();
    let scale = scale * fight::HERO_SCALE;
    let half = GRID as f32 / 2.0;
    let mut t = Transform::at(p.x - half, 0.0, p.z - half).with_scale(scale);
    t.rotation = Quat::from_rotation_y(p.yaw);
    let clip = if p.walking { Animation::play(walk).speed(1.2) } else { Animation::play(idle) };
    let e = match had {
        Some(e) if w.get::<Transform>(e).is_some() => {
            if let Some(mut tr) = w.get_mut::<Transform>(e) {
                *tr = t;
            }
            if p.walking != was_walking {
                w.insert(e, clip);
            }
            e
        }
        _ => w.spawn((t, Mesh::asset(model), clip)),
    };
    let mut sh = w.resource_mut::<Shown>();
    sh.hero = Some(e);
    sh.hero_walking = p.walking;
}

/// The Lodges with a mason home asleep ("Z"): idle ones, less any whose
/// mason is still on his way home.
pub fn idle_lodges(w: &World) -> Vec<u32> {
    let walking: Vec<u32> = w.resource::<Shown>().masons.iter().filter(|m| m.job == 0).map(|m| m.home).collect();
    screens::idle_masons(&w.resource::<Town>()).into_iter().filter(|id| !walking.contains(id)).collect()
}

/// Clash's building-site fence: a short wooden stake at each corner and
/// mid-side, knee-high to the mason, with a golden rope sagging between
/// them, hugging the footprint.
fn rope_fence(w: &mut World, parts: &mut Vec<Entity>, cx: f32, cz: f32, s: f32) {
    let half = s / 2.0 + 0.02;
    let (top, sag) = (0.42f32, 0.12f32);
    // Stakes around the edge, in order: corners, plus one mid-side on 2+ tiles
    // (two on big plots), so the rope never spans more than about 1.5 tiles.
    let per = (s / 1.5).ceil().max(1.0) as i32;
    let mut ring: Vec<(f32, f32)> = Vec::new();
    for side in 0..4 {
        for i in 0..per {
            let t = -half + 2.0 * half * i as f32 / per as f32;
            ring.push(match side {
                0 => (t, -half),
                1 => (half, t),
                2 => (-t, half),
                _ => (-half, -t),
            });
        }
    }
    for &(px, pz) in &ring {
        parts.push(w.spawn((
            Transform::at(cx + px, top / 2.0 + 0.02, cz + pz),
            Mesh::cylinder(0.07, top + 0.06),
            Material::hex("#6d4a2a").rough(0.9),
        )));
    }
    let rope = |k: f32| top - 4.0 * sag * k * (1.0 - k);
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let n = 4;
        for j in 0..n {
            let (k0, k1) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
            let p0 = Vec3::new(a.0 + (b.0 - a.0) * k0, rope(k0), a.1 + (b.1 - a.1) * k0);
            let p1 = Vec3::new(a.0 + (b.0 - a.0) * k1, rope(k1), a.1 + (b.1 - a.1) * k1);
            let mid = (p0 + p1) / 2.0;
            let mut t = Transform::at(cx + mid.x, mid.y, cz + mid.z);
            t.rotation = Quat::from_rotation_arc(Vec3::Z, (p1 - p0).normalize_or_zero());
            parts.push(w.spawn((t, Mesh::cuboid(Vec3::new(0.07, 0.07, p0.distance(p1) + 0.03)), Material::hex("#f0bd45").emissive(0.25, 0.18, 0.04))));
        }
    }
}

/// An upgrade's site (Clash): the building stays as it is, inside the
/// knee-high rope fence, with the mason hammering just outside it.
fn site(w: &mut World, parts: &mut Vec<Entity>, cx: f32, cz: f32, s: f32) {
    // (Its mason hammers just outside: `draw_masons`.)
    rope_fence(w, parts, cx, cz, s);
}

/// A new building's site (Clash): the building isn't there yet. A small
/// timber frame stands at the back of the bare plot, the rope fence goes
/// round it, and the mason works inside.
fn new_site(w: &mut World, cx: f32, cz: f32, s: f32) -> Vec<Entity> {
    let mut parts = vec![w.spawn((
        Transform::at(cx, 0.01, cz),
        Mesh::cuboid(Vec3::new(s - 0.12, 0.02, s - 0.12)),
        Material::hex("#c9a66b").rough(1.0),
    ))];
    let wood = "#5a3b22";
    let half = s / 2.0;
    let span = (half * 0.55).min(0.9);
    let tall = (0.45 + 0.22 * s).min(1.35);
    let back = cz - half * 0.45;
    for dx in [-span, span] {
        parts.push(w.spawn((Transform::at(cx + dx, tall / 2.0, back), Mesh::cuboid(Vec3::new(0.1, tall, 0.1)), Material::hex(wood).rough(0.9))));
    }
    parts.push(w.spawn((Transform::at(cx, tall - 0.04, back), Mesh::cuboid(Vec3::new(2.0 * span + 0.24, 0.09, 0.09)), Material::hex(wood).rough(0.9))));
    parts.push(w.spawn((Transform::at(cx, tall * 0.45, back), Mesh::cuboid(Vec3::new(2.0 * span, 0.06, 0.06)), Material::hex(wood).rough(0.9))));
    // Two braces, corner to corner.
    for k in [-1.0f32, 1.0] {
        let (a, b) = (Vec3::new(cx - span * k, 0.05, back), Vec3::new(cx + span * k, tall * 0.45, back));
        let mut t = Transform::at((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, back);
        t.rotation = Quat::from_rotation_arc(Vec3::X, (b - a).normalize_or_zero());
        parts.push(w.spawn((t, Mesh::cuboid(Vec3::new(a.distance(b), 0.05, 0.05)), Material::hex("#7b5230").rough(0.9))));
    }
    // A short stack of planks waiting by the frame.
    if s >= 2.0 {
        for (i, y) in [0.04f32, 0.1].into_iter().enumerate() {
            let mut t = Transform::at(cx + half * 0.35, y, cz + half * 0.05 - i as f32 * 0.04);
            t.rotation = Quat::from_rotation_y(0.4);
            parts.push(w.spawn((t, Mesh::cuboid(Vec3::new(0.7, 0.06, 0.18)), Material::hex("#b07a43").rough(0.9))));
        }
    }
    // (Its mason hammers just outside the fence: `draw_masons`.)
    rope_fence(w, &mut parts, cx, cz, s);
    parts
}

/// The top band the HUD covers (CSS pixels from the top) at screen x: the
/// level ring and trophies on the left, the resource bars on the right, the
/// shield in the middle.
fn hud_band(view: Vec2, x: f32) -> f32 {
    let k = if view.x >= 1100.0 && view.y >= 700.0 { 1.55 } else { 1.0 };
    if x < 260.0 * k {
        120.0 * k
    } else if x > view.x - 200.0 * k {
        160.0 * k
    } else {
        // Under the trophy shield, which ends about 48 px down.
        54.0 * k
    }
}

/// How tall the bottom buttons (Info, Move, Upgrade, Build) stand, in CSS px.
const BOTTOM_BAND: f32 = 92.0;

/// Wave 4 (owner: no overlapping UI): the HUD's lanes, as screen rectangles
/// (left, top, right, bottom, CSS px) no world label may draw in: the top bar
/// (profile and trophies, the shield, the resource bars), the left and right
/// button columns, and the bottom bar (Attack, the selected building's
/// buttons, Collect all, Build). app.contract lays the HUD out to these
/// numbers; tools/overlap-check.mjs measures the real page against them.
pub fn hud_zones(view: Vec2) -> Vec<[f32; 4]> {
    let k = if view.x >= 1100.0 && view.y >= 700.0 { 1.55 } else { 1.0 };
    let (w, h) = (view.x, view.y);
    vec![
        // Top bar: the profile ring, name and trophies / Friends; the shield; the bars.
        [0.0, 0.0, 260.0 * k, 120.0 * k],
        [260.0 * k, 0.0, w - 200.0 * k, 58.0 * k],
        [w - 200.0 * k, 0.0, w, 160.0 * k],
        // Left column: the Study tab, and the buttons over Attack.
        [0.0, 110.0 * k, SIDE_BAND * k, h],
        [0.0, h - 160.0 * k, 172.0 * k, h],
        // Right column: Store, then Move / Feedback / Settings over Build.
        [w - SIDE_BAND * k, 160.0 * k, w, h],
        [w - 172.0 * k, h - 160.0 * k, w, h],
        // Bottom bar.
        [0.0, h - BOTTOM_BAND * k, w, h],
    ]
}

/// The least a selected building's name tag is drawn on screen (CSS px; the
/// tag is 170 wide with a 16 px level line, so 130 px keeps it at ~12 px).
const SEL_MIN_PX: f32 = 130.0;

/// How far a collect bubble or a Z bobs up (app.contract's `Doze`), in CSS px:
/// their boxes are counted that much taller when labels make way (wave 4).
const DOZE_LIFT_PX: f32 = 6.0;

/// How wide the side buttons' columns are (Study tab and Attack's column on the
/// left, Store/Edit/Settings on the right), in CSS px at the phone scale (V-09).
const SIDE_BAND: f32 = 66.0;

/// A building site's floating timer: its width in tiles, and the least it is
/// drawn on screen (CSS px; the label is 170 wide with a 24 px time, so 78 px
/// keeps the time at about 11 px).
const SITE_WIDTH: f32 = 7.0;
const SITE_MIN_PX: f32 = 78.0;

/// Screen rectangles (left, top, right, bottom) overlap.
/// The site timers' screen boxes (CSS px) the last tick placed, and whether
/// each shows (V-06: a crowded one hides instead of overlapping).
#[derive(Clone, Debug, Default, Resource)]
pub struct SiteLabels(pub Vec<(u32, [f32; 4], bool)>);

pub fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Each tick: a building's floating label (site timer or name tag) that
/// would reach under the HUD's top band hangs below the building instead;
/// a "Z" that would cover a label hides; and the ✓/✗ pair's spot follows
/// the ghost or the moved building.
fn place_labels(w: &mut World) {
    let v = w.resource::<CamView>().clone();
    let view = v.view;
    if view.x <= 0.0 || view.y <= 0.0 {
        return;
    }
    let right = camera_pose(&v).rotation * Vec3::X;
    // A world-width `wide` at `p` in pixels, and where `p` lands.
    let px = |p: Vec3, wide: f32| -> Option<(Vec2, f32)> {
        let a = screen_at(view, p, &v)?;
        let b = screen_at(view, p + right * wide, &v)?;
        Some((a, a.distance(b)))
    };
    let shown = std::mem::take(&mut w.resource_mut::<Shown>().buildings);
    let selected = w.resource::<Ui>().selected;
    let mut labels: Vec<[f32; 4]> = Vec::new();
    let mut zs: Vec<(Entity, [f32; 4])> = Vec::new();
    let mut bubbles: Vec<(Entity, [f32; 4])> = Vec::new();
    let zones = hud_zones(view);
    let in_zone = |r: [f32; 4]| zones.iter().any(|z| overlaps(*z, r));
    let mut sites: Vec<(u32, [f32; 4], bool)> = Vec::new();
    // The selected building's label goes first: it always shows, and others
    // make way for it (V-06).
    let mut order: Vec<&_> = shown.iter().collect();
    order.sort_by_key(|d| d.id != selected);
    for d in order {
        let Some((kind, level)) = w.resource::<Town>().get(d.id).map(|b| (b.kind, b.level)) else { continue };
        let s = kind.size() as f32;
        let centre = Vec3::new(d.home.x, 0.0, d.home.y) + d.shift;
        for &e in &d.parts {
            let Some(mut placed) = w.get::<Placed>(e).map(|p| p.clone()) else { continue };
            let name = match &placed.child {
                CanvasChild::Name(n) => n.clone(),
                _ => continue,
            };
            if name.starts_with("bubble-") {
                let at = w.get::<Transform>(e).map(|t| t.position).unwrap_or(centre);
                if let Some((p, wpx)) = px(at, placed.width) {
                    // Its box reaches DOZE_LIFT_PX higher: the bubble bobs up that far (app.contract's Doze).
                    bubbles.push((e, [p.x - wpx / 2.0, p.y - wpx * 1.15 - DOZE_LIFT_PX, p.x + wpx / 2.0, p.y]));
                }
                continue;
            }
            if name.starts_with("z-") {
                let at = centre + Vec3::new(0.6, label_height(kind, level) - 0.4, -0.6);
                if let Some((p, wpx)) = px(at, placed.width) {
                    zs.push((e, [p.x - wpx / 2.0, p.y - wpx * 1.2 - DOZE_LIFT_PX, p.x + wpx / 2.0, p.y]));
                }
                continue;
            }
            // V-06: a site's timer never shrinks below SITE_MIN_PX wide on screen
            // (its time then reads at ~11 px or more), however far out the camera is.
            // Wave 4: the selected name tag too (its level line at ~12 px or more).
            if name.starts_with("site-") || name == "sel-tag" {
                let above = centre + Vec3::new(0.0, label_height(kind, level), 0.0);
                if let Some((_, wpx)) = px(above, placed.width) {
                    let per = wpx / placed.width.max(1e-3);
                    let min_px = if name == "sel-tag" { SEL_MIN_PX } else { SITE_MIN_PX };
                    // The name tag may grow further than a timer: zoomed far out it is the one
                    // label left, and its text stays at 12 px or more (wave 4).
                    let most = if name == "sel-tag" { SITE_WIDTH * 6.0 } else { SITE_WIDTH * 2.5 };
                    let want = (min_px / per.max(1e-3)).clamp(SITE_WIDTH, most);
                    if (want - placed.width).abs() > 0.05 {
                        placed.width = want;
                        w.insert(e, placed.clone());
                    }
                }
            }
            // A site's full stack (name, level, bar, time) shows only while it
            // is selected; otherwise just its bar and time (Clash).
            let tall = if name.starts_with("site-") {
                if d.id == selected { 0.66 } else { 0.34 }
            } else {
                // The name tag: two lines, about a quarter as tall as wide.
                0.27
            };
            // Too near the top HUD: the stack hangs under the footprint's
            // near corner (clear of the painting); with no room there either
            // (the bottom buttons), it sits on the building itself.
            let under = centre + Vec3::new(s / 2.0, 0.0, s / 2.0);
            let below = centre + Vec3::new(0.0, 0.6, 0.0);
            // Over the building; a label that would cover one already placed
            // rises clear of it (two sites side by side), within reason.
            let mut lift = 0.0;
            let (mut at, mut anchor, mut rect) = (below, [0.5, 1.0], [0.0; 4]);
            let mut found = false;
            while lift < 4.0 {
                let above = centre + Vec3::new(0.0, label_height(kind, level) + lift, 0.0);
                let Some((p, wpx)) = px(above, placed.width) else { break };
                let hpx = wpx * tall;
                let flip = p.y - hpx < hud_band(view, p.x);
                // As high over the building as the HUD allows (its top just
                // under the band), so it covers the painting's roof at most,
                // never its middle.
                let squeeze = || -> Option<Vec3> {
                    let (c, _) = px(centre, placed.width)?;
                    let per = (c.y - p.y) / label_height(kind, level).max(0.1);
                    let h = (c.y - (hud_band(view, p.x) + 2.0 + hpx)) / per.max(1e-3);
                    Some(centre + Vec3::Y * h.max(0.6))
                };
                // Pressed that high it barely dips onto the painting (its
                // last line over the roof's tip): it stays over the building.
                let barely = flip && hud_band(view, p.x) + 2.0 + hpx - p.y < 0.3 * hpx;
                let hang = flip && !barely && px(under, placed.width).is_some_and(|(u, _)| u.y + hpx < view.y - BOTTOM_BAND);
                (at, anchor) = if hang {
                    (under - Vec3::Y * lift, [0.5, 1.0])
                } else if flip {
                    (squeeze().unwrap_or(below) + Vec3::Y * lift, [0.5, 0.0])
                } else {
                    (above, [0.5, 0.0])
                };
                let Some((q, _)) = px(at, placed.width) else { break };
                rect = if hang {
                    [q.x - wpx / 2.0, q.y, q.x + wpx / 2.0, q.y + hpx]
                } else {
                    [q.x - wpx / 2.0, q.y - hpx, q.x + wpx / 2.0, q.y]
                };
                found = true;
                if flip || !labels.iter().any(|l| overlaps(*l, rect)) {
                    break;
                }
                lift += 0.6;
            }
            if !found {
                continue;
            }
            // V-09: a label near a side of the screen slides along (its point stays
            // on the building) so it stays clear of the side buttons' columns.
            {
                let k = if view.x >= 1100.0 && view.y >= 700.0 { 1.55 } else { 1.0 };
                let (lo, hi) = (SIDE_BAND * k, view.x - SIDE_BAND * k);
                let wpx = (rect[2] - rect[0]).max(1.0);
                let cx = rect[0] + wpx * anchor[0];
                let ax = if rect[0] < lo {
                    ((cx - lo) / wpx).clamp(0.0, 1.0)
                } else if rect[2] > hi {
                    (1.0 - (hi - cx) / wpx).clamp(0.0, 1.0)
                } else {
                    anchor[0]
                };
                if (ax - anchor[0]).abs() > 1e-4 {
                    anchor[0] = ax;
                    rect[0] = cx - ax * wpx;
                    rect[2] = rect[0] + wpx;
                }
            }
            // V-06: a site timer with no clear spot left (a crowded village, or
            // one pressed under the HUD) hides rather than draw over another;
            // the selected building's always shows.
            let site = name.starts_with("site-");
            let pad = 3.0;
            let padded = [rect[0] - pad, rect[1] - pad, rect[2] + pad, rect[3] + pad];
            // Wave 4: nor in a HUD lane, nor over a full Mint's or Farm's bubble
            // (selected > ready to collect > timers).
            let hide = site
                && d.id != selected
                && (labels.iter().any(|l| overlaps(*l, padded)) || in_zone(rect) || bubbles.iter().any(|(_, b)| overlaps(*b, padded)));
            if site {
                sites.push((d.id, rect, !hide));
                if w.get::<Visible>(e).map_or(hide, |v| v.0 == hide) {
                    w.insert(e, Visible(!hide));
                }
            }
            if hide {
                continue;
            }
            labels.push(rect);
            if w.get::<Transform>(e).is_some_and(|t| t.position.distance(at) > 1e-3) {
                if let Some(mut t) = w.get_mut::<Transform>(e) {
                    t.position = at;
                }
            }
            if placed.anchor != anchor {
                if let Some(mut pl) = w.get_mut::<Placed>(e) {
                    pl.anchor = anchor;
                }
            }
        }
    }
    w.resource_mut::<SiteLabels>().0 = sites;
    // Wave 4: bubbles, then the sleeping masons' Zs, each hidden in a HUD lane
    // or over anything already shown (labels, then each other).
    for (e, r) in bubbles.into_iter().chain(zs) {
        let hide = in_zone(r) || labels.iter().any(|l| overlaps(*l, r));
        if !hide {
            labels.push(r);
        }
        if w.get::<Visible>(e).map_or(true, |v| v.0 == hide) {
            w.insert(e, Visible(!hide));
        }
    }
    // The ✓/✗ pair: above the ghost (placing) or the moved building.
    let (placing, moving) = {
        let ui = w.resource::<Ui>();
        (Kind::from_key(&ui.placing), ui.moving)
    };
    let spot = if let Some(kind) = placing {
        let g = &w.resource::<Shown>().ghost;
        Some(Vec3::new(g.home.x, label_height(kind, 1) * 0.8, g.home.y) + g.shift)
    } else if moving != 0 {
        let kind = w.resource::<Town>().get(moving).map(|b| (b.kind, b.level));
        shown.iter().find(|d| d.id == moving).zip(kind).map(|(d, (k, l))| Vec3::new(d.home.x, label_height(k, l) * 0.8, d.home.y) + d.shift)
    } else {
        None
    };
    // A floating wall row: over the row's middle and above its highest piece
    // on screen, so the ✗/Rotate/✓ bar never hides the row (owner review).
    let row_spot = {
        let row = w.resource::<Ui>().move_row.clone();
        if moving != 0 && row.len() > 1 {
            let pts: Vec<Vec2> = shown
                .iter()
                .filter(|d| row.contains(&d.id))
                .filter_map(|d| {
                    let (k, l) = w.resource::<Town>().get(d.id).map(|b| (b.kind, b.level))?;
                    screen_at(view, Vec3::new(d.home.x, label_height(k, l) * 0.8, d.home.y) + d.shift, &v)
                })
                .collect();
            if pts.is_empty() {
                None
            } else {
                let x = pts.iter().map(|p| p.x).sum::<f32>() / pts.len() as f32;
                let y = pts.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                Some(Vec2::new(x, y))
            }
        } else {
            None
        }
    };
    if let Some(p) = row_spot.or_else(|| spot.and_then(|p| screen_at(view, p, &v))) {
        let mut ui = w.resource_mut::<Ui>();
        ui.place_x = p.x.clamp(0.0, view.x) as u32;
        ui.place_y = p.y.clamp(0.0, view.y) as u32;
    }
    w.resource_mut::<Shown>().buildings = shown;
}

/// The tour's defence (C1): the village's own finished Ballista turns to the
/// thief it aims at, as a raid's does (`fight::add_turret`), registered once
/// against its battle target. The model stays where the defence left it.
fn defence_turret(w: &mut World, shown: &[Drawn]) {
    let (index, at) = {
        let f = w.resource::<fight::Fight>();
        let Some(b) = f.battle.as_ref() else { return };
        let Some(i) = b.targets.iter().position(|t| t.kind == Kind::Cannon) else { return };
        if f.turrets.iter().any(|t| t.index == i as u32) {
            return;
        }
        (i as u32, (b.targets[i].x, b.targets[i].z))
    };
    let id = w.resource::<Town>().buildings.iter().find(|b| b.kind == Kind::Cannon && b.level > 0 && (b.x, b.z) == at).map(|b| b.id);
    // Parts: 0 the yard, 1 the platform, 2 the crossbow (`BALLISTA_TOP`).
    let Some(model) = id.and_then(|id| shown.iter().find(|d| d.id == id)).and_then(|d| d.parts.get(BALLISTA_TOP).copied()) else { return };
    let (cx, cz) = centre(at.0, at.1, Kind::Cannon.size());
    let pivot = Vec3::new(cx, 0.012, cz);
    fight::add_turret(w, index, pivot, BALLISTA_AIM, BALLISTA_AIM, vec![(model, Vec3::ZERO, Quat::IDENTITY)], 0.95, 1.3);
}

/// How high a building's roof is (its model's or painting's top), for the collect bubble.
fn roof(kind: Kind, level: u8) -> f32 {
    if let Some(top) = paint::top(kind, level) {
        return top;
    }
    match kind {
        Kind::GoldMine => 1.15,
        Kind::ElixirCollector => 0.8,
        _ => label_height(kind, level) - 0.8,
    }
}

/// How high above the ground a building's floating label sits: just over a
/// painting's top, or over the model's.
fn label_height(kind: Kind, level: u8) -> f32 {
    if let Some(top) = paint::top(kind, level) {
        return top + 0.3;
    }
    match kind {
        Kind::TownHall => 3.4,
        Kind::BuilderHut => 1.9,
        Kind::ArcherTower => 3.4,
        Kind::ArmyCamp => 1.4,
        Kind::Wall | Kind::Bomb | Kind::SpringTrap => 1.3,
        Kind::GiantBomb => 1.6,
        Kind::Mortar => 3.2,
        Kind::Lab | Kind::AirDefense => 3.4,
        Kind::MageTower => 4.3,
        Kind::Chapel => 4.2,
        Kind::Roost => 3.9,
        _ => 2.6,
    }
}

/// One tick of settling `from` toward `to` (about a fifth of a second to land).
fn ease(from: f32, to: f32) -> f32 {
    let d = to - from;
    if d.abs() < 0.01 { to } else { from + d * 0.4 }
}

/// Shifts a drawn building's parts so they sit `want` from where they were spawned.
fn shift_to(w: &mut World, d: &mut Drawn, want: Vec3) {
    let by = want - d.shift;
    if by == Vec3::ZERO {
        return;
    }
    for &e in &d.parts {
        if let Some(mut t) = w.get_mut::<Transform>(e) {
            t.position += by;
        }
    }
    d.shift = want;
}

/// Redraws what changed and publishes the HUD when it changed.
/// Each painted building whose stand-in has drawn names its painting now
/// (`Shown::swaps`).
fn swap_cards(w: &mut World) {
    let tick = w.tick();
    let swaps = std::mem::take(&mut w.resource_mut::<Shown>().swaps);
    let mut left = Vec::new();
    for (e, card, due) in swaps {
        if !w.contains(e) {
            continue;
        }
        if tick >= due {
            w.insert(e, Mesh::asset(card));
        } else {
            left.push((e, card, due));
        }
    }
    w.resource_mut::<Shown>().swaps = left;
}

/// Takes a redrawn building's card entity (its painting, or its stand-in
/// still waiting to swap) out of its parts, to keep (`adopt_card`).
fn take_card(w: &World, parts: &mut Vec<Entity>) -> Option<Entity> {
    let swaps = &w.resource::<Shown>().swaps;
    let i = parts.iter().position(|&e| {
        let shown = w.get::<Visible>(e).map_or(true, |v| v.0);
        let painted = w.get::<Mesh>(e).is_some_and(|m| matches!(&*m, Mesh::Asset(n) if paint::by_name(n).is_some()));
        shown && (painted || swaps.iter().any(|s| s.0 == e))
    })?;
    Some(parts.remove(i))
}

/// The redrawn building keeps `card`, its old card entity, in place of the
/// new one just spawned: it names the new painting at once, and the renderer
/// draws its old look until that can draw (an upgrade's next level, or a
/// selection redraw: no stand-in flash). With no new card, it goes.
fn adopt_card(w: &mut World, parts: &mut [Entity], card: Entity) {
    let found = {
        let swaps = &w.resource::<Shown>().swaps;
        parts.iter().enumerate().find_map(|(i, &e)| swaps.iter().find(|s| s.0 == e).map(|s| (i, e, s.1.clone())))
    };
    let Some((i, fresh, name)) = found else {
        w.despawn(card);
        return;
    };
    let at = w.get::<Transform>(fresh).map(|t| (*t).clone());
    w.resource_mut::<Shown>().swaps.retain(|s| s.0 != fresh && s.0 != card);
    w.despawn(fresh);
    if let Some(at) = at {
        w.insert(card, at);
    }
    w.insert(card, Mesh::asset(name));
    parts[i] = card;
}

fn draw(w: &mut World) {
    let now = now_ms(w);
    swap_cards(w);
    let (selected, placing, gx, gz) = {
        let ui = w.resource::<Ui>();
        (ui.selected, ui.placing.clone(), ui.ghost_x, ui.ghost_z)
    };
    let (moving, mx, mz, turn) = {
        let ui = w.resource::<Ui>();
        (ui.moving, ui.move_x, ui.move_z, ui.move_turn)
    };
    let move_row = w.resource::<Ui>().move_row.clone();
    // Edit mode (BASE-EDIT-PLAN.md): the village is drawn as planned (what
    // is in storage isn't drawn), with the plan's own selection.
    let editing = edit::plan(w);
    let selected = editing.as_ref().map_or(selected, |p| p.selected);
    let editing = editing.is_some();
    let village = edit::drawn_buildings(w);
    let move_reason = if moving == 0 {
        String::new()
    } else if move_row.is_empty() {
        w.resource::<Town>().can_move(moving, mx, mz).err().unwrap_or_default()
    } else {
        w.resource::<Town>().can_move_row_turned(&move_row, moving, mx, mz, turn).err().unwrap_or_default()
    };
    // What floats: the moved building, or every wall of a lifted row, with
    // each one's offset from the one it hangs from (turned by Rotate).
    let lifted: Vec<(u32, i32, i32)> = {
        let town = w.resource::<Town>();
        if moving == 0 {
            Vec::new()
        } else if move_row.is_empty() {
            vec![(moving, 0, 0)]
        } else {
            town.row_offsets(&move_row, moving, turn).unwrap_or_default()
        }
    };
    let is_lifted = |id: u32| lifted.iter().any(|l| l.0 == id);
    let (carried, lift_at, lift_tile, lift_fits) = {
        let l = w.resource::<Lift>();
        (if l.pointer.is_some() && l.lifted { Some(l.id) } else { None }, l.at, l.tile, l.fits)
    };
    // Visibility is saved state: write it only when placing or carrying starts or stops.
    let lines = !placing.is_empty() || carried.is_some() || moving != 0 || editing;
    if w.resource::<Shown>().grid_lines != lines {
        w.resource_mut::<Shown>().grid_lines = lines;
        *w.require_mut::<Visible>("grid") = Visible(lines);
    }
    // Buildings: the village's, or during a raid the camp's (ids from 1000;
    // a destroyed one is rubble, and each sits on its red no-drop border).
    // The tour's defence (C1) is the village itself: its own buildings stay
    // drawn the whole time (never swapped for the battle's copies and back,
    // which flashed their stand-ins), and its Ballista turns as a turret.
    let defending = tut::defending(w);
    let raid: Option<Vec<(Kind, u8, i32, i32, bool)>> = w
        .resource::<fight::Fight>()
        .battle
        .as_ref()
        .filter(|_| !defending)
        .map(|b| b.targets.iter().map(|t| (t.kind, t.level, t.x, t.z, t.alive())).collect());
    let idle = idle_lodges(w);
    // Where the walls stand (a raid's standing ones; the village's, less the
    // one being moved), so each piece joins its neighbours.
    let wall_tiles: Vec<(i32, i32)> = match &raid {
        Some(targets) => targets.iter().filter(|t| t.0 == Kind::Wall && t.4).map(|t| (t.2, t.3)).collect(),
        None => village.iter().filter(|b| b.kind == Kind::Wall && !is_lifted(b.id) && carried != Some(b.id)).map(|b| (b.x, b.z)).collect(),
    };
    let row = w.resource::<Ui>().row.clone();
    let wanted: Vec<(u32, String, Kind, i32, i32, u8, bool, bool)> = match &raid {
        Some(targets) => targets
            .iter()
            .enumerate()
            .map(|(i, &(kind, level, x, z, alive))| {
                let j = if kind == Kind::Wall && alive { joins(&wall_tiles, x, z) } else { 0 };
                (1000 + i as u32, format!("raid{kind:?}{level}{x},{z}{alive}{j}"), kind, x, z, level, false, alive)
            })
            .collect(),
        None => village
            .iter()
            .map(|b| {
                let z = idle.contains(&b.id) && !editing;
                let ready = !editing
                    && b
                    .kind
                    .production(b.level)
                    .is_some_and(|(_, _, holds)| ready_to_collect(u64::from(b.waiting_in(now, w.resource::<Town>().power())), holds));
                let mark = if is_lifted(b.id) { 2 } else if row.contains(&b.id) { 3 } else { u8::from(b.id == selected) };
                let j = if b.kind == Kind::Wall && !is_lifted(b.id) && carried != Some(b.id) { joins(&wall_tiles, b.x, b.z) } else { 0 };
                // A sprung trap draws differently (`ready` carries "sprung" for traps).
                let ready = ready || (b.kind.is_trap() && w.resource::<Town>().sprung.contains(&b.id));
                let sig = format!("{:?}{}{}{}{}{}{}", b.kind, b.level, b.busy(), ready, mark, z, j);
                (b.id, sig, b.kind, b.x, b.z, b.level, b.busy(), ready)
            })
            .collect(),
    };
    let mut shown = std::mem::take(&mut w.resource_mut::<Shown>().buildings);
    // Where each redrawn building was on screen, so its new parts start there.
    let mut was: Vec<(u32, Vec3)> = Vec::new();
    // A redrawn painted building keeps its card entity (`adopt_card`), so it
    // goes on drawing what it drew until its new look can draw.
    let mut spare: Vec<(u32, Entity)> = Vec::new();
    shown.retain_mut(|d| {
        let keep = wanted.iter().any(|(id, sig, ..)| *id == d.id && *sig == d.sig);
        if !keep {
            was.push((d.id, Vec3::new(d.home.x, 0.0, d.home.y) + d.shift));
            if let Some(card) = take_card(w, &mut d.parts) {
                spare.push((d.id, card));
            }
            for &e in &d.parts {
                w.despawn(e);
            }
        }
        keep
    });
    for (id, sig, kind, x, z, level, busy, ready) in wanted {
        if shown.iter().any(|d| d.id == id) {
            continue;
        }
        let mut parts = if id >= 1000 {
            // A camp building: `ready` carries whether it still stands.
            let (cx, cz) = centre(x, z, kind.size());
            let s = kind.size() as f32;
            let parts = if kind.is_trap() {
                // Hidden from the attacker until it fires; then what is left.
                if ready { Vec::new() } else { spawn_trap(w, kind, cx, cz, false, false) }
            } else if ready && kind == Kind::Wall {
                spawn_wall(w, x, z, joins(&wall_tiles, x, z))
            } else if ready && kind == Kind::Cannon {
                // The Ballista's crossbow turns to its target; its platform stays put.
                let parts = spawn_building(w, kind, x, z, level, false, false, None, true);
                if let Some(&model) = parts.get(BALLISTA_TOP) {
                    let pivot = Vec3::new(cx, 0.012, cz);
                    fight::add_turret(w, id - 1000, pivot, BALLISTA_AIM, BALLISTA_AIM, vec![(model, Vec3::ZERO, Quat::IDENTITY)], 0.95, 1.3);
                }
                parts
            } else if ready && kind == Kind::ArcherTower {
                // The Watchtower's archer turns to its target.
                let mut parts = spawn_building(w, kind, x, z, level, false, false, None, true);
                for e in parts.split_off(parts.len().saturating_sub(4)) {
                    w.despawn(e);
                }
                let deck = tower_deck(level);
                let bow = archer(w, cx, cz, ARCHER_REST, deck);
                parts.extend(bow.iter().map(|p| p.0));
                fight::add_turret(w, id - 1000, Vec3::new(cx, deck, cz), 0.0, ARCHER_REST, bow, 0.25, 0.42);
                parts
            } else if ready && kind == Kind::AirDefense {
                // The Skyguard's crossbow turns to the flyer it aims at.
                let mut parts = spawn_building(w, kind, x, z, level, false, false, None, true);
                for e in parts.split_off(parts.len().saturating_sub(SKYGUARD_BOW_PARTS)) {
                    w.despawn(e);
                }
                let bow = skyguard_bow(w, cx, cz, level, SKYGUARD_REST);
                parts.extend(bow.iter().map(|p| p.0));
                let pivot = Vec3::new(cx, SKYGUARD_DECK + skyguard_rise(level), cz);
                fight::add_turret(w, id - 1000, pivot, 0.0, SKYGUARD_REST, bow, 0.9, 0.9);
                parts
            } else if ready {
                spawn_building(w, kind, x, z, level, false, false, None, true)
            } else if kind == Kind::Wall {
                vec![w.spawn((
                    Transform::at(cx, 0.06, cz),
                    Mesh::cuboid(Vec3::new(0.6, 0.12, 0.6)),
                    Material::hex("#a89b86"),
                ))]
            } else {
                spawn_rubble(w, cx, cz, s, x, z)
            };
            // The red no-drop border is one merged mask (`draw_mask`), not a
            // square per building: overlapping squares z-fought and stacked.
            parts
        } else if kind == Kind::Wall {
            let j = if is_lifted(id) { 0 } else { joins(&wall_tiles, x, z) };
            spawn_wall(w, x, z, j)
        } else if kind.is_trap() {
            // `ready` carries "sprung" for a village trap.
            let (cx, cz) = centre(x, z, kind.size());
            spawn_trap(w, kind, cx, cz, !ready, busy)
        } else {
            spawn_building(w, kind, x, z, level, busy, ready, None, false)
        };
        if let Some(i) = spare.iter().position(|s| s.0 == id) {
            let (_, card) = spare.swap_remove(i);
            adopt_card(w, &mut parts, card);
        }
        if (id == selected || row.contains(&id)) && !is_lifted(id) {
            // Selected: a soft light footprint under it (under a painting's
            // pad, a little wider, so its rim glows round the pad).
            let (cx, cz) = centre(x, z, kind.size());
            let painted = paint::card(kind, level).is_some();
            if kind == Kind::Wall {
                // V-15: a wall is thin, so a pale pad hid under it: a selected wall
                // (or the row picked with Select row) sits on a bright gold square
                // a little wider than its tile, which joins along the row.
                parts.push(w.spawn((Transform::at(cx, 0.04, cz), Mesh::plane(1.3, 1.3), Material::hex("#ffd34d").emissive(0.95, 0.72, 0.12))));
            } else {
                let s = kind.size() as f32 + if painted { 0.3 } else { 0.0 };
                parts.push(w.spawn((
                    Transform::at(cx, if painted { 0.01 } else { 0.03 }, cz),
                    Mesh::plane(s, s),
                    Material::hex("#f5fff5").emissive(0.35, 0.4, 0.35),
                )));
            }
        }
        if id < 1000 {
            // Floating labels (Contract children placed over it, step 5.3): a
            // building site's name, level and timer; the selected one's name
            // and level; a "Z" over a sleeping mason's home.
            let (cx, cz) = centre(x, z, kind.size());
            let up = label_height(kind, level);
            if busy {
                parts.push(w.spawn((Transform::at(cx, up, cz), Placed::child(format!("site-{id}")).width(SITE_WIDTH))));
            } else if id == selected && id != moving && !editing {
                parts.push(w.spawn((Transform::at(cx, up, cz), Placed::child("sel-tag").width(7.0))));
            }
            // A producer with plenty to collect: a coin or grain bubble just
            // over its roof (Clash), not while its name tag shows.
            if ready && !busy && id != selected && kind.production(level.max(1)).is_some() {
                parts.push(w.spawn((Transform::at(cx, roof(kind, level) + 0.12, cz), Placed::child(format!("bubble-{id}")).width(1.5))));
            }
            if !busy && id != selected && idle.contains(&id) && !editing {
                parts.push(w.spawn((Transform::at(cx + 0.6, up - 0.4, cz - 0.6), Placed::child(format!("z-{id}")).width(1.6))));
            }
        }
        if id == moving {
            // Being moved: it floats with an arrow out of each side (the
            // green or red footprint on the ground is the pad below).
            let (cx, cz) = centre(x, z, kind.size());
            let s = kind.size() as f32;
            for dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                let at = Vec3::new(cx, 0.2, cz) + dir * (s / 2.0 + 0.45);
                let mut t = Transform::at(at.x, at.y, at.z);
                t.rotation = Quat::from_rotation_arc(Vec3::Y, dir);
                parts.push(w.spawn((t, Mesh::cone(0.3, 0.5), Material::hex("#f5fff5").emissive(0.5, 0.7, 0.5))));
            }
        }
        let (hx, hz) = centre(x, z, kind.size());
        let mut d = Drawn { id, sig, parts, home: Vec2::new(hx, hz), shift: Vec3::ZERO };
        if let Some(&(_, at)) = was.iter().find(|(i, _)| *i == id) {
            shift_to(w, &mut d, at - Vec3::new(hx, 0.0, hz));
        }
        shown.push(d);
    }
    for (_, e) in spare {
        w.despawn(e);
    }
    // Each building slides to where it belongs: under the pointer while
    // carried (the renderer interpolates between ticks, so it glides), and
    // eases onto its tile after a drop or a refused one.
    if raid.is_none() {
        let half = GRID as f32 / 2.0;
        for d in shown.iter_mut() {
            let Some((kind, bx, bz)) = village.iter().find(|b| b.id == d.id).map(|b| (b.kind, b.x, b.z)) else { continue };
            let s = kind.size() as f32;
            let home = Vec3::new(d.home.x, 0.0, d.home.y);
            // A lifted row's wall keeps its place beside the one carried.
            let off = lifted.iter().find(|l| l.0 == d.id).map(|l| (l.1, l.2));
            let want = if let (Some((ox, oz)), true) = (off, carried.is_some() && carried == Some(moving)) {
                let lift = if lift_fits { CARRY_LIFT } else { BLOCKED_LIFT };
                let to = Vec3::new(lift_at.x + ox as f32 + s / 2.0 - half, 0.0, lift_at.y + oz as f32 + s / 2.0 - half) - home;
                Vec3::new(to.x, ease(d.shift.y, lift), to.z)
            } else if carried == Some(d.id) {
                let lift = if lift_fits { CARRY_LIFT } else { BLOCKED_LIFT };
                let to = Vec3::new(lift_at.x + s / 2.0 - half, 0.0, lift_at.y + s / 2.0 - half) - home;
                Vec3::new(to.x, ease(d.shift.y, lift), to.z)
            } else if let Some((ox, oz)) = off {
                // Let go, or never dragged: it floats over its pending tile.
                let lift = if move_reason.is_empty() { CARRY_LIFT } else { BLOCKED_LIFT };
                let (cx, cz) = centre(mx + ox, mz + oz, kind.size());
                let to = Vec3::new(cx, 0.0, cz) - home;
                Vec3::new(ease(d.shift.x, to.x), ease(d.shift.y, lift), ease(d.shift.z, to.z))
            } else {
                let (cx, cz) = centre(bx, bz, kind.size());
                let to = Vec3::new(cx, 0.0, cz) - home;
                Vec3::new(ease(d.shift.x, to.x), ease(d.shift.y, 0.0), ease(d.shift.z, to.z))
            };
            shift_to(w, d, want);
        }
    }
    // Placing or moving (owner 2026-12-03 #10): every other building is
    // drawn see-through (`Game::present` applies it).
    let fade = raid.is_none() && (!placing.is_empty() || moving != 0);
    let faded: Vec<u32> = if fade { shown.iter().map(|d| d.id).filter(|&id| !is_lifted(id)).collect() } else { Vec::new() };
    w.resource_mut::<Shown>().faded = faded;
    if defending {
        defence_turret(w, &shown);
    }
    w.resource_mut::<Shown>().buildings = shown;
    draw_mask(w, now);

    // The ghost of what's being placed: green where it fits, red (floating
    // above what's in the way) where it doesn't. Redrawn only when that
    // changes; otherwise it slides like a carried building.
    let ghost_reason = match Kind::from_key(&placing) {
        Some(kind) => w.resource::<Town>().can_place(kind, gx, gz).err().unwrap_or_default(),
        None => String::new(),
    };
    let fits = ghost_reason.is_empty();
    // ✓ is greyed with the reason while the ghost or the moved building is red.
    let place_reason = if moving != 0 { move_reason.clone() } else { ghost_reason };
    let ghost_sig = format!("{placing}{fits}");
    let mut ghost = std::mem::take(&mut w.resource_mut::<Shown>().ghost);
    if w.resource::<Shown>().ghost_sig != ghost_sig {
        let at = Vec3::new(ghost.home.x, 0.0, ghost.home.y) + ghost.shift;
        let had = !ghost.parts.is_empty();
        // Only the same kind's ghost (gone green or red) keeps its card.
        let same = {
            let old = &w.resource::<Shown>().ghost_sig;
            !placing.is_empty() && (old == &format!("{placing}true") || old == &format!("{placing}false"))
        };
        let mut spare = if same { take_card(w, &mut ghost.parts) } else { None };
        for e in std::mem::take(&mut ghost.parts) {
            w.despawn(e);
        }
        ghost = Drawn::default();
        if let Some(kind) = Kind::from_key(&placing) {
            let (hx, hz) = centre(gx, gz, kind.size());
            ghost.parts = if kind == Kind::Wall {
                spawn_wall(w, gx, gz, 0)
            } else {
                spawn_building(w, kind, gx, gz, 1, false, false, Some(fits), false)
            };
            if let Some(card) = spare.take() {
                adopt_card(w, &mut ghost.parts, card);
            }
            // A defence shows how far it reaches while it is placed (the
            // Trebuchet also where it is blind), a trap where it fires.
            let rings = match (battle::defense(kind, 1), battle::trap(kind, 1)) {
                (Some((range, ..)), _) => vec![range, battle::reach(kind).0],
                (None, Some((trigger, ..))) => vec![trigger],
                _ => Vec::new(),
            };
            for r in rings.into_iter().filter(|&r| r > 0) {
                let r = r as f32 / 1000.0;
                ghost.parts.push(w.spawn((
                    Transform::at(hx, 0.05, hz),
                    Mesh::ring(r - 0.08, r),
                    Material::hex("#ffffff").emissive(0.8, 0.8, 0.8),
                )));
            }
            ghost.home = Vec2::new(hx, hz);
            if had {
                shift_to(w, &mut ghost, at - Vec3::new(hx, 0.0, hz));
            }
        }
        if let Some(e) = spare {
            w.despawn(e);
        }
        w.resource_mut::<Shown>().ghost_sig = ghost_sig;
    }
    if let Some(kind) = Kind::from_key(&placing) {
        let home = Vec3::new(ghost.home.x, 0.0, ghost.home.y);
        let s = kind.size() as f32;
        let half = GRID as f32 / 2.0;
        // A new building waits lifted, like one being moved, until ✓.
        let lift = if fits { CARRY_LIFT } else { BLOCKED_LIFT };
        let want = if carried == Some(0) {
            let to = Vec3::new(lift_at.x + s / 2.0 - half, 0.0, lift_at.y + s / 2.0 - half) - home;
            Vec3::new(to.x, ease(ghost.shift.y, lift.max(CARRY_LIFT)), to.z)
        } else {
            let (cx, cz) = centre(gx, gz, kind.size());
            let to = Vec3::new(cx, 0.0, cz) - home;
            Vec3::new(ease(ghost.shift.x, to.x), ease(ghost.shift.y, lift), ease(ghost.shift.z, to.z))
        };
        shift_to(w, &mut ghost, want);
    }
    w.resource_mut::<Shown>().ghost = ghost;

    // The footprint on the tile it would land on: under the ghost, or under
    // a carried building. Green fits, red doesn't.
    // A lifted row has one per wall, each green or red on its own.
    let pads: Vec<(Kind, (i32, i32), bool)> = match (Kind::from_key(&placing), carried) {
        (Some(kind), _) => vec![(kind, (gx, gz), fits)],
        (None, _) if moving != 0 && lifted.len() > 1 => {
            let (ax, az) = if carried == Some(moving) { lift_tile } else { (mx, mz) };
            let town = w.resource::<Town>();
            lifted
                .iter()
                .filter_map(|&(id, ox, oz)| {
                    let kind = town.get(id)?.kind;
                    let (x, z) = (ax + ox, az + oz);
                    Some((kind, (x, z), town.fits_skipping(kind, x, z, &move_row).is_ok()))
                })
                .collect()
        }
        (None, _) if moving != 0 && carried != Some(moving) => {
            w.resource::<Town>().get(moving).map(|b| (b.kind, (mx, mz), move_reason.is_empty())).into_iter().collect()
        }
        (None, Some(id)) => w.resource::<Town>().get(id).map(|b| (b.kind, lift_tile, lift_fits)).into_iter().collect(),
        (None, None) => Vec::new(),
    };
    // Ends "true"/"false": whether all of it fits.
    let mut pad_sig: String = pads.iter().map(|(k, (x, z), f)| format!("{x},{z}:{}{f};", k.size())).collect();
    if !pads.is_empty() {
        pad_sig += &pads.iter().all(|p| p.2).to_string();
    }
    // A red one rises to just under the floating building, so what is in
    // the way can't hide it.
    let pad_at = |k: Kind, (x, z): (i32, i32), fits: bool| {
        let (cx, cz) = centre(x, z, k.size());
        Vec3::new(cx, if fits { 0.04 } else { BLOCKED_LIFT - 0.05 }, cz)
    };
    if w.resource::<Shown>().pad_sig != pad_sig {
        let old = std::mem::take(&mut w.resource_mut::<Shown>().pad);
        for e in old {
            w.despawn(e);
        }
        let parts: Vec<_> = pads
            .iter()
            .map(|&(kind, tile, fits)| {
                let at = pad_at(kind, tile, fits);
                let s = kind.size() as f32;
                w.spawn((
                    Transform::at(at.x, at.y, at.z),
                    Mesh::plane(s, s),
                    if fits {
                        Material::hex("#7ee787").emissive(0.2, 0.6, 0.2)
                    } else {
                        Material::hex("#ff6b6b").emissive(0.8, 0.15, 0.15)
                    },
                ))
            })
            .collect();
        let mut sh = w.resource_mut::<Shown>();
        sh.pad = parts;
        sh.pad_sig = pad_sig;
        sh.pad_at = pads.first().map(|&(k, t, f)| pad_at(k, t, f)).unwrap_or_default();
    }

    if raid.is_none() {
        place_labels(w);
    }
    draw_masons(w, now, raid.is_some() || editing);
    draw_home_hero(w, now, raid.is_some() || editing);
    tut::draw_taunt(w);
    fight::draw_units(w);
    let facing = w.require::<Transform>("camera").rotation;
    fight::draw_fx(w, facing);
    animation::step(w);

    // A window the page opened for one building (upgrade confirm, Finish
    // now?, Info, masons busy) closes when the selection changes, a raid
    // starts, or the selected building's timer ends.
    // The tour's defence (C1) is no raid here: no cloud wipe, star pop or closing windows.
    let raiding = fight::active(w) && !tut::defending(w);
    let sel = w.resource::<Ui>().selected;
    let sel_busy = w.resource::<Town>().get(sel).is_some_and(|b| b.busy());
    let close = {
        let ui = w.resource::<Ui>();
        sel != ui.last_sel || (raiding && !ui.was_raiding) || (ui.last_sel_busy && !sel_busy)
    };
    if close {
        w.emit("close windows".to_string());
        let mut ui = w.resource_mut::<Ui>();
        if ui.get_for == "upgrade" || ui.get_for == "row" {
            ui.get_for.clear();
        }
    }
    {
        let mut ui = w.resource_mut::<Ui>();
        ui.last_sel = sel;
        ui.last_sel_busy = sel_busy;
    }
    // A star won in the raid pops with its word (quick-fix G).
    let stars = w.resource::<fight::Fight>().battle.as_ref().map_or(0, |b| b.stars());
    if raiding && stars > w.resource::<Ui>().stars_seen {
        let mut ui = w.resource_mut::<Ui>();
        ui.stars_seen = stars;
        ui.star_seq += 1;
        ui.star_from = now;
        ui.star_word = match stars {
            1 => "Good!",
            2 => "Great!",
            _ => "Excellent!",
        }
        .into();
    }
    // Going into a raid or coming home: the cloud wipe starts.
    if raiding != w.resource::<Ui>().was_raiding {
        let mut ui = w.resource_mut::<Ui>();
        ui.was_raiding = raiding;
        ui.wipe_from = now.max(1);
    }
    // The HUD.
    let hud = hud(w, now, place_reason);
    if w.resource::<Shown>().hud != hud {
        w.publish_record(&hud);
        w.resource_mut::<Shown>().hud = hud;
    }
}

/// The collect bubble shows once a producer is 2% full (Clash-like: early,
/// so collecting is a frequent small win; was 10%).
pub fn ready_to_collect(waiting: u64, holds: u64) -> bool {
    waiting > 0 && waiting * 50 >= holds
}

/// "Train last army" (quick-fix I): the troops to queue so the army is back
/// to `last` (the one taken into the last raid), in `TROOPS` order, as many
/// as fit the Muster Ground and the Barracks can train.
pub fn last_army_plan(town: &Town, last: &[u32]) -> Vec<Troop> {
    let mut plan = Vec::new();
    let mut room = town.housing_cap().saturating_sub(town.housing_used());
    for t in TROOPS {
        let have = town.trained(t) + town.queue.iter().filter(|&&q| q == t).count() as u32;
        let want = last.get(t.index()).copied().unwrap_or(0);
        if want <= have || town.barracks_level() < t.barracks_level() {
            continue;
        }
        for _ in have..want {
            if t.housing() > room {
                break;
            }
            room -= t.housing();
            plan.push(t);
        }
    }
    plan
}

fn res_name(r: Res) -> String {
    match r {
        Res::Gold => "gold".into(),
        Res::Elixir => "elixir".into(),
        Res::Gems => "crowns".into(),
    }
}

/// The HUD as the player sees it now.
pub fn hud(w: &World, now: u64, place_reason: String) -> Hud {
    let eh = edit::hud(w);
    let fh = friends::hud(w);
    // Edit mode moves pieces around: no collect bubbles or sleeping Zs over them.
    let editing_now = eh.editing;
    let town = w.resource::<Town>();
    let today = economy::review_day(wall_ms(w), w.resource::<Tz>().0);
    let anki = w.resource::<cloud::Cloud>().anki.clone();
    let ui = w.resource::<Ui>();
    let (gold_cap, elixir_cap) = town.caps();
    let th = town.town_hall_level();
    let last_plan = last_army_plan(&town, &ui.last_army);
    let shop = KINDS
        .iter()
        .filter(|k| **k != Kind::TownHall)
        .map(|&k| {
            let (r, cost) = town.price(k);
            let (open, status) = screens::built_status(&town, k);
            ShopRow {
                group: if open { "suggested" } else { "other" }.into(),
                short: screens::short(&town, r, cost),
                pic: screens::pic(k).into(),
                status,
                key: k.key().into(),
                name: k.name().into(),
                cost,
                res: res_name(r),
                secs: k.build_secs(1) as u32,
                owned: town.count(k) as u32,
                max: k.max_count(th) as u32,
                reason: town.can_buy(k).err().unwrap_or_default(),
                time: duration(k.build_secs(1)),
            }
        })
        .collect::<Vec<ShopRow>>();
    let mut ups: Vec<UpRow> = Vec::new();
    for b in town.buildings.iter().filter(|b| b.level > 0 && town.can_upgrade(b.id).is_ok()) {
        if let Some(r) = ups.iter_mut().find(|r| r.key == b.kind.key() && r.level == u32::from(b.level)) {
            r.count += 1;
            continue;
        }
        let (res, cost) = b.kind.cost(b.level + 1);
        let secs = b.kind.build_secs(b.level + 1);
        ups.push(UpRow {
            id: b.id,
            key: b.kind.key().into(),
            name: b.kind.name().into(),
            level: u32::from(b.level),
            count: 1,
            cost,
            res: res_name(res),
            pic: screens::pic(b.kind).into(),
            time: if secs == 0 { "Instant".into() } else { duration(secs) },
        });
    }
    let faded = w.resource::<Shown>().faded.len() as u32;
    let move_rotate = ui.moving != 0 && ui.move_row.len() > 1;
    let sel = town.get(ui.selected);
    let row: Vec<u32> = if ui.row.contains(&ui.selected) { ui.row.clone() } else { Vec::new() };
    let selected = sel
        .map(|b| {
            // Upgrade Row's total (shown even when it can't be paid: over
            // storage, short of gold) and why it can't happen now.
            let row_level = row.first().and_then(|&id| town.get(id)).map_or(0, |w| w.level);
            let (row_res, each) = Kind::Wall.cost(row_level + 1);
            let row_cost = if row.is_empty() || row_level >= Kind::Wall.max_level() { 0 } else { each * row.len() as u32 };
            let row_reason = match town.row_cost(&row) {
                _ if row.is_empty() => String::new(),
                Ok((r, n)) if town.amount(r) < n => "Not enough gold".into(),
                Ok(_) => String::new(),
                Err(why) => why,
            };
            let next = b.level + 1;
            let (ur, uc) = b.kind.cost(next);
            let maxed = b.level >= b.kind.max_level();
            let left = if b.busy() { b.done_at.saturating_sub(now).div_ceil(1000) } else { 0 };
            let upgrade_secs = if maxed { 0 } else { b.kind.build_secs(next) };
            Selected {
                key: b.kind.key().into(),
                pic: screens::pic(b.kind).into(),
                action: screens::action(b.kind).into(),
                short: if maxed { 0 } else { screens::short(&town, ur, uc) },
                can_upgrade: !maxed && !b.busy() && b.level > 0,
                upgrade_rows: if maxed || b.level == 0 { Vec::new() } else { screens::upgrade_rows(b.kind, b.level) },
                unlocks: if maxed || b.level == 0 { Vec::new() } else { screens::unlocks(b.kind, b.level) },
                info_rows: screens::info_rows(b.kind, b.level.max(1)),
                blurb: screens::blurb(b.kind).into(),
                left_time: duration(left),
                upgrade_time: if upgrade_secs == 0 && !maxed && b.kind == Kind::Wall { "Instant".into() } else { duration(upgrade_secs) },
                id: b.id,
                name: b.kind.name().into(),
                level: u32::from(b.level),
                max_level: u32::from(b.kind.max_level()),
                left: left as u32,
                waiting: b.waiting_in(now, town.power()),
                res: b
                    .kind
                    .production(b.level.max(1))
                    .map(|(r, ..)| res_name(r))
                    .unwrap_or_default(),
                upgrade_cost: if maxed { 0 } else { uc },
                upgrade_res: res_name(ur),
                upgrade_secs: upgrade_secs as u32,
                upgrade_reason: town.can_upgrade(b.id).err().unwrap_or_default(),
                skip_gems: town.skip_cost(b.id, now, Pay::Gems).unwrap_or(0),
                skip_knowledge: town.skip_cost(b.id, now, Pay::Knowledge).unwrap_or(0),
                row: row.len() as u32,
                row_cost,
                row_res: res_name(row_res),
                row_short: screens::short(&town, row_res, row_cost),
                row_reason,
                rotate_reason: if row.is_empty() { String::new() } else { town.rotated_row(&row, b.id).err().unwrap_or_default() },
            }
        })
        .unwrap_or_default();
    let pct = |n: u32, cap: u32| if cap == 0 { 0 } else { (u64::from(n) * 100 / u64::from(cap)).min(100) as u32 };
    Hud {
        dev: w.resource::<DevMode>().0,
        gold_pct: pct(town.gold, gold_cap),
        elixir_pct: pct(town.elixir, elixir_cap),
        trophies: town.stars.iter().map(|&s| u32::from(s)).sum(),
        gold: town.gold,
        gold_shown: if ui.shown_set { ui.shown_gold } else { town.gold },
        elixir_shown: if ui.shown_set { ui.shown_elixir } else { town.elixir },
        gold_cap,
        elixir: town.elixir,
        elixir_cap,
        gems: town.gems,
        knowledge: town.knowledge,
        ask: w.resource::<cloud::Cloud>().ask.clone(),
        feedback_waiting: w.resource::<cloud::Cloud>().feedback_waiting() as u32,
        feedback_full: w.resource::<cloud::Cloud>().feedback_full(),
        feedback_note: w.resource::<cloud::Cloud>().feedback_note.clone(),
        feedback_sent: w.resource::<cloud::Cloud>().feedback_sent,
        feedback_queued: w.resource::<cloud::Cloud>().feedback_queued,
        feedback_ok_id: w.resource::<cloud::Cloud>().feedback_ok_id,
        feedback_refused_id: w.resource::<cloud::Cloud>().feedback_refused_id,
        feedback_refused: w.resource::<cloud::Cloud>().feedback_refused.clone(),
        cloud: if ui.load_failed { LOAD_FAILED.into() } else { w.resource::<cloud::Cloud>().status.clone() },
        moved: moved_away(w),
        restore_code: w.resource::<cloud::Cloud>().code.clone(),
        erase_note: w.resource::<cloud::Cloud>().erase_note.clone(),
        streak: town.study.streak_on(today),
        anki_fetched: anki.fetched,
        anki_linked: anki.linked,
        anki_code: w.resource::<cloud::Cloud>().anki_code.clone(),
        anki_counted: format!("counted {} of {} minutes", anki.credited, anki.raw),
        anki_queue: if anki.cleared {
            "✅ Review queue cleared today".into()
        } else if anki.due == 0 {
            "No due cards reported yet today".into()
        } else if anki.remaining == 0 {
            format!("{} due cards reviewed, but the queue couldn't be checked as cleared", anki.due)
        } else {
            format!("{} of {} due cards left", anki.remaining, anki.due)
        },
        anki_gap: anki.gap.clone(),
        anki_error: anki.error.clone(),
        anki_cap: anki.cap,
        anki_cards: anki.cards,
        anki_card_next: card_next(&anki),
        card_chests: heroes::CARD_TIERS
            .iter()
            .enumerate()
            .map(|(i, &cards)| CardChestRow {
                name: heroes::CARD_CHEST_NAMES[i].into(),
                cards,
                lore: heroes::CARD_LORE[i],
                done: anki.card_chests & (1 << i) != 0,
                pro: i >= anki.card_tiers.max(3) as usize,
                tid: format!("card-chest-{i}"),
            })
            .collect(),
        lore: town.lore,
        xp: town.xp.min(u64::from(u32::MAX)) as u32,
        player_level: town.player_level().0,
        level_xp: town.player_level().1 as u32,
        level_need: town.player_level().2 as u32,
        level_pct: (town.player_level().1 * 100 / town.player_level().2.max(1)) as u32,
        // The Heroes screen opens with a Dragon Roost (his home), or for a
        // knight recruited before Roosts whose village had no gap for one.
        heroes_open: heroes::HEROES.iter().any(|h| h.enabled() && th >= h.unlock_keep())
            && (town.count(Kind::Roost) > 0 || town.hero_level(heroes::Hero::DragonKnight) > 0),
        heroes: heroes::HEROES.iter().filter(|h| h.enabled()).map(|&h| hero_row(&town, h)).collect(),
        power_secs: (town.study.power_until.saturating_sub(now) / 1000).min(u64::from(u32::MAX)) as u32,
        builders_free: town.builders_free() as u32,
        builders: town.builders() as u32,
        lodges_all: town.count(Kind::BuilderHut) >= Kind::BuilderHut.max_count(th),
        town_hall: u32::from(th),
        placing: Kind::from_key(&ui.placing).map(|k| k.name().to_string()).unwrap_or_default(),
        // A lifted wall row: "N walls" (Select row, then Move).
        moving: if ui.move_row.len() > 1 && ui.moving != 0 {
            format!("{} walls", ui.move_row.len())
        } else {
            town.get(ui.moving).map(|b| b.kind.name().to_string()).unwrap_or_default()
        },
        place_reason,
        place_x: ui.place_x,
        place_y: ui.place_y,
        shop,
        ups,
        faded,
        move_rotate,
        has_selected: sel.is_some(),
        selected,
        toast: if now < ui.toast_until && !(ui.chest_open && !fight::active(w)) { ui.toast.clone() } else { String::new() },
        has_barracks: town.barracks_level() > 0,
        army: TROOPS
            .iter()
            .map(|&t| TrainRow {
                key: t.key().into(),
                name: t.name().into(),
                cost: town.train_cost(t),
                secs: t.train_secs() as u32,
                housing: t.housing(),
                count: town.trained(t),
                reason: town.can_train(t).err().unwrap_or_default(),
                time: duration(t.train_secs()),
                locked: town.barracks_level() < t.barracks_level(),
                unlock: u32::from(t.barracks_level()),
                level: u32::from(town.troop_level(t)),
                short: screens::short(&town, Res::Elixir, town.train_cost(t)),
                short_gems: screens::short_gems(&town, screens::short(&town, Res::Elixir, town.train_cost(t))),
            })
            .collect(),
        housing_used: town.housing_used(),
        housing_cap: town.housing_cap(),
        queue: town.queue.iter().map(|t| t.name().to_string()).collect(),
        queue_rows: screens::queue_rows(&town, now),
        brew_rows: screens::brew_rows(&town, now),
        training_left: town.training_left(now) as u32,
        training: town.queue.first().map(|t| t.name().to_string()).unwrap_or_default(),
        training_time: duration(town.training_left(now)),
        train_gems: town.train_skip_cost(now).unwrap_or(0),
        train_left: duration(town.queue_left(now)),
        power_time: duration(town.study.power_until.saturating_sub(now) / 1000),
        campaign: battle::CAMPAIGN
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let (gold, grain) = town.loot_left(i);
                CampRow {
                    index: i as u32,
                    name: l.name.into(),
                    stars: u32::from(town.stars.get(i).copied().unwrap_or(0)),
                    defenses: battle::level_defenses(i) as u32,
                    reason: fight::can_attack(w, i).err().unwrap_or_default(),
                    keep: u32::from(l.keep),
                    gold,
                    grain,
                    locked: !town.unlocked(i),
                    next: town.next_level() == i,
                    region: l.region.into(),
                    region_start: i == 0 || battle::CAMPAIGN[i - 1].region != l.region,
                    x: battle::map_x(i),
                    prev_x: battle::map_x(i.saturating_sub(1)),
                    next_x: battle::map_x((i + 1).min(battle::CAMPAIGN.len() - 1)),
                }
            })
            .collect(),
        campaign_stars: town.stars.iter().map(|&s| u32::from(s)).sum(),
        campaign_stars_max: 3 * economy::CAMP_COUNT as u32,
        campaign_next: town.next_level() as u32,
        jobs: screens::jobs(&town, now),
        soonest: screens::jobs(&town, now).into_iter().next().unwrap_or_default(),
        ready: town
            .buildings
            .iter()
            // (V-08: not while that storage is full: Collect all would do nothing.)
            .filter(|b| b.kind.production(b.level).is_some_and(|(r, _, holds)| town.room(r) > 0 && ready_to_collect(u64::from(b.waiting_in(now, town.power())), holds)))
            .count() as u32,
        fly: screens::Fly {
            seq: ui.fly_seq,
            res: ui.fly_res.clone(),
            x: ui.fly_x,
            y: ui.fly_y,
            n: ui.fly_n,
            show: ui.fly_seq > 0 && now < ui.fly_from + 1100,
            go: now >= ui.fly_from + 100,
        },
        // (Not over the selected building: its name tag is there.)
        idle: idle_lodges(w).into_iter().filter(|&id| id != ui.selected && !editing_now).collect(),
        tip_text: w.try_resource::<Tip>().map(|t| t.text.clone()).unwrap_or_default(),
        tip_x: w.try_resource::<Tip>().map_or(0.0, |t| t.x),
        tip_y: w.try_resource::<Tip>().map_or(0.0, |t| t.y),
        flies: if ui.fly_seq > 0 && now < ui.fly_from + 1100 {
            vec![screens::Fly {
                seq: ui.fly_seq,
                res: ui.fly_res.clone(),
                x: ui.fly_x,
                y: ui.fly_y,
                n: ui.fly_n,
                show: true,
                go: now >= ui.fly_from + 100,
            }]
        } else {
            Vec::new()
        },
        gold_per_hour: screens::per_hour(&town).0.min(u64::from(u32::MAX)) as u32,
        elixir_per_hour: screens::per_hour(&town).1.min(u64::from(u32::MAX)) as u32,
        wipe: ui.wipe_from > 0 && now < ui.wipe_from + 900,
        result_gold_shown: ui.result_gold,
        result_elixir_shown: ui.result_elixir,
        result_percent_shown: ui.result_percent,
        sprung: town.sprung.len() as u32,
        hall_level: u32::from(town.hall_level()),
        research: screens::research_rows(&town),
        researching: town.researching_name().unwrap_or_default().to_string(),
        research_level: u32::from(town.researching_level()),
        research_left: town.research_left(now) as u32,
        research_time: duration(town.research_left(now)),
        research_pct: if town.researching() {
            let span = town.research_done.saturating_sub(town.research_start).max(1);
            (now.saturating_sub(town.research_start).min(span) * 100 / span) as u32
        } else {
            0
        },
        research_gems: town.research_skip_cost(now).unwrap_or(0),
        research_refund: town.research_refund(),
        has_chapel: town.count(Kind::Chapel) > 0,
        spells: SPELLS
            .iter()
            .map(|&sp| SpellRow {
                key: sp.key().into(),
                name: sp.name().into(),
                level: u32::from(town.spell_level(sp)),
                cost: sp.cost(town.spell_level(sp)),
                housing: sp.housing(),
                count: town.brewed(sp),
                reason: town.can_brew(sp).err().unwrap_or_default(),
                time: duration(sp.brew_secs()),
                short: screens::short(&town, Res::Elixir, sp.cost(town.spell_level(sp))),
                short_gems: screens::short_gems(&town, screens::short(&town, Res::Elixir, sp.cost(town.spell_level(sp)))),
            })
            .collect(),
        spell_used: town.spell_used(),
        spell_cap: town.spell_cap(),
        spell_queue: town.spell_queue.iter().map(|s| s.name().to_string()).collect(),
        brewing: town.spell_queue.first().map(|s| s.name().to_string()).unwrap_or_default(),
        brewing_time: duration(town.brewing_left(now)),
        brew_gems: town.brew_skip_cost(now).unwrap_or(0),
        brew_left: duration(town.brew_queue_left(now)),
        spells_ready: SPELLS.iter().map(|s| town.brewed(*s) * s.housing()).sum(),
        bubbles: town
            .buildings
            .iter()
            .filter(|b| b.id != ui.selected && !b.busy() && !editing_now)
            .filter_map(|b| {
                let (r, _, holds) = b.kind.production(b.level)?;
                ready_to_collect(u64::from(b.waiting_in(now, town.power())), holds).then(|| Bubble { id: b.id, res: res_name(r) })
            })
            .collect(),
        army_ready: TROOPS.iter().map(|t| town.trained(*t) * t.housing()).sum(),
        army_training: town.queue.len() as u32,
        army_short: town.barracks_level() > 0 && town.housing_used() < town.housing_cap(),
        last_army: !last_plan.is_empty(),
        last_army_cost: last_plan.iter().map(|&t| town.train_cost(t)).sum(),
        last_army_reason: {
            let cost: u32 = last_plan.iter().map(|&t| town.train_cost(t)).sum();
            if !last_plan.is_empty() && town.elixir < cost {
                format!("Need {} more grain", screens::num(u64::from(cost - town.elixir)))
            } else {
                String::new()
            }
        },
        star_seq: ui.star_seq,
        star_word: if ui.star_seq > 0 && now < ui.star_from + 1500 { ui.star_word.clone() } else { String::new() },
        star_go: now >= ui.star_from + 700,
        offer: if ui.get_for.is_empty() {
            screens::Offer::default()
        } else {
            offer_for(&town, ui.selected, &ui.row, &ui.get_for).unwrap_or_default()
        },
        fills: [(Res::Gold, "gold"), (Res::Elixir, "grain")]
            .into_iter()
            .flat_map(|(r, word)| {
                let town = &town;
                [(10, "Fill 10%"), (50, "Fill half"), (100, "Fill storage")].into_iter().map(move |(pct, title)| {
                    let (n, price, reason) = match town.fill_amount(r, pct) {
                        Ok(n) => (n, economy::gems_for_resources(u64::from(n)), String::new()),
                        Err(why) => (0, 0, why),
                    };
                    screens::FillRow { id: format!("{word}-{pct}"), res: word.into(), pct, title: title.into(), n, price, reason }
                })
            })
            .collect(),
        pvp_on: w.resource::<pvp::Pvp>().on,
        pvp_cost: pvp::search_cost(town.town_hall_level()),
        pvp_searching: w.resource::<pvp::Pvp>().searching,
        pvp_trophies: w.resource::<pvp::Pvp>().trophies,
        pvp_shield_h: pvp::shield_hours(w),
        raided: w.resource::<pvp::Pvp>().on && (town.raided_gold > 0 || town.raided_grain > 0),
        raided_gold: town.raided_gold,
        raided_grain: town.raided_grain,
        editing: eh.editing,
        edit_title: eh.title,
        edit_slot: eh.slot,
        edit_tray: eh.tray,
        edit_stored: eh.stored,
        edit_placed: eh.placed,
        edit_undo: eh.undo,
        edit_reason: eh.reason,
        edit_selected: eh.selected,
        edit_row: eh.row,
        layouts: eh.layouts,
        presets: eh.presets,
        friends_fetched: fh.fetched,
        friend_code: fh.code,
        friends: fh.by_trophies,
        friends_study: fh.by_study,
        friend_in: fh.incoming,
        friend_out: fh.outgoing,
        friend_note: fh.note,
        friend_busy: fh.busy,
        log_fetched: w.resource::<dlog::Log>().fetched,
        log_rows: dlog::rows(w),
        log_note: w.resource::<dlog::Log>().note.clone(),
        log_unseen: if w.resource::<pvp::Pvp>().on { w.resource::<pvp::Pvp>().unseen } else { 0 },
        pvp_revenge: w.resource::<pvp::Pvp>().revenge,
        build: BUILD.to_string(),
        tut: tut::hud(w),
        ..raid_hud(w)
    }
}

/// The study panel's line about the next daily card chest.
fn card_next(anki: &cloud::Anki) -> String {
    let tiers = anki.card_tiers.clamp(3, 5) as usize;
    match (0..tiers).find(|&i| anki.card_chests & (1 << i) == 0 && anki.cards < heroes::CARD_TIERS[i]) {
        Some(i) => format!(
            "{} more {} for the {} chest (+{} Lore)",
            heroes::CARD_TIERS[i] - anki.cards,
            if heroes::CARD_TIERS[i] - anki.cards == 1 { "card" } else { "cards" },
            heroes::CARD_CHEST_NAMES[i],
            heroes::CARD_LORE[i]
        ),
        None => "Every card chest you can open today is open".into(),
    }
}

/// A hero's row on the Heroes screen.
fn hero_row(town: &Town, h: heroes::Hero) -> HeroRow {
    let th = town.town_hall_level();
    let level = town.hero_level(h);
    let (hp, hit, every, ..) = h.stats(level.max(1));
    let (nhp, nhit, ..) = h.stats((level + 1).min(h.max_level()));
    let per_sec = |hit: i32| (hit as u32 / 10) * battle::TPS / every.max(1);
    let (ability, text) = h.ability();
    HeroRow {
        key: h.key().into(),
        name: h.name().into(),
        role: h.role().into(),
        level: u32::from(level),
        cap: u32::from(h.cap(th)),
        max: u32::from(h.max_level()),
        cost: h.lore_cost(level).unwrap_or(0),
        reason: town.can_level_hero(h).err().unwrap_or_default(),
        unlock_keep: u32::from(h.unlock_keep()),
        locked: th < h.unlock_keep(),
        hp: hp as u32 / 10,
        dps: per_sec(hit),
        next_hp: nhp as u32 / 10,
        next_dps: per_sec(nhit),
        ability: ability.into(),
        ability_text: text.into(),
        ability_damage: h.ability_damage(level.max(1)) as u32 / 10,
        look: u32::from(h.look_tier(level)) + 1,
    }
}

/// The raid part of the HUD (all zero outside a raid).
fn raid_hud(w: &World) -> Hud {
    let f = w.resource::<fight::Fight>();
    let Some(b) = &f.battle else { return Hud::default() };
    // The tour's defence is no raid: no deploy bar, End, clock, stars or result.
    if f.defend {
        return Hud { defending: true, ..Hud::default() };
    }
    let r = f.result.clone().unwrap_or_default();
    let p = w.resource::<pvp::Pvp>();
    Hud {
        raiding: true,
        raid_camp: if f.pvp { p.name.clone() } else { battle::CAMPAIGN[(b.camp as usize).min(battle::CAMPAIGN.len() - 1)].name.into() },
        pvp: f.pvp,
        pvp_keep: if f.pvp { p.keep } else { 0 },
        pvp_their_trophies: if f.pvp { p.their_trophies } else { 0 },
        pvp_win: if f.pvp { p.win } else { 0 },
        pvp_lose: if f.pvp { p.lose } else { 0 },
        pvp_waiting: f.pvp && p.waiting,
        result_trophies: if f.pvp { p.trophies_won } else { 0 },
        raid_level: b.camp,
        raid_ability_key: heroes::HEROES.iter().find(|h| b.hero_unit(**h).is_some()).map(|h| h.key().to_string()).unwrap_or_default(),
        raid_ability: heroes::HEROES.iter().find(|h| b.hero_unit(**h).is_some()).map(|h| h.ability().0.to_string()).unwrap_or_default(),
        raid_ability_reason: heroes::HEROES
            .iter()
            .find(|h| b.hero_unit(**h).is_some())
            .and_then(|h| b.can_use_ability(*h).err())
            .unwrap_or_default(),
        raid_timed: !b.untimed,
        raid_scouting: b.scouting(),
        raid_secs: b.ticks_left().div_ceil(battle::TPS),
        raid_time: duration(u64::from(b.ticks_left().div_ceil(battle::TPS))),
        raid_percent: b.percent(),
        raid_walls_down: b.targets.iter().filter(|t| t.kind == economy::Kind::Wall && !t.alive()).count() as u32,
        raid_over_walls: {
            let walls = b.targets.iter().filter(|t| t.kind == economy::Kind::Wall && t.alive());
            let (x0, z0, x1, z1) = walls.fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |(a, b2, c, d), t| (a.min(t.x), b2.min(t.z), c.max(t.x), d.max(t.z)));
            let tile = |m: i64| (m / battle::MILLI) as i32;
            // No standing walls (an open camp, or all down): nobody is over them.
            if x0 > x1 {
                0
            } else {
                b.units.iter().filter(|u| u.alive() && u.troop.flies() && (x0 + 1..x1).contains(&tile(u.x)) && (z0 + 1..z1).contains(&tile(u.z))).count() as u32
            }
        },
        raid_stars: u32::from(b.stars()),
        raid_gold: b.gold,
        raid_elixir: b.elixir,
        raid_left_gold: b.loot_left().0,
        raid_left_elixir: b.loot_left().1,
        deploy: TROOPS
            .iter()
            // F-03: only troops brought along (still to drop, or out on the field,
            // greyed once all are down), never a row of "×0" for kinds not trained.
            .filter(|&&t| {
                b.reserve.get(t.index()).is_some_and(|&n| n > 0) || f.troop as usize == t.index() || b.units.iter().any(|u| u.troop == t)
            })
            .map(|&t| DeployRow {
                index: t.index() as u32,
                name: t.name().into(),
                count: b.reserve.get(t.index()).copied().unwrap_or(0),
                selected: f.troop as usize == t.index(),
                spell: false,
                tid: format!("troop-{}", t.index()),
            })
            // Spells after the troops (Clash), only those brought along.
            .chain(SPELLS.iter().filter(|sp| b.spells.get(sp.index()).is_some_and(|&n| n > 0) || f.troop as usize == TROOPS.len() + sp.index() || b.cast > 0).map(|&sp| DeployRow {
                index: (TROOPS.len() + sp.index()) as u32,
                name: sp.name().into(),
                count: b.spells.get(sp.index()).copied().unwrap_or(0),
                selected: f.troop as usize == TROOPS.len() + sp.index(),
                spell: true,
                tid: format!("spell-{}", sp.index()),
            }))
            // Heroes last, only those brought along (until dropped).
            .chain(heroes::HEROES.iter().filter(|h| b.heroes.get(h.index()).is_some_and(|&l| l > 0)).map(|&h| DeployRow {
                index: (TROOPS.len() + SPELLS.len() + h.index()) as u32,
                name: h.name().into(),
                count: 1,
                selected: f.troop as usize == TROOPS.len() + SPELLS.len() + h.index(),
                spell: false,
                tid: format!("hero-{}", h.key()),
            }))
            .collect(),
        raid_damage: b.targets.iter().filter(|t| t.kind.scores()).map(|t| ((t.max_hp - t.hp).max(0) / 10) as u32).sum(),
        raid_cast: b.cast,
        raid_sent: b.deployed + b.cast,
        raid_void_spent: f.pvp && !b.scouting() && pvp::void_spent(w),
        raid_bolts_drawn: f.bolts_drawn,
        raid_sky_kegs: b.targets.iter().filter(|t| t.kind == economy::Kind::AirBomb && !t.alive()).count() as u32,
        raid_mask: raid_mask(w, now_ms(w)).map_or(0, |(m, _)| m.iter().map(|s| s.2 as u32).sum()),
        raid_mask_strips: raid_mask(w, now_ms(w)).map_or(0, |(m, _)| m.len() as u32),
        raid_mask_overlap: raid_mask(w, now_ms(w)).map_or(0, |(m, _)| {
            let mut seen = std::collections::BTreeSet::new();
            m.iter().flat_map(|&(x, z, n)| (x..x + n).map(move |t| (t, z))).filter(|t| !seen.insert(*t)).count() as u32
        }),
        raid_mask_flash: raid_mask(w, now_ms(w)).is_some_and(|(_, f)| f),
        raid_mask_alpha: if raid_mask(w, now_ms(w)).is_some() {
            let ui = w.resource::<Ui>();
            mask_alpha(now_ms(w), ui.mask_drop_at, ui.mask_tap_at)
        } else {
            0.0
        },
        raid_mask_edges: raid_mask(w, now_ms(w)).map_or(0, |(m, _)| mask_outline(&m).len() as u32),
        has_result: f.result.is_some(),
        result_stars: u32::from(r.stars),
        result_percent: r.percent,
        result_gold: r.gold,
        result_elixir: r.elixir,
        result_used: r.used,
        result_capped: r.capped,
        result_lost_gold: r.lost_gold,
        result_lost_elixir: r.lost_elixir,
        ..bar_probe(w)
    }
}

/// The first HP bar's battle.rs fraction against its drawn fill (read back
/// from the fill's Transform), and the shot counts.
fn bar_probe(w: &World) -> Hud {
    let f = w.resource::<fight::Fight>();
    let Some(b) = &f.battle else { return Hud::default() };
    let wanted = fight::wanted_bars(b);
    let first = f.bars.first().and_then(|bar| {
        let hp = wanted.iter().find(|x| x.0 == bar.unit && x.1 == bar.index)?.5;
        let fill = w.get::<Transform>(bar.fill)?.scale.x;
        Some(((hp * 1000.0).round() as u32, (fill * 1000.0).round() as u32))
    });
    let (hp, fill) = first.unwrap_or((0, 0));
    Hud {
        raid_bars: f.bars.len() as u32,
        raid_bar_hp: hp,
        raid_bar_fill: fill,
        raid_bar_lo: hp.saturating_sub(50),
        raid_bar_hi: hp + 50,
        raid_shots: f.flying.len() as u32,
        raid_shots_drawn: f.shots_drawn,
        ..Hud::default()
    }
}
