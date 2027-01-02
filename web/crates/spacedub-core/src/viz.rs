//! The visualizer's telemetry (VISUALIZER_SPEC.md, section 11): a small
//! clock that is always on (`viz_clock`), and the score of the riddim in
//! play (`viz_score`), which is made only when a page asks for it
//! (`viz_get`).
//!
//! None of it is heard. Nothing here draws a random number, sends the
//! engine an event or moves a dial, and the score is read from what the
//! sequencer and the conductor have already decided: it never makes the
//! script or the map of time again, since the moment those are made is
//! part of the music.
//!
//! The score is written from a list of fields and never from a gesture at
//! large (section 10.4): numbers, booleans, and names out of the engine's
//! own fixed lists. A gesture's name, its dial, a block's label, the
//! riddim's name and anything of a recording or a headline stay here.

use crate::controller::Controller;
use crate::events::strip_names;
use crate::music::conductor::{GType, Gesture};
use crate::music::riddim::{Mode, Pattern, Riddim};
use crate::music::seq::{Warp, LATENCY};
use std::rc::Rc;

/// The dials a build, a key or a half-time peak is resolved from without
/// the script being made again: a move of one is a new revision.
/// And the dials the drums as played are read from (`drums_at`).
const KEY_DIALS: [&str; 23] = [
    "x_snare_build", "x_build_filter", "x_pitch_riser", "x_drop_gap", "x_drop_impact", "x_dub_build", "x_once", "x_arc", "x_key", "x_brake_key", "x_hold_key", "x_key_move", "x_half_drop",
    "x_kick_ver", "x_beatless", "x_switch", "x_break", "x_break_kind", "x_break_set", "x_break_double", "x_break_chop", "x_break_squash", "x_break_clap",
];

/// What a score would say, cheaply (section 11.3): the riddim and its
/// start, and the riddim, the script and the map of time by identity
/// (each is kept here, so that its place in memory cannot be given to
/// another: one made again is always another), the builds
/// asked for by hand, and `KEY_DIALS`.
struct VizKey {
    riddim: Rc<Riddim>,
    seed: f64,
    start: f64,
    bars: i64,
    bpm: f64,
    feel: Option<[f64; 26]>,
    auto: bool,
    script: Rc<Vec<Gesture>>,
    manual: Vec<(i64, i64, bool)>,
    warp: Option<Rc<Warp>>,
    dials: [f64; 23],
}
impl VizKey {
    fn same(&self, o: &VizKey) -> bool {
        Rc::ptr_eq(&self.riddim, &o.riddim)
            && self.seed == o.seed
            && self.start == o.start
            && self.bars == o.bars
            && self.bpm == o.bpm
            && self.feel == o.feel
            && self.auto == o.auto
            && Rc::ptr_eq(&self.script, &o.script)
            && self.manual == o.manual
            && match (&self.warp, &o.warp) {
                (None, None) => true,
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                _ => false,
            }
            && self.dials == o.dials
    }
}

/// The last clock sent.
struct Sent {
    rev: u32,
    playing: bool,
    rel: f64,
    frame: f64,
    wall: f64,
    mono: f64,
}

pub struct VizState {
    /// A random positive 31-bit integer for this engine's life.
    pub session: u32,
    /// The score's revision within the session, from 1.
    pub rev: u32,
    key: Option<VizKey>,
    sent: Option<Sent>,
}

fn mix31(mut z: u64) -> u32 {
    // (splitmix64's finish: one number in, one out, and no stream of the
    // music's touched.)
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z & 0x7FFF_FFFF) as u32).max(1)
}

impl VizState {
    /// `seed` is the configuration's (the page draws one for every boot).
    /// Where it is the default, 1, the session is taken from the clocks
    /// at `begin`.
    pub fn new(seed: u64) -> VizState {
        VizState { session: if seed == 1 { 0 } else { mix31(seed) }, rev: 1, key: None, sent: None }
    }
}

