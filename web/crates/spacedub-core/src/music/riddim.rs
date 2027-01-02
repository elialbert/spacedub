//! Riddims: a port of `engine/riddim.scd`. A riddim is a small data record
//! that fully describes a piece of music: key, tempo, feel, chords, and a
//! pattern for each voice. The same seed always gives the same riddim, to
//! the last number, as the SuperCollider generator gives.
//!
//! Every random draw is made in the order the original makes it, including
//! the ones whose value is thrown away.

use crate::prng::{clip, cpsmidi, ix, midicps, round1, round_to, seed_mix, Rng};

/// One event of a pattern. Bass: [step, semitones above root, length in
/// steps, level, slide]. Kick: [step, level]. Snare: [step, level, tone].
/// Hat: [step, level, decay]. Stab, skank, organ: [step, level, length].
pub type Ev = [f64; 5];
pub type Bar = Vec<Ev>;
pub type Pattern = Vec<Bar>;

pub const NOTE_NAMES: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Aeolian,
    Dorian,
    Phrygian,
    /// Major keys (`x_major`): the major scale, and the major scale with
    /// a flat seventh.
    Ionian,
    Mixolydian,
    /// The hand-written riddim has none.
    None,
}
impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Aeolian => "aeolian",
            Mode::Dorian => "dorian",
            Mode::Phrygian => "phrygian",
            Mode::Ionian => "ionian",
            Mode::Mixolydian => "mixolydian",
            Mode::None => "nil",
        }
    }
    pub fn is_major(self) -> bool {
        self == Mode::Ionian || self == Mode::Mixolydian
    }
    /// The five notes the hooks, the chops, the pings and the creatures
    /// are made of: the major pentatonic in a major key.
    pub fn penta(self) -> [f64; 5] {
        match self {
            Mode::Phrygian => [0.0, 1.0, 5.0, 7.0, 10.0],
            Mode::Ionian | Mode::Mixolydian => [0.0, 2.0, 4.0, 7.0, 9.0],
            _ => [0.0, 3.0, 5.0, 7.0, 10.0],
        }
    }
    /// The seven notes of the scale.
    pub fn scale(self) -> [i32; 7] {
        match self {
            Mode::Dorian => [0, 2, 3, 5, 7, 9, 10],
            Mode::Phrygian => [0, 1, 3, 5, 7, 8, 10],
            Mode::Ionian => [0, 2, 4, 5, 7, 9, 11],
            Mode::Mixolydian => [0, 2, 4, 5, 7, 9, 10],
            _ => [0, 2, 3, 5, 7, 8, 10],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skeleton {
    Onedrop,
    Rockers,
    Steppers,
}
impl Skeleton {
    pub fn name(self) -> &'static str {
        match self {
            Skeleton::Onedrop => "onedrop",
            Skeleton::Rockers => "rockers",
            Skeleton::Steppers => "steppers",
        }
    }
}

/// The character dials that shape the notes, each 0 to 1 (`bass` is the style, 0 to 16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feel {
    pub slow: f64,
    pub sparse: f64,
    pub static_: f64,
    pub bass: f64,
    pub restless: f64,
    pub phrygian: f64,
    pub offbeat: f64,
    pub phrase4: f64,
    pub poly: f64,
    pub four_floor: f64,
    pub fast: f64,
    pub dancehall: f64,
    /// Shorter songs: 0 is a life of 10 to 20 minutes, 1 of 3 to 6.
    pub short: f64,
    /// Gap between tracks (`feel_gap`): the share of the airlock kept.
    pub gap: f64,
    /// The bass's subject: how long a phrase's landmarks are kept.
    pub subject: f64,
    /// House tempo: the tempo is drawn from 120 to 128.
    pub house_bpm: f64,
    /// Major keys (`x_major`): the odds a riddim is major.
    pub major: f64,
    /// Steppers (`x_steppers`): the odds a riddim has four kicks to the bar.
    pub steppers: f64,
    /// Grime in eight-bar A and B (`x_grime_ab`): 1 on.
    pub ab: f64,
    /// BASSLINE_VARIETY.md, each 0 for the riddim as it was: a locked
    /// style's turnarounds (`x_bass_unlock`), notes that are not the
    /// chord's (`x_bass_notes`) and which kinds (`x_bass_notes_kind`), a
    /// turnaround bar (`x_bass_turn`), three or four chords
    /// (`x_chords_more`), and two more bass styles a track may draw
    /// (`feel_bass_b`, `feel_bass_c`).
    pub unlock: f64,
    pub notes: f64,
    pub notes_kind: f64,
    pub turn: f64,
    pub chords: f64,
    pub bass_b: f64,
    pub bass_c: f64,
    /// A fourth (`feel_bass_d`: Eli, q313, "all! wander!" of three).
    pub bass_d: f64,
    /// Styles inside a track (`x_bass_within`): the share of tracks whose
    /// chapters each draw a style. And a note to join a repeat across a
    /// chord change (`x_bass_join`). Each 0 for the riddim as it was.
    pub within: f64,
    pub join: f64,
    /// The bass from track to track (`bass_wander` in lean.rs), which
    /// the generator itself does not read: Free bass (`x_bass_free`),
    /// and Wander (`x_wander`) for Unlock and More notes.
    pub free: f64,
    pub wander: f64,
}
impl Default for Feel {
    fn default() -> Feel {
        Feel { slow: 0.65, sparse: 0.65, static_: 0.7, bass: 0.0, restless: 0.5, phrygian: 0.2, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 0.0, fast: 0.0, dancehall: 0.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, unlock: 0.0, notes: 0.0, notes_kind: 0.0, turn: 0.0, chords: 0.0, bass_b: 0.0, bass_c: 0.0, bass_d: 0.0, free: 0.0, wander: 0.0, within: 0.0, join: 0.0 }
    }
}
impl Feel {
    pub fn key(&self) -> [f64; 31] {
        [self.slow, self.sparse, self.static_, self.bass, self.restless, self.phrygian, self.offbeat, self.phrase4, self.poly, self.four_floor, self.fast, self.dancehall, self.short, self.subject, self.house_bpm, self.gap, self.major, self.steppers, self.ab, self.unlock, self.notes, self.notes_kind, self.turn, self.chords, self.bass_b, self.bass_c, self.free, self.wander, self.bass_d, self.within, self.join]
    }
}

/// One entry of the plan: a block of eight bars.
#[derive(Clone, Debug)]
pub struct Block {
    pub bass: usize,
    pub mid: bool,
    pub off: Vec<&'static str>,
    pub lean: i32,
    pub dyn_: f64,
    pub style: i32,
    pub label: String,
    /// Which chapter of the plan this block is in (`switches` has one
    /// phrase a chapter).
    pub chap: usize,
}

#[derive(Clone, Debug)]
pub struct Riddim {
    pub name: String,
    pub seed: f64,
    pub script_seed: Option<f64>,
    pub root: i32,
    pub mode: Mode,
    pub bpm: f64,
    pub swing: f64,
    pub lag: f64,
    pub skeleton: Skeleton,
    pub chords: Vec<Vec<i32>>,
    pub chord_bars: Vec<usize>,
    pub bars: i64,
    pub airlock: i64,
    pub bass: Pattern,
    pub kick: Pattern,
    pub snare: Pattern,
    pub hat: Pattern,
    pub stab: Pattern,
    pub skank: Pattern,
    pub organ: Pattern,
    pub plan: Vec<Block>,
    pub bass_phrases: Vec<Pattern>,
    pub mid_phrases: Vec<Option<Pattern>>,
    /// Switch-up (`x_switch`): for every chapter of the plan, another
    /// phrase the bass may come back from a drop with.
    pub switches: Vec<Pattern>,
    /// What the dials were, so the sequencer can tell a riddim that has
    /// been written again from the one it is playing. None for the hand's.
    pub feel: Option<[f64; 26]>,
    /// Classic basslines (music/catalog.rs): the line of the catalog the
    /// track plays, where it drew one. The last number of `feel` is this
    /// and one more, so that a track that gains or loses its line is
    /// known for another.
    pub catalog: Option<usize>,
    /// The bass style the track drew (`feel_bass_b`, `feel_bass_c`),
    /// where it is not the preset's.
    pub bass_drawn: Option<i32>,
    pub hand: bool,
    /// Key change (`x_key`): the root of the riddim this is a copy of,
    /// where the sequencer is playing a step from a copy with its root
    /// moved. None on every riddim's own record.
    pub home_root: Option<i32>,
    /// Mix (`x_mix`; `layout` in clock.rs sets them): how this track is
    /// come into from the one before and left for the one after, where
    /// the two are mixed and not washed out. None with the dial at rest.
    pub mix_in: Option<Mix>,
    pub mix_out: Option<Mix>,
}

/// One side of a mix between two tracks: which kind (1 the drum bridge,
/// 2 build and drop, 3 the echo over the beat, 4 the stop and jump), how
/// many bars of this track it takes, the other track's tempo, and whether
/// the tempo glides to it over the last bars of the track that is leaving.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mix {
    pub kind: u8,
    pub bars: i64,
    pub bpm: f64,
    pub glide: bool,
}

impl Riddim {
    /// How long the track lasts, in seconds. Where the tempo glides to
    /// the next track's over the last bars, those bars are at the mean of
    /// the two tempos (`warp_for` in seq.rs plays them so).
    pub fn seconds(&self) -> f64 {
        let base = 15.0 / self.bpm;
        match self.mix_out {
            Some(m) if m.glide => {
                let n = (m.bars * 16) as f64;
                (((self.bars * 16) as f64 - n) * base) + (n * (base + (15.0 / m.bpm)) / 2.0)
            }
            _ => (self.bars * 16) as f64 * base,
        }
    }
    pub fn pattern(&self, voice: &str) -> Option<&Pattern> {
        match voice {
            "bass" => Some(&self.bass),
            "kick" => Some(&self.kick),
            "snare" => Some(&self.snare),
            "hat" => Some(&self.hat),
            "stab" => Some(&self.stab),
            "skank" => Some(&self.skank),
            "organ" => Some(&self.organ),
            _ => None,
        }
    }
    pub fn script_seed(&self) -> f64 {
        self.script_seed.unwrap_or(self.seed)
    }
    /// The plan's entry for a bar, or None for a riddim without a plan.
    pub fn block_at(&self, bar: i64) -> Option<&Block> {
        if self.plan.is_empty() {
            None
        } else {
            Some(&self.plan[(bar.div_euclid(8)).clamp(0, self.plan.len() as i64 - 1) as usize])
        }
    }
    pub fn chord_at(&self, bar: i64) -> &Vec<i32> {
        &self.chords[self.chord_bars[(bar.rem_euclid(self.chord_bars.len() as i64)) as usize]]
    }
}

// Bass rhythms: [step, length in steps]. The first note is the downbeat.
const BASS_RHYTHMS: [&[[f64; 2]]; 8] = [
    &[[0.0, 3.0], [4.0, 1.5], [6.0, 2.0], [10.0, 2.0], [12.0, 3.0]],
    &[[0.0, 4.0], [6.0, 2.0], [10.0, 1.5], [12.0, 2.0], [14.0, 1.5]],
    &[[0.0, 2.0], [2.0, 2.0], [6.0, 2.0], [11.0, 1.0], [12.0, 3.0]],
    &[[0.0, 6.0], [10.0, 2.0], [12.0, 3.0]],
    &[[0.0, 3.0], [3.0, 3.0], [6.0, 2.0], [12.0, 2.0], [14.0, 2.0]],
    &[[0.0, 5.0], [6.0, 1.5], [8.0, 3.0], [12.0, 3.0]],
    &[[0.0, 2.5], [3.0, 1.0], [4.0, 3.0], [10.0, 2.0], [13.0, 2.5]],
    &[[0.0, 7.0], [8.0, 2.0], [11.0, 1.0], [12.0, 3.0]],
];

type Phrase = Vec<Vec<Ev>>;

fn ev(a: f64, b: f64, c: f64, d: f64, e: f64) -> Ev {
    [a, b, c, d, e]
}

struct Gen {
    still: f64,
    tune: f64,
    rest_odd: bool,
    vary: bool,
    rhythm: &'static [[f64; 2]],
    contour: [usize; 5],
    low: i32,
    top: i32,
    chords: Vec<Vec<i32>>,
    chord_bars: Vec<usize>,
}

