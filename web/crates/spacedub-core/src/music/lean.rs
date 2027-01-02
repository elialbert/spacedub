//! Between tracks (`x_between`): each riddim leans a few of the preset's
//! dials when it starts, and they stay there until the next riddim, which
//! leans a different few. The same code is in `engine/desk.scd` (`leanKeys`
//! and what follows it) and `engine/clock.scd`.
//!
//! Three rules keep the preset the preset:
//!
//! 1. A dial at the bottom of its range is not moved, and a dial that is up
//!    never reaches the bottom: a track gains no part and loses none.
//! 2. A few dials a track (2 at a touch of the dial, 4 at half, 6 at full),
//!    and never more than half of those that are up.
//! 3. Only the dials on the list below lean. The tempo, the scale, the
//!    pickers, the switches, the levels and everything else that reaches
//!    the sub are the preset's alone.
//!
//! The lean is a function of the day, the riddim's place in it and where
//! the dials stand, and of nothing remembered: the same day with the same
//! preset is the same day, and joining half way through a riddim lands on
//! the same lean.
//!
//! Seven of the dials write the notes by way of the clock's `Feel`: those
//! are leant as the day is laid out (`lean_feel`), from the feel alone, so
//! that the timetable is still a function of the time. The others are set
//! on the desk when the riddim starts (`riddim_dials`). Where the hand left
//! a dial is kept (`LeanState::map`): that is what is saved, what a preset
//! holds and what the next lean is taken around.

use crate::controller::Controller;
use crate::music::clock::{day_seed, Pick};
use crate::music::riddim::Feel;
use crate::params::dial_kind;
use crate::prng::{clip, feel_flip, round_to, seed_mix, Rng};
use std::collections::{BTreeMap, BTreeSet};

pub struct LeanDial {
    pub key: &'static str,
    /// How much of the formula's lean this dial takes.
    pub w: f64,
    /// A dial that must be up for this one to be heard at all.
    pub gate: Option<&'static str>,
    /// What "This track:" says when it leans up, and down.
    pub more: &'static str,
    pub less: &'static str,
}

const fn d(key: &'static str, w: f64, gate: Option<&'static str>, more: &'static str, less: &'static str) -> LeanDial {
    LeanDial { key, w, gate, more, less }
}

/// The dials that can lean. The order is the order the random numbers are
/// dealt in: a new one goes at the end, in both engines.
pub const LEAN: [LeanDial; LEAN_N] = [
    // The riddim, by way of the clock's feel.
    d("feel_sparse", 0.5, None, "sparser", "busier"),
    d("feel_restless", 0.5, None, "more restless", "calmer"),
    d("feel_melodic", 0.5, None, "more melodic", "less melodic"),
    d("x_subject", 1.0, None, "more of the bass's subject", "less of the bass's subject"),
    d("x_offbeat", 1.0, None, "more phrases off the one", "fewer phrases off the one"),
    d("x_phrase4", 1.0, None, "more four-bar phrases", "fewer four-bar phrases"),
    d("x_poly", 1.0, None, "more odd cycles", "fewer odd cycles"),
    // The riddim, on the desk.
    d("x_octave", 1.0, None, "more octave drops", "fewer octave drops"),
    d("x_voicing", 1.0, None, "wider voicings", "closer voicings"),
    d("x_ext9", 1.0, None, "more ninths and elevenths", "fewer ninths and elevenths"),
    d("x_riff_busy", 1.0, Some("x_house_chords"), "a busier riff", "a simpler riff"),
    d("x_pad", 1.0, None, "more pad", "less pad"),
    d("x_arp", 1.0, None, "more arpeggio", "less arpeggio"),
    d("x_ghosts", 1.0, None, "more ghost notes", "fewer ghost notes"),
    d("x_pocket", 1.0, None, "a deeper pocket", "a straighter pocket"),
    d("x_shuffle", 1.0, None, "more shuffle", "less shuffle"),
    d("x_drive_hat", 1.0, None, "more driving hats", "fewer driving hats"),
    d("x_shaker", 1.0, None, "more shaker", "less shaker"),
    d("x_congas", 1.0, None, "more congas", "fewer congas"),
    d("x_break_chop", 1.0, Some("x_break"), "a break chopped more", "a break chopped less"),
    d("x_break_swing", 1.0, Some("x_break"), "more swing in the break", "less swing in the break"),
    d("x_triplets", 1.0, None, "more triplets", "fewer triplets"),
    d("x_stutter", 1.0, None, "more rolls", "fewer rolls"),
    // Sound.
    d("feel_crunch", 1.0, None, "crunchier", "cleaner"),
    d("feel_deep", 1.0, None, "deeper", "lighter"),
    d("feel_synth", 1.0, None, "more synth", "more struck and plucked"),
    d("x_drift", 1.0, None, "more drift", "steadier"),
    d("x_chord_fm", 1.0, None, "more metal in the chords", "less metal in the chords"),
    d("x_squelch", 1.0, None, "more squelch", "less squelch"),
    d("bass_presence", 1.0, None, "more bass presence", "a barer bass"),
    d("feel_wander", 1.0, None, "a bass that roams more", "a bass that roams less"),
    d("x_persona", 1.0, None, "one bass character at a time", "the bass's characters blended"),
    d("x_fold", 1.0, None, "more fold in the bass", "less fold in the bass"),
    d("x_tail", 1.0, None, "more sinking tails", "fewer sinking tails"),
    d("x_reese_move", 1.0, Some("x_bass_layer"), "more reese movement", "less reese movement"),
    d("x_kick_punch", 1.0, None, "a punchier kick", "a rounder kick"),
    d("x_kit", 1.0, None, "more machine in the drums", "less machine in the drums"),
    d("x_gate", 1.0, None, "more gated room", "less gated room"),
    d("x_break_grit", 1.0, Some("x_break"), "a grittier break", "a cleaner break"),
    d("x_break_squash", 1.0, Some("x_break"), "a break squashed more", "a break squashed less"),
    // How often things happen.
    d("x_strip_sweep", 1.0, None, "more strip sweeps", "fewer strip sweeps"),
    d("x_recede", 1.0, None, "voices recede more", "voices recede less"),
    d("x_bass_throw", 1.0, None, "more bass throws", "fewer bass throws"),
    d("x_kick_throw", 1.0, None, "more kick throws", "fewer kick throws"),
    d("x_brake", 1.0, None, "more tape brakes", "fewer tape brakes"),
    d("x_aux_catch", 1.0, None, "more catch and hold", "less catch and hold"),
    d("x_melodica", 1.0, None, "more melodica", "less melodica"),
    d("x_horn", 1.0, None, "more horn", "less horn"),
    d("x_perc", 1.0, None, "more hand drums", "fewer hand drums"),
    d("x_sigh", 1.0, None, "more sighs", "fewer sighs"),
    d("x_siren", 1.0, None, "more siren", "less siren"),
    d("x_drone", 1.0, None, "more drone", "less drone"),
    d("x_breakdown", 1.0, None, "more breakdowns", "fewer breakdowns"),
    d("x_rewind", 1.0, None, "more rewinds", "fewer rewinds"),
];
pub const LEAN_N: usize = 54;

