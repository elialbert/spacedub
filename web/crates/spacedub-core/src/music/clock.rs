//! The clock: which riddim is playing at any moment. A port of
//! `engine/clock.scd`.
//!
//! The answer is a function of the time and nothing else. Each local day,
//! counted from 4:00 in the morning, has a seed that comes from its date.
//! The seed gives the day's list of riddims, one after another from 4:00.
//! So starting the machine joins a broadcast that has, in effect, always
//! been playing, and two browsers on the same dials play the same music.

use crate::controller::Controller;
use crate::music::lean::{track_feel, LEAN_OFF};
use crate::music::riddim::{self, Feel, Riddim};
use crate::prng::{feel_flip, round1, round_to, seed_mix, Rng};
use std::rc::Rc;

#[derive(Clone)]
pub struct Entry {
    pub riddim: Rc<Riddim>,
    pub start: f64,
    pub end: f64,
    /// The day it is of, and its place in the day.
    pub day: i64,
    pub k: usize,
}

/// What `schedule` answers: the riddim, and when it began.
#[derive(Clone)]
pub struct Pick {
    pub riddim: Rc<Riddim>,
    pub start: f64,
    /// The day it is of and its place in the day: None for the
    /// hand-written riddim, which no dial leans (music/lean.rs).
    pub dk: Option<(i64, usize)>,
}

#[derive(Default)]
pub struct ClockState {
    cache: Option<(i64, Rc<Vec<Entry>>)>,
    cache_key: Option<Vec<f64>>,
    pend_key: Option<Vec<f64>>,
    pend_at: f64,
    pub held: Option<Entry>,
    hand: Option<Rc<Riddim>>,
}

const EPOCH_HAND: f64 = 1767225600.0;

pub fn day_of(t: f64, tz: f64) -> i64 {
    ((t + tz - 14400.0) / 86400.0).floor() as i64
}
pub fn day_seed(day: i64) -> f64 {
    seed_mix(day as f64, 4242.0)
}

/// The k-th riddim of a day. About one in seven is a recut of a riddim
/// from one of the fortnight before.
pub fn riddim_for(day: i64, k: usize, tint: Option<[f64; 2]>, feel: &Feel, lowest: f64) -> Riddim {
    let seed = seed_mix(day_seed(day), k as f64 + 1.0);
    let mut f = Rng::new(seed + 99.0);
    if f.next() < 0.14 {
        let back = 1 + (f.next() * 14.0).floor() as i64;
        let kk = (f.next() * 40.0).floor();
        let mut r = riddim::generate(seed_mix(day_seed(day - back), kk + 1.0), tint, feel, lowest);
        r.script_seed = Some(seed);
        r.name.push_str(", recut");
        r
    } else {
        riddim::generate(seed, tint, feel, lowest)
    }
}

/// The day's riddims with their start times. `feel_at` gives the dials for
/// a riddim starting at a moment (the station's, when it is on) with its
/// place in the day (for its lean: music/lean.rs).
pub fn layout(day: i64, tz: f64, tint: Option<[f64; 2]>, lowest: f64, feel_at: &dyn Fn(f64, usize) -> Feel) -> Vec<Entry> {
    let start = (day as f64 * 86400.0) + 14400.0 - tz;
    let end = start + 86400.0;
    let mut t = start;
    let mut k = 0;
    let mut out = Vec::new();
    while t < end {
        let mut r = riddim_for(day, k, tint, &feel_at(t, k), lowest);
        let bar_dur = 240.0 / r.bpm;
        let mut len = r.bars as f64 * bar_dur;
        // Less than five minutes would be left: this one runs to the end.
        if (end - (t + len)) < 300.0 {
            r.bars = (((end - t) / bar_dur).floor() as i64).max(r.airlock + 16);
            len = end - t;
        }
        out.push(Entry { riddim: Rc::new(r), start: t, end: t + len, day, k });
        t += len;
        k += 1;
    }
    out
}

impl Controller {
    /// The lean on the day's keys, or None. See riddim.rs.
    pub fn tint_now(&self) -> Option<[f64; 2]> {
        let warm = self.get("lean_warm");
        if self.get("lean_on") > 0.5 && warm >= 0.0 {
            Some([round_to(warm, 0.05), round_to(self.get("lean_light"), 0.05)])
        } else {
            None
        }
    }