impl Gen {
    fn alt_of(&self, v: f64, w: f64) -> f64 {
        if v < self.still {
            [2.0, 4.0][ix(w, 2)]
        } else {
            [1.0, 3.0, 1.0, 3.0, 2.0][ix(w, 5)]
        }
    }

    /// A phrase: two bars of [step, chord tone 0 to 4, length, level,
    /// glide]. `q` is eight random numbers.
    fn base_phrase(&self, style: i32, q: &[f64; 8]) -> Phrase {
        let a1 = self.alt_of(q[1], q[2]);
        let a2 = self.alt_of(q[3], q[4]);
        let mut ph: Phrase = (0..2usize)
            .map(|bar| {
                let odd = bar % 2 == 1;
                match style {
                    1 => vec![ev(0.0, 0.0, [6.0, 9.0, 12.0, 4.0][ix(q[5], 4)], 1.0, 0.0)],
                    2 => {
                        if !odd {
                            vec![ev(0.0, 0.0, 5.0 + ix(q[5], 4) as f64, 1.0, 0.0)]
                        } else {
                            let figs: [&[[f64; 2]]; 4] = [
                                &[[8.0, 2.0], [11.0, 2.0], [14.0, 2.0]],
                                &[[10.0, 2.0], [12.0, 3.0]],
                                &[[6.0, 2.0], [9.0, 2.0], [12.0, 3.0]],
                                &[[11.0, 1.5], [14.0, 2.0]],
                            ];
                            let fig = figs[ix(q[6], 4)];
                            let mut out = vec![ev(0.0, 0.0, 3.0, 1.0, 0.0)];
                            for (i, f) in fig.iter().enumerate() {
                                let last = i == fig.len() - 1;
                                let idx = if last {
                                    if q[7] < 0.5 {
                                        0.0
                                    } else {
                                        a2
                                    }
                                } else if i == 0 {
                                    a1
                                } else {
                                    a2
                                };
                                out.push(ev(f[0], idx, f[1], 0.85, if last { 1.0 } else { 0.0 }));
                            }
                            out
                        }
                    }
                    3 => {
                        let all: [&[f64]; 5] = [&[0.0, 3.0, 6.0], &[0.0, 6.0, 8.0], &[0.0, 3.0, 8.0, 11.0], &[0.0, 2.0, 8.0], &[0.0, 10.0, 12.0]];
                        let steps = all[ix(q[5], 5)];
                        steps
                            .iter()
                            .enumerate()
                            .map(|(i, &st)| {
                                let away = odd && i == steps.len() - 1 && q[6] >= self.still;
                                ev(st, if away { a1 } else { 0.0 }, 1.3, [1.0, 0.75, 0.88, 0.7][i], 0.0)
                            })
                            .collect()
                    }
                    4 => {
                        // The fifth field is the glide's length, in steps.
                        if !odd {
                            vec![ev(0.0, 0.0, 7.0, 1.0, 0.0), ev(8.0, a1, 6.0, 0.9, 5.0)]
                        } else {
                            vec![ev(0.0, 0.0, 5.0, 1.0, 0.0), ev(6.0, a2, 4.0, 0.85, 3.0), ev(11.0, 0.0, 4.0, 0.9, 5.0)]
                        }
                    }
                    6 => {
                        let len = [2.8, 3.4, 2.2, 3.6][ix(q[5], 4)];
                        [0.0, 4.0, 8.0, 12.0]
                            .iter()
                            .enumerate()
                            .map(|(i, &st)| {
                                let away = odd && i == 3 && q[6] >= self.still;
                                ev(st, if away { a1 } else { 0.0 }, len, [1.0, 0.9, 0.96, 0.9][i], 0.0)
                            })
                            .collect()
                    }
                    7 => {
                        let len = [0.7, 0.8, 0.85, 0.65][ix(q[5], 4)];
                        [1.0, 2.0, 3.0, 5.0, 6.0, 7.0, 9.0, 10.0, 11.0, 13.0, 14.0, 15.0]
                            .iter()
                            .enumerate()
                            .map(|(i, &st)| {
                                let away = odd && i == 11 && q[6] >= self.still;
                                ev(st, if away { a1 } else { 0.0 }, len, [0.82, 0.96, 0.88][i % 3], 0.0)
                            })
                            .collect()
                    }
                    8 => {
                        let len = [1.4, 1.8, 2.0, 1.2][ix(q[5], 4)];
                        [2.0, 6.0, 10.0, 14.0]
                            .iter()
                            .enumerate()
                            .map(|(i, &st)| {
                                let away = odd && i == 3 && q[6] >= self.still;
                                ev(st, if away { a1 } else { 0.0 }, len, [0.92, 0.98, 0.94, 1.0][i], 0.0)
                            })
                            .collect()
                    }
                    9 => {
                        let len = [0.72, 0.82, 0.88, 0.68][ix(q[5], 4)];
                        [2.0, 3.0, 6.0, 7.0, 10.0, 11.0, 14.0, 15.0]
                            .iter()
                            .enumerate()
                            .map(|(i, &st)| {
                                let away = odd && i == 7 && q[6] >= self.still;
                                ev(st, if away { a1 } else { 0.0 }, len, [0.96, 0.84][i % 2], 0.0)
                            })
                            .collect()
                    }
                    10 => {
                        let pats: &[&[(f64, f64)]] = &[
                            &[(0.0, 2.5), (3.0, 2.2), (6.0, 1.6), (8.0, 2.5), (11.0, 2.2), (14.0, 1.6)],
                            &[(0.0, 3.0), (6.0, 1.8), (8.0, 3.0), (11.0, 1.8), (14.0, 1.8)],
                            &[(0.0, 2.2), (3.0, 1.8), (6.0, 1.8), (10.0, 1.8), (12.0, 1.8), (14.0, 1.5)],
                        ];
                        let pat = pats[ix(q[5], 3)];
                        pat.iter()
                            .enumerate()
                            .map(|(i, &(st, len))| {
                                let away = odd && (i + 1 == pat.len()) && q[6] >= self.still;
                                ev(st, if away { a1 } else { 0.0 }, len, [1.0, 0.86, 0.95, 0.96, 0.86, 0.95][i % 6], 0.0)
                            })
                            .collect()
                    }
                    // The house styles: (step, length, chord tone). The last
                    // note of the second bar may go somewhere else, as in
                    // the other locked styles.
                    // And the styles of the eighth batch ("Jungle and drum
                    // and bass" in spec.md): the sub roller, two or three
                    // long notes a bar, the first sliding in; reese steps, a
                    // note of a bar and a half and then two or three short
                    // ones in the second bar; and the wobble, one held note
                    // a bar, the second bar sometimes two.
                    // And three of "New ground", batch 5: grime, two or
                    // three short stabs of a note and then a bar of rest or
                    // one held note (the planner gives it a new figure
                    // every block of eight bars); log drum, two bars of
                    // short notes that answer each other, with the octave
                    // and the fifth; slides, one or two long notes a bar,
                    // each sliding into the next.
                    // And one of MORE_BASS.md: deep space, one held
                    // anchor, an answer after the halftime snare or on a
                    // pickup, and the end of the second bar left empty.
                    17..=20 => {
                        type P = &'static [(f64, f64, f64)];
                        let pat: P = match style {
                            20 => {
                                let figs: [[P; 2]; 4] = [
                                    [&[(0.0, 7.0, 0.0), (10.0, 2.5, 2.0)], &[(0.0, 5.0, 0.0), (10.0, 2.0, 0.0)]],
                                    [&[(0.0, 6.0, 0.0), (14.0, 1.5, 2.0)], &[(0.0, 7.0, 0.0)]],
                                    [&[(0.0, 7.5, 0.0)], &[(2.0, 4.0, 0.0), (10.0, 2.5, 4.0)]],
                                    [&[(0.0, 6.0, 0.0), (10.0, 2.0, 0.0), (13.0, 1.5, 2.0)], &[(0.0, 8.0, 0.0)]],
                                ];
                                figs[ix(q[5], 4)][bar]
                            }
                            17 => {
                                if !odd {
                                    let figs: [P; 6] = [
                                        &[(0.0, 1.5, 0.0), (3.0, 1.5, 0.0), (6.0, 2.0, 0.0)],
                                        &[(0.0, 1.5, 0.0), (2.0, 1.5, 0.0), (8.0, 2.0, 0.0)],
                                        &[(0.0, 2.0, 0.0), (6.0, 1.5, 0.0), (10.0, 2.0, 0.0)],
                                        &[(0.0, 1.5, 0.0), (3.0, 2.0, 0.0)],
                                        &[(0.0, 1.5, 0.0), (4.0, 1.5, 0.0), (7.0, 2.0, 2.0)],
                                        &[(0.0, 2.0, 0.0), (10.0, 1.5, 0.0), (13.0, 1.5, 0.0)],
                                    ];
                                    figs[ix(q[5], 6)]
                                } else {
                                    let rests: [P; 4] = [&[], &[], &[(0.0, 9.0, 0.0)], &[(0.0, 6.0, 0.0)]];
                                    rests[ix((q[5] * 61.7) % 1.0, 4)]
                                }
                            }
                            18 => {
                                let figs: [[P; 2]; 4] = [
                                    [&[(0.0, 1.5, 0.0), (3.0, 1.2, 0.0), (6.0, 1.5, 4.0), (10.0, 1.2, 0.0), (13.0, 1.5, 2.0)], &[(2.0, 1.2, 0.0), (5.0, 1.5, 2.0), (8.0, 1.2, 0.0), (11.0, 1.5, 4.0), (14.0, 1.2, 0.0)]],
                                    [&[(0.0, 1.5, 0.0), (4.0, 1.2, 2.0), (7.0, 1.5, 0.0), (11.0, 1.5, 4.0)], &[(1.0, 1.2, 0.0), (4.0, 1.5, 4.0), (7.0, 1.2, 2.0), (10.0, 1.5, 0.0), (14.0, 1.5, 0.0)]],
                                    [&[(0.0, 1.2, 0.0), (2.0, 1.2, 0.0), (5.0, 1.5, 4.0), (8.0, 1.2, 0.0), (11.0, 1.5, 2.0), (14.0, 1.2, 0.0)], &[(3.0, 1.5, 0.0), (6.0, 1.2, 2.0), (9.0, 1.5, 4.0), (12.0, 1.5, 0.0)]],
                                    [&[(0.0, 1.5, 0.0), (3.0, 1.5, 4.0), (7.0, 1.2, 0.0), (10.0, 1.5, 2.0), (14.0, 1.2, 0.0)], &[(0.0, 1.2, 0.0), (3.0, 1.2, 2.0), (6.0, 1.5, 0.0), (9.0, 1.2, 4.0), (13.0, 1.5, 0.0)]],
                                ];
                                figs[ix(q[5], 4)][bar]
                            }
                            _ => {
                                let figs: [[P; 2]; 4] = [
                                    [&[(0.0, 9.0, 0.0), (10.0, 5.5, 4.0)], &[(0.0, 7.5, 2.0), (8.0, 7.5, 0.0)]],
                                    [&[(0.0, 15.5, 0.0)], &[(0.0, 7.5, 4.0), (8.0, 7.5, 0.0)]],
                                    [&[(0.0, 7.5, 0.0), (8.0, 7.5, 2.0)], &[(0.0, 11.5, 4.0), (12.0, 3.5, 0.0)]],
                                    [&[(0.0, 11.5, 0.0), (12.0, 3.5, 2.0)], &[(0.0, 15.5, 4.0)]],
                                ];
                                figs[ix(q[5], 4)][bar]
                            }
                        };
                        pat.iter()
                            .enumerate()
                            .map(|(i, &(st, len, tone))| {
                                let away = odd && (i + 1 == pat.len()) && q[6] >= self.still;
                                ev(st, if away { a1 } else { tone }, len, [1.0, 0.88, 0.95, 0.9, 0.96, 0.88][i % 6], if style == 19 { 4.0 } else { 0.0 })
                            })
                            .collect()
                    }
                    11..=16 => {
                        let pats: [&[(f64, f64, f64)]; 4] = match style {
                            14 => [
                                &[(0.0, 7.0, 0.0), (8.0, 4.0, 0.0), (12.0, 3.5, 2.0)],
                                &[(0.0, 5.0, 0.0), (6.0, 6.0, 0.0), (12.0, 3.5, 1.0)],
                                &[(0.0, 3.0, 0.0), (4.0, 7.0, 0.0), (12.0, 3.5, 2.0)],
                                &[(0.0, 7.0, 0.0), (10.0, 5.5, 0.0)],
                            ],
                            15 => [
                                &[(8.0, 1.5, 1.0), (11.0, 1.5, 1.0), (14.0, 1.5, 2.0)],
                                &[(10.0, 1.5, 2.0), (13.0, 2.0, 1.0), (15.0, 1.0, 0.0)],
                                &[(8.0, 2.0, 1.0), (12.0, 1.5, 2.0), (14.0, 1.5, 1.0)],
                                &[(6.0, 1.5, 2.0), (12.0, 2.0, 1.0), (14.0, 1.5, 0.0)],
                            ],
                            16 => [
                                &[(0.0, 15.5, 0.0)],
                                &[(0.0, 7.5, 0.0), (8.0, 7.5, 2.0)],
                                &[(0.0, 11.5, 0.0), (12.0, 3.5, 1.0)],
                                &[(0.0, 7.5, 0.0), (8.0, 7.5, 4.0)],
                            ],
                            11 => [
                                &[(2.0, 0.9, 0.0), (3.0, 0.9, 0.0), (6.0, 1.2, 0.0), (10.0, 0.9, 0.0), (11.0, 0.9, 4.0), (14.0, 1.4, 0.0)],
                                &[(3.0, 1.0, 0.0), (6.0, 1.0, 0.0), (7.0, 0.9, 4.0), (10.0, 1.2, 0.0), (14.0, 1.0, 0.0), (15.0, 0.8, 0.0)],
                                &[(2.0, 1.2, 0.0), (5.0, 0.9, 0.0), (7.0, 0.9, 0.0), (10.0, 1.2, 4.0), (13.0, 0.9, 0.0), (15.0, 0.8, 0.0)],
                                &[(1.0, 0.8, 0.0), (3.0, 1.0, 0.0), (6.0, 1.4, 0.0), (9.0, 0.8, 0.0), (11.0, 1.0, 4.0), (14.0, 1.4, 0.0)],
                            ],
                            12 => [
                                &[(0.0, 2.4, 0.0), (3.0, 2.4, 0.0), (6.0, 2.5, 4.0), (10.0, 2.4, 0.0), (13.0, 2.2, 2.0)],
                                &[(0.0, 2.4, 0.0), (3.0, 2.6, 4.0), (7.0, 2.4, 0.0), (10.0, 2.6, 2.0), (14.0, 1.8, 0.0)],
                                &[(0.0, 1.6, 0.0), (2.0, 1.6, 0.0), (6.0, 1.6, 4.0), (8.0, 1.8, 0.0), (11.0, 1.8, 0.0), (14.0, 1.6, 3.0)],
                                &[(0.0, 2.4, 0.0), (3.0, 1.6, 0.0), (6.0, 1.8, 3.0), (8.0, 2.4, 4.0), (11.0, 2.4, 0.0), (14.0, 1.6, 2.0)],
                            ],
                            _ => [
                                &[(0.0, 3.0, 0.0), (7.0, 2.0, 0.0), (10.0, 3.5, 0.0)],
                                &[(0.0, 5.0, 0.0), (11.0, 2.0, 0.0), (14.0, 1.8, 4.0)],
                                &[(3.0, 3.0, 0.0), (8.0, 2.5, 0.0), (11.0, 3.0, 0.0)],
                                &[(0.0, 2.0, 0.0), (3.0, 4.0, 0.0), (10.0, 2.0, 0.0), (13.0, 2.5, 0.0)],
                            ],
                        };
                        let pat: &[(f64, f64, f64)] = if style == 15 && !odd {
                            &[(0.0, 22.0, 0.0)]
                        } else if style == 16 && !odd {
                            &[(0.0, 15.5, 0.0)]
                        } else {
                            pats[ix(q[5], 4)]
                        };
                        pat.iter()
                            .enumerate()
                            .map(|(i, &(st, len, tone))| {
                                let away = odd && (i + 1 == pat.len()) && q[6] >= self.still;
                                ev(st, if away { a1 } else { tone }, len, [1.0, 0.88, 0.95, 0.9, 0.96, 0.88][i % 6], if style == 14 && i == 0 { 1.0 } else { 0.0 })
                            })
                            .collect()
                    }
                    _ => self
                        .rhythm
                        .iter()
                        .enumerate()
                        .map(|(i, e)| {
                            let mut idx = self.contour[i];
                            // The second bar: the last note or two go somewhere else.
                            if self.vary && odd && i > 0 && i + 2 >= self.rhythm.len() {
                                idx = (idx + 2) % 5;
                            }
                            ev(
                                e[0],
                                idx as f64,
                                e[1],
                                if i == 0 { 1.0 } else { 0.8 + ((i % 3) as f64 * 0.06) },
                                if i > 0 && (i + bar) % 4 == 3 { 1.0 } else { 0.0 },
                            )
                        })
                        .collect(),
                }
            })
            .collect();
        // More melodic: below the default, roots and octaves after a bar's
        // first note turn into thirds and sevenths.
        if self.tune > 0.0 {
            for (bar, evs) in ph.iter_mut().enumerate() {
                for (i, e) in evs.iter_mut().enumerate() {
                    let h = ((q[(i + (bar * 3)) % 8] * 7.13) + (i as f64 * 0.37) + (bar as f64 * 0.61)) % 1.0;
                    if i > 0 && (e[1] == 0.0 || e[1] == 4.0) && h < (self.tune * 0.8) {
                        e[1] = if ((h * 97.0) % 1.0) < 0.5 { 1.0 } else { 3.0 };
                    }
                }
            }
        }
        if self.rest_odd && [1, 3, 5].contains(&style) {
            ph[1].truncate(1);
        }
        ph
    }