pub fn lean_dial(i: usize) -> &'static LeanDial {
    &LEAN[i]
}

/// The seven that write the notes by way of the clock: the first seven.
pub const LEAN_FEEL: usize = 7;

/// Under this the dial is off: a track is the preset's own.
pub const LEAN_OFF: f64 = 0.025;

/// A dial is up when it is this share of its range off the bottom.
fn is_up(v: f64, lo: f64, hi: f64) -> bool {
    (v - lo) > (0.0005 * (hi - lo))
}

/// The two numbers of each dial for a riddim: one for the shuffle, one for
/// how far. From the day and the riddim's place in it, and from nothing
/// the dials say.
pub fn lean_draws(day: i64, k: usize) -> Vec<(f64, f64)> {
    let mut f = Rng::new(seed_mix(seed_mix(day_seed(day), k as f64 + 1.0), 7919.0));
    (0..LEAN_N).map(|_| (f.next(), f.next())).collect()
}

/// How many of each class lean: (of the clock's seven, of the desk's).
pub fn lean_counts(x: f64, up: &[bool]) -> (usize, usize) {
    let n = (2.0 + (4.0 * x)).round() as usize;
    let ups_f = up[..LEAN_FEEL].iter().filter(|u| **u).count();
    let ups_d = up[LEAN_FEEL..].iter().filter(|u| **u).count();
    let nf = if ups_f == 0 { 0 } else { (if n >= 4 { 2 } else { 1 }).min((ups_f / 2).max(1)) };
    let nd = if ups_d == 0 { 0 } else { (n - nf).min((ups_d / 2).max(1)) };
    (nf, nd)
}

/// Which dials of a class lean on the k-th riddim of a day: those that are
/// up, shuffled by the riddim's numbers, the first few taken. The ones the
/// riddim before would have drawn are left out where there are others, so
/// that two tracks in a row do not differ in the same thing.
pub fn lean_choose(day: i64, k: usize, x: f64, feel_class: bool, up: &[bool]) -> Vec<usize> {
    let (nf, nd) = lean_counts(x, up);
    let n = if feel_class { nf } else { nd };
    if n == 0 {
        return vec![];
    }
    let range = if feel_class { 0..LEAN_FEEL } else { LEAN_FEEL..LEAN_N };
    let order = |kk: usize| -> Vec<usize> {
        let dr = lean_draws(day, kk);
        let mut o: Vec<usize> = range.clone().filter(|i| up[*i]).collect();
        o.sort_by(|a, b| dr[*a].0.partial_cmp(&dr[*b].0).unwrap().then(a.cmp(b)));
        o
    };
    let now = order(k);
    let prev: Vec<usize> = if k > 0 { order(k - 1).into_iter().take(n).collect() } else { vec![] };
    let mut list: Vec<usize> = now.iter().copied().filter(|i| !prev.contains(i)).collect();
    list.extend(now.iter().copied().filter(|i| prev.contains(i)));
    let mut taken: Vec<usize> = list.iter().copied().take(n).collect();
    // A track differs in how it sounds and in what it plays, where the
    // preset has a dial of each up.
    if !feel_class && n >= 2 {
        let riddim = |i: usize| dial_kind(lean_dial(i).key) == 1;
        if !taken.iter().any(|i| !riddim(*i)) {
            if let Some(s) = list.iter().copied().find(|i| !riddim(*i)) {
                taken[n - 1] = s;
            }
        }
        if nf == 0 && !taken.iter().any(|i| riddim(*i)) {
            if let Some(r) = list.iter().copied().find(|i| riddim(*i)) {
                taken[n - 2] = r;
            }
        }
    }
    taken
}

