//! What passes from the controller (the clock, the sequencer, the conductor
//! and the desk's dials) to the sound engine. Every event carries the audio
//! frame at which it is to happen, as SuperCollider's bundles carry a time:
//! the controller runs a little ahead and its own timing does not matter.
//!
//! Events cross the worker / worklet boundary in the browser as a flat list
//! of numbers (`encode` / `decode`).

/// The strips, in desk order.
pub const BAND: [&str; 15] = ["bass", "growl", "mid", "kick", "snare", "hat", "stab", "skank", "organ", "melodica", "perc", "sigh", "siren", "horn", "drone"];
pub const EXTRA: [&str; 2] = ["mic", "news"];
/// One stereo file plays on `tape`; four stems on the other four.
pub const TAPE: [&str; 5] = ["tape", "tdrums", "tbass", "tvocals", "tother"];
pub const FX: [&str; 3] = ["echo", "spring", "chamber"];
pub const NSTRIP: usize = 26;
pub const S_MIC: usize = 15;
pub const S_NEWS: usize = 16;
pub const S_TAPE: usize = 17;
pub const S_ROOM: usize = 22;
pub const S_ECHO: usize = 23;
pub const S_SPRING: usize = 24;
pub const S_CHAMBER: usize = 25;

pub fn strip_names() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    v.extend(BAND);
    v.extend(EXTRA);
    v.extend(TAPE);
    v.push("room");
    v.extend(FX);
    v
}
pub fn strip_index(name: &str) -> Option<usize> {
    strip_names().iter().position(|n| *n == name)
}

