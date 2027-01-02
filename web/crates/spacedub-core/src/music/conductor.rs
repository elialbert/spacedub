//! The conductor: plays the desk. It does not write notes. A port of
//! `engine/conductor.scd`.
//!
//! When a riddim starts the conductor writes the whole script for it: a
//! list of gestures, each with a start and an end in sixteenths. The script
//! comes from the riddim's seed through random generators of its own, so
//! the same riddim always gets the same script. What the desk should be
//! doing at any step is then a function of the script and the step.
//!
//! A control touched by hand belongs to the hand until it is given back.

use crate::controller::{jnum, jstr, Action, Controller};
use crate::events::{BAND, FX};
use crate::music::riddim::{width, Pattern, Riddim};
use crate::prng::{self, clip, ix, lerp, round_to, sc_float, Rng};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GType {
    Arrive,
    Mute,
    Throw,
    Set,
    Strike,
    Runaway,
    Smear,
    Sweep,
    StripSweep,
    Swell,
    Recede,
    Ghost,
    Brake,
    Freeze,
    AuxCatch,
    CatchCut,
    Reveal,
    Mic,
    News,
    Wash,
    Airlock,
    Breakdown,
    Peak,
    /// Story 2.0 (MORE_CREATIVE_SOUNDS.md, batch 5): the dry sound of some
    /// strips down (`val` is the shape), and the drums flipped (`val` is
    /// the mode).
    Ride,
    Flip,
    /// A relay's part that always plays waits here (`x_relay_wide`; `val`
    /// 1 the acid line, 2 the vocoder as an instrument).
    Hold,
    /// Mix (`x_mix`): the way out of a track into the next with the band
    /// going, and the way in from the one before. `val` is the kind
    /// (`Mix` in riddim.rs).
    MixOut,
    MixIn,
}
impl GType {
    pub fn name(self) -> &'static str {
        match self {
            GType::Arrive => "arrive",
            GType::Mute => "mute",
            GType::Throw => "throw",
            GType::Set => "set",
            GType::Strike => "strike",
            GType::Runaway => "runaway",
            GType::Smear => "smear",
            GType::Sweep => "sweep",
            GType::StripSweep => "stripsweep",
            GType::Swell => "swell",
            GType::Recede => "recede",
            GType::Ghost => "ghost",
            GType::Brake => "brake",
            GType::Freeze => "freeze",
            GType::AuxCatch => "auxcatch",
            GType::CatchCut => "catchcut",
            GType::Reveal => "reveal",
            GType::Mic => "mic",
            GType::News => "news",
            GType::Wash => "wash",
            GType::Airlock => "airlock",
            GType::Breakdown => "breakdown",
            GType::Peak => "peak",
            GType::Ride => "ride",
            GType::Flip => "flip",
            GType::Hold => "hold",
            GType::MixOut => "mixout",
            GType::MixIn => "mixin",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Gesture {
    pub id: usize,
    pub typ: GType,
    pub name: String,
    pub key: Option<String>,
    pub voice: Option<&'static str>,
    pub voices: Vec<&'static str>,
    pub from: i64,
    pub to: i64,
    pub val: f64,
    pub factor: Option<f64>,
    pub top: Option<f64>,
    pub bend: Option<f64>,
    pub depth: f64,
    pub a: Option<f64>,
    pub b: Option<f64>,
    /// A breakdown's: where its build begins, and which of the three it is.
    pub build_from: Option<i64>,
    pub flavor: usize,
    /// A spoken line that was moved into a breakdown.
    pub in_break: bool,
}

fn gesture(typ: GType, name: &str, from: i64, to: i64) -> Gesture {
    Gesture { id: 0, typ, name: name.to_string(), key: None, voice: None, voices: vec![], from, to, val: 0.0, factor: None, top: None, bend: None, depth: 0.0, a: None, b: None, build_from: None, flavor: 0, in_break: false }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vars {
    pub night: f64,
    pub d: f64,
    pub w: f64,
    pub t: f64,
    pub version: usize,
}

pub struct CondState {
    pub script: Rc<Vec<Gesture>>,
    pub script_key: Option<Vec<f64>>,
    pub applied: HashMap<usize, f64>,
    pub overrides: BTreeSet<usize>,
    pub owned: BTreeSet<usize>,
    pub epoch: u64,
    pub last_vars: Vars,
    pub last_active: Vec<String>,
    /// Controls that are the hand's and that the conductor borrows for a
    /// while: what each was when it was taken.
    pub base: BTreeMap<usize, f64>,
    /// A control on its way back to the hand's value.
    pub restoring: BTreeMap<usize, f64>,
    /// The lean from outside, as it stood when the script was written.
    pub lean_snap: (f64, f64, f64),
    /// The tease (`x_mix_tease`): the track after the one the script is
    /// of, where its hook is heard before the line. See `tease_into`.
    pub tease_next: Option<Rc<Riddim>>,
    /// Lose the gestures the SuperCollider conductor loses (`make_script`).
    pub sc_array_quirk: bool,
    /// The builds asked for by hand ("Build & drop now").
    pub manual_builds: Vec<ManualBuild>,
}

/// A build asked for by hand: four bars from a bar line. `demo` is that
/// every build dial was at rest when it was asked for.
#[derive(Clone, Copy, Debug)]
pub struct ManualBuild {
    pub from: i64,
    pub to: i64,
    pub demo: bool,
}

/// Where a step stands in a build: see `build_info`.
#[derive(Clone, Debug, Default)]
pub struct BuildInfo {
    pub active: bool,
    pub in_break: bool,
    pub in_build: bool,
    pub in_gap: bool,
    pub in_peak: bool,
    pub break_prog: f64,
    pub build_prog: f64,
    pub build_bars: i64,
    pub build_step: i64,
    pub gap_steps: i64,
    pub gap_step: i64,
    /// 0 none, 1 a vocal chop, 2 a clap, 3 a chord, 4 a spoken line or a
    /// recording.
    pub cue_kind: u8,
    pub drop_now: bool,
    /// 4 or 8 on the step a riser of that many bars begins, else 0.
    pub riser_start: i64,
    /// A breakdown or a build asked for by hand: it has the band to itself.
    pub is_floor: bool,
    pub manual: bool,
    pub voices: Vec<&'static str>,
    pub flavor: usize,
    pub since_drop: i64,
    /// The target's one number, of which its choices are made.
    pub hb: f64,
    /// The build dials as this build plays them: snare build, filter
    /// build, pitched riser, the breath, drop impact.
    pub xs: f64,
    pub xf: f64,
    pub xp: f64,
    pub xg: f64,
    pub xi: f64,
    /// The dub hand on the builds (`x_dub_build`).
    pub xd: f64,
    /// The last beat before the breath (or before the drop, where there
    /// is no breath), on a target whose last hits the dub hand throws
    /// into the echo; and whether the snare goes to the spring as well.
    pub in_throw: bool,
    pub throw_spring: bool,
    /// The track's main drop (`track_form`), or one asked for by hand.
    pub main: bool,
    /// A lesser build made a small one (`x_once`).
    pub small: bool,
}

/// A target as the visualizer's score has it: see `viz_builds`.
#[derive(Clone, Debug, PartialEq)]
pub struct VizBuild {
    pub from: i64,
    pub build_from: i64,
    pub to: i64,
    pub peak_to: i64,
    /// The breath: 0, 2, 4 or 8 steps before `to`.
    pub gap: i64,
    pub flavor: usize,
    pub main: bool,
    pub small: bool,
    pub manual: bool,
    pub intro: bool,
    /// Its peak is one that drew half-time (`x_half_drop`).
    pub half: bool,
    /// The steps the band stays out after `to` (a fakeout), or 0.
    pub fake: i64,
}

/// Where a bar stands in the track's story (the Story dials): see
/// `story_at`.
#[derive(Clone, Debug, Default)]
pub struct Story {
    /// Any Story dial is up.
    pub on: bool,
    /// The step the band is back on at the main drop.
    pub main_to: Option<i64>,
    /// Switch-up: the chapter whose second phrase the bass plays here.
    pub switch: Option<usize>,
    /// Triplet drop: this bar is in triplets, and it is the drop's own bar.
    pub trip: bool,
    pub trip_first: bool,
    pub intro: bool,
    pub outro: bool,
    /// The bass on the echo's rhythm (`x_echo_bass`): the bar the drop it
    /// came back from fell on.
    pub echo_bass: Option<i64>,
    /// Half-time drops (`x_half_drop`): this bar is in a peak that drew it.
    pub half: bool,
}
/// A change of key (`key_walk`): the step it fell on, the key before and
/// after, and who led it: 0 a drop, 1 the tape brake, 2 the held chord.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyChange {
    pub to: i64,
    pub was: i32,
    pub key: i32,
    pub by: u8,
}
/// The brake's move down (`x_brake_key`), where the sub allows it: down
/// where the new root is at or over the lowest note; otherwise the same an
/// octave up, where that is at or under B1 (35); otherwise none.
pub fn key_fit_down(root: i32, low: i32, i: usize) -> Option<i32> {
    let sm = [2, 3, 5][i];
    if (root - sm) >= low {
        Some(-sm)
    } else if (root - sm + 12) <= 35 {
        Some(12 - sm)
    } else {
        None
    }
}
impl BuildInfo {
    /// The strip of the one sound in the breath.
    pub fn cue_strip(&self) -> Option<&'static str> {
        match self.cue_kind {
            1 => Some("melodica"),
            2 => Some("snare"),
            3 => Some("stab"),
            _ => None,
        }
    }
    /// What the build says of a strip's cut at this step: true, false, or
    /// None where it has nothing to say and the script decides. In the
    /// breath everything is cut but the strip of the one sound in it. In
    /// the build the snare is open, for the roll. And a breakdown or a
    /// build asked for by hand has the whole band to itself: its floor is
    /// cut and nothing else is.
    pub fn mute(&self, vc: &str) -> Option<bool> {
        if self.in_gap {
            Some(Some(vc) != self.cue_strip())
        } else if self.in_build && vc == "snare" && (self.xs > 0.0 || self.is_floor) {
            Some(false)
        } else if self.in_break && self.is_floor {
            Some(self.voices.iter().any(|v| *v == vc))
        } else if self.in_peak && self.manual {
            // (The eight bars after a drop asked for by hand are at full:
            // a dub drop of the script's that falls there is not played.)
            Some(false)
        } else {
            None
        }
    }
}

struct Target {
    from: i64,
    to: i64,
    build_from: i64,
    peak_to: i64,
    is_floor: bool,
    manual: bool,
    demo: bool,
    voices: Vec<&'static str>,
    flavor: usize,
    intro: bool,
    /// The build out of a track into the next, or the drop a track
    /// begins on (`x_mix`): never the track's main drop, always a full
    /// build.
    mix: bool,
}

/// The visitors that play notes: out where a mix has nothing pitched.
const PITCHED: [&str; 5] = ["melodica", "sigh", "siren", "horn", "drone"];
const MIX_NAMES: [&str; 5] = ["", "drum bridge", "build and drop", "echo over the beat", "stop and jump"];

/// The visitors whose first hook of the next track a drum bridge can
/// tease (`x_mix_tease`): the ones that play a tune of the track's own.
const TEASED: [&str; 3] = ["melodica", "horn", "sigh"];

/// Where the tease begins in a way out: its last four bars, or its last
/// half where it has fewer than eight.
pub fn tease_from(g: &Gesture) -> i64 {
    g.to - ((g.to - g.from).div_euclid(32).clamp(1, 4) * 16)
}

/// Whether a mix's gesture has a strip cut at step n (`x_mix`).
///   The drum bridge: on the way out the bass is gone at once and the
/// chords after two bars (they are thrown into the echo for those two),
/// so that the last bars are the drums and the hand drums alone, in no
/// key; on the way in the drums are there from the one, the chords from
/// half way and the bass at the end.
///   The echo over the beat: on the way out the bass leaves half way and
/// the chords at three quarters, into an echo that is held; on the way in
/// nothing pitched plays until the echo has been let down.
///   The stop and jump: the last half bar is silence with the echo
/// ringing in it.
///   (Build and drop is a build: `build_info` has its cuts.)
///   (The tease, `x_mix_tease`: in the bridge's last bars the strip of
/// the next track's hook is let through.)
fn mix_mute(g: &Gesture, voice: &str, n: i64) -> bool {
    let x = (n - g.from) as f64 / ((g.to - g.from).max(1)) as f64;
    let bass = BASSES.contains(&voice);
    let tune = CHORDS.contains(&voice) || PITCHED.contains(&voice);
    let teased = g.voice == Some(voice) && n >= tease_from(g);
    match (g.typ, g.val as u8) {
        (GType::MixOut, 1) => bass || (PITCHED.contains(&voice) && !teased) || (CHORDS.contains(&voice) && (n - g.from) >= 32),
        (GType::MixOut, 3) => (bass && x >= 0.5) || (tune && x >= 0.75),
        (GType::MixOut, 4) => (g.to - n) <= 8,
        (GType::MixIn, 1) => bass || (tune && x < 0.5),
        (GType::MixIn, 3) => bass || tune,
        _ => false,
    }
}

/// The track's main drop, of its targets: the step the band is back on.
/// With breakdowns it is the last one that still has 24 bars of track
/// after it, or the last. Without, the longest dub drop a build leads out
/// of, and of equals the one nearest three fifths of the way through. The
/// intro is never it. With Arc at a half or more (`arc`) it is the dub
/// drop nearest three fifths of the way whatever its length: the one the
/// Arc pass of the script chose by the same rule, lengthened where it
/// could, and cleared the bars before. (The longest was once taken here
/// too, and a long sub-out early in the track then had the riser and the
/// new bass while Arc pointed at another drop.)
fn main_of(ts: &[Target], life: i64, arc: bool) -> Option<i64> {
    let bds: Vec<&Target> = ts.iter().filter(|c| c.is_floor && !c.manual).collect();
    if !bds.is_empty() {
        let mut tos: Vec<i64> = bds.iter().map(|c| c.to).collect();
        tos.sort();
        return tos.iter().rev().find(|to| (**to + 384) <= life).or(tos.last()).copied();
    }
    let aim = (life as f64 * 0.6).floor() as i64;
    let mut best: Option<&Target> = None;
    for c in ts.iter().filter(|c| !c.manual && !c.intro) {
        let better = match best {
            None => true,
            Some(b) if arc => (c.to - aim).abs() < (b.to - aim).abs(),
            Some(b) => {
                let (lc, lb) = (c.to - c.from, b.to - b.from);
                lc > lb || (lc == lb && ((c.to - aim).abs() < (b.to - aim).abs() || ((c.to - aim).abs() == (b.to - aim).abs() && c.to < b.to)))
            }
        };
        if better {
            best = Some(c);
        }
    }
    best.map(|c| c.to)
}

/// Remove the drops (`mute` gestures) that `pred` picks, and what the
/// script hung on each: the clean return of a sub, the strike on its
/// return, the siren, the brake and its feed, the catch, the freeze, the
/// drone and the hand drums over it, and a sweep or a runaway moved onto
/// its return.
fn remove_drops(out: &mut Vec<Gesture>, pred: &dyn Fn(&Gesture) -> bool) {
    let gone: Vec<(i64, i64)> = out.iter().filter(|g| g.typ == GType::Mute && g.name != "clearsub" && pred(g)).map(|g| (g.from, g.to)).collect();
    if gone.is_empty() {
        return;
    }
    out.retain(|g| {
        !gone.iter().any(|&(from, to)| match g.typ {
            GType::Mute => (g.from == from && g.to == to && g.name != "clearsub") || (g.name == "clearsub" && g.from == to),
            GType::Strike | GType::CatchCut => g.from == to,
            GType::Brake | GType::AuxCatch | GType::Freeze => g.to == to,
            GType::Sweep | GType::Runaway => g.to == to && g.name.ends_with("into the return"),
            GType::Throw => g.name == "brake feed" && g.to == (to - 12),
            GType::Reveal => (g.name == "siren" && g.to == to) || ((g.name == "drone" || g.name == "hand drums") && g.from == from && g.to <= to),
            _ => false,
        })
    });
}

const FLOOR: [&str; 4] = ["kick", "bass", "growl", "mid"];

/// Key change (`x_key`): the semitones a move takes a root by, where the
/// sub allows it. Move 0 is a tone, 1 a minor third, 2 a fourth. Up where
/// the new root is at or under B1 (35); otherwise the same an octave
/// down, where that is at or over the lowest note; otherwise none.
pub fn key_fit(root: i32, low: i32, i: usize) -> Option<i32> {
    let sm = [2, 3, 5][i];
    if (root + sm) <= 35 {
        Some(sm)
    } else if (root + sm - 12) >= low {
        Some(sm - 12)
    } else {
        None
    }
}

/// Where a riddim's wash begins, in sixteenths: nothing of a build happens
/// from there on.
pub fn life_end(r: &Riddim) -> i64 {
    let total = r.bars - r.airlock;
    // (Or the way out into the next track, `x_mix`, where the wash was.)
    (total - r.mix_out.map_or(8, |m| m.bars).min(total.div_euclid(4))) * 16
}
impl Default for CondState {
    fn default() -> Self {
        CondState {
            script: Rc::new(vec![]),
            script_key: None,
            applied: HashMap::new(),
            overrides: BTreeSet::new(),
            owned: BTreeSet::new(),
            epoch: 0,
            last_vars: Vars { night: 0.0, d: 0.5, w: 0.5, t: 0.5, version: 0 },
            last_active: vec![],
            base: BTreeMap::new(),
            restoring: BTreeMap::new(),
            lean_snap: (0.0, 0.0, 0.0),
            tease_next: None,
            sc_array_quirk: SC_ARRAY_QUIRK,
            manual_builds: vec![],
        }
    }
}

/// What the sequencer tells the conductor.
pub enum Hook {
    Start,
    Stop,
    Step(i64),
}

/// conductor.scd once lost gestures: in sclang, `reject` on a List answers
/// an Array with room for as many items as the List had, rounded up to a
/// power of two, and adding to a full Array without keeping the answer
/// adds nothing. With "Gestures cause each other" on, whatever a long
/// script added after that point was dropped: ghosts, sweeps, visitors,
/// and now and then the wash and the airlock. Fixed there on 2026-12-26.
/// `true` here writes scripts as that engine wrote them before the fix,
/// for comparing with an old dump or an old mark (`spacedub-cli lost`).
pub const SC_ARRAY_QUIRK: bool = false;

// key, dry, wet (dB), by wetness
const SEND_KEYS: [(&str, f64, f64); 10] = [
    ("snare.send_echo", -40.0, -18.0),
    ("stab.send_echo", -34.0, -14.0),
    ("skank.send_spring", -40.0, -18.0),
    ("organ.send_chamber", -40.0, -20.0),
    ("hat.send_spring", -50.0, -28.0),
    ("stab.send_chamber", -44.0, -24.0),
    ("echo.send_spring", -46.0, -24.0),
    ("echo.send_chamber", -40.0, -20.0),
    ("growl.send_chamber", -40.0, -22.0),
    ("mid.send_echo", -32.0, -16.0),
];
/// How far ahead of its step a cut on the bass, its character, the second
/// bass or the kick is opened.
const UNMUTE_EARLY: f64 = 0.02;
/// How far ahead of its step the whole mix's high-pass lets go: the
/// time the desk's filter takes to come down.
const SWEEP_EARLY: f64 = 0.08;
const THROW_VOICES: [&str; 7] = ["snare", "stab", "skank", "hat", "growl", "kick", "mid"];
const CHORDS: [&str; 3] = ["stab", "skank", "organ"];
/// More of the desk under "Effects change colour" (`x_fx_colour`,
/// 2026-12-29): the dials of sound that wander with it where a hand has
/// them up, each with the channel of its own slow noise and the name its
/// swell is given. None of them writes a note.
pub const WANDER: [(&str, f64, Option<&str>); 9] = [
    ("x_phase_hat", 11.0, Some("hat phaser")),
    ("x_phase_chords", 12.0, Some("chords phaser")),
    ("x_phase_echo", 13.0, Some("echo phaser")),
    ("x_tunnel", 14.0, Some("tunnel")),
    ("x_cloud", 15.0, Some("cloud")),
    ("x_ring", 16.0, Some("ring")),
    ("x_chorus", 17.0, Some("chorus")),
    ("echo.head2", 18.0, Some("second head")),
    ("x_phase_fb", 19.0, None),
];
const DRUMS: [&str; 3] = ["kick", "snare", "hat"];
const BASSES: [&str; 3] = ["bass", "growl", "mid"];

/// Smooth noise over the bars: a random value every 16 bars, eased
/// between. `chan` picks which of the slow variables.
fn noise(seed: f64, chan: f64, bar: i64) -> f64 {
    let k = bar.div_euclid(16) as f64;
    let mut x = bar.rem_euclid(16) as f64 / 16.0;
    let u = |i: f64| prng::first((seed * 31.0) + (chan * 1009.0) + (i * 7919.0));
    let a = u(k);
    let b = u(k + 1.0);
    x = x * x * (3.0 - (2.0 * x));
    a + ((b - a) * x)
}

fn stp(bar: i64, step: i64) -> i64 {
    (bar * 16) + step
}

/// The step in a bar where a voice's main hit falls, for throws.
fn hit_step(r: &Riddim, voice: &str, bar: i64) -> Option<i64> {
    let pat = r.pattern(voice)?;
    if pat.is_empty() {
        return None;
    }
    let evs = &pat[bar.rem_euclid(pat.len() as i64) as usize];
    if evs.is_empty() {
        return None;
    }
    // The loudest event; the first of them if there are several.
    let mut best = &evs[0];
    for e in evs {
        if e[1] > best[1] {
            best = e;
        }
    }
    Some(best[0] as i64)
}

/// The step in a bar where the second bass first plays, or None when the
/// plan has none there.
fn mid_hit(r: &Riddim, bar: i64) -> Option<i64> {
    let blk = r.block_at(bar)?;
    if !blk.mid {
        return None;
    }
    let pat = r.mid_phrases[blk.bass].as_ref()?;
    if pat.is_empty() {
        return None;
    }
    let evs = &pat[bar.rem_euclid(pat.len() as i64) as usize];
    evs.first().map(|e| e[0] as i64)
}

impl Controller {
    pub(crate) fn auto(&self) -> bool {
        self.get("cond_auto") > 0.5
    }

