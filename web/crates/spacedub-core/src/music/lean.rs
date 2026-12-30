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
}

impl Controller {
    /// The dial itself, in twentieths, as the clock's key has it.
    pub fn lean_x(&self) -> f64 {
        round_to(self.get("x_between"), 0.05)
    }

    /// Where the hand left a dial: the dial's own value unless it leans.
    pub fn centre(&self, id: usize) -> f64 {
        match self.lean.map.get(&id) {
            Some(c) => *c,
            None => self.desk.values[id],
        }
    }
    pub fn centre_key(&self, key: &str) -> f64 {
        self.centre(self.desk.id(key))
    }

    /// What a hand has taken of the clock's seven on a riddim.
    pub fn lean_skip(&self, day: i64, k: usize) -> BTreeSet<usize> {
        if self.lean.hand_at == Some((day, k)) {
            self.lean.hand.iter().copied().filter(|i| *i < LEAN_FEEL).collect()
        } else {
            BTreeSet::new()
        }
    }

    /// A hand moved a dial: it is the hand's until the next riddim starts,
    /// and its new place is what the next lean is taken around.
    pub fn lean_hand(&mut self, id: usize) {
        self.lean.map.remove(&id);
        let key = self.desk.params[id].key.clone();
        if let Some(i) = (0..LEAN_N).find(|i| lean_dial(*i).key == key) {
            if self.lean.cur.is_some() {
                if self.lean.hand_at != self.lean.cur {
                    self.lean.hand_at = self.lean.cur;
                    self.lean.hand.clear();
                }
                self.lean.hand.insert(i);
            }
        }
        if key == "x_between" || (0..LEAN_N).any(|i| lean_dial(i).gate == Some(key.as_str())) {
            self.lean.dirty = true;
        }
    }

    /// The lean of a riddim: (the dial, where it goes, its place in the
    /// list). Worked out from where the hand left every dial.
    pub fn lean_compute(&self, dk: Option<(i64, usize)>, start: f64) -> Vec<(usize, f64, usize)> {
        let x = self.lean_x();
        let Some((day, k)) = dk else { return vec![] };
        if x < LEAN_OFF {
            return vec![];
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
                if (v - val[i]).abs() > 1e-9 {
                    out.push((ids[i], v, i));
                }
            }
        }
        out
    }

    fn lean_put(&mut self, id: usize, v: f64) {
        if self.cond_held().contains(&id) {
            self.cond_rebase(id, v);
        } else if (self.desk.values[id] - v).abs() > 0.000001 {
            self.set(id, v);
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
        for (id, v, i) in new {
            // (A dial the conductor has borrowed rests where it was told.)
            let c = match self.lean.map.get(&id) {
                Some(c) => *c,
                None if self.cond_held().contains(&id) => self.cond.base.get(&id).copied().unwrap_or(self.desk.values[id]),
                None => self.desk.values[id],
            };
            self.lean.map.insert(id, c);
            self.lean_put(id, v);
            let ld = lean_dial(i);
            words.push(if v > c { ld.more } else { ld.less });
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
        self.lean.hand.clear();
        self.lean.hand_at = None;
        self.lean.dirty = true;
    }
}