/// Engine controls: one flat table of numbers the DSP reads every block.
pub mod ctl {
    use super::NSTRIP;
    // Per strip.
    pub const S_FADER: usize = 0;
    pub const S_MUTE: usize = 1;
    pub const S_HPF: usize = 2;
    pub const S_PRE: usize = 3;
    pub const S_SEND: usize = 4; // +0 echo, +1 spring, +2 chamber
    pub const S_THROW: usize = 7; // +0, +1, +2
    pub const S_RIDE: usize = 10;
    pub const S_DUCK_AMT: usize = 11;
    pub const S_SHELF: usize = 12;
    pub const S_PHASER: usize = 13;
    pub const S_PH_RATE: usize = 14;
    pub const S_PH_FB: usize = 15;
    pub const S_THROW_LVL: usize = 16;
    pub const S_N: usize = 17;
    pub const fn strip(i: usize, c: usize) -> usize {
        i * S_N + c
    }
    const B: usize = NSTRIP * S_N;
    pub const E_TIME: usize = B;
    pub const E_FB: usize = B + 1;
    pub const E_RUNAWAY: usize = B + 2;
    pub const E_RUN_FB: usize = B + 3;
    pub const E_LO: usize = B + 4;
    pub const E_HI: usize = B + 5;
    pub const E_DRIVE: usize = B + 6;
    pub const E_WOW: usize = B + 7;
    pub const E_FLUTTER: usize = B + 8;
    pub const E_IN_HPF: usize = B + 9;
    pub const E_SMEAR: usize = B + 10;
    pub const E_WIDTH: usize = B + 11;
    pub const E_HEAD2: usize = B + 12;
    pub const E_RATIO2: usize = B + 13;
    pub const SP_DECAY: usize = B + 14;
    pub const SP_BRIGHT: usize = B + 15;
    pub const SP_WOBBLE: usize = B + 16;
    pub const SP_IN_HPF: usize = B + 17;
    pub const SP_DRIVE: usize = B + 18;
    pub const SP_LPF: usize = B + 19;
    pub const SP_STRIKE_LVL: usize = B + 20;
    pub const C_TIME: usize = B + 21;
    pub const C_DAMP: usize = B + 22;
    pub const C_SIZE: usize = B + 23;
    pub const C_PREDELAY: usize = B + 24;
    pub const C_IN_HPF: usize = B + 25;
    pub const C_LPF: usize = B + 26;
    pub const R_ON: usize = B + 27;
    pub const R_HUM: usize = B + 28;
    pub const R_AIR: usize = B + 29;
    pub const R_HISS: usize = B + 30;
    pub const R_CRACKLE: usize = B + 31;
    pub const D_SWEEP: usize = B + 32;
    pub const D_DRIVE: usize = B + 33;
    pub const D_MAKEUP: usize = B + 34;
    pub const M_GLUE_ON: usize = B + 35;
    pub const M_GLUE_THRESH: usize = B + 36;
    pub const M_GLUE_SLOPE: usize = B + 37;
    pub const M_GLUE_MAKEUP: usize = B + 38;
    pub const M_GLUE_SC_HPF: usize = B + 39;
    pub const M_BAL: usize = B + 40;
    pub const T_RUN: usize = B + 41;
    pub const T_TRIM: usize = B + 42;
    // The contemporary batch: the echo's shifter, the tunnel, the cloud.
    pub const E_SHIFT: usize = B + 43;
    pub const TN_MIX: usize = B + 44;
    pub const TN_TUNE: usize = B + 45;
    /// The riddim's root, from the sequencer: not a dial.
    pub const TN_ROOT: usize = B + 46;
    pub const CL_LEVEL: usize = B + 47;
    pub const CL_PITCH: usize = B + 48;
    pub const CL_FREEZE: usize = B + 49;
    /// The preamp ahead of the bus drive.
    pub const D_CONSOLE: usize = B + 50;
    /// Kick rumble: cavernous sidechained low-end techno rumble on the kick strip.
    pub const RM_MIX: usize = B + 51;
    /// The chorus on the chord strips (New ground, batch 2), which kind,
    /// and a bar of the riddim in seconds, from the sequencer: not a dial.
    pub const CH_MIX: usize = B + 52;
    pub const CH_KIND: usize = B + 53;
    pub const CH_BAR: usize = B + 54;
    /// The gated room on the snare's strip (New ground, batch 4).
    pub const GT_MIX: usize = B + 55;
    /// The ring modulator on the echo's return, and its sine's pitch.
    pub const RG_MIX: usize = B + 56;
    pub const RG_TUNE: usize = B + 57;
    /// The cloud's grains moved by so many semitones: the conductor's
    /// (the held chord that leads a key change, `x_hold_key`).
    pub const CL_SHIFT: usize = B + 58;
    /// The drum bus (`x_drum_squash`, `x_drum_drive`, `x_drum_snap`): the
    /// kick's, the snare's, the hat's and the hand drums' strips through
    /// one drive and one compressor.
    pub const DB_SQUASH: usize = B + 59;
    pub const DB_DRIVE: usize = B + 60;
    pub const DB_SNAP: usize = B + 61;
    /// The melodica mellowed (`x_melodica_mellow`): read by the voice as a
    /// note starts.
    pub const ML_MELLOW: usize = B + 62;
    /// The next-generation sounds (NEXT_GEN_SOUNDS.md), each the desk's
    /// dial, read by the band as a note starts: the warm grit in place of
    /// the crunch on the tonal voices, and which lead instrument the
    /// melodica is.
    pub const NG_WARM: usize = B + 63;
    pub const NG_LEAD: usize = B + 64;
    /// The band's trim as an amplitude (`band_trim`): the newer voices
    /// take how hard a note is played from its level over this.
    pub const BAND_TRIM: usize = B + 65;
    /// `x_lead_synth`: which synth lead, over `NG_LEAD` when up.
    pub const NG_LEAD_SYNTH: usize = B + 66;
    /// `x_spread`: how far each strip is moved to its own place between
    /// the speakers.
    pub const SP_SPREAD: usize = B + 67;
    /// `x_lead_rough`: more drive and more width on a synth lead.
    pub const NG_LEAD_ROUGH: usize = B + 68;
    /// MORE_CREATIVE_SOUNDS.md: the weird leads and the lead's style,
    /// the echo's ping-pong, the strips' movement, the returns' three
    /// bands, the resonator, what the effects listen for, the tape's age,
    /// the vocoder as an instrument and the voice as a synth.
    pub const NG_LEAD_WEIRD: usize = B + 69;
    pub const NG_LEAD_STYLE: usize = B + 70;
    pub const EC_PINGPONG: usize = B + 71;
    pub const SP_MOVE: usize = B + 72;
    pub const SP_SPECPAN: usize = B + 73;
    pub const RS_MIX: usize = B + 74;
    pub const FX_LISTEN: usize = B + 75;
    pub const TP_AGE: usize = B + 76;
    pub const VC_MIX: usize = B + 77;
    pub const VC_SRC: usize = B + 78;
    pub const MS_MIX: usize = B + 79;
    /// What the sequencer tells the new machines (not dials): the width
    /// of what is over 220 Hz (1 at rest), the returns' gate (1), the
    /// chord's four notes in Hz, a glitch catch (a new number is a catch)
    /// and its length, repeats and kind, a vowel's step (the same) with
    /// which vowel and how long a sixteenth is, and a snag of the tape
    /// (the same) with how far the head falls behind.
    pub const SQ_WIDTH: usize = B + 80;
    pub const SQ_CHOP: usize = B + 81;
    pub const SQ_F0: usize = B + 82; // +0 to +3
    pub const GL_ID: usize = B + 86;
    pub const GL_LEN: usize = B + 87;
    pub const GL_REPS: usize = B + 88;
    pub const GL_MODE: usize = B + 89;
    pub const VC_STEP_ID: usize = B + 90;
    pub const VC_VOWEL: usize = B + 91;
    pub const VC_STEPDUR: usize = B + 92;
    pub const TP_SNAG_ID: usize = B + 93;
    pub const TP_SNAG_AMT: usize = B + 94;
    /// `x_glitch_catch` over 0: the catcher keeps what it hears.
    pub const GL_ON: usize = B + 95;
    /// The three parts of those dials that have a switch of their own
    /// (each 1 at rest, and nothing while its dial is at 0): the first
    /// repeat on the other side (`echo.pingpong_cross`), the backwards
    /// ghost before a throw (`x_tape_ghost`), the pad's sides breathing
    /// (`x_move_side`). And a ghost (a new number is one) with its length
    /// in seconds.
    pub const EC_CROSS: usize = B + 96;
    pub const TP_GHOST: usize = B + 97;
    pub const SP_SIDE: usize = B + 98;
    pub const TP_GHOST_ID: usize = B + 99;
    pub const TP_GHOST_LEN: usize = B + 100;
    /// Fixes to those machines, 2026-12-31, night. `x_vocode_mute` (1 at rest):
    /// where the voice plays the vocoder its own sound is not heard.
    /// `x_listen_throws` (0 at rest): the ring modulator's flare opens on
    /// the conductor's throws into the echo and not on every loud snare;
    /// a new number in `FX_FLARE_ID` is such a throw.
    pub const VC_MUTE: usize = B + 101;
    pub const FX_THROWS: usize = B + 102;
    pub const FX_FLARE_ID: usize = B + 103;
    /// The five the critique's fixes had left (2027-01-01; each 0 at rest):
    /// `x_listen_ripple`, the bass's level on the tunnels and the chords'
    /// phaser; `x_glitch_spare`, the catch leaves the kick and the bass;
    /// and the vocoder waiting while a relay's other voice has its turn
    /// (`x_relay_wide`; the sequencer's).
    pub const FX_RIPPLE: usize = B + 104;
    pub const GL_SPARE: usize = B + 105;
    pub const VC_HOLD: usize = B + 106;
    pub const N: usize = B + 107;

