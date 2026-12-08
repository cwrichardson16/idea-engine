//! Sound (QA wave 3): a small set of UI and game sounds and an optional quiet
//! music loop, all synthesized in code by the engine (`exact_game::audio::Synth`,
//! no sound files, nothing to license). The engine's web output only starts
//! after the player's first tap (`Output::unlock` on a trusted press), and the
//! world itself only runs after Play, so nothing plays before a tap.
//!
//! The page keeps the two Settings switches (`soundOn`, `musicOn`, stored on
//! the device) and tells the world at Play and on each change: `sound on|off`,
//! `music on|off`. A Contract button's press sends `sfx tap`; the game's own
//! moments (a build starting or finishing, a collect, a chest, a troop landing,
//! victory, defeat) are played from the tick (lib.rs `tick`, `collect_like`,
//! cloud.rs's chests). Nothing here is saved.

use crate::*;
use exact_game::audio::{self, Synth};

/// 2^(n/12) for n = -24..=24 (a table: the determinism lints refuse `powf`).
const RATES: [f32; 49] = [0.25, 0.264866, 0.280616, 0.297302, 0.31498, 0.33371, 0.353553, 0.374577, 0.39685, 0.420448, 0.445449, 0.471937, 0.5, 0.529732, 0.561231, 0.594604, 0.629961, 0.66742, 0.707107, 0.749154, 0.793701, 0.840896, 0.890899, 0.943874, 1.0, 1.05946, 1.12246, 1.18921, 1.25992, 1.33484, 1.41421, 1.49831, 1.5874, 1.68179, 1.7818, 1.88775, 2.0, 2.11893, 2.24492, 2.37841, 2.51984, 2.66968, 2.82843, 2.99661, 3.1748, 3.36359, 3.56359, 3.7755, 4.0];

/// A note's playback rate `n` semitones above the sound's own pitch (-24..=24, whole).
pub fn semis(n: f32) -> f32 {
    let i = (n as i32).clamp(-24, 24) + 24;
    RATES[i as usize]
}

/// Every sound's name.
pub const NAMES: [&str; 9] = ["tap", "knock", "bell", "coin", "whoosh", "thump", "horn", "pluck", "pad"];

/// Every sound, named once in setup.
pub fn define(w: &mut World) {
    w.sounds([
        // A soft wooden click for a button.
        ("tap", Synth::sine(880.).slide(-20.).attack(0.001).decay(0.035).release(0.01).seconds(0.06).gain(0.22)
            .layer(Synth::noise().highpass_hz(2500.).attack(0.001).decay(0.015).release(0.005).seconds(0.03).gain(0.05))),
        // A mallet knock (a build starts): a thud under a short burst.
        ("knock", Synth::noise().lowpass_hz(900.).attack(0.002).decay(0.07).release(0.02).seconds(0.12).gain(0.35)
            .layer(Synth::sine(170.).slide(-24.).attack(0.002).decay(0.09).release(0.02).seconds(0.14).gain(0.35))),
        // A bell (a build finishes; two of them, a fourth apart).
        ("bell", Synth::triangle(784.).attack(0.004).decay(0.45).release(0.1).seconds(0.6).gain(0.28)
            .layer(Synth::sine(1568.).attack(0.002).decay(0.2).release(0.05).seconds(0.3).gain(0.08))),
        // A coin (a collect, loot).
        ("coin", Synth::sine(1568.).attack(0.001).decay(0.07).release(0.03).seconds(0.12).gain(0.2)
            .layer(Synth::sine(2093.).attack(0.001).decay(0.05).release(0.02).seconds(0.09).gain(0.12))),
        // A rising whoosh (a chest opens).
        ("whoosh", Synth::triangle(260.).slide(36.).attack(0.05).decay(0.35).release(0.08).seconds(0.5).gain(0.22)
            .layer(Synth::noise().highpass_hz(1200.).lowpass_hz(5000.).attack(0.1).decay(0.3).release(0.05).seconds(0.45).gain(0.06))),
        // A troop lands: a low thump.
        ("thump", Synth::noise().lowpass_hz(500.).attack(0.003).decay(0.1).release(0.02).seconds(0.14).gain(0.3)
            .layer(Synth::sine(115.).slide(-20.).attack(0.003).decay(0.11).release(0.02).seconds(0.15).gain(0.3))),
        // A horn note (victory's fanfare, defeat's falling line).
        ("horn", Synth::square(523.25).lowpass_hz(1800.).attack(0.012).decay(0.2).sustain(0.35).release(0.12).seconds(0.42).gain(0.13)
            .layer(Synth::triangle(523.25).attack(0.01).decay(0.3).release(0.1).seconds(0.42).gain(0.15))),
        // The music: a plucked note and a soft low pad, both quiet.
        ("pluck", Synth::triangle(523.25).attack(0.004).decay(0.5).release(0.1).seconds(0.65).lowpass_hz(2400.).gain(0.5)),
        ("pad", Synth::sine(130.81).attack(0.6).decay(1.8).sustain(0.0).release(0.4).seconds(2.8).vibrato_hz(4.).vibrato_depth(0.05).gain(0.5)
            .layer(Synth::triangle(196.0).attack(0.8).decay(1.6).release(0.4).seconds(2.8).gain(0.12))),
    ]);
}