/// How far one dial leans. `room` is how far it is from the nearer end,
/// and no more than three tenths of its range: a dial near either end
/// hardly moves, one in the middle moves most, and nothing reaches an end.
/// (`step`: the clock's seven go in twentieths, as the clock rounds them.)
pub fn lean_value(v: f64, lo: f64, hi: f64, x: f64, w: f64, u: f64, step: f64) -> f64 {
    let room = (v - lo).min(hi - v).min(0.3 * (hi - lo)).max(0.0);
    let out = round_to(v + (x * w * room * ((2.0 * u) - 1.0)), step);
    // Rounded to the bottom, or to the top: it stays a step inside, or
    // where it was.
    clip(out, v.min(lo + step), v.max(hi - step))
}

/// The clock's seven as dials: (the feel's value as the dial has it).
fn feel_dials(f: &Feel) -> [f64; LEAN_FEEL] {
    [f.sparse, f.restless, feel_flip(f.static_), f.subject, f.offbeat, f.phrase4, f.poly]
}

/// The feel of the k-th riddim of a day with its lean in. `skip` is what a
/// hand has taken on that riddim (see `lean_hand`).
pub fn lean_feel(day: i64, k: usize, x: f64, skip: &BTreeSet<usize>, feel: &Feel) -> Feel {
    let mut out = *feel;
    if x < LEAN_OFF {
        return out;
    }
    let mut v = feel_dials(feel);
    let mut up = [false; LEAN_N];
    for i in 0..LEAN_FEEL {
        up[i] = is_up(v[i], 0.0, 1.0);
    }
    let dr = lean_draws(day, k);
    for i in lean_choose(day, k, x, true, &up) {
        if !skip.contains(&i) {
            v[i] = lean_value(v[i], 0.0, 1.0, x, lean_dial(i).w, dr[i].1, 0.05);
        }
    }
    out.sparse = v[0];
    out.restless = v[1];
    out.static_ = round_to(feel_flip(v[2]), 0.05);
    out.subject = v[3];
    out.offbeat = v[4];
    out.phrase4 = v[5];
    out.poly = v[6];
    out
}

/// The place of the bass's own wander in what a hand holds (`lean.hand`):
/// after the lean's, the wander's, the wildcard's and the pools'.
pub const BASS_AT: usize = LEAN_N + WANDER_N + WILD.len() + POOL.len();
/// The dials that make a track's bass the hand's when one is moved.
pub const BASS_KEYS: [&str; 6] = ["feel_restless", "feel_melodic", "x_subject", "x_bass_unlock", "x_bass_notes", "x_bass_turn"];

/// The bass from track to track (Eli, 2027-01-01, q293 to q305: "c is
/// cool but this should all also wander between tracks", "wander to 40
/// max"). Two things, each a function of the day and the riddim's place
/// in it, and each leaving the riddim as it was at 0:
///
/// Free bass (`x_bass_free`): a track takes a place between the preset's
/// bass and a free one (Restless and Melodic full, no subject), as far
/// along as the dial times the track's number.
///
/// Wander (`x_wander`): Unlock and More notes are ceilings. A track
/// takes a place between nothing and where the hand left each; and one
/// track in three has no turnaround bar (`x_bass_turn`).
///
/// A hand that moves one of `BASS_KEYS` on a riddim has that riddim's
/// bass as the dials say (`BASS_AT` in `skip`). `bassWander` in desk.scd.
pub fn bass_wander(day: i64, k: usize, skip: &BTreeSet<usize>, feel: &Feel) -> Feel {
    let mut out = *feel;
    if skip.contains(&BASS_AT) || (feel.free <= 0.0 && feel.wander < LEAN_OFF) {
        return out;
    }
    let mut f = Rng::new(seed_mix(seed_mix(day_seed(day), k as f64 + 1.0), 86028121.0));
    let (u0, u1, u2, u3) = (f.next(), f.next(), f.next(), f.next());
    if feel.free > 0.0 {
        let a = clip(feel.free, 0.0, 1.0) * u0;
        out.restless = round_to(feel.restless + (a * (1.0 - feel.restless)), 0.05);
        out.static_ = round_to(feel.static_ * (1.0 - a), 0.05);
        out.subject = round_to(feel.subject * (1.0 - a), 0.05);
    }
    if feel.wander >= LEAN_OFF {
        let w = clip(feel.wander, 0.0, 1.0);
        out.unlock = round_to(feel.unlock * (1.0 - (w * (1.0 - u1))), 0.05);
        out.notes = round_to(feel.notes * (1.0 - (w * (1.0 - u2))), 0.05);
        // (The turnaround bar is every eighth bar or every fourth by
        // where the dial is, so it does not scale: one track in three
        // is without it.)
        if u3 < w / 3.0 {
            out.turn = 0.0;
        }
    }
    out
}

/// A riddim's feel: the lean in, then the bass's own wander.
pub fn track_feel(day: i64, k: usize, x: f64, skip: &BTreeSet<usize>, feel: &Feel) -> Feel {
    bass_wander(day, k, skip, &lean_feel(day, k, x, skip, feel))
}

// ---- Wander (`x_wander`, `x_wander_move`) ----------------------------
//
// Eli, 2026-12-30, after seventy answers on the A/B page (ab/THESES.md,
// T15): on the dials of tone he would rather have a range than a value.
// "i want both. and 2-6 of 54 is way too few." Both are: a new place on
// the dial for each track, and the dial moving while the track plays.
//
// Wander (`x_wander`): every dial on the list below that is up takes its
// own place each track, wide: as far as 45% of its range under where the
// hand left it and 25% over, and no higher than the dial's `top` (the
// top of a dial is for passing through, not for a whole track: q065,
// q069). It is not one of Between's few: all of the list, every track.
//
// Movement (`x_wander_move`): inside the track the dial leaves its place
// and comes back, once in `bars` bars (a filter's colour in sixteen,
// what an instrument is made of in thirty-two: q068, q075). Not all
// track long ("we have to wander on the wander", q077): six tracks in
// ten a dial moves at all, and on those one stretch in two.
//
// Both are functions of the day, the riddim's place in it and the bar,
// as the lean is. A dial at the bottom of its range does neither: a
// preset opts a dial in by having it up at all. The same code is in
// `engine/desk.scd` ("wander").