    /// Off the one: a bar's downbeat note waits for the "and" of one or for
    /// beat two, and is that much shorter.
    fn offbeat(&self, ph: &Phrase, v: f64, w: f64) -> Phrase {
        ph.iter()
            .enumerate()
            .map(|(bi, bar)| {
                let to = if v < 0.5 { 2.0 } else { 4.0 };
                let first = bar.iter().position(|e| e[0] == 0.0);
                match first {
                    Some(fi) if (bi == 0 || w < 0.6) && bar.iter().enumerate().all(|(i, e)| i == fi || e[0] > to) => bar
                        .iter()
                        .enumerate()
                        .map(|(i, e)| if i == fi { ev(to, e[1], (e[2] - to).max(1.0), e[3], e[4]) } else { *e })
                        .collect(),
                    _ => bar.clone(),
                }
            })
            .collect()
    }

    /// The chord's notes as semitones from the key's root, placed as low as
    /// the sub allows.
    fn tones(&self, chord: &[i32]) -> Vec<i32> {
        let mut base = chord[0].rem_euclid(12);
        while (base - 12) >= self.low {
            base -= 12;
        }
        let mut out: Vec<i32> = chord.iter().map(|c| base + (c - chord[0])).collect();
        out.push(base + 12);
        out
    }
    /// Too high: the same note an octave down.
    fn fit(&self, mut semi: i32) -> i32 {
        while semi > self.top {
            semi -= 12;
        }
        semi.max(self.low)
    }
    fn note(&self, e: &Ev, bar: usize, st: f64, up: i32) -> Ev {
        let cycle = self.chord_bars.len();
        let tn = self.tones(&self.chords[self.chord_bars[bar % cycle]]);
        ev(st, (self.fit(tn[e[1] as usize]) + up) as f64, e[2], e[3], e[4])
    }

    /// A phrase as notes: see the forms in riddim.scd.
    fn render(&self, ph: &Phrase, up: i32, form: i32) -> Pattern {
        let c2 = self.chord_bars.len().max(2);
        match form {
            4 => (0..4).map(|bar| if bar == 3 { vec![] } else { ph[bar % 2].iter().map(|e| self.note(e, bar, e[0], up)).collect() }).collect(),
            3 => (0..3 * c2).map(|bar| [&ph[0], &ph[1], &ph[0]][bar % 3].iter().map(|e| self.note(e, bar, e[0], up)).collect()).collect(),
            5 => {
                let mut fig: Vec<Ev> = ph[0].clone();
                fig.extend(ph[1].iter().filter(|e| e[0] < 4.0).map(|e| ev(e[0] + 16.0, e[1], e[2], e[3], e[4])));
                let mut bars: Pattern = vec![Vec::new(); 5 * c2];
                for k in 0..4 * c2 {
                    for e in &fig {
                        let st = (k as f64 * 20.0) + e[0];
                        let bar = (st / 16.0).floor() as usize;
                        let n = self.note(e, bar, st - (bar as f64 * 16.0), up);
                        bars[bar].push(n);
                    }
                }
                bars
            }
            _ => (0..c2).map(|bar| ph[bar % 2].iter().map(|e| self.note(e, bar, e[0], up)).collect()).collect(),
        }
    }
}

fn sort_bar(bar: &mut [Ev]) {
    bar.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
}

/// More notes (`x_bass_notes`; BASSLINE_VARIETY.md, step 3): a pass over a
/// phrase as it is played. What it adds, how often, and what it leaves
/// alone are said in `engine/riddim.scd`. Eight numbers a bar from `gen`.
#[allow(clippy::too_many_arguments)]
fn more_notes(pat: &Pattern, gen: &mut Rng, style: i32, x_notes: f64, x_join: f64, x_kind: f64, floor_of: f64, ceil_of: f64, kick_steps: &[f64], chord_bars: &[usize], scale: &[i32; 7]) -> Pattern {
    let n = pat.len();
    let mut out: Pattern = pat.clone();
    if n == 0 {
        return out;
    }
    let cycle = chord_bars.len();
    let do_app = x_kind < 0.5;
    let do_pass = x_kind < 0.25 || (0.5..0.75).contains(&x_kind);
    let do_oct = x_kind < 0.25 || x_kind >= 0.75;
    let dub_fam = style <= 5 || [14, 15, 16, 19, 20].contains(&style);
    #[allow(clippy::too_many_arguments)]
    fn put(out: &mut Pattern, kick_steps: &[f64], style: i32, bi: usize, slot: f64, semi: f64, lvl: f64, len: f64) {
        let n = out.len();
        let at = out[bi].iter().position(|e| (e[0] - slot).abs() < 1.0);
        let held = out[bi].iter().position(|e| e[0] < slot && (e[0] + e[2]) > slot);
        let mut ok = !out[(bi + n - 1) % n].iter().any(|e| ((e[0] + e[2]) - 16.0) > slot);
        // (Where two notes are already sounding, a slide into a slide,
        // there is no room to make.)
        if out[bi].iter().filter(|e| e[0] < slot && (e[0] + e[2]) > slot).count() > 1 {
            ok = false;
        }
        if ok {
            if let Some(i) = at {
                let e = &mut out[bi][i];
                if e[2] <= 1.2 && e[0] > 0.0 && e[4] == 0.0 {
                    e[1] = semi;
                }
                ok = false;
            }
        }
        // (A locked style is its rhythm: nothing new where its kick lands,
        // and in the two rolling ones nothing new at all.)
        if ok && style >= 6 && ([7, 9].contains(&style) || kick_steps.iter().any(|s| *s == slot)) {
            ok = false;
        }
        // (A held note gives up four tenths of its length at the most.)
        if ok {
            if let Some(i) = held {
                let e = &mut out[bi][i];
                if (e[2] >= 4.0 && kick_steps.iter().any(|s| *s == slot)) || (slot - e[0]) < 0.5 || (slot - e[0]) < (0.6 * e[2]) {
                    ok = false;
                } else {
                    e[2] = slot - e[0];
                }
            }
        }
        if ok {
            out[bi].push(ev(slot, semi, len, round_to(lvl, 0.01), 0.0));
            sort_bar(&mut out[bi]);
        }
    }
    let near = |p: f64, z: f64, line: bool| -> Option<f64> {
        let dn = (p - 1.0) >= floor_of;
        let up = (p + 1.0) <= ceil_of;
        if line && dub_fam && z < 0.3 && (p - 2.0) >= floor_of {
            Some(p - 2.0)
        } else if dn && (!up || ((z * 7.3) % 1.0) < 0.6) {
            Some(p - 1.0)
        } else if up {
            Some(p + 1.0)
        } else {
            None
        }
    };
    for bi in 0..n {
        let mut z = [0.0; 8];
        for v in z.iter_mut() {
            *v = gen.next();
        }
        if do_oct && z[0] < (x_notes * 0.25) {
            let c: Vec<usize> = (0..out[bi].len()).filter(|i| out[bi][*i][0] >= 8.0 && out[bi][*i][4] == 0.0).collect();
            if !c.is_empty() {
                let e = &mut out[bi][c[ix(z[1], c.len())]];
                if (e[1] + 12.0) <= ceil_of {
                    e[1] += 12.0;
                } else if (e[1] - 12.0) >= floor_of {
                    e[1] -= 12.0;
                }
            }
        }
        // (The next bar as it stands now: its first note, if it is on the one.)
        let nb: Option<Ev> = out[(bi + 1) % n].first().copied();
        // (What is led to and passed between is the phrase's own notes, as
        // they stand here, not one this pass has added.)
        let was: Bar = out[bi].clone();
        if let Some(t) = nb {
            let change = chord_bars[bi % cycle] != chord_bars[(bi + 1) % cycle];
            // (Joined, `x_bass_join`: where the bass says the same note
            // on both sides of a bar line, the new bar is led into,
            // whatever the kinds are.)
            let join = x_join > 0.0 && t[0] == 0.0 && t[4] == 0.0 && was.last().map(|e| e[1] == t[1] && e[0] < 15.0).unwrap_or(false) && z[7] < x_join;
            if join || (do_app && t[0] == 0.0 && t[4] == 0.0 && z[2] < (x_notes * 0.5 * if change { 1.5 } else { 1.0 })) {
                if let Some(s) = near(t[1], z[5], true) {
                    put(&mut out, kick_steps, style, bi, 15.0, s, t[3] * 0.7, 0.75);
                }
            }
        }
        if do_app && z[3] < (x_notes * 0.25) {
            let c: Vec<Ev> = was.iter().filter(|e| e[0] >= 2.0 && e[0] == e[0].floor() && e[4] == 0.0).copied().collect();
            if !c.is_empty() {
                let e = c[ix(z[4], c.len())];
                if let Some(s) = near(e[1], (z[5] * 3.7) % 1.0, false) {
                    put(&mut out, kick_steps, style, bi, e[0] - 1.0, s, e[3] * 0.7, 0.75);
                }
            }
        }
        if do_pass && z[6] < (x_notes * 0.5) {
            let bar: &Bar = &was;
            for i in 0..bar.len().saturating_sub(1) {
                let (a, b) = (bar[i], bar[i + 1]);
                if (b[1] - a[1]).abs() >= 3.0 && (b[0] - a[0]) >= 3.0 && b[4] == 0.0 {
                    let (lo, hi, mid) = (a[1].min(b[1]) as i32, a[1].max(b[1]) as i32, (a[1] + b[1]) / 2.0);
                    let mut best: Option<f64> = None;
                    for s in (lo + 1)..hi {
                        if scale.contains(&s.rem_euclid(12)) && best.map(|x| (s as f64 - mid).abs() < (x - mid).abs()).unwrap_or(true) {
                            best = Some(s as f64);
                        }
                    }
                    if let Some(p) = best {
                        put(&mut out, kick_steps, style, bi, a[0].floor() + ((b[0] - a[0]) / 2.0).floor(), p, b[3] * 0.65, 1.0);
                        break;
                    }
                }
            }
        }
    }
    out
}

