//! The clock: which riddim is playing at any moment. A port of
//! `engine/clock.scd`.
//!
//! The answer is a function of the time and nothing else. Each local day,
//! counted from 4:00 in the morning, has a seed that comes from its date.
//! The seed gives the day's list of riddims, one after another from 4:00.
//! So starting the machine joins a broadcast that has, in effect, always
//! been playing, and two browsers on the same dials play the same music.

use crate::controller::Controller;
use crate::music::catalog::Catalog;
use crate::music::lean::{track_feel, LEAN_OFF};
use crate::music::riddim::{self, Feel, Mix, Riddim};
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
    /// Where the track is mixed into or out of (`x_mix`): the track as it
    /// is written with no mix, its own bars and its airlock. Hold loops
    /// this one (`clock_hold`).
    pub plain: Option<Rc<Riddim>>,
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
///
/// Classic basslines (`cat`: the catalog, where the preset may draw from
/// it, and the line the day's last catalog track played): the track is
/// written as it would be, and then may be given a line (music/catalog.rs).
pub fn riddim_for(day: i64, k: usize, tint: Option<[f64; 2]>, feel: &Feel, lowest: f64, cat: Option<(&Catalog, Option<usize>)>) -> Riddim {
    let seed = seed_mix(day_seed(day), k as f64 + 1.0);
    let mut r = riddim_plain(day, k, tint, feel, lowest);
    if let Some((c, last)) = cat {
        if let Some((i, root)) = c.pick(seed, r.bpm, r.root, lowest, last) {
            c.apply(&mut r, i, root);
        }
    }
    r
}
fn riddim_plain(day: i64, k: usize, tint: Option<[f64; 2]>, feel: &Feel, lowest: f64) -> Riddim {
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

/// The dials of the mix between tracks (`x_mix` and its four), as the
/// clock reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixDials {
    /// The share of the boundaries inside a set that are mixed: 0 is off.
    pub on: f64,
    /// 0 the planner's choice, or one kind for every boundary.
    pub kind: u8,
    /// How many bars of each track a mix takes.
    pub bars: i64,
    /// The tempo change, in percent, up to which the tempo glides; over
    /// it the tempo jumps.
    pub glide: f64,
    /// Tracks in a set (a set ends in the wash): 0 draws 4 to 7.
    pub set: i64,
}
impl MixDials {
    pub const OFF: MixDials = MixDials { on: 0.0, kind: 0, bars: 8, glide: 6.0, set: 0 };
    pub fn key(&self) -> [f64; 5] {
        [self.on, self.kind as f64, self.bars as f64, self.glide, self.set as f64]
    }
}

/// The mix between the k-th track of a day and the next, or None where
/// the wash stays: with the dial at rest, at the end of a set, on a share
/// of the boundaries under 100%, and where either track is too short.
///
/// The meta story: the day is in sets of 4 to 7 tracks. Inside a set the
/// band does not stop: nine boundaries in twenty are bridged on the
/// drums, nine leave one track in the echo over the next one's beat, and
/// two are a build and a drop. The set's last track washes out, as every
/// track once did. A change of tempo over the glide's limit is a stop
/// and a jump wherever it falls.
pub fn mix_between(day: i64, k: usize, a: &Riddim, b: &Riddim, d: &MixDials) -> Option<Mix> {
    if d.on <= 0.0 {
        return None;
    }
    // Where k stands in its set.
    let mut rs = Rng::new(seed_mix(day_seed(day), 7771.0));
    let (mut first, mut len) = (0usize, 0usize);
    while first + len <= k {
        first += len;
        len = if d.set >= 1 { d.set as usize } else { 4 + ((rs.next() * 4.0).floor() as usize).min(3) };
    }
    let i = k - first;
    if i + 1 >= len {
        return None;
    }
    let h = seed_mix(seed_mix(day_seed(day), 7793.0), k as f64 + 1.0);
    let mut rh = Rng::new(h);
    let (z0, z1) = (rh.next(), rh.next());
    if z0 >= d.on {
        return None;
    }
    let bars = d.bars.clamp(4, 16);
    if (a.bars - a.airlock) < 48 || (b.bars - b.airlock) < 48 {
        return None;
    }
    let big = ((b.bpm / a.bpm) - 1.0).abs() * 100.0 > d.glide;
    let kind = if d.kind >= 1 {
        d.kind.min(4)
    } else if big {
        4
    } else {
        // (His ear, 2027-01-01, q360: the bridge and the echo "great",
        // build and drop "can work occasionally".)
        if z1 < 0.45 {
            1
        } else if z1 < 0.9 {
            3
        } else {
            2
        }
    };
    Some(Mix { kind, bars, bpm: b.bpm, glide: !big && kind != 4 })
}