pub struct WanderDial {
    pub key: &'static str,
    pub gate: Option<&'static str>,
    /// The highest place a track takes, as a share of the range.
    pub top: f64,
    /// There and back, in bars.
    pub bars: f64,
    pub more: &'static str,
    pub less: &'static str,
    /// The lowest place a track takes, as a share of the range.
    pub floor: f64,
    /// The share of tracks that have it at all; on the others it is at
    /// the bottom of its range.
    pub some: f64,
    /// Whether the movement inside a track stays between `floor` and
    /// `top` too.
    pub keep: bool,
    /// Whether a stretch that moves down goes all the way to the bottom
    /// of the dial and stays there a while (the chopper: Eli, q356, "off,
    /// in to 50, and off again").
    pub rest: bool,
}

const fn wd(key: &'static str, gate: Option<&'static str>, top: f64, bars: f64, more: &'static str, less: &'static str) -> WanderDial {
    WanderDial { key, gate, top, bars, more, less, floor: 0.08, some: 1.0, keep: false, rest: false }
}
/// A dial with a range of its own that the movement keeps to, on a share
/// of the tracks.
const fn wr(key: &'static str, floor: f64, top: f64, bars: f64, some: f64, more: &'static str, less: &'static str) -> WanderDial {
    WanderDial { key, gate: None, top, bars, more, less, floor, some, keep: true, rest: false }
}

/// The dials that wander. A new one goes at the end, in both engines.
pub const WANDER: [WanderDial; WANDER_N] = [
    wd("x_kit", None, 1.0, 32.0, "more machine in the drums", "less machine in the drums"),
    wd("x_squelch", None, 0.9, 16.0, "more squelch", "less squelch"),
    wd("x_reese_move", Some("x_bass_layer"), 0.8, 16.0, "more reese movement", "less reese movement"),
    wd("feel_crunch", None, 0.8, 32.0, "crunchier", "cleaner"),
    wd("x_warm_crunch", None, 1.0, 32.0, "warmer grit", "a harder crunch"),
    wd("x_break_grit", Some("x_break"), 0.8, 16.0, "a grittier break", "a cleaner break"),
    wd("x_chord_fm", None, 0.8, 16.0, "more metal in the chords", "less metal in the chords"),
    // (Eli, 2026-12-31, q116 to q120: the gated room up to 35% where a
    // preset has 10; the bass's presence "moving is better"; the supersaw
    // "moving is fine". They come after the seven, so the seven's numbers
    // are the ones they had.)
    wd("x_gate", None, 0.5, 32.0, "more gated room", "less gated room"),
    wd("bass_presence", None, 0.8, 16.0, "more bass presence", "a barer bass"),
    wd("x_super", None, 1.0, 16.0, "more supersaw", "less supersaw"),
    // (Eli, 2026-12-31 evening, on the creative batch. q252, the
    // ping-pong: "wander 50->80 even within a track". q255, the chopped
    // space: "would like 25-50 range". q258, the effects that listen:
    // "25 - 40 range, wandering in on some tracks". q251, the singing
    // drums on minimal: "wander", and on techno none (q250). Each has a
    // range of its own that the movement keeps to; the last two are on
    // one track in two.)
    wr("echo.pingpong", 0.5, 0.8, 16.0, 1.0, "more ping-pong", "less ping-pong"),
    WanderDial { rest: true, ..wr("x_space_chop", 0.25, 0.5, 16.0, 1.0, "space chopped harder", "space chopped softer") },
    wr("x_fx_listen", 0.25, 0.4, 32.0, 0.5, "the effects listen more", "the effects listen less"),
    wr("x_resonator", 0.25, 0.6, 32.0, 0.5, "the drums sing more", "the drums sing less"),
];
pub const WANDER_N: usize = 14;

/// The wildcard's guests (`x_wildcard`; MORE_CREATIVE_SOUNDS.md, 6D): what
/// "This track:" says, and the dials a track that draws it is given. A
/// guest is drawn only where the hand has its first dial at 0. The same
/// list, in the same order, as `wildKeys` in desk.scd. (The levels are
/// the ones Eli chose on 2026-12-31, q247 to q258: the drums talk at 25,
/// the spectral pan at 50, the listening effects at 33, the voice as a
/// synth at 40, the ping-pong and the chop in the middle of their ranges,
/// the singing drums at 40.)
pub const WILD: [(&str, &[(&str, f64)]); 11] = [
    ("singing drums", &[("x_resonator", 0.4)]),
    ("a ping-pong echo", &[("echo.pingpong", 0.65)]),
    ("glitch catches", &[("x_glitch_catch", 0.55)]),
    ("chopped space", &[("x_space_chop", 0.4)]),
    ("a relay", &[("x_relay", 0.75)]),
    ("the drums talk", &[("x_vocode_inst", 0.25), ("x_vocode_src", 0.5)]),
    ("a spectral pan", &[("x_spectral_pan", 0.5)]),
    ("a plot twist", &[("x_plot_twist", 1.0)]),
    ("the voice as a synth", &[("x_mic_synth", 0.4)]),
    ("effects that listen", &[("x_fx_listen", 0.33)]),
    // (q243: "i wouldn't want this thru the whole track but b is nice";
    // by the spec's rule it goes here.)
    ("an evolving cell", &[("x_mutate", 0.5)]),
];