/// The turnaround bar (`x_bass_turn`): the phrase written out to `len`
/// bars, the last of them another bar. None where it cannot be (a phrase
/// whose length does not go into `len`, or an empty one). See
/// `engine/riddim.scd`.
fn turn_bar(pat: &Pattern, len: usize, kind: usize, floor_of: f64, ceil_of: f64) -> Option<Pattern> {
    let n = pat.len();
    if n == 0 || len % n != 0 || pat.iter().all(|b| b.is_empty()) {
        return None;
    }
    let mut out: Pattern = (0..len).map(|i| pat[i % n].clone()).collect();
    let lift = |p: f64, by: f64| -> f64 {
        if (p + by) <= ceil_of {
            p + by
        } else if (p + by - 12.0) >= floor_of {
            p + by - 12.0
        } else {
            p
        }
    };
    // (A kind that leaves this bar as it was gives way to the next.)
    let mut last: Bar = out[len - 1].clone();
    for tries in 0..4 {
    let kind = (kind + tries) % 4;
    last = out[len - 1].clone();
    match kind {
        0 => {
            for e in last.iter_mut() {
                if e[0] >= 8.0 && e[4] == 0.0 {
                    e[1] = lift(e[1], 7.0);
                }
            }
        }
        1 => {
            let first: Option<Ev> = out[0].iter().find(|e| e[0] == 0.0).copied();
            last.retain(|e| e[0] < 12.0);
            for e in last.iter_mut() {
                if (e[0] + e[2]) > 12.0 {
                    e[2] = (12.0 - e[0]).max(0.5);
                }
            }
            if let Some(f) = first {
                last.push(ev(15.0, f[1], 0.75, round_to(f[3] * 0.7, 0.01), 0.0));
            }
        }
        _ => {
            let before: Bar = last.iter().filter(|e| e[0] < 12.0).copied().collect();
            let rf: Option<Ev> = before.last().copied().or(last.first().copied());
            last = before;
            for e in last.iter_mut() {
                if (e[0] + e[2]) > 12.0 {
                    e[2] = (12.0 - e[0]).max(0.5);
                }
            }
            if let Some(r) = rf {
                last.push(ev(12.0, r[1], 0.8, round_to(r[3] * 0.8, 0.01), 0.0));
                last.push(ev(13.0, lift(r[1], if kind == 2 { 12.0 } else { 7.0 }), 0.8, round_to(r[3] * 0.7, 0.01), 0.0));
                last.push(ev(14.0, r[1], 0.8, round_to(r[3] * 0.85, 0.01), 0.0));
            }
        }
    }
    if last != out[len - 1] {
        break;
    }
    }
    out[len - 1] = last;
    Some(out)
}

/// What a riddim is called: its drums, its key and its mode.
pub fn name_of(skeleton: Skeleton, root: i32, mode: Mode) -> String {
    format!(
        "{} in {} {}",
        match skeleton {
            Skeleton::Onedrop => "one-drop",
            Skeleton::Rockers => "rockers",
            Skeleton::Steppers => "steppers",
        },
        NOTE_NAMES[root.rem_euclid(12) as usize],
        match mode {
            Mode::Dorian => "minor (dorian)",
            Mode::Phrygian => "phrygian",
            Mode::Ionian => "major",
            Mode::Mixolydian => "major (mixolydian)",
            _ => "minor",
        }
    )
}