    /// What every control is before the desk has set it: the SynthDefs'
    /// own defaults.
    pub fn defaults() -> Vec<f32> {
        let mut c = vec![0.0f32; N];
        for i in 0..NSTRIP {
            c[strip(i, S_FADER)] = 1.0;
            c[strip(i, S_HPF)] = 20.0;
            c[strip(i, S_RIDE)] = 1.0;
            c[strip(i, S_PH_RATE)] = 0.18;
            c[strip(i, S_THROW_LVL)] = 1.0;
        }
        let set: [(usize, f32); 31] = [
            (E_TIME, 0.31), (E_FB, 0.55), (E_RUN_FB, 1.5), (E_LO, 220.0), (E_HI, 2800.0), (E_DRIVE, 2.0), (E_WOW, 0.3),
            (E_FLUTTER, 0.3), (E_IN_HPF, 180.0), (E_SMEAR, 0.4), (E_WIDTH, 0.5), (E_RATIO2, 1.3333),
            (SP_DECAY, 2.5), (SP_BRIGHT, 0.3), (SP_WOBBLE, 0.5), (SP_IN_HPF, 200.0), (SP_DRIVE, 1.4), (SP_LPF, 5000.0),
            (SP_STRIKE_LVL, 0.3), (C_TIME, 3.0), (C_DAMP, 0.7), (C_SIZE, 3.0), (C_PREDELAY, 0.04), (C_IN_HPF, 250.0),
            (C_LPF, 2500.0), (R_HUM, 0.004), (R_AIR, 0.01), (R_HISS, 0.003), (D_SWEEP, 20.0), (D_DRIVE, 1.4), (D_MAKEUP, 1.0),
        ];
        for (k, v) in set {
            c[k] = v;
        }
        c[M_GLUE_THRESH] = 0.25;
        c[M_GLUE_SLOPE] = 0.5;
        c[M_GLUE_MAKEUP] = 1.0;
        c[T_TRIM] = 0.5;
        c[TN_TUNE] = 0.35;
        c[TN_ROOT] = 49.0;
        c[CH_BAR] = 2.5;
        c[CL_PITCH] = 0.5;
        c[DB_SNAP] = 0.3;
        c[BAND_TRIM] = 0.398_107_17;
        c[SQ_WIDTH] = 1.0;
        c[SQ_CHOP] = 1.0;
        c[VC_STEPDUR] = 0.12;
        c
    }
}

