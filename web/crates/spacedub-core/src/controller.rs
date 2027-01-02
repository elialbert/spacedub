//! The controller: everything the SuperCollider language side did. It owns
//! the desk's dials, presets and station (`engine/desk.scd`), the
//! calibration lock and tones' state (`engine/main.scd`), and through the
//! `music` modules the clock, the sequencer and the conductor.
//!
//! It makes no sound. It is ticked with the audio frame the engine has
//! reached, and answers with `Event`s for the engine, each stamped with the
//! frame it should happen at, and with JSON messages for the page.

use crate::events::{ctl, strip_index, strip_names, Event, NewsExtra, FX, NSTRIP, S_CHAMBER, S_ECHO, S_ROOM, S_SPRING};
use crate::music::clock::ClockState;
use crate::music::conductor::CondState;
use crate::music::seq::SeqState;
use crate::params::{clean_name, db_off, parse_tuning, write_tuning, Conv, Desk, Func, Tuning};
use crate::prng::{clip, dbamp, round_to, Xo};
use crate::safety;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub struct Config {
    pub sr: f64,
    /// Seconds to add to UTC to get local time.
    pub tz: f64,
    /// `config/desk.yaml`: the saved tuning a fresh engine starts from.
    pub desk_yaml: Tuning,
    /// The built-in presets and the user's own, by name.
    pub presets: BTreeMap<String, Tuning>,
    /// Which of them were made here and not shipped.
    pub custom: Vec<String>,
    /// The preset loaded when the machine last ran.
    pub preset_name: Option<String>,
    /// Classic basslines: another catalog than `config/riddims.tsv`, for
    /// the tests (an empty one is none).
    pub catalog: Option<std::sync::Arc<crate::music::catalog::Catalog>>,
    /// Where the dials were last left by hand.
    pub last: Tuning,
    /// The station's switch, its two presets and how long a turn takes
    /// in seconds.
    pub station: Option<(bool, String, String, f64)>,
    /// For the "now" buttons' choices.
    pub seed: u64,
}

impl Config {
    pub fn new(sr: f64, tz: f64) -> Config {
        Config { sr, tz, desk_yaml: Tuning::new(), presets: BTreeMap::new(), custom: vec![], preset_name: None, catalog: None, last: Tuning::new(), station: None, seed: 1 }
    }
    /// The machine as the repository's config has it: `config/desk.yaml`
    /// and every preset in `config/presets`. For the CLI and the tests.
    pub fn from_repo(root: &std::path::Path, sr: f64, tz: f64) -> Config {
        Config::from_repo_with(root, &root.join("config/presets"), sr, tz)
    }
    /// The same with the presets of another folder: the parity tests read
    /// the presets as they were when their fixtures were posted
    /// (`tests/fixtures/presets`), so that a preset saved since does not
    /// fail them.
    pub fn from_repo_with(root: &std::path::Path, presets: &std::path::Path, sr: f64, tz: f64) -> Config {
        let mut cfg = Config::new(sr, tz);
        let read = |p: &std::path::Path| std::fs::read_to_string(p).map(|s| parse_tuning(&s)).unwrap_or_default();
        cfg.desk_yaml = read(&root.join("config/desk.yaml"));
        if let Ok(dir) = std::fs::read_dir(presets) {
            for f in dir.flatten() {
                let p = f.path();
                // (What "Totally random" last dealt here is not the repo's.)
                if p.extension().map(|e| e == "yaml").unwrap_or(false) && p.file_stem().map(|s| s != "random").unwrap_or(false) {
                    cfg.presets.insert(p.file_stem().unwrap().to_string_lossy().to_string(), read(&p));
                }
            }
        }
        cfg
    }
    /// The same with one dial held, in the saved tuning and in every
    /// preset: for tests measured before a dial's resting place moved.
    pub fn with(mut self, key: &str, v: f64) -> Config {
        self.desk_yaml.insert(key.into(), v);
        for t in self.presets.values_mut() {
            t.insert(key.into(), v);
        }
        self
    }
}

#[derive(Clone, Debug)]
pub enum Action {
    /// The conductor puts a control where its script says.
    CondSet { id: usize, val: f64, epoch: u64 },
    /// A borrowed control goes back to where the hand had it.
    Restore { id: usize, val: f64, epoch: u64 },
    Strike { epoch: u64 },
}

#[derive(Clone, Debug)]
pub struct Pending {
    pub at: f64,
    pub act: Action,
}

/// How long one turn of the station takes: a day unless it is one of the
/// shorter ones the panel offers (desk.scd, `stPeriodOf`).
pub fn station_period(v: f64) -> f64 {
    let p = v.round();
    if [1200.0, 3600.0, 7200.0, 14400.0, 28800.0].contains(&p) {
        p
    } else {
        86400.0
    }
}

#[derive(Default)]
pub struct Station {
    pub on: bool,
    pub day: String,
    pub night: String,
    pub a: Option<Tuning>,
    pub b: Option<Tuning>,
    pub rev: u64,
    pub x: f64,
    /// How long one turn from day to night and back takes, in seconds.
    pub period: f64,
}

pub struct CalState {
    pub unlocked: bool,
    pub tone: &'static str,
    pub tone_freq: f64,
    pub tone_db: f64,
    pub bypass: bool,
    pub sweep_run: bool,
    pub sweep_dur: f64,
    pub bal: f64,
    pub last_cmd: f64,
    pub unlocked_at: f64,
    sweep: Option<(f64, f64, f64)>, // f0, f1, position
}

pub struct TapeState {
    pub files: u32,
    pub playing: bool,
    pub pos: f64,
    pub dur: f64,
}

pub struct Controller {
    pub sr: f64,
    pub tz: f64,
    pub lowest: f64,
    /// Classic basslines (music/catalog.rs): `config/riddims.tsv`.
    pub catalog: std::sync::Arc<crate::music::catalog::Catalog>,
    pub desk: Desk,
    /// The saved tuning: what Reset goes back to.
    pub preset: Tuning,
    pub last: Tuning,
    pub presets: BTreeMap<String, Tuning>,
    pub custom: BTreeSet<String>,
    pub preset_name: String,
    pub preset_dirty: bool,
    pub station: Station,
    /// Between tracks (music/lean.rs).
    pub lean: crate::music::lean::LeanState,
    pub clock: ClockState,
    pub seq: SeqState,
    pub cond: CondState,
    pub cal: CalState,
    pub tape: TapeState,
    /// Durations of the recordings and the spoken lines the engine holds.
    pub mic_clips: Vec<f64>,
    pub news_clips: Vec<f64>,
    /// The saved tuning the machine started from: where "Totally random"
    /// leaves the dials it does not throw.
    pub desk_yaml: Tuning,
    /// The same lines by other speakers: the engine holds them after the first.
    pub news_alt: Vec<f64>,
    pub rng: Xo,
    // ---- time ----
    /// The audio frame the engine has reached, as last heard.
    pub frame: f64,
    /// The wall clock (Unix seconds) at the last tick.
    pub wall: f64,
    /// A steady clock in seconds, for debounces and timeouts.
    pub mono: f64,
    /// The frame new engine events are stamped with; 0 is "now".
    ev_frame: u64,
    pub pending: Vec<Pending>,
    pub events: Vec<Event>,
    pub msgs: Vec<String>,
    dirty: BTreeSet<usize>,
    last_dirty: bool,
    glue: f64,
    t_band: f64,
    t_slow: f64,
    t_persist: f64,
    sent_preset: String,
    sent_station: String,
    sent_band: String,
    sent_cond: String,
    sent_now: Option<String>,
    sent_engine: String,
    sent_tape: String,
    /// The visualizer's clock and revision (`viz.rs`).
    pub viz: crate::viz::VizState,
}

pub const ST_SKIP: [&str; 4] = ["band_hand", "cond_auto", "tape_bpm", "echo.time"];
/// The strips the kick pumps (`x_pump`): the stab, the skank, the organ,
/// the melodica, the sigh, the horn and the drone.
pub const PUMPED: [usize; 7] = [6, 7, 8, 9, 11, 13, 14];
/// The dials that write the notes: (the generator's name, the desk's).
pub const ST_FEEL: [(&str, &str); 29] = [
    ("slow", "feel_slow"),
    ("sparse", "feel_sparse"),
    ("static", "feel_melodic"),
    ("bass", "feel_bass"),
    ("restless", "feel_restless"),
    ("phrygian", "x_phrygian"),
    ("offbeat", "x_offbeat"),
    ("phrase4", "x_phrase4"),
    ("poly", "x_poly"),
    ("four_floor", "x_four_floor"),
    ("fast", "x_fast"),
    ("dancehall", "x_dancehall"),
    ("short", "feel_short"),
    ("subject", "x_subject"),
    ("house_bpm", "x_house_bpm"),
    ("gap", "feel_gap"),
    ("major", "x_major"),
    ("steppers", "x_steppers"),
    ("ab", "x_grime_ab"),
    ("unlock", "x_bass_unlock"),
    ("notes", "x_bass_notes"),
    ("notes_kind", "x_bass_notes_kind"),
    ("turn", "x_bass_turn"),
    ("chords", "x_chords_more"),
    ("bass_b", "feel_bass_b"),
    ("bass_c", "feel_bass_c"),
    ("bass_d", "feel_bass_d"),
    ("within", "x_bass_within"),
    ("join", "x_bass_join"),
];