/// Pools (Eli, 2026-12-31 evening, q229 to q242: "could wander", "wander
/// between", "can wander between all"): a dial that picks one of several
/// things, and the dials that hold its other choices. A track draws one
/// of them, the dial's own counting twice; a choice at 0 is not in the
/// draw. What "This track:" says is in `pool_word`. The same list as
/// `poolKeys` in desk.scd.
pub const POOL: [(&str, &[&str]); 4] = [
    ("x_lead_weird", &["x_lead_weird_b", "x_lead_weird_c"]),
    ("x_lead_style", &["x_lead_style_b"]),
    ("x_world_rhythm", &["x_world_rhythm_b", "x_world_rhythm_c"]),
    ("x_exotic_scale", &["x_exotic_scale_b"]),
];
pub fn pool_word(j: usize, v: f64) -> &'static str {
    match j {
        0 => ["the chaos horn leads", "bowed metal leads", "the throat leads", "the subharmonium leads", "the eski zap leads", "the swarm leads"][((v * 6.0).floor() as usize).min(5)],
        1 => {
            if v < 0.125 {
                "the lead plays its hook"
            } else if v < 0.4 {
                "the lead on an ostinato"
            } else if v < 0.7 {
                "the lead in fog calls"
            } else {
                "the lead in sparks"
            }
        }
        2 => ["the figures as written", "Brazil's figures", "West African bells", "a Gnawa lope", "broken-beat figures", "Euclid's figures"][((v * 5.0).round() as usize).min(5)],
        _ => ["the riddim's own scale", "the Hijaz scale", "the double harmonic scale", "whole tones before the drops"][((v * 3.0).round() as usize).min(3)],
    }
}

/// A riddim's two numbers for each wandering dial: where on the dial,
/// and whether it moves on this track.
pub fn wander_draws(day: i64, k: usize) -> Vec<(f64, f64)> {
    let mut f = Rng::new(seed_mix(seed_mix(day_seed(day), k as f64 + 1.0), 104729.0));
    (0..WANDER_N).map(|_| (f.next(), f.next())).collect()
}

/// Whether a riddim has the `j`th wandering dial at all (`some`).
pub fn wander_some(day: i64, k: usize, j: usize) -> bool {
    WANDER[j].some >= 1.0 || Rng::new(seed_mix(seed_mix(seed_mix(day_seed(day), k as f64 + 1.0), 32452843.0), j as f64)).next() < WANDER[j].some
}

/// A track's place on a dial the hand left at `c`.
pub fn wander_place(c: f64, lo: f64, hi: f64, top: f64, x: f64, u: f64) -> f64 {
    wander_place_in(c, lo, hi, 0.08, top, x, u)
}
/// The same with the lowest place given (`floor`).
pub fn wander_place_in(c: f64, lo: f64, hi: f64, floor: f64, top: f64, x: f64, u: f64) -> f64 {
    let r = hi - lo;
    let lo_t = c.min((lo + (floor * r)).max(c - (0.45 * r)));
    let hi_t = c.max((lo + (top * r)).min(c + (0.25 * r)));
    let t = if u < 0.5 { c - ((c - lo_t) * (1.0 - (2.0 * u))) } else { c + ((hi_t - c) * ((2.0 * u) - 1.0)) };
    round_to(c + (x * (t - c)), 0.001 * r)
}

/// Where a moving dial is at a bar of its track: at its place, or on the
/// way out and back within one stretch of `len` bars.
#[allow(clippy::too_many_arguments)]
pub fn wander_at(place: f64, lo: f64, hi: f64, x: f64, len: f64, bar: f64, day: i64, k: usize, j: usize) -> f64 {
    wander_at_in(place, lo, hi, x, len, bar, day, k, j, None, false)
}
/// The same, kept between two places of the dial where `within` gives them.
#[allow(clippy::too_many_arguments)]
/// With `rest`, a stretch that goes down goes `x` of the way to the
/// bottom of the dial, whatever `within` is, and is there for the middle
/// two fifths of the stretch.
#[allow(clippy::too_many_arguments)]
pub fn wander_at_in(place: f64, lo: f64, hi: f64, x: f64, len: f64, bar: f64, day: i64, k: usize, j: usize, within: Option<(f64, f64)>, rest: bool) -> f64 {
    let r = hi - lo;
    let block = (bar.max(0.0) / len).floor();
    let ph = (bar.max(0.0) / len) - block;
    let mut f = Rng::new(seed_mix(seed_mix(seed_mix(day_seed(day), k as f64 + 1.0), 15485863.0 + j as f64), block + 1.0));
    let (still, depth, dir) = (f.next(), f.next(), f.next());
    if still >= 0.5 {
        return place;
    }
    let (low, high) = within.map_or((lo, hi), |(a, b)| (a.min(place), b.max(place)));
    let down = low.max(place - (0.45 * r));
    let up = high.min(place + (0.45 * r));
    // Toward the side the draw says, unless there is next to no room there.
    if rest && dir < 0.5 {
        let t = place + (x * (lo - place));
        return round_to(place + ((t - place) * (0.8 * (1.0 - (2.0 * std::f64::consts::PI * ph).cos())).min(1.0)), 0.01 * r);
    }
    let end = if (dir < 0.5 && (place - down) >= 0.1 * r) || (up - place) < 0.1 * r { down } else { up };
    let t = place + (x * (0.5 + (0.5 * depth)) * (end - place));
    round_to(place + ((t - place) * 0.5 * (1.0 - (2.0 * std::f64::consts::PI * ph).cos())), 0.01 * r)
}