/// The band's voices, by number.
pub mod voice {
    pub const BASS: u8 = 0;
    pub const GROWL: u8 = 1;
    pub const MID: u8 = 2;
    pub const KICK: u8 = 3;
    pub const SNARE: u8 = 4;
    pub const HAT: u8 = 5;
    pub const STAB: u8 = 6;
    pub const SKANK: u8 = 7;
    pub const ORGAN: u8 = 8;
    pub const MELODICA: u8 = 9;
    pub const PERC: u8 = 10;
    pub const SIGH: u8 = 11;
    pub const SIREN: u8 = 12;
    pub const HORN: u8 = 13;
    pub const DRONE: u8 = 14;
    /// Acid / darkpsy squelch voice routed onto the stab or perc strip.
    pub const ACID_STAB: u8 = 15;
    pub const ACID_PERC: u8 = 16;
    /// The house voices, each on another voice's strip: the snare's, the
    /// second bass's, the stab's, the melodica's and the sigh's.
    pub const CLAP: u8 = 17;
    pub const HOUSE_BASS: u8 = 18;
    pub const PIANO: u8 = 19;
    pub const VOX: u8 = 20;
    pub const SWEEP: u8 = 21;
    /// The supersaw (`x_super`): on the stab's strip, and for the pad on
    /// the organ's.
    pub const SUPER: u8 = 22;
    pub const SUPER_PAD: u8 = 23;
    /// Machine percussion (`x_machine_perc`): the cowbell, the clave and
    /// the toms, on the hand drums' strip.
    pub const MPERC: u8 = 24;
    /// The 808 (`x_808`): a kick whose tail is the bass note, on the
    /// bass's strip, with the body's arguments.
    pub const EIGHT: u8 = 25;
    pub fn of(name: &str) -> Option<u8> {
        super::BAND.iter().position(|n| *n == name).map(|i| i as u8)
    }
}

