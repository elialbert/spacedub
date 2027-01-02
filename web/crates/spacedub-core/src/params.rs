//! The desk's parameter table: every control has a name like `echo.time`
//! or `bass.fader`, a range and a default. The numbers are in
//! `config/dials.tsv`, which `engine/desk.scd` reads too; what a dial
//! does when it moves is here. The order is the order the SuperCollider
//! engine adds them in.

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

/// One line of `config/dials.tsv`: a dial's range and resting value, and
/// what kind it is. That file is the one place these are written; the
/// SuperCollider engine reads it too.
#[derive(Clone, Debug)]
pub struct Dial {
    pub key: &'static str,
    pub lo: f64,
    pub hi: f64,
    pub def: f64,
    /// Kept in a preset and across a restart.
    pub save: bool,
    /// 2 for a dial of the timetable, 1 for one of the riddim, 0 for sound.
    pub kind: u8,
    /// A switch or a choice: the station takes one side or the other.
    pub snap: bool,
}

const DIALS_TSV: &str = include_str!("../../../../config/dials.tsv");

fn table() -> &'static (Vec<Dial>, HashMap<&'static str, usize>) {
    static T: std::sync::OnceLock<(Vec<Dial>, HashMap<&'static str, usize>)> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut v = Vec::new();
        for line in DIALS_TSV.lines() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            assert!(f.len() == 5, "config/dials.tsv: five fields a line, tabs between: {:?}", line);
            let num = |i: usize| -> f64 { f[i].trim().parse().unwrap_or_else(|_| panic!("config/dials.tsv: {:?} is not a number, in {:?}", f[i], line)) };
            let mut d = Dial { key: f[0].trim(), lo: num(1), hi: num(2), def: num(3), save: true, kind: 0, snap: false };
            for flag in f[4].trim().split(',') {
                match flag {
                    "-" => {}
                    "nosave" => d.save = false,
                    "riddim" => d.kind = 1,
                    "time" => d.kind = 2,
                    "snap" => d.snap = true,
                    _ => panic!("config/dials.tsv: {:?} is not a kind of dial, in {:?}", flag, line),
                }
            }
            assert!(d.lo <= d.def && d.def <= d.hi, "config/dials.tsv: {} rests outside its range", d.key);
            v.push(d);
        }
        let ix: HashMap<&'static str, usize> = v.iter().enumerate().map(|(i, d)| (d.key, i)).collect();
        assert!(ix.len() == v.len(), "config/dials.tsv names a dial twice");
        (v, ix)
    })
}

/// The table, in the file's order.
pub fn dials() -> &'static [Dial] {
    &table().0
}
pub fn dial(key: &str) -> Option<&'static Dial> {
    let t = table();
    t.1.get(key).map(|i| &t.0[*i])
}