    /// The slow variables at a bar of a riddim that started at `start`.
    pub fn vars_at(&self, r: &Riddim, start: f64, bar: i64) -> Vars {
        let total = r.bars - r.airlock;
        let version = ((bar * 3).div_euclid(total.max(1))).clamp(0, 2) as usize;
        let hour = (start + (bar as f64 * 240.0 / r.bpm) + self.tz).rem_euclid(86400.0) / 3600.0;
        // 1 in the small hours, 0 in the afternoon.
        let night = ((hour - 3.0) * std::f64::consts::TAU / 24.0).cos() * 0.5 + 0.5;
        let seed = r.script_seed();
        // How far apart the riddim's three thirds are.
        let vx = 1.0 + (1.5 * self.get("x_versions"));
        let (ld, lw, lt) = self.cond.lean_snap;
        // Arc (`x_arc`): the tension climbs over the bars before the place
        // the main drop is put (three fifths of the way through), and is
        // let go after it.
        let x_arc = self.get("x_arc");
        let arc_t = if x_arc > 0.0 {
            let ws = total - 8.min(total.div_euclid(4));
            let q = crate::prng::round1((ws as f64 * 0.6) / 16.0) as i64 * 16;
            if bar < q {
                0.3 * x_arc * clip((bar - (q - 32)) as f64 / 24.0, 0.0, 1.0)
            } else {
                -0.2 * x_arc * (1.0 - clip((bar - q) as f64 / 16.0, 0.0, 1.0))
            }
        } else {
            0.0
        };
        Vars {
            night,
            // The Sparser dial also keeps more of the band out.
            d: clip(
                lerp(0.68, 0.45, night) - (0.22 * self.get("feel_sparse")) + ([0.08, -0.05, -0.15][version] * vx) + ((noise(seed, 1.0, bar) - 0.5) * 0.4) + self.get("cond_density") + ld,
                0.0,
                1.0,
            ),
            w: clip(lerp(0.4, 0.55, night) + ([0.0, 0.08, 0.18][version] * vx) + ((noise(seed, 2.0, bar) - 0.5) * 0.4) + self.get("cond_wetness") + lw, 0.0, 1.0),
            t: clip(0.4 + ([0.0, 0.05, 0.12][version] * vx) + ((noise(seed, 3.0, bar) - 0.5) * 0.6) + self.get("cond_tension") + lt + arc_t, 0.0, 1.0),
            version,
        }
    }

    /// The whole script of a riddim that started at `start`.
    pub fn make_script(&self, r: &Riddim, start: f64) -> Vec<Gesture> {
        let s_seed = r.script_seed();
        let mut out: Vec<Gesture> = Vec::new();
        let mut rnd = Rng::new((s_seed * 7.0) + 101.0);
        let total = r.bars - r.airlock;
        // (Mix, `x_mix`: the bars of the way out are where the wash was,
        // and the script keeps out of them as it kept out of the wash.)
        let wash_bars = match r.mix_out {
            Some(m) => m.bars.min(total.div_euclid(4)),
            None => 8.min(total.div_euclid(4)),
        };
        let wash_start = total - wash_bars;
        let mut drop_end: i64 = 0;
        let (mut cool_strike, mut cool_runaway, mut cool_smear, mut cool_sweep) = (0i64, 0i64, 0i64, 0i64);
        // For choices added later: generators of their own, so the older
        // gestures stay where they were.
        let mut rnd3 = Rng::new((s_seed * 13.0) + 707.0);
        let mut r_kick = Rng::new((s_seed * 17.0) + 911.0);
        let mut r_sweep = Rng::new((s_seed * 19.0) + 1213.0);
        let mut r_recede = Rng::new((s_seed * 23.0) + 1517.0);
        let mut r_causal = Rng::new((s_seed * 29.0) + 1811.0);
        let x_bass = self.get("x_bass_throw");
        let x_kick = self.get("x_kick_throw");
        let x_sweep = self.get("x_strip_sweep");
        let x_recede = self.get("x_recede");
        // Sitting out (`x_sit_out`): a layer leaves and comes back. A
        // generator of its own: three numbers a phrase.
        let mut r_sit = Rng::new((s_seed * 59.0) + 5003.0);
        let x_sit = self.get("x_sit_out");
        let mut cool_sit = 0i64;
        let x_causal = self.get("x_causal") > 0.5;
        let x_news = self.get("x_news_drops") > 0.5;
        let (mut cool_strip, mut cool_recede) = (0i64, 0i64);
        // The second batch: the visitors' reveals and the tape brake,
        // collected apart and added at the end.
        let mut r_visit = Rng::new((s_seed * 31.0) + 2111.0);
        let mut r_brake = Rng::new((s_seed * 37.0) + 2417.0);
        let mut vis: Vec<Gesture> = Vec::new();
        let x_mel = self.get("x_melodica");
        let x_perc = self.get("x_perc");
        let x_sigh = self.get("x_sigh");
        let x_siren = self.get("x_siren");
        let x_brake = self.get("x_brake");
        let x_ver = self.get("x_versions");
        let (mut cool_mel, mut cool_perc, mut cool_sigh) = (0i64, 0i64, 0i64);
        // The third batch: the horn, which answers the melodica.
        let mut r_horn = Rng::new((s_seed * 41.0) + 2713.0);
        let x_horn = self.get("x_horn");
        // The horn alone (`x_horn_alone`): where there is no melodica the
        // horn has the hooks to itself, as often as this.
        let x_horn_alone = self.get("x_horn_alone");
        // The contemporary batch. The cloud is frozen over some of the
        // long drops: one number a drop.
        let mut r_freeze = Rng::new((s_seed * 43.0) + 3011.0);
        let x_freeze = self.get("x_freeze");
        // The drone, a sixth visitor: two numbers a phrase and one a drop.
        let mut r_drone = Rng::new((s_seed * 47.0) + 3313.0);
        let x_drone = self.get("x_drone");
        let mut cool_drone = 0i64;
        // The voice as an instrument (`x_mic_inst`), a seventh visitor with
        // a generator of its own: two numbers a phrase and one a drop.
        let mut r_voice = Rng::new((s_seed * 53.0) + 4409.0);
        let x_voice = self.get("x_mic_inst");
        let mut cool_voice = 0i64;
        // Crisp bass returns (`x_tight_drops`, also on in four-on-the-floor and dancehall).
        let x_tight = self.get("x_tight_drops") > 0.5 || self.get("x_four_floor") > 0.5 || self.get("x_dancehall") > 0.5;
        // (The MC's fast cadence by itself, `x_mc_fast`: from half way the
        // lines come as close together as under the dembow.)
        let x_dh = self.get("x_dancehall") > 0.5 || self.get("x_mc_fast") >= 0.5;
        // Drops on the phrase: see the arrangement, below.
        let x_phrase = x_tight || self.get("x_break") > 0.0;
        let mut bar0: i64 = 0;
        let mut cap = usize::MAX;

        fn pick<T: Copy>(rnd: &mut Rng, list: &[T]) -> T {
            list[ix(rnd.next(), list.len())]
        }
        // What is really played in a bar, as the sequencer will have it:
        // a throw is aimed at a note that sounds. The plan has voices
        // sitting blocks out, the bass plays its block's phrase and not
        // always the downbeat, and in triplet bars the bass and the hat
        // play a third and two thirds of the way through each beat.
        let x_trip = self.get("x_triplets");
        let x_hc = self.get("x_house_chords");
        let x_busy = self.get("x_riff_busy");
        let riff_ix = if self.get("x_rave") > 0.5 { 6 + ((crate::music::seq::hash(r.seed, 0.0, 257.0) * 2.0).floor() as usize).min(1) } else { (((x_busy * 4.0) + (crate::music::seq::hash(r.seed, 0.0, 257.0) * 2.0)).floor() as i64).clamp(0, 5) as usize };
        let in_trip = |bar: i64| x_trip > 0.0 && (x_trip >= 0.99 || crate::music::seq::hash(r.seed, bar.div_euclid(4) as f64, 211.0) < (x_trip * 0.85));
        let sitting = |voice: &str, bar: i64| r.block_at(bar).map(|b| b.off.iter().any(|o| *o == voice)).unwrap_or(false);
        let bass_hit = |bar: i64| -> Option<i64> {
            if in_trip(bar) {
                return Some(1);
            }
            let pat = match r.block_at(bar) {
                Some(b) if !r.bass_phrases.is_empty() => r.bass_phrases.get(b.bass),
                _ => Some(&r.bass),
            }?;
            if pat.is_empty() {
                return None;
            }
            pat[bar.rem_euclid(pat.len() as i64) as usize].first().map(|e| e[0] as i64)
        };
        // (Under the break, `x_break`, the kick, the snare and the hat that
        // sound are the break's: the loudest of that voice in the bar, as
        // `break_bar` has it after the chop.)
        let x_break = self.get("x_break");
        let brk_double = self.get("x_break_double") > 0.5;
        let brk_kind = crate::music::seq::break_kind(r.seed, self.get("x_break_kind"), self.get("x_break_set") > 0.5);
        let brk_chop = self.get("x_break_chop");
        let break_hit = |voice: &str, bar: i64| -> Option<i64> {
            let (lo, hi) = match voice {
                "kick" => (0.0, 0.0),
                "snare" => (1.0, 1.0),
                _ => (3.0, 5.0),
            };
            let (cycle, from) = if brk_double { (bar, 0.0) } else { (bar.div_euclid(2), (bar.rem_euclid(2) * 16) as f64) };
            let to = if brk_double { 32.0 } else { from + 16.0 };
            let mut best: Option<[f64; 5]> = None;
            for e in crate::music::seq::break_bar(r.seed, cycle, brk_kind, x_break, brk_chop, 0) {
                if e[1] >= lo && e[1] <= hi && e[0] >= from && e[0] < to && best.map(|b| e[2] > b[2]).unwrap_or(true) {
                    best = Some(e);
                }
            }
            best.map(|b| if brk_double { (b[0] / 2.0).floor() as i64 } else { (b[0].floor() as i64).rem_euclid(16) })
        };
        let real_hit = |voice: &str, bar: i64| -> Option<i64> {
            if sitting(voice, bar) {
                None
            } else if x_break > 0.0 && ["kick", "snare", "hat"].contains(&voice) {
                if r.pattern(voice).map(|p| !p.is_empty()).unwrap_or(false) { break_hit(voice, bar) } else { None }
            } else if voice == "hat" && in_trip(bar) && r.pattern("hat").map(|p| !p.is_empty()).unwrap_or(false) {
                Some(1)
            } else if voice == "stab" && x_hc > 0.0 {
                let mut best: Option<[f64; 4]> = None;
                let half = bar.rem_euclid(2);
                for &e in crate::music::seq::HOUSE_RIFFS[riff_ix] {
                    if (e[0] as i64).div_euclid(16) == half && e[2] >= (1.0 - x_hc) {
                        if best.map(|b| e[2] > b[2]).unwrap_or(true) {
                            best = Some(e);
                        }
                    }
                }
                best.map(|b| (b[0] as i64).rem_euclid(16))
            } else {
                hit_step(r, voice, bar)
            }
        };

        // Arrive: the echo of the riddim before is still turning.
        // (Not after a mix: there was no airlock, and the way in is its own.)
        if r.mix_in.is_none() {
            out.push(gesture(GType::Arrive, "arrive", 0, stp(4.min(wash_start), 0)));
        }

        while bar0 < wash_start {
            let v = self.vars_at(r, start, bar0);

            // Arrangement: take part of the band away, and bring it back.
            if bar0 >= drop_end && bar0 > 0 {
                let full_bars = bar0 - drop_end;
                let max_full = 8.0 + (24.0 * v.d);
                let want = full_bars >= 4 && (rnd.next() < (0.2 + (0.5 * (1.0 - v.d))) || full_bars as f64 >= max_full);
                if want {
                    let typ = pick(&mut rnd, &["bassdrop", "subout", "subout", "drumsonly", "bassroom", "chordsout", "chordsout", "drumsbass"]);
                    let mut len: i64 = pick(&mut rnd, &[2, 4, 4, 8]);
                    let mut from = bar0;
                    if len == 2 {
                        from = bar0 + 2;
                    }
                    if typ == "bassroom" {
                        len = len.max(4);
                        from = bar0;
                    }
                    // Sub out: the fundamental goes and its character stays.
                    // With crisp bass returns, quantize to 4 or 8 bars so the
                    // bass always lands squarely on a phrase downbeat.
                    if typ == "subout" {
                        from = bar0;
                        len = if x_tight { pick(&mut rnd, &[4, 4, 4, 8, 8]) } else { pick(&mut rnd, &[5, 6, 6, 9, 10]) };
                    }
                    // On the phrase: where the returns are crisp or the
                    // break plays (the dance presets), a drop of four bars
                    // or more that takes the bass or the drums away comes
                    // back on an eight-bar line, which is where the plan's
                    // blocks change. From a line it is eight bars long;
                    // from the middle of a block four, or twelve where
                    // nine or ten were drawn. No number is drawn for it.
                    if x_phrase && len >= 4 && ["bassdrop", "bassroom", "drumsonly", "subout"].contains(&typ) {
                        len = if from.rem_euclid(8) == 0 { 8 } else if len >= 9 { 12 } else { 4 };
                    }
                    let who: Vec<&'static str> = match typ {
                        "bassdrop" => BASSES.to_vec(),
                        "subout" => vec!["bass"],
                        "drumsonly" => [&BASSES[..], &CHORDS[..]].concat(),
                        "bassroom" => {
                            let extra: &[&'static str] = match ix(rnd.next(), 3) {
                                0 => &[],
                                1 => &CHORDS,
                                _ => &["organ"],
                            };
                            [&DRUMS[..], extra].concat()
                        }
                        "chordsout" => CHORDS.to_vec(),
                        _ => [&CHORDS[..], &["hat"]].concat(),
                    };
                    drop_end = (from + len).min(wash_start);
                    let mut g = gesture(GType::Mute, typ, stp(from, 0), stp(drop_end, 0));
                    g.voices = who;
                    out.push(g);
                    // And it comes back alone and clean (skipped with crisp
                    // returns so body and growl slam back at full punch).
                    if typ == "subout" && !x_tight && (drop_end + 2) <= wash_start {
                        let mut g = gesture(GType::Mute, "clearsub", stp(drop_end, 0), stp(drop_end + 2, 0));
                        g.voices = vec!["growl", "mid"];
                        out.push(g);
                    }
                    // The payoff: mark the return.
                    if rnd.next() < 0.45 && drop_end < wash_start {
                        out.push(gesture(GType::Strike, "strike", stp(drop_end, 0), stp(drop_end, 1)));
                        cool_strike = drop_end + 8;
                    }
                }
            }

            // Throws: open a send for one hit.
            for _ in 0..2 {
                let to_bass = rnd3.next() < x_bass;
                let k1 = r_kick.next();
                let k2 = r_kick.next();
                if rnd.next() < (0.2 + (0.5 * v.w)) {
                    let mut voice: &'static str = pick(&mut rnd, &["snare", "snare", "stab", "stab", "skank", "hat"]);
                    let bar = bar0 + ((rnd.next() * 4.0).floor() as i64).min(3);
                    let fx = pick(&mut rnd, &["echo", "echo", "echo", "spring", "chamber"]);
                    // Now and then it is the bass's character that is
                    // thrown: one note of it, from the downbeat.
                    if to_bass {
                        voice = "growl";
                    }
                    // (A voice the plan has sitting the block out gives its
                    // throw to the next of the four that is playing.)
                    if !to_bass && sitting(voice, bar) && hit_step(r, voice, bar).is_some() {
                        let order = ["snare", "stab", "skank", "hat"];
                        let i0 = order.iter().position(|o| *o == voice).unwrap_or(0);
                        if let Some(v) = (1..4).map(|k| order[(i0 + k) % 4]).find(|v| real_hit(v, bar).is_some()) {
                            voice = v;
                        }
                    }
                    let mut hit = if to_bass { bass_hit(bar) } else { real_hit(voice, bar) };
                    // Or, by its own dial, the second bass where there is
                    // one, or one hit of the kick with its bottom taken off.
                    if k1 < x_kick {
                        let m = mid_hit(r, bar);
                        if k2 < 0.4 && m.is_some() {
                            voice = "mid";
                            hit = m;
                        } else {
                            voice = "kick";
                            hit = real_hit("kick", bar);
                        }
                    }
                    if let Some(h) = hit {
                        if bar < wash_start {
                            let mut g = gesture(GType::Throw, &format!("{} to {}", voice, fx), stp(bar, h) - 1, stp(bar, h) + 2);
                            g.key = Some(format!("{}.throw_{}", voice, fx));
                            g.voice = Some(voice);
                            out.push(g);
                            // The strip's own high-pass, from a step before
                            // the hit until the drum has rung out.
                            if voice == "kick" {
                                let mut g = gesture(GType::Set, "kick thinned", stp(bar, h) - 1, stp(bar, h) + 5);
                                g.key = Some("kick.hpf".into());
                                g.val = 260.0;
                                out.push(g);
                            }
                        }
                    }
                }
            }

            if rnd.next() < (0.05 + (0.2 * v.t)) && bar0 >= cool_strike {
                let bar = bar0 + pick(&mut rnd, &[0i64, 2]);
                out.push(gesture(GType::Strike, "strike", stp(bar, 0), stp(bar, 1)));
                cool_strike = bar0 + 8;
            }

            // Runaway: feed the echo a hit, push it past unity for a bar or
            // two, and catch it on the next downbeat.
            if rnd.next() < (0.04 + (0.3 * v.t * v.w)) && bar0 >= cool_runaway && (bar0 + 4) <= wash_start {
                let len = pick(&mut rnd, &[1i64, 1, 2]);
                let from = bar0 + 4 - len;
                let mut g = gesture(GType::Throw, "feed", stp(from, 0), stp(from, 11));
                g.key = Some("snare.throw_echo".into());
                out.push(g);
                out.push(gesture(GType::Runaway, "runaway", stp(from, 8), stp(bar0 + 4, 0)));
                cool_runaway = bar0 + 24;
            }

            // Time smear: move the echo time while the loop is full.
            if rnd.next() < (0.04 + (0.14 * v.w)) && bar0 >= cool_smear {
                let bar = bar0 + pick(&mut rnd, &[1i64, 3]);
                if bar < wash_start {
                    let mut g = gesture(GType::Smear, "smear", stp(bar, 0), stp(bar + 1, 0));
                    g.factor = Some(pick(&mut rnd, &[2.0 / 3.0, 4.0 / 3.0, 0.5, 2.0 / 3.0]));
                    out.push(g);
                    cool_smear = bar0 + 16;
                }
            }

            // Sweep: the high-pass rides up the whole mix, then drops.
            if rnd.next() < (0.05 + (0.2 * v.t)) && bar0 >= cool_sweep && (bar0 + 4) <= wash_start {
                let len = pick(&mut rnd, &[2i64, 2, 4]);
                let mut g = gesture(GType::Sweep, "sweep", stp(bar0 + 4 - len, 0), stp(bar0 + 4, 0));
                g.top = Some(700.0 * 4f64.powf(rnd.next()));
                out.push(g);
                cool_sweep = bar0 + 16;
            }

            // One voice's high-pass rides up by itself and drops back.
            {
                let z = [r_sweep.next(), r_sweep.next(), r_sweep.next(), r_sweep.next()];
                // (With `x_versions`, the middle third does more of this.)
                if z[0] < (x_sweep * 0.6 * [1.0 - (0.7 * x_ver), 1.0 + x_ver, 1.0][v.version]) && bar0 >= cool_strip && (bar0 + 4) <= wash_start {
                    let voice = ["stab", "skank", "organ", "hat", "snare"][ix(z[1], 5)];
                    let len = [2i64, 4, 4][ix(z[2], 3)];
                    let mut g = gesture(GType::StripSweep, &format!("{} sweep", voice), stp(bar0 + 4 - len, 0), stp(bar0 + 4, 0));
                    g.key = Some(format!("{}.hpf", voice));
                    g.top = Some(500.0 * 6f64.powf(z[3]));
                    out.push(g);
                    cool_strip = bar0 + 8;
                }
            }

            // Receding: some voices go back into the room.
            {
                let z = [r_recede.next(), r_recede.next(), r_recede.next(), r_recede.next()];
                if z[0] < (x_recede * 0.5 * [1.0 - (0.7 * x_ver), 1.0 + x_ver, 1.0][v.version]) && bar0 >= cool_recede && bar0 > 0 {
                    let who: Vec<&'static str> = match ix(z[1], 6) {
                        0 => CHORDS.to_vec(),
                        1 => vec!["stab"],
                        2 => vec!["skank", "organ"],
                        3 => vec!["snare"],
                        4 => vec!["hat"],
                        _ => [&CHORDS[..], &["hat"]].concat(),
                    };
                    let len = [4i64, 8, 8][ix(z[2], 3)];
                    let to = (bar0 + len).min(wash_start);
                    let mut g = gesture(GType::Recede, "recede", stp(bar0, 0), stp(to, 0));
                    g.voices = who;
                    g.depth = -8.0 - (z[3] * 6.0);
                    out.push(g);
                    cool_recede = to + 4;
                }
            }

            // Sitting out: the hats, the chords, the snare or two of them
            // fade right out and come back, and what is left of them
            // meanwhile is their echo (a recede, 40 dB deep).
            {
                let z = [r_sit.next(), r_sit.next(), r_sit.next()];
                if z[0] < (x_sit * 0.45) && bar0 >= cool_sit && bar0 >= 8 {
                    let who: Vec<&'static str> = match ix(z[1], 6) {
                        0 => vec!["hat"],
                        1 => vec!["stab", "skank", "organ"],
                        2 => vec!["snare"],
                        3 => vec!["hat", "snare"],
                        4 => vec!["skank", "organ"],
                        _ => vec!["stab"],
                    };
                    let len = [4i64, 8, 8, 16][ix(z[2], 4)];
                    let to = (bar0 + len).min(wash_start);
                    let mut g = gesture(GType::Recede, "sit out", stp(bar0, 0), stp(to, 0));
                    g.voices = who;
                    g.depth = -40.0;
                    out.push(g);
                    cool_sit = to + 4;
                }
            }