/// A note's arguments: slots in a fixed list. A voice reads the ones it
/// knows; `NAN` in a slot means "not given", and the voice uses its own
/// default, as a SynthDef does.
pub mod np {
    pub const N: usize = 29;
    pub const AMP: usize = 0;
    pub const FREQ: usize = 1;
    pub const DUR: usize = 2;
    pub const CRUNCH: usize = 3;
    pub const DEEP: usize = 4;
    pub const ORGANIC: usize = 5;
    pub const PAN: usize = 6;
    // bass and growl
    pub const FROM: usize = 7;
    pub const SLIDE: usize = 8;
    pub const TONE: usize = 9;
    pub const SHAPE: usize = 10;
    pub const ATTACK: usize = 11;
    pub const PRES: usize = 12;
    pub const REL: usize = 13;
    pub const TAIL: usize = 14;
    pub const OPEN: usize = 15;
    pub const RES: usize = 16;
    pub const GRIT: usize = 17;
    pub const PULSE: usize = 18;
    pub const PULSE_HZ: usize = 19;
    pub const PLUCK: usize = 20;
    pub const STRING: usize = 21;
    pub const INHARM: usize = 22;
    pub const TREMOR: usize = 23;
    pub const SWELL: usize = 24;
    pub const BLOOM: usize = 25;
    pub const GHOST: usize = 26;
    pub const FUND: usize = 27;
    pub const FOLD: usize = 28;
    /// The lead's and the horn's `slur` (`x_lead_feel`): 1 where a note is
    /// joined to the one before (which is `from`, over `slide`).
    pub const LEAD_SLUR: usize = 9;
    /// The 808's `front`: 1 where a kick stood down for the note.
    pub const E_FRONT: usize = 15;
    // the chord voices, the sigh and the drone
    pub const F0: usize = 7; // .. F0 + 3
    pub const CUTOFF: usize = 11;
    pub const DECAY: usize = 12;
    // the stab and the skank as a metal chord
    pub const FM: usize = 15;
    pub const FM_RATIO: usize = 16;
    // hat (`ring` and `tune` are the break's: a ride, and the break's pitch)
    pub const PHASER: usize = 13;
    pub const PH_HZ: usize = 14;
    pub const RING: usize = 7;
    pub const H_TUNE: usize = 8;
    // perc
    pub const SLAP: usize = 15;
    pub const SHAKE: usize = 16;
    /// 0 the hand drum, 1 a ping, 2 a tap (the clicks and taps).
    pub const MODE: usize = 17;
    // siren
    pub const LO: usize = 7;
    pub const HI: usize = 8;
    pub const RATE: usize = 9;
    // siren (and the snare's tone is TONE; the horn's and siren's fall):
    pub const FALL: usize = 11;
    // acid / darkpsy squelch (shares AMP, FREQ, DUR, CRUNCH, DEEP, PAN, CUTOFF)
    pub const ACID_RES: usize = 7;
    pub const ACID_ACCENT: usize = 8;
    pub const ACID_SQUELCH: usize = 9;
    pub const ACID_FM_RATIO: usize = 10;
    pub const ACID_CHIRP_HZ: usize = 12;
    pub const ACID_VOWEL: usize = 13;
    // house: the kick's punch, the bass layer's kind, the piano's
    // brightness, the vocal chop's vowel and scoop (the sweep uses DUR,
    // FALL, LO and HI)
    pub const PUNCH: usize = 7;
    pub const KIND: usize = 15;
    // the bass layer's reese as it moves (`x_reese_move`): how far its
    // filter rides, on which shape, and a wobble's rate in Hz
    // (`shape` and `rate` where the bass's and the siren's are)
    pub const R_MOVE: usize = 12;
    pub const R_SHAPE: usize = 10;
    pub const R_RATE: usize = 9;
    /// The wobble's score (`x_wobble`): the figure, the sixteenth of the
    /// eight bars the note starts on, and whether the FM voice answers.
    pub const R_FIG: usize = 16;
    pub const R_POS: usize = 17;
    pub const R_FM: usize = 18;
    /// The square articulated (`x_square_art`): 1 a stab, 2 a held note.
    pub const SQ_ART: usize = 13;
    /// Dirt (`x_bass_dirt`): how much, the note's gesture, its vowels and
    /// the gesture's rate in Hz.
    pub const D_AMT: usize = 20;
    pub const D_ART: usize = 21;
    pub const D_VOW: usize = 22;
    pub const D_RATE: usize = 23;
    pub const BRIGHT: usize = 13;
    pub const VOWEL: usize = 7;
    pub const SCOOP: usize = 8;
    // builds and drops: the snare's and the clap's `pitch` (the snare also
    // takes DECAY), the kick's `sweep` and `impact` (and DECAY), and the
    // sweep's pitched layer and its crash's `impact`
    pub const PITCH: usize = 14;
    pub const IMPACT: usize = 13;
    pub const K_SWEEP: usize = 8;
    pub const PITCH_MIX: usize = 9;
    pub const ROOT_HZ: usize = 1;
    pub const OCTAVES: usize = 10;
    pub const NOISE_MIX: usize = 15;
    /// The sweep's `bell` (`x_crash_bell`): 0 where a drop's crash has no
    /// ringing tones under its noise.
    pub const BELL: usize = 20;
    // the supersaw (it shares AMP, DUR, CRUNCH, DEEP, PAN, the four
    // frequencies, CUTOFF and REL): its front, where its filter ends,
    // how far the filter snaps open at the front, and the spread
    pub const S_ATTACK: usize = 12;
    pub const CUT_TO: usize = 14;
    pub const S_PLUCK: usize = 15;
    pub const DETUNE: usize = 16;
    // machine drums (`x_kit`): how far the snare and the hat are a drum
    // machine's. (The machine percussion uses FREQ, DECAY, PAN and KIND.)
    pub const MACHINE: usize = 15;
}

pub type NoteArgs = [f32; np::N];
pub fn note_args() -> NoteArgs {
    [f32::NAN; np::N]
}