/// What kind of dial each one is (2026-12-29), for the pages' marking and
/// for the conductor, which wanders only on dials of sound. The
/// timetable's deal another riddim, so the music jumps; the riddim's write
/// what is played, so the pattern changes under the listener; every other
/// dial is sound, or what the conductor does with it. 2 for a dial of the
/// timetable, 1 for one of the riddim, 0 for sound.
pub fn dial_kind(key: &str) -> u8 {
    dial(key).map_or(0, |d| d.kind)
}
/// The station takes one side or the other of these, and of every
/// strip's "sends before the fader".
pub fn dial_snaps(key: &str) -> bool {
    dial(key).is_some_and(|d| d.snap) || key.ends_with(".pre")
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
        d.dial("duck_db", Func::Duck);
        // And the kick ducks the space: the returns and the room tone.
        d.dial("x_space_duck", Func::SpaceDuck);
        // And the chords: the pump of a house record's sidechain.
        d.dial("x_pump", Func::Pump);
        d.dial("bass_shelf_db", Func::Ctl(ctl::strip(0, ctl::S_SHELF), Conv::Lin));
        d.dial("dub_throw_db", Func::AllStrips(ctl::S_THROW_LVL, Conv::Db));
        d.dial("tape_trim", Func::Ctl(ctl::T_TRIM, Conv::Db));
        d.dial("tape_bpm", Func::None);

        d.dial("echo.time", Func::Ctl(ctl::E_TIME, Conv::Lin));
        d.dial("echo.fb", Func::Ctl(ctl::E_FB, Conv::Lin));
        d.dial("echo.runaway", Func::Ctl(ctl::E_RUNAWAY, Conv::Round));
        let id = d.index["echo.runaway"];
        d.momentary.push(id);
        d.dial("echo.run_fb", Func::Ctl(ctl::E_RUN_FB, Conv::Lin));
        d.dial("echo.lo", Func::Ctl(ctl::E_LO, Conv::Lin));
        d.dial("echo.hi", Func::Ctl(ctl::E_HI, Conv::Lin));
        d.dial("echo.drive", Func::Ctl(ctl::E_DRIVE, Conv::Db));
        d.dial("echo.wow", Func::Ctl(ctl::E_WOW, Conv::Lin));
        d.dial("echo.flutter", Func::Ctl(ctl::E_FLUTTER, Conv::Lin));
        d.dial("echo.smear", Func::Ctl(ctl::E_SMEAR, Conv::Lin));
        d.dial("echo.in_hpf", Func::Ctl(ctl::E_IN_HPF, Conv::Lin));
        d.dial("echo.width", Func::Ctl(ctl::E_WIDTH, Conv::Lin));
        // The second head: how loud, and where.
        d.dial("echo.head2", Func::Ctl(ctl::E_HEAD2, Conv::Lin));
        d.dial("echo.head2_ratio", Func::Ctl(ctl::E_RATIO2, Conv::Lin));
        // The frequency shifter in the loop, in Hertz a repeat.
        d.dial("echo.shift_hz", Func::Ctl(ctl::E_SHIFT, Conv::Lin));
        // The strip phaser, on three places, and its speed.
        d.dial("x_phase_hat", Func::Ctl(ctl::strip(5, ctl::S_PHASER), Conv::Lin));
        d.dial("x_phase_chords", Func::Strips(&[6, 7, 8], ctl::S_PHASER, Conv::Lin));
        d.dial("x_phase_echo", Func::Ctl(ctl::strip(S_ECHO, ctl::S_PHASER), Conv::Lin));
        d.dial("x_phase_rate", Func::AllStrips(ctl::S_PH_RATE, Conv::Lin));
        d.dial("x_phase_fb", Func::AllStrips(ctl::S_PH_FB, Conv::Mul07));

        d.dial("spring.decay", Func::Ctl(ctl::SP_DECAY, Conv::Lin));
        d.dial("spring.bright", Func::Ctl(ctl::SP_BRIGHT, Conv::Lin));
        d.dial("spring.wobble", Func::Ctl(ctl::SP_WOBBLE, Conv::Lin));
        d.dial("spring.drive", Func::Ctl(ctl::SP_DRIVE, Conv::Db));
        d.dial("spring.in_hpf", Func::Ctl(ctl::SP_IN_HPF, Conv::Lin));
        d.dial("spring.lpf", Func::Ctl(ctl::SP_LPF, Conv::Lin));
        d.dial("spring.strike_db", Func::Ctl(ctl::SP_STRIKE_LVL, Conv::Db));

        d.dial("chamber.time", Func::Ctl(ctl::C_TIME, Conv::Lin));
        d.dial("chamber.damp", Func::Ctl(ctl::C_DAMP, Conv::Lin));
        d.dial("chamber.size", Func::Ctl(ctl::C_SIZE, Conv::Lin));
        d.dial("chamber.predelay", Func::Ctl(ctl::C_PREDELAY, Conv::Lin));
        d.dial("chamber.in_hpf", Func::Ctl(ctl::C_IN_HPF, Conv::Lin));
        d.dial("chamber.lpf", Func::Ctl(ctl::C_LPF, Conv::Lin));

        // The tunnel on the echo's and the chamber's returns, and the
        // cloud beside the chamber.
        d.dial("x_tunnel", Func::Ctl(ctl::TN_MIX, Conv::Lin));
        d.dial("x_tunnel_tune", Func::Ctl(ctl::TN_TUNE, Conv::Lin));
        d.dial("x_cloud", Func::Ctl(ctl::CL_LEVEL, Conv::Lin));
        d.dial("x_cloud_pitch", Func::Ctl(ctl::CL_PITCH, Conv::Lin));
        d.dial("cloud.freeze", Func::Freeze);
        d.dial("cloud_freeze_now", Func::Freeze);
        // The conductor's too: what the cloud holds, moved by so many
        // semitones (the held chord that leads a key change). Not saved.
        d.dial("cloud.shift", Func::Ctl(ctl::CL_SHIFT, Conv::Lin));
        d.dial("x_rumble", Func::Ctl(ctl::RM_MIX, Conv::Lin));
        // The chorus on the chord strips, and which of its three kinds.
        d.dial("x_chorus", Func::Ctl(ctl::CH_MIX, Conv::Lin));
        d.dial("x_chorus_kind", Func::Ctl(ctl::CH_KIND, Conv::Lin));
        // The gated room on the snare's strip.
        d.dial("x_gate", Func::Ctl(ctl::GT_MIX, Conv::Lin));
        // The drum bus: one drive and one compressor over the drum strips.
        d.dial("x_drum_squash", Func::Ctl(ctl::DB_SQUASH, Conv::Lin));
        d.dial("x_drum_drive", Func::Ctl(ctl::DB_DRIVE, Conv::Lin));
        d.dial("x_drum_snap", Func::Ctl(ctl::DB_SNAP, Conv::Lin));
        // The melodica mellowed: a rounder, darker, quieter reed.
        d.dial("x_melodica_mellow", Func::Ctl(ctl::ML_MELLOW, Conv::Lin));
        // The next-generation sounds (NEXT_GEN_SOUNDS.md): the desk's
        // dials, read by the band as a note starts. `x_lead_feel` is the
        // sequencer's (see `lead_phrase`).
        d.dial("x_warm_crunch", Func::Ctl(ctl::NG_WARM, Conv::Lin));
        d.dial("x_lead_voice", Func::Ctl(ctl::NG_LEAD, Conv::Lin));
        d.dial("x_lead_synth", Func::Ctl(ctl::NG_LEAD_SYNTH, Conv::Lin));
        d.dial("x_lead_rough", Func::Ctl(ctl::NG_LEAD_ROUGH, Conv::Lin));
        d.dial("x_spread", Func::Ctl(ctl::SP_SPREAD, Conv::Lin));
        d.dial("x_lead_feel", Func::None);
        // MORE_CREATIVE_SOUNDS.md. The desk's and the band's:
        d.dial("x_lead_weird", Func::Ctl(ctl::NG_LEAD_WEIRD, Conv::Lin));
        d.dial("x_lead_style", Func::Ctl(ctl::NG_LEAD_STYLE, Conv::Lin));
        d.dial("echo.pingpong", Func::Ctl(ctl::EC_PINGPONG, Conv::Lin));
        d.dial("x_stereo_move", Func::Ctl(ctl::SP_MOVE, Conv::Lin));
        d.dial("x_spectral_pan", Func::Ctl(ctl::SP_SPECPAN, Conv::Lin));
        d.dial("x_resonator", Func::Ctl(ctl::RS_MIX, Conv::Lin));
        d.dial("x_fx_listen", Func::Ctl(ctl::FX_LISTEN, Conv::Lin));
        d.dial("x_tape_age", Func::Ctl(ctl::TP_AGE, Conv::Lin));
        d.dial("echo.pingpong_cross", Func::Ctl(ctl::EC_CROSS, Conv::Lin));
        d.dial("x_tape_ghost", Func::Ctl(ctl::TP_GHOST, Conv::Lin));
        d.dial("x_move_side", Func::Ctl(ctl::SP_SIDE, Conv::Lin));
        d.dial("x_vocode_inst", Func::Ctl(ctl::VC_MIX, Conv::Lin));
        d.dial("x_vocode_src", Func::Ctl(ctl::VC_SRC, Conv::Lin));
        d.dial("x_mic_synth", Func::Ctl(ctl::MS_MIX, Conv::Lin));
        d.dial("x_vocode_mute", Func::Ctl(ctl::VC_MUTE, Conv::Lin));
        d.dial("x_listen_throws", Func::Ctl(ctl::FX_THROWS, Conv::Lin));
        // The sequencer's:
        d.dial("x_glitch_catch", Func::Ctl(ctl::GL_ON, Conv::Lin));
        d.dial("x_clap_quiet", Func::None);
        for k in ["x_lead_weird_b", "x_lead_weird_c", "x_lead_style_b", "x_world_rhythm_b", "x_world_rhythm_c", "x_exotic_scale_b"] {
            d.dial(k, Func::None);
        }
        d.dial("x_clap_wander", Func::None);
        d.dial("x_relay_sides", Func::None);
        d.dial("x_mutate_wide", Func::None);
        d.dial("x_scale_wide", Func::None);
        d.dial("x_listen_ripple", Func::Ctl(ctl::FX_RIPPLE, Conv::Lin));
        d.dial("x_glitch_spare", Func::Ctl(ctl::GL_SPARE, Conv::Lin));
        d.dial("x_just", Func::None);
        d.dial("x_stereo_blooms", Func::None);
        d.dial("x_relay_wide", Func::Regen);
        for k in ["x_mic_collage", "x_mic_choir", "x_stereo_story", "x_space_chop", "x_world_rhythm", "x_mutate", "x_exotic_scale", "x_wildcard"] {
            d.dial(k, Func::None);
        }
        // The conductor's:
        for k in ["x_spotlight", "x_relay", "x_volume_story", "x_plot_twist"] {
            d.dial(k, Func::Regen);
        }
        // The ring modulator on the echo's return, and its sine's pitch.
        d.dial("x_ring", Func::Ctl(ctl::RG_MIX, Conv::Lin));
        d.dial("x_ring_tune", Func::Ctl(ctl::RG_TUNE, Conv::Lin));

        d.dial("bus_sweep", Func::Ctl(ctl::D_SWEEP, Conv::Lin));
        d.dial("bus_drive", Func::Ctl(ctl::D_DRIVE, Conv::Db));
        d.dial("bus_makeup", Func::Ctl(ctl::D_MAKEUP, Conv::Db));
        // The preamp ahead of the bus drive, pushed.
        d.dial("x_console", Func::Ctl(ctl::D_CONSOLE, Conv::Lin));

        d.dial("glue_on", Func::GlueOn);
        d.dial("glue_thresh", Func::Ctl(ctl::M_GLUE_THRESH, Conv::Db));
        d.dial("glue_ratio", Func::Ctl(ctl::M_GLUE_SLOPE, Conv::Inv));
        d.dial("glue_makeup", Func::Ctl(ctl::M_GLUE_MAKEUP, Conv::Db));
        d.dial("glue_sc_hpf", Func::Ctl(ctl::M_GLUE_SC_HPF, Conv::Round));

        d.dial("x_varispeed", Func::None);
        d.dial("x_reverse", Func::None);
        d.dial("x_news_pulse", Func::None);
        d.dial("x_news_vary", Func::None);
        d.dial("x_news_formant", Func::None);
        d.dial("x_news_smear", Func::None);
        d.dial("x_news_carrier", Func::None);
        d.dial("x_news_freeze", Func::None);
        d.dial("x_news_ensemble", Func::None);
        d.dial("x_news_voices", Func::None);
        d.dial("x_mic_vary", Func::None);
        d.dial("x_mic_stretch", Func::None);
        d.dial("x_mic_inst", Func::None);
        d.dial("x_mic_brazil", Func::None);
        d.dial("mic_on", Func::None);
        d.dial("news_on", Func::None);
        d.dial("room_on", Func::Ctl(ctl::R_ON, Conv::Round));
        d.dial("room_hum", Func::Ctl(ctl::R_HUM, Conv::Db));
        d.dial("room_air", Func::Ctl(ctl::R_AIR, Conv::Db));
        d.dial("room_hiss", Func::Ctl(ctl::R_HISS, Conv::Db));
        d.dial("room_crackle", Func::Ctl(ctl::R_CRACKLE, Conv::Crackle));

        // ---- the clock's (clock.scd) -----------------------------------
        d.dial("band_hand", Func::None);
        d.dial("feel_slow", Func::None);
        d.dial("feel_sparse", Func::None);
        d.dial("feel_melodic", Func::None);
        d.dial("feel_bass", Func::None);
        d.dial("feel_restless", Func::None);
        d.dial("feel_wander", Func::None);
        d.dial("bass_presence", Func::None);
        d.dial("feel_deep", Func::None);
        d.dial("feel_crunch", Func::None);
        // Synth: the voices' `organic` is 1 less this dial.
        d.dial("feel_synth", Func::None);
        d.dial("x_phrygian", Func::None);
        d.dial("x_offbeat", Func::None);
        d.dial("x_phrase4", Func::None);
        d.dial("x_poly", Func::None);
        d.dial("x_persona", Func::None);
        d.dial("x_drift", Func::None);
        d.dial("x_phaser", Func::None);
        d.dial("x_mono_bass", Func::None);
        d.dial("x_four_floor", Func::None);
        d.dial("x_fast", Func::None);
        d.dial("x_dancehall", Func::None);
        d.dial("feel_short", Func::None);
        // Gap between tracks (riddim.rs, conductor.rs): as it was at 1.
        d.dial("feel_gap", Func::None);
        // Mix between tracks (`mix_between` in music/clock.rs): off at 0.
        for k in ["x_mix", "x_mix_kind", "x_mix_bars", "x_mix_glide", "x_mix_set", "x_mix_echo", "x_mix_tease"] {
            d.dial(k, Func::None);
        }
        d.dial("x_subject", Func::None);
        // Grime in eight-bar A and B (`music/riddim.rs`): off at 0.
        d.dial("x_grime_ab", Func::None);
        for k in ["x_bass_unlock", "x_bass_notes", "x_bass_notes_kind", "x_bass_turn", "x_chords_more", "feel_bass_b", "feel_bass_c", "feel_bass_d", "x_bass_free", "x_bass_within", "x_bass_join"] {
            d.dial(k, Func::None);
        }
        d.dial("x_house_bpm", Func::None);
        // The frame's tempo, pinned (riddim.rs): off under 60.
        d.dial("x_tempo_pin", Func::None);
        // Major keys (riddim.rs): the odds a riddim is major. Off at 0.
        d.dial("x_major", Func::None);
        // Steppers (riddim.rs): the odds a riddim has four kicks to the
        // bar. Off at 0.
        d.dial("x_steppers", Func::None);
        d.dial("lean_on", Func::None);
        d.dial("lean_warm", Func::None);
        d.dial("lean_light", Func::None);

        // ---- the sequencer's (seq.scd) ---------------------------------
        d.dial("band_trim", Func::Ctl(ctl::BAND_TRIM, Conv::Db));
        for k in ["x_voicing", "x_ghosts", "x_octave", "x_tail"] {
            d.dial(k, Func::None);
        }
        d.dial("x_kick_ver", Func::None);
        // Classic basslines: how much of a line's written slides is played.
        d.dial("x_line_slide", Func::None);
        // The contemporary batch's: see `play_step`.
        for k in ["x_chord_fm", "x_micro", "x_fold", "x_stutter", "x_ext9", "x_b2_bass", "x_drive_hat", "x_seq", "x_squelch", "x_triplets", "x_pocket"] {
            d.dial(k, Func::None);
        }
        // House: see `play_step`.
        for k in ["x_shuffle", "x_kick_punch", "x_clap", "x_shaker", "x_congas", "x_house_chords", "x_riff_busy", "x_piano", "x_bass_layer", "x_bass_kind", "x_riser", "x_vox"] {
            d.dial(k, Func::None);
        }
        // Now and then (seq.rs): off at 0.
        for k in ["x_some_clap", "x_some_shaker", "x_some_clave"] {
            d.dial(k, Func::None);
        }
        // Lighter clap (seq.rs): off at 0.
        d.dial("x_clap_ease", Func::None);
        // Builds and drops: see `play_step`. (The other three are the
        // conductor's.)
        for k in ["x_snare_build", "x_pitch_riser", "x_drop_impact"] {
            d.dial(k, Func::None);
        }
        // The crash's bell (seq.rs): every drop at 1.
        d.dial("x_crash_bell", Func::None);
        // The break ("Jungle and drum and bass" in spec.md): see `play_step`.
        for k in ["x_break", "x_break_double", "x_break_kind", "x_break_chop", "x_break_swing", "x_break_grit", "x_break_squash"] {
            d.dial(k, Func::None);
        }
        d.dial("x_break_pitch", Func::None);
        d.dial("x_reese_move", Func::None);
        d.dial("x_bass_dirt", Func::None);
        // The pad and the rave stabs: see `play_step`.
        d.dial("x_pad", Func::None);
        d.dial("x_rave", Func::None);
        // The supersaw and the arpeggiator: see `play_step`.
        for k in ["x_super", "x_arp", "x_arp_rate", "x_arp_shape", "x_arp_span"] {
            d.dial(k, Func::None);
        }
        // Machine drums, machine percussion and the second set of breaks:
        // see `play_step`. (The gated room's dial is the desk's.)
        d.dial("x_break_clap", Func::None);
        d.dial("x_clap_machine", Func::None);
        d.dial("x_break_clap_snare", Func::None);
        for k in ["x_kit", "x_machine_perc", "x_break_set"] {
            d.dial(k, Func::None);
        }
        // The 808 and the second kind of bass layer: see `play_step`.
        for k in ["x_808", "x_bass_alt"] {
            d.dial(k, Func::None);
        }
        // More bass: the wobble's figure and its FM answer, and the
        // square articulated: see `play_step`.
        for k in ["x_wobble", "x_wobble_fm", "x_square_art"] {
            d.dial(k, Func::None);
        }
        // Beatless, slowing into the wash and the tempo lift: see
        // `beatless_at` and `warp_for` in seq.rs.
        for k in ["x_beatless", "x_rit", "x_lift"] {
            d.dial(k, Func::None);
        }
        d.dial("visit_horn", Func::VisitHorn);
        for (k, v) in [("visit_melodica", 9u8), ("visit_perc", 10), ("visit_sigh", 11), ("visit_siren", 12), ("visit_drone", 14)] {
            d.dial(k, Func::Visit(v));
        }

        // ---- the conductor's (conductor.scd) ---------------------------
        d.dial("cond_auto", Func::CondAuto);
        d.dial("cond_density", Func::Regen);
        d.dial("cond_wetness", Func::Regen);
        d.dial("cond_tension", Func::Regen);
        d.dial("x_bass_throw", Func::Regen);
        for k in ["x_kick_throw", "x_strip_sweep", "x_recede", "x_sit_out", "x_causal", "x_news_drops"] {
            d.dial(k, Func::Regen);
        }
        d.dial("x_fx_colour", Func::None);
        // Between tracks (music/lean.rs): off at 0.
        d.dial("x_between", Func::None);
        // Wander, and the movement inside a track (music/lean.rs): off at 0.
        d.dial("x_wander", Func::None);
        d.dial("x_wander_move", Func::None);
        for k in ["x_melodica", "x_perc", "x_sigh", "x_siren", "x_brake", "x_versions", "x_horn", "x_horn_alone", "x_freeze", "x_drone", "x_aux_catch", "x_mc", "x_mic_more", "x_tight_drops"] {
            d.dial(k, Func::Regen);
        }
        // The MC's fast cadence by itself (it was the dembow's alone).
        d.dial("x_mc_fast", Func::Regen);
        // Builds and drops: how often the floor is taken away for a
        // breakdown, how far the filters and the room open through a build,
        // how long the breath before the drop is, and "Build & drop now".
        d.dial("x_breakdown", Func::Regen);
        d.dial("x_build_filter", Func::None);
        d.dial("x_drop_gap", Func::None);
        // The dub hand on the builds: the breath keeps its echo, the last
        // beat is thrown into it, the crash goes and the spring is struck.
        d.dial("x_dub_build", Func::None);
        // The rewind: the tape brake over a build's last bar and its breath.
        d.dial("x_rewind", Func::None);
        // Story (`STORY_PLAN.md`): one main drop a track, and what points
        // at it. The five that write the script deal it again.
        for k in ["x_once", "x_drop_trip", "x_saved"] {
            d.dial(k, Func::None);
        }
        for k in ["x_switch", "x_intro", "x_arc", "x_outro", "x_motif"] {
            d.dial(k, Func::Regen);
        }
        // Key change (`key_of` in conductor.rs): how many drops the band
        // comes back from in another key, and which move.
        for k in ["x_key", "x_key_move"] {
            d.dial(k, Func::None);
        }
        // The desk decides (`key_walk`, `story_of`): the share of the tape
        // brakes the band follows down in key, of the key changes a held
        // chord leads, and of the dub drops the bass comes back from on the
        // echo's rhythm. And half-time drops.
        for k in ["x_brake_key", "x_hold_key", "x_echo_bass", "x_half_drop"] {
            d.dial(k, Func::None);
        }
        d.dial("build_now", Func::BuildNow);
        for k in ["lean_density", "lean_wetness", "lean_tension"] {
            d.dial(k, Func::None);
        }
        debug_assert_eq!(names.len(), NSTRIP);
        d
    }

    /// A dial of `config/dials.tsv`: its numbers are there.
    fn dial(&mut self, key: &str, func: Func) {
        let t = dial(key).unwrap_or_else(|| panic!("{} is not in config/dials.tsv", key));
        self.add(key, t.lo, t.hi, t.def, func, t.save);
    }

    /// A strip's own, made strip by strip.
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