#[derive(Default)]
pub struct LeanState {
    /// The dials that lean now, each with where the hand left it.
    pub map: BTreeMap<usize, f64>,
    /// What a hand has moved on a riddim: those are the hand's until the
    /// next one starts. (The riddim, and places in the list.)
    pub hand_at: Option<(i64, usize)>,
    pub hand: BTreeSet<usize>,
    /// The riddim the lean was last worked out for.
    pub cur: Option<(i64, usize)>,
    /// Something moved that the lean depends on: work it out again.
    pub dirty: bool,
    /// "crunchier, more ghost notes": for Now playing.
    pub text: String,
    /// The dials that wander on this riddim: (its place in `WANDER`, its
    /// place on the dial for the track, whether it moves on this track).
    pub wander: BTreeMap<usize, (usize, f64, bool)>,
}

impl Controller {
    /// The dial itself, in twentieths, as the clock's key has it.
    pub fn lean_x(&self) -> f64 {
        round_to(self.get("x_between"), 0.05)
    }

    pub fn wander_x(&self) -> (f64, f64) {
        (round_to(self.get("x_wander"), 0.05), round_to(self.get("x_wander_move"), 0.05))
    }

    /// Where the hand left a dial: the dial's own value unless it leans.
    /// (A dial the conductor has borrowed is where it will be put back,
    /// not where the gesture has it: a wildcard's plot twist had the
    /// chopped space up in its second act, the track's wander was worked
    /// out again, took that for the hand's and kept the chopper for the
    /// rest of the track. 2027-01-01.)
    pub fn centre(&self, id: usize) -> f64 {
        match self.lean.map.get(&id) {
            Some(c) => *c,
            None if self.seq.running && self.auto() && self.cond.owned.contains(&id) && !self.cond.overrides.contains(&id) => self.cond.base.get(&id).copied().unwrap_or(self.desk.values[id]),
            // (Or one just given back and not yet landed.)
            None => self.cond.restoring.get(&id).copied().unwrap_or(self.desk.values[id]),
        }
    }
    pub fn centre_key(&self, key: &str) -> f64 {
        self.centre(self.desk.id(key))
    }

    /// What a hand has taken of the clock's seven on a riddim.
    pub fn lean_skip(&self, day: i64, k: usize) -> BTreeSet<usize> {
        if self.lean.hand_at == Some((day, k)) {
            self.lean.hand.iter().copied().filter(|i| *i < LEAN_FEEL || *i == BASS_AT).collect()
        } else {
            BTreeSet::new()
        }
    }

    /// A hand moved a dial: it is the hand's until the next riddim starts,
    /// and its new place is what the next lean is taken around.
    pub fn lean_hand(&mut self, id: usize) {
        self.lean.map.remove(&id);
        self.lean.wander.remove(&id);
        let key = self.desk.params[id].key.clone();
        let at = (0..LEAN_N).find(|i| lean_dial(*i).key == key);
        let wat = (0..WANDER_N).find(|j| WANDER[*j].key == key).map(|j| LEAN_N + j);
        let pat = (0..POOL.len()).find(|j| POOL[*j].0 == key).map(|j| LEAN_N + WANDER_N + WILD.len() + j);
        let bat = BASS_KEYS.contains(&key.as_str()).then_some(BASS_AT);
        for i in [at, wat, pat, bat].into_iter().flatten() {
            if self.lean.cur.is_some() {
                if self.lean.hand_at != self.lean.cur {
                    self.lean.hand_at = self.lean.cur;
                    self.lean.hand.clear();
                }
                self.lean.hand.insert(i);
            }
        }
        if key == "x_between"
            || key == "x_wildcard"
            || key == "x_wander"
            || key == "x_wander_move"
            || POOL.iter().any(|p| p.1.contains(&key.as_str()))
            || (0..WANDER_N).any(|j| WANDER[j].gate == Some(key.as_str()))
            || (0..LEAN_N).any(|i| lean_dial(i).gate == Some(key.as_str())) {
            self.lean.dirty = true;
        }
    }

    /// The lean of a riddim: (the dial, where it goes, its place in the
    /// list). Worked out from where the hand left every dial.
    pub fn lean_compute(&self, dk: Option<(i64, usize)>, start: f64) -> Vec<(usize, f64, usize)> {
        let x = self.lean_x();
        let Some((day, k)) = dk else { return vec![] };
        let mut wander = self.wander_compute(day, k);
        wander.append(&mut self.wild_compute(day, k));
        wander.append(&mut self.pool_compute(day, k));
        if x < LEAN_OFF {
            return wander;
        }
        let feel = self.station_feel(start).unwrap_or_else(|| self.feel_now());
        let fd = feel_dials(&feel);
        let mut up = [false; LEAN_N];
        let mut val = [0.0; LEAN_N];
        let mut ids = [0usize; LEAN_N];
        for i in 0..LEAN_N {
            let ld = lean_dial(i);
            let id = self.desk.id(ld.key);
            let p = &self.desk.params[id];
            ids[i] = id;
            val[i] = if i < LEAN_FEEL { fd[i] } else { self.centre(id) };
            up[i] = is_up(val[i], p.lo, p.hi)
                && match ld.gate {
                    Some(g) => {
                        let gid = self.desk.id(g);
                        is_up(self.centre(gid), self.desk.params[gid].lo, self.desk.params[gid].hi)
                    }
                    None => true,
                };
        }
        let skip: BTreeSet<usize> = if self.lean.hand_at == Some((day, k)) { self.lean.hand.clone() } else { BTreeSet::new() };
        let dr = lean_draws(day, k);
        let mut out = vec![];
        for feel_class in [true, false] {
            for i in lean_choose(day, k, x, feel_class, &up) {
                if skip.contains(&i) {
                    continue;
                }
                let p = &self.desk.params[ids[i]];
                let v = lean_value(val[i], p.lo, p.hi, x, lean_dial(i).w, dr[i].1, if feel_class { 0.05 } else { 0.001 * (p.hi - p.lo) });
                // (A dial that wanders on this track is the wander's.)
                if (v - val[i]).abs() > 1e-9 && !wander.iter().any(|w| w.0 == ids[i]) {
                    out.push((ids[i], v, i));
                }
            }
        }
        out.append(&mut wander);
        out
    }