pub fn jstr(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
pub fn jnum(x: f64) -> String {
    if x.is_finite() {
        format!("{}", x)
    } else {
        "null".into()
    }
}

impl Controller {
    pub fn new(cfg: Config) -> Controller {
        let mut c = Controller {
            sr: cfg.sr,
            tz: cfg.tz,
            lowest: clip(safety::LOWEST_HZ, safety::SUBSONIC_HZ, 80.0),
            catalog: cfg.catalog.clone().unwrap_or_else(crate::music::catalog::Catalog::shipped),
            desk: Desk::new(),
            desk_yaml: cfg.desk_yaml.clone(),
            preset: cfg.desk_yaml.clone(),
            last: cfg.last.clone(),
            presets: cfg.presets,
            custom: cfg.custom.into_iter().collect(),
            preset_name: "e1".into(),
            preset_dirty: false,
            station: Station { x: -1.0, period: 86400.0, ..Default::default() },
            lean: Default::default(),
            clock: ClockState::default(),
            seq: SeqState::default(),
            cond: CondState::default(),
            cal: CalState {
                unlocked: false,
                tone: "off",
                tone_freq: 50.0,
                tone_db: safety::CAL_START_DB,
                bypass: false,
                sweep_run: true,
                sweep_dur: 90.0,
                bal: 0.0,
                last_cmd: 0.0,
                unlocked_at: 0.0,
                sweep: None,
            },
            tape: TapeState { files: 0, playing: false, pos: 0.0, dur: 0.0 },
            mic_clips: vec![],
            news_clips: vec![],
            news_alt: vec![],
            rng: Xo::new(cfg.seed),
            frame: 0.0,
            wall: 0.0,
            mono: 0.0,
            ev_frame: 0,
            pending: vec![],
            events: vec![],
            msgs: vec![],
            dirty: BTreeSet::new(),
            last_dirty: false,
            glue: 0.0,
            t_band: -1.0,
            t_slow: -1.0,
            t_persist: 0.0,
            sent_preset: String::new(),
            sent_station: String::new(),
            sent_band: String::new(),
            sent_cond: String::new(),
            sent_now: None,
            sent_engine: String::new(),
            sent_tape: String::new(),
            viz: crate::viz::VizState::new(cfg.seed),
        };
        // The preset that was loaded when the machine last ran is the saved
        // tuning, where it is still there.
        if let Some(n) = cfg.preset_name {
            let n = clean_name(&n);
            if !n.is_empty() {
                if let Some(t) = c.presets.get(&n) {
                    c.preset = t.clone();
                }
                c.preset_name = n;
            }
        }
        // Every dial: the saved tuning, and over it what the hand last left.
        for i in 0..c.desk.params.len() {
            let p = &c.desk.params[i];
            let mut v = p.def;
            if p.save {
                if let Some(s) = c.preset.get(&p.key) {
                    v = *s;
                }
                if let Some(s) = c.last.get(&p.key) {
                    v = *s;
                }
            }
            c.desk.values[i] = clip(v, p.lo, p.hi);
        }
        for i in 0..c.desk.params.len() {
            let v = c.desk.values[i];
            c.apply_func(i, v);
        }
        c.dirty.clear();
        if let Some((on, day, night, period)) = cfg.station {
            c.station.period = station_period(period);
            c.station.day = clean_name(&day);
            c.station.night = clean_name(&night);
            c.station.a = c.presets.get(&c.station.day).cloned();
            c.station.b = c.presets.get(&c.station.night).cloned();
            c.station.on = on && c.station.a.is_some() && c.station.b.is_some();
        }
        // Has anything moved since the preset was loaded?
        c.preset_dirty = match c.presets.get(&c.preset_name) {
            None => true,
            Some(y) => c.desk.params.iter().enumerate().any(|(i, p)| {
                let want = y.get(&p.key).map(|w| clip(*w, p.lo, p.hi)).unwrap_or(p.def);
                p.save && (c.desk.values[i] - want).abs() > 0.002
            }),
        };
        if c.station.on {
            c.preset_dirty = false;
        }
        c
    }

    /// Set the clock before the first tick: the wall time, and the frame
    /// the engine is at.
    pub fn begin(&mut self, frame: f64, wall: f64, mono: f64) {
        self.frame = frame;
        self.wall = wall;
        self.mono = mono;
        self.viz_begin();
        self.seq_begin();
        if self.station.on {
            self.station_now();
        }
    }

    /// The audio stopped for a while and has started again (a suspended
    /// page, a phone call): the sequencer's clock is set by the wall
    /// clock, and the band picks up where the broadcast now is.
    pub fn resync(&mut self, frame: f64, wall: f64, mono: f64) {
        self.frame = frame;
        self.wall = wall;
        self.mono = mono;
        self.seq_sync();
    }

    pub fn logical(&self) -> f64 {
        self.frame / self.sr
    }
    /// The frame for something `when` seconds from now.
    pub fn frame_in(&self, when: f64) -> u64 {
        (self.frame + (when.max(0.0) * self.sr)).round().max(0.0) as u64
    }

    // ---- the desk --------------------------------------------------------

    pub fn get(&self, key: &str) -> f64 {
        self.desk.get(key)
    }

    /// Set a control: clipped to its range, and told to the engine and to
    /// the page.
    pub fn set(&mut self, id: usize, v: f64) {
        if v.is_nan() {
            return;
        }
        let p = &self.desk.params[id];
        let v = clip(v, p.lo, p.hi);
        self.desk.values[id] = v;
        self.dirty.insert(id);
        self.apply_func(id, v);
    }
    pub fn set_key(&mut self, key: &str, v: f64) {
        if let Some(id) = self.desk.index.get(key).copied() {
            self.set(id, v);
        }
    }

    fn conv(c: Conv, v: f64) -> f64 {
        match c {
            Conv::Lin => v,
            Conv::DbOff => db_off(v),
            Conv::Db => dbamp(v),
            Conv::Round => crate::prng::round1(v),
            Conv::Inv => 1.0 / v,
            Conv::Mul07 => v * 0.7,
            Conv::Crackle => {
                if v <= -79.5 {
                    0.0
                } else {
                    dbamp(v)
                }
            }
        }
    }
    pub(crate) fn ctl(&mut self, id: usize, value: f64) {
        self.events.push(Event::Ctl { frame: self.ev_frame, id: id as u16, value: value as f32 });
    }

    fn apply_func(&mut self, id: usize, v: f64) {
        match self.desk.params[id].func {
            Func::None => {}
            Func::Ctl(c, conv) => self.ctl(c, Self::conv(conv, v)),
            Func::AllStrips(c, conv) => {
                for i in 0..NSTRIP {
                    self.ctl(ctl::strip(i, c), Self::conv(conv, v));
                }
            }
            Func::Strips(list, c, conv) => {
                for i in list {
                    self.ctl(ctl::strip(*i, c), Self::conv(conv, v));
                }
            }
            Func::Duck => {
                for i in 0..3 {
                    self.ctl(ctl::strip(i, ctl::S_DUCK_AMT), 1.0 - dbamp(-v));
                }
            }
            Func::SpaceDuck => {
                for i in [S_ECHO, S_SPRING, S_CHAMBER, S_ROOM] {
                    self.ctl(ctl::strip(i, ctl::S_DUCK_AMT), 1.0 - dbamp(-v));
                }
            }
            Func::Pump => {
                for i in PUMPED {
                    self.ctl(ctl::strip(i, ctl::S_DUCK_AMT), 1.0 - dbamp(-v));
                }
            }
            Func::Freeze => {
                let on = self.desk.try_get("cloud.freeze").unwrap_or(0.0).max(self.desk.try_get("cloud_freeze_now").unwrap_or(0.0));
                self.ctl(ctl::CL_FREEZE, crate::prng::round1(on));
            }
            Func::GlueOn => {
                self.glue = crate::prng::round1(v);
                self.apply_glue();
            }
            Func::Regen => self.cond.script_key = None,
            Func::CondAuto => {
                self.cond.applied.clear();
                self.cond.epoch += 1;
                // Switched off over a frozen cloud: nothing else would let
                // it go.
                if v < 0.5 && self.desk.try_get("cloud.freeze").unwrap_or(0.0) != 0.0 {
                    self.set_key("cloud.freeze", 0.0);
                }
                if v < 0.5 && self.desk.try_get("cloud.shift").unwrap_or(0.0) != 0.0 {
                    self.set_key("cloud.shift", 0.0);
                }
                // Nor a strip the conductor had pulled down: `ride` has no
                // fader on the page, and a ghost throw or the breath before
                // a drop would leave a voice or a return silent for good.
                if v < 0.5 {
                    self.rides_home();
                }
            }
            Func::Visit(voice) => self.seq_visit(voice, v),
            Func::VisitHorn => self.seq_visit_horn(v),
            Func::BuildNow => self.cond_build_now(v),
        }
    }

    /// The glue compressor would change the level of a calibration tone.
    fn apply_glue(&mut self) {
        let on = self.glue == 1.0 && self.cal.tone == "off";
        self.ctl(ctl::M_GLUE_ON, if on { 1.0 } else { 0.0 });
    }

    /// `/sd/p key value`: a dial moved from the page.
    pub fn p(&mut self, key: &str, v: f64) {
        let Some(id) = self.desk.index.get(key).copied() else { return };
        // With the station on, the dials that write the notes are its own.
        if self.station.on && (key == "x_tempo_pin" || ST_FEEL.iter().any(|(_, k)| *k == key)) {
            self.dirty.insert(id);
            return;
        }
        self.set(id, v);
        // (Between tracks: it is the hand's until the next riddim.)
        self.lean_hand(id);
        let now = self.desk.values[id];
        self.cond_on_manual(id, now);
        // Remember it for the next start. Only what the page set.
        if self.desk.params[id].save {
            self.last.insert(key.to_string(), now);
            self.last_dirty = true;
            self.preset_dirty = true;
        }
    }

    /// A phone went away, or a tab changed: let go of what a hand holds.
    pub fn release(&mut self) {
        for id in self.desk.momentary.clone() {
            if !self.cond_holds(id) {
                if self.desk.values[id] != 0.0 {
                    self.set(id, 0.0);
                }
                self.cond_on_manual(id, 0.0);
            }
            self.dirty.insert(id);
        }
    }

    /// Every dial as a tuning: name -> value.
    pub fn tuning(&self) -> Tuning {
        // What the conductor is playing at this moment is a gesture and
        // not a tuning: those keep what was saved before.
        let held = self.cond_held();
        let mut out = self.preset.clone();
        for (i, p) in self.desk.params.iter().enumerate() {
            if !p.save {
                continue;
            }
            if let Some(c) = self.lean.map.get(&i) {
                // A dial that leans on this riddim (Between tracks) is
                // saved where the hand left it.
                out.insert(p.key.clone(), *c);
            } else if held.contains(&i) {
                // A borrowed control is saved where the hand left it.
                if let Some(b) = self.cond.base.get(&i) {
                    out.insert(p.key.clone(), *b);
                } else if !out.contains_key(&p.key) {
                    out.insert(p.key.clone(), p.def);
                }
            } else if let Some(v) = self.cond.restoring.get(&i) {
                // (One the conductor has just given back, not yet landed:
                // for a sixth of a second the desk still had the gesture's
                // value, and a Save then wrote it into the preset.)
                out.insert(p.key.clone(), *v);
            } else {
                out.insert(p.key.clone(), self.desk.values[i]);
            }
        }
        out
    }

    /// What a save would change in the loaded preset: (dial, where it is
    /// now, where the preset has it). The tempo and the echo's time are the
    /// riddim's and are left out.
    pub fn preset_changes(&self) -> Vec<(String, f64, f64)> {
        let now = self.tuning();
        let mut out = vec![];
        for p in self.desk.params.iter() {
            if !p.save || p.key == "tape_bpm" || p.key == "echo.time" {
                continue;
            }
            let was = self.preset.get(&p.key).map(|v| clip(*v, p.lo, p.hi)).unwrap_or(p.def);
            let v = now.get(&p.key).copied().unwrap_or(was);
            if (v - was).abs() > 0.002 {
                out.push((p.key.clone(), v, was));
            }
        }
        out
    }
    fn send_changes(&mut self) {
        let list: Vec<String> = self.preset_changes().iter().map(|(k, v, w)| format!("[{},{},{}]", jstr(k), jnum(round_to(*v, 0.0001)), jnum(round_to(*w, 0.0001)))).collect();
        self.msgs.push(format!("{{\"t\":\"changes\",\"preset\":{},\"total\":{},\"changes\":[{}]}}", jstr(&self.preset_name), list.len(), list.join(",")));
    }

    /// "Save tuning": the dials become what a fresh machine starts from.
    pub fn desk_save(&mut self) {
        let out = self.tuning();
        let text = write_tuning(
            &out,
            "# The desk's saved tuning. Written when \"Save tuning\" is pressed, read\n# when the machine starts. Commit it when it is good. Unknown names are\n# kept; out-of-range values are clipped.\n",
        );
        // (Totally random deals around the saved tuning: this one now.)
        self.desk_yaml = out.clone();
        self.preset = out;
        self.persist("desk_yaml", Some(&text));
        self.msgs.push("{\"t\":\"saved\"}".into());
    }

    /// Every dial back to the saved tuning, and forget what was remembered.
    pub fn desk_reset(&mut self) {
        self.lean_forget();
        for i in 0..self.desk.params.len() {
            let p = &self.desk.params[i];
            if p.save {
                let v = self.preset.get(&p.key).copied().unwrap_or(p.def);
                self.set(i, v);
            }
        }
        self.last.clear();
        self.last_dirty = false;
        self.persist("desk_last", Some(""));
        self.cond_on_reset();
        self.tempo_home();
        self.preset_dirty = false;
        self.station_off();
    }

    /// The desk's tempo is the riddim's while the band plays. A preset
    /// holds the tempo of whatever was playing when it was saved, and the
    /// spoken lines' pulse and a recording's stutter go by this dial.
    fn tempo_home(&mut self) {
        if self.seq.running {
            if let Some(bpm) = self.seq.riddim.as_ref().map(|r| r.bpm) {
                self.set_key("tape_bpm", bpm);
            }
        }
    }

    // ---- presets ---------------------------------------------------------

    /// Load one: every dial goes where the preset has it, and a dial it
    /// does not name goes to its built-in value.
    pub fn preset_load(&mut self, name: &str) {
        let name = clean_name(name);
        if name.is_empty() {
            return;
        }
        self.station_off();
        let Some(y) = self.presets.get(&name).cloned() else { return };
        self.lean_forget();
        // What the hand left is forgotten: the next start is this preset
        // as its file then has it, and over it what is moved from here on.
        // (Every dial used to be written down as if a hand had set it, so
        // a preset changed by a push was not heard where that preset was
        // the one loaded: the old numbers came back over the new file at
        // every start, until the preset was chosen again.)
        self.last.clear();
        for i in 0..self.desk.params.len() {
            if self.desk.params[i].save {
                let key = self.desk.params[i].key.clone();
                let v = y.get(&key).copied().unwrap_or(self.desk.params[i].def);
                self.set(i, v);
            }
        }
        self.preset = y;
        self.last_dirty = true;
        self.preset_name = name.clone();
        self.preset_dirty = false;
        self.persist("preset_name", Some(&name));
        self.cond_on_reset();
        self.tempo_home();
    }

    pub fn preset_save(&mut self, name: &str) {
        let name = clean_name(name);
        if name.is_empty() {
            return;
        }
        let out = self.tuning();
        let text = write_tuning(&out, "# A spacedub preset: every dial, saved from the panel.\n");
        self.presets.insert(name.clone(), out.clone());
        self.custom.insert(name.clone());
        self.persist(&format!("preset:{}", name), Some(&text));
        // Reset comes back to what was just saved.
        self.preset = out;
        self.preset_name = name.clone();
        self.preset_dirty = false;
        self.persist("preset_name", Some(&name));
        // The station plays it as saved, from the next riddim.
        if self.station.day == name {
            self.station.a = self.presets.get(&name).cloned();
            self.station.rev += 1;
        }
        if self.station.night == name {
            self.station.b = self.presets.get(&name).cloned();
            self.station.rev += 1;
        }
    }

    /// The preset goes; the dials stay where they are.
    pub fn preset_delete(&mut self, name: &str) {
        let name = clean_name(name);
        if self.presets.remove(&name).is_some() {
            self.custom.remove(&name);
            self.persist(&format!("preset:{}", name), None);
            if name == self.preset_name {
                self.preset_dirty = true;
            }
        }
    }

    /// A preset from a file the page was given.
    pub fn preset_import(&mut self, name: &str, text: &str) {
        let name = clean_name(name);
        let t = parse_tuning(text);
        if name.is_empty() || t.is_empty() {
            return;
        }
        self.persist(&format!("preset:{}", name), Some(&write_tuning(&t, "# A spacedub preset: every dial.\n")));
        self.presets.insert(name.clone(), t);
        self.custom.insert(name);
    }

    /// Totally random: every dial dealt afresh into the preset "random",
    /// which is then loaded. Pressed again, it is dealt again. It is a
    /// preset like any other from then on: A/B flips to and from it, and
    /// saving under a name keeps it. `deal_dial` says how each is dealt.
    pub fn preset_random(&mut self) {
        let mut out = Tuning::new();
        for i in 0..self.desk.params.len() {
            let p = &self.desk.params[i];
            if p.save {
                let (key, lo, hi, def) = (p.key.clone(), p.lo, p.hi, p.def);
                let base = clip(self.desk_yaml.get(&key).copied().unwrap_or(def), lo, hi);
                let (r, r2) = (self.rng.f() as f64, self.rng.f() as f64);
                out.insert(key.clone(), round_to(deal_dial(&key, lo, hi, base, r, r2), 0.0001));
            }
        }
        let name = "random".to_string();
        self.persist(&format!("preset:{}", name), Some(&write_tuning(&out, "# A spacedub preset: every dial, dealt at random.\n")));
        self.presets.insert(name.clone(), out);
        self.custom.insert(name.clone());
        self.preset_load(&name);
    }

    // ---- the station -----------------------------------------------------
    // Two presets and the clock: see desk.scd. Every dial a preset holds
    // sits between the day preset's value and the night preset's, and
    // moves when a riddim starts and at no other time.

    /// How much of the night there is at a moment: 0 to 1.
    /// A turn shorter than a day starts all day and is all night half way
    /// through, counted from local midnight.
    pub fn night_at(&self, t: f64) -> f64 {
        let local = t + self.tz;
        let p = self.station.period;
        if p >= 86400.0 {
            let hour = local.rem_euclid(86400.0) / 3600.0;
            (((hour - 3.0) * std::f64::consts::TAU / 24.0).cos() * 0.5) + 0.5
        } else {
            0.5 - (((local.rem_euclid(p) / p) * std::f64::consts::TAU).cos() * 0.5)
        }
    }

    /// One dial, `x` of the way from the day preset to the night one.
    fn station_mix(&self, id: usize, x: f64) -> f64 {
        let p = &self.desk.params[id];
        let a = clip(self.station.a.as_ref().and_then(|t| t.get(&p.key)).copied().unwrap_or(p.def), p.lo, p.hi);
        let b = clip(self.station.b.as_ref().and_then(|t| t.get(&p.key)).copied().unwrap_or(p.def), p.lo, p.hi);
        if crate::params::dial_snaps(&p.key) {
            if x < 0.5 {
                a
            } else {
                b
            }
        } else {
            a + ((b - a) * x)
        }
    }

    /// Put every saved dial where `want` has it. What the conductor is
    /// playing at this moment is left to it; what it has borrowed is told
    /// where the control now rests.
    fn station_set_all(&mut self, want: &dyn Fn(&Controller, usize) -> f64) -> usize {
        let held = self.cond_held();
        let mut moved = 0;
        for i in 0..self.desk.params.len() {
            let p = &self.desk.params[i];
            if !p.save || ST_SKIP.contains(&p.key.as_str()) {
                continue;
            }
            let v = want(self, i);
            if held.contains(&i) {
                self.cond_rebase(i, v);
            } else {
                // (One on its way back from the conductor is set here
                // now: what was coming would have landed over it.)
                self.cond.restoring.remove(&i);
                if (self.desk.values[i] - v).abs() > 0.000001 {
                    self.set(i, v);
                    moved += 1;
                }
            }
        }
        moved
    }

    /// `t` is when the riddim in play started.
    pub fn station_apply(&mut self, t: f64) {
        if self.station.on && self.station.a.is_some() && self.station.b.is_some() {
            let x = self.night_at(t);
            self.station_set_all(&|c, i| c.station_mix(i, x));
            self.station.x = x;
        }
    }
    pub fn station_now(&mut self) {
        let now = self.seq_now();
        let pick = self.schedule(now);
        let playing = self.seq.running;
        self.riddim_dials(&pick, playing, true);
    }
    fn station_off(&mut self) {
        if self.station.on {
            self.station.on = false;
            self.station.x = -1.0;
            self.station_persist();
        }
    }
    fn station_persist(&mut self) {
        let text = format!("{}\n{}\n{}\n{}\n", if self.station.on { 1 } else { 0 }, self.station.day, self.station.night, self.station.period as u32);
        self.persist("station", Some(&text));
    }

    /// The station's switch, its two presets and how long a turn takes in
    /// seconds (a day unless it is one of the shorter ones). It stays off
    /// unless both presets can be read.
    pub fn station_set(&mut self, on: bool, day: &str, night: &str, period: f64) {
        let was = self.station.on;
        self.station.period = station_period(period);
        let d = clean_name(day);
        let n = clean_name(night);
        self.station.a = self.presets.get(&d).cloned();
        self.station.b = self.presets.get(&n).cloned();
        self.station.day = d;
        self.station.night = n;
        self.station.rev += 1;
        self.station.on = on && self.station.a.is_some() && self.station.b.is_some();
        self.station.x = -1.0;
        self.station_persist();
        if self.station.on {
            self.station_now();
        } else if was {
            // Off: back to where the hand last left each dial.
            self.lean_forget();
            self.station_set_all(&|c, i| {
                let p = &c.desk.params[i];
                let v = c.last.get(&p.key).or_else(|| c.preset.get(&p.key)).copied().unwrap_or(p.def);
                clip(v, p.lo, p.hi)
            });
        }
    }

    /// For the clock: the note-writing dials for a riddim starting at `t`,
    /// or None with the station off.
    pub fn station_feel(&self, t: f64) -> Option<crate::music::riddim::Feel> {
        if !(self.station.on && self.station.a.is_some() && self.station.b.is_some()) {
            return None;
        }
        let x = self.night_at(t);
        let mut v = [0.0; 29];
        for (i, (name, key)) in ST_FEEL.iter().enumerate() {
            let id = self.desk.id(key);
            let mix = self.station_mix(id, x);
            v[i] = round_to(if *name == "static" { crate::prng::feel_flip(mix) } else { mix }, if *name == "bass" || *name == "four_floor" || *name == "dancehall" || *name == "house_bpm" || *name == "bass_b" || *name == "bass_c" || *name == "bass_d" { 1.0 } else { 0.05 });
        }
        // (A tempo pin rides in House tempo's slot, as `feel_now` has it.)
        let pin = self.station_mix(self.desk.id("x_tempo_pin"), x);
        if pin >= 60.0 {
            v[14] = crate::prng::round1(pin);
        }
        Some(crate::music::riddim::Feel { slow: v[0], sparse: v[1], static_: v[2], bass: v[3], restless: v[4], phrygian: v[5], offbeat: v[6], phrase4: v[7], poly: v[8], four_floor: v[9], fast: v[10], dancehall: v[11], short: v[12], subject: v[13], house_bpm: v[14], gap: v[15], major: v[16], steppers: v[17], ab: v[18], unlock: v[19], notes: v[20], notes_kind: v[21], turn: v[22], chords: v[23], bass_b: v[24], bass_c: v[25], bass_d: v[26], within: v[27], join: v[28], free: round_to(self.station_mix(self.desk.id("x_bass_free"), x), 0.05), wander: round_to(self.station_mix(self.desk.id("x_wander"), x), 0.05) })
    }

    // ---- outside sound ---------------------------------------------------

    pub fn clip_count(&self, kind: &str) -> usize {
        if kind == "mic" {
            self.mic_clips.len()
        } else {
            self.news_clips.len()
        }
    }

    /// A slice of one recording: `a` picks which, `b` where and how long.
    /// (`max_dur`: no longer than this, and once only. For the voice in the
    /// breath before a drop, which stops at the drop.)
    pub fn mic_play(&mut self, a: f64, b: f64, when: f64, max_dur: Option<f64>) {
        let n = self.mic_clips.len();
        if n == 0 || self.get("mic_on") <= 0.5 {
            return;
        }
        let i = ((a * n as f64).floor() as i64).clamp(0, n as i64 - 1) as usize;
        let len = self.mic_clips[i];
        let h = (b * 13.37) % 1.0;
        let vs = self.get("x_varispeed");
        let mut rate = if h < (vs * 5.0 / 9.0) {
            0.5
        } else if h < vs {
            2.0 / 3.0
        } else {
            1.0
        };
        let mv = self.get("x_mic_vary");
        let h1 = ((b * 17.31) + (a * 3.17)) % 1.0;
        let h2 = ((b * 23.71) + (a * 5.29)) % 1.0;
        let h3 = ((b * 31.19) + (a * 7.43)) % 1.0;
        let h4 = ((b * 41.03) + (a * 11.13)) % 1.0;
        let step_dur = 60.0 / self.get("tape_bpm").max(40.0) / 4.0;
        let mut tone = 0.0;
        let mut pan = 0.0;
        if mv > 0.001 {
            if h1 < (mv * 0.65) {
                let ratios = [0.5, 2.0 / 3.0, 0.75, 1.0, 4.0 / 3.0, 1.5, 2.0];
                rate = ratios[((h1 * 10.76).floor() as usize).min(6)];
            }
            if h3 < (mv * 0.75) {
                tone = if ((h3 * 13.7) % 1.0) < 0.6 {
                    0.55 + (((h3 * 29.1) % 1.0) * 0.4)
                } else {
                    -0.45 - (((h3 * 29.1) % 1.0) * 0.4)
                };
            }
            pan = ((h4 * 2.0) - 1.0) * 0.72 * mv;
        }
        let mut dur = if mv > 0.001 && h2 < (mv * 0.55) {
            (0.35 + (((h2 * 19.3) % 1.0) * 0.85)).min(len / rate)
        } else {
            (1.5 + (b * 2.5)).min(len / rate)
        };
        let mut reps = 1usize;
        let mut gap = 0.25;
        if mv > 0.001 && h2 < (mv * 0.35) {
            reps = 2 + (((h2 * 27.3).floor() as usize) % 3);
            gap = step_dur * if ((h2 * 43.1) % 1.0) < 0.5 { 2.0 } else { 3.0 };
            // (Never longer than the recording: the place and the backwards
            // slice below are worked out from the length that is played.)
            dur = dur.min(gap * 0.95).max(0.18).min(len / rate);
        }
        if let Some(m) = max_dur {
            reps = 1;
            dur = dur.min(m);
        }
        let mut start = ((b * 7.13) % 1.0) * (len - (dur * rate)).max(0.0);
        if ((b * 29.77) % 1.0) < self.get("x_reverse") {
            start += dur * rate;
            rate = -rate;
        }
        // The stretch (`x_mic_stretch`): a share of the recordings go by at
        // half to seven tenths of their speed, at their own pitch, in
        // grains of 40 to 90 ms that repeat.
        let h5 = ((b * 47.57) + (a * 13.19)) % 1.0;
        let (stretch, grain) = if h5 < self.get("x_mic_stretch") { (0.5 + (0.2 * ((h5 * 17.9) % 1.0)), 0.04 + (0.05 * ((h5 * 29.3) % 1.0))) } else { (0.0, 0.06) };
        for k in 0..reps {
            let p = if reps > 1 { clip(pan + ((k as f64 - ((reps - 1) as f64 * 0.5)) * 0.25), -0.8, 0.8) } else { pan };
            let amp = 0.82f64.powi(k as i32);
            let frame = self.frame_in((when + (k as f64 * gap)).max(0.01));
            self.events.push(Event::MicPlay {
                frame,
                clip: i as u16,
                start: start as f32,
                dur: dur as f32,
                amp: amp as f32,
                rate: rate as f32,
                tone: tone as f32,
                pan: p as f32,
                stretch: stretch as f32,
                grain: grain as f32,
                drive: 0.0,
                snap: 0.0,
                gain: 1.0,
                sweep: -1.0,
                spot: -1.0,
                tune: 0.0,
                rev: 0.0,
                droop: 0.0,
                soft: 0.0,
            });
        }
    }

    /// One note of the voice as an instrument (`x_mic_inst`; the sequencer
    /// writes the figure): the recording `a` picks, from `pos` of the way
    /// through it, at `rate`, for `dur`.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub fn mic_note(&mut self, a: f64, pos: f64, rate: f64, dur: f64, amp: f64, tone: f64, pan: f64, drive: f64, sweep: f64, root_hz: f64, when: f64, rev: f64, droop: f64, soft: f64) {
        let n = self.mic_clips.len();
        if n == 0 || self.get("mic_on") <= 0.5 {
            return;
        }
        let i = ((a * n as f64).floor() as i64).clamp(0, n as i64 - 1) as usize;
        let start = pos * (self.mic_clips[i] - (dur * rate)).max(0.0);
        let frame = self.frame_in(when.max(0.01));
        self.events.push(Event::MicPlay {
            frame,
            clip: i as u16,
            start: start as f32,
            dur: dur as f32,
            amp: amp as f32,
            rate: rate as f32,
            tone: tone as f32,
            pan: pan as f32,
            stretch: 0.0,
            grain: 0.06,
            drive: drive as f32,
            snap: 1.0,
            sweep: sweep as f32,
            spot: pos as f32,
            tune: root_hz as f32,
            rev: rev as f32,
            droop: droop as f32,
            soft: soft as f32,
            // (As loud on every preset: the strip's fader is set for the voice
            // in the echo, and is taken back out.)
            gain: (5.0 * 10f64.powf(clip(-22.0 - self.get("mic.fader"), -14.0, 14.0) / 20.0)) as f32,
        });
    }

    /// One note of the voice as a synth (`x_mic_synth`). False where there
    /// is no recording to play.
    #[allow(clippy::too_many_arguments)]
    pub fn mic_synth(&mut self, a: f64, pos: f64, freq: f64, dur: f64, amp: f64, pan: f64, when: f64) -> bool {
        let n = self.mic_clips.len();
        if n == 0 || self.get("mic_on") <= 0.5 {
            return false;
        }
        let i = ((a * n as f64).floor() as i64).clamp(0, n as i64 - 1) as usize;
        let frame = self.frame_in(when.max(0.01));
        self.events.push(Event::MicSynth {
            frame,
            clip: i as u16,
            spot: pos as f32,
            freq: freq as f32,
            dur: dur as f32,
            amp: amp as f32,
            pan: pan as f32,
            gain: 1.0,
        });
        true
    }
    /// A control set at a moment (`when` seconds from now), where `ctl`
    /// sets it now.
    pub(crate) fn ctl_at(&mut self, id: usize, value: f64, when: f64) {
        let frame = self.frame_in(when.max(0.01));
        self.events.push(Event::Ctl { frame, id: id as u16, value: value as f32 });
    }

    /// One spoken line (or chopped/varied MC phrase), on the chord given.
    /// (`max_dur`: no longer than this, and no held last vowel.)
    pub fn news_play(&mut self, a: f64, freqs: &[f64], when: f64, b: f64, max_dur: Option<f64>) {
        let n = self.news_clips.len();
        if n == 0 || self.get("news_on") <= 0.5 {
            return;
        }
        let i = ((a * n as f64).floor() as i64).clamp(0, n as i64 - 1) as usize;
        let sv = if b >= 0.0 { b } else { (a * 19.73) % 1.0 };
        // Another speaker (`x_news_voices`): the same line as a second
        // voice said it. The engine holds those after the first ones.
        let h9 = ((sv * 97.43) + (a * 37.19)) % 1.0;
        let other = h9 < self.get("x_news_voices") && self.news_alt.len() == n;
        let len = if other { self.news_alt[i] } else { self.news_clips[i] };
        let clip_at = if other { n + i } else { i };
        let mut f = [110.0f32, 130.8, 164.8, 196.0];
        for (k, x) in freqs.iter().take(4).enumerate() {
            f[k] = *x as f32;
        }
        let mut start = 0.0;
        let mut dur = len;
        let mut rate = 1.0;
        let mut breath = 0.3;
        let mut pan = 0.0;
        let bpm = self.get("tape_bpm");
        let mut p_hz = bpm / 30.0;
        let nv = self.get("x_news_vary");
        // (The MC's fast cadence by itself, `x_mc_fast`: a share of the
        // lines are toasted as the dembow has every one.)
        let dh = self.get("x_dancehall") > 0.5 || (((sv * 91.73) + (a * 37.31)) % 1.0) < self.get("x_mc_fast");
        if nv > 0.001 || dh {
            let h1 = ((sv * 13.37) + (a * 5.11)) % 1.0;
            let h2 = ((sv * 23.19) + (a * 7.73)) % 1.0;
            let h3 = ((sv * 31.41) + (a * 11.17)) % 1.0;
            let h4 = ((sv * 43.27) + (a * 17.31)) % 1.0;
            if dh {
                // Dancehall toasting: rapid-fire Jamaican DJ cadence.
                let rates = [1.32, 1.44, 1.55, 1.64, 1.72];
                rate = rates[((h1 * 5.0).floor() as usize).min(4)];
                if len > 1.0 {
                    dur = (0.55 + (((h2 * 13.7) % 1.0) * 0.95)).min(len / rate);
                    start = ((h2 * 7.13) % 1.0) * (len - (dur * rate)).max(0.0);
                } else {
                    dur = (len / rate).max(0.18);
                }
            } else {
                if h1 < (nv * 0.75) {
                    let rates = [0.75, 0.88, 1.0, 1.15, 1.32];
                    rate = rates[((h1 * 6.67).floor() as usize).min(4)];
                }
                if h2 < (nv * 0.65) && len > 1.4 {
                    dur = (0.85 + (((h2 * 13.7) % 1.0) * 1.45)).min(len / rate);
                    start = ((h2 * 7.13) % 1.0) * (len - (dur * rate)).max(0.0);
                } else {
                    dur = (len / rate).max(0.2);
                }
                if h1 < (nv * 0.18) {
                    start = (start + (dur * rate)).min(len);
                    rate = -rate;
                }
            }
            if nv > 0.001 {
                if h3 < (nv * 0.32) {
                    for x in f.iter_mut() {
                        *x = (*x * 0.5).max(65.0);
                    }
                } else if h3 < (nv * 0.64) {
                    for x in f.iter_mut() {
                        *x *= 2.0;
                    }
                }
                breath = clip(0.18 + (((h3 * 17.3) % 1.0) * 0.62 * nv) + (0.12 * (1.0 - nv)), 0.15, 0.85);
                if h4 < (nv * 0.65) {
                    let divs = if dh { [1.0, 1.5, 2.0, 2.0] } else { [0.5, 1.0, 1.3333, 2.0] };
                    p_hz *= divs[((h4 * 6.15).floor() as usize).min(3)];
                }
                pan = ((((h4 * 29.3) % 1.0) * 2.0) - 1.0) * 0.62 * nv;
            }
        }
        // The vocoder's own colours, each a share of the lines.
        let (xf, xe, xc, xz) = (self.get("x_news_formant"), self.get("x_news_smear"), self.get("x_news_carrier"), self.get("x_news_freeze"));
        let h5 = ((sv * 53.11) + (a * 19.37)) % 1.0;
        let h6 = ((sv * 61.73) + (a * 23.71)) % 1.0;
        let h7 = ((sv * 71.39) + (a * 29.53)) % 1.0;
        let h8 = ((sv * 83.17) + (a * 31.91)) % 1.0;
        let mut x = NewsExtra { hold_hz: (bpm / 30.0) as f32, ens: self.get("x_news_ensemble") as f32, ..NewsExtra::default() };
        // A bigger or a smaller mouth.
        if h5 < xf {
            let r: f64 = [0.72, 0.82, 1.2, 1.38][(((h5 / xf) * 4.0).floor() as usize).min(3)];
            x.formant = r.powf(0.5 + (0.5 * xf)) as f32;
        }
        // Slow bands (seven in ten) or fast ones.
        if h6 < (xe * 0.85) {
            let u = h6 / (xe * 0.85);
            if u < 0.7 {
                x.att = 0.012;
                x.rel = (0.09 + ((u / 0.7) * 0.26 * (0.4 + (0.6 * xe)))) as f32;
            } else {
                x.att = 0.001;
                x.rel = 0.008;
            }
        }
        // One note in octaves (six in ten) or no note at all.
        if h7 < xc {
            if (h7 / xc) < 0.6 {
                let f0 = f.iter().cloned().fold(f32::INFINITY, f32::min);
                f = [f0, f0 * 1.006, f0 * 2.0, f0 * 0.994];
            } else {
                x.voiced = 0.0;
            }
        }
        // Held vowels, on the eighths or the sixteenths, and a held last
        // one, a beat or two long.
        if h8 < (xz * 0.7) {
            x.hold = 1.0;
            if (h8 / (xz * 0.7)) >= 0.6 {
                x.hold_hz *= 2.0;
            }
        }
        if ((h8 * 7.31) % 1.0) < (xz * 0.6) {
            x.tail = ((60.0 / bpm.max(30.0)) * if ((h8 * 13.9) % 1.0) < 0.5 { 1.0 } else { 2.0 }) as f32;
        }
        if let Some(m) = max_dur {
            dur = dur.min(m);
            x.tail = 0.0;
        }
        let frame = self.frame_in(when.max(0.01));
        self.events.push(Event::NewsPlay {
            frame,
            clip: clip_at as u16,
            start: start as f32,
            dur: dur as f32,
            rate: rate as f32,
            freqs: f,
            breath: breath as f32,
            pulse: self.get("x_news_pulse") as f32,
            pulse_hz: p_hz as f32,
            pan: pan as f32,
            x,
        });
    }

    /// (`which`: that one of the recordings held, counted from the newest.)
    pub fn mic_play_now(&mut self, newest: bool, which: Option<usize>) {
        let a = match which {
            Some(i) => (i as f64 + 0.5) / self.mic_clips.len().max(1) as f64,
            None if newest => 0.0,
            None => self.rng.f() as f64,
        };
        let b = self.rng.f() as f64;
        self.mic_play(a, b, 0.05, None);
    }
    pub fn news_play_now(&mut self) {
        let a = self.rng.f() as f64;
        let b = self.rng.f() as f64;
        let chord = self.chord_now(55, 4);
        self.news_play(a, &chord, 0.05, b, None);
    }

    pub fn strike(&mut self) {
        self.events.push(Event::Strike { frame: 0 });
    }

    // ---- tape ------------------------------------------------------------

    pub fn tape_loaded(&mut self, files: u32, dur: f64) {
        self.tape = TapeState { files, playing: false, pos: 0.0, dur };
        self.ctl(ctl::T_RUN, 0.0);
    }
    pub fn tape_op(&mut self, op: &str, pos: f64) {
        if self.tape.files == 0 {
            return;
        }
        match op {
            "play" => {
                self.tape.playing = true;
                self.ctl(ctl::T_RUN, 1.0);
            }
            "stop" => self.tape_stop(),
            "seek" => {
                let p = clip(pos, 0.0, (self.tape.dur - 0.5).max(0.0));
                self.tape.pos = p;
                self.events.push(Event::TapeSeek { frame: 0, pos: p as f32 });
            }
            _ => {}
        }
    }
    pub fn tape_stop(&mut self) {
        if self.tape.files > 0 {
            self.tape.playing = false;
            self.ctl(ctl::T_RUN, 0.0);
        }
    }

    // ---- calibration (main.scd) -------------------------------------------

    pub fn cal_unlock(&mut self, on: bool) {
        self.cal.unlocked = on;
        self.cal.unlocked_at = self.mono;
        if !on {
            self.cal_stop();
            self.cal_bal_set(0.0);
        }
    }
    fn cal_bal_set(&mut self, v: f64) {
        self.cal.bal = clip(v, -1.0, 1.0);
        self.ctl(ctl::M_BAL, self.cal.bal);
    }
    pub fn cal_bal(&mut self, v: f64) {
        if self.cal.unlocked {
            self.cal_bal_set(v);
        }
    }
    pub fn cal_stop(&mut self) {
        if self.cal.tone != "off" {
            self.events.push(Event::ToneStop);
        }
        self.cal.tone = "off";
        self.cal.sweep = None;
        self.apply_glue();
    }
    /// Below -80 dB a tone is off.
    fn tone_amp(db: f64) -> f64 {
        if db <= -80.0 {
            0.0
        } else {
            dbamp(db)
        }
    }
    pub fn cal_tone(&mut self, kind: &str, freq: f64, db: f64, bypass: bool, dur: f64) {
        if !self.cal.unlocked {
            return;
        }
        self.cal_stop();
        let freq = clip(freq, 15.0, 2000.0);
        let dur = clip(dur, 10.0, 600.0);
        let db = clip(db, -90.0, if bypass { safety::CAL_BYPASS_CAP_DB } else { safety::CAL_CAP_DB });
        let level = Self::tone_amp(db) as f32;
        let (k, a, b, tone, shown): (u8, f64, f64, &'static str, f64) = match kind {
            "sine" => (0, freq, freq, "sine", freq),
            "sweep_down" => (1, 120.0, 20.0, "sweep_down", 120.0),
            "sweep_up" => (1, 20.0, 120.0, "sweep_up", 20.0),
            "pink" => (2, freq, freq, "pink", freq),
            _ => return,
        };
        self.events.push(Event::Tone { kind: k, a: a as f32, b: b as f32, level, bypass, dur: dur as f32 });
        self.cal.tone = tone;
        self.cal.tone_freq = shown;
        self.cal.tone_db = db;
        self.cal.bypass = bypass;
        self.cal.sweep_run = true;
        self.cal.sweep_dur = dur;
        self.cal.sweep = if k == 1 { Some((a, b, 0.0)) } else { None };
        self.cal.last_cmd = self.mono;
        self.apply_glue();
    }
    pub fn cal_set(&mut self, key: &str, val: f64) {
        if !self.cal.unlocked || self.cal.tone == "off" {
            return;
        }
        self.cal.last_cmd = self.mono;
        match key {
            "freq" => {
                if self.cal.tone == "sine" {
                    self.cal.tone_freq = clip(val, 15.0, 2000.0);
                    self.events.push(Event::ToneSet { key: 0, value: self.cal.tone_freq as f32 });
                }
            }
            "db" => {
                self.cal.tone_db = clip(val, -90.0, if self.cal.bypass { safety::CAL_BYPASS_CAP_DB } else { safety::CAL_CAP_DB });
                self.events.push(Event::ToneSet { key: 1, value: Self::tone_amp(self.cal.tone_db) as f32 });
            }
            "run" => {
                self.cal.sweep_run = val > 0.0;
                self.events.push(Event::ToneSet { key: 2, value: if self.cal.sweep_run { 1.0 } else { 0.0 } });
            }
            _ => {}
        }
    }
    /// Tests only: an uncapped sine into the mix bus.
    pub fn dev_sine(&mut self, freq: f64, db: f64) {
        self.cal_stop();
        self.events.push(Event::Tone { kind: 3, a: freq as f32, b: freq as f32, level: dbamp(db) as f32, bypass: false, dur: 0.0 });
        self.cal.tone = "dev";
        self.cal.last_cmd = self.mono;
        self.apply_glue();
    }
    /// Tests only: a sine into a strip's input. Below -100 dB stops it.
    pub fn dev_in(&mut self, strip: &str, freq: f64, db: f64) {
        let level = if db > -100.0 { dbamp(db) } else { 0.0 };
        if let Some(i) = strip_index(strip) {
            self.events.push(Event::DevIn { strip: i as u16, freq: freq as f32, level: level as f32 });
        }
    }

    // ---- the tick --------------------------------------------------------

    /// Run the machine up to now. `frame` is the audio frame the engine
    /// has reached, `wall` the Unix time, `mono` a steady clock in seconds.
    pub fn tick(&mut self, frame: f64, wall: f64, mono: f64) {
        let dt = (frame - self.frame).max(0.0) / self.sr;
        self.frame = frame;
        self.wall = wall;
        self.mono = mono;
        self.events.push(Event::Beat { frame: frame.max(0.0) as u64 });
        self.run_pending();
        if self.lean.dirty {
            self.lean.dirty = false;
            self.lean_now();
        }
        self.seq_tick();
        // (Wander: the dials that move inside a track, music/lean.rs.)
        self.wander_tick();
        // The tape's place, for the page.
        if self.tape.playing && self.tape.dur > 0.0 {
            self.tape.pos = (self.tape.pos + dt).rem_euclid(self.tape.dur);
        }
        // A sweep's frequency, and its end.
        if let Some((f0, f1, pos)) = self.cal.sweep {
            let pos = if self.cal.sweep_run { (pos + dt / self.cal.sweep_dur.max(5.0)).min(1.0) } else { pos };
            self.cal.sweep = Some((f0, f1, pos));
            self.cal.tone_freq = clip(f0 * (f1 / f0).powf(pos), 15.0, 2000.0);
            if pos >= 1.0 {
                self.cal_stop();
            }
        }
        if mono - self.t_band >= 0.5 || mono < self.t_band {
            self.t_band = mono;
            self.send_band();
            self.send_cond();
            self.send_tape();
            // Timeouts: a tone stops by itself, and Calibrate locks again.
            if self.cal.tone != "off" && (mono - self.cal.last_cmd) > safety::CAL_TIMEOUT_S {
                self.cal_stop();
            }
            if self.cal.unlocked && (mono - self.cal.unlocked_at) > safety::CAL_UNLOCK_S {
                self.cal_unlock(false);
            }
        }
        if mono - self.t_slow >= 1.0 || mono < self.t_slow {
            self.t_slow = mono;
            self.send_preset();
            self.send_station();
        }
        self.send_engine();
        if self.last_dirty && (mono - self.t_persist >= 1.0 || mono < self.t_persist) {
            self.t_persist = mono;
            self.last_dirty = false;
            let text = write_tuning(&self.last, "# Where the dials were last left from the panel.\n");
            self.persist("desk_last", Some(&text));
        }
        self.flush_desk();
        self.viz_clock();
    }

    /// What was scheduled and has come due. Each runs a tick early at the
    /// most, and its engine events carry the exact frame.
    fn run_pending(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let horizon = self.logical() + 0.035;
        let mut due: Vec<Pending> = Vec::new();
        let mut rest: Vec<Pending> = Vec::new();
        for p in self.pending.drain(..) {
            if p.at <= horizon {
                due.push(p);
            } else {
                rest.push(p);
            }
        }
        self.pending = rest;
        due.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap());
        for p in due {
            self.ev_frame = (p.at * self.sr).round().max(0.0) as u64;
            match p.act {
                Action::CondSet { id, val, epoch } => {
                    // Not after Stop, or after the conductor is switched off.
                    if epoch == self.cond.epoch && !self.cond.overrides.contains(&id) {
                        self.set(id, val);
                    }
                }
                Action::Restore { id, val, epoch } => {
                    // Not if it has been borrowed again meanwhile, or moved
                    // by hand, or the desk reset.
                    if epoch == self.cond.epoch && self.cond.restoring.get(&id) == Some(&val) && !self.cond.base.contains_key(&id) {
                        self.cond.restoring.remove(&id);
                        self.set(id, val);
                    }
                }
                Action::Strike { epoch } => {
                    if epoch == self.cond.epoch {
                        self.events.push(Event::Strike { frame: self.ev_frame });
                    }
                }
            }
            self.ev_frame = 0;
        }
    }
    pub fn sched(&mut self, when: f64, act: Action) {
        let at = self.logical() + when.max(0.0);
        self.pending.push(Pending { at, act });
    }

    // ---- out to the page ---------------------------------------------------

    pub fn persist(&mut self, k: &str, v: Option<&str>) {
        self.msgs.push(format!("{{\"t\":\"persist\",\"k\":{},\"v\":{}}}", jstr(k), v.map(jstr).unwrap_or_else(|| "null".into())));
    }

    fn flush_desk(&mut self) {
        if self.dirty.is_empty() {
            return;
        }
        let parts: Vec<String> = self.dirty.iter().map(|i| format!("{}:{}", jstr(&self.desk.params[*i].key), jnum(round_to(self.desk.values[*i], 0.0001)))).collect();
        self.dirty.clear();
        self.msgs.push(format!("{{\"t\":\"desk\",\"p\":{{{}}}}}", parts.join(",")));
    }

    /// Everything the page needs to lay itself out.
    pub fn hello(&mut self) {
        let strips: Vec<String> = strip_names().iter().map(|s| jstr(s)).collect();
        let spec: Vec<String> = self.desk.params.iter().map(|p| format!("{}:[{},{}]", jstr(&p.key), jnum(p.lo), jnum(p.hi))).collect();
        let desk: Vec<String> = self.desk.params.iter().enumerate().map(|(i, p)| format!("{}:{}", jstr(&p.key), jnum(round_to(self.desk.values[i], 0.0001)))).collect();
        // Which dials write the riddim (1) and which move the timetable (2).
        let kinds: Vec<String> = self.desk.params.iter().filter(|p| crate::params::dial_kind(&p.key) > 0).map(|p| format!("{}:{}", jstr(&p.key), crate::params::dial_kind(&p.key))).collect();
        self.msgs.push(format!("{{\"t\":\"spec\",\"strips\":[{}],\"spec\":{{{}}},\"kinds\":{{{}}},\"desk\":{{{}}}}}", strips.join(","), spec.join(","), kinds.join(","), desk.join(",")));
        self.dirty.clear();
        self.sent_preset.clear();
        self.sent_station.clear();
        self.sent_band.clear();
        self.sent_cond.clear();
        self.sent_now = None;
        self.sent_engine.clear();
        self.sent_tape.clear();
        self.send_preset();
        self.send_station();
        self.send_engine();
        self.send_band();
        self.send_cond();
        self.send_tape();
        self.send_riddim();
    }

    fn send_preset(&mut self) {
        let names: Vec<String> = self.presets.keys().map(|k| jstr(k)).collect();
        let custom: Vec<String> = self.custom.iter().map(|k| jstr(k)).collect();
        let m = format!(
            "{{\"t\":\"preset\",\"preset\":{{\"name\":{},\"dirty\":{}}},\"presets\":[{}],\"custom\":[{}]}}",
            jstr(&self.preset_name),
            self.preset_dirty,
            names.join(","),
            custom.join(",")
        );
        if m != self.sent_preset {
            self.sent_preset = m.clone();
            self.msgs.push(m);
        }
    }
    fn send_station(&mut self) {
        let mix = if self.station.on && self.station.x >= 0.0 { self.station.x } else { self.night_at(self.wall) };
        let m = format!(
            "{{\"t\":\"station\",\"station\":{{\"on\":{},\"day\":{},\"night\":{},\"mix\":{},\"period\":{}}}}}",
            self.station.on,
            jstr(&self.station.day),
            jstr(&self.station.night),
            jnum(round_to(mix, 0.001)),
            self.station.period as u32
        );
        if m != self.sent_station {
            self.sent_station = m.clone();
            self.msgs.push(m);
        }
    }
    fn send_engine(&mut self) {
        let c = &self.cal;
        let m = format!(
            "{{\"t\":\"engine\",\"engine\":{{\"speakers\":1,\"speakers_linked\":1,\"yield_enabled\":0,\"yielding\":0,\"unlocked\":{},\"tone\":{},\"tone_freq\":{},\"tone_db\":{},\"bypass\":{},\"bal\":{},\"sweep_run\":{},\"sweep_dur\":{},\"cal_cap_db\":{},\"cal_bypass_cap_db\":{},\"subsonic_hz\":{}}}}}",
            if c.unlocked { 1 } else { 0 },
            jstr(c.tone),
            jnum(round_to(c.tone_freq, 0.1)),
            jnum(c.tone_db),
            if c.bypass { 1 } else { 0 },
            jnum(c.bal),
            if c.sweep_run { 1 } else { 0 },
            jnum(c.sweep_dur),
            jnum(safety::CAL_CAP_DB),
            jnum(safety::CAL_BYPASS_CAP_DB),
            jnum(safety::SUBSONIC_HZ)
        );
        if m != self.sent_engine {
            self.sent_engine = m.clone();
            self.msgs.push(m);
        }
    }
    fn send_tape(&mut self) {
        let t = &self.tape;
        let m = format!(
            "{{\"t\":\"tape\",\"tape\":{{\"files\":{},\"playing\":{},\"pos\":{},\"dur\":{}}}}}",
            t.files,
            if t.playing { 1 } else { 0 },
            jnum(round_to(t.pos, 0.1)),
            jnum(round_to(t.dur, 0.1))
        );
        if m != self.sent_tape {
            self.sent_tape = m.clone();
            self.msgs.push(m);
        }
    }
    pub(crate) fn push_band(&mut self, m: String) {
        if m != self.sent_band {
            self.sent_band = m.clone();
            self.msgs.push(m);
        }
    }
    /// What the bar in play is doing, in words: only when it changes.
    pub(crate) fn push_now(&mut self, text: String) {
        if self.sent_now.as_deref() != Some(text.as_str()) {
            self.msgs.push(format!("{{\"t\":\"now\",\"now\":{}}}", jstr(&text)));
            self.sent_now = Some(text);
        }
    }
    pub(crate) fn push_cond(&mut self, m: String) {
        if m != self.sent_cond {
            self.sent_cond = m.clone();
            self.msgs.push(m);
        }
    }

    /// Take what has been queued for the engine and for the page.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
    pub fn take_msgs(&mut self) -> Vec<String> {
        std::mem::take(&mut self.msgs)
    }

    // ---- commands from the page (panel/server.py's handle_cmd) -------------

    /// One command: a name and its arguments, tab-separated.
    pub fn command(&mut self, line: &str) {
        let a: Vec<&str> = line.split('\t').collect();
        let num = |i: usize| -> f64 { a.get(i).and_then(|s| s.parse::<f64>().ok()).filter(|x| x.is_finite()).unwrap_or(0.0) };
        let s = |i: usize| -> &str { a.get(i).copied().unwrap_or("") };
        match s(0) {
            "hello" => self.hello(),
            "p" => self.p(s(1), num(2)),
            "band" => self.band_op(s(1)),
            "show" => self.show_op(s(1)),
            "release" => self.release(),
            "strike" => self.strike(),
            "giveback" => self.cond_giveback(),
            "desk_save" => self.desk_save(),
            "desk_reset" => self.desk_reset(),
            "preset_load" => self.preset_load(s(1)),
            "preset_save" => self.preset_save(s(1)),
            "preset_delete" => self.preset_delete(s(1)),
            "preset_changes" => self.send_changes(),
            "preset_random" => self.preset_random(),
            "preset_import" => self.preset_import(s(1), &s(2).replace("\\n", "\n")),
            "station" => self.station_set(num(1) > 0.5, s(2), s(3), num(4)),
            "mic_play" => self.mic_play_now(num(1) > 0.5, if num(2) >= 1.0 { Some(num(2) as usize - 1) } else { None }),
            "news_play" => self.news_play_now(),
            "tape" => self.tape_op(s(1), num(2)),
            "tape_loaded" => self.tape_loaded(num(1) as u32, num(2)),
            "clips" => {
                let list: Vec<f64> = a[2..].iter().filter_map(|x| x.parse::<f64>().ok()).collect();
                if s(1) == "mic" {
                    self.mic_clips = list;
                } else if s(1) == "news_alt" {
                    self.news_alt = list;
                } else {
                    self.news_clips = list;
                }
            }
            "unlock" => self.cal_unlock(num(1) > 0.5),
            "tone" => self.cal_tone(s(1), num(2), num(3), num(4) > 0.5, num(5)),
            "cal_set" => self.cal_set(s(1), num(2)),
            "cal_bal" => self.cal_bal(num(1)),
            "cal_stop" => self.cal_stop(),
            "clock" => self.seq.offset = num(1),
            // The visualizer asks for the score (VISUALIZER_SPEC.md, 11).
            "viz_get" => self.viz_get(),
            _ => {}
        }
        self.send_preset();
        self.send_station();
        self.send_engine();
        self.send_tape();
        self.flush_desk();
        self.viz_clock();
    }

}