/// The day's riddims with their start times. `feel_at` gives the dials for
/// a riddim starting at a moment (the station's, when it is on) with its
/// place in the day (for its lean: music/lean.rs).
///
/// Mix (`mix`): where two tracks are mixed the first has no airlock, the
/// bars of the mix are added to each (the way out to the one, the way in
/// to the other: a track's own bars are not spent on them), and the
/// first's last bars are as long as the glide of the tempo makes them.
pub fn layout(day: i64, tz: f64, tint: Option<[f64; 2]>, lowest: f64, mix: &MixDials, cat: Option<&Catalog>, feel_at: &dyn Fn(f64, usize) -> Feel) -> Vec<Entry> {
    let start = (day as f64 * 86400.0) + 14400.0 - tz;
    let end = start + 86400.0;
    let mut t = start;
    let mut k = 0;
    let mut out = Vec::new();
    // The next track, written one ahead where the mix is on: a track's
    // way out depends on the one after it. (Written for the moment this
    // one would end with no mix: the station's dials are the only ones
    // that move with the moment, and it is written again if they have.)
    let mut ahead: Option<(Vec<f64>, Riddim)> = None;
    let mut mix_in: Option<Mix> = None;
    // (The line the day's last catalog track played: not the next one's.)
    let mut last: Option<usize> = None;
    while t < end {
        let f = feel_at(t, k);
        let mut r = match ahead.take() {
            Some((key, r)) if key == f.key() => r,
            _ => riddim_for(day, k, tint, &f, lowest, cat.map(|c| (c, last))),
        };
        last = r.catalog.or(last);
        // (The track with no mix, for Hold: kept only where it is mixed.)
        let mut plain = mix_in.map(|_| r.clone());
        r.mix_in = mix_in.take();
        if let Some(m) = r.mix_in {
            r.bars += m.bars;
        }
        let bar_dur = 240.0 / r.bpm;
        let mut len = r.bars as f64 * bar_dur;
        // Less than five minutes would be left: this one runs to the end.
        if (end - (t + len)) < 300.0 {
            r.bars = (((end - t) / bar_dur).floor() as i64).max(r.airlock + 16);
            len = end - t;
        } else if mix.on > 0.0 {
            let f2 = feel_at(t + len, k + 1);
            let b = riddim_for(day, k + 1, tint, &f2, lowest, cat.map(|c| (c, last)));
            let b_len = (b.bars + mix.bars) as f64 * 240.0 / b.bpm;
            if let Some(m) = mix_between(day, k, &r, &b, mix) {
                // (Not into the day's last track, which is cut to the day.)
                let mut a = r.clone();
                a.bars = a.bars - a.airlock + m.bars;
                a.airlock = 0;
                a.mix_out = Some(m);
                let a_len = a.seconds();
                if (end - (t + a_len + b_len)) >= 300.0 {
                    if plain.is_none() {
                        plain = Some(r.clone());
                    }
                    r = a;
                    len = a_len;
                    mix_in = Some(Mix { kind: m.kind, bars: m.bars, bpm: r.bpm, glide: m.glide });
                }
            }
            ahead = Some((f2.key().to_vec(), b));
        }
        out.push(Entry { riddim: Rc::new(r), start: t, end: t + len, day, k, plain: plain.map(Rc::new) });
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

    /// Classic basslines: the catalog, where what is loaded may draw from
    /// it. That is by the preset's name: a preset of the catalog's list
    /// (the Roots dub category), or a station between two of them. A
    /// preset of another category, one of the user's own, and a session
    /// with none are the generator's alone.
    pub fn catalog_now(&self) -> Option<std::sync::Arc<Catalog>> {
        let c = &self.catalog;
        let ok = if self.station.on && self.station.a.is_some() && self.station.b.is_some() { c.eligible(&self.station.day) && c.eligible(&self.station.night) } else { c.eligible(&self.preset_name) };
        if ok && !c.lines.is_empty() { Some(c.clone()) } else { None }
    }

    /// The dials of the mix between tracks.
    pub fn mix_dials(&self) -> MixDials {
        MixDials {
            on: round_to(self.get("x_mix"), 0.05),
            kind: round1(self.get("x_mix_kind")).clamp(0.0, 4.0) as u8,
            bars: (round1(self.get("x_mix_bars") / 4.0) as i64 * 4).clamp(4, 16),
            glide: round1(self.get("x_mix_glide")),
            set: round1(self.get("x_mix_set")) as i64,
        }
    }

    pub fn day_list(&self, now: f64) -> Vec<Entry> {
        let feel = self.feel_now();
        let day = day_of(now, self.tz);
        let x = self.lean_x();
        let cat = self.catalog_now();
        layout(day, self.tz, self.tint_now(), self.lowest, &self.mix_dials(), cat.as_deref(), &|t, k| track_feel(day, k, x, &self.lean_skip(day, k), &self.station_feel(t).unwrap_or(feel)))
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
        key.extend(self.mix_dials().key());
        // Classic basslines: whether the preset may draw from the catalog,
        // and which catalog. (A preset left for one outside Roots dub is a
        // day dealt again, with no line in it: the track in play is then
        // the generator's own, by the way any track written again is
        // taken up, and a mix into or out of it is between the tracks
        // that are there now.)
        let cat = self.catalog_now();
        key.push(cat.as_ref().map(|c| 1.0 + c.version).unwrap_or(0.0));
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
            let list = layout(day, self.tz, tint, self.lowest, &self.mix_dials(), cat.as_deref(), &|t, k| track_feel(day, k, x, &self.lean_skip(day, k), &self.station_feel(t).unwrap_or(feel)));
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
    ///
    /// A track that is mixed into or out of (`x_mix`) is held as the track
    /// it is with no mix: its own bars from the same start, its wash and
    /// its airlock, and no way in from a track that is not there or out
    /// to one that never comes. Its steps are the same steps, so the band
    /// plays on in place and what the way in or out had cut comes back;
    /// pressed past the end of its own bars, it is at the top of the loop.
    pub fn clock_hold(&mut self, now: f64, on: bool) {
        self.clock.held = if on {
            let mut e = self.find(now);
            if let Some(p) = e.plain.take() {
                e.end = e.start + p.seconds();
                e.riddim = p;
            }
            Some(e)
        } else {
            None
        };
    }
    /// When the riddim playing at `now` ends.
    pub fn end_of(&mut self, now: f64) -> f64 {
        self.find(now).end
    }
}
