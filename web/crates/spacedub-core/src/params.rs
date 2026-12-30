//! The desk's parameter table: every control has a name like `echo.time`
//! or `bass.fader`, a range and a default, as in `engine/desk.scd`. The
//! order is the order the SuperCollider engine adds them in.

use crate::events::{ctl, strip_names, BAND, FX, NSTRIP, S_ECHO};
use std::collections::{BTreeMap, HashMap};

/// A tuning: parameter name -> value. What a preset file holds.
pub type Tuning = BTreeMap<String, f64>;

/// How a dial's value becomes an engine control's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Conv {
    Lin,
    /// dB to amplitude; -60 and below is off.
    DbOff,
    Db,
    Round,
    /// 1 / v (a ratio to a slope).
    Inv,
    /// The phaser's feedback: 1 is a loop gain of 0.7.
    Mul07,
    /// The room's crackle: off at the bottom of its range.
    Crackle,
}

/// What happens when a parameter is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Func {
    None,
    /// One engine control.
    Ctl(usize, Conv),
    /// The same control on every strip.
    AllStrips(usize, Conv),
    /// On a few strips.
    Strips(&'static [usize], usize, Conv),
    /// The duck's depth on the three bass strips.
    Duck,
    /// The same on the effects' returns and the room tone.
    SpaceDuck,
    /// The same on the chord strips (`x_pump`).
    Pump,
    /// The cloud is frozen while the conductor or a hand says so.
    Freeze,
    /// The glue compressor's switch (off while a calibration tone plays).
    GlueOn,
    /// The conductor writes its script again.
    Regen,
    CondAuto,
    /// "Play one now": a visitor comes in at the next bar line.
    Visit(u8),
    VisitHorn,
    /// "Build & drop now": a build from the next bar line.
    BuildNow,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub key: String,
    pub lo: f64,
    pub hi: f64,
    pub def: f64,
    pub save: bool,
    pub func: Func,
}

pub struct Desk {
    pub params: Vec<Param>,
    pub index: HashMap<String, usize>,
    pub values: Vec<f64>,
    pub momentary: Vec<usize>,
}

/// What kind of dial each one is (2026-12-29), for the pages' marking and
/// for the conductor, which wanders only on dials of sound. The
/// timetable's deal another riddim, so the music jumps; the riddim's write
/// what is played, so the pattern changes under the listener; every other
/// dial is sound, or what the conductor does with it. The same two lists
/// are in `engine/desk.scd` (`kindTime`, `kindRiddim`).
pub const KIND_TIME: [&str; 6] = ["feel_slow", "x_fast", "x_tempo_pin", "x_house_bpm", "feel_short", "feel_gap"];
pub const KIND_RIDDIM: [&str; 46] = [
    "feel_sparse", "feel_restless", "feel_melodic", "feel_bass", "x_phrygian", "x_major", "x_offbeat",
    "x_phrase4", "x_poly", "x_subject", "x_four_floor", "x_dancehall", "x_steppers", "x_grime_ab",
    "x_triplets", "x_octave", "x_b2_bass", "x_voicing", "x_ext9", "x_house_chords", "x_riff_busy", "x_rave",
    "x_seq", "x_pad", "x_arp", "x_arp_rate", "x_arp_shape", "x_arp_span", "x_ghosts", "x_pocket",
    "x_shuffle", "x_drive_hat", "x_shaker", "x_congas", "x_machine_perc", "x_beatless", "x_stutter",
    "x_micro", "x_break", "x_break_kind", "x_break_chop", "x_break_double", "x_break_set", "x_break_swing",
    "x_vox", "x_lead_feel",
];
/// 2 for a dial of the timetable, 1 for one of the riddim, 0 for sound.
pub fn dial_kind(key: &str) -> u8 {
    if KIND_TIME.contains(&key) {
        2
    } else if KIND_RIDDIM.contains(&key) {
        1
    } else {
        0
    }
}

/// Below -60 dB a level is off.
pub fn db_off(db: f64) -> f64 {
    if db <= -59.9 {
        0.0
    } else {
        crate::prng::dbamp(db)
    }
}