/// One dial of "Totally random" (`r` and `r2` are 0 to 1; `base` is where
/// the saved tuning has it). The same in `engine/desk.scd` (`dealDial`).
/// What makes a mix a mix stays near `base`, and everything that gives
/// the music its character is thrown across its whole range:
/// - Kept: the switches of the machine itself (the conductor, the hand,
///   the outside sound, the lean), the trims, the glue, the tape's and the
///   room's strips, the levels of the recordings and the headlines, every
///   "sends before the fader", and the bass strips' high-pass.
/// - Faders: within 5 dB under and 3 over (returns 6 and 4).
/// - High-pass of the other strips: from half an octave under to an
///   octave and a half over.
/// - Sends: half are shut, the rest between -30 and -6 dB. The bass
///   strips' are shut four times in five and quieter. A return into
///   another return is shut seven times in ten and quiet; into itself, kept.
/// - Experiments that rest at 0 (`x_`): shut 45 times in 100, so that each
///   deal is a different handful of them, else from 15% up. Switches are
///   on three times in ten.
/// - The rest: anywhere in its range, by ratio where the range is wide.
pub fn deal_dial(key: &str, lo: f64, hi: f64, base: f64, r: f64, r2: f64) -> f64 {
    let (strip, what) = key.split_once('.').unwrap_or(("", key));
    let low = ["bass", "growl", "mid", "kick"].contains(&strip);
    let fx = FX.contains(&strip);
    let v = if ["band_hand", "cond_auto", "mic_on", "news_on", "lean_on", "feel_short", "feel_gap", "band_trim", "tape_trim", "tape_bpm", "bus_makeup", "dub_throw_db", "echo.run_fb", "x_tempo_pin"].contains(&key)
        || key.starts_with("glue_")
        || key.starts_with("room")
        || ["tape", "tdrums", "tbass", "tvocals", "tother"].contains(&strip)
        || what == "pre"
        || (["mic", "news"].contains(&strip) && (what == "fader" || what == "hpf"))
        || (low && what == "hpf")
    {
        base
    } else if what == "fader" {
        if fx { base + (r * 10.0) - 6.0 } else { base + (r * 8.0) - 5.0 }
    } else if what == "hpf" {
        base * 2f64.powf((r * 2.0) - 0.5)
    } else if what.starts_with("send_") {
        if fx {
            if what[5..] == *strip { base } else if r < 0.7 { -60.0 } else { -40.0 + (r2 * 16.0) }
        } else if low {
            if r < 0.8 { -60.0 } else { -36.0 + (r2 * 18.0) }
        } else if r < 0.5 {
            -60.0
        } else {
            -30.0 + (r2 * 24.0)
        }
    } else if key == "echo.fb" {
        0.25 + (r * 0.6)
    } else if key == "echo.time" {
        0.08 * (0.7f64 / 0.08).powf(r)
    } else if key == "echo.shift_hz" {
        if r < 0.7 { 0.0 } else { ((r2 * 2.0) - 1.0) * 25.0 }
    } else if key == "bus_drive" {
        2.0 + (r * 10.0)
    } else if key.starts_with("feel_bass_") {
        0.0
    } else if key == "feel_bass" {
        (r * 21.0).floor()
    } else if key.starts_with("cond_") {
        (r - 0.5) * 0.7
    } else if ["x_bass_kind", "x_chorus_kind", "x_arp_rate", "x_arp_span"].contains(&key) {
        (r * 3.0).floor() * 0.5
    } else if key == "x_ring_tune" {
        if r < 0.5 { 0.25 } else { 0.75 }
    } else if key == "x_arp_shape" {
        (r * 4.0).floor() * 0.3
    } else if ["x_four_floor", "x_house_bpm", "x_dancehall", "x_mono_bass", "x_tight_drops", "x_causal", "x_news_drops", "x_break_double", "x_rave", "x_break_set", "x_grime_ab"].contains(&key) {
        if r < 0.3 { 1.0 } else { 0.0 }
    } else if (key.starts_with("x_") || key == "echo.head2" || key == "duck_db") && base <= lo {
        if r < 0.45 { lo } else { lo + ((0.15 + (0.85 * r2)) * (hi - lo)) }
    } else if lo > 0.0 && hi / lo >= 8.0 {
        lo * (hi / lo).powf(r)
    } else {
        lo + (r * (hi - lo))
    };
    clip(v, lo, hi)
}