/// One music step in ms (a calm 75 beats a minute, in eighths).
pub const STEP_MS: u64 = 400;
/// The loop: 32 eighths of a C major pentatonic tune (semitones above C5; NONE rests).
const NONE: i8 = i8::MIN;
pub const TUNE: [i8; 32] = [
    0, NONE, 4, NONE, 7, NONE, 9, 7, NONE, NONE, 4, NONE, 2, NONE, NONE, NONE, //
    -3, NONE, 0, NONE, 2, NONE, 4, 7, NONE, NONE, 2, NONE, 0, NONE, NONE, NONE,
];
/// The pad's root under each bar of 8 (semitones above C3).
pub const ROOTS: [i8; 4] = [0, -3, 5, -5];

/// A note waiting its time.
#[derive(Clone, Debug, Default, PartialEq, Data)]
pub struct Due {
    pub at: u64,
    pub name: String,
    pub rate: f32,
    pub gain: f32,
}

#[derive(Resource)]
pub struct Sfx {
    pub sound: bool,
    pub music: bool,
    /// Notes waiting their time.
    pub due: Vec<Due>,
    /// The next music step and when it plays (0: start at once).
    pub step: u32,
    pub step_at: u64,
    /// Played this tick (one of each a tick, so a burst of drops is one thump).
    pub this_tick: Vec<String>,
    /// How many plays went out (tests read it; a play is also in the journal).
    pub played: Vec<String>,
}

impl Default for Sfx {
    fn default() -> Self {
        Sfx { sound: true, music: false, due: Vec::new(), step: 0, step_at: 0, this_tick: Vec::new(), played: Vec::new() }
    }
}

/// The page's sound commands: `sound on|off`, `music on|off`, `sfx <name>`. True when it was one.
pub fn command(w: &mut World, cmd: &str) -> bool {
    match cmd {
        "sound on" | "sound off" => {
            let on = cmd == "sound on";
            let mut s = w.resource_mut::<Sfx>();
            s.sound = on;
            if !on {
                s.due.retain(|d| d.name == "pluck" || d.name == "pad");
            }
            true
        }
        "music on" | "music off" => {
            let on = cmd == "music on";
            let mut s = w.resource_mut::<Sfx>();
            if on && !s.music {
                s.step = 0;
                s.step_at = 0;
            }
            s.music = on;
            if !on {
                s.due.retain(|d| d.name != "pluck" && d.name != "pad");
            }
            true
        }
        _ => match cmd.strip_prefix("sfx ") {
            Some("tap") => {
                play(w, "tap", 1.0, 1.0);
                true
            }
            // The chest moment's next chest (the page shows one at a time).
            Some("chest") => {
                chest(w);
                true
            }
            Some(_) => true,
            None => false,
        },
    }
}