/// A number to `places` places, as short as it can be written.
fn num(x: f64, places: usize) -> String {
    if !x.is_finite() {
        return "null".into();
    }
    let q = 10f64.powi(places as i32);
    let mut s = format!("{:.*}", places, ((x * q) + 0.5).floor() / q);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        s = "0".into();
    }
    s
}
fn n3(x: f64) -> String {
    num(x, 3)
}
fn list(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(","))
}
/// A pattern: bars of events, the first `w` numbers of each.
fn pat(p: &Pattern, w: usize) -> String {
    list(p.iter().map(|bar| list(bar.iter().map(|e| list(e[..w].iter().map(|x| n3(*x)))))))
}
/// `offMask`: 1 bass, 2 kick, 4 snare, 8 hat, 16 stab, 32 skank, 64 organ.
fn off_mask(off: &[&str]) -> u32 {
    const BITS: [&str; 7] = ["bass", "kick", "snare", "hat", "stab", "skank", "organ"];
    off.iter().filter_map(|v| BITS.iter().position(|b| b == v)).fold(0, |m, i| m | (1 << i))
}

/// A strip's or a visitor's name out of the engine's own list, or None.
/// (`micinst` is the voice played as an instrument: a visitor, with no
/// strip of its own name.)
pub fn viz_voice(v: &str) -> Option<&'static str> {
    if v == "micinst" {
        return Some("micinst");
    }
    strip_names().into_iter().find(|n| *n == v)
}

/// One gesture, from the list of section 11.1 and nothing else; None for
/// a `set`.
fn gesture_json(g: &Gesture) -> Option<(i64, i64, &'static str, &'static str, String)> {
    if g.typ == GType::Set {
        return None;
    }
    let t = g.typ.name();
    let mut f = vec![format!("\"t\":\"{}\"", t), format!("\"f\":{}", g.from), format!("\"e\":{}", g.to)];
    let mut v = "";
    // (A recording and a headline: where and how long, and no more.)
    if g.typ != GType::Mic && g.typ != GType::News {
        let one = match (g.voice, g.voices.as_slice()) {
            (Some(x), _) => Some(x),
            (None, [x]) => Some(*x),
            _ => None,
        };
        if let Some(name) = one.and_then(viz_voice) {
            v = name;
            f.push(format!("\"v\":\"{}\"", name));
        }
        match g.typ {
            GType::Breakdown => {
                f.push(format!("\"bf\":{}", g.build_from.unwrap_or(g.from)));
                f.push(format!("\"fl\":{}", g.flavor));
            }
            GType::Brake => {
                if let Some(b) = g.bend {
                    f.push(format!("\"d\":{}", n3(b)));
                }
            }
            GType::Recede => f.push(format!("\"d\":{}", n3(g.depth))),
            GType::Flip | GType::Hold => f.push(format!("\"m\":{}", g.val as i64)),
            GType::Ride => {
                if g.name == "fakeout drop" {
                    f.push("\"k\":1".into());
                }
            }
            GType::Mute => f.push(format!("\"n\":{}", g.voices.len())),
            _ => {}
        }
    }
    Some((g.from, g.to, t, v, format!("{{{}}}", f.join(","))))
}

impl Controller {
    /// The session, where the configuration had nothing to make one of.
    pub(crate) fn viz_begin(&mut self) {
        if self.viz.session == 0 {
            self.viz.session = mix31(self.wall.to_bits() ^ self.mono.to_bits().rotate_left(29));
        }
    }

    /// The script in hand is the conductor's for the riddim the sequencer
    /// has (it is made at a step, and between riddims it is the last one's).
    fn viz_script_ok(&self, r: &Riddim) -> bool {
        self.auto() && self.cond.script_key.as_ref().is_some_and(|k| k.len() > 3 && k[0] == r.seed && k[3] == self.seq.riddim_start)
    }

