//! Classic basslines for Roots dub: the catalog, who may draw from it, and
//! what a track that has drawn a line is made of. `engine/riddim.scd` has
//! the same, and both read `config/riddims.tsv`, whose first lines say how
//! a line is written down. spec.md, "Classic basslines", says what is
//! heard.
//!
//! A line is an approved phrase: its notes, their order, their rhythm and
//! the place the loop turns are played as they are written, moved as one
//! to a key the sub is allowed. A line that would need a note of its own
//! moved to fit is not played.

use crate::music::riddim::{name_of, Bar, Mode, Pattern, Riddim, NOTE_NAMES};
use crate::prng::{cpsmidi, ix, seed_mix, Rng};
use std::sync::{Arc, OnceLock};

/// The whole span of the bass, in semitones over the lowest note the sub
/// is allowed (`ceil_of` in riddim.rs).
pub const SPAN: i32 = 19;

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// In sixteenths from the top of the loop.
    pub onset: i32,
    /// In sixteenths.
    pub len: f64,
    /// In semitones from the tonic.
    pub pitch: i32,
    /// 1 an accent, under 0.8 a ghost.
    pub level: f64,
    /// The glide into the note from the one before, in sixteenths; 0 is
    /// a note that is struck.
    pub slide: f64,
    /// Written before the top of the loop: it leads into the first bar.
    pub pickup: bool,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub id: String,
    pub title: String,
    /// The tonic it is known in, 0 (C) to 11.
    pub tonic: i32,
    pub mode: Mode,
    /// How long the phrase is, in bars; the loop turns at `bars * 16`.
    pub bars: usize,
    /// The tempos it may be played at, in the engine's counting (the drop
    /// on the third beat).
    pub bpm: (f64, f64),
    /// A chord for each bar, as a degree of the scale from 0, where the
    /// file has them; worked out of the notes where it has not.
    pub chords: Option<Vec<usize>>,
    pub notes: Vec<Note>,
}

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    /// Goes into the clock's key: a day dealt from one catalog is not
    /// played from another.
    pub version: f64,
    /// A catalog track one time in `odds.1`, `odds.0` times.
    pub odds: (f64, f64),
    /// The presets that may draw a line: the Roots dub category.
    pub presets: Vec<String>,
    pub lines: Vec<Line>,
    /// What was in the file and is not played, and why.
    pub refused: Vec<String>,
}

const SHIPPED: &str = include_str!("../../../../../config/riddims.tsv");

static SHIPPED_CAT: OnceLock<Arc<Catalog>> = OnceLock::new();

fn mode_of(s: &str) -> Option<Mode> {
    Some(match s {
        "ionian" => Mode::Ionian,
        "mixolydian" => Mode::Mixolydian,
        "aeolian" => Mode::Aeolian,
        "dorian" => Mode::Dorian,
        "phrygian" => Mode::Phrygian,
        _ => return None,
    })
}