    /// The wildcard (`x_wildcard`): the dial is the odds that a riddim has
    /// one guest of `WILD`, and which is the riddim's own number. (The
    /// dial, where it goes, its place after the wander's list.)
    pub fn wild_compute(&self, day: i64, k: usize) -> Vec<(usize, f64, usize)> {
        let x = self.centre_key("x_wildcard");
        if x <= 0.0 {
            return vec![];
        }
        let mut f = Rng::new(seed_mix(seed_mix(day_seed(day), k as f64 + 1.0), 5623.0));
        let (u0, u1) = (f.next(), f.next());
        if u0 >= x {
            return vec![];
        }
        let ok: Vec<usize> = (0..WILD.len())
            .filter(|j| {
                let id = self.desk.id(WILD[*j].1[0].0);
                let p = &self.desk.params[id];
                // (And where most lines have no drums, `x_beatless` at a
                // half or more, none of the three guests that are made of
                // the drums.)
                !is_up(self.centre(id), p.lo, p.hi) && (*j != 8 || self.clip_count("mic") > 0) && (self.centre_key("x_beatless") < 0.5 || ![0, 2, 5].contains(j))
            })
            .collect();
        if ok.is_empty() {
            return vec![];
        }
        let j = ok[((u1 * ok.len() as f64).floor() as usize).min(ok.len() - 1)];
        WILD[j].1.iter().map(|(key, v)| (self.desk.id(key), *v, LEAN_N + WANDER_N + j)).collect()
    }

    /// The pools of a riddim: for each dial of `POOL` with another choice
    /// up, the choice the track drew where it is not the dial's own. (The
    /// dial, the choice, its place after the wildcard's list.)
    pub fn pool_compute(&self, day: i64, k: usize) -> Vec<(usize, f64, usize)> {
        let hand = self.lean.hand_at == Some((day, k));
        let mut out = vec![];
        for (j, (key, alts)) in POOL.iter().enumerate() {
            let at = LEAN_N + WANDER_N + WILD.len() + j;
            let alts: Vec<f64> = alts.iter().map(|a| self.centre_key(a)).filter(|v| *v > 0.0).collect();
            if alts.is_empty() || (hand && self.lean.hand.contains(&at)) {
                continue;
            }
            let u = Rng::new(seed_mix(seed_mix(seed_mix(day_seed(day), k as f64 + 1.0), 49979687.0), j as f64)).next();
            let n = alts.len() + 2;
            let i = ((u * n as f64).floor() as usize).min(n - 1);
            if i >= 2 {
                out.push((self.desk.id(key), alts[i - 2], at));
            }
        }
        out
    }

    /// The wander of a riddim: (the dial, its place for the track, its
    /// place in `WANDER` after the lean's list). Every dial of the list
    /// that is up, with its place where the hand left it when only the
    /// movement is on.
    pub fn wander_compute(&self, day: i64, k: usize) -> Vec<(usize, f64, usize)> {
        let (x, xm) = self.wander_x();
        if x < LEAN_OFF && xm < LEAN_OFF {
            return vec![];
        }
        let hand = self.lean.hand_at == Some((day, k));
        let dr = wander_draws(day, k);
        let mut out = vec![];
        for (j, w) in WANDER.iter().enumerate() {
            let id = self.desk.id(w.key);
            let p = &self.desk.params[id];
            let c = self.centre(id);
            let gate = match w.gate {
                Some(g) => {
                    let gid = self.desk.id(g);
                    is_up(self.centre(gid), self.desk.params[gid].lo, self.desk.params[gid].hi)
                }
                None => true,
            };
            if !is_up(c, p.lo, p.hi) || !gate || (hand && self.lean.hand.contains(&(LEAN_N + j))) {
                continue;
            }
            let v = if !wander_some(day, k, j) {
                p.lo
            } else if x < LEAN_OFF {
                c
            } else {
                wander_place_in(c, p.lo, p.hi, w.floor, w.top, x, dr[j].0)
            };
            out.push((id, v, LEAN_N + j));
        }
        out
    }