    /// Compare what a score would say with what it said last, and count a
    /// revision where it differs. Called where the band is reported, and
    /// before a clock or a score goes out.
    pub(crate) fn viz_check(&mut self) {
        let Some(r) = self.seq.riddim.clone() else { return };
        let mut dials = [0.0; 23];
        for (i, k) in KEY_DIALS.iter().enumerate() {
            dials[i] = self.get(k);
        }
        let key = VizKey {
            seed: r.seed,
            bars: r.bars,
            bpm: r.bpm,
            feel: r.feel,
            riddim: r,
            start: self.seq.riddim_start,
            auto: self.auto(),
            script: self.cond.script.clone(),
            manual: self.cond.manual_builds.iter().map(|m| (m.from, m.to, m.demo)).collect(),
            warp: self.seq.warp.clone(),
            dials,
        };
        if let Some(old) = &self.viz.key {
            if !old.same(&key) {
                self.viz.rev = self.viz.rev.wrapping_add(1).max(1);
            }
        }
        self.viz.key = Some(key);
    }

    /// The clock: about four times a second, and at once when the
    /// revision or the band's running changes or the place in the riddim
    /// jumps (Skip, Broadcast, a new riddim, the sound back after a
    /// pause). `rel` is what is heard at the engine's output at `frame`:
    /// the sequencer's now less the riddim's start, less the lead every
    /// note is sent with.
    pub(crate) fn viz_clock(&mut self) {
        if self.seq.riddim.is_none() {
            return;
        }
        let playing = self.seq.running;
        let rel = self.seq_now() - self.seq.riddim_start - LATENCY;
        let due = match &self.viz.sent {
            None => true,
            Some(s) => {
                // (Running, the clock is the engine's frames; stopped, the
                // wall clock.)
                let dt = if playing { (self.frame - s.frame) / self.sr } else { self.wall - s.wall };
                playing != s.playing || self.viz.rev != s.rev || (self.mono - s.mono) >= 0.25 || self.mono < s.mono || (rel - (s.rel + dt)).abs() > 0.03
            }
        };
        if !due {
            return;
        }
        self.viz_check();
        self.msgs.push(format!(
            "{{\"t\":\"viz_clock\",\"s\":{},\"rev\":{},\"playing\":{},\"rel\":{},\"frame\":{}}}",
            self.viz.session,
            self.viz.rev,
            if playing { 1 } else { 0 },
            num(rel, 4),
            self.frame.max(0.0) as u64
        ));
        self.viz.sent = Some(Sent { rev: self.viz.rev, playing, rel, frame: self.frame, wall: self.wall, mono: self.mono });
    }

    /// `viz_get`: the score of the riddim the sequencer has, on one line.
    pub(crate) fn viz_get(&mut self) {
        self.viz_check();
        let score = self.viz_score_json().unwrap_or_else(|| "null".into());
        self.msgs.push(format!("{{\"t\":\"viz_score\",\"score\":{}}}", score));
    }