/// Make a riddim from a seed. `tint` is None, or [warm, light], each 0 to
/// 1: a lean on the key from outside. `lowest_hz` is the lowest note the
/// sub is allowed.
pub fn generate(seed: f64, tint: Option<[f64; 2]>, feel: &Feel, lowest_hz: f64) -> Riddim {
    let mut rnd = Rng::new(seed);
    let mut rf = Rng::new(seed_mix(seed, 6160.0));
    // The bass style's own random numbers.
    let mut rb = Rng::new(seed_mix(seed, 7270.0));
    let mut q = [0.0; 8];
    for v in q.iter_mut() {
        *v = rb.next();
    }

    let slow = clip(feel.slow, 0.0, 1.0);
    let sparse = clip(feel.sparse, 0.0, 1.0);
    let still = clip(feel.static_, 0.0, 1.0);
    // How far the dial is below its default, toward melody: 0 to 1.
    let tune = clip((0.7 - still) / 0.7, 0.0, 1.0);
    let x_phryg = clip(feel.phrygian, 0.0, 1.0);
    let x_off = clip(feel.offbeat, 0.0, 1.0);
    let x_four = clip(feel.phrase4, 0.0, 1.0);
    let x_poly = clip(feel.poly, 0.0, 1.0);

    // Key: the root is a note the sub plays well, leaning to the low ones.
    let low_midi = cpsmidi(lowest_hz).ceil() as i32;
    let series: Vec<i32> = if low_midi <= 33 { (low_midi..=33).collect() } else { (33..=low_midi).rev().collect() };
    let mut roots: Vec<i32> = series.into_iter().filter(|&m| midicps(m as f64) >= (lowest_hz * 0.995)).collect();
    if roots.is_empty() {
        roots = vec![33];
    }
    let mut pool = roots.clone();
    pool.extend(roots.iter().filter(|&&m| m <= 29));
    let mut root = pool[ix(rnd.next(), pool.len())];
    let mut mode = [Mode::Aeolian, Mode::Aeolian, Mode::Dorian][ix(rnd.next(), 3)];
    if let Some(t) = tint {
        let mut tr = Rng::new(seed_mix(seed, 5150.0));
        let mut sorted = roots.clone();
        sorted.sort();
        mode = if tr.next() < (0.1 + (0.5 * clip(t[0], 0.0, 1.0))) { Mode::Dorian } else { Mode::Aeolian };
        let u = tr.next().powf(2f64.powf((0.5 - clip(t[1], 0.0, 1.0)) * 2.0));
        root = sorted[ix(u, sorted.len())];
    }
    // Phrygian, the flat second: it has a generator of its own.
    if mode == Mode::Aeolian {
        let odds = match tint {
            Some(t) => x_phryg * (0.5 + (1.5 * (1.0 - clip(t[0], 0.0, 1.0)))),
            None => x_phryg,
        };
        if Rng::new(seed_mix(seed, 6161.0)).next() < odds {
            mode = Mode::Phrygian;
        }
    }
    // Major keys (`x_major`): the odds that the riddim is major, whatever
    // minor it had drawn: ionian one time in three, mixolydian two. One
    // number from a generator of its own, and the choice of the two made
    // out of it, so at 0 nothing else about any riddim moves.
    let x_major = clip(feel.major, 0.0, 1.0);
    let hm = Rng::new(seed_mix(seed, 6163.0)).next();
    if hm < x_major {
        mode = if ((hm * 61.7) % 1.0) < (1.0 / 3.0) { Mode::Ionian } else { Mode::Mixolydian };
    }
    let scale: [i32; 7] = mode.scale();
    let x_fast = clip(feel.fast, 0.0, 1.0);
    // (House tempo, `x_house_bpm`: the same draw gives 120 to 128.)
    // (A tempo pin, `x_tempo_pin`, rides in the same slot: 60 or more is
    // a tempo in BPM, and the same draw gives it to within 3%. Slower,
    // Faster and House tempo are then left out.)
    let pin = if feel.house_bpm >= 60.0 { round1(feel.house_bpm) } else { 0.0 };
    let x_house_bpm = pin == 0.0 && feel.house_bpm > 0.5;
    let tempo = rnd.next();
    let bpm = if pin > 0.0 { round1(pin * (0.97 + (0.06 * tempo))) } else { round1((if x_house_bpm { 120.0 + (tempo * 9.0).floor() } else { 116.0 + (tempo * 29.0).floor() }) * (1.0 - (0.45 * slow)) * if x_fast > 0.0 { 1.0 + (0.25 * x_fast) } else { 1.0 }) };
    let mut skeleton = [Skeleton::Onedrop, Skeleton::Onedrop, Skeleton::Rockers, Skeleton::Steppers][ix(rnd.next(), 4)];
    // Sparser: four kicks a bar become two, and two become one.
    let u = rf.next();
    if skeleton == Skeleton::Steppers && u < sparse {
        skeleton = Skeleton::Rockers;
    }
    if skeleton == Skeleton::Rockers && u < (sparse * 0.5) {
        skeleton = Skeleton::Onedrop;
    }
    // Steppers (`x_steppers`): the odds that the riddim is a steppers,
    // four kicks to the bar, whatever it had drawn and whatever Sparser
    // made of it. Only the kick: the snare stays on three and the swing
    // and the lag are the riddim's own, which Four on the floor takes
    // away. One number from a generator of its own, so at 0 nothing about
    // any riddim moves.
    let x_steppers = clip(feel.steppers, 0.0, 1.0);
    if Rng::new(seed_mix(seed, 6164.0)).next() < x_steppers {
        skeleton = Skeleton::Steppers;
    }
    let x_four_floor = feel.four_floor > 0.5;
    let x_dancehall = feel.dancehall > 0.5;
    let mut swing = round_to(0.04 + (rnd.next() * 0.12), 0.01);
    let mut lag = round_to(0.004 + (rnd.next() * 0.008), 0.001);
    if x_four_floor || x_dancehall {
        skeleton = Skeleton::Steppers;
        swing = 0.0;
        lag = 0.0;
    }

    // One or two chords, built in thirds on a degree of the scale.
    let chord_on = |d: usize| -> Vec<i32> {
        (0..4)
            .map(|i| {
                let idx = d + (i * 2);
                scale[idx % 7] + (12 * (idx / 7) as i32)
            })
            .collect()
    };
    let u = rnd.next();
    let mut degree2 = [3usize, 3, 6, 6, 4, 5][ix(rnd.next(), 6)];
    // (In ionian the chord on the seventh degree is diminished: the
    // second's, a minor chord, is played in its place.)
    if mode == Mode::Ionian && degree2 == 6 {
        degree2 = 1;
    }
    let bars2: Vec<usize> = [[0usize, 0, 1, 1], [0, 0, 0, 1], [0, 1, 0, 1], [0, 0, 1, 0]][ix(rnd.next(), 4)].to_vec();
    // Below the default the odds of a single chord fall away to none.
    let single = u < if still >= 0.7 { 0.4 + (0.55 * still) } else { 0.785 * (still / 0.7).powf(1.5) };
    let (mut chords, mut chord_bars) = if single { (vec![chord_on(0)], vec![0usize, 0]) } else { (vec![chord_on(0), chord_on(degree2)], bars2) };
    // More chords (`x_chords_more`; BASSLINE_VARIETY.md): the odds that
    // the riddim has three or four chords over four bars, whatever Melodic
    // made of it. One number from a generator of its own. See riddim.scd.
    let x_chords = clip(feel.chords, 0.0, 1.0);
    {
        let hc = Rng::new(seed_mix(seed, 9940.0)).next();
        if hc < x_chords {
            let progs: [[usize; 4]; 4] = match mode {
                Mode::Dorian => [[0, 0, 3, 6], [0, 3, 6, 3], [0, 6, 3, 0], [0, 0, 6, 3]],
                Mode::Phrygian => [[0, 0, 5, 6], [0, 1, 0, 6], [0, 5, 1, 0], [0, 0, 1, 6]],
                Mode::Ionian => [[0, 0, 3, 4], [0, 3, 0, 4], [0, 5, 3, 4], [0, 3, 4, 3]],
                Mode::Mixolydian => [[0, 0, 3, 4], [0, 3, 0, 4], [0, 5, 3, 4], [0, 6, 3, 0]],
                _ => [[0, 0, 5, 6], [0, 3, 5, 4], [0, 5, 3, 6], [0, 0, 3, 4]],
            };
            let prog = progs[((((hc / x_chords) * 61.7) % 1.0) * 4.0).floor().min(3.0) as usize];
            let mut degs: Vec<usize> = Vec::new();
            for d in prog {
                if !degs.contains(&d) {
                    degs.push(d);
                }
            }
            chords = degs.iter().map(|d| chord_on(*d)).collect();
            chord_bars = prog.iter().map(|d| degs.iter().position(|x| x == d).unwrap()).collect();
        }
    }

    // Bass: one rhythm and one contour for the riddim.
    let rhythm = BASS_RHYTHMS[ix(rnd.next(), 8)];
    let mut contour = [0usize; 5];
    for (i, c) in contour.iter_mut().enumerate() {
        let mut v = if i == 0 {
            if rnd.next() < 0.88 {
                0
            } else {
                2
            }
        } else {
            [0usize, 0, 1, 2, 2, 3, 4, 1][ix(rnd.next(), 8)]
        };
        let a = rf.next();
        let b = rf.next();
        if i > 0 && a < still {
            v = if b < 0.75 { 0 } else { 2 };
        }
        *c = v;
    }
    // (Two numbers that once chose a sparse rhythm: still drawn.)
    rf.next();
    rf.next();
    let vary = rf.next() >= still;
    // Sparser: in some riddims every other bar is the downbeat alone.
    let rest_odd = rf.next() < (sparse * 0.4);
    let preset_bass = (round1(feel.bass) as i32).clamp(0, 20);
    // A bass style drawn for the track (`feel_bass_b`, `feel_bass_c`;
    // BASSLINE_VARIETY.md, step 4): among the preset's style, which counts
    // twice, and the others that are up. From a generator of its own.
    let mut pool = vec![preset_bass, preset_bass];
    for v in [feel.bass_b, feel.bass_c, feel.bass_d] {
        let s = (round1(v) as i32).clamp(0, 20);
        if s > 0 {
            pool.push(s);
        }
    }
    let asked = if pool.len() > 2 { pool[ix(Rng::new(seed_mix(seed, 9950.0)).next(), pool.len())] } else { preset_bass };
    // Styles inside a track (`x_bass_within`; Eli, q314: "wander between
    // and also within"): in this share of the tracks that have styles to
    // draw from, every chapter after the first draws another of them than
    // the one before, and a chapter is four to six blocks long. From
    // generators of its own. See `engine/riddim.scd`.
    let within = feel.within > 0.0 && pool.len() > 2 && Rng::new(seed_mix(seed, 9951.0)).next() < clip(feel.within, 0.0, 1.0);
    let mut rw = Rng::new(seed_mix(seed, 9952.0));
    let x_join = clip(feel.join, 0.0, 1.0);
    let x_unlock = clip(feel.unlock, 0.0, 1.0);
    let x_notes = clip(feel.notes, 0.0, 1.0);
    let x_kind = clip(feel.notes_kind, 0.0, 1.0);
    let x_turn = clip(feel.turn, 0.0, 1.0);
    let low = low_midi - root; // how far below the root the sub allows
    let mut top = low + round1(19.0 - (7.0 * still)) as i32;
    // House bass styles (`house roll`, `organ house`, `deep sub`) rely on
    // octave jumps (`+12`); never fold them back down to the root.
    if asked >= 11 {
        top = top.max(12);
    }
    // (And a locked style that is unlocked, `x_bass_unlock`.)
    if x_unlock > 0.0 && asked >= 6 {
        top = top.max(12);
    }

    let g = Gen { still, tune, rest_odd, vary, rhythm, contour, low, top, chords: chords.clone(), chord_bars: chord_bars.clone() };

    let choose = |v: f64| -> i32 {
        let w = [1.0, 1.2, 1.0, 0.8, 1.5 * (1.0 - sparse)];
        let mut x = v * w.iter().sum::<f64>();
        let mut i = 0;
        while i < 4 && x >= w[i] {
            x -= w[i];
            i += 1;
        }
        i as i32 + 1
    };

    // Drums, by skeleton.
    let kick_bar: Bar = match skeleton {
        Skeleton::Onedrop => vec![ev(8.0, 1.0, 0.0, 0.0, 0.0)],
        Skeleton::Rockers => vec![ev(0.0, 1.0, 0.0, 0.0, 0.0), ev(8.0, 0.95, 0.0, 0.0, 0.0)],
        Skeleton::Steppers => vec![ev(0.0, 1.0, 0.0, 0.0, 0.0), ev(4.0, 0.9, 0.0, 0.0, 0.0), ev(8.0, 1.0, 0.0, 0.0, 0.0), ev(12.0, 0.9, 0.0, 0.0, 0.0)],
    };
    let snare_bar: Bar = vec![ev(8.0, 1.0, [0.2, 0.4, 0.4, 0.7][ix(rnd.next(), 4)], 0.0, 0.0)];
    let mut fill: Bar = vec![ev([15.0, 14.0, 6.0][ix(rnd.next(), 3)], 0.45, 0.2, 0.0, 0.0)];
    // Sparser: the fill in the fourth bar goes.
    if rf.next() < sparse {
        fill.clear();
    }
    let mut last_snare = snare_bar.clone();
    last_snare.extend(fill.iter().copied());
    let mut snare: Pattern = vec![snare_bar.clone(), snare_bar.clone(), snare_bar, last_snare];
    if x_four_floor && !x_dancehall {
        let st = snare[0][0][2];
        let base_sn: Bar = vec![ev(4.0, 0.85, st, 0.0, 0.0), ev(12.0, 0.9, st, 0.0, 0.0)];
        let mut last_sn = base_sn.clone();
        last_sn.extend(fill);
        snare = vec![base_sn.clone(), base_sn.clone(), base_sn, last_sn];
    }
    if x_dancehall {
        let st = snare[0][0][2].max(0.55);
        let dembow: Bar = vec![ev(3.0, 0.85, st * 0.7, 0.0, 0.0), ev(6.0, 1.0, st, 0.0, 0.0), ev(11.0, 0.85, st * 0.7, 0.0, 0.0), ev(14.0, 1.0, st, 0.0, 0.0)];
        let mut last_sn = dembow.clone();
        last_sn.push(ev(15.0, 0.5, 0.3, 0.0, 0.0));
        snare = vec![dembow.clone(), dembow.clone(), dembow, last_sn];
    }
    let mut hat_bar: Bar = (0..8).map(|i| ev(i as f64 * 2.0, if i % 2 == 1 { 0.8 } else { 0.5 }, 0.03, 0.0, 0.0)).collect();
    if rnd.next() >= 0.6 {
        hat_bar.push(ev(3.0, 0.35, 0.02, 0.0, 0.0));
        hat_bar.push(ev(11.0, 0.35, 0.02, 0.0, 0.0));
    }
    // Sparser: the hat keeps only its offbeats, or two of them, or goes.
    let u = rf.next();
    if u < (sparse * 0.3) {
        hat_bar = vec![];
    } else if u < (sparse * 0.65) {
        hat_bar = vec![ev(6.0, 0.7, 0.03, 0.0, 0.0), ev(14.0, 0.8, 0.03, 0.0, 0.0)];
    } else if u < (sparse * 1.15) {
        hat_bar = [2.0, 6.0, 10.0, 14.0].iter().map(|&st| ev(st, 0.8, 0.03, 0.0, 0.0)).collect();
    }
    sort_bar(&mut hat_bar);
    if x_dancehall {
        hat_bar = (0..8).map(|i| ev((i * 2) as f64, if i % 2 == 1 { 0.85 } else { 0.45 }, 0.03, 0.0, 0.0)).collect();
        hat_bar.push(ev(15.0, 0.4, 0.02, 0.0, 0.0));
    }

    // The chords: skank on the offbeats, a bubble some of the time, and a
    // stab or two per cycle somewhere off the beat.
    let sk = |list: &[[f64; 3]]| -> Bar { list.iter().map(|e| ev(e[0], e[1], e[2], 0.0, 0.0)).collect() };
    let mut skank_bar: Bar = match ix(rnd.next(), 3) {
        0 | 1 => sk(&[[4.0, 1.0, 1.0], [12.0, 0.9, 1.0]]),
        _ => sk(&[[4.0, 1.0, 1.0], [5.0, 0.5, 1.0], [12.0, 0.9, 1.0], [13.0, 0.5, 1.0]]),
    };
    let u = rf.next();
    if u < (sparse * 0.3) {
        skank_bar = vec![];
    } else if u < (sparse * 0.5) {
        skank_bar = sk(&[[4.0, 1.0, 1.0]]);
    } else if u < (sparse * 0.75) {
        skank_bar = sk(&[[12.0, 0.9, 1.0]]);
    }
    let mut organ_bar: Bar = match ix(rnd.next(), 4) {
        0 => sk(&[[2.0, 0.8, 1.0], [3.0, 0.5, 0.7], [6.0, 0.8, 1.0], [7.0, 0.5, 0.7], [10.0, 0.8, 1.0], [11.0, 0.5, 0.7], [14.0, 0.8, 1.0], [15.0, 0.5, 0.7]]),
        1 => sk(&[[2.0, 0.8, 1.0], [6.0, 0.8, 1.0], [10.0, 0.8, 1.0], [14.0, 0.8, 1.0]]),
        2 => sk(&[[2.0, 0.8, 1.0], [3.0, 0.5, 0.7], [10.0, 0.8, 1.0], [11.0, 0.5, 0.7]]),
        _ => vec![],
    };
    if rf.next() < sparse {
        organ_bar = vec![];
    }
    let stab_steps = [3.0, 6.0, 7.0, 10.0, 11.0, 14.0];

    let bass = g.render(&g.base_phrase(if asked > 0 { asked } else { choose(q[0]) }, &q), 0, 0);
    let hat4: Bar = hat_bar.iter().map(|e| if e[0] == 14.0 { ev(14.0, 0.9, 0.2, 0.0, 0.0) } else { *e }).collect();
    let hat: Pattern = vec![hat_bar.clone(), hat_bar.clone(), hat_bar, hat4];
    let stab: Pattern = (0..4)
        .map(|bar| {
            let a = rnd.next();
            let st = stab_steps[ix(rnd.next(), 6)];
            let lv = 0.7 + (rnd.next() * 0.25);
            if a < if bar == 0 { 0.8 } else { 0.35 * (1.0 - (sparse * 0.7)) } {
                vec![ev(st, lv, 2.0, 0.0, 0.0)]
            } else {
                vec![]
            }
        })
        .collect();

    // Life: 10 to 20 minutes, in whole phrases, and then the airlock.
    // Shorter songs (`feel_short`) brings that down, to 3 to 6 at 1.
    let x_short = clip(feel.short, 0.0, 1.0);
    let bar_dur = 240.0 / bpm;
    let minutes = (10.0 - (7.0 * x_short)) * (1.0 + rnd.next());
    // Gap between tracks (`feel_gap`) is the share of those 5 to 9 seconds
    // that is kept, never less than a bar: at 1 it is what it was.
    let airlock = ((((5.0 + (rnd.next() * 4.0)) * clip(feel.gap, 0.0, 1.0)) / bar_dur).ceil() as i64).max(1);
    let life_bars = round1((minutes * 60.0 / bar_dur) / 16.0) as i64 * 16;
    let bars = life_bars + airlock;
    let name = name_of(skeleton, root, mode);

    // ---- the plan ----------------------------------------------------
    // The riddim is planned in blocks of eight bars: the machine's model of
    // boredom. See riddim.scd for the whole account.
    let mut rp = Rng::new(seed_mix(seed, 8380.0));
    let restless = clip(feel.restless, 0.0, 1.0);
    let n_blocks = (life_bars as f64 / 8.0).ceil() as usize + 1;
    // pitch, place, dur, spectrum, dyn, density
    let mut stale = [0.0f64; 6];
    let mut budget = 0.0f64;
    let mut style = 0i32;
    let mut phrase: Phrase = vec![vec![], vec![]];
    let mut left = 0i32;
    let mut history: Vec<Phrase> = Vec::new();
    let mut phrases: Vec<Pattern> = Vec::new();
    let mut mids: Vec<Option<Pattern>> = Vec::new();
    let mut off: Vec<&'static str> = Vec::new();
    let mut lean = -1i32;
    let mut dyn_ = 1.0f64;
    let mut duet = 0i32;
    let mut duet_kind = 0usize;
    // The experiments' own random numbers: five for every chapter.
    let mut rx = Rng::new(seed_mix(seed, 9490.0));
    let mut form = 0i32;
    let mut off_one = false;
    // The bass's subject (`x_subject`). A phrase has two or three
    // landmarks: its first note, its last (the late answer), and its
    // longest. For the first blocks of a chapter (two at the least, six
    // with the dial full) they are left alone, no old phrase is brought
    // back over them, and the notes around them change one at a time, so
    // that there is something to know the phrase by while it develops. At
    // 0 the plan is as it was.
    let x_subj = clip(feel.subject, 0.0, 1.0);
    let mut marks: Vec<(usize, f64)> = Vec::new();
    // The soft half of a locked style's accent, as (bar, step): the rule
    // that grows a passing note leaves these as the chapter wrote them.
    let mut soft: Vec<(usize, f64)> = Vec::new();
    let mut age = 0i64;
    let layers = ["hat", "skank", "organ", "stab"];
    let mut plan: Vec<Block> = Vec::with_capacity(n_blocks);
    // Switch-up (`x_switch`): every chapter gets a second phrase, which
    // the bass may come back from a drop with. A generator of its own,
    // twenty-eight numbers a chapter whatever is made of them, so the plan
    // is what it was.
    let mut rs = Rng::new(seed_mix(seed, 9900.0));
    let mut rg = Rng::new(seed_mix(seed, 9960.0));
    let mut grime_fig = -1i32;
    // Grime in eight-bar A and B (`x_grime_ab`; MORE_BASS.md): one figure
    // for the chapter, A, in every other block, and between them B, which
    // is A with one thing changed: its first stab two sixteenths late, an
    // early cut to silence, or a slide up into its last note. The same
    // eight numbers a block. See `engine/riddim.scd`.
    let x_ab = feel.ab > 0.5;
    let mut grime_a: Option<Phrase> = None;
    let mut grime_n = 0i32;
    let mut switches: Vec<Pattern> = Vec::new();
    // BASSLINE_VARIETY.md: the unlock's, the added notes' and the
    // turnaround bar's generators and state. See `engine/riddim.scd`.
    let mut ru = Rng::new(seed_mix(seed, 9970.0));
    let (mut unl_wait, mut unl_left, mut unl_kind, mut unl_to, mut unl_to2, mut unl_n) = (0i32, 0i32, 0i32, 2.0f64, 4.0f64, 0i32);
    let unl_every = (round1(4.0 - (3.0 * x_unlock * (0.4 + (0.6 * clip(feel.restless, 0.0, 1.0))))) as i32).clamp(1, 4);
    let mut rn = Rng::new(seed_mix(seed, 9980.0));
    let mut rn2 = Rng::new(seed_mix(seed, 9981.0));
    let mut rt = Rng::new(seed_mix(seed, 9990.0));
    let mut turn_kind = 0usize;
    let (floor_of, ceil_of) = ((low + 1) as f64, (low + 19) as f64);
    let kick_steps: Vec<f64> = kick_bar.iter().map(|e| e[0]).collect();
    let mut chap_styles: Vec<i32> = Vec::new();
    let top_tone = g.chords.iter().map(|c| c.len()).min().unwrap_or(1) as f64;

    fn count(ph: &Phrase) -> usize {
        ph[0].len() + ph[1].len()
    }
    fn free(bar: &[Ev], st: f64) -> bool {
        bar.iter().all(|e| (e[0] - st).abs() >= 1.0)
    }

    for k in 0..n_blocks {
        let mut label: Option<&str> = None;
        if left <= 0 {
            // A new chapter: another style, and a phrase from it.
            let was = style;
            style = if asked > 0 { asked } else { choose(rp.next()) };
            if asked == 0 && style == was {
                style = choose(rp.next());
            }
            if within && !chap_styles.is_empty() {
                let others: Vec<i32> = pool.iter().copied().filter(|s| *s > 0 && *s != was).collect();
                if !others.is_empty() {
                    style = others[ix(rw.next(), others.len())];
                }
            }
            let mut q8 = [0.0; 8];
            for v in q8.iter_mut() {
                *v = rp.next();
            }
            grime_a = None;
            phrase = g.base_phrase(style, &q8);
            left = 6 + ix(rp.next(), 7) as i32;
            if within {
                left = 4 + ((left - 6) / 3);
            }
            let mut z = [0.0; 5];
            for v in z.iter_mut() {
                *v = rx.next();
            }
            form = if z[0] < x_poly {
                if z[1] < 0.5 {
                    3
                } else {
                    5
                }
            } else if z[2] < x_four {
                4
            } else {
                0
            };
            off_one = z[3] < x_off;
            // The locked styles keep every onset: a four-bar form would
            // empty their fourth bar, five beats would walk the figure
            // round the meter, and off the one would move the downbeat.
            // ("In threes" only reorders whole bars, so it stays.)
            if style >= 6 {
                if form == 4 || form == 5 {
                    form = 0;
                }
                off_one = false;
            }
            if off_one {
                phrase = g.offbeat(&phrase, z[4], (z[4] * 7.3) % 1.0);
            }
            stale[0] = 0.0;
            stale[1] = 0.0;
            stale[2] = 0.0;
            marks.clear();
            soft.clear();
            age = 0;
            unl_wait = (unl_every - 1).max(1);
            unl_left = 0;
            unl_n = 0;
            if x_turn > 0.0 {
                turn_kind = ix(rt.next(), 4);
            }
            chap_styles.push(style);
            if x_subj > 0.0 && style < 6 {
                if let Some(e) = phrase[0].first() {
                    marks.push((0, e[0]));
                }
                if let Some(e) = phrase[1].last() {
                    marks.push((1, e[0]));
                }
                let mut long: Option<(usize, f64, f64)> = None;
                for (bi, bar) in phrase.iter().enumerate() {
                    for e in bar {
                        if long.map(|l| e[2] > l.2).unwrap_or(true) {
                            long = Some((bi, e[0], e[2]));
                        }
                    }
                }
                if let Some(l) = long {
                    if !marks.contains(&(l.0, l.1)) {
                        marks.push((l.0, l.1));
                    }
                }
            }
            // Locked styles (`feel_bass` 6 to 13): a subject is a recurring
            // 2-bar accent and length contour imprinted at chapter start and
            // preserved by proportional `dur` edits.
            if x_subj > 0.0 && style >= 6 && !phrase[0].is_empty() && !phrase[1].is_empty() {
                let s0 = ix(q8[7], phrase[0].len());
                let s1 = ix((q8[7] * 13.7) % 1.0, phrase[1].len());
                let lo_d = if style == 7 || style == 9 { 0.55 } else { 0.6 };
                phrase[0][s0][3] = round_to((phrase[0][s0][3] * (1.0 + (0.14 * x_subj))).min(1.12), 0.01);
                if phrase[0].len() >= 2 {
                    let b0 = (s0 + 1) % phrase[0].len();
                    phrase[0][b0][3] = round_to((phrase[0][b0][3] * (1.0 - (0.22 * x_subj))).max(0.55), 0.01);
                    phrase[0][b0][2] = round_to((phrase[0][b0][2] * (1.0 - (0.18 * x_subj))).max(lo_d), 0.1);
                    soft.push((0, phrase[0][b0][0]));
                }
                phrase[1][s1][3] = round_to((phrase[1][s1][3] * (1.0 - (0.20 * x_subj))).max(0.55), 0.01);
                phrase[1][s1][2] = round_to((phrase[1][s1][2] * (1.0 - (0.15 * x_subj))).max(lo_d), 0.1);
                soft.push((1, phrase[1][s1][0]));
            }
            // The chapter's second phrase: the first of these that is
            // other notes than the phrase once both are written out (a
            // change of octave may fold back onto the same note). A free
            // style first tries three fresh phrases of the same style,
            // each bar's first note put where this phrase has it, so that
            // the drop lands where the drop lands. Then, and for a locked
            // style, which is its grid, the phrase keeps its onsets and
            // one thing on them changes: one of three by the chapter's
            // numbers (the last beat of the second bar answers on another
            // note of the chord; every fourth note that is on the root
            // goes up an octave; the last beat of the second bar is left
            // empty), then the answer on each note of the chord in turn,
            // then the empty beat.
            {
                let mut zs = [0.0f64; 28];
                for v in zs.iter_mut() {
                    *v = rs.next();
                }
                let alt = g.alt_of(zs[25], zs[26]);
                let answer = |ph: &Phrase, force: Option<f64>| -> Phrase {
                    let mut c = ph.clone();
                    let to = |cur: f64| match force {
                        Some(t) => t,
                        None => {
                            if alt != cur {
                                alt
                            } else if cur == 0.0 {
                                2.0
                            } else {
                                0.0
                            }
                        }
                    };
                    if c[1].iter().any(|e| e[0] >= 12.0) {
                        for e in c[1].iter_mut().filter(|e| e[0] >= 12.0) {
                            e[1] = to(e[1]);
                        }
                    } else if c[1].last().map(|e| e[0] > 0.0).unwrap_or(false) {
                        let l = c[1].len() - 1;
                        c[1][l][1] = to(c[1][l][1]);
                    } else if style < 6 {
                        c[1].push(ev(12.0, to(0.0), 2.0, 0.9, 0.0));
                    }
                    c
                };
                let space = |ph: &Phrase| -> Phrase {
                    let mut c = ph.clone();
                    if c[1].iter().any(|e| e[0] < 12.0) {
                        c[1].retain(|e| e[0] < 12.0);
                    }
                    c
                };
                let mut cands: Vec<Phrase> = Vec::new();
                if style < 6 {
                    for j in 0..3 {
                        let mut q = [0.0f64; 8];
                        q.copy_from_slice(&zs[(j * 8)..((j * 8) + 8)]);
                        let mut c = g.base_phrase(style, &q);
                        if off_one {
                            c = g.offbeat(&c, z[4], (z[4] * 7.3) % 1.0);
                        }
                        for b in 0..2 {
                            if let Some(f0) = phrase[b].first().map(|e| e[0]) {
                                if !c[b].is_empty() && c[b].iter().skip(1).all(|e| e[0] > f0) {
                                    c[b][0][0] = f0;
                                }
                            }
                        }
                        cands.push(c);
                    }
                }
                cands.push(match ix(zs[24], 3) {
                    1 => {
                        let mut c = phrase.clone();
                        let mut i = 0;
                        for bar in c.iter_mut() {
                            for e in bar.iter_mut() {
                                if i % 4 == 3 {
                                    if e[1] == 0.0 {
                                        e[1] = top_tone;
                                    } else if e[1] == top_tone {
                                        e[1] = 0.0;
                                    }
                                }
                                i += 1;
                            }
                        }
                        c
                    }
                    2 => space(&phrase),
                    _ => answer(&phrase, None),
                });
                cands.push(answer(&phrase, None));
                for tn in [2.0f64, 1.0, 3.0] {
                    cands.push(answer(&phrase, Some(tn.min(top_tone))));
                }
                cands.push(space(&phrase));
                let notes = |p: &Pattern| -> Vec<Vec<(f64, f64)>> { p.iter().map(|bar| bar.iter().map(|e| (e[0], e[1])).collect()).collect() };
                let own = notes(&g.render(&phrase, 0, form));
                let mut sw = g.render(cands.last().unwrap(), 0, form);
                for c in cands.iter() {
                    let p = g.render(c, 0, form);
                    if notes(&p) != own {
                        sw = p;
                        break;
                    }
                }
                switches.push(sw);
            }
        } else {
            age += 1;
            let kept = x_subj > 0.0 && age <= crate::prng::round1(2.0 + (4.0 * x_subj)) as i64;
            let mut moves = 0;
            budget = (budget + 0.25 + (restless * 1.1) + (rp.next() * 0.3)).min(2.0);
            for s in stale.iter_mut() {
                *s += 1.0;
            }
            // A passing note that has stayed grows into the phrase.
            // (Not the soft half of a locked style's accent, which is the
            // subject: it was back at the level of its neighbours after
            // one block.)
            for (bi, bar) in phrase.iter_mut().enumerate() {
                for e in bar.iter_mut() {
                    if e[3] < 0.8 && !soft.contains(&(bi, e[0])) {
                        e[3] += 0.15;
                    }
                }
            }
            if !kept && budget >= 1.0 && history.len() >= 10 && rp.next() < 0.14 {
                // Memory: a phrase from at least eight blocks ago.
                phrase = history[ix(rp.next(), history.len() - 8)].clone();
                budget -= 1.0;
                stale[0] = 0.0;
                stale[1] = 0.0;
                stale[2] = 0.0;
                label = Some("an old phrase back");
            } else {
                let mut ranked: Vec<(usize, f64)> = (0..6).map(|d| (d, stale[d] * (0.5 + rp.next()))).collect();
                ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                let mut n = 0;
                let mut applied = 0;
                while budget >= 1.0 && applied < 2 && n < ranked.len() && ranked[n].1 > 1.6 {
                    // ---- mutate one dimension -----------------------
                    let dim = ranked[n].0;
                    // (The subject: one change to the notes at a time;
                    // a skipped second note dim leaves the spare budget free
                    // for spectrum, dynamics or density.)
                    if x_subj > 0.0 && style < 6 && dim <= 2 {
                        if moves >= 1 {
                            n += 1;
                            continue;
                        }
                        moves += 1;
                    }
                    let is_mark = |bi: usize, st: f64| kept && marks.contains(&(bi, st));
                    let mut ph = phrase.clone();
                    // Any note but a downbeat: (bar, index), or None.
                    let at: Option<(usize, usize)> = {
                        let mut c = Vec::new();
                        for (bi, bar) in ph.iter().enumerate() {
                            for (i, e) in bar.iter().enumerate() {
                                if e[0] > 0.0 && !is_mark(bi, e[0]) {
                                    c.push((bi, i));
                                }
                            }
                        }
                        if c.is_empty() {
                            None
                        } else {
                            Some(c[ix(rp.next(), c.len())])
                        }
                    };
                    let passing = |ph: &mut Phrase, rp: &mut Rng| {
                        let bi = ix(rp.next(), 2);
                        let st = [3.0, 6.0, 7.0, 10.0, 11.0, 13.0, 14.0][ix(rp.next(), 7)];
                        if free(&ph[bi], st) && ph[bi].len() < 5 {
                            let v = rp.next();
                            let w = rp.next();
                            ph[bi].push(ev(st, g.alt_of(v, w), 1.5, 0.4, 0.0));
                        }
                    };
                    if style >= 6 {
                        // Locked techno / psytrance bass: never move, merge, drop or duet
                        // away from the grid; evolve length, dynamics, timbre and
                        // upper-layer density instead.
                        match dim {
                            0 => {
                                let last_idx = match style {
                                    7 => 11,
                                    9 => 7,
                                    10..=20 => ph[1].len().saturating_sub(1),
                                    _ => 3,
                                };
                                if !kept && rp.next() >= still && ph[1].len() > last_idx {
                                    let v = rp.next();
                                    let w = rp.next();
                                    let to = g.alt_of(v, w);
                                    ph[1][last_idx][1] = if ph[1][last_idx][1] == 0.0 { to } else { 0.0 };
                                }
                            }
                            1 => {}
                            2 => {
                                // (Reese steps and the wobble are their
                                // lengths: a long note and short ones.)
                                if style >= 15 {
                                } else if style >= 10 || x_subj > 0.0 {
                                    let mul = [0.78, 0.92, 1.0, 1.15][ix(rp.next(), 4)];
                                    let lo_d = if style == 7 || style == 9 { 0.55 } else if style == 11 { 0.6 } else if style == 14 { 2.5 } else { 0.8 };
                                    let hi_d = match style {
                                        13 => 5.5,
                                        14 => 7.5,
                                        15 => 22.0,
                                        16 => 15.5,
                                        7 | 9 => 0.95,
                                        6 => 3.6,
                                        8 => 2.2,
                                        _ => 3.4,
                                    };
                                    for bar in ph.iter_mut() {
                                        for x in bar.iter_mut() {
                                            x[2] = round_to(clip(x[2] * mul, lo_d, hi_d), 0.1);
                                        }
                                    }
                                } else {
                                    let len = match style {
                                        6 => [2.0, 2.6, 3.2, 3.6][ix(rp.next(), 4)],
                                        8 => [1.2, 1.5, 1.8, 2.0][ix(rp.next(), 4)],
                                        _ => [0.65, 0.75, 0.85, 0.92][ix(rp.next(), 4)],
                                    };
                                    for bar in ph.iter_mut() {
                                        for x in bar.iter_mut() {
                                            x[2] = len;
                                        }
                                    }
                                }
                            }
                            5 => {
                                let who = layers[ix(rp.next(), layers.len())];
                                if off.contains(&who) {
                                    if rp.next() > (sparse * 0.6) {
                                        off.retain(|x| *x != who);
                                    }
                                } else if off.len() < 2 {
                                    off.push(who);
                                }
                            }
                            3 => lean = (lean + 1 + ix(rp.next(), 4) as i32).rem_euclid(5),
                            _ => dyn_ = [0.8, 0.88, 0.95, 1.0, 1.05][ix(rp.next(), 5)],
                        }
                    } else {
                        match dim {
                            0 => {
                                // pitch
                                if at.is_none() || rp.next() < 0.4 {
                                    passing(&mut ph, &mut rp);
                                } else {
                                    let (b, i) = at.unwrap();
                                    let v = rp.next();
                                    let w = rp.next();
                                    let to = g.alt_of(v, w);
                                    let e = &mut ph[b][i];
                                    e[1] = if to != e[1] {
                                        to
                                    } else if e[1] == 0.0 {
                                        2.0
                                    } else {
                                        0.0
                                    };
                                }
                            }
                            1 => {
                                // place
                                if at.is_none() || rp.next() < 0.3 {
                                    // Anticipate: a pickup into the next downbeat.
                                    if free(&ph[1], 15.0) {
                                        ph[1].push(ev(15.0, 0.0, 1.0, 0.8, 0.0));
                                    }
                                } else {
                                    let (b, i) = at.unwrap();
                                    let to = clip(ph[b][i][0] + if rp.next() < 0.5 { -1.0 } else { 1.0 }, 1.0, 15.0);
                                    if free(&ph[b], to) {
                                        ph[b][i][0] = to;
                                    }
                                }
                            }
                            2 => {
                                // dur
                                let bi = ix(rp.next(), 2);
                                let v = rp.next();
                                let long = ph[bi].iter().position(|x| x[2] >= 4.0 && !is_mark(bi, x[0]));
                                if v < 0.35 && long.is_some() && ph[bi].len() < 5 {
                                    // Split a long note in two.
                                    let li = long.unwrap();
                                    let l = ph[bi][li];
                                    let half = round_to(l[2] / 2.0, 0.5);
                                    let st = l[0] + half.ceil();
                                    if st <= 15.0 && free(&ph[bi], st) {
                                        ph[bi][li][2] = half;
                                        ph[bi].push(ev(st, l[1], half, l[3] * 0.85, 0.0));
                                    }
                                } else if v < 0.65 && ph[bi].len() >= 2 {
                                    // Merge a note with the one after it.
                                    let i = ix(rp.next(), ph[bi].len() - 1);
                                    let nx = ph[bi][i + 1];
                                    if !is_mark(bi, ph[bi][i][0]) && !is_mark(bi, nx[0]) {
                                        ph[bi][i][2] = (nx[0] - ph[bi][i][0]) + nx[2];
                                        ph[bi].remove(i + 1);
                                    }
                                } else if let Some((b, i)) = at {
                                    let f = if rp.next() < 0.5 { 1.6 } else { 0.6 };
                                    ph[b][i][2] = round_to(clip(ph[b][i][2] * f, 1.0, 12.0), 0.5);
                                }
                            }
                            5 => {
                                // density
                                let v = rp.next();
                                if v < 0.3 && at.is_some() && count(&ph) > 2 {
                                    // Drop a note the listener has learned to expect.
                                    let (b, i) = at.unwrap();
                                    ph[b].remove(i);
                                } else if v < 0.5 {
                                    passing(&mut ph, &mut rp);
                                } else if v < 0.7 {
                                    duet = 2;
                                    duet_kind = ix(rp.next(), 2);
                                } else {
                                    // An instrument leaves or comes back.
                                    let who = layers[ix(rp.next(), layers.len())];
                                    if off.contains(&who) {
                                        if rp.next() > (sparse * 0.6) {
                                            off.retain(|x| *x != who);
                                        }
                                    } else if off.len() < 2 {
                                        off.push(who);
                                    }
                                }
                            }
                            3 => lean = (lean + 1 + ix(rp.next(), 4) as i32).rem_euclid(5),
                            _ => dyn_ = [0.8, 0.88, 0.95, 1.0, 1.05][ix(rp.next(), 5)],
                        }
                    }
                    for bar in ph.iter_mut() {
                        sort_bar(bar);
                    }
                    phrase = ph;
                    // ----------------------------------------------------
                    stale[dim] = 0.0;
                    budget -= 1.0;
                    applied += 1;
                    n += 1;
                }
            }
        }
        left -= 1;
        // Grime (`feel_bass` 17) has a new figure every block: eight
        // numbers a block from a generator of its own, drawn only under
        // that style, and never the figure of the block before.
        if style == 17 && x_ab {
            let mut q = [0.0; 8];
            for v in q.iter_mut() {
                *v = rg.next();
            }
            let grime_b = |a: &Phrase, q7: f64| -> Phrase {
                let k = ix(q7, 3);
                for tries in 0..3 {
                    let mut c = a.clone();
                    match (k + tries) % 3 {
                        0 => {
                            if !c[0].is_empty() && c[0][0][0] == 0.0 && c[0].iter().skip(1).all(|e| e[0] >= 3.5) {
                                c[0][0][0] = 2.0;
                            }
                        }
                        1 => {
                            c[0].retain(|e| e[0] < 6.0);
                            c[1].clear();
                        }
                        _ => {
                            if c[0].len() > 1 {
                                let last = c[0].len() - 1;
                                c[0][last][1] = top_tone;
                                c[0][last][4] = 2.0;
                            }
                        }
                    }
                    if &c != a {
                        return c;
                    }
                }
                a.clone()
            };
            if grime_a.is_none() {
                grime_a = Some(g.base_phrase(17, &q));
                grime_n = 0;
            }
            grime_n += 1;
            let a = grime_a.as_ref().unwrap();
            phrase = if grime_n % 2 == 1 { a.clone() } else { grime_b(a, q[7]) };
            // (Switch-up's phrase for the chapter is a B of this A: a drop
            // and the plan make the same contrast.)
            if grime_n == 1 {
                if let Some(sw) = switches.last_mut() {
                    *sw = g.render(&grime_b(a, 0.5), 0, form);
                }
            }
        } else if style == 17 {
            let mut q = [0.0; 8];
            for v in q.iter_mut() {
                *v = rg.next();
            }
            let mut i = ix(q[5], 6);
            if i as i32 == grime_fig {
                i = (i + 1) % 6;
                q[5] = (i as f64 + ((q[5] * 6.0) % 1.0)) / 6.0;
            }
            grime_fig = i as i32;
            phrase = g.base_phrase(17, &q);
        }
        history.push(phrase.clone());
        // (What is played: the plan's phrase, or a locked style's with its
        // turnaround, `x_bass_unlock`.)
        let mut unl_on = false;
        let mut turn_on = false;
        let mut played: Phrase = phrase.clone();
        if x_unlock > 0.0 && style >= 6 && style != 17 {
            let z = [ru.next(), ru.next(), ru.next(), ru.next()];
            if unl_left <= 0 {
                if unl_wait <= 0 {
                    unl_kind = if unl_n == 0 {
                        0
                    } else if z[0] < 0.45 {
                        0
                    } else if z[0] < 0.8 || x_unlock <= 0.5 {
                        1
                    } else {
                        2
                    };
                    unl_to = g.alt_of(z[1], z[2]).min(top_tone);
                    unl_to2 = if unl_to == 2.0 { 4.0f64.min(top_tone) } else { 2.0 };
                    unl_left = if unl_every >= 2 && z[3] < 0.35 { 2 } else { 1 };
                    unl_wait = unl_every - unl_left;
                    unl_n += 1;
                } else {
                    unl_wait -= 1;
                }
            }
            unl_on = unl_left > 0 && !played[1].is_empty();
            if unl_left > 0 {
                unl_left -= 1;
            }
            if unl_on {
                let b = &mut played[1];
                if unl_kind == 2 {
                    for e in b.iter_mut() {
                        if e[0] < 8.0 && e[1] == 0.0 {
                            e[1] = if unl_to == 2.0 { 2.0 } else { 3.0f64.min(top_tone) };
                        }
                    }
                } else {
                    let any_tail = b.iter().any(|e| e[0] >= 12.0);
                    let last = b.len() - 1;
                    for (i, e) in b.iter_mut().enumerate() {
                        if if any_tail { e[0] >= 12.0 } else { i == last } {
                            e[1] = if e[1] == unl_to { 0.0 } else { unl_to };
                        } else if unl_kind == 1 && e[0] >= 8.0 && e[0] < 12.0 {
                            e[1] = if e[1] == unl_to2 { 0.0 } else { unl_to2 };
                        }
                    }
                }
            }
        }
        // What a block's phrase goes through on its way out: the added
        // notes (`x_bass_notes`) and the turnaround bar (`x_bass_turn`).
        let mut fin = |pat: Pattern, turn_on: &mut bool| -> Pattern {
            let mut p = pat;
            if x_notes > 0.0 || x_join > 0.0 {
                p = more_notes(&p, &mut rn, style, x_notes, x_join, x_kind, floor_of, ceil_of, &kick_steps, &g.chord_bars, &scale);
            }
            if x_turn > 0.0 {
                let z = [rt.next(), rt.next()];
                // (In threes the phrase is six bars or twelve already: its
                // last bar is the one.)
                if (form == 0 || form == 3) && z[0] < if x_turn < 0.5 { x_turn * 2.0 } else { x_turn } {
                    if let Some(t) = turn_bar(&p, if form == 3 { p.len() } else if x_turn < 0.5 { 8 } else { 4 }, turn_kind, floor_of, ceil_of) {
                        p = t;
                        *turn_on = true;
                    }
                }
            }
            p
        };
        // Two basses: the first holds a long fundamental while a second,
        // an octave up, takes the phrase; or the second holds and the
        // first keeps moving.
        let mut mid_ph: Option<Pattern> = None;
        if duet > 0 {
            let mut moving: Phrase = played.iter().map(|bar| bar.iter().filter(|e| e[0] > 0.0).cloned().collect()).collect();
            let hold: Phrase = vec![vec![ev(0.0, 0.0, 12.0, 1.0, 0.0)], vec![ev(0.0, 0.0, 12.0, 1.0, 0.0)]];
            if count(&moving) < 2 {
                moving = vec![
                    vec![ev(6.0, 2.0, 2.0, 0.8, 0.0), ev(10.0, 0.0, 2.0, 0.8, 0.0)],
                    vec![ev(11.0, 4.0, 1.5, 0.8, 0.0), ev(14.0, 2.0, 2.0, 0.8, 1.0)],
                ];
            }
            if duet_kind == 0 {
                phrases.push(g.render(&hold, 0, 0));
                mid_ph = Some(g.render(&moving, 12, form));
            } else {
                phrases.push(fin(g.render(&played, 0, form), &mut turn_on));
                let second: Phrase = vec![vec![ev(2.0, 2.0, 11.0, 0.8, 0.0)], vec![ev(2.0, 2.0, 11.0, 0.8, 0.0)]];
                mid_ph = Some(g.render(&second, 12, 0));
            }
            duet -= 1;
        } else {
            phrases.push(fin(g.render(&played, 0, form), &mut turn_on));
        }
        let has_mid = mid_ph.is_some();
        mids.push(mid_ph);
        let mut text = format!("{} bass", ["drone", "answer", "pulse", "slide", "walk", "on the beat", "rolling 16ths", "offbeat pump", "dark gallop", "dancehall", "house roll", "organ house", "deep sub", "sub roller", "reese steps", "wobble", "grime", "log drum", "slides", "deep space"][(style - 1) as usize]);
        if style == 17 && x_ab {
            text.push_str(if grime_n % 2 == 1 { ", A" } else { ", B" });
        }
        if has_mid {
            text.push_str(", two basses");
        }
        if let Some(l) = label {
            text.push_str(", ");
            text.push_str(l);
        }
        if unl_on {
            text.push_str(", its end on another note");
        }
        if turn_on {
            text.push_str(", a turnaround bar");
        }
        text.push_str(["", "", "", ", in threes", ", four bars", ", in five beats"][form as usize]);
        if off_one {
            text.push_str(", off the one");
        }
        plan.push(Block { bass: k, mid: has_mid, off: off.clone(), lean, dyn_, style, label: text, chap: switches.len().saturating_sub(1) });
    }

    // (Switch-up's phrases get the added notes too.)
    if x_notes > 0.0 || x_join > 0.0 {
        switches = switches.iter().enumerate().map(|(i, sw)| more_notes(sw, &mut rn2, chap_styles.get(i).copied().unwrap_or(1), x_notes, x_join, x_kind, floor_of, ceil_of, &kick_steps, &g.chord_bars, &scale)).collect();
    }
    Riddim {
        bass_drawn: if asked != preset_bass { Some(asked) } else { None },
        name,
        seed,
        script_seed: None,
        home_root: None,
        mix_in: None,
        mix_out: None,
        root,
        mode,
        bpm,
        swing,
        lag,
        skeleton,
        chords,
        chord_bars,
        bars,
        airlock,
        bass,
        kick: vec![kick_bar],
        snare,
        hat,
        stab,
        skank: vec![skank_bar],
        organ: vec![organ_bar],
        plan,
        bass_phrases: phrases,
        mid_phrases: mids,
        switches,
        feel: Some([slow, sparse, still, asked as f64, feel.restless, x_phryg, x_off, x_four, x_poly, if x_four_floor { 1.0 } else { 0.0 }, x_fast, if x_dancehall { 1.0 } else { 0.0 }, x_short, x_subj, if pin > 0.0 { pin } else if x_house_bpm { 1.0 } else { 0.0 }, clip(feel.gap, 0.0, 1.0), x_major, x_steppers, if x_ab { 1.0 } else { 0.0 }, x_unlock, x_notes, x_kind, x_turn, x_chords, preset_bass as f64, 0.0]),
        catalog: None,
        hand: false,
    }
}