/// Plays a sound now (UI, not placed in the world), if sound is on; once a tick each.
pub fn play(w: &mut World, name: &'static str, rate: f32, gain: f32) {
    let music = name == "pluck" || name == "pad";
    {
        let mut s = w.resource_mut::<Sfx>();
        if !(if music { s.music } else { s.sound }) || (!music && s.this_tick.iter().any(|n| n == name)) {
            return;
        }
        s.this_tick.push(name.to_string());
        s.played.push(name.to_string());
        let n = s.played.len();
        if n > 64 {
            s.played.drain(..n - 64);
        }
    }
    let _ = w.play(name).ui().pitch(rate).gain(gain).start();
}

/// Plays a sound `after` ms from now.
pub fn later(w: &mut World, after: u64, name: &'static str, rate: f32, gain: f32) {
    let at = now_ms(w) + after;
    let mut s = w.resource_mut::<Sfx>();
    if s.due.len() < 64 {
        s.due.push(Due { at, name: name.to_string(), rate, gain });
    }
}

pub fn build_started(w: &mut World) {
    play(w, "knock", 1.0, 1.0);
    later(w, 150, "knock", 1.12, 0.8);
}

pub fn build_done(w: &mut World) {
    play(w, "bell", 1.0, 1.0);
    later(w, 160, "bell", semis(5.0), 0.9);
}

pub fn collect(w: &mut World) {
    play(w, "coin", 1.0, 1.0);
    later(w, 70, "coin", semis(4.0), 0.8);
}

pub fn chest(w: &mut World) {
    // Several chests in one read open one at a time on the page: one sound now.
    if w.resource::<Sfx>().this_tick.iter().any(|n| n == "whoosh") || !w.resource::<Sfx>().sound {
        return;
    }
    play(w, "whoosh", 1.0, 1.0);
    for (i, n) in [0.0, 4.0, 7.0, 12.0].iter().enumerate() {
        later(w, 420 + 80 * i as u64, "coin", semis(*n), 0.7);
    }
}

pub fn deploy(w: &mut World) {
    play(w, "thump", 1.0, 1.0);
}

pub fn victory(w: &mut World) {
    for (i, n) in [0.0, 4.0, 7.0].iter().enumerate() {
        later(w, 150 * i as u64, "horn", semis(*n), 1.0);
    }
    later(w, 450, "horn", semis(12.0), 1.1);
    later(w, 650, "bell", semis(12.0), 0.7);
}

pub fn defeat(w: &mut World) {
    for (i, n) in [-5.0, -6.0, -8.0, -12.0].iter().enumerate() {
        later(w, 260 * i as u64, "horn", semis(*n), 0.85);
    }
}

/// One tick: the notes now due, the music's next step, then the engine's audio step.
pub fn step(w: &mut World) {
    let now = now_ms(w);
    w.resource_mut::<Sfx>().this_tick.clear();
    let due: Vec<Due> = {
        let mut s = w.resource_mut::<Sfx>();
        let (go, wait): (Vec<_>, Vec<_>) = s.due.drain(..).partition(|d| d.at <= now);
        s.due = wait;
        go
    };
    for d in due {
        // Several notes of one sound can land in one tick (a fanfare): each plays.
        let Some(name) = NAMES.iter().copied().find(|n| *n == d.name) else { continue };
        w.resource_mut::<Sfx>().this_tick.retain(|n| n != name);
        play(w, name, d.rate, d.gain);
    }
    let (music, step, at) = {
        let s = w.resource::<Sfx>();
        (s.music, s.step, s.step_at)
    };
    if music && now >= at {
        let i = step as usize % TUNE.len();
        if i % 8 == 0 {
            play(w, "pad", semis(f32::from(ROOTS[(i / 8) % ROOTS.len()])), 0.16);
        }
        if TUNE[i] != NONE {
            play(w, "pluck", semis(f32::from(TUNE[i])), 0.11);
        }
        let mut s = w.resource_mut::<Sfx>();
        s.step = (step + 1) % TUNE.len() as u32;
        // A clock jump (a load, time away) never makes the tune race to catch up.
        s.step_at = if at == 0 || now > at + 4 * STEP_MS { now + STEP_MS } else { at + STEP_MS };
    }
    audio::step(w);
}