    /// The score (section 11.1), or None before there is a riddim. One
    /// line, no spaces. Read only.
    pub fn viz_score_json(&self) -> Option<String> {
        let r = self.seq.riddim.as_ref()?;
        let scripted = self.viz_script_ok(r);
        // (With the conductor on and its script another riddim's, nothing
        // of the script is said; with it off, only the builds asked for
        // by hand are left, which `viz_builds` knows.)
        let stale = self.auto() && !scripted;
        let keys = if stale { vec![] } else { self.viz_keys(r) };
        let builds = if stale { vec![] } else { self.viz_builds(r) };
        let warp = match &self.seq.warp {
            None => "[]".to_string(),
            Some(w) => list(w.pts.iter().map(|p| format!("[{},{}]", p.0 as i64, num(p.1, 6)))),
        };
        // The plan: blocks of eight bars, the last one to the riddim's end
        // (`block_at` holds the last for every bar after it).
        let n_plan = r.plan.len();
        let blocks = list(r.plan.iter().enumerate().filter(|(k, _)| (*k as i64 * 8) < r.bars).map(|(k, b)| {
            let from = k as i64 * 8;
            let len = if k + 1 == n_plan { r.bars - from } else { 8.min(r.bars - from) };
            format!("[{},{},{},{},{},{}]", from, len, b.chap, b.bass, n3(b.dyn_), off_mask(&b.off))
        }));
        let bass = if r.bass_phrases.is_empty() { list(std::iter::once(pat(&r.bass, 5))) } else { list(r.bass_phrases.iter().map(|p| pat(p, 5))) };
        let builds = list(builds.iter().map(|b| {
            format!(
                "{{\"f\":{},\"bf\":{},\"to\":{},\"pe\":{},\"gap\":{},\"fl\":{},\"main\":{},\"small\":{},\"manual\":{},\"intro\":{},\"half\":{},\"fake\":{}}}",
                b.from, b.build_from, b.to, b.peak_to, b.gap, b.flavor, b.main, b.small, b.manual, b.intro, b.half, b.fake
            )
        }));
        // The drums as played (`drums_at`): every bar's place in a list of
        // the bars that differ, in the order they first come.
        let mut kinds: Vec<String> = Vec::new();
        let mut at: Vec<String> = Vec::new();
        for b in 0..r.bars {
            let d = self.drums_at(r, b, !stale);
            let ev = |v: &Vec<[f64; 3]>, w: usize| list(v.iter().map(|e| list(e[..w].iter().map(|x| n3(*x)))));
            let text = format!("[{},{},{}]", ev(&d[0], 2), ev(&d[1], 3), ev(&d[2], 3));
            let i = kinds.iter().position(|k| *k == text).unwrap_or_else(|| {
                kinds.push(text);
                kinds.len() - 1
            });
            at.push(i.to_string());
        }
        let drums = format!("{{\"at\":[{}],\"bars\":[{}]}}", at.join(","), kinds.join(","));
        let mut gs: Vec<(i64, i64, &'static str, &'static str, String)> = if scripted { self.cond.script.iter().filter_map(gesture_json).collect() } else { vec![] };
        // By f, then e, then t, then v (none first); and two that are the
        // same in all four by what is written of them.
        gs.sort();
        Some(format!(
            "{{\"v\":1,\"s\":{},\"rev\":{},\"seed\":{},\"bpm\":{},\"bars\":{},\"airlock\":{},\"root\":{},\"mode\":{},\"skeleton\":\"{}\",\"swing\":{},\"hand\":{},\"chords\":{},\"chord_bars\":{},\"keys\":{},\"warp\":{},\"blocks\":{},\"pat\":{{\"bass\":{},\"kick\":{},\"snare\":{},\"hat\":{},\"stab\":{},\"skank\":{},\"organ\":{}}},\"drums\":{},\"builds\":{},\"gestures\":{}}}",
            self.viz.session,
            self.viz.rev,
            r.seed as i64,
            n3(r.bpm),
            r.bars,
            r.airlock,
            r.root,
            if r.mode == Mode::None { "null".to_string() } else { format!("\"{}\"", r.mode.name()) },
            r.skeleton.name(),
            n3(r.swing),
            r.hand,
            list(r.chords.iter().map(|c| list(c.iter().map(|x| x.to_string())))),
            list(r.chord_bars.iter().map(|x| x.to_string())),
            list(keys.iter().map(|(n, k)| format!("[{},{}]", n, k))),
            warp,
            blocks,
            bass,
            pat(&r.kick, 2),
            pat(&r.snare, 3),
            pat(&r.hat, 3),
            pat(&r.stab, 3),
            pat(&r.skank, 3),
            pat(&r.organ, 3),
            drums,
            builds,
            list(gs.into_iter().map(|g| g.4))
        ))
    }
}