            // Reveals: a visitor is let in for a few bars. Six numbers a
            // phrase, whatever the dials say.
            {
                let z = [r_visit.next(), r_visit.next(), r_visit.next(), r_visit.next(), r_visit.next(), r_visit.next()];
                let zh = r_horn.next();
                let ver = v.version;
                let reveal = |name: &str, voice: &'static str, a: f64, from: i64, to: i64| {
                    let mut g = gesture(GType::Reveal, name, from, to);
                    g.voice = Some(voice);
                    g.a = Some(a);
                    g
                };
                if z[0] < (x_mel * 0.35 * [1.0 - (0.8 * x_ver), 1.0, 1.0 + x_ver][ver]) && bar0 >= cool_mel && bar0 >= 4 && (bar0 + 8) <= wash_start {
                    let len = [4i64, 8, 8][ix(z[1], 3)];
                    vis.push(reveal("melodica", "melodica", z[1], stp(bar0, 0), stp(bar0 + len, 0)));
                    // And the horn answers it, with the same number.
                    if zh < x_horn {
                        vis.push(reveal("horn", "horn", z[1], stp(bar0, 0), stp(bar0 + len, 0)));
                    }
                    cool_mel = bar0 + len + 16;
                }
                // (The horn alone: the melodica's number and its rest, where
                // the melodica is at 0.)
                if x_mel <= 0.0 && z[0] < (x_horn_alone * 0.35 * [1.0 - (0.8 * x_ver), 1.0, 1.0 + x_ver][ver]) && bar0 >= cool_mel && bar0 >= 4 && (bar0 + 8) <= wash_start {
                    let len = [4i64, 8, 8][ix(z[1], 3)];
                    vis.push(reveal("horn", "horn", z[1], stp(bar0, 0), stp(bar0 + len, 0)));
                    cool_mel = bar0 + len + 16;
                }
                if z[2] < (x_sigh * 0.3 * [1.0 - (0.8 * x_ver), 1.0, 1.0 + x_ver][ver]) && bar0 >= cool_sigh && bar0 >= 4 && (bar0 + 4) <= wash_start {
                    vis.push(reveal("sigh", "sigh", z[3], stp(bar0, 0), stp(bar0 + 4, 0)));
                    cool_sigh = bar0 + 16;
                }
                if z[4] < (x_perc * 0.16 * [1.0 - (0.8 * x_ver), 1.0 + x_ver, 1.0][ver]) && bar0 >= cool_perc && bar0 >= 8 && (bar0 + 8) <= wash_start {
                    vis.push(reveal("hand drums", "perc", z[5], stp(bar0, 0), stp(bar0 + 8, 0)));
                    cool_perc = bar0 + 24;
                }
            }

            // The drone swells for eight bars: seldom in the riddim's first
            // third, most in its last, and more so with the versions pulled
            // apart.
            {
                let zd = [r_drone.next(), r_drone.next()];
                if zd[0] < (x_drone * 0.15 * [0.4 - (0.3 * x_ver), 0.7, 1.3 + x_ver][v.version]) && bar0 >= cool_drone && bar0 >= 8 && (bar0 + 8) <= wash_start {
                    let mut g = gesture(GType::Reveal, "drone", stp(bar0, 0), stp(bar0 + 8, 0));
                    g.voice = Some("drone");
                    g.a = Some(zd[1]);
                    vis.push(g);
                    cool_drone = bar0 + 32;
                }
            }

            // The voice plays for eight bars, or sixteen: not in the first
            // sixteen, seldom in the first third, most in the last, and
            // then leaves it eight bars at the least.
            {
                let zv = [r_voice.next(), r_voice.next()];
                if zv[0] < (x_voice * 0.4 * [0.35, 0.9, 1.3][v.version]) && bar0 >= cool_voice && bar0 >= 16 && (bar0 + 8) <= wash_start {
                    let len = if zv[1] < 0.4 { 16 } else { 8 };
                    let mut g = gesture(GType::Reveal, "voice", stp(bar0, 0), stp((bar0 + len).min(wash_start), 0));
                    g.voice = Some("micinst");
                    g.a = Some(zv[1]);
                    vis.push(g);
                    cool_voice = bar0 + len + 8;
                }
            }

            bar0 += 4;
        }

        // And around the drops, three numbers of its own for each: the hand
        // drums in a bass room, the siren through the last bar before the
        // band comes back, or the tape braked there.
        for d in out.iter().filter(|g| g.typ == GType::Mute && g.name != "clearsub") {
            let z = [r_visit.next(), r_visit.next(), r_visit.next()];
            let zb = [r_brake.next(), r_brake.next()];
            let zf = r_freeze.next();
            let zd = r_drone.next();
            let zv = r_voice.next();
            let long = (d.to - d.from) >= 32;
            let ret = d.to < stp(wash_start, 0);
            // The cloud stops listening for the length of a drop of four
            // bars or more that leaves a space.
            if zf < (x_freeze * 0.65) && (d.to - d.from) >= 64 && ret && ["subout", "bassroom", "chordsout"].contains(&d.name.as_str()) {
                vis.push(gesture(GType::Freeze, "cloud freeze", d.from, d.to));
            }
            // Or the drone fills the space a drop of four bars or more
            // leaves, for up to eight of them, where it is not there
            // already.
            if zd < (x_drone * 0.6)
                && (d.to - d.from) >= 64
                && ["subout", "bassroom", "chordsout"].contains(&d.name.as_str())
                && vis.iter().all(|g| g.voice != Some("drone") || g.to <= d.from || g.from >= d.to)
            {
                let mut g = gesture(GType::Reveal, "drone", d.from, (d.from + 128).min(d.to));
                g.voice = Some("drone");
                g.a = Some(zd);
                vis.push(g);
            }
            // Or the voice has the space a drop of four bars or more leaves,
            // where it is not there already.
            if zv < (x_voice * 0.5) && (d.to - d.from) >= 64 && vis.iter().all(|g| g.voice != Some("micinst") || g.to <= d.from || g.from >= d.to) {
                let mut g = gesture(GType::Reveal, "voice", d.from, d.to);
                g.voice = Some("micinst");
                g.a = Some(zv);
                vis.push(g);
            }
            if d.name == "bassroom" && z[0] < x_perc && long {
                let mut g = gesture(GType::Reveal, "hand drums", d.from, d.to);
                g.voice = Some("perc");
                g.a = Some(z[1]);
                vis.push(g);
            }
            if z[2] < (x_siren * 0.3) && long && ret {
                let mut g = gesture(GType::Reveal, "siren", d.to - 16, d.to);
                g.voice = Some("siren");
                g.a = Some(z[1]);
                vis.push(g);
            }
            if zb[0] < (x_brake * 0.6) && long && ret {
                if let Some(ok) = ["snare", "stab", "skank", "hat"].iter().find(|vc| !d.voices.contains(vc)) {
                    let mut g = gesture(GType::Throw, "brake feed", d.to - 20, d.to - 12);
                    g.key = Some(format!("{}.throw_echo", ok));
                    g.voice = Some(ok);
                    vis.push(g);
                }
                let mut g = gesture(GType::Brake, "tape brake", d.to - 16, d.to);
                g.bend = Some(1.0 + zb[1]);
                vis.push(g);
            }
        }

        // Outside sound: a slice of a microphone recording, or a spoken
        // line through the vocoder. A generator of their own.
        {
            let mut rnd2 = Rng::new((s_seed * 11.0) + 303.0);
            let mut b: i64 = 0;
            let (mut cool_mic, mut cool_news) = (4i64, 8i64);
            while b < wash_start {
                let v = self.vars_at(r, start, b);
                // Always the same number of draws a phrase.
                let a1 = rnd2.next();
                let a2 = rnd2.next();
                let a3 = rnd2.next();
                let a4 = rnd2.next();
                let a5 = rnd2.next();
                if a1 < (0.06 + (0.1 * v.w)) && b >= cool_mic {
                    let from = stp(b + ((a2 * 4.0).floor() as i64).min(3), [0i64, 6, 8][((a3 * 3.0).floor() as usize).min(2)]);
                    let mut g = gesture(GType::Mic, "recording", from, from + 24);
                    g.a = Some(a2);
                    g.b = Some(a3);
                    out.push(g);
                    cool_mic = b + 16;
                }
                if a4 < (0.05 + (0.1 * v.w)) && b >= cool_news && (b + 4) <= wash_start {
                    let mut g = gesture(GType::News, "headline", stp(b + 1, 0), stp(b + 4, 0));
                    g.a = Some(a5);
                    out.push(g);
                    cool_news = b + 40;
                }
                b += 4;
            }
        }
        for (i, g) in out.iter_mut().enumerate() {
            g.id = i + 1;
        }
        let mut next_id = out.len() + 1;

        // Headlines in the drops: a line that would have been spoken over
        // the chords waits for, or comes early to, the nearest stretch with
        // the chords out, when there is one within 24 bars.
        if x_news {
            let rooms: Vec<(usize, i64)> = out
                .iter()
                .filter(|g| g.typ == GType::Mute && ["chordsout", "bassroom", "drumsbass", "drumsonly"].contains(&g.name.as_str()))
                .map(|g| (g.id, g.from))
                // (Not a drop in the wash or within three bars of it: the
                // drop is taken out later, and the headline was spoken in
                // the wash, ending before it began.)
                .filter(|(_, from)| *from < stp(wash_start, 0) - 48)
                .collect();
            let mut used: BTreeSet<usize> = BTreeSet::new();
            let last = stp(wash_start, 0);
            for g in out.iter_mut().filter(|g| g.typ == GType::News) {
                let mut best: Option<(usize, i64)> = None;
                for (id, from) in rooms.iter().copied() {
                    if used.contains(&id) || (from - g.from).abs() > 384 {
                        continue;
                    }
                    if best.map(|b| (from - g.from).abs() < (b.1 - g.from).abs()).unwrap_or(true) {
                        best = Some((id, from));
                    }
                }
                if let Some((id, from)) = best {
                    used.insert(id);
                    g.from = from;
                    g.to = (from + 48).min(last);
                }
            }
        }

        // Gestures that cause each other.
        if x_causal {
            struct Drop {
                id: usize,
                from: i64,
                to: i64,
                voices: Vec<&'static str>,
            }
            let drops: Vec<Drop> =
                out.iter().filter(|g| g.typ == GType::Mute && g.name != "clearsub").map(|g| Drop { id: g.id, from: g.from, to: g.to, voices: g.voices.clone() }).collect();
            let mut landed: BTreeSet<usize> = BTreeSet::new();
            let mut more: Vec<Gesture> = Vec::new();
            let last = stp(wash_start, 0);
            let cut_at = |voice: &str, n: i64| drops.iter().any(|d| d.voices.iter().any(|x| *x == voice) && n >= d.from && n < d.to);
            // As the SuperCollider engine once did (see SC_ARRAY_QUIRK).
            if self.cond.sc_array_quirk {
                cap = out.len().max(1).next_power_of_two();
            }
            // A voice that a drop has out is not thrown: nothing would be
            // sent. (And a kick that is not thrown is not thinned either.)
            out.retain(|g| {
                !((g.typ == GType::Throw && g.name != "feed" && g.voice.map(|v| cut_at(v, g.from + 1)).unwrap_or(false)) || (g.name == "kick thinned" && cut_at("kick", g.from + 1)))
            });
            // A sweep or a runaway that ends within eight bars of the end
            // of a drop moves to end on it.
            for i in 0..out.len() {
                if !(out[i].typ == GType::Sweep || out[i].typ == GType::Runaway) {
                    continue;
                }
                let (gf, gt) = (out[i].from, out[i].to);
                let mut best: Option<&Drop> = None;
                for d in drops.iter() {
                    if landed.contains(&d.id) || d.to >= last || (d.to - gt).abs() > 128 || (gf + (d.to - gt)) < 32 {
                        continue;
                    }
                    if best.map(|b| (d.to - gt).abs() < (b.to - gt).abs()).unwrap_or(true) {
                        best = Some(d);
                    }
                }
                if let Some(d) = best {
                    let shift = d.to - gt;
                    landed.insert(d.id);
                    out[i].from = gf + shift;
                    out[i].to = d.to;
                    out[i].name = format!("{} into the return", out[i].typ.name());
                    if out[i].typ == GType::Runaway && i > 0 && out[i - 1].name == "feed" {
                        // The hit that feeds it comes from a voice the drop
                        // has left playing: one that has a hit in that bar,
                        // and that the plan has not sitting the block out.
                        let fb = (out[i - 1].from + shift).div_euclid(16);
                        let sitting: Vec<&'static str> = r.block_at(fb).map(|b| b.off.clone()).unwrap_or_default();
                        // (And the hit falls while the feed is open: its
                        // first eleven steps.)
                        let early = |vc: &str| r.pattern(vc).map(|p| !p.is_empty() && p[fb.rem_euclid(p.len() as i64) as usize].iter().any(|e| e[0] < 11.0)).unwrap_or(false);
                        let ok = ["snare", "stab", "skank", "hat"].iter().find(|vc| !d.voices.contains(vc) && !sitting.contains(vc) && early(vc));
                        out[i - 1].from += shift;
                        out[i - 1].to += shift;
                        if let Some(ok) = ok {
                            out[i - 1].key = Some(format!("{}.throw_echo", ok));
                        }
                    }
                }
            }
            // A drop that nothing lands on gets, about one time in three,
            // a sweep over its last two bars.
            for d in drops.iter() {
                let c1 = r_causal.next();
                let c2 = r_causal.next();
                if !landed.contains(&d.id) && c1 < 0.35 && d.to < last && d.to >= 48 {
                    let mut g = gesture(GType::Sweep, "sweep into the return", d.to - 32, d.to);
                    g.top = Some(700.0 * 4f64.powf(c2));
                    more.push(g);
                }
            }
            // Ghost throws: about one throw in three is heard in the effect
            // alone, its dry hit taken out.
            for g in out.iter() {
                if g.typ == GType::Throw && g.name != "feed" {
                    let c = r_causal.next();
                    if let Some(v) = g.voice {
                        if c < 0.35 && ["snare", "stab", "skank", "hat"].contains(&v) {
                            let mut n = gesture(GType::Ghost, &format!("{} ghost", v), g.from, g.to + 2);
                            n.voice = Some(v);
                            more.push(n);
                        }
                    }
                }
            }
            out.extend(more);
        }

        // Rolls into the echo (`x_stutter`): the sequencer plays a roll of
        // snare hits into the turn of some fourth bars (see `play_step`,
        // which asks the same numbers); about half of them are thrown. With
        // `x_causal` on, a roll on a muted snare is not thrown.
        {
            let x_stut = self.get("x_stutter");
            let mut b = 3i64;
            while b < wash_start {
                let hs = crate::music::seq::hash(r.seed, b as f64, 163.0);
                if x_stut > 0.0 && hs < (x_stut * 0.45) && ((hs * 61.7) % 1.0) < 0.5 {
                    let from = stp(b, if ((hs * 37.3) % 1.0) < 0.5 { 12 } else { 14 });
                    let cut = x_causal && out.iter().any(|g| g.typ == GType::Mute && g.name != "clearsub" && g.voices.contains(&"snare") && from >= g.from && from < g.to);
                    if !cut {
                        let mut g = gesture(GType::Throw, "roll to echo", from, stp(b + 1, 1));
                        g.key = Some("snare.throw_echo".into());
                        g.voice = Some("snare");
                        vis.push(g);
                    }
                }
                b += 4;
            }
        }

        // Catch and hold (`x_aux_catch`): the engineer's hand on the desk
        // before the band comes back. For the last two or four bars of a
        // drop of four bars or more, or for two bars in the riddim's middle
        // third where the tension is up, the spring is sent to the echo
        // and the echo to the spring and the feedback pushed (see
        // `desired`), and on the downbeat it is cut. Never within 32 bars
        // of another, and never over a runaway or a tape brake.
        {
            let mut r_catch = Rng::new((s_seed * 53.0) + 3617.0);
            let x_catch = self.get("x_aux_catch");
            let mut got: Vec<i64> = Vec::new();
            let busy = |out: &[Gesture], vis: &[Gesture], a: i64, z: i64| out.iter().chain(vis.iter()).any(|g| (g.typ == GType::Runaway || g.typ == GType::Brake) && g.from < z && g.to > a);
            let drops: Vec<(i64, i64)> = out.iter().filter(|g| g.typ == GType::Mute && g.name != "clearsub").map(|g| (g.from, g.to)).collect();
            let mut spans: Vec<(i64, i64)> = Vec::new();
            for (from, to) in drops {
                let zc = [r_catch.next(), r_catch.next()];
                let a = (to - ([2i64, 2, 4][ix(zc[1], 3)] * 16)).max(from);
                if zc[0] < (x_catch * 0.6) && (to - from) >= 64 && to < stp(wash_start, 0) && got.iter().all(|g| (g - a).abs() >= 512) && !busy(&out, &vis, a, to) {
                    got.push(a);
                    spans.push((a, to));
                }
            }
            let mut b = 0i64;
            while b < wash_start {
                let v = self.vars_at(r, start, b);
                let zp = [r_catch.next(), r_catch.next()];
                let (a, z) = (stp(b + 2, 0), stp(b + 4, 0));
                if v.version == 1 && zp[0] < (x_catch * 0.25 * v.t) && b >= 8 && (b + 4) <= wash_start && got.iter().all(|g| (g - a).abs() >= 512) && !busy(&out, &vis, a, z) {
                    got.push(a);
                    spans.push((a, z));
                }
                b += 4;
            }
            for (a, z) in spans {
                vis.push(gesture(GType::AuxCatch, "aux catch", a, z));
                vis.push(gesture(GType::CatchCut, "catch cut", z, z + 3));
            }
        }

        // MC mode (`x_mc`): vocoded headlines ride the riddim like a sound-system
        // MC, with call-and-response double chops and dub echo throws on the tail.
        // In dancehall mode the MC rides even tighter and faster.
        {
            let mut r_mc = Rng::new((s_seed * 59.0) + 3917.0);
            let x_mc = self.get("x_mc");
            let gap = if x_dh { (crate::prng::round1(12.0 - (10.0 * x_mc)) as i64).max(2) } else { (crate::prng::round1(20.0 - (16.0 * x_mc)) as i64).max(4) };
            let odds = if x_dh { (x_mc * 0.92).min(0.95) } else { x_mc * 0.72 };
            let mut b = 0i64;
            let mut cool_mc = 0i64;
            while b < wash_start {
                let zm = [r_mc.next(), r_mc.next(), r_mc.next(), r_mc.next()];
                if x_mc > 0.0 && zm[0] < odds && b >= cool_mc && (b + 4) <= wash_start {
                    let b0 = b + [0i64, 0, 1, 2][ix(zm[1], 4)];
                    let st = [0i64, 0, 4, 8][ix((zm[1] * 13.7) % 1.0, 4)];
                    let from = stp(b0, st);
                    let to = (from + if x_dh { 24 } else { 36 }).min(stp(wash_start, 0));
                    let clash = out.iter().any(|g| g.typ == GType::News && g.from < stp(b + 4, 0) && g.to > stp(b, 0));
                    if !clash {
                        let mut g = gesture(GType::News, "mc", from, to);
                        g.a = Some(zm[2]);
                        g.b = Some(zm[3]);
                        vis.push(g);
                        if x_mc > 0.4 && ((zm[3] * 11.3) % 1.0) < (x_mc * if x_dh { 0.65 } else { 0.45 }) && (from + 56) <= stp(wash_start, 0) {
                            let off2 = if x_dh { 20 } else { 32 };
                            let mut g2 = gesture(GType::News, "mc", from + off2, (from + off2 + 24).min(stp(wash_start, 0)));
                            g2.a = Some((zm[2] + 0.37) % 1.0);
                            g2.b = Some((zm[3] * 7.13) % 1.0);
                            vis.push(g2);
                        }
                        if x_mc > 0.25 && ((zm[2] * 17.9) % 1.0) < 0.45 {
                            let mut gt = gesture(GType::Throw, "mc to echo", (to - 10).max(from), (to + 4).min(stp(wash_start, 0)));
                            gt.key = Some("news.throw_echo".into());
                            gt.voice = Some("news");
                            vis.push(gt);
                        }
                        cool_mc = b + gap;
                    }
                }
                b += 4;
            }
        }

        // More recordings (`x_mic_more`): weaves slices of Eli's voice into the
        // groove much more often, with occasional echo or spring throws.
        {
            let mut r_mic = Rng::new((s_seed * 61.0) + 4219.0);
            let x_mm = self.get("x_mic_more");
            let gap = (crate::prng::round1(16.0 - (12.0 * x_mm)) as i64).max(4);
            let mut b = 0i64;
            let mut cool_mm = 0i64;
            while b < wash_start {
                let z = [r_mic.next(), r_mic.next(), r_mic.next(), r_mic.next()];
                if x_mm > 0.0 && z[0] < (x_mm * 0.68) && b >= cool_mm && (b + 2) <= wash_start {
                    let from = stp(b + ix(z[1], 4) as i64, [0i64, 4, 6, 8, 12][ix((z[1] * 17.3) % 1.0, 5)]);
                    let to = (from + 24).min(stp(wash_start, 0));
                    let clash = out.iter().any(|g| g.typ == GType::Mic && g.from < stp(b + 4, 0) && g.to > stp(b, 0));
                    if !clash && from < stp(wash_start, 0) {
                        let mut g = gesture(GType::Mic, "recording", from, to);
                        g.a = Some(z[2]);
                        g.b = Some(z[3]);
                        vis.push(g);
                        if z[3] < 0.4 {
                            let fx = if ((z[2] * 13.1) % 1.0) < 0.7 { "echo" } else { "spring" };
                            let mut gt = gesture(GType::Throw, &format!("mic to {}", fx), from, (from + 12).min(stp(wash_start, 0)));
                            gt.key = Some(format!("mic.throw_{}", fx));
                            gt.voice = Some("mic");
                            vis.push(gt);
                        }
                        cool_mm = b + gap;
                    }
                }
                b += 4;
            }
        }

        out.extend(vis);

        // Breakdowns (`x_breakdown`): the floor goes (the kick, the bass,
        // its character and the second bass) for four to sixteen bars
        // while the chords and the visitors stay, and the band comes back
        // on a sixteen-bar line into sixteen bars at full (the peak). A
        // pass of its own at the end, with a generator of its own: at 0
        // nothing is drawn and the script is what it was. Three numbers
        // for every sixteen-bar line, and two more after them. A breakdown
        // has the script to itself from four bars before it to the end of
        // its peak: every drop, strike, sweep, runaway, brake, freeze,
        // catch, smear and receding that falls there is taken out.
        {
            let x_bd = self.get("x_breakdown");
            if x_bd > 0.0 {
                let mut r_drop = Rng::new((s_seed * 67.0) + 4519.0);
                let min_groove = (crate::prng::round1((48.0 - (32.0 * x_bd)) / 16.0) as i64).max(1) * 16;
                let odds = 0.25 + (0.65 * x_bd);
                let lens: &[i64] = if x_bd < 0.35 { &[4, 8] } else if x_bd <= 0.75 { &[8, 8, 12, 16] } else { &[8, 12, 16, 16] };
                // (the bar of the return, the length, the build, the flavour)
                let mut bds: Vec<(i64, i64, i64, usize)> = Vec::new();
                let put = |bds: &mut Vec<(i64, i64, i64, usize)>, bar: i64, len: i64, z: f64| {
                    let build = if x_bd < 0.35 { len.min(4) } else if len >= 12 { 8 } else { 4 };
                    bds.push((bar, len, build, if z < 0.5 { 0 } else if z < 0.85 { 1 } else { 2 }));
                };
                let mut last = 0i64;
                let mut b = 16i64;
                while (b + 16) <= wash_start {
                    let z = [r_drop.next(), r_drop.next(), r_drop.next()];
                    let len = lens[ix(z[1], lens.len())].min(b - 8);
                    if z[0] < odds && (b - len - last) >= min_groove {
                        put(&mut bds, b, len, z[2]);
                        last = b;
                    }
                    b += 16;
                }
                // A riddim of 64 bars or more has one at least, from 40% up.
                let zl = r_drop.next();
                let zf = r_drop.next();
                if bds.is_empty() && x_bd >= 0.4 && total >= 64 {
                    let b = ((wash_start as f64 * 0.55) / 16.0).floor() as i64 * 16;
                    if b >= 16 {
                        put(&mut bds, b, lens[ix(zl, lens.len())].min(b - 8), zf);
                    }
                }
                // Arc (`x_arc`): the breakdowns are placed. The last one
                // drawn is the main one and moves toward the sixteen-bar
                // line nearest three fifths of the way through; the first
                // of two or more toward a third of the way. From half the
                // dial the main one is the longest the dial allows and the
                // first the shortest. One that no longer has room before
                // the main one (a breakdown and its peak) is left out, so
                // the main drop is the track's last; and from half the
                // dial no dub drop falls in the sixteen bars before the
                // main breakdown begins.
                let x_arc = self.get("x_arc");
                let mut arc_main: Option<(i64, i64)> = None;
                if x_arc > 0.0 && !bds.is_empty() {
                    let top = (((wash_start - 16).div_euclid(16)) * 16).max(16);
                    let line = |f: f64| (crate::prng::round1((wash_start as f64 * f) / 16.0) as i64 * 16).clamp(16, top);
                    let mv = |p: i64, q: i64| p + (crate::prng::round1(((q - p) as f64 * x_arc) / 16.0) as i64 * 16);
                    let n = bds.len();
                    let build_of = |len: i64| if x_bd < 0.35 { len.min(4) } else if len >= 12 { 8 } else { 4 };
                    let mut main = bds[n - 1];
                    main.0 = mv(main.0, line(0.6)).clamp(16, top);
                    if x_arc >= 0.5 {
                        main.1 = *lens.iter().max().unwrap();
                    }
                    main.1 = main.1.min(main.0 - 8);
                    main.2 = build_of(main.1);
                    let mut kept: Vec<(i64, i64, i64, usize)> = Vec::new();
                    for (i, b) in bds.iter().enumerate().take(n - 1) {
                        let mut b = *b;
                        if i == 0 {
                            b.0 = mv(b.0, line(0.33)).clamp(16, top);
                            if x_arc >= 0.5 {
                                b.1 = *lens.iter().min().unwrap();
                            }
                        }
                        b.1 = b.1.min(b.0 - 8);
                        b.2 = build_of(b.1);
                        let clear = |o: &(i64, i64, i64, usize)| (b.0 + 16) <= (o.0 - o.1) || (b.0 - b.1) >= (o.0 + 16);
                        if b.1 >= 4 && (b.0 + 16) <= (main.0 - main.1) && kept.iter().all(clear) {
                            kept.push(b);
                        }
                    }
                    kept.push(main);
                    kept.sort_by_key(|b| b.0);
                    bds = kept;
                    if x_arc >= 0.5 {
                        arc_main = Some((stp(main.0 - main.1, 0), stp(main.0, 0)));
                    }
                }
                for (bar, len, build, flavor) in bds {
                    let (from, to) = (stp(bar - len, 0), stp(bar, 0));
                    out.retain(|g| {
                        !((matches!(g.typ, GType::Mute | GType::Strike | GType::Sweep | GType::Runaway | GType::Brake | GType::Freeze | GType::AuxCatch | GType::CatchCut | GType::Smear | GType::Recede)
                            || g.name == "feed"
                            || g.name == "brake feed")
                            && g.from < (to + 256)
                            && g.to > (from - 64))
                    });
                    // Flavour 0 leaves the hats, 1 takes them too, 2 takes
                    // the snare as well until the build begins.
                    let mut g = gesture(GType::Breakdown, "breakdown", from, to);
                    g.build_from = Some(to - (build * 16));
                    g.flavor = flavor;
                    g.voices = [&FLOOR[..], [&[][..], &["hat"][..], &["hat", "snare"][..]][flavor]].concat();
                    out.push(g);
                    out.push(gesture(GType::Peak, "drop peak", to, (to + 256).min(stp(wash_start, 0))));
                    // The outside voices. No recording or spoken line falls
                    // in the last two bars before the drop: those are the
                    // roll's and the riser's (the breath may still have its
                    // one voice).
                    out.retain(|g| !((g.typ == GType::Mic || g.typ == GType::News) && g.from < to && g.to > (to - 32)));
                    // And with "Headlines wait for a drop" on, a breakdown
                    // is a place they wait for: the nearest spoken line
                    // within 24 bars is moved to its first bar, over the
                    // floating chords.
                    if x_news {
                        let mut best: Option<usize> = None;
                        for (i, g) in out.iter().enumerate() {
                            if g.typ == GType::News && !g.in_break && (g.from - from).abs() <= 384 && best.map(|b| (g.from - from).abs() < (out[b].from - from).abs()).unwrap_or(true) {
                                best = Some(i);
                            }
                        }
                        if let Some(i) = best {
                            out[i].from = from + 8;
                            out[i].to = (from + 56).min(to - 32);
                            out[i].in_break = true;
                        }
                    }
                }
                if let Some((from, _)) = arc_main {
                    remove_drops(&mut out, &|g| g.to > (from - 256) && g.from < from);
                }
            }
        }

        // The Story dials: passes of their own at the end, each with
        // nothing drawn at 0.
        let four = self.get("x_four_floor") > 0.5;
        // The bars Arc adds to the front of its drop, for the last pass:
        // from, to, the drop's end, and the voices.
        let mut arc_cuts: Vec<(i64, i64, i64, Vec<&'static str>)> = Vec::new();
        let clears = |g: &Gesture| matches!(g.typ, GType::Strike | GType::Sweep | GType::Runaway | GType::Brake | GType::Freeze | GType::AuxCatch | GType::CatchCut | GType::Smear | GType::Recede | GType::StripSweep) || g.name == "feed" || g.name == "brake feed";
        // Arc (`x_arc`) where there are no breakdowns: from half the dial
        // the dub drop nearest three fifths of the way through is made
        // eight bars long where the four bars before it are free, and no
        // other drop falls in the sixteen bars before it begins.
        {
            let x_arc = self.get("x_arc");
            if x_arc >= 0.5 && !out.iter().any(|g| g.typ == GType::Breakdown) {
                let ts = self.targets(&out, r, false);
                let aim = (life_end(r) as f64 * 0.6).floor() as i64;
                let mut best: Option<(i64, i64)> = None;
                for c in ts.iter() {
                    if best.map(|b| (c.to - aim).abs() < (b.1 - aim).abs()).unwrap_or(true) {
                        best = Some((c.from, c.to));
                    }
                }
                if let Some((from, to)) = best {
                    let mut from2 = from;
                    if (to - from) < 128 && (to - 128) >= 64 && !out.iter().any(|g| g.typ == GType::Mute && !(g.from == from && g.to == to) && g.from < from && g.to > (to - 128)) {
                        from2 = to - 128;
                        for g in out.iter_mut().filter(|g| g.typ == GType::Mute && g.name != "clearsub" && g.from == from && g.to == to) {
                            g.from = from2;
                            arc_cuts.push((from2, from, to, g.voices.clone()));
                        }
                    }
                    remove_drops(&mut out, &|g| !(g.from == from2 && g.to == to) && g.to > (from2 - 256) && g.from < from2);
                }
            }
        }
        // Intro (`x_intro`): the band comes in a voice at a time, and the
        // bass's entrance is the track's first build (a `mute` named
        // "intro" is a target: see `targets`). 4 bars under 35%, 8 to 75%,
        // 16 above where the track has 96; halved until no breakdown
        // begins within eight bars of its end. The script's own drops and
        // desk moves of those bars, and the drops that begin in the eight
        // bars after, are taken out.
        {
            let x_in = self.get("x_intro");
            if x_in > 0.0 && total >= 48 && r.mix_in.is_none() {
                let mut len: i64 = if x_in < 0.35 { 4 } else if x_in < 0.75 || total < 96 { 8 } else { 16 };
                let first_bd = out.iter().filter(|g| g.typ == GType::Breakdown).map(|g| g.from).min();
                while len >= 4 && first_bd.map(|f| f < stp(len + 8, 0)).unwrap_or(false) {
                    len /= 2;
                }
                if len >= 4 {
                    let to = stp(len, 0);
                    remove_drops(&mut out, &|g| g.from < (to + 128));
                    out.retain(|g| !(clears(g) && g.from < to));
                    let mut g = gesture(GType::Mute, "intro", 0, to);
                    g.voices = if four { [&BASSES[..], &["snare"][..]].concat() } else { BASSES.to_vec() };
                    out.push(g);
                    let mut g = gesture(GType::Mute, "intro layers", 0, to / 2);
                    g.voices = if four {
                        CHORDS.to_vec()
                    } else if x_break > 0.0 {
                        vec!["kick"]
                    } else {
                        vec!["organ", "stab"]
                    };
                    out.push(g);
                }
            }
        }
        // Outro (`x_outro`): eight bars before the wash (sixteen from 75%
        // where the track has 96), the band leaves: on a dub preset the
        // chords, on the others the bass and then the rest. Not over a
        // breakdown or its peak.
        {
            let x_out = self.get("x_outro");
            if x_out > 0.0 && total >= 64 && r.mix_out.is_none() {
                let mut len: i64 = if x_out >= 0.75 && total >= 96 { 16 } else { 8 };
                let busy = |out: &[Gesture], len: i64| out.iter().any(|g| (g.typ == GType::Breakdown || g.typ == GType::Peak) && g.to > stp(wash_start - len, 0));
                if len == 16 && busy(&out, len) {
                    len = 8;
                }
                if !busy(&out, len) {
                    let (from, to) = (stp(wash_start - len, 0), stp(wash_start, 0));
                    remove_drops(&mut out, &|g| g.to > from);
                    out.retain(|g| !(clears(g) && g.to > from));
                    let dub = !four && x_break <= 0.0;
                    let mut g = gesture(GType::Mute, "outro", from, to);
                    g.voices = if dub { CHORDS.to_vec() } else { BASSES.to_vec() };
                    out.push(g);
                    if !dub {
                        let mut g = gesture(GType::Mute, "outro layers", from + ((to - from) / 2), to);
                        g.voices = if four { [&CHORDS[..], &["snare"][..]].concat() } else { vec!["kick"] };
                        out.push(g);
                    }
                }
            }
        }
        // Signature move (`x_motif`): one figure of two bars belongs to
        // the track. A throw of one voice into one effect in the same
        // fourth bar of every sixteen, and after it nothing, the spring
        // struck on the next downbeat, or a sweep through the bar; in the
        // last third the throw goes to another effect. Four numbers for
        // the figure and one for every sixteen bars. The script's own
        // throws of those two bars stand down.
        {
            let x_mo = self.get("x_motif");
            if x_mo > 0.0 {
                let mut rm = Rng::new((s_seed * 73.0) + 5119.0);
                let z = [rm.next(), rm.next(), rm.next(), rm.next()];
                let voice: &'static str = ["snare", "stab", "skank"][ix(z[0], 3)];
                let fxs = ["echo", "spring", "chamber"];
                let fx0 = [0usize, 0, 1, 2][ix(z[1], 4)];
                let tail = ix(z[3], 3);
                let mut b = [3i64, 7, 11, 15][ix(z[2], 4)];
                while (b + 2) <= wash_start {
                    let zo = rm.next();
                    let hit = real_hit(voice, b);
                    if let (true, Some(h)) = (zo < x_mo, hit) {
                        let at = stp(b, h);
                        let cut = out.iter().any(|g| (g.typ == GType::Mute || g.typ == GType::Breakdown) && g.voices.contains(&voice) && at >= g.from && at < g.to);
                        if !cut {
                            let fx = fxs[(fx0 + if self.vars_at(r, start, b).version == 2 { 1 } else { 0 }) % 3];
                            out.retain(|g| !((g.typ == GType::Ghost || (g.typ == GType::Throw && !["feed", "brake feed", "roll to echo", "mc to echo"].contains(&g.name.as_str()) && !g.name.starts_with("mic to"))) && g.from >= stp(b, 0) - 1 && g.from < stp(b + 2, 0)));
                            out.retain(|g| !(g.name == "kick thinned" && g.from >= stp(b, 0) - 1 && g.from < stp(b + 2, 0)));
                            let mut g = gesture(GType::Throw, &format!("signature: {} to {}", voice, fx), at - 1, at + 2);
                            g.key = Some(format!("{}.throw_{}", voice, fx));
                            g.voice = Some(voice);
                            out.push(g);
                            let floor = out.iter().any(|g| (g.typ == GType::Breakdown || g.typ == GType::Peak) && stp(b + 1, 0) >= (g.from - 16) && stp(b, 0) < g.to);
                            if tail == 1 && !floor && !out.iter().any(|g| g.typ == GType::Strike && g.from == stp(b + 1, 0)) {
                                out.push(gesture(GType::Strike, "strike", stp(b + 1, 0), stp(b + 1, 1)));
                            } else if tail == 2 && !floor && !out.iter().any(|g| g.typ == GType::Sweep && g.from < stp(b + 1, 0) && g.to > stp(b, 0)) {
                                let mut g = gesture(GType::Sweep, "sweep", stp(b, 0), stp(b + 1, 0));
                                g.top = Some(1400.0);
                                out.push(g);
                            }
                        }
                    }
                    b += 16;
                }
            }
        }
        // Switch-up (`x_switch`) under a break: where the bass has come
        // back with its second phrase the break is the next of the six, so
        // the throws of the drums there are aimed at that one's hits.
        if self.get("x_switch") > 0.0 && x_break > 0.0 {
            let ts = self.targets(&out, r, false);
            let kind2 = crate::music::seq::next_break(brk_kind, true);
            let hit2 = |voice: &str, bar: i64| -> Option<i64> {
                let (lo, hi) = match voice {
                    "kick" => (0.0, 0.0),
                    "snare" => (1.0, 1.0),
                    _ => (3.0, 5.0),
                };
                let (cycle, from) = if brk_double { (bar, 0.0) } else { (bar.div_euclid(2), (bar.rem_euclid(2) * 16) as f64) };
                let to = if brk_double { 32.0 } else { from + 16.0 };
                let mut best: Option<[f64; 5]> = None;
                for e in crate::music::seq::break_bar(r.seed, cycle, kind2, x_break, brk_chop, 0) {
                    if e[1] >= lo && e[1] <= hi && e[0] >= from && e[0] < to && best.map(|b| e[2] > b[2]).unwrap_or(true) {
                        best = Some(e);
                    }
                }
                best.map(|b| if brk_double { (b[0] / 2.0).floor() as i64 } else { (b[0].floor() as i64).rem_euclid(16) })
            };
            for i in 0..out.len() {
                let g = &out[i];
                let Some(v) = g.voice else { continue };
                if g.typ != GType::Throw || !["kick", "snare", "hat"].contains(&v) || g.name == "roll to echo" || (g.to - g.from) != 3 {
                    continue;
                }
                let bar = (g.from + 1).div_euclid(16);
                if self.story_of(&ts, r, bar).switch.is_none() || sitting(v, bar) {
                    continue;
                }
                if let Some(h) = hit2(v, bar) {
                    let (old, at) = (g.from, stp(bar, h));
                    out[i].from = at - 1;
                    out[i].to = at + 2;
                    if v == "kick" {
                        for k in out.iter_mut().filter(|k| k.name == "kick thinned" && k.from == old) {
                            k.from = at - 1;
                            k.to = at + 5;
                        }
                    }
                }
            }
        }

        // The throws that are not sent to a cut voice (`x_causal`) were
        // taken out before the passes above cut more: the intro, the outro
        // and the bars Arc put in front of its drop. The same again for
        // those, so that no throw is named that nobody hears and no kick
        // is thinned for one. Nothing is drawn.
        if x_causal {
            let mut cuts: Vec<(i64, i64, Vec<&'static str>)> = out
                .iter()
                .filter(|g| g.typ == GType::Mute && ["intro", "intro layers", "outro", "outro layers"].contains(&g.name.as_str()))
                .map(|g| (g.from, g.to, g.voices.clone()))
                .collect();
            for (from, to, end, voices) in arc_cuts {
                if out.iter().any(|g| g.typ == GType::Mute && g.from == from && g.to == end) {
                    cuts.push((from, to, voices));
                }
            }
            if !cuts.is_empty() {
                let cut_at = |voice: &str, n: i64| cuts.iter().any(|d| d.2.contains(&voice) && n >= d.0 && n < d.1);
                out.retain(|g| !((g.typ == GType::Throw && g.name != "feed" && g.voice.map(|v| cut_at(v, g.from + 1)).unwrap_or(false)) || (g.name == "kick thinned" && cut_at("kick", g.from + 1))));
            }
        }

        // Swells (with `x_fx_colour`, 2026-12-29): one of the effects a hand
        // has up rides up over two or four bars into a line of four and
        // drops back. More of them with the dial and with tension, never
        // two within sixteen bars, none in the first eight. Random numbers
        // of its own, and nothing drawn with the dial at 0 or with all of
        // them off.
        {
            let colour = self.get("x_fx_colour");
            let ons: Vec<(&str, &str)> = WANDER.iter().filter_map(|w| w.2.filter(|_| self.wander_on(w.0)).map(|n| (w.0, n))).collect();
            if colour > 0.0 && !ons.is_empty() {
                let mut r_swell = Rng::new((s_seed * 79.0) + 5717.0);
                let mut cool_sw: i64 = 8;
                let mut b0: i64 = 0;
                while (b0 + 4) <= wash_start {
                    let z = [r_swell.next(), r_swell.next(), r_swell.next(), r_swell.next()];
                    if z[0] < (colour * 0.3 * (0.5 + self.vars_at(r, start, b0).t)) && b0 >= cool_sw {
                        let wk = ons[ix(z[1], ons.len())];
                        let len = [2i64, 4, 4][ix(z[2], 3)];
                        let mut g = gesture(GType::Swell, &format!("{} swell", wk.1), stp(b0 + 4 - len, 0), stp(b0 + 4, 0));
                        g.key = Some(wk.0.to_string());
                        g.top = Some(round_to(0.4 + (0.5 * z[3]), 0.01));
                        out.push(g);
                        cool_sw = b0 + 16;
                    }
                    b0 += 4;
                }
            }
        }

        // Story 2.0 (MORE_CREATIVE_SOUNDS.md, batch 5): a last pass, after
        // every drop is where it will be, so nothing here is taken out
        // again. Each of the four dials has a generator of its own and
        // draws nothing at 0. See conductor.scd for what each is.
        {
            let (x_spot, x_relay, x_vol, x_twist) = (self.get("x_spotlight"), self.get("x_relay"), self.get("x_volume_story"), self.get("x_plot_twist"));
            let chords_all: [&'static str; 3] = ["stab", "skank", "organ"];
            let lows: [&'static str; 3] = ["bass", "growl", "mid"];
            let all: Vec<&'static str> = BAND.to_vec();
            let busy = |out: &Vec<Gesture>, a: i64, b: i64| {
                let (fa, fb) = (stp(a, 0), stp(b, 0));
                out.iter().any(|g| (matches!(g.typ, GType::Mute | GType::Breakdown | GType::Peak | GType::Ride | GType::Flip | GType::Wash) || g.name == "sit out") && g.from < fb && g.to > fa)
            };
            let has_mic = self.clip_count("mic") > 0;
            // (The lead of this pass: the horn where the preset has no melodica.)
            let lead_v: &'static str = if self.get("x_melodica") > 0.0 { "melodica" } else { "horn" };
            // (`side`: a relay's two voices have a side each, -1 the first's
            // and 1 the second's, which the sequencer places by
            // `x_relay_sides`. It is the gesture's `b`.)
            let reveal = |out: &mut Vec<Gesture>, v: &'static str, a: f64, f: i64, t: i64, side: Option<f64>| {
                let name = match v {
                    "micinst" => "voice",
                    "perc" => "hand drums",
                    _ => v,
                };
                let mut g = gesture(GType::Reveal, name, stp(f, 0), stp(t, 0));
                g.voice = Some(v);
                g.a = Some(a);
                g.b = side;
                out.push(g);
            };
            let ride = |out: &mut Vec<Gesture>, name: &str, who: Vec<&'static str>, depth: f64, shape: f64, f: i64, t: i64| {
                let mut g = gesture(GType::Ride, name, f, t);
                g.voices = who;
                g.depth = depth;
                g.val = shape;
                out.push(g);
            };
            let long_drops = |out: &Vec<Gesture>| -> Vec<(GType, i64, i64)> {
                let mut v: Vec<(GType, i64, i64)> = out
                    .iter()
                    .filter(|g| matches!(g.typ, GType::Mute | GType::Breakdown) && g.name != "clearsub" && g.name != "intro" && g.name != "intro layers" && (g.to - g.from) >= 64 && g.to <= stp(wash_start - 8, 0))
                    .map(|g| (g.typ, g.from, g.to))
                    .collect();
                v.sort_by(|a, b| a.2.cmp(&b.2).then(a.1.cmp(&b.1)));
                v
            };
            // Plot twists.
            if x_twist > 0.0 {
                let mut rt = Rng::new((s_seed * 101.0) + 5413.0);
                let z = [rt.next(), rt.next(), rt.next(), rt.next()];
                if z[0] < x_twist {
                    let longs = long_drops(&out);
                    let mut kind = ix(z[1], 4);
                    let main_i = longs.iter().position(|g| g.0 == GType::Breakdown).or(if longs.is_empty() { None } else { Some(((longs.len() as f64 * 0.6).floor() as usize).min(longs.len() - 1)) });
                    let other_i = (0..longs.len()).find(|i| Some(*i) != main_i);
                    if kind == 0 && main_i.is_none() {
                        kind = 3;
                    }
                    if kind == 1 && other_i.is_none() {
                        kind = 2;
                    }
                    // (The false ending has its sixteen bars to itself: not
                    // where a breakdown, its peak or the outro is, and the
                    // drops that fall there are taken out.)
                    let end_bar = out.iter().filter(|g| g.name == "outro").map(|g| g.from.div_euclid(16)).chain([wash_start]).min().unwrap();
                    let (wa, wb) = (stp(end_bar - 16, 0), stp(end_bar, 0));
                    if kind == 3 && (end_bar < 48 || out.iter().any(|g| matches!(g.typ, GType::Breakdown | GType::Peak | GType::Ride | GType::Flip) && g.from < wb && g.to > wa)) {
                        kind = if main_i.is_some() { 0 } else { 2 };
                    }
                    match kind {
                        0 => {
                            let to = longs[main_i.unwrap()].2;
                            // (q291: the whole band, the bass with it, and down
                            // from the first step: shape 3 came down over a step,
                            // and what fell on the one was heard in front of the
                            // gap. From a step before it, since a strip's ride
                            // takes 60 ms to close.)
                            ride(&mut out, "fakeout drop", all.to_vec(), -60.0, 4.0, to - 1, to + if z[2] < 0.5 { 16 } else { 8 });
                        }
                        1 => {
                            let to = longs[other_i.unwrap()].2;
                            let fast = r.bpm >= 118.0;
                            let mut g = gesture(GType::Flip, if fast { "half-time flip" } else { "double-time flip" }, to, (to + 128).min(stp(wash_start, 0)));
                            g.val = if fast { 1.0 } else { 2.0 };
                            out.push(g);
                        }
                        2 => {
                            let a2 = ((wash_start as f64 / 3.0 / 4.0).round() * 4.0) as i64;
                            let a3 = ((wash_start as f64 * 2.0 / 3.0 / 4.0).round() * 4.0) as i64;
                            for (k, top, nm) in [("echo.pingpong", 0.7, "second act: ping-pong echo"), ("x_space_chop", 0.5, "second act: chopped space")] {
                                let mut g = gesture(GType::Swell, nm, stp(a2, 0), stp(a3, 0));
                                g.key = Some(k.to_string());
                                g.top = Some(top);
                                out.push(g);
                            }
                            for (k, top, nm) in [("x_lead_rough", 0.8, "third act: rough lead"), ("x_resonator", 0.6, "third act: singing drums")] {
                                let mut g = gesture(GType::Swell, nm, stp(a3, 0), stp(wash_start, 0));
                                g.key = Some(k.to_string());
                                g.top = Some(top);
                                out.push(g);
                            }
                        }
                        _ => {
                            let b = end_bar - 16;
                            out.retain(|g| !(g.typ == GType::Mute && g.from < wb && g.to > wa));
                            ride(&mut out, "false ending", all.iter().copied().filter(|v| !lows.contains(v)).collect(), -40.0, 3.0, stp(b, 0), stp(b + 8, 0));
                            reveal(&mut out, "micinst", z[3], b, b + 8, None);
                            reveal(&mut out, lead_v, z[3], b + 8, b + 16, None);
                        }
                    }
                }
            }
            // Spotlights.
            if x_spot > 0.0 {
                let mut rs = Rng::new((s_seed * 83.0) + 5209.0);
                let (mut b, mut count, mut cool) = (16i64, 0, 12i64);
                while (b + 8) <= wash_start {
                    let z = [rs.next(), rs.next(), rs.next()];
                    let kind = ix(z[1], 4);
                    let len: i64 = if kind == 3 { if z[2] < 0.5 { 2 } else { 4 } } else if z[2] < 0.5 { 4 } else { 8 };
                    if z[0] < (x_spot * 0.35) && count < 2 && b >= cool && !busy(&out, b, b + len) {
                        let who: Vec<&'static str> = match kind {
                            0 => ["kick", "snare", "hat", "perc"].iter().chain(chords_all.iter()).copied().collect(),
                            1 => chords_all.iter().chain(lows.iter()).copied().collect(),
                            2 => ["snare"].iter().chain(chords_all.iter()).chain(lows.iter()).copied().collect(),
                            _ => all.clone(),
                        };
                        ride(&mut out, ["bass and voice", "drums and lead", "skeleton", "shadows only"][kind], who, [-30.0, -24.0, -30.0, -32.0][kind], 3.0, stp(b, 0), stp(b + len, 0));
                        if kind == 0 || kind == 2 {
                            reveal(&mut out, "micinst", z[2], b, b + len, None);
                        }
                        if kind == 1 {
                            reveal(&mut out, lead_v, z[2], b, b + len, None);
                        }
                        count += 1;
                        cool = b + len + 16;
                    }
                    b += 8;
                }
            }
            // Relays.
            if x_relay > 0.0 {
                let mut rr = Rng::new((s_seed * 89.0) + 5303.0);
                let (mut b, mut count, mut cool) = (16i64, 0, 16i64);
                let a_v: &'static str = if has_mic && self.get("x_mic_inst") > 0.0 { "micinst" } else { "melodica" };
                let b_v: &'static str = if a_v == "micinst" { lead_v } else { "horn" };
                // (`x_relay_wide`: where no recording has the first voice,
                // the acid line has it where that is up (1), or else the
                // vocoder as an instrument (2), and the lead answers.
                // Those two always play, so the script says where each
                // waits.)
                let part = if self.get("x_relay_wide") >= 0.5 && a_v != "micinst" {
                    if self.get("x_seq") > 0.0 {
                        1
                    } else if self.get("x_vocode_inst") > 0.0 {
                        2
                    } else {
                        0
                    }
                } else {
                    0
                };
                while (b + 28) <= wash_start {
                    let z = [rr.next(), rr.next()];
                    if z[0] < (x_relay * 0.45) && count < 2 && b >= cool {
                        let (fa, fb) = (stp(b, 0), stp(b + 28, 0));
                        if part > 0 {
                            out.retain(|g| !(g.typ == GType::Reveal && g.voice == Some(lead_v) && g.from < fb && g.to > fa));
                            for (f, t) in [(8, 16), (18, 20), (22, 24)] {
                                let mut g = gesture(GType::Hold, if part == 1 { "the acid line waits" } else { "the vocoder waits" }, stp(b + f, 0), stp(b + t, 0));
                                g.val = part as f64;
                                out.push(g);
                            }
                            for (f, t) in [(8, 16), (18, 20), (22, 24), (24, 28)] {
                                reveal(&mut out, lead_v, z[1], b + f, b + t, Some(1.0));
                            }
                        } else {
                            out.retain(|g| !(g.typ == GType::Reveal && (g.voice == Some(a_v) || g.voice == Some(b_v)) && g.from < fb && g.to > fa));
                            for (v, f, t) in [(a_v, 0, 8), (b_v, 8, 16), (a_v, 16, 18), (b_v, 18, 20), (a_v, 20, 22), (b_v, 22, 24), (a_v, 24, 28), (b_v, 24, 28)] {
                                reveal(&mut out, v, z[1], b + f, b + t, Some(if v == a_v { -1.0 } else { 1.0 }));
                            }
                        }
                        count += 1;
                        cool = b + 48;
                    }
                    b += 16;
                }
            }
            // The volume story.
            if x_vol > 0.0 {
                let mut rv = Rng::new((s_seed * 97.0) + 5347.0);
                let z: Vec<f64> = (0..8).map(|_| rv.next()).collect();
                if z[0] < x_vol {
                    let len: i64 = if z[1] < 0.5 { 12 } else { 16 };
                    let lines = (wash_start - len - 20).div_euclid(16);
                    if lines >= 1 {
                        let b = 16 + (ix(z[2], lines as usize) as i64 * 16);
                        let who: Vec<&'static str> = match ix(z[3], 5) {
                            0 => vec!["organ"],
                            1 => vec!["stab"],
                            2 => vec!["skank"],
                            3 => vec!["hat"],
                            _ => chords_all.to_vec(),
                        };
                        ride(&mut out, "creeping in", who.clone(), -18.0, 1.0, stp(b, 0), stp(b + len, 0));
                        ride(&mut out, "cut", who, -40.0, 3.0, stp(b + len, 0), stp(b + len + 4, 0));
                    }
                }
                if z[4] < x_vol {
                    let lines = (wash_start - 48).div_euclid(16);
                    if lines >= 1 {
                        let b = 16 + (ix(z[5], lines as usize) as i64 * 16);
                        ride(&mut out, "chords back", chords_all.to_vec(), -7.0, 0.0, stp(b, 0), stp(b + 16, 0));
                        ride(&mut out, "hats back", vec!["hat", "perc"], -7.0, 0.0, stp(b + 16, 0), stp(b + 32, 0));
                    }
                }
                if z[6] < x_vol {
                    for g in long_drops(&out) {
                        ride(&mut out, "room vacuum", vec!["echo", "chamber"], -6.0 * x_vol, 2.0, g.2 - 64, g.2);
                    }
                }
            }
            // Sitting out again (`x_sit_out`).
            {
                let x_sit2 = self.get("x_sit_out");
                if x_sit2 > 0.0 {
                    let mut rs2 = Rng::new((s_seed * 103.0) + 5477.0);
                    let (mut b, mut cool) = (8i64, 8i64);
                    while (b + 8) <= wash_start {
                        let z = [rs2.next(), rs2.next(), rs2.next()];
                        let len = [4i64, 8][ix(z[2], 2)];
                        if z[0] < (x_sit2 * 0.3) && b >= cool && !busy(&out, b - 4, b + len + 4) {
                            let who: Vec<&'static str> = match ix(z[1], 6) {
                                0 => vec!["hat"],
                                1 => chords_all.to_vec(),
                                2 => vec!["snare"],
                                3 => vec!["hat", "snare"],
                                4 => vec!["skank", "organ"],
                                _ => vec!["stab"],
                            };
                            let mut g = gesture(GType::Recede, "sit out", stp(b, 0), stp(b + len, 0));
                            g.voices = who;
                            g.depth = -40.0;
                            out.push(g);
                            cool = b + len + 8;
                        }
                        b += 8;
                    }
                }
            }
        }

        // Wash out, then the airlock: the band is gone and the echo is left
        // turning until the next riddim comes in under it.
        // Mix (`x_mix`): in place of them, the way out into the next track
        // with the band going; and at the top, the way in from the last.
        match r.mix_out {
            Some(m) => {
                let mut g = gesture(GType::MixOut, &format!("mix out: {}", MIX_NAMES[(m.kind as usize).min(4)]), stp(wash_start, 0), stp(total, 0));
                g.val = m.kind as f64;
                out.push(g);
            }
            None => {
                out.push(gesture(GType::Wash, "washout", stp(wash_start, 0), stp(total, 0)));
                out.push(gesture(GType::Airlock, "airlock", stp(total, 0), stp(r.bars, 0)));
            }
        }
        if let Some(m) = r.mix_in {
            // (The echo is let down over half the bars; the rest take all.)
            let len = (if m.kind == 3 { m.bars / 2 } else { m.bars }).min(wash_start).max(1);
            let mut g = gesture(GType::MixIn, &format!("mix in: {}", MIX_NAMES[(m.kind as usize).min(4)]), 0, stp(len, 0));
            g.val = m.kind as f64;
            out.push(g);
        }
        out.truncate(cap);
        for g in out.iter_mut() {
            if g.id == 0 {
                g.id = next_id;
                next_id += 1;
            }
        }
        out
    }

    /// Where step n stands in a build, for the conductor and the sequencer
    /// both. It is a function of the script, the builds asked for by hand,
    /// the dials and the step, and of nothing remembered: joining in the
    /// middle of a build lands on the same roll, the same filter and the
    /// same breath.
    ///
    /// A build leads out of a target: a build asked for by hand, a
    /// breakdown of the script, or (with any of the five build dials up) a
    /// dub drop of four bars or more that took the bass or the drums away
    /// (`bassdrop`, `bassroom`, `drumsonly`), its last four bars. A target
    /// is [from, to): the band is back on `to`. Inside it the build is
    /// [build_from, to) and the breath the last `gap_steps` of that; after
    /// it the peak runs to `peak_to`.
    ///
    /// Each target has one number of its own, `hb`, from the step of its
    /// return, and the choices that go together are made out of that one.
    pub fn build_info(&self, r: &Riddim, n: i64) -> BuildInfo {
        let raw = [self.get("x_snare_build"), self.get("x_build_filter"), self.get("x_pitch_riser"), self.get("x_drop_gap"), self.get("x_drop_impact")];
        let any = raw.iter().any(|x| *x > 0.0);
        let auto = self.auto();
        let xd = self.get("x_dub_build");
        let has_bd = || self.cond.script.iter().any(|g| g.typ == GType::Breakdown || ((g.typ == GType::MixOut && g.val == 2.0) || (g.typ == GType::MixIn && (g.val == 2.0 || g.val == 4.0))));
        if self.cond.manual_builds.is_empty() && (!auto || (!any && !has_bd())) {
            return BuildInfo::default();
        }
        let life = life_end(r);
        let mut cands: Vec<Target> = if n < life { self.targets(&self.cond.script, r, true) } else { vec![] };
        let main_to = main_of(&cands, life, self.get("x_arc") >= 0.5);
        // Mix (`x_mix`): build and drop is a build out of this track's
        // last bars whose drop is the next track's first step, and that
        // track (and one come into by a stop and jump) begins on a drop
        // with its peak. The kick plays through the build: the beat does
        // not stop. With every build dial at rest they are the builds a
        // hand's button plays.
        // (The way out is after the track's life: where the wash was.)
        if n < (r.bars - r.airlock) * 16 && auto {
            for g in self.cond.script.iter() {
                if g.typ == GType::MixOut && g.val == 2.0 {
                    cands.insert(0, Target { from: g.from, to: g.to, build_from: (g.to - 64).max(g.from), peak_to: g.to, is_floor: true, manual: false, demo: !any, voices: BASSES.to_vec(), flavor: 0, intro: false, mix: true });
                }
                if g.typ == GType::MixIn && (g.val == 2.0 || g.val == 4.0) {
                    cands.insert(0, Target { from: -(g.to - g.from), to: 0, build_from: -64, peak_to: 128.min(life), is_floor: true, manual: false, demo: !any, voices: BASSES.to_vec(), flavor: 0, intro: false, mix: true });
                }
            }
        }
        let t = cands.iter().find(|c| n >= c.from && n < c.to).or_else(|| cands.iter().find(|c| n >= c.to && n < c.peak_to));
        let t_drop = cands.iter().find(|c| c.to == n);
        let Some(c) = t.or(t_drop) else { return BuildInfo::default() };
        // A build asked for by hand with every build dial at rest is a
        // build all the same: these are what it plays.
        let xs = if c.demo { 0.6 } else { raw[0] };
        let mut xf = if c.demo { 0.6 } else { raw[1] };
        let xg = if c.demo { 0.5 } else { raw[3] };
        let xi = if c.demo && raw[4] <= 0.0 { 0.6 } else { raw[4] };
        let hb = prng::first((r.script_seed() * 71.0) + 4817.0 + (c.to as f64 * 7919.0));
        let len_bars = (c.to - c.from).div_euclid(16);
        let build_bars = (c.to - c.build_from).div_euclid(16);
        // Once a track (`x_once`): a build that is not the main drop's is,
        // on a share of them equal to the dial, a small one: the filter
        // build at half its depth, no climbing tone, a breath of half a
        // beat with nothing alone in it; and in the sequencer the roll
        // without its ending, the noise riser and the crash down.
        let main = c.manual || c.mix || (!c.intro && main_to == Some(c.to));
        let x_once = self.get("x_once");
        let small = !main && x_once > 0.0 && ((hb * 47.9) % 1.0) < x_once;
        if small {
            xf *= 0.5;
        }
        // The breath: half a beat, a beat, or at the top of the dial two
        // beats before the return of a long one.
        let gap: i64 = if xg <= 0.0 {
            0
        } else if xg < 0.35 {
            2
        } else if xg < 0.75 {
            4
        } else if len_bars >= 8 && ((hb * 61.7) % 1.0) < 0.6 {
            8
        } else {
            4
        };
        let gap = if small { gap.min(2) } else { gap };
        let in_break = t.is_some() && n >= c.from && n < c.to;
        let in_gap = in_break && n >= (c.to - gap);
        // One sound alone in the breath, of those the dials have playing.
        let mut cue = 0u8;
        if gap >= 4 && ((hb * 37.3) % 1.0) < (0.25 + (0.65 * xg)) {
            let mut kinds: Vec<u8> = Vec::new();
            if self.get("x_vox") > 0.1 {
                kinds.push(1);
            }
            if self.get("x_clap") > 0.3 {
                kinds.push(2);
            }
            if self.get("x_piano") > 0.3 || self.get("x_house_chords") > 0.3 {
                kinds.push(3);
            }
            if (self.get("x_mc") > 0.3 && self.clip_count("news") > 0) || (self.get("x_mic_more") > 0.3 && self.clip_count("mic") > 0) {
                kinds.push(4);
            }
            if !kinds.is_empty() {
                cue = kinds[ix((hb * 113.9) % 1.0, kinds.len())];
            }
        }
        // The dub hand's throw: on a share of the targets, the last beat
        // before the breath goes into the echo.
        let in_throw = in_break && xd > 0.0 && ((hb * 29.3) % 1.0) < xd && n >= (c.to - gap - 4) && n < (c.to - gap);
        BuildInfo {
            active: true,
            in_break,
            in_gap,
            in_build: in_break && n >= c.build_from && !in_gap,
            in_peak: t.is_some() && !in_break,
            break_prog: if in_break { (n - c.from) as f64 / (c.to - c.from) as f64 } else { 0.0 },
            build_prog: if in_break && n >= c.build_from { (n - c.build_from) as f64 / (c.to - c.build_from) as f64 } else { 0.0 },
            build_bars,
            build_step: (n - c.build_from).max(0),
            gap_steps: gap,
            gap_step: (n - (c.to - gap)).max(0),
            cue_kind: cue,
            drop_now: t_drop.is_some(),
            riser_start: if in_break && n == c.build_from { build_bars } else { 0 },
            is_floor: c.is_floor,
            manual: c.manual,
            voices: c.voices.clone(),
            flavor: c.flavor,
            since_drop: n - c.to,
            hb,
            xs,
            xf,
            xp: if small { 0.0 } else { raw[2] },
            xg,
            xi,
            xd,
            in_throw,
            throw_spring: ((hb * 91.7) % 1.0) < 0.3,
            main,
            small,
        }
    }

    /// The targets of a script: what a build leads out of. A breakdown is
    /// one; so, with any of the five build dials up, is a dub drop of four
    /// bars or more that took the bass or the drums away (and the sub's
    /// own return from half the dub hand, and the intro); and with
    /// `with_manual` the builds asked for by hand.
    fn targets(&self, script: &[Gesture], r: &Riddim, with_manual: bool) -> Vec<Target> {
        let raw = [self.get("x_snare_build"), self.get("x_build_filter"), self.get("x_pitch_riser"), self.get("x_drop_gap"), self.get("x_drop_impact")];
        let any = raw.iter().any(|x| *x > 0.0);
        // The dub hand (`x_dub_build`): from half way up, the return of
        // the sub alone (`subout`) is a target too.
        let xd = self.get("x_dub_build");
        let secs: &[&str] = if xd >= 0.5 { &["bassdrop", "bassroom", "drumsonly", "intro", "subout"] } else { &["bassdrop", "bassroom", "drumsonly", "intro"] };
        let life = life_end(r);
        let mut cands: Vec<Target> = Vec::new();
        if with_manual {
            for m in &self.cond.manual_builds {
                cands.push(Target { from: m.from, to: m.to, build_from: m.to - 64, peak_to: (m.to + 128).min(life), is_floor: true, manual: true, demo: m.demo, voices: FLOOR.to_vec(), flavor: 0, intro: false, mix: false });
            }
        }
        if self.auto() {
            let bds: Vec<&Gesture> = script.iter().filter(|g| g.typ == GType::Breakdown).collect();
            for g in &bds {
                cands.push(Target { from: g.from, to: g.to, build_from: g.build_from.unwrap_or(g.from), peak_to: (g.to + 256).min(life), is_floor: true, manual: false, demo: false, voices: g.voices.clone(), flavor: g.flavor, intro: false, mix: false });
            }
            if any {
                for g in script.iter().filter(|g| g.typ == GType::Mute && secs.contains(&g.name.as_str()) && (g.to - g.from) >= 64) {
                    // (Not within sixteen bars of a breakdown.)
                    if g.to < life && bds.iter().all(|b| g.to <= (b.from - 256) || g.from >= (b.to + 256)) {
                        cands.push(Target { from: g.from, to: g.to, build_from: g.to - 64, peak_to: if raw[4] > 0.0 { (g.to + 128).min(life) } else { g.to }, is_floor: false, manual: false, demo: false, voices: vec![], flavor: 0, intro: g.name == "intro", mix: false });
                    }
                }
            }
        }
        cands
    }

    /// Where a bar stands in the track's story, of a list of targets.
    /// Each target makes its choices out of its one number, as a build
    /// does. Switch-up and Triplet drop are the share of drops that get
    /// the thing, and the main drop gets it first: its odds are twice the
    /// dial, a lesser drop's twice the dial less one. The second phrase
    /// stays for the peak (sixteen bars after a floor is cut, eight after
    /// a dub drop) and from there until the plan's chapter ends. The
    /// triplets are four bars after the main drop and two after another.
    fn story_of(&self, ts: &[Target], r: &Riddim, bar: i64) -> Story {
        let (x_sw, x_tr) = (self.get("x_switch"), self.get("x_drop_trip"));
        let life = life_end(r);
        let main_to = main_of(ts, life, self.get("x_arc") >= 0.5);
        let mut st = Story { on: true, main_to, ..Story::default() };
        // The bass comes back on the echo's rhythm (`x_echo_bass`), and
        // half-time drops (`x_half_drop`): `storyOf` in
        // `engine/conductor.scd` says the whole of both.
        let (x_eb, x_hf) = (self.get("x_echo_bass"), self.get("x_half_drop"));
        let hb_of = |to: i64| prng::first((r.script_seed() * 71.0) + 4817.0 + (to as f64 * 7919.0));
        let script = &self.cond.script;
        let is_sec = |g: &Gesture| g.typ == GType::Mute && ["bassdrop", "bassroom", "drumsonly"].contains(&g.name.as_str()) && (g.to - g.from) >= 64;
        let eb_at = |to: i64| {
            x_eb > 0.0
                && ((hb_of(to) * 47.3) % 1.0) < x_eb
                && script.iter().any(|g| is_sec(g) && g.to == to)
                && script.iter().any(|g| g.typ == GType::Throw && g.key.as_deref().map(|k| k.ends_with("throw_echo")).unwrap_or(false) && g.from >= (to - 32) && g.from < to)
        };
        if x_eb > 0.0 && r.catalog.is_none() {
            for g in script.iter().filter(|g| is_sec(g)) {
                let tb = g.to.div_euclid(16);
                if g.to < life && bar >= tb && bar < (tb + 8) && eb_at(g.to) {
                    st.echo_bass = Some(tb);
                }
            }
        }
        if x_sw <= 0.0 && x_tr <= 0.0 && x_hf <= 0.0 {
            return st;
        }
        let chap = |b: i64| r.block_at(b).map(|k| k.chap);
        let mut best: Option<i64> = None;
        for c in ts.iter().filter(|c| !c.intro) {
            let tb = c.to.div_euclid(16);
            if bar < tb || c.to >= life {
                continue;
            }
            let main = c.manual || main_to == Some(c.to);
            let hb = prng::first((r.script_seed() * 71.0) + 4817.0 + (c.to as f64 * 7919.0));
            let odds = |x: f64| if main { (2.0 * x).min(1.0) } else { ((2.0 * x) - 1.0).max(0.0) };
            if x_tr > 0.0 && ((hb * 67.3) % 1.0) < odds(x_tr) && bar < (tb + if main { 4 } else { 2 }) {
                st.trip = true;
                st.trip_first = st.trip_first || bar == tb;
            }
            let hold = if c.manual { 8 } else if c.is_floor { 16 } else { 8 };
            if x_sw > 0.0 && ((hb * 83.1) % 1.0) < odds(x_sw) && chap(tb).is_some() && (bar < (tb + hold) || (!c.manual && chap(bar) == chap(tb))) && best.map(|b| tb > b).unwrap_or(true) && (c.is_floor || !eb_at(c.to)) {
                best = Some(tb);
            }
            if x_hf > 0.0 && ((hb * 53.3) % 1.0) < odds(x_hf) && bar < (tb + hold) {
                st.half = true;
            }
        }
        st.switch = best.and_then(chap).filter(|k| *k < r.switches.len());
        st
    }

    /// Key change (`x_key`; "New ground", batch 1, in spec.md, and
    /// `keyOf` in `engine/conductor.scd` says the whole of it): the key a
    /// bar is in, in semitones from the riddim's own, of a list of
    /// targets. A share of the drops equal to the dial draw a change, the
    /// main drop first, each out of its one number. The move
    /// (`x_key_move`) is up a tone, a minor third or a fourth, taken an
    /// octave down where the new root would be over B1, and the next
    /// smaller move where that would be under the lowest note. From
    /// another key a drop that draws goes home half the time and moves
    /// again the other half. A build asked for by hand changes key for
    /// its eight bars of peak.
    fn key_of(&self, ts: &[Target], r: &Riddim, bar: i64, brakes: &[(i64, f64)]) -> i32 {
        self.key_walk(ts, r, bar, brakes).0
    }

    /// The tape brakes of a script: the step each ends on, and its bend.
    fn brakes_of(script: &[Gesture]) -> Vec<(i64, f64)> {
        script.iter().filter(|g| g.typ == GType::Brake).map(|g| (g.to, g.bend.unwrap_or(1.0))).collect()
    }

    /// The key at a bar, and the last change before it. The desk decides
    /// ("New ground", batch 6; `keyWalk` in `engine/conductor.scd` says
    /// the whole of it): a share of the tape brakes (`x_brake_key`) have
    /// the band come back in the key the brake landed in, down by a move
    /// read from its bend; and a share of `x_key`'s changes at a dub drop
    /// are led by a held chord (`x_hold_key`).
    fn key_walk(&self, ts: &[Target], r: &Riddim, bar: i64, brakes: &[(i64, f64)]) -> (i32, Option<KeyChange>) {
        let (x_k, x_bk, x_hk) = (self.get("x_key"), self.get("x_brake_key"), self.get("x_hold_key"));
        if x_k <= 0.0 && x_bk <= 0.0 {
            return (0, None);
        }
        let life = life_end(r);
        let main_to = main_of(ts, life, self.get("x_arc") >= 0.5);
        let dial = self.get("x_key_move").clamp(0.0, 1.0);
        let root = r.home_root.unwrap_or(r.root);
        let low = prng::cpsmidi(self.lowest).ceil() as i32;
        let fit = |i: usize| key_fit(root, low, i);
        let hb_of = |to: i64| prng::first((r.script_seed() * 71.0) + 4817.0 + (to as f64 * 7919.0));
        // (The move in semitones if the drop draws one, and a number for
        // "home or on".)
        let draw = |c: &Target, main: bool| -> (Option<i32>, f64) {
            let hb = hb_of(c.to);
            if ((hb * 91.7) % 1.0) < if main { (2.0 * x_k).min(1.0) } else { ((2.0 * x_k) - 1.0).max(0.0) } {
                let mut i = (((dial * 2.0) + 0.01 + (((hb * 59.9) % 1.0) * 0.98)).floor() as i64).clamp(0, 2);
                let mut sm = None;
                while sm.is_none() && i >= 0 {
                    sm = fit(i as usize);
                    i -= 1;
                }
                (sm, (hb * 43.3) % 1.0)
            } else {
                (None, 0.0)
            }
        };
        let brake_draw = |to: i64, bend: f64| -> (Option<i32>, f64) {
            let hb = hb_of(to);
            if ((hb * 37.9) % 1.0) < x_bk {
                let i0 = (((bend - 1.0) * 3.0).floor() as i64).clamp(0, 2);
                let mut sm = None;
                for i in [i0, i0 - 1, i0 - 2, i0 + 1, i0 + 2] {
                    if sm.is_none() && (0..=2).contains(&i) {
                        sm = key_fit_down(root, low, i as usize);
                    }
                }
                (sm, (hb * 43.3) % 1.0)
            } else {
                (None, 0.0)
            }
        };
        let is_up = |k: i32| [2, 3, 5].contains(&k.rem_euclid(12));
        let past: Vec<&Target> = ts.iter().filter(|c| !c.intro && c.to < life && bar >= c.to.div_euclid(16)).collect();
        // (The step, the target, the brake's bend), in time.
        let mut evs: Vec<(i64, Option<&Target>, Option<f64>)> = past.iter().filter(|c| !c.manual).map(|c| (c.to, Some(*c), None)).collect();
        if x_bk > 0.0 {
            for &(to, bend) in brakes {
                if to < life && bar >= to.div_euclid(16) {
                    match evs.iter_mut().find(|ev| ev.0 == to) {
                        Some(ev) => ev.2 = Some(bend),
                        None => evs.push((to, None, Some(bend))),
                    }
                }
            }
        }
        evs.sort_by_key(|ev| ev.0);
        let mut key = 0;
        let mut last: Option<KeyChange> = None;
        for (to, c, g) in evs {
            let was = key;
            let mut by: Option<u8> = None;
            let d = g.map(|bend| brake_draw(to, bend)).unwrap_or((None, 0.0));
            if let (Some(sm), h) = d {
                key = if key == 0 {
                    sm
                } else if is_up(key) || h < 0.5 || sm == key {
                    0
                } else {
                    sm
                };
                by = Some(1);
            } else if let Some(c) = c {
                if let (Some(sm), h) = draw(c, main_to == Some(c.to)) {
                    key = if key == 0 {
                        sm
                    } else if h < 0.5 || sm == key {
                        0
                    } else {
                        sm
                    };
                    by = Some(if x_hk > 0.0 && !c.is_floor && ((hb_of(c.to) * 31.7) % 1.0) < x_hk { 2 } else { 0 });
                }
            }
            if let Some(by) = by {
                if key != was {
                    last = Some(KeyChange { to, was, key, by });
                }
            }
        }
        for c in past.iter().filter(|c| c.manual && bar < (c.to.div_euclid(16) + 8)) {
            if let (Some(sm), _) = draw(c, true) {
                key = if sm == key { 0 } else { sm };
            }
        }
        (key, last)
    }

    /// The last change of key before a bar of the riddim in play: for the
    /// tests.
    pub fn key_change_at(&self, r: &Riddim, bar: i64) -> Option<KeyChange> {
        if !self.auto() {
            return None;
        }
        self.key_walk(&self.targets(&self.cond.script, r, true), r, bar, &Self::brakes_of(&self.cond.script)).1
    }

    /// The step the band is back on at the main drop of the riddim in
    /// play, or None: the tempo lift (`x_lift`, the sequencer's) turns on
    /// it.
    pub fn main_at(&self, r: &Riddim) -> Option<i64> {
        if !self.auto() {
            return None;
        }
        main_of(&self.targets(&self.cond.script, r, false), life_end(r), self.get("x_arc") >= 0.5)
    }

    /// The key a bar of the riddim in play is in, in semitones from the
    /// riddim's own (`x_key`). At rest, 0.
    pub fn key_at(&self, r: &Riddim, bar: i64) -> i32 {
        // (A line of the catalog stays in the key it was given: a copy with
        // its root moved may have a note the sub is not allowed.)
        if (self.get("x_key") <= 0.0 && self.get("x_brake_key") <= 0.0) || !self.auto() || r.catalog.is_some() {
            return 0;
        }
        self.key_of(&self.targets(&self.cond.script, r, true), r, bar, &Self::brakes_of(&self.cond.script))
    }

    /// The main drop of a script that is not the one in play: the step
    /// the band is back on. For the tests.
    pub fn main_drop_of(&self, script: &[Gesture], r: &Riddim) -> Option<i64> {
        main_of(&self.targets(script, r, false), life_end(r), self.get("x_arc") >= 0.5)
    }

    /// Where a bar of the riddim in play stands in its story. With every
    /// Story dial at rest, nothing.
    pub fn story_at(&self, r: &Riddim, bar: i64) -> Story {
        if !self.auto() || !["x_once", "x_switch", "x_drop_trip", "x_intro", "x_arc", "x_saved", "x_outro", "x_motif", "x_echo_bass", "x_half_drop"].iter().any(|k| self.get(k) > 0.0) {
            return Story::default();
        }
        let ts = self.targets(&self.cond.script, r, true);
        let mut st = self.story_of(&ts, r, bar);
        let n = bar * 16;
        st.intro = self.cond.script.iter().any(|g| g.typ == GType::Mute && g.name == "intro" && n >= g.from && n < g.to);
        st.outro = self.cond.script.iter().any(|g| g.typ == GType::Mute && g.name == "outro" && n >= g.from && n < g.to);
        st
    }

    /// The visualizer's score (VISUALIZER_SPEC.md, section 11; `viz.rs`):
    /// every target of the script in play, with the builds asked for by
    /// hand, as `build_info` resolves the last step before its return.
    /// Nothing is changed here, and no number is drawn. A target whose
    /// last step another target has (`build_info` takes the first that
    /// holds a step) or that ends after the track's life is left out:
    /// the engine plays no build of its own there.
    pub fn viz_builds(&self, r: &Riddim) -> Vec<VizBuild> {
        let ts = self.targets(&self.cond.script, r, true);
        let life = life_end(r);
        let main_to = main_of(&ts, life, self.get("x_arc") >= 0.5);
        let x_hf = if self.auto() { self.get("x_half_drop") } else { 0.0 };
        let mut out: Vec<VizBuild> = Vec::new();
        for c in &ts {
            let bi = self.build_info(r, c.to - 1);
            if !bi.active || bi.since_drop != -1 || bi.manual != c.manual {
                continue;
            }
            // (Half-time, as `story_of` draws it for this target.)
            let main = c.manual || main_to == Some(c.to);
            let hb = prng::first((r.script_seed() * 71.0) + 4817.0 + (c.to as f64 * 7919.0));
            let odds = if main { (2.0 * x_hf).min(1.0) } else { ((2.0 * x_hf) - 1.0).max(0.0) };
            let half = x_hf > 0.0 && !c.intro && c.to < life && ((hb * 53.3) % 1.0) < odds;
            // (The fakeout: the whole band's ride from a step before the
            // return.)
            let fake = if self.auto() { self.cond.script.iter().find(|g| g.typ == GType::Ride && g.name == "fakeout drop" && g.from == c.to - 1).map_or(0, |g| (g.to - c.to).max(0)) } else { 0 };
            out.push(VizBuild { from: c.from, build_from: c.build_from, to: c.to, peak_to: c.peak_to.max(c.to), gap: bi.gap_steps, flavor: c.flavor, main: bi.main, small: bi.small, manual: c.manual, intro: c.intro, half, fake });
        }
        out.sort_by_key(|b| (b.from, b.to, b.manual));
        out
    }

    /// The same score's changes of key: the step of the bar each falls
    /// on and the key from there, in semitones from the riddim's own, as
    /// `key_at` gives the sequencer every bar.
    pub fn viz_keys(&self, r: &Riddim) -> Vec<(i64, i32)> {
        if (self.get("x_key") <= 0.0 && self.get("x_brake_key") <= 0.0) || !self.auto() {
            return vec![];
        }
        let ts = self.targets(&self.cond.script, r, true);
        let brakes = Self::brakes_of(&self.cond.script);
        let mut out = Vec::new();
        let mut was = 0;
        for b in 0..r.bars {
            let k = self.key_of(&ts, r, b, &brakes);
            if k != was {
                out.push((b * 16, k));
                was = k;
            }
        }
        out
    }

    /// Asked once a step by the sequencer: a build asked for by hand is
    /// forgotten here when its peak is over.
    pub fn build_step(&mut self, r: &Riddim, n: i64) -> BuildInfo {
        self.cond.manual_builds.retain(|m| n < (m.to + 128));
        self.build_info(r, n)
    }

    /// "Build & drop now": a breakdown from the next bar line, four bars
    /// of build, the breath, the drop on a four-bar line, and eight bars
    /// of peak. With every
    /// build dial at rest it plays a build of its own (see `build_info`).
    /// Not where one is already going, nor into the wash.
    pub fn cond_build_now(&mut self, x: f64) {
        if x > 0.5 && self.seq.running {
            let Some(r) = self.seq.riddim.clone() else { return };
            let from = ((self.seq.next_step + 1) as f64 / 16.0).ceil() as i64 * 16;
            // The drop is on a four-bar line: the first that leaves the
            // build its four bars, so the floor is out for four to seven.
            let to = ((from + 64) as f64 / 64.0).ceil() as i64 * 64;
            if to <= life_end(&r) && self.cond.manual_builds.iter().all(|m| from >= (m.to + 128)) {
                let demo = ["x_snare_build", "x_build_filter", "x_pitch_riser", "x_riser", "x_drop_gap"].iter().all(|k| self.get(k) <= 0.0);
                self.cond.manual_builds.push(ManualBuild { from, to, demo });
            }
        }
    }

    /// Borrow a control: remember where the hand had it.
    fn lend(&mut self, key: &str) -> f64 {
        let id = self.desk.id(key);
        if !self.cond.base.contains_key(&id) {
            // One that is on its way back has not got there yet: the desk
            // still shows the conductor's value for it.
            let v = self.cond.restoring.remove(&id).unwrap_or(self.desk.values[id]);
            self.cond.base.insert(id, v);
        }
        self.cond.base[&id]
    }

    /// Where a control rests, without borrowing it.
    fn base_of(&self, key: &str) -> f64 {
        let id = self.desk.id(key);
        self.cond.base.get(&id).or_else(|| self.cond.restoring.get(&id)).copied().unwrap_or(self.desk.values[id])
    }

    /// A dial a hand has up: under a twentieth it is off, and stays off.
    fn wander_on(&self, key: &str) -> bool {
        self.base_of(key) >= 0.05
    }

    /// Where the conductor wants a control at a step of the riddim the
    /// sequencer has (for tests).
    pub fn want_at(&mut self, key: &str, n: i64) -> f64 {
        let r = self.seq.riddim.clone().unwrap();
        let start = self.seq.riddim_start;
        self.ensure(&r, start);
        let id = self.desk.id(key);
        self.desired(&r, start, n).get(&id).copied().unwrap_or(f64::NAN)
    }

    /// Every control the conductor plays, and what it should be at step n.
    fn desired(&mut self, r: &Riddim, start: f64, n: i64) -> BTreeMap<usize, f64> {
        let mut out: BTreeMap<usize, f64> = BTreeMap::new();
        // (The echo's three sixteenths are the riddim's own; under the
        // tempo lift, `x_lift`, they are this part of the track's.)
        let step_dur = if self.seq.warp.is_some() { self.echo_dur(n) } else { 60.0 / r.bpm / 4.0 };
        // Beatless (`x_beatless`, the sequencer's): a throw of a drum that
        // is out for its line of sixteen bars is not thrown.
        let bl = self.get("x_beatless") > 0.0 && self.beatless_at(r, n.div_euclid(16));
        let drum_out = |k: &str| bl && ["kick", "snare", "hat"].contains(&k.split('.').next().unwrap_or(""));
        let v = self.vars_at(r, start, n.div_euclid(16));
        let mut active: Vec<String> = Vec::new();
        let colour = self.get("x_fx_colour");
        self.cond.last_vars = v;
        let id = |c: &Controller, k: &str| c.desk.id(k);
        for vc in BAND {
            out.insert(id(self, &format!("{}.mute", vc)), 0.0);
            out.insert(id(self, &format!("{}.ride", vc)), 0.0);
        }
        // The effects' returns are choked in the breath before a drop (below).
        for f in FX {
            out.insert(id(self, &format!("{}.ride", f)), 0.0);
        }
        // The effects' colour: darker at night, brighter with tension,
        // each with a slow wander of its own, around wherever the hand
        // left them. At 0 they are the hand's alone.
        if colour > 0.0 {
            let seed = r.script_seed();
            let bar = n.div_euclid(16);
            let bright = ((v.t - 0.5) * 1.6) - ((v.night - 0.5) * 1.0) + ((noise(seed, 5.0, bar) - 0.5) * 0.8);
            let x = round_to(clip(self.lend("echo.hi") * 2f64.powf(colour * bright), 500.0, 8000.0), 50.0);
            out.insert(id(self, "echo.hi"), x);
            let x = round_to(clip(self.lend("echo.lo") * 2f64.powf(colour * (noise(seed, 6.0, bar) - 0.5) * 2.0), 40.0, 1000.0), 10.0);
            out.insert(id(self, "echo.lo"), x);
            let x = round_to(clip(self.lend("echo.wow") + (colour * (v.w - 0.45) * 1.2), 0.0, 1.0), 0.02);
            out.insert(id(self, "echo.wow"), x);
            let x = round_to(clip(self.lend("echo.flutter") + (colour * (v.t - 0.45) * 1.2), 0.0, 1.0), 0.02);
            out.insert(id(self, "echo.flutter"), x);
            let x = round_to(clip(self.lend("spring.decay") * 2f64.powf(colour * (((v.night - 0.5) * 1.2) + (noise(seed, 7.0, bar) - 0.5))), 0.3, 8.0), 0.1);
            out.insert(id(self, "spring.decay"), x);
            let x = round_to(clip(self.lend("chamber.lpf") * 2f64.powf(colour * bright * 0.8), 500.0, 10000.0), 50.0);
            out.insert(id(self, "chamber.lpf"), x);
            // And the echo's shifter, where a hand has it on: up to 30%
            // either way.
            if self.base_of("echo.shift_hz").abs() >= 0.5 {
                let x = round_to(clip(self.lend("echo.shift_hz") * (1.0 + (colour * 0.6 * (noise(seed, 8.0, bar) - 0.5))), -40.0, 40.0), 0.1);
                out.insert(id(self, "echo.shift_hz"), x);
            }
            // And the phasers, the tunnel, the cloud, the ring modulator,
            // the chorus and the second head, where a hand has them up: up
            // to 40% either way, each on a slow noise of its own. One that
            // is off stays off.
            for (k, chan, _) in WANDER {
                if self.wander_on(k) {
                    let x = round_to(clip(self.lend(k) * (1.0 + (colour * 0.8 * (noise(seed, chan, bar) - 0.5))), 0.03, 1.0), 0.01);
                    out.insert(id(self, k), x);
                }
            }
            // The phasers' speed, with any of the three up: from half to
            // twice where the hand left it.
            if ["x_phase_hat", "x_phase_chords", "x_phase_echo"].iter().any(|k| self.wander_on(k)) {
                let x = round_to(clip(self.lend("x_phase_rate") * 2f64.powf(colour * 2.0 * (noise(seed, 20.0, bar) - 0.5)), 0.03, 2.0), 0.01);
                out.insert(id(self, "x_phase_rate"), x);
            }
        }
        // With the versions pulled apart, the last third is in a longer room.
        let xv = self.get("x_versions");
        if xv > 0.0 && v.version == 2 {
            let x = round_to(clip(self.lend("chamber.time") * (1.0 + (0.8 * xv)), 0.5, 20.0), 0.1);
            out.insert(id(self, "chamber.time"), x);
        }
        for vc in THROW_VOICES {
            for f in ["echo", "spring", "chamber"] {
                out.insert(id(self, &format!("{}.throw_{}", vc, f)), 0.0);
            }
        }
        for k in ["news.throw_echo", "mic.throw_echo", "mic.throw_spring"] {
            out.insert(id(self, k), 0.0);
        }
        let send_ids: Vec<usize> = SEND_KEYS.iter().map(|sk| id(self, sk.0)).collect();
        for (i, sk) in SEND_KEYS.iter().enumerate() {
            out.insert(send_ids[i], round_to(lerp(sk.1, sk.2, v.w), 1.0));
        }
        let (fb, runaway, time, sweep, room) = (id(self, "echo.fb"), id(self, "echo.runaway"), id(self, "echo.time"), id(self, "bus_sweep"), id(self, "room_on"));
        out.insert(fb, round_to(lerp(0.42, 0.72, v.w), 0.02));
        out.insert(runaway, 0.0);
        let freeze = id(self, "cloud.freeze");
        out.insert(freeze, 0.0);
        let cl_shift = id(self, "cloud.shift");
        out.insert(cl_shift, 0.0);
        out.insert(time, step_dur * 3.0);
        out.insert(sweep, 20.0);
        out.insert(room, 1.0);
        let script = self.cond.script.clone();
        for g in script.iter() {
            if !(n >= g.from && n < g.to) {
                continue;
            }
            let x = (n - g.from) as f64 / ((g.to - g.from).max(1)) as f64;
            // Outside sound is only named while there is some to play.
            let silent = (g.typ == GType::Mic && self.clip_count("mic") == 0) || (g.typ == GType::News && self.clip_count("news") == 0);
            if !silent {
                active.push(g.name.clone());
            }
            match g.typ {
                GType::Mute => {
                    for vc in &g.voices {
                        out.insert(id(self, &format!("{}.mute", vc)), 1.0);
                    }
                }
                GType::Throw => {
                    if let Some(k) = g.key.as_ref().filter(|k| !drum_out(k)) {
                        out.insert(id(self, k), 1.0);
                    }
                }
                GType::Runaway => {
                    out.insert(runaway, 1.0);
                    // With the colour on, a runaway opens up as it goes.
                    if colour > 0.0 {
                        let hi = id(self, "echo.hi");
                        let x2 = round_to(clip(out[&hi] * 2f64.powf(colour * 0.8 * x), 500.0, 8000.0), 50.0);
                        out.insert(hi, x2);
                    }
                }
                GType::Set => {
                    let k = g.key.as_ref().unwrap();
                    self.lend(k);
                    out.insert(id(self, k), g.val);
                }
                GType::StripSweep => {
                    let k = g.key.as_ref().unwrap();
                    let b = self.lend(k).max(40.0);
                    out.insert(id(self, k), round_to(b * (g.top.unwrap().max(b) / b).powf(x), 1.0));
                }
                // A swell: the dial rides up from where it is, by the
                // square of the way, to `top` of the way from where the
                // hand left it to full, and drops back.
                GType::Swell => {
                    let k = g.key.as_ref().unwrap();
                    let b = self.lend(k);
                    let kid = id(self, k);
                    let cur = out.get(&kid).copied().unwrap_or(b);
                    out.insert(kid, round_to(lerp(cur, cur.max(b + ((1.0 - b) * g.top.unwrap())), x * x), 0.01));
                }
                GType::Recede => {
                    let env = (x * 4.0).min((1.0 - x) * 4.0).min(1.0);
                    for vc in &g.voices {
                        let k = id(self, &format!("{}.ride", vc));
                        let cur = out[&k];
                        out.insert(k, cur.min(round_to(g.depth * env, 0.5)));
                        let prefix = format!("{}.send_", vc);
                        for (i, sk) in SEND_KEYS.iter().enumerate() {
                            if sk.0.starts_with(&prefix) {
                                let cur = out[&send_ids[i]];
                                out.insert(send_ids[i], round_to(lerp(cur, cur.max(-12.0), env), 1.0));
                            }
                        }
                    }
                }
                // (Story 2.0: the dry sound of some strips down, their
                // sends left alone.)
                GType::Ride => {
                    let env = match g.val as i64 {
                        0 => (x * 4.0).min((1.0 - x) * 4.0).min(1.0),
                        1 => 1.0 - (x / 0.8).min(1.0),
                        2 => x,
                        4 => ((1.0 - x) * 64.0).min(1.0),
                        _ => (x * 16.0).min((1.0 - x) * 64.0).min(1.0),
                    };
                    for vc in &g.voices {
                        let k = id(self, &format!("{}.ride", vc));
                        let cur = out[&k];
                        out.insert(k, cur.min(round_to(g.depth * env, 0.5)));
                    }
                }
                GType::Ghost => {
                    out.insert(id(self, &format!("{}.ride", g.voice.unwrap())), -60.0);
                }
                GType::Smear => {
                    out.insert(time, step_dur * 3.0 * g.factor.unwrap());
                }
                // The tape slows: the echo's time stretches, faster and
                // faster, and everything in the loop sinks with it.
                GType::Brake => {
                    out.insert(time, round_to(step_dur * 3.0 * (1.0 + (g.bend.unwrap() * x * x)), 0.004));
                }
                GType::Sweep => {
                    out.insert(sweep, round_to(60.0 * (g.top.unwrap() / 60.0).powf(x), 1.0));
                }
                GType::Freeze => {
                    out.insert(freeze, 1.0);
                }
                // Catch and hold: the spring into the echo (a hand's send,
                // borrowed), the echo into the spring, and the feedback up
                // to 0.88, all along the square of the way; and where the
                // shifter is off, 6 Hz of it.
                GType::AuxCatch => {
                    let x2 = x * x;
                    let bs = self.lend("spring.send_echo");
                    out.insert(id(self, "spring.send_echo"), round_to(lerp(bs, bs.max(-10.0), x2), 0.5));
                    let es = id(self, "echo.send_spring");
                    let cur = out[&es];
                    out.insert(es, round_to(lerp(cur, cur.max(-14.0), x2), 1.0));
                    let cur = out[&fb];
                    out.insert(fb, round_to(lerp(cur, cur.max(0.88), x2), 0.02));
                    if self.base_of("echo.shift_hz").abs() < 0.05 {
                        self.lend("echo.shift_hz");
                        out.insert(id(self, "echo.shift_hz"), 6.0);
                    }
                }
                // And the cut: three steps with next to no feedback.
                GType::CatchCut => {
                    out.insert(fb, 0.1);
                }
                GType::Wash => {
                    for sid in &send_ids {
                        let cur = out[sid];
                        out.insert(*sid, round_to(lerp(cur, -8.0, x * 2.0), 1.0));
                    }
                    let cur = out[&fb];
                    out.insert(fb, round_to(lerp(cur, 0.92, x * 2.0), 0.02));
                    if x >= 0.5 {
                        for vc in ["bass", "growl", "mid", "kick"] {
                            out.insert(id(self, &format!("{}.mute", vc)), 1.0);
                        }
                    }
                    // Every voice out for the last quarter, or for that share
                    // of a quarter that Gap between tracks keeps.
                    if x >= 1.0 - (0.25 * self.get("feel_gap").clamp(0.0, 1.0)) {
                        for vc in BAND {
                            out.insert(id(self, &format!("{}.mute", vc)), 1.0);
                        }
                        out.insert(runaway, 1.0);
                    }
                }
                GType::Arrive => {
                    let cur = out[&fb];
                    out.insert(fb, round_to(lerp(0.94, cur, x * x), 0.02));
                }
                // Mix (`x_mix`): the cuts are `mix_mute`'s. Besides them:
                GType::MixOut | GType::MixIn => {
                    for vc in BAND {
                        if mix_mute(g, vc, n) {
                            out.insert(id(self, &format!("{}.mute", vc)), 1.0);
                        }
                    }
                    let left = g.to - n;
                    let fb_was = out[&fb];
                    match (g.typ, g.val as u8) {
                        // The bridge: the chords go into the echo for
                        // their two bars, and over the second half the
                        // mix's high-pass climbs to 300 Hz. It lets go a
                        // step before the next track's first, which is
                        // the time the filter takes to come down.
                        (GType::MixOut, 1) => {
                            if (n - g.from) < 32 {
                                for k in ["stab.throw_echo", "skank.throw_echo"] {
                                    out.insert(id(self, k), 1.0);
                                }
                            }
                            if x >= 0.5 && left > 1 {
                                out.insert(sweep, round_to(60.0 * 5f64.powf(((x - 0.5) * 2.0).powf(1.35)), 1.0));
                            }
                        }
                        // The echo over the beat: what plays a tune goes
                        // further into the returns and the echo is held,
                        // as in the wash; the drums stay dry and play on.
                        (GType::MixOut, 3) => {
                            for (i, sid) in send_ids.iter().enumerate() {
                                if !SEND_KEYS[i].0.starts_with("snare") && !SEND_KEYS[i].0.starts_with("hat") {
                                    let cur = out[sid];
                                    out.insert(*sid, round_to(lerp(cur, -8.0, (x * 2.0).min(1.0)), 1.0));
                                }
                            }
                            let cur = out[&fb];
                            out.insert(fb, round_to(lerp(cur, cur.max(0.9), (x * 2.0).min(1.0)), 0.02));
                        }
                        // And let down under the next track's drums.
                        (GType::MixIn, 3) => {
                            let cur = out[&fb];
                            out.insert(fb, round_to(lerp(0.9, cur, x * x), 0.02));
                        }
                        // The stop and jump: the high-pass climbs to 500 Hz
                        // over the two bars before the stop, the last beat
                        // before it is thrown into the echo, and the echo
                        // rings through the half bar of silence.
                        (GType::MixOut, 4) => {
                            if left > 8 && left <= 40 {
                                out.insert(sweep, round_to(60.0 * (500f64 / 60.0).powf(((40 - left) as f64 / 32.0).powf(1.35)), 1.0));
                            }
                            if left > 8 && left <= 12 {
                                for k in ["snare.throw_echo", "stab.throw_echo", "skank.throw_echo"] {
                                    out.insert(id(self, k), 1.0);
                                }
                            }
                            if left <= 12 {
                                let cur = out[&fb];
                                out.insert(fb, cur.max(0.8));
                            }
                        }
                        _ => {}
                    }
                    // More echo over a mix (`x_mix_echo`; Eli, 2027-01-01:
                    // "a bit of an increase in echo just to help cover up
                    // the transition"), whatever its kind. On the way out
                    // the echo's feedback climbs over the first half to
                    // 0.55 at the least and 0.9 at the most, and the last
                    // beat's snare and hat are thrown into it (from half
                    // the dial, the last beat of every fourth bar too); on
                    // the way in it is let down under the next track.
                    let x_echo = self.get("x_mix_echo").clamp(0.0, 1.0);
                    if x_echo > 0.0 {
                        let top = fb_was.max(0.55 + (0.35 * x_echo));
                        let lift = if g.typ == GType::MixOut { lerp(fb_was, top, (x * 2.0).min(1.0)) } else { lerp(top, fb_was, x * x) };
                        let cur = out[&fb];
                        out.insert(fb, cur.max(round_to(lift, 0.02)));
                        let last_beat = left <= 4 || (x_echo >= 0.5 && (n - g.from).rem_euclid(64) >= 60);
                        if g.typ == GType::MixOut && g.val as u8 != 4 && last_beat {
                            for k in ["snare.throw_echo", "hat.throw_echo"] {
                                out.insert(id(self, k), 1.0);
                            }
                        }
                    }
                }
                // The band is out and the echo carries what the wash left,
                // into the chamber and across the gap. It never goes quiet.
                GType::Airlock => {
                    for vc in BAND {
                        out.insert(id(self, &format!("{}.mute", vc)), 1.0);
                    }
                    out.insert(fb, 0.94);
                    out.insert(id(self, "echo.send_chamber"), -10.0);
                    out.insert(id(self, "echo.send_spring"), -18.0);
                }
                _ => {}
            }
        }
        // The desk decides ("New ground", batch 6; `desired` in
        // `engine/conductor.scd` says the whole of it). The held chord
        // leads the key (`x_hold_key`): the cloud is frozen for the bar
        // before the drop and what it holds is slid to the new key over
        // the second half of it; a bar after the drop it is let go. And
        // the brake that decides the key is named for the page.
        if self.get("x_brake_key") > 0.0 || (self.get("x_hold_key") > 0.0 && self.get("x_key") > 0.0) {
            let bar = n.div_euclid(16);
            let ts = self.targets(&self.cond.script, r, true);
            let brakes = Self::brakes_of(&self.cond.script);
            let next = self.key_walk(&ts, r, bar + 1, &brakes).1.filter(|w| w.to == (bar + 1) * 16);
            let before = next.is_some();
            let w = next.or_else(|| self.key_walk(&ts, r, bar, &brakes).1.filter(|w| w.to == bar * 16));
            if let Some(w) = w {
                if w.by == 2 {
                    let d = ((w.key - w.was + 6).rem_euclid(12) - 6) as f64;
                    active.push("held chord leads the key".into());
                    out.insert(freeze, 1.0);
                    out.insert(cl_shift, if before { round_to(d * (((n.rem_euclid(16) as f64 / 16.0) - 0.5) * 2.0).clamp(0.0, 1.0), 0.25) } else { d });
                }
                if w.by == 1 {
                    active.push(if w.key == 0 {
                        "the brake takes it home".into()
                    } else {
                        format!("the brake takes it down {}", match w.key.rem_euclid(12) {
                            10 => "a tone",
                            9 => "a minor third",
                            7 => "a fourth",
                            _ => "",
                        })
                    });
                }
            }
        }
        // Builds and drops: what the build at this step does to the desk.
        let bi = self.build_info(r, n);
        if bi.active {
            if bi.manual && bi.in_break {
                active.push("build & drop".into());
            }
            for vc in BAND {
                if let Some(m) = bi.mute(vc) {
                    out.insert(id(self, &format!("{}.mute", vc)), if m { 1.0 } else { 0.0 });
                }
            }
            // Filter build (`x_build_filter`): through the build the mix's
            // high-pass climbs (to 1680 Hz at full), the snare, the stab
            // and the melodica go further into the chamber and the chamber
            // brightens by up to an octave, and the echo's feedback opens
            // toward 0.78: all let go on the drop, or at the breath.
            let bf = bi.xf;
            if bi.in_build && bf > 0.0 {
                let x2 = bi.build_prog * bi.build_prog;
                let top = clip(60.0 * 28f64.powf(bf), 60.0, 1800.0);
                out.insert(sweep, round_to(60.0 * (top / 60.0).powf(bi.build_prog.powf(1.35)), 1.0));
                let sc = id(self, "stab.send_chamber");
                let cur = out[&sc];
                out.insert(sc, round_to(lerp(cur, cur.max(-4.0), x2 * bf), 0.5));
                for k in ["snare.send_chamber", "melodica.send_chamber"] {
                    let b = self.lend(k);
                    out.insert(id(self, k), round_to(lerp(b, b.max(-4.0), x2 * bf), 0.5));
                }
                let lp = id(self, "chamber.lpf");
                let cur = match out.get(&lp) {
                    Some(v) => *v,
                    None => self.lend("chamber.lpf"),
                };
                out.insert(lp, round_to(clip(cur * 2f64.powf(0.85 * bf * x2), 500.0, 10000.0), 50.0));
                let cur = out[&fb];
                out.insert(fb, round_to(lerp(cur, cur.max(0.78), x2 * bf * 0.7), 0.02));
            }
            // The breath (`x_drop_gap`): the three returns are pulled down
            // (48 dB at full; the strips' `ride`, which costs nothing), and
            // for its last two steps the echo is all but emptied, so that
            // the build does not ring on over the drop. The dub hand
            // (`x_dub_build`) leaves the returns up by as much as it says,
            // and from half way does not empty the echo: the band is cut
            // and its tail hangs in the silence.
            // The rewind (`x_rewind`), on a share of the builds: the tape
            // brake over the build's last bar and through the breath. The
            // echo's time stretches to 2.6 times, faster and faster, so
            // what is in the loop sinks; the snare and the stab are thrown
            // in for the first half of the bar so that something is; the
            // returns stay up through the breath and the echo is not
            // emptied; and on the drop the time is let go, which is the
            // tape catching up. The clock does not move.
            let x_rw = self.get("x_rewind");
            let rw = x_rw > 0.0 && ((bi.hb * 71.3) % 1.0) < x_rw && !bi.small;
            if rw && (bi.in_gap || (bi.in_build && bi.build_step >= (bi.build_bars - 1) * 16)) {
                active.push("rewind".into());
                let x = if bi.in_gap { 1.0 } else { (((bi.build_step - ((bi.build_bars - 1) * 16)) as f64 + 1.0) / ((16 - bi.gap_steps).max(1)) as f64).min(1.0) };
                out.insert(time, round_to(step_dur * 3.0 * (1.0 + (1.6 * x * x)), 0.004));
                if !bi.in_gap && x < 0.5 {
                    for k in ["snare.throw_echo", "stab.throw_echo"] {
                        out.insert(id(self, k), 1.0);
                    }
                }
            }
            if bi.in_gap {
                let keep = if rw { 1.0 } else { bi.xd };
                for f in FX {
                    out.insert(id(self, &format!("{}.ride", f)), round_to(-48.0 * bi.xg * (1.0 - keep), 0.5));
                }
                if bi.gap_step >= (bi.gap_steps - 2) && bi.xd < 0.5 && !rw {
                    out.insert(fb, 0.15);
                }
            }
            // And the dub hand's throw: the snare, the stab and the skank
            // of the last beat before it go into the echo (three times in
            // ten the snare into the spring as well).
            if bi.in_throw {
                active.push("throw into the breath".into());
                for k in ["snare.throw_echo", "stab.throw_echo", "skank.throw_echo"] {
                    out.insert(id(self, k), 1.0);
                }
                if bi.throw_spring {
                    out.insert(id(self, "snare.throw_spring"), 1.0);
                }
            }
        }
        self.cond.last_active = active;
        out
    }

    fn ensure(&mut self, r: &Riddim, start: f64) {
        let mut key: Vec<f64> = vec![
            r.seed,
            r.script_seed.unwrap_or(-1.0),
            r.bars as f64,
            start,
            self.get("cond_density"),
            self.get("cond_wetness"),
            self.get("cond_tension"),
            self.get("lean_on"),
            round_to(self.get("feel_sparse"), 0.05),
        ];
        key.extend(r.feel.unwrap_or([-1.0; 26]));
        for m in [r.mix_in, r.mix_out] {
            key.extend(match m {
                Some(m) => [m.kind as f64, m.bars as f64, m.bpm, if m.glide { 1.0 } else { 0.0 }],
                None => [0.0; 4],
            });
        }
        for k in ["x_bass_throw", "x_kick_throw", "x_strip_sweep", "x_recede", "x_causal", "x_news_drops", "x_melodica", "x_perc", "x_sigh", "x_siren", "x_brake", "x_versions", "x_horn", "x_freeze", "x_drone", "x_stutter", "x_aux_catch", "x_mc", "x_mic_more", "x_tight_drops", "x_triplets", "x_house_chords", "x_riff_busy", "x_breakdown", "x_break", "x_break_double", "x_break_kind", "x_break_chop", "x_rave", "x_mc_fast", "x_break_set", "x_mic_inst", "x_sit_out", "x_horn_alone", "x_spotlight", "x_relay", "x_volume_story", "x_plot_twist"] {
            key.push(round_to(self.get(k), 0.02));
        }
        // (What a wide relay would pair: nought with `x_relay_wide` down.)
        key.push(if self.get("x_relay_wide") >= 0.5 {
            (if self.get("x_seq") > 0.0 { 1.0 } else { 0.0 }) + (if self.get("x_vocode_inst") > 0.0 { 2.0 } else { 0.0 })
        } else {
            0.0
        });
        // The Story dials that write the script; and, where a pass reads
        // the script's targets, what makes a drop a target.
        for k in ["x_intro", "x_arc", "x_outro", "x_motif", "x_switch"] {
            key.push(round_to(self.get(k), 0.02));
        }
        let reads = self.get("x_arc") > 0.0 || self.get("x_switch") > 0.0;
        key.push(if reads && ["x_snare_build", "x_build_filter", "x_pitch_riser", "x_drop_gap", "x_drop_impact"].iter().any(|k| self.get(k) > 0.0) { 1.0 } else { 0.0 });
        key.push(if reads && self.get("x_dub_build") >= 0.5 { 1.0 } else { 0.0 });
        key.push(if reads { round_to(self.get("x_drop_trip"), 0.02) } else { 0.0 });
        // The swells: the colour dial, and which of the effects are up.
        if self.get("x_fx_colour") > 0.0 {
            key.push(round_to(self.get("x_fx_colour"), 0.02));
            key.extend(WANDER.iter().map(|w| if w.2.is_some() && self.wander_on(w.0) { 1.0 } else { 0.0 }));
        } else {
            key.push(0.0);
        }
        // (The tease: whether it is up, which is written into the script.
        // How loud is read as it plays.)
        key.push(if self.get("x_mix_tease") > 0.0 { 1.0 } else { 0.0 });
        if Some(&key) != self.cond.script_key.as_ref() {
            // The lean is read here and held for the life of the script.
            self.cond.lean_snap = if self.get("lean_on") > 0.5 { (self.get("lean_density"), self.get("lean_wetness"), self.get("lean_tension")) } else { (0.0, 0.0, 0.0) };
            let mut script = self.make_script(r, start);
            self.cond.tease_next = self.tease_into(&mut script, r, start);
            self.cond.script = Rc::new(script);
            self.cond.script_key = Some(key);
        }
    }

    /// Put back every borrowed control that `want` no longer plays (all of
    /// them with no `want`), `when` seconds from now.
    fn give_back(&mut self, want: Option<&BTreeMap<usize, f64>>, when: f64) {
        let keys: Vec<usize> = self.cond.base.keys().copied().collect();
        for key in keys {
            if want.map(|w| !w.contains_key(&key)).unwrap_or(true) {
                let val = self.cond.base[&key];
                let mine = !self.cond.overrides.contains(&key);
                self.cond.base.remove(&key);
                self.cond.owned.remove(&key);
                self.cond.applied.remove(&key);
                self.cond.overrides.remove(&key);
                // A hand that moved it meanwhile has already put it where
                // it wants it.
                if mine {
                    if when <= 0.0 {
                        self.set(key, val);
                    } else {
                        self.cond.restoring.insert(key, val);
                        let epoch = self.cond.epoch;
                        self.sched(when + 0.02, Action::Restore { id: key, val, epoch });
                    }
                }
            }
        }
    }

    pub(crate) fn rides_home(&mut self) {
        for vc in BAND.iter().chain(FX.iter()) {
            self.set_key(&format!("{}.ride", vc), 0.0);
        }
    }

    /// Called by the sequencer for every step, and when the band starts
    /// and stops. `when` is seconds from now.
    pub fn cond_hook(&mut self, r: &Rc<Riddim>, n: Hook, when: f64) {
        match n {
            Hook::Stop => {
                // Let go of everything momentary and bring the band back.
                let keys: Vec<usize> = self.cond.applied.keys().copied().collect();
                for key in keys {
                    let name = &self.desk.params[key].key;
                    if name.ends_with(".mute") || name.contains("throw_") || name == "echo.runaway" || name == "cloud.freeze" || name == "cloud.shift" {
                        self.set(key, 0.0);
                    }
                }
                self.cond.epoch += 1;
                self.set_key("bus_sweep", 20.0);
                self.set_key("room_on", 0.0);
                // Stopped in a wash, an airlock or an arrival, the echo is
                // fed back at 0.92 and over and would turn for minutes:
                // down to the most it has in the body of a riddim.
                if self.get("echo.fb") > 0.72 {
                    self.set_key("echo.fb", 0.72);
                }
                self.rides_home();
                self.cond.manual_builds.clear();
                // What was on its way back goes back now.
                let rest: Vec<(usize, f64)> = self.cond.restoring.iter().map(|(k, v)| (*k, *v)).collect();
                for (k, v) in rest {
                    self.set(k, v);
                }
                self.cond.restoring.clear();
                self.give_back(None, 0.0);
                self.cond.applied.clear();
                self.cond.overrides.clear();
                self.cond.last_active.clear();
            }
            Hook::Start => self.cond.applied.clear(),
            Hook::Step(n) => {
                if self.auto() {
                    let start = self.seq.riddim_start;
                    let epoch = self.cond.epoch;
                    self.ensure(r, start);
                    let want = self.desired(r, start, n);
                    // Put the desk where the script says, `when` from now.
                    let sweep_id = self.desk.index.get("bus_sweep").copied();
                    for (key, val) in want.iter() {
                        self.cond.owned.insert(*key);
                        if !self.cond.overrides.contains(key) && self.cond.applied.get(key) != Some(val) {
                            // The low voices are let back in a moment
                            // before their step: a cut that opens with the
                            // note takes the front off it.
                            let early = *val == 0.0 && self.cond.applied.get(key) == Some(&1.0) && ["bass.mute", "growl.mute", "mid.mute", "kick.mute"].contains(&self.desk.params[*key].key.as_str());
                            // The whole mix's high-pass lets go ahead of
                            // its step too, by the time the desk's filter
                            // takes to come down: let go on the step, it
                            // took the front off the one (conductor.scd).
                            let open = Some(*key) == sweep_id && *val <= 20.0 && self.cond.applied.get(key).is_some_and(|was| *was > 20.0);
                            let ahead = if early { UNMUTE_EARLY } else if open { SWEEP_EARLY.min(self.seq.step_dur * 0.75) } else { 0.0 };
                            self.cond.applied.insert(*key, *val);
                            self.sched((when - ahead).max(0.0), Action::CondSet { id: *key, val: *val, epoch });
                        }
                    }
                    if !self.cond.base.is_empty() {
                        self.give_back(Some(&want), when);
                    }
                    let script = self.cond.script.clone();
                    for g in script.iter().filter(|g| g.from == n) {
                        match g.typ {
                            // (Not on a drop that has its own crash: `x_drop_impact`.
                            // Under the dub hand, from half way, the spring
                            // is struck all the same.)
                            GType::Strike => {
                                let bi = self.build_info(r, n);
                                if !(bi.drop_now && bi.xi > 0.3 && bi.xd < 0.5) {
                                    self.sched(when, Action::Strike { epoch });
                                }
                            }
                            GType::Mic => self.mic_play(g.a.unwrap_or(0.0), g.b.unwrap_or(0.0), when, None),
                            GType::News => {
                                let chord = r.chord_at(n.div_euclid(16)).clone();
                                let hz = self.chord_hz(r, &chord, 55, 4);
                                self.news_play(g.a.unwrap_or(0.0), &hz, when, g.b.unwrap_or(-1.0), None);
                            }
                            _ => {}
                        }
                    }
                } else if !self.cond.base.is_empty() || !self.cond.restoring.is_empty() {
                    // The conductor was switched off with something borrowed.
                    let rest: Vec<(usize, f64)> = self.cond.restoring.iter().map(|(k, v)| (*k, *v)).collect();
                    for (k, v) in rest {
                        self.set(k, v);
                    }
                    self.cond.restoring.clear();
                    self.give_back(None, 0.0);
                    self.rides_home();
                }
            }
        }
    }

    /// Drop boundary cues for `x_riser`: (ret_in_4, ret_in_2, ret_now, in_riser, near_drop, auto).
    pub fn drop_info(&self, bar: i64) -> (bool, bool, bool, bool, bool, bool) {
        if !self.auto() {
            return (false, false, false, false, false, false);
        }
        let b16 = bar * 16;
        let is_drop = |g: &&Gesture| g.typ == GType::Mute && g.name != "clearsub" && !g.name.starts_with("outro") && (g.to - g.from) >= 32;
        let ret_in_4 = self.cond.script.iter().filter(is_drop).any(|g| (g.to - g.from) >= 64 && g.to == b16 + 64);
        let ret_in_2 = self.cond.script.iter().filter(is_drop).any(|g| (g.to - g.from) < 64 && g.to == b16 + 32);
        let ret_now = self.cond.script.iter().filter(is_drop).any(|g| g.to == b16);
        let in_riser = self.cond.script.iter().filter(is_drop).any(|g| {
            let span = if (g.to - g.from) >= 64 { 64 } else { 32 };
            b16 >= (g.to - span) && b16 < g.to
        });
        let near_drop = self.cond.script.iter().filter(is_drop).any(|g| (g.to >= b16 - 64 && g.to <= b16 + 128) || g.from == b16 + 64);
        (ret_in_4, ret_in_2, ret_now, in_riser, near_drop, true)
    }

    /// Whether a strip is cut at step n: by the script where the conductor
    /// has the mute, by the desk where a hand has it or the conductor is
    /// off. (The desk itself is a lookahead behind: asked for a step being
    /// scheduled, it would answer for the bar before.)
    pub fn muted_at(&self, voice: &str, n: i64) -> bool {
        let id = self.desk.id(&format!("{}.mute", voice));
        if !self.auto() || self.cond.overrides.contains(&id) {
            return self.desk.values[id] > 0.5;
        }
        if let Some(r) = self.seq.riddim.clone() {
            if let Some(m) = self.build_info(&r, n).mute(voice) {
                return m;
            }
        }
        self.cond.script.iter().any(|g| {
            if !(n >= g.from && n < g.to) {
                return false;
            }
            let x = (n - g.from) as f64 / ((g.to - g.from).max(1)) as f64;
            match g.typ {
                GType::Mute => g.voices.iter().any(|v| *v == voice),
                GType::MixOut | GType::MixIn => mix_mute(g, voice, n),
                GType::Wash => x >= 1.0 - (0.25 * self.get("feel_gap").clamp(0.0, 1.0)) || (x >= 0.5 && ["bass", "growl", "mid", "kick"].contains(&voice)),
                GType::Airlock => true,
                _ => false,
            }
        })
    }

    /// The tease (`x_mix_tease`; spec.md, "Mix between tracks"): where a
    /// track leaves by a drum bridge, the next track's first hook (the
    /// first reveal of its script that is a melodica, a horn or a sigh,
    /// and two bars or more) is written on the way out: which voice, its
    /// `a`, and the step of the next track it begins on (the gesture's
    /// `b`). The sequencer plays it over the bridge's last bars
    /// (`tease_from`) from the next track's own record, in its key, and
    /// `mix_mute` lets that voice's strip through there. Answers the next
    /// track, or None where nothing is teased: the dial at rest, another
    /// kind of mix, a next track with no such visitor.
    pub fn tease_into(&mut self, script: &mut [Gesture], r: &Riddim, start: f64) -> Option<Rc<Riddim>> {
        if self.get("x_mix_tease") <= 0.0 || !r.mix_out.is_some_and(|m| m.kind == 1) {
            return None;
        }
        let end = start + r.seconds();
        let e = self.find(end + 1.0);
        if e.riddim.mix_in.is_none() || (e.start - end).abs() > 0.5 {
            return None;
        }
        let theirs = self.make_script(&e.riddim, e.start);
        let hook = theirs.iter().filter(|g| g.typ == GType::Reveal && g.voice.is_some_and(|v| TEASED.contains(&v)) && (g.to - g.from) >= 32).min_by_key(|g| (g.from, g.id))?;
        let g = script.iter_mut().find(|g| g.typ == GType::MixOut)?;
        g.voice = hook.voice;
        g.a = hook.a;
        g.b = Some(hook.from as f64);
        g.name = format!("{}, and the next track's {}", g.name, hook.voice.unwrap_or(""));
        Some(e.riddim.clone())
    }
    /// The tease at step n: the way out that has one, where n is in its
    /// bars, and the next track.
    pub fn tease_at(&self, n: i64) -> Option<(Gesture, Rc<Riddim>)> {
        if !self.auto() || self.get("x_mix_tease") <= 0.0 {
            return None;
        }
        let next = self.cond.tease_next.clone()?;
        let g = self.cond.script.iter().find(|g| g.typ == GType::MixOut && g.voice.is_some() && n >= tease_from(g) && n < g.to)?;
        Some((g.clone(), next))
    }

    /// The script for the riddim in play, without playing the desk.
    pub fn cond_ensure(&mut self, r: &Rc<Riddim>) {
        if self.auto() {
            let start = self.seq.riddim_start;
            self.ensure(r, start);
        }
    }

    /// True in the first beat after a bass drop ends, for "Now playing".
    pub fn is_bass_return(&self, n: i64) -> bool {
        if !self.auto() {
            return false;
        }
        if self.cond.script.iter().any(|g| g.typ == GType::Mute && g.name != "clearsub" && g.voices.contains(&"bass") && n >= g.to && n < g.to + 4) {
            return true;
        }
        match self.seq.riddim.clone() {
            Some(r) => {
                let bi = self.build_info(&r, n);
                bi.in_peak && bi.is_floor && bi.since_drop < 4
            }
            None => false,
        }
    }

    /// The reveals in the script at step n, for the sequencer, which plays
    /// the visitors' notes. None with the conductor off.
    /// A relay's waiting part at a step (`x_relay_wide`): 1 the acid line,
    /// 2 the vocoder as an instrument, 0 neither.
    pub fn hold_at(&self, n: i64) -> usize {
        if self.auto() {
            self.cond.script.iter().find(|g| g.typ == GType::Hold && n >= g.from && n < g.to).map_or(0, |g| g.val as usize)
        } else {
            0
        }
    }
    /// Whether the wash that ends the riddim has begun.
    pub fn wash_at(&self, n: i64) -> bool {
        self.auto() && self.cond.script.iter().any(|g| g.typ == GType::Wash && n >= g.from && n < g.to)
    }
    /// Story 2.0: how the drums are flipped at a step (0 not, 1 at half
    /// the pace, 2 a hat between every two).
    pub fn flip_at(&self, n: i64) -> usize {
        if self.auto() {
            self.cond.script.iter().find(|g| g.typ == GType::Flip && n >= g.from && n < g.to).map_or(0, |g| g.val as usize)
        } else {
            0
        }
    }
    /// Whether a throw into the echo lands half a bar after step `n`: the
    /// tape's backwards ghost (`x_tape_ghost`) starts here.
    pub fn ghost_at(&self, n: i64) -> bool {
        self.throw_in(n, 8)
    }
    /// A throw into the echo starts `ahead` steps from `n`.
    pub fn throw_in(&self, n: i64, ahead: i64) -> bool {
        self.auto()
            && self.cond.script.iter().any(|g| {
                g.typ == GType::Throw && g.name != "feed" && g.name != "brake feed" && g.key.as_deref().map(|k| k.ends_with("throw_echo")).unwrap_or(false) && g.from + 1 == n + ahead
            })
    }
    /// And the names of this pass's moves in play, for "Now playing".
    pub fn story2_at(&self, n: i64) -> Vec<String> {
        if !self.auto() {
            return vec![];
        }
        let mut v: Vec<String> = self
            .cond
            .script
            .iter()
            .filter(|g| (matches!(g.typ, GType::Ride | GType::Flip | GType::Hold) || g.name.starts_with("second act") || g.name.starts_with("third act")) && n >= g.from && n < g.to)
            .map(|g| g.name.clone())
            .collect();
        v.sort();
        v.dedup();
        v
    }
    pub fn reveals_at(&self, n: i64) -> Vec<Gesture> {
        if self.auto() {
            self.cond.script.iter().filter(|g| g.typ == GType::Reveal && n >= g.from && n < g.to).cloned().collect()
        } else {
            vec![]
        }
    }

    /// A control moved from the page is the hand's until given back. A
    /// throw or a runaway is given back when it is let go.
    pub fn cond_on_manual(&mut self, key: usize, val: f64) {
        // A hand on a control that was on its way back: it stays where the
        // hand puts it.
        self.cond.restoring.remove(&key);
        if self.cond.owned.contains(&key) && self.seq.running && self.auto() {
            let name = &self.desk.params[key].key;
            if (name.contains("throw_") || name == "echo.runaway") && val == 0.0 {
                self.cond.overrides.remove(&key);
                self.cond.applied.remove(&key);
            } else {
                self.cond.overrides.insert(key);
                // A borrowed control goes back to where the hand has now
                // put it.
                if let Some(b) = self.cond.base.get_mut(&key) {
                    *b = val;
                }
            }
        }
    }
    /// What the conductor is playing now (not saved as tuning).
    pub fn cond_held(&self) -> BTreeSet<usize> {
        if self.seq.running && self.auto() {
            self.cond.owned.iter().filter(|k| !self.cond.overrides.contains(k)).copied().collect()
        } else {
            BTreeSet::new()
        }
    }
    /// The station moves a control the conductor has borrowed: where it
    /// rests is now there.
    pub fn cond_rebase(&mut self, key: usize, val: f64) -> bool {
        self.cond.restoring.remove(&key);
        if let Some(b) = self.cond.base.get_mut(&key) {
            *b = val;
            true
        } else {
            false
        }
    }
    /// Whether the conductor holds a throw or a runaway open.
    pub fn cond_holds(&self, key: usize) -> bool {
        self.seq.running && self.auto() && !self.cond.overrides.contains(&key) && self.cond.applied.get(&key) == Some(&1.0)
    }
    /// Another riddim takes over in the middle of things (a preset was
    /// loaded, a dial re-dealt the day, the clock was moved). Moves already
    /// scheduled for the old one would land after the first moves of the
    /// new one, and leave a control where a gesture had it (a freeze, a
    /// runaway, the sweep) with nothing to put it back. So they are
    /// cancelled, and the next step sets everything.
    pub fn cond_jump(&mut self) {
        self.cond.manual_builds.clear();
        self.cond.epoch += 1;
        let rest: Vec<(usize, f64)> = self.cond.restoring.iter().map(|(k, v)| (*k, *v)).collect();
        for (k, v) in rest {
            self.set(k, v);
        }
        self.cond.restoring.clear();
        self.cond.applied.clear();
    }
    /// The time of the steps has moved under a riddim in play: see
    /// `\remap` in `engine/conductor.scd`. A Build & drop in hand stays.
    pub fn cond_remap(&mut self) {
        let builds = std::mem::take(&mut self.cond.manual_builds);
        self.cond_jump();
        self.cond.manual_builds = builds;
    }
    pub fn cond_on_reset(&mut self) {
        self.cond.overrides.clear();
        self.cond.applied.clear();
        // Everything is back at its saved value: borrow afresh, and
        // nothing already on its way to the desk may land on it.
        self.cond.base.clear();
        self.cond.restoring.clear();
        // (And nothing is the conductor's until it borrows again: see
        // `onReset` in `engine/conductor.scd`.)
        self.cond.owned.clear();
        self.cond.epoch += 1;
        self.rides_home();
        self.cond.manual_builds.clear();
        self.set_key("cloud.freeze", 0.0);
        self.set_key("cloud.shift", 0.0);
        self.set_key("cloud_freeze_now", 0.0);
    }
    pub fn cond_giveback(&mut self) {
        self.cond.overrides.clear();
        self.cond.applied.clear();
        self.send_cond();
    }

    pub fn send_cond(&mut self) {
        let v = self.cond.last_vars;
        let m = format!(
            "{{\"t\":\"cond\",\"cond\":{{\"auto\":{},\"overrides\":{},\"density\":{},\"wetness\":{},\"tension\":{},\"version\":{},\"gestures\":{},\"hands\":{},\"lean\":{},\"track\":{}}}}}",
            if self.auto() { 1 } else { 0 },
            self.cond.overrides.len(),
            jnum(round_to(v.d, 0.01)),
            jnum(round_to(v.w, 0.01)),
            jnum(round_to(v.t, 0.01)),
            v.version,
            jstr(&self.cond.last_active.join(", ")),
            // Which controls are in the hand, for the board's marks.
            jstr(&self.cond.overrides.iter().map(|k| self.desk.params[*k].key.as_str()).collect::<Vec<_>>().join(",")),
            // Which dials lean on this riddim (Between tracks), and how, in words.
            jstr(&self.lean.map.keys().map(|k| self.desk.params[*k].key.as_str()).collect::<Vec<_>>().join(",")),
            jstr(&self.lean.text)
        );
        self.push_cond(m);
    }

    /// Everything that is decided ahead for the riddim at the clock's
    /// moment: its record, every block of the plan with its phrases in
    /// full, and every gesture of the script, as `/sd/dev/dump` posts
    /// them. Two dumps of the same moment that match line for line are the
    /// same music.
    pub fn dump(&mut self, now: f64) -> Vec<String> {
        let pick = self.schedule(now);
        let r = pick.riddim.clone();
        // (Between tracks: the riddim's lean goes on the desk for the dump,
        // as it does when the riddim starts, and is posted at the end.)
        self.riddim_dials(&pick, true, false);
        let mut sc = self.make_script(&r, pick.start);
        self.tease_into(&mut sc, &r, pick.start);
        let mut out = Vec::new();
        let fmt = |pat: Option<&Pattern>, w: usize| -> String {
            match pat {
                None => String::new(),
                Some(p) => p
                    .iter()
                    .map(|bar| bar.iter().map(|e| e[..w].iter().map(|x| sc_float(round_to(*x, 0.01))).collect::<Vec<_>>().join(":")).collect::<Vec<_>>().join(" "))
                    .collect::<Vec<_>>()
                    .join(" / "),
            }
        };
        let list = |v: &[String]| if v.is_empty() { "[  ]".to_string() } else { format!("[ {} ]", v.join(", ")) };
        let chords: Vec<String> = r.chords.iter().map(|c| list(&c.iter().map(|x| x.to_string()).collect::<Vec<_>>())).collect();
        out.push(format!(
            "DUMP riddim seed {} root {} mode {} bpm {} bars {} airlock {} {} swing {} lag {} chords {} {}",
            r.seed as i64,
            r.root,
            r.mode.name(),
            if r.hand { format!("{}", r.bpm as i64) } else { sc_float(r.bpm) },
            r.bars,
            r.airlock,
            r.skeleton.name(),
            sc_float(r.swing),
            sc_float(r.lag),
            list(&chords),
            list(&r.chord_bars.iter().map(|x| x.to_string()).collect::<Vec<_>>())
        ));
        for v in ["kick", "snare", "hat", "skank", "organ", "stab"] {
            out.push(format!("DUMP {} {}", v, fmt(r.pattern(v), width(v))));
        }
        // The kick in the second and last thirds, where `x_kick_ver` has
        // changed it.
        if self.get("x_kick_ver") > 0.0 {
            let total = r.bars - r.airlock;
            for ver in [1i64, 2] {
                let kp = self.kick_for(&r, ((total * ver) as f64 / 3.0).ceil() as i64);
                out.push(format!("DUMP kick in third {} {}", ver + 1, match &kp {
                    None => "as written".to_string(),
                    Some(p) => fmt(Some(p), 2),
                }));
            }
        }
        for (k, b) in r.plan.iter().enumerate() {
            out.push(format!(
                "DUMP plan {} {} dyn {} lean {} off {} | {} | mid {}",
                k,
                b.label,
                if b.dyn_ == 1.0 { "1".to_string() } else { sc_float(b.dyn_) },
                b.lean,
                list(&b.off.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
                fmt(r.bass_phrases.get(b.bass), 5),
                fmt(r.mid_phrases.get(b.bass).and_then(|m| m.as_ref()), 5)
            ));
        }
        // (Switch-up, `x_switch`: every chapter's second phrase. Nothing
        // is posted with the dial at rest.)
        if self.get("x_switch") > 0.0 {
            for (k, p) in r.switches.iter().enumerate() {
                out.push(format!("DUMP switch {} | {}", k, fmt(Some(p), 5)));
            }
        }
        let mut sorted: Vec<&Gesture> = sc.iter().collect();
        sorted.sort_by(|a, b| a.from.cmp(&b.from).then_with(|| a.name.cmp(&b.name)).then_with(|| a.to.cmp(&b.to)));
        for g in sorted {
            let voices = if g.typ == GType::Mute || g.typ == GType::Recede || g.typ == GType::Breakdown || g.typ == GType::Ride { list(&g.voices.iter().map(|s| s.to_string()).collect::<Vec<_>>()) } else { String::new() };
            let num = g.factor.or(g.top).or(g.bend).map(sc_float).unwrap_or_default();
            // (A breakdown's build and flavour: nothing more on any other line.)
            let more = g.build_from.map(|b| format!(" build {} flavor {}", b, g.flavor)).unwrap_or_default();
            out.push(format!(
                "DUMP gesture {} {} {} {}-{} {} {} {} {}{}",
                g.typ.name(),
                g.name,
                g.key.clone().unwrap_or_default(),
                g.from,
                g.to,
                voices,
                num,
                g.a.map(sc_float).unwrap_or_default(),
                g.b.map(sc_float).unwrap_or_default(),
                more
            ));
        }
        // (Key change, `x_key`: every bar the key changes at, and the key
        // from there. Nothing is posted with the dial at rest.)
        if (self.get("x_key") > 0.0 || self.get("x_brake_key") > 0.0) && self.auto() {
            let ts = self.targets(&sc, &r, false);
            let brakes = Self::brakes_of(&sc);
            let mut was = 0;
            for b in 0..r.bars {
                let k = self.key_of(&ts, &r, b, &brakes);
                if k != was {
                    out.push(format!("DUMP key bar {} semis {}", b, k));
                    was = k;
                }
            }
        }
        let mut leant: Vec<usize> = (0..crate::music::lean::LEAN_N).map(|i| self.desk.id(crate::music::lean::lean_dial(i).key)).filter(|id| self.lean.map.contains_key(id)).collect();
        // (And the dials that wander and are not on the lean's list.)
        for w in crate::music::lean::WANDER.iter() {
            let id = self.desk.id(w.key);
            if self.lean.map.contains_key(&id) && !leant.contains(&id) {
                leant.push(id);
            }
        }
        for id in &leant {
            out.push(format!("DUMP lean {} {}", self.desk.params[*id].key, sc_float(round_to(self.desk.values[*id], 0.0001))));
        }
        if !leant.is_empty() {
            out.push(format!("DUMP this track: {}", self.lean.text));
        }
        self.lean_clear();
        out.push("DUMP end".into());
        out
    }
}