/// Where SuperCollider's argument `name` is in a note of `voice` (named as
/// `engine/band.scd` names it), or None for one this engine does not have.
pub fn arg_slot(voice: &str, name: &str) -> Option<usize> {
    let acid = voice.starts_with("acid");
    Some(match name {
        // Builds and drops: the kick's fall, and the sweep's pitched layer.
        "sweep" => np::K_SWEEP,
        "impact" => np::IMPACT,
        "pitch" => np::PITCH,
        "pitchMix" => np::PITCH_MIX,
        "rootHz" => np::ROOT_HZ,
        "octaves" => np::OCTAVES,
        "noiseMix" => np::NOISE_MIX,
        "bell" => np::BELL,
        "amp" => np::AMP,
        "freq" => np::FREQ,
        "dur" => np::DUR,
        "crunch" => np::CRUNCH,
        "deep" => np::DEEP,
        "organic" => np::ORGANIC,
        "pan" => np::PAN,
        "from" => np::FROM,
        "slide" => np::SLIDE,
        "tone" => np::TONE,
        "shape" => np::SHAPE,
        "attack" => if voice.starts_with("super") { np::S_ATTACK } else { np::ATTACK },
        "pres" => np::PRES,
        "rel" => np::REL,
        "tail" => np::TAIL,
        "open" => np::OPEN,
        "res" => if acid { np::ACID_RES } else { np::RES },
        "grit" => np::GRIT,
        "pulse" => np::PULSE,
        "pulseHz" => np::PULSE_HZ,
        "pluck" => if voice.starts_with("super") { np::S_PLUCK } else { np::PLUCK },
        "cutTo" => np::CUT_TO,
        "detune" => np::DETUNE,
        "string" => np::STRING,
        "inharm" => np::INHARM,
        "tremor" => np::TREMOR,
        "swell" => np::SWELL,
        "bloom" => np::BLOOM,
        "ghost" => np::GHOST,
        "fund" => np::FUND,
        "fold" => np::FOLD,
        "freqs" => np::F0,
        "cutoff" => np::CUTOFF,
        "decay" => np::DECAY,
        // More bass: the wobble's figure, where the note starts in its eight
        // bars and whether the FM voice answers; the square articulated.
        "fm" => if voice == "houseBass" { np::R_FM } else { np::FM },
        "fig" => np::R_FIG,
        "pos" => np::R_POS,
        "art" => np::SQ_ART,
        "dirt" => np::D_AMT,
        "dart" => np::D_ART,
        "dvow" => np::D_VOW,
        "drate" => np::D_RATE,
        "fmRatio" => if acid { np::ACID_FM_RATIO } else { np::FM_RATIO },
        "phaser" => np::PHASER,
        "phHz" => np::PH_HZ,
        "slap" => np::SLAP,
        "shake" => np::SHAKE,
        "mode" => np::MODE,
        "lo" => np::LO,
        "hi" => np::HI,
        "rate" => np::RATE,
        "fall" => np::FALL,
        "accent" => np::ACID_ACCENT,
        "squelch" => np::ACID_SQUELCH,
        "chirpHz" => np::ACID_CHIRP_HZ,
        "vowel" => if acid { np::ACID_VOWEL } else { np::VOWEL },
        "punch" => np::PUNCH,
        "kind" => np::KIND,
        // The break: the ride and the break's pitch on the hat.
        "move" => np::R_MOVE,
        "ring" => np::RING,
        "tune" => np::H_TUNE,
        "bright" => np::BRIGHT,
        "scoop" => np::SCOOP,
        // Machine drums: how far the snare and the hat are a machine's.
        "machine" => np::MACHINE,
        // The 808: whether a kick stood down for the note.
        "front" => np::E_FRONT,
        // The lead's phrasing (`x_lead_feel`): a note joined to the one before.
        "slur" => np::LEAD_SLUR,
        _ => return None,
    })
}

/// A voice's name in `engine/band.scd`.
pub fn voice_name(v: u8) -> &'static str {
    match v {
        15 => "acidStab",
        16 => "acidPerc",
        17 => "clap",
        18 => "houseBass",
        19 => "piano",
        20 => "vox",
        21 => "sweep",
        22 => "super",
        23 => "superPad",
        24 => "mperc",
        25 => "eight",
        _ => BAND[v as usize],
    }
}
/// And the other way.
pub fn voice_named(name: &str) -> Option<u8> {
    (0..26u8).find(|v| voice_name(*v) == name)
}