    /// The character dials that shape the notes, in steps of a twentieth
    /// so that dragging one does not re-deal the day at every twitch.
    pub fn feel_now(&self) -> Feel {
        Feel {
            slow: round_to(self.get("feel_slow"), 0.05),
            // (Where the hand left it: with Between tracks up the dial
            // itself shows this riddim's lean. So for the six below.)
            sparse: round_to(self.centre_key("feel_sparse"), 0.05),
            // (The dial is Melodic: the generator's `static` is its other end.)
            static_: round_to(feel_flip(self.centre_key("feel_melodic")), 0.05),
            bass: round1(self.get("feel_bass")),
            restless: round_to(self.centre_key("feel_restless"), 0.05),
            phrygian: round_to(self.get("x_phrygian"), 0.05),
            offbeat: round_to(self.centre_key("x_offbeat"), 0.05),
            phrase4: round_to(self.centre_key("x_phrase4"), 0.05),
            poly: round_to(self.centre_key("x_poly"), 0.05),
            four_floor: if self.get("x_four_floor") > 0.5 { 1.0 } else { 0.0 },
            fast: round_to(self.get("x_fast"), 0.05),
            dancehall: if self.get("x_dancehall") > 0.5 { 1.0 } else { 0.0 },
            short: round_to(self.get("feel_short"), 0.05),
            gap: round_to(self.get("feel_gap"), 0.05),
            subject: round_to(self.centre_key("x_subject"), 0.05),
            major: round_to(self.get("x_major"), 0.05),
            steppers: round_to(self.get("x_steppers"), 0.05),
            ab: if self.get("x_grime_ab") > 0.5 { 1.0 } else { 0.0 },
            // (BASSLINE_VARIETY.md.)
            unlock: round_to(self.get("x_bass_unlock"), 0.05),
            notes: round_to(self.get("x_bass_notes"), 0.05),
            notes_kind: round_to(self.get("x_bass_notes_kind"), 0.05),
            turn: round_to(self.get("x_bass_turn"), 0.05),
            chords: round_to(self.get("x_chords_more"), 0.05),
            bass_b: round1(self.get("feel_bass_b")),
            bass_c: round1(self.get("feel_bass_c")),
            bass_d: round1(self.get("feel_bass_d")),
            within: round_to(self.get("x_bass_within"), 0.05),
            join: round_to(self.get("x_bass_join"), 0.05),
            // (The bass from track to track: lean.rs, `bass_wander`.)
            free: round_to(self.get("x_bass_free"), 0.05),
            wander: round_to(self.get("x_wander"), 0.05),
            // (A tempo pin of 60 BPM or more rides in House tempo's slot.)
            house_bpm: if self.get("x_tempo_pin") >= 60.0 { round1(self.get("x_tempo_pin")) } else if self.get("x_house_bpm") > 0.5 { 1.0 } else { 0.0 },
        }
    }

    pub fn day_list(&self, now: f64) -> Vec<Entry> {
        let feel = self.feel_now();
        let day = day_of(now, self.tz);
        let x = self.lean_x();
        layout(day, self.tz, self.tint_now(), self.lowest, &|t, k| track_feel(day, k, x, &self.lean_skip(day, k), &self.station_feel(t).unwrap_or(feel)))
    }

    /// The entry of the day's timetable that holds `now`.
    pub fn find(&mut self, now: f64) -> Entry {
        let day = day_of(now, self.tz);
        let tint = self.tint_now();
        let feel = self.feel_now();
        // (The station moves the dials at every riddim. The day it deals
        // does not depend on where they stand, and is not dealt again.)
        let mut key: Vec<f64> = match tint {
            Some(t) => vec![1.0, t[0], t[1]],
            None => vec![0.0, 0.0, 0.0],
        };
        if self.station.on {
            key.push(-1.0);
            key.push(self.station.rev as f64);
            key.push(self.station.period);
            for b in self.station.day.bytes().chain([0u8]).chain(self.station.night.bytes()) {
                key.push(b as f64);
            }
        } else {
            key.extend(feel.key());
        }
        // Between tracks: each riddim's feel has its lean in, less what a
        // hand has taken on one of them.
        let x = self.lean_x();
        key.push(x);
        if let Some((d, k)) = self.lean.hand_at {
            let skip = self.lean_skip(d, k);
            if (x >= LEAN_OFF || feel.free > 0.0 || feel.wander >= LEAN_OFF) && !skip.is_empty() {
                key.push(d as f64);
                key.push(k as f64);
                key.extend(skip.iter().map(|i| *i as f64));
            }
        }
        let have = matches!(&self.clock.cache, Some((d, _)) if *d == day);
        // A dial being dragged crosses many steps, and dealing a day is
        // some sixty riddims of work. So the old day plays on until the
        // dial has rested a moment.
        if have && Some(&key) != self.clock.cache_key.as_ref() {
            if Some(&key) != self.clock.pend_key.as_ref() {
                self.clock.pend_key = Some(key.clone());
                self.clock.pend_at = self.mono;
            }
            if (self.mono - self.clock.pend_at) < 0.25 {
                key = self.clock.cache_key.clone().unwrap();
            }
        }
        if !have || Some(&key) != self.clock.cache_key.as_ref() {
            // Keep today and drop the rest.
            let list = layout(day, self.tz, tint, self.lowest, &|t, k| track_feel(day, k, x, &self.lean_skip(day, k), &self.station_feel(t).unwrap_or(feel)));
            self.clock.cache_key = Some(key);
            self.clock.cache = Some((day, Rc::new(list)));
        }
        let list = self.clock.cache.as_ref().unwrap().1.clone();
        list.iter().find(|e| now >= e.start && now < e.end).unwrap_or_else(|| list.last().unwrap()).clone()
    }

    pub fn schedule(&mut self, now: f64) -> Pick {
        if self.get("band_hand") > 0.5 {
            // (Kept, and not written afresh at every tick.)
            let hand = self.clock.hand.get_or_insert_with(|| Rc::new(riddim::hand())).clone();
            let life = hand.bars as f64 * 240.0 / hand.bpm;
            return Pick { riddim: hand, start: EPOCH_HAND + (((now - EPOCH_HAND) / life).floor() * life), dk: None };
        }
        if let Some(h) = &self.clock.held {
            let life = h.end - h.start;
            return Pick { riddim: h.riddim.clone(), start: h.start + (((now - h.start) / life).floor() * life), dk: Some((h.day, h.k)) };
        }
        let e = self.find(now);
        Pick { riddim: e.riddim, start: e.start, dk: Some((e.day, e.k)) }
    }

    /// Stay on the riddim playing at `now`, or let go.
    pub fn clock_hold(&mut self, now: f64, on: bool) {
        self.clock.held = if on { Some(self.find(now)) } else { None };
    }
    /// When the riddim playing at `now` ends.
    pub fn end_of(&mut self, now: f64) -> f64 {
        self.find(now).end
    }
}