    /// The moving dials at this moment of the track (every tick).
    pub fn wander_tick(&mut self) {
        let (_, xm) = self.wander_x();
        let Some((day, k)) = self.lean.cur else { return };
        if xm < LEAN_OFF || !self.seq.running || self.lean.wander.is_empty() {
            return;
        }
        let bar = self.step_at(self.seq_now() - self.seq.riddim_start) / 16.0;
        let list: Vec<(usize, (usize, f64, bool))> = self.lean.wander.iter().map(|(a, b)| (*a, *b)).collect();
        for (id, (j, place, moves)) in list {
            if moves {
                let (lo, hi) = (self.desk.params[id].lo, self.desk.params[id].hi);
                let w = &WANDER[j];
                let v = wander_at_in(place, lo, hi, xm, w.bars, bar, day, k, j, if w.keep { Some((lo + (w.floor * (hi - lo)), lo + (w.top * (hi - lo)))) } else { None }, w.rest);
                self.lean_put(id, v);
            }
        }
    }

    fn lean_put(&mut self, id: usize, v: f64) {
        if self.cond_held().contains(&id) {
            self.cond_rebase(id, v);
        } else {
            // (One on its way back from the conductor is set here now:
            // what was coming would have landed over it.)
            self.cond.restoring.remove(&id);
            if (self.desk.values[id] - v).abs() > 0.000001 {
                self.set(id, v);
            }
        }
    }

    /// The dials of the riddim that is starting: the station's mix
    /// (`station`: it is a riddim starting, and not the lean worked out
    /// again in the middle of one), and over it this riddim's lean
    /// (`lean`: the band is playing).
    pub fn riddim_dials(&mut self, pick: &Pick, lean: bool, station: bool) {
        if station && self.station.on {
            // (The station sets every dial: nothing leans from before.)
            self.lean.map.clear();
            self.lean.wander.clear();
            self.station_apply(pick.start);
        }
        self.lean.cur = if lean { pick.dk } else { None };
        let new = if lean { self.lean_compute(pick.dk, pick.start) } else { vec![] };
        let old: Vec<(usize, f64)> = self.lean.map.iter().map(|(k, v)| (*k, *v)).collect();
        for (id, c) in old {
            if !new.iter().any(|n| n.0 == id) {
                self.lean.map.remove(&id);
                self.lean_put(id, c);
            }
        }
        let mut words = vec![];
        self.lean.wander.clear();
        let wdr = pick.dk.map(|(day, k)| wander_draws(day, k));
        for (id, v, i) in new {
            // (A dial the conductor has borrowed rests where it was told.)
            let c = match self.lean.map.get(&id) {
                Some(c) => *c,
                None if self.cond_held().contains(&id) => self.cond.base.get(&id).copied().unwrap_or(self.desk.values[id]),
                None => self.cond.restoring.get(&id).copied().unwrap_or(self.desk.values[id]),
            };
            self.lean.map.insert(id, c);
            self.lean_put(id, v);
            if i >= LEAN_N + WANDER_N + WILD.len() {
                // (A pool's draw.)
                words.push(pool_word(i - LEAN_N - WANDER_N - WILD.len(), v));
            } else if i >= LEAN_N + WANDER_N {
                // (The wildcard's guest, said once.)
                let name = WILD[i - LEAN_N - WANDER_N].0;
                if !words.contains(&name) {
                    words.push(name);
                }
            } else if i >= LEAN_N {
                let j = i - LEAN_N;
                let moves = wdr.as_ref().is_some_and(|d| d[j].1 < 0.6) && pick.dk.is_some_and(|(day, k)| wander_some(day, k, j));
                self.lean.wander.insert(id, (j, v, moves));
                if (v - c).abs() > 1e-9 {
                    words.push(if v > c { WANDER[j].more } else { WANDER[j].less });
                }
            } else {
                let ld = lean_dial(i);
                words.push(if v > c { ld.more } else { ld.less });
            }
        }
        // (The bass's own wander, from the riddim as it was written.)
        if let (true, Some(_), Some(f)) = (lean, pick.dk, pick.riddim.feel.as_ref()) {
            let base = self.station_feel(pick.start).unwrap_or_else(|| self.feel_now());
            if base.free > 0.0 && f[4] >= base.restless + 0.25 {
                words.push("a freer bass");
            }
            if base.wander >= LEAN_OFF && base.unlock > 0.0 {
                words.push(if f[19] > 0.0 { "the bass unlocks" } else { "the bass stays locked" });
            }
            if base.wander >= LEAN_OFF && base.notes > 0.0 {
                words.push(if f[20] > 0.0 { "extra bass notes" } else { "no extra bass notes" });
            }
        }
        self.lean.text = words.join(", ");
        self.send_cond();
    }

    /// Work the lean out again for the riddim in play: a preset was
    /// loaded, or the dial itself moved.
    pub fn lean_now(&mut self) {
        if self.seq.running {
            let now = self.seq_now();
            let pick = self.schedule(now);
            self.riddim_dials(&pick, true, false);
        } else if !self.lean.map.is_empty() || !self.lean.text.is_empty() {
            self.lean_clear();
        }
    }

    /// Every dial back where the hand left it.
    pub fn lean_clear(&mut self) {
        let old: Vec<(usize, f64)> = self.lean.map.iter().map(|(k, v)| (*k, *v)).collect();
        self.lean.map.clear();
        self.lean.wander.clear();
        for (id, c) in old {
            self.lean_put(id, c);
        }
        self.lean.cur = None;
        self.lean.text.clear();
        self.send_cond();
    }

    /// The dials were all set from a preset or the saved tuning: nothing
    /// leans, nothing is a hand's, and the lean is worked out afresh.
    pub fn lean_forget(&mut self) {
        self.lean.map.clear();
        self.lean.wander.clear();
        self.lean.hand.clear();
        self.lean.hand_at = None;
        self.lean.dirty = true;
    }
}