impl Line {
    /// One line of the file, or why it is not played. The events are
    /// checked as they are read: an onset that is not a whole sixteenth
    /// cannot be written in a pattern as it is, so the line is refused
    /// and never rounded.
    fn parse(f: &[&str]) -> Result<Line, String> {
        if f.len() != 12 {
            return Err(format!("{} fields, not 12", f.len()));
        }
        let num = |s: &str| s.trim().parse::<f64>().map_err(|_| format!("{:?} is not a number", s));
        let whole = |s: &str| num(s).and_then(|v| if v == v.floor() { Ok(v as i32) } else { Err(format!("{:?} is not whole", s)) });
        let tonic = NOTE_NAMES.iter().position(|n| *n == f[3]).ok_or(format!("{:?} is not a note", f[3]))? as i32;
        let mode = mode_of(f[4]).ok_or(format!("{:?} is not a mode", f[4]))?;
        let bars = whole(f[5])?;
        if ![1, 2, 4, 8].contains(&bars) {
            return Err(format!("{} bars: a phrase is 1, 2, 4 or 8, which a block of eight holds whole", bars));
        }
        let bars = bars as usize;
        let span = (bars * 16) as i32;
        if whole(f[6])? != span {
            return Err(format!("the loop turns at {} and the phrase is {} sixteenths", f[6], span));
        }
        if f[7] != "4/4" {
            return Err(format!("{} is not a meter the band plays", f[7]));
        }
        let bpm = (num(f[8])?, num(f[9])?);
        if !(bpm.0 > 0.0 && bpm.0 <= bpm.1) {
            return Err("the tempos are not a range".into());
        }
        let chords = if f[10] == "-" {
            None
        } else {
            let v: Vec<usize> = f[10].chars().filter_map(|c| c.to_digit(10)).filter(|d| (1..=7).contains(d)).map(|d| d as usize - 1).collect();
            if v.len() != bars || v.len() != f[10].len() {
                return Err(format!("{:?} is not a chord for each of {} bars", f[10], bars));
            }
            Some(v)
        };
        let mut notes = Vec::new();
        for w in f[11].split(' ').filter(|w| !w.is_empty()) {
            let p: Vec<&str> = w.split(':').collect();
            if p.len() < 3 || p.len() > 5 {
                return Err(format!("{:?} is not onset:length:pitch, with a level and a slide after it or neither", w));
            }
            let at = whole(p[0]).map_err(|e| format!("an onset off the sixteenths ({})", e))?;
            if at < -16 || at >= span {
                return Err(format!("the onset {} is outside the loop", at));
            }
            let len = num(p[1])?;
            let level = if p.len() >= 4 { num(p[3])? } else { 0.9 };
            let slide = if p.len() == 5 { num(p[4])? } else { 0.0 };
            if !(len > 0.0 && len <= span as f64) || !(0.5..=1.0).contains(&level) {
                return Err(format!("{:?}: a length over 0, a level from 0.5 to 1", w));
            }
            if !(0.0..=8.0).contains(&slide) {
                return Err(format!("{:?}: a slide is 0 to 8 sixteenths", w));
            }
            notes.push(Note { onset: at.rem_euclid(span), len, pitch: whole(p[2])?, level, slide, pickup: at < 0 });
        }
        notes.sort_by_key(|n| n.onset);
        if notes.len() < 3 || notes.len() > 20 {
            return Err(format!("{} notes: a line is 3 to 20", notes.len()));
        }
        if notes.windows(2).any(|w| w[0].onset == w[1].onset) {
            return Err("two notes on one sixteenth".into());
        }
        let (lo, hi) = (notes.iter().map(|n| n.pitch).min().unwrap(), notes.iter().map(|n| n.pitch).max().unwrap());
        if hi - lo > SPAN {
            return Err(format!("{} semitones from its lowest note to its highest: the bass has {}", hi - lo, SPAN));
        }
        Ok(Line { id: f[1].to_string(), title: f[2].to_string(), tonic, mode, bars, bpm, chords, notes })
    }

    /// The phrase as the sequencer plays a bass pattern: a bar for each
    /// bar of the loop, each event [step, semitones above the root,
    /// length, level, slide]. (The slide is the file's, whole: the
    /// sequencer plays as much of it as `x_line_slide` says.)
    pub fn pattern(&self) -> Pattern {
        let mut out: Pattern = vec![Bar::new(); self.bars];
        for n in &self.notes {
            out[(n.onset / 16) as usize].push([(n.onset % 16) as f64, n.pitch as f64, n.len, n.level, n.slide]);
        }
        out
    }

    /// The root the line is played on, or None where no root holds every
    /// note: the tonic it is known in where the sub allows it, and
    /// otherwise the nearest allowed to the root the track had drawn.
    pub fn root_for(&self, drawn: i32, lowest_hz: f64) -> Option<i32> {
        let low = cpsmidi(lowest_hz).ceil() as i32;
        let (lo, hi) = (self.notes.iter().map(|n| n.pitch).min()?, self.notes.iter().map(|n| n.pitch).max()?);
        let (a, b) = ((low - lo).max(low), (low + SPAN - hi).min(low + 11));
        if a > b {
            return None;
        }
        Some((a..=b).find(|r| r.rem_euclid(12) == self.tonic).unwrap_or(drawn.clamp(a, b)))
    }

    /// A chord for each bar of the phrase, as degrees of the scale: the
    /// file's, or for each bar the chord most of its bass is in (a note
    /// on the chord's root counts twice its length, one on its third or
    /// fifth once; the first of I, IV, V, VI, II, VII, III to score the
    /// most; a chord with a flat fifth is never chosen; an empty bar
    /// keeps the chord before it).
    pub fn chord_plan(&self) -> Vec<usize> {
        if let Some(c) = &self.chords {
            return c.clone();
        }
        let scale = self.mode.scale();
        let mut out = Vec::new();
        let mut was = 0usize;
        for bar in 0..self.bars {
            let here: Vec<&Note> = self.notes.iter().filter(|n| (n.onset / 16) as usize == bar).collect();
            let (mut best, mut top) = (was, -1.0);
            if !here.is_empty() {
                for d in [0usize, 3, 4, 5, 1, 6, 2] {
                    let tri = [scale[d], scale[(d + 2) % 7], scale[(d + 4) % 7]];
                    if (tri[2] - tri[0]).rem_euclid(12) == 6 {
                        continue;
                    }
                    let mut s = 0.0;
                    for n in &here {
                        let pc = n.pitch.rem_euclid(12);
                        if pc == tri[0].rem_euclid(12) {
                            s += 2.0 * n.len;
                        } else if pc == tri[1].rem_euclid(12) || pc == tri[2].rem_euclid(12) {
                            s += n.len;
                        }
                    }
                    if s > top {
                        top = s;
                        best = d;
                    }
                }
            }
            was = best;
            out.push(best);
        }
        out
    }
}