/// The hand-written riddim of milestone 2.
pub fn hand() -> Riddim {
    let b = |list: &[[f64; 5]]| -> Bar { list.to_vec() };
    let t = |list: &[[f64; 3]]| -> Bar { list.iter().map(|e| ev(e[0], e[1], e[2], 0.0, 0.0)).collect() };
    let hat1 = t(&[[0.0, 0.5, 0.03], [2.0, 0.8, 0.03], [4.0, 0.5, 0.03], [6.0, 0.8, 0.03], [8.0, 0.5, 0.03], [10.0, 0.8, 0.03], [12.0, 0.5, 0.03], [14.0, 0.8, 0.03]]);
    let hat2 = t(&[[0.0, 0.5, 0.03], [2.0, 0.8, 0.03], [4.0, 0.5, 0.03], [6.0, 0.8, 0.03], [8.0, 0.5, 0.03], [10.0, 0.8, 0.03], [12.0, 0.5, 0.03], [14.0, 0.9, 0.2]]);
    Riddim {
        name: "hand one-drop in G minor".into(),
        seed: 0.0,
        script_seed: None,
        home_root: None,
        mix_in: None,
        mix_out: None,
        root: 31,
        mode: Mode::None,
        bpm: 132.0,
        swing: 0.1,
        lag: 0.008,
        skeleton: Skeleton::Onedrop,
        chords: vec![vec![0, 3, 7, 10], vec![5, 8, 12, 15]],
        chord_bars: vec![0, 0, 1, 1],
        bars: 400,
        airlock: 11,
        bass: vec![
            b(&[[0.0, 0.0, 3.0, 1.0, 0.0], [4.0, 0.0, 1.5, 0.8, 0.0], [6.0, 3.0, 2.0, 0.9, 0.0], [10.0, 5.0, 2.0, 0.9, 0.0], [12.0, 7.0, 3.0, 1.0, 1.0]]),
            b(&[[0.0, 0.0, 3.0, 1.0, 0.0], [4.0, 0.0, 1.5, 0.8, 0.0], [6.0, 3.0, 2.0, 0.9, 0.0], [11.0, 3.0, 1.0, 0.7, 0.0], [12.0, 0.0, 2.5, 1.0, 0.0]]),
            b(&[[0.0, 5.0, 3.0, 1.0, 1.0], [4.0, 5.0, 1.5, 0.8, 0.0], [6.0, 8.0, 2.0, 0.9, 0.0], [10.0, 7.0, 2.0, 0.9, 0.0], [12.0, 5.0, 3.0, 1.0, 0.0]]),
            b(&[[0.0, 5.0, 3.0, 1.0, 0.0], [4.0, 5.0, 1.5, 0.8, 0.0], [6.0, 3.0, 2.0, 0.9, 0.0], [10.0, 0.0, 2.0, 0.9, 0.0], [13.0, -2.0, 2.5, 0.9, 1.0]]),
        ],
        kick: vec![t(&[[8.0, 1.0, 0.0]])],
        snare: vec![t(&[[8.0, 1.0, 0.4]]), t(&[[8.0, 1.0, 0.4]]), t(&[[8.0, 1.0, 0.4]]), t(&[[8.0, 1.0, 0.4], [15.0, 0.45, 0.2]])],
        hat: vec![hat1, hat2],
        stab: vec![t(&[[7.0, 0.9, 2.0]]), vec![], t(&[[7.0, 0.8, 2.0]]), t(&[[14.0, 0.7, 2.0]])],
        skank: vec![t(&[[4.0, 1.0, 1.0], [12.0, 0.9, 1.0]])],
        organ: vec![t(&[[2.0, 0.8, 1.0], [3.0, 0.5, 0.7], [6.0, 0.8, 1.0], [7.0, 0.5, 0.7], [10.0, 0.8, 1.0], [11.0, 0.5, 0.7], [14.0, 0.8, 1.0], [15.0, 0.5, 0.7]])],
        plan: vec![],
        bass_phrases: vec![],
        mid_phrases: vec![],
        switches: vec![],
        feel: None,
        catalog: None,
        bass_drawn: None,
        hand: true,
    }
}

/// How many fields of an event a voice's pattern has, for the dump.
pub fn width(voice: &str) -> usize {
    match voice {
        "bass" => 5,
        "kick" => 2,
        _ => 3,
    }
}