/// The vocoder's later arguments. As first built where they rest
/// (`NewsExtra::default()`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NewsExtra {
    /// The carrier's bands against the speech's: under 1 a bigger mouth.
    pub formant: f32,
    /// How fast a band follows the speech, seconds up and down.
    pub att: f32,
    pub rel: f32,
    /// 0 leaves the noise alone: a whisper.
    pub voiced: f32,
    /// Each band keeps the loudest it has been since the last tick of `hold_hz`.
    pub hold: f32,
    pub hold_hz: f32,
    /// Seconds added after the line, the bands held.
    pub tail: f32,
    /// Three slowly moving short delays mixed in.
    pub ens: f32,
}
impl Default for NewsExtra {
    fn default() -> Self {
        NewsExtra { formant: 1.0, att: 0.004, rel: 0.03, voiced: 1.0, hold: 0.0, hold_hz: 4.0, tail: 0.0, ens: 0.0 }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    /// Set one engine control.
    Ctl { frame: u64, id: u16, value: f32 },
    Note { frame: u64, voice: u8, p: NoteArgs },
    /// The kick ducks the bass strips, and whichever of the effects'
    /// returns and the room have a duck depth.
    Duck { frame: u64 },
    /// The gated room on the snare's strip opens (`x_gate`).
    Gate { frame: u64 },
    /// Kick the spring tank.
    Strike { frame: u64 },
    /// (`stretch` is the speed the slice is gone through, 0 for as it is,
    /// in grains of `grain` seconds that repeat: `x_mic_stretch`.)
    MicPlay { frame: u64, clip: u16, start: f32, dur: f32, amp: f32, rate: f32, tone: f32, pan: f32, stretch: f32, grain: f32, drive: f32, snap: f32, gain: f32, sweep: f32, spot: f32, tune: f32, rev: f32, droop: f32, soft: f32 },
    NewsPlay { frame: u64, clip: u16, start: f32, dur: f32, rate: f32, freqs: [f32; 4], breath: f32, pulse: f32, pulse_hz: f32, pan: f32, x: NewsExtra },
    /// One note of the voice as a synth (`x_mic_synth`): `spot` picks one
    /// of the recording's loud places, and the first from there on that
    /// has a pitch is played.
    MicSynth { frame: u64, clip: u16, spot: f32, freq: f32, dur: f32, amp: f32, pan: f32, gain: f32 },
    TapeSeek { frame: u64, pos: f32 },
    /// A calibration tone: kind 0 sine, 1 sweep, 2 pink, 3 development
    /// sine (uncapped, tests only). `a` is the frequency (the sweep's
    /// first), `b` the sweep's last.
    Tone { kind: u8, a: f32, b: f32, level: f32, bypass: bool, dur: f32 },
    ToneSet { key: u8, value: f32 },
    ToneStop,
    /// Tests only: a sine into a strip's input. `level` 0 stops it.
    DevIn { strip: u16, freq: f32, level: f32 },
    /// The controller is alive: the watchdog gate stays open.
    Beat { frame: u64 },
    /// Everything that sounds stops at once (the band's notes).
    Panic,
}

impl Event {
    pub fn frame(&self) -> u64 {
        match self {
            Event::Ctl { frame, .. }
            | Event::Note { frame, .. }
            | Event::Duck { frame }
            | Event::Gate { frame }
            | Event::Strike { frame }
            | Event::MicPlay { frame, .. }
            | Event::MicSynth { frame, .. }
            | Event::NewsPlay { frame, .. }
            | Event::TapeSeek { frame, .. }
            | Event::Beat { frame } => *frame,
            _ => 0,
        }
    }