impl Catalog {
    /// The catalog of `config/riddims.tsv`, as the build has it.
    pub fn shipped() -> Arc<Catalog> {
        SHIPPED_CAT.get_or_init(|| Arc::new(Catalog::parse(SHIPPED))).clone()
    }

    pub fn parse(text: &str) -> Catalog {
        let mut c = Catalog { odds: (1.0, 3.0), ..Catalog::default() };
        for line in text.lines() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            let num = |i: usize| f.get(i).and_then(|s| s.trim().parse::<f64>().ok());
            match f[0] {
                "version" => c.version = num(1).unwrap_or(0.0),
                "odds" => {
                    if let (Some(a), Some(b)) = (num(1), num(2)) {
                        if a >= 0.0 && b > 0.0 {
                            c.odds = (a, b);
                        }
                    }
                }
                "preset" => {
                    if let Some(p) = f.get(1) {
                        c.presets.push(p.trim().to_string());
                    }
                }
                "riddim" => match Line::parse(&f) {
                    Ok(l) if c.lines.iter().any(|x| x.id == l.id) => c.refused.push(format!("{}: named twice", l.id)),
                    Ok(l) => c.lines.push(l),
                    Err(e) => c.refused.push(format!("{}: {}", f.get(1).unwrap_or(&"?"), e)),
                },
                other => c.refused.push(format!("{:?} is not a kind of line", other)),
            }
        }
        c
    }

    /// Whether a preset may draw a line: by the name it was loaded under.
    pub fn eligible(&self, preset: &str) -> bool {
        self.presets.iter().any(|p| p == preset)
    }

    /// The line a track draws, and the root it is played on, or None for
    /// a track of the generator's own. From the track's seed, by a
    /// generator of its own: one number says whether (one time in three),
    /// the next which, with the same weight on every line the track's
    /// tempo and the sub allow, less the one the day's last catalog track
    /// played where there is another.
    pub fn pick(&self, track_seed: f64, bpm: f64, drawn_root: i32, lowest_hz: f64, last: Option<usize>) -> Option<(usize, i32)> {
        let mut h = Rng::new(seed_mix(track_seed, 7117.0));
        let (u0, u1) = (h.next(), h.next());
        if (u0 * self.odds.1) >= self.odds.0 {
            return None;
        }
        let mut can: Vec<(usize, i32)> =
            self.lines.iter().enumerate().filter(|(_, l)| bpm >= l.bpm.0 && bpm <= l.bpm.1).filter_map(|(i, l)| l.root_for(drawn_root, lowest_hz).map(|r| (i, r))).collect();
        if can.len() > 1 {
            can.retain(|(i, _)| Some(*i) != last);
        }
        if can.is_empty() {
            return None;
        }
        Some(can[ix(u1, can.len())])
    }

    /// A riddim as the generator wrote it, made the catalog track: the
    /// line's key and mode, a chord for each bar of the phrase, and the
    /// phrase in place of every phrase the bass had, the one it might
    /// have come back from a drop with among them. The tempo, the drums,
    /// the chords' rhythms, the plan's layers and levels and the track's
    /// length are the generator's.
    pub fn apply(&self, r: &mut Riddim, i: usize, root: i32) {
        let line = &self.lines[i];
        let scale = line.mode.scale();
        let plan = line.chord_plan();
        // (The chord on the tonic is always the first, as the generator
        // has it.)
        let mut degs: Vec<usize> = vec![0];
        for d in &plan {
            if !degs.contains(d) {
                degs.push(*d);
            }
        }
        r.chords = degs
            .iter()
            .map(|d| {
                (0..4)
                    .map(|k| {
                        let idx = d + (k * 2);
                        scale[idx % 7] + (12 * (idx / 7) as i32)
                    })
                    .collect()
            })
            .collect();
        let mut bars: Vec<usize> = plan.iter().map(|d| degs.iter().position(|x| x == d).unwrap()).collect();
        if bars.len() == 1 {
            bars.push(bars[0]);
        }
        r.chord_bars = bars;
        r.root = root;
        r.mode = line.mode;
        let pat = line.pattern();
        r.bass = pat.clone();
        r.bass_phrases = r.bass_phrases.iter().map(|_| pat.clone()).collect();
        r.mid_phrases = r.mid_phrases.iter().map(|_| None).collect();
        r.switches = Vec::new();
        for b in r.plan.iter_mut() {
            b.mid = false;
            b.label = "the riddim's own bass line".into();
        }
        r.bass_drawn = None;
        r.name = format!("{}: {}{}", line.title, name_of(r.skeleton, root, line.mode), if r.script_seed.is_some() { ", recut" } else { "" });
        r.catalog = Some(i);
        if let Some(f) = r.feel.as_mut() {
            f[25] = i as f64 + 1.0;
        }
    }
}