impl Desk {
    pub fn get(&self, key: &str) -> f64 {
        self.values[self.index[key]]
    }
    pub fn try_get(&self, key: &str) -> Option<f64> {
        self.index.get(key).map(|i| self.values[*i])
    }
    pub fn id(&self, key: &str) -> usize {
        self.index[key]
    }

    /// The whole table at its built-in defaults.
    pub fn new() -> Desk {
        let mut d = Desk { params: Vec::new(), index: HashMap::new(), values: Vec::new(), momentary: Vec::new() };
        let names = strip_names();
        // Where the outside strips and the visitors start.
        let own = |n: &str, what: &str| -> Option<f64> {
            let t: &[(&str, f64)] = match n {
                "mic" => &[("fader", -32.0), ("hpf", 200.0), ("pre", 1.0), ("echo", -16.0), ("chamber", -20.0)],
                "news" => &[("fader", -12.0), ("hpf", 180.0), ("echo", -10.0), ("chamber", -14.0)],
                "melodica" => &[("fader", -9.0), ("hpf", 250.0), ("echo", -8.0), ("chamber", -12.0)],
                "perc" => &[("fader", -4.0), ("hpf", 150.0), ("spring", -14.0), ("chamber", -18.0)],
                "sigh" => &[("fader", -12.0), ("hpf", 200.0), ("chamber", -6.0), ("echo", -14.0)],
                "siren" => &[("fader", -16.0), ("hpf", 300.0), ("echo", -4.0), ("spring", -14.0)],
                "horn" => &[("fader", -8.0), ("hpf", 140.0), ("echo", -12.0), ("chamber", -12.0)],
                "drone" => &[("fader", -14.0), ("hpf", 180.0), ("chamber", -6.0), ("echo", -16.0)],
                _ => &[],
            };
            t.iter().find(|(k, _)| *k == what).map(|(_, v)| *v)
        };
        for (i, n) in names.iter().enumerate() {
            let is_ret = FX.contains(n);
            let k = |name: &str| format!("{}.{}", n, name);
            let fad = match *n {
                "echo" => 3.0,
                "spring" => -2.0,
                "chamber" => 0.0,
                _ => own(n, "fader").unwrap_or(0.0),
            };
            d.add(&k("fader"), -60.0, if is_ret { 12.0 } else { 6.0 }, fad, Func::Ctl(ctl::strip(i, ctl::S_FADER), Conv::DbOff), true);
            d.add(&k("mute"), 0.0, 1.0, 0.0, Func::Ctl(ctl::strip(i, ctl::S_MUTE), Conv::Round), false);
            d.add(&k("hpf"), 20.0, 4000.0, if is_ret { 150.0 } else { own(n, "hpf").unwrap_or(20.0) }, Func::Ctl(ctl::strip(i, ctl::S_HPF), Conv::Lin), true);
            d.add(&k("pre"), 0.0, 1.0, own(n, "pre").unwrap_or(0.0), Func::Ctl(ctl::strip(i, ctl::S_PRE), Conv::Round), true);
            for (j, f) in FX.iter().enumerate() {
                d.add(&k(&format!("send_{}", f)), -60.0, 6.0, own(n, f).unwrap_or(-60.0), Func::Ctl(ctl::strip(i, ctl::S_SEND + j), Conv::DbOff), true);
                let t = k(&format!("throw_{}", f));
                d.add(&t, 0.0, 1.0, 0.0, Func::Ctl(ctl::strip(i, ctl::S_THROW + j), Conv::Round), false);
                let id = d.index[&t];
                d.momentary.push(id);
            }
            // The conductor's own gain on the dry signal, in dB. (On the
            // effects' returns it is the breath before a drop, `x_drop_gap`.)
            if BAND.contains(n) || is_ret {
                d.add(&k("ride"), -60.0, 0.0, 0.0, Func::Ctl(ctl::strip(i, ctl::S_RIDE), Conv::DbOff), false);
            }
        }
        // The kick ducks the bass by this much, for a quarter of a second.
        d.add("duck_db", 0.0, 6.0, 0.0, Func::Duck, true);
        // And the kick ducks the space: the returns and the room tone.
        d.add("x_space_duck", 0.0, 9.0, 0.0, Func::SpaceDuck, true);
        // And the chords: the pump of a house record's sidechain.
        d.add("x_pump", 0.0, 9.0, 0.0, Func::Pump, true);
        d.add("bass_shelf_db", 0.0, 6.0, 0.0, Func::Ctl(ctl::strip(0, ctl::S_SHELF), Conv::Lin), true);
        d.add("dub_throw_db", -18.0, 6.0, 6.0, Func::AllStrips(ctl::S_THROW_LVL, Conv::Db), true);
        d.add("tape_trim", -24.0, 0.0, -6.0, Func::Ctl(ctl::T_TRIM, Conv::Db), true);
        d.add("tape_bpm", 50.0, 200.0, 145.0, Func::None, true);

        d.add("echo.time", 0.03, 1.5, 0.31, Func::Ctl(ctl::E_TIME, Conv::Lin), true);
        d.add("echo.fb", 0.0, 1.25, 0.55, Func::Ctl(ctl::E_FB, Conv::Lin), true);
        d.add("echo.runaway", 0.0, 1.0, 0.0, Func::Ctl(ctl::E_RUNAWAY, Conv::Round), false);
        let id = d.index["echo.runaway"];
        d.momentary.push(id);
        d.add("echo.run_fb", 1.0, 2.0, 1.5, Func::Ctl(ctl::E_RUN_FB, Conv::Lin), true);
        d.add("echo.lo", 40.0, 1000.0, 220.0, Func::Ctl(ctl::E_LO, Conv::Lin), true);
        d.add("echo.hi", 500.0, 8000.0, 2200.0, Func::Ctl(ctl::E_HI, Conv::Lin), true);
        d.add("echo.drive", 0.0, 18.0, 9.0, Func::Ctl(ctl::E_DRIVE, Conv::Db), true);
        d.add("echo.wow", 0.0, 1.0, 0.3, Func::Ctl(ctl::E_WOW, Conv::Lin), true);
        d.add("echo.flutter", 0.0, 1.0, 0.3, Func::Ctl(ctl::E_FLUTTER, Conv::Lin), true);
        d.add("echo.smear", 0.02, 2.0, 0.4, Func::Ctl(ctl::E_SMEAR, Conv::Lin), true);
        d.add("echo.in_hpf", 20.0, 1000.0, 180.0, Func::Ctl(ctl::E_IN_HPF, Conv::Lin), true);
        d.add("echo.width", 0.0, 1.0, 0.5, Func::Ctl(ctl::E_WIDTH, Conv::Lin), true);
        // The second head: how loud, and where.
        d.add("echo.head2", 0.0, 1.0, 0.0, Func::Ctl(ctl::E_HEAD2, Conv::Lin), true);
        d.add("echo.head2_ratio", 0.5, 2.0, 4.0 / 3.0, Func::Ctl(ctl::E_RATIO2, Conv::Lin), true);
        // The frequency shifter in the loop, in Hertz a repeat.
        d.add("echo.shift_hz", -40.0, 40.0, 0.0, Func::Ctl(ctl::E_SHIFT, Conv::Lin), true);
        // The strip phaser, on three places, and its speed.
        d.add("x_phase_hat", 0.0, 1.0, 0.0, Func::Ctl(ctl::strip(5, ctl::S_PHASER), Conv::Lin), true);
        d.add("x_phase_chords", 0.0, 1.0, 0.0, Func::Strips(&[6, 7, 8], ctl::S_PHASER, Conv::Lin), true);
        d.add("x_phase_echo", 0.0, 1.0, 0.0, Func::Ctl(ctl::strip(S_ECHO, ctl::S_PHASER), Conv::Lin), true);
        d.add("x_phase_rate", 0.03, 2.0, 0.18, Func::AllStrips(ctl::S_PH_RATE, Conv::Lin), true);
        d.add("x_phase_fb", 0.0, 1.0, 0.0, Func::AllStrips(ctl::S_PH_FB, Conv::Mul07), true);

        d.add("spring.decay", 0.3, 8.0, 2.5, Func::Ctl(ctl::SP_DECAY, Conv::Lin), true);
        d.add("spring.bright", 0.0, 1.0, 0.3, Func::Ctl(ctl::SP_BRIGHT, Conv::Lin), true);
        d.add("spring.wobble", 0.0, 1.0, 0.5, Func::Ctl(ctl::SP_WOBBLE, Conv::Lin), true);
        d.add("spring.drive", 0.0, 18.0, 3.0, Func::Ctl(ctl::SP_DRIVE, Conv::Db), true);
        d.add("spring.in_hpf", 20.0, 1000.0, 200.0, Func::Ctl(ctl::SP_IN_HPF, Conv::Lin), true);
        d.add("spring.lpf", 1000.0, 10000.0, 5000.0, Func::Ctl(ctl::SP_LPF, Conv::Lin), true);
        d.add("spring.strike_db", -30.0, 0.0, -6.0, Func::Ctl(ctl::SP_STRIKE_LVL, Conv::Db), true);

        d.add("chamber.time", 0.5, 20.0, 5.0, Func::Ctl(ctl::C_TIME, Conv::Lin), true);
        d.add("chamber.damp", 0.0, 1.0, 0.7, Func::Ctl(ctl::C_DAMP, Conv::Lin), true);
        d.add("chamber.size", 0.5, 5.0, 3.0, Func::Ctl(ctl::C_SIZE, Conv::Lin), true);
        d.add("chamber.predelay", 0.0, 0.2, 0.04, Func::Ctl(ctl::C_PREDELAY, Conv::Lin), true);
        d.add("chamber.in_hpf", 20.0, 1000.0, 250.0, Func::Ctl(ctl::C_IN_HPF, Conv::Lin), true);
        d.add("chamber.lpf", 500.0, 10000.0, 1900.0, Func::Ctl(ctl::C_LPF, Conv::Lin), true);

        // The tunnel on the echo's and the chamber's returns, and the
        // cloud beside the chamber.
        d.add("x_tunnel", 0.0, 1.0, 0.0, Func::Ctl(ctl::TN_MIX, Conv::Lin), true);
        d.add("x_tunnel_tune", 0.0, 1.0, 0.35, Func::Ctl(ctl::TN_TUNE, Conv::Lin), true);
        d.add("x_cloud", 0.0, 1.0, 0.0, Func::Ctl(ctl::CL_LEVEL, Conv::Lin), true);
        d.add("x_cloud_pitch", 0.0, 1.0, 0.5, Func::Ctl(ctl::CL_PITCH, Conv::Lin), true);
        d.add("cloud.freeze", 0.0, 1.0, 0.0, Func::Freeze, false);
        d.add("cloud_freeze_now", 0.0, 1.0, 0.0, Func::Freeze, false);
        // The conductor's too: what the cloud holds, moved by so many
        // semitones (the held chord that leads a key change). Not saved.
        d.add("cloud.shift", -7.0, 7.0, 0.0, Func::Ctl(ctl::CL_SHIFT, Conv::Lin), false);
        d.add("x_rumble", 0.0, 1.0, 0.0, Func::Ctl(ctl::RM_MIX, Conv::Lin), true);
        // The chorus on the chord strips, and which of its three kinds.
        d.add("x_chorus", 0.0, 1.0, 0.0, Func::Ctl(ctl::CH_MIX, Conv::Lin), true);
        d.add("x_chorus_kind", 0.0, 1.0, 0.0, Func::Ctl(ctl::CH_KIND, Conv::Lin), true);
        // The gated room on the snare's strip.
        d.add("x_gate", 0.0, 1.0, 0.0, Func::Ctl(ctl::GT_MIX, Conv::Lin), true);
        // The drum bus: one drive and one compressor over the drum strips.
        d.add("x_drum_squash", 0.0, 1.0, 0.0, Func::Ctl(ctl::DB_SQUASH, Conv::Lin), true);
        d.add("x_drum_drive", 0.0, 1.0, 0.0, Func::Ctl(ctl::DB_DRIVE, Conv::Lin), true);
        d.add("x_drum_snap", 0.0, 1.0, 0.3, Func::Ctl(ctl::DB_SNAP, Conv::Lin), true);
        // The melodica mellowed: a rounder, darker, quieter reed.
        d.add("x_melodica_mellow", 0.0, 1.0, 0.0, Func::Ctl(ctl::ML_MELLOW, Conv::Lin), true);
        // The next-generation sounds (NEXT_GEN_SOUNDS.md): the desk's
        // dials, read by the band as a note starts. `x_lead_feel` is the
        // sequencer's (see `lead_phrase`).
        d.add("x_warm_crunch", 0.0, 1.0, 0.0, Func::Ctl(ctl::NG_WARM, Conv::Lin), true);
        d.add("x_lead_voice", 0.0, 1.0, 0.0, Func::Ctl(ctl::NG_LEAD, Conv::Lin), true);
        d.add("x_organic_vox", 0.0, 1.0, 0.0, Func::Ctl(ctl::NG_VOX, Conv::Lin), true);
        d.add("x_organic_keys", 0.0, 1.0, 0.0, Func::Ctl(ctl::NG_KEYS, Conv::Lin), true);
        d.add("x_organic_drums", 0.0, 1.0, 0.0, Func::Ctl(ctl::NG_DRUMS, Conv::Lin), true);
        d.add("x_lead_feel", 0.0, 1.0, 0.0, Func::None, true);
        // The ring modulator on the echo's return, and its sine's pitch.
        d.add("x_ring", 0.0, 1.0, 0.0, Func::Ctl(ctl::RG_MIX, Conv::Lin), true);
        d.add("x_ring_tune", 0.0, 1.0, 0.0, Func::Ctl(ctl::RG_TUNE, Conv::Lin), true);

        d.add("bus_sweep", 20.0, 4000.0, 20.0, Func::Ctl(ctl::D_SWEEP, Conv::Lin), false);
        d.add("bus_drive", 0.0, 18.0, 6.0, Func::Ctl(ctl::D_DRIVE, Conv::Db), true);
        d.add("bus_makeup", 0.0, 6.0, 0.0, Func::Ctl(ctl::D_MAKEUP, Conv::Db), true);
        // The preamp ahead of the bus drive, pushed.
        d.add("x_console", 0.0, 1.0, 0.0, Func::Ctl(ctl::D_CONSOLE, Conv::Lin), true);

        d.add("glue_on", 0.0, 1.0, 1.0, Func::GlueOn, true);
        d.add("glue_thresh", -30.0, 0.0, -12.0, Func::Ctl(ctl::M_GLUE_THRESH, Conv::Db), true);
        d.add("glue_ratio", 1.0, 6.0, 2.0, Func::Ctl(ctl::M_GLUE_SLOPE, Conv::Inv), true);
        d.add("glue_makeup", 0.0, 9.0, 2.0, Func::Ctl(ctl::M_GLUE_MAKEUP, Conv::Db), true);
        d.add("glue_sc_hpf", 0.0, 1.0, 0.0, Func::Ctl(ctl::M_GLUE_SC_HPF, Conv::Round), true);

        d.add("x_varispeed", 0.0, 1.0, 0.45, Func::None, true);
        d.add("x_reverse", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_news_pulse", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_news_vary", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_news_formant", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_news_smear", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_news_carrier", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_news_freeze", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_news_ensemble", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_news_voices", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_mic_vary", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_mic_stretch", 0.0, 1.0, 0.0, Func::None, true);
        d.add("mic_on", 0.0, 1.0, 1.0, Func::None, true);
        d.add("news_on", 0.0, 1.0, 1.0, Func::None, true);
        d.add("room_on", 0.0, 1.0, 0.0, Func::Ctl(ctl::R_ON, Conv::Round), false);
        d.add("room_hum", -80.0, -30.0, -48.0, Func::Ctl(ctl::R_HUM, Conv::Db), true);
        d.add("room_air", -80.0, -30.0, -40.0, Func::Ctl(ctl::R_AIR, Conv::Db), true);
        d.add("room_hiss", -80.0, -30.0, -70.0, Func::Ctl(ctl::R_HISS, Conv::Db), true);
        d.add("room_crackle", -80.0, 0.0, -80.0, Func::Ctl(ctl::R_CRACKLE, Conv::Crackle), true);

        // ---- the clock's (clock.scd) -----------------------------------
        let fd = crate::music::riddim::Feel::default();
        d.add("band_hand", 0.0, 1.0, 0.0, Func::None, true);
        d.add("feel_slow", 0.0, 1.0, fd.slow, Func::None, true);
        d.add("feel_sparse", 0.0, 1.0, fd.sparse, Func::None, true);
        d.add("feel_melodic", 0.0, 1.0, 1.0 - fd.static_, Func::None, true);
        d.add("feel_bass", 0.0, 20.0, 0.0, Func::None, true);
        d.add("feel_restless", 0.0, 1.0, fd.restless, Func::None, true);
        d.add("feel_wander", 0.0, 1.0, 0.7, Func::None, true);
        d.add("bass_presence", 0.0, 1.0, 0.7, Func::None, true);
        d.add("feel_deep", 0.0, 1.0, 0.65, Func::None, true);
        d.add("feel_crunch", 0.0, 1.0, 0.5, Func::None, true);
        // Synth: the voices' `organic` is 1 less this dial.
        d.add("feel_synth", 0.0, 1.0, 1.0 - 0.7, Func::None, true);
        d.add("x_phrygian", 0.0, 1.0, fd.phrygian, Func::None, true);
        d.add("x_offbeat", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_phrase4", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_poly", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_persona", 0.0, 1.0, 2.0 / 3.0, Func::None, true);
        d.add("x_drift", 0.0, 1.0, 0.7, Func::None, true);
        d.add("x_phaser", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_mono_bass", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_four_floor", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_fast", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_dancehall", 0.0, 1.0, 0.0, Func::None, true);
        d.add("feel_short", 0.0, 1.0, 1.0, Func::None, true);
        // Gap between tracks (riddim.rs, conductor.rs): as it was at 1.
        d.add("feel_gap", 0.0, 1.0, 0.4, Func::None, true);
        d.add("x_subject", 0.0, 1.0, 0.0, Func::None, true);
        // Grime in eight-bar A and B (`music/riddim.rs`): off at 0.
        d.add("x_grime_ab", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_house_bpm", 0.0, 1.0, 0.0, Func::None, true);
        // The frame's tempo, pinned (riddim.rs): off under 60.
        d.add("x_tempo_pin", 0.0, 180.0, 0.0, Func::None, true);
        // Major keys (riddim.rs): the odds a riddim is major. Off at 0.
        d.add("x_major", 0.0, 1.0, 0.0, Func::None, true);
        // Steppers (riddim.rs): the odds a riddim has four kicks to the
        // bar. Off at 0.
        d.add("x_steppers", 0.0, 1.0, 0.0, Func::None, true);
        d.add("lean_on", 0.0, 1.0, 1.0, Func::None, true);
        d.add("lean_warm", -1.0, 1.0, -1.0, Func::None, false);
        d.add("lean_light", -1.0, 1.0, -1.0, Func::None, false);

        // ---- the sequencer's (seq.scd) ---------------------------------
        d.add("band_trim", -24.0, 0.0, -8.0, Func::Ctl(ctl::BAND_TRIM, Conv::Db), true);
        for k in ["x_voicing", "x_ghosts", "x_octave", "x_tail"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        d.add("x_kick_ver", 0.0, 1.0, 0.0, Func::None, true);
        // The contemporary batch's: see `play_step`.
        for k in ["x_chord_fm", "x_micro", "x_fold", "x_stutter", "x_ext9", "x_b2_bass", "x_drive_hat", "x_seq", "x_squelch", "x_triplets", "x_pocket"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        // House: see `play_step`.
        for k in ["x_shuffle", "x_kick_punch", "x_clap", "x_shaker", "x_congas", "x_house_chords", "x_riff_busy", "x_piano", "x_bass_layer", "x_bass_kind", "x_riser", "x_vox"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        // Lighter clap (seq.rs): off at 0.
        d.add("x_clap_ease", 0.0, 1.0, 0.0, Func::None, true);
        // Builds and drops: see `play_step`. (The other three are the
        // conductor's.)
        for k in ["x_snare_build", "x_pitch_riser", "x_drop_impact"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        // The break ("Jungle and drum and bass" in spec.md): see `play_step`.
        for k in ["x_break", "x_break_double", "x_break_kind", "x_break_chop", "x_break_swing", "x_break_grit", "x_break_squash"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        d.add("x_break_pitch", -12.0, 12.0, 0.0, Func::None, true);
        d.add("x_reese_move", 0.0, 1.0, 0.0, Func::None, true);
        // The pad and the rave stabs: see `play_step`.
        d.add("x_pad", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_rave", 0.0, 1.0, 0.0, Func::None, true);
        // The supersaw and the arpeggiator: see `play_step`.
        for k in ["x_super", "x_arp", "x_arp_rate", "x_arp_shape", "x_arp_span"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        // Machine drums, machine percussion and the second set of breaks:
        // see `play_step`. (The gated room's dial is the desk's.)
        for k in ["x_kit", "x_machine_perc", "x_break_set"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        // The 808 and the second kind of bass layer: see `play_step`.
        for k in ["x_808", "x_bass_alt"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        // More bass: the wobble's figure and its FM answer, and the
        // square articulated: see `play_step`.
        for k in ["x_wobble", "x_wobble_fm", "x_square_art"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        // Beatless, slowing into the wash and the tempo lift: see
        // `beatless_at` and `warp_for` in seq.rs.
        for k in ["x_beatless", "x_rit", "x_lift"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        d.add("visit_horn", 0.0, 1.0, 0.0, Func::VisitHorn, false);
        for (k, v) in [("visit_melodica", 9u8), ("visit_perc", 10), ("visit_sigh", 11), ("visit_siren", 12), ("visit_drone", 14)] {
            d.add(k, 0.0, 1.0, 0.0, Func::Visit(v), false);
        }

        // ---- the conductor's (conductor.scd) ---------------------------
        d.add("cond_auto", 0.0, 1.0, 1.0, Func::CondAuto, true);
        d.add("cond_density", -0.5, 0.5, 0.0, Func::Regen, true);
        d.add("cond_wetness", -0.5, 0.5, 0.0, Func::Regen, true);
        d.add("cond_tension", -0.5, 0.5, 0.0, Func::Regen, true);
        d.add("x_bass_throw", 0.0, 0.5, 0.14, Func::Regen, true);
        for k in ["x_kick_throw", "x_strip_sweep", "x_recede", "x_causal", "x_news_drops"] {
            d.add(k, 0.0, 1.0, 0.0, Func::Regen, true);
        }
        d.add("x_fx_colour", 0.0, 1.0, 0.0, Func::None, true);
        // Between tracks (music/lean.rs): off at 0.
        d.add("x_between", 0.0, 1.0, 0.0, Func::None, true);
        for k in ["x_melodica", "x_perc", "x_sigh", "x_siren", "x_brake", "x_versions", "x_horn", "x_freeze", "x_drone", "x_aux_catch", "x_mc", "x_mic_more", "x_tight_drops"] {
            d.add(k, 0.0, 1.0, 0.0, Func::Regen, true);
        }
        // The MC's fast cadence by itself (it was the dembow's alone).
        d.add("x_mc_fast", 0.0, 1.0, 0.0, Func::Regen, true);
        // Builds and drops: how often the floor is taken away for a
        // breakdown, how far the filters and the room open through a build,
        // how long the breath before the drop is, and "Build & drop now".
        d.add("x_breakdown", 0.0, 1.0, 0.0, Func::Regen, true);
        d.add("x_build_filter", 0.0, 1.0, 0.0, Func::None, true);
        d.add("x_drop_gap", 0.0, 1.0, 0.0, Func::None, true);
        // The dub hand on the builds: the breath keeps its echo, the last
        // beat is thrown into it, the crash goes and the spring is struck.
        d.add("x_dub_build", 0.0, 1.0, 0.0, Func::None, true);
        // The rewind: the tape brake over a build's last bar and its breath.
        d.add("x_rewind", 0.0, 1.0, 0.0, Func::None, true);
        // Story (`STORY_PLAN.md`): one main drop a track, and what points
        // at it. The five that write the script deal it again.
        for k in ["x_once", "x_drop_trip", "x_saved"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        for k in ["x_switch", "x_intro", "x_arc", "x_outro", "x_motif"] {
            d.add(k, 0.0, 1.0, 0.0, Func::Regen, true);
        }
        // Key change (`key_of` in conductor.rs): how many drops the band
        // comes back from in another key, and which move.
        for k in ["x_key", "x_key_move"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        // The desk decides (`key_walk`, `story_of`): the share of the tape
        // brakes the band follows down in key, of the key changes a held
        // chord leads, and of the dub drops the bass comes back from on the
        // echo's rhythm. And half-time drops.
        for k in ["x_brake_key", "x_hold_key", "x_echo_bass", "x_half_drop"] {
            d.add(k, 0.0, 1.0, 0.0, Func::None, true);
        }
        d.add("build_now", 0.0, 1.0, 0.0, Func::BuildNow, false);
        for k in ["lean_density", "lean_wetness", "lean_tension"] {
            d.add(k, -0.25, 0.25, 0.0, Func::None, false);
        }
        debug_assert_eq!(names.len(), NSTRIP);
        d
    }

    fn add(&mut self, key: &str, lo: f64, hi: f64, def: f64, func: Func, save: bool) {
        self.index.insert(key.to_string(), self.params.len());
        self.params.push(Param { key: key.to_string(), lo, hi, def, save, func });
        self.values.push(def);
    }
}

impl Default for Desk {
    fn default() -> Self {
        Desk::new()
    }
}

/// A preset file: `name: value` lines, with comments.
pub fn parse_tuning(text: &str) -> Tuning {
    let mut out = Tuning::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.rsplit_once(':') {
            if let Ok(x) = v.trim().parse::<f64>() {
                if x.is_finite() {
                    out.insert(k.trim().trim_matches('"').trim_matches('\'').to_string(), x);
                }
            }
        }
    }
    // Two dials were turned over on 2026-12-28 ("Less synth" became Synth,
    // "Less melodic" became Melodic): a file from before names the old ones.
    for (old, new) in [("feel_organic", "feel_synth"), ("feel_static", "feel_melodic")] {
        if let Some(v) = out.remove(old) {
            out.entry(new.to_string()).or_insert(crate::prng::feel_flip(v));
        }
    }
    out
}

/// A tuning as the engine writes it: sorted, to four places.
pub fn write_tuning(t: &Tuning, head: &str) -> String {
    let mut s = String::from(head);
    for (k, v) in t {
        let r = crate::prng::round_to(*v, 0.0001);
        s.push_str(&format!("{}: {}\n", k, yaml_num(r)));
    }
    s
}
fn yaml_num(x: f64) -> String {
    // Four places at most, and a float always.
    let s = format!("{:.4}", x);
    let s = s.trim_end_matches('0');
    if s.ends_with('.') {
        format!("{}0", s)
    } else {
        s.to_string()
    }
}

/// A name is lower-case letters, digits, spaces, - and _, at most 24 of
/// them.
pub fn clean_name(n: &str) -> String {
    let s: String = n.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric() || "-_ ".contains(*c)).take(24).collect();
    s.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file from before the two dials were turned over is read as the
    /// new ones, and a file that names both keeps the new.
    #[test]
    fn old_dial_names_are_turned_over() {
        let t = parse_tuning("feel_organic: 0.85\nfeel_static: 0.293\nfeel_slow: 0.4\n");
        assert_eq!(t.get("feel_synth"), Some(&0.15));
        assert_eq!(t.get("feel_melodic"), Some(&0.707));
        assert!(!t.contains_key("feel_organic") && !t.contains_key("feel_static"));
        let t = parse_tuning("feel_organic: 0.85\nfeel_synth: 0.6\n");
        assert_eq!(t.get("feel_synth"), Some(&0.6));
        // And back again it is the number the preset had.
        assert_eq!(crate::prng::feel_flip(0.707), 0.293);
    }
}