    /// As numbers: [kind, frame, count, args...].
    pub fn encode(&self, out: &mut Vec<f64>) {
        let mut put = |kind: f64, frame: u64, args: &[f64]| {
            out.push(kind);
            out.push(frame as f64);
            out.push(args.len() as f64);
            out.extend_from_slice(args);
        };
        match self {
            Event::Ctl { frame, id, value } => put(0.0, *frame, &[*id as f64, *value as f64]),
            Event::Note { frame, voice, p } => {
                let mut a = [0.0f64; np::N + 1];
                a[0] = *voice as f64;
                for (i, v) in p.iter().enumerate() {
                    a[i + 1] = *v as f64;
                }
                put(1.0, *frame, &a)
            }
            Event::Duck { frame } => put(2.0, *frame, &[]),
            Event::MicSynth { frame, clip, spot, freq, dur, amp, pan, gain } => put(14.0, *frame, &[*clip as f64, *spot as f64, *freq as f64, *dur as f64, *amp as f64, *pan as f64, *gain as f64]),
            Event::Strike { frame } => put(3.0, *frame, &[]),
            Event::MicPlay { frame, clip, start, dur, amp, rate, tone, pan, stretch, grain, drive, snap, gain, sweep, spot, tune, rev, droop, soft } => {
                put(4.0, *frame, &[*clip as f64, *start as f64, *dur as f64, *amp as f64, *rate as f64, *tone as f64, *pan as f64, *stretch as f64, *grain as f64, *drive as f64, *snap as f64, *gain as f64, *sweep as f64, *spot as f64, *tune as f64, *rev as f64, *droop as f64, *soft as f64])
            }
            Event::NewsPlay { frame, clip, start, dur, rate, freqs, breath, pulse, pulse_hz, pan, x } => put(
                5.0,
                *frame,
                &[
                    *clip as f64, *start as f64, *dur as f64, *rate as f64,
                    freqs[0] as f64, freqs[1] as f64, freqs[2] as f64, freqs[3] as f64,
                    *breath as f64, *pulse as f64, *pulse_hz as f64, *pan as f64,
                    x.formant as f64, x.att as f64, x.rel as f64, x.voiced as f64,
                    x.hold as f64, x.hold_hz as f64, x.tail as f64, x.ens as f64,
                ],
            ),
            Event::TapeSeek { frame, pos } => put(6.0, *frame, &[*pos as f64]),
            Event::Tone { kind, a, b, level, bypass, dur } => {
                put(7.0, 0, &[*kind as f64, *a as f64, *b as f64, *level as f64, if *bypass { 1.0 } else { 0.0 }, *dur as f64])
            }
            Event::ToneSet { key, value } => put(8.0, 0, &[*key as f64, *value as f64]),
            Event::ToneStop => put(9.0, 0, &[]),
            Event::DevIn { strip, freq, level } => put(10.0, 0, &[*strip as f64, *freq as f64, *level as f64]),
            Event::Beat { frame } => put(11.0, *frame, &[]),
            Event::Panic => put(12.0, 0, &[]),
            Event::Gate { frame } => put(13.0, *frame, &[]),
        }
    }

    /// The event at the head of `buf`, and how many numbers it took.
    pub fn decode(buf: &[f64]) -> Option<(Event, usize)> {
        if buf.len() < 3 {
            return None;
        }
        let n = buf[2] as usize;
        if buf.len() < 3 + n {
            return None;
        }
        let frame = buf[1].max(0.0) as u64;
        let a = &buf[3..3 + n];
        let g = |i: usize| -> f32 { a.get(i).copied().unwrap_or(0.0) as f32 };
        let ev = match buf[0] as i32 {
            0 => Event::Ctl { frame, id: g(0) as u16, value: g(1) },
            1 => {
                let mut p = note_args();
                for (i, v) in p.iter_mut().enumerate() {
                    if let Some(x) = a.get(i + 1) {
                        *v = *x as f32;
                    }
                }
                Event::Note { frame, voice: g(0) as u8, p }
            }
            2 => Event::Duck { frame },
            3 => Event::Strike { frame },
            4 => Event::MicPlay { frame, clip: g(0) as u16, start: g(1), dur: g(2), amp: g(3), rate: g(4), tone: g(5), pan: g(6), stretch: g(7), grain: g(8), drive: g(9), snap: g(10), gain: g(11), sweep: g(12), spot: g(13), tune: g(14), rev: g(15), droop: g(16), soft: g(17) },
            5 => Event::NewsPlay {
                frame,
                clip: g(0) as u16,
                start: g(1),
                dur: g(2),
                rate: g(3),
                freqs: [g(4), g(5), g(6), g(7)],
                breath: g(8),
                pulse: g(9),
                pulse_hz: g(10),
                pan: g(11),
                x: if n >= 20 {
                    NewsExtra { formant: g(12), att: g(13), rel: g(14), voiced: g(15), hold: g(16), hold_hz: g(17), tail: g(18), ens: g(19) }
                } else {
                    NewsExtra::default()
                },
            },
            6 => Event::TapeSeek { frame, pos: g(0) },
            7 => Event::Tone { kind: g(0) as u8, a: g(1), b: g(2), level: g(3), bypass: g(4) > 0.5, dur: g(5) },
            8 => Event::ToneSet { key: g(0) as u8, value: g(1) },
            9 => Event::ToneStop,
            10 => Event::DevIn { strip: g(0) as u16, freq: g(1), level: g(2) },
            11 => Event::Beat { frame },
            12 => Event::Panic,
            13 => Event::Gate { frame },
            14 => Event::MicSynth { frame, clip: g(0) as u16, spot: g(1), freq: g(2), dur: g(3), amp: g(4), pan: g(5), gain: g(6) },
            _ => return None,
        };
        Some((ev, 3 + n))
    }
}
