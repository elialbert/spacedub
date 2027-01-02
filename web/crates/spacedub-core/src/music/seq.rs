//! The sequencer: plays a riddim on the band, in step with the clock. A
//! port of `engine/seq.scd`.
//!
//! Where the music is, is a function of the time and nothing else. A bar
//! number is (now - the riddim's start) / the length of a bar, so starting
//! the band joins the riddim wherever it has got to. Notes are sent to the
//! engine a little ahead, stamped with the frame they should sound at.
//!
//! The band is stopped when the machine starts.

use std::f64::consts::TAU;
use crate::controller::{jnum, jstr, Controller};
use crate::events::{note_args, np, voice, Event, NoteArgs};
use crate::music::conductor::{tease_from, Hook, Story};
use crate::music::riddim::{Bar, Mode, Pattern, Riddim, Skeleton, NOTE_NAMES};
use crate::prng::{self, clip, dbamp, midicps, round_to, seed_mix, Rng};
use std::rc::Rc;

const LOOKAHEAD: f64 = 0.15;
/// Every note is sent this far ahead of its step.
pub(crate) const LATENCY: f64 = 0.05;
/// A step this far past can still sound on time (a note needs 10 ms).
const LATE: f64 = LATENCY - 0.01;
/// The clicks' and taps' levels: set by measurement so that each peaks 12
/// to 16 dB under the snare.
const MICRO_PING: f64 = 0.48;

// House (the Lab's House section; see `play_step`). Each table is of
// figures two bars long, the step counted 0 to 31.
/// [step, drum, level]: 0 the low conga, 1 the high one, 2 a slap, 3 a tom.
/// Machine percussion (`x_machine_perc`): [step, sound, level], 0 the
/// cowbell, 1 the clave, 2 to 4 the low, the middle and the high tom.
const MPERC_PATS: [&[[f64; 3]]; 4] = [
    &[[2.0, 0.0, 0.8], [6.0, 0.0, 0.6], [10.0, 0.0, 0.8], [13.0, 0.0, 0.5], [18.0, 0.0, 0.8], [22.0, 0.0, 0.6], [26.0, 0.0, 0.8], [28.0, 4.0, 0.7], [29.0, 3.0, 0.8], [30.0, 2.0, 0.9]],
    &[[0.0, 1.0, 0.9], [6.0, 1.0, 0.8], [12.0, 1.0, 0.9], [14.0, 0.0, 0.5], [20.0, 1.0, 0.8], [24.0, 1.0, 0.9], [30.0, 0.0, 0.6]],
    &[[4.0, 0.0, 0.7], [12.0, 0.0, 0.7], [20.0, 0.0, 0.7], [24.0, 4.0, 0.8], [26.0, 4.0, 0.6], [27.0, 3.0, 0.8], [29.0, 3.0, 0.6], [30.0, 2.0, 0.9]],
    &[[0.0, 1.0, 0.9], [3.0, 1.0, 0.7], [7.0, 1.0, 0.8], [10.0, 1.0, 0.7], [12.0, 1.0, 0.9], [16.0, 2.0, 0.7], [19.0, 3.0, 0.6], [22.0, 1.0, 0.8], [26.0, 0.0, 0.7], [28.0, 1.0, 0.8]],
];
/// Their pitches, lengths and places, and each one's level, set by
/// measurement against the congas.
const MPERC_HZ: [f64; 5] = [540.0, 2500.0, 200.0, 265.0, 350.0];
const MPERC_DECAY: [f64; 5] = [0.25, 0.03, 0.28, 0.22, 0.17];
const MPERC_PAN: [f32; 5] = [0.28, -0.35, -0.3, 0.0, 0.3];
const MPERC_LEVEL: [f64; 5] = [1.25, 0.77, 0.8, 0.72, 0.62];
const CONGA_PATS: [&[[f64; 3]]; 4] = [
    &[[3.0, 1.0, 0.8], [6.0, 0.0, 0.7], [10.0, 1.0, 0.9], [11.0, 1.0, 0.5], [14.0, 0.0, 0.8], [19.0, 1.0, 0.8], [22.0, 0.0, 0.7], [25.0, 2.0, 0.6], [27.0, 1.0, 0.9], [30.0, 0.0, 0.8]],
    &[[2.0, 0.0, 0.7], [5.0, 1.0, 0.8], [7.0, 1.0, 0.5], [10.0, 0.0, 0.8], [13.0, 1.0, 0.9], [15.0, 2.0, 0.5], [18.0, 0.0, 0.7], [21.0, 1.0, 0.8], [26.0, 0.0, 0.8], [29.0, 1.0, 0.9], [31.0, 1.0, 0.5]],
    &[[6.0, 1.0, 0.9], [7.0, 1.0, 0.5], [11.0, 0.0, 0.8], [14.0, 1.0, 0.7], [22.0, 1.0, 0.9], [23.0, 1.0, 0.5], [26.0, 3.0, 0.9], [29.0, 3.0, 0.7], [30.0, 0.0, 0.8]],
    &[[1.0, 2.0, 0.5], [3.0, 1.0, 0.9], [6.0, 0.0, 0.8], [9.0, 1.0, 0.6], [11.0, 1.0, 0.9], [14.0, 0.0, 0.7], [17.0, 2.0, 0.5], [19.0, 1.0, 0.9], [22.0, 0.0, 0.8], [27.0, 3.0, 0.8], [30.0, 3.0, 0.9]],
];
/// [step, length in steps, weight, which shift]: the chord riffs, from the
/// barest to the busiest. A hit plays when its weight is at least 1 less
/// the dial.
pub(crate) const HOUSE_RIFFS: [&[[f64; 4]]; 8] = [
    &[[6.0, 2.0, 1.0, 0.0], [22.0, 2.0, 1.0, 0.0], [30.0, 1.5, 0.5, 1.0]],
    &[[3.0, 5.0, 1.0, 0.0], [11.0, 4.0, 0.8, 1.0], [19.0, 5.0, 1.0, 0.0], [27.0, 3.0, 0.7, 2.0]],
    &[[0.0, 2.5, 1.0, 0.0], [3.0, 2.5, 1.0, 0.0], [6.0, 2.0, 0.8, 0.0], [16.0, 2.5, 1.0, 1.0], [19.0, 2.5, 1.0, 1.0], [22.0, 2.0, 0.8, 2.0], [27.0, 1.5, 0.5, 0.0]],
    &[[2.0, 1.5, 1.0, 0.0], [6.0, 1.5, 0.7, 0.0], [10.0, 1.5, 1.0, 0.0], [14.0, 1.5, 0.6, 1.0], [18.0, 1.5, 1.0, 0.0], [22.0, 1.5, 0.7, 0.0], [26.0, 1.5, 1.0, 2.0], [30.0, 1.5, 0.5, 1.0]],
    &[[0.0, 2.0, 1.0, 0.0], [3.0, 2.0, 0.8, 0.0], [6.0, 2.0, 1.0, 0.0], [9.0, 2.0, 0.6, 0.0], [12.0, 2.0, 0.9, 1.0], [16.0, 2.0, 1.0, 0.0], [19.0, 2.0, 0.8, 0.0], [22.0, 2.0, 1.0, 2.0], [25.0, 2.0, 0.6, 2.0], [28.0, 2.0, 0.9, 1.0]],
    &[[0.0, 2.0, 1.0, 0.0], [2.0, 1.5, 0.7, 0.0], [5.0, 2.0, 1.0, 0.0], [7.0, 2.0, 0.8, 0.0], [10.0, 2.0, 1.0, 1.0], [12.0, 3.0, 0.9, 1.0], [16.0, 2.0, 1.0, 0.0], [18.0, 1.5, 0.7, 0.0], [21.0, 2.0, 1.0, 0.0], [23.0, 2.0, 0.8, 2.0], [26.0, 2.0, 1.0, 2.0], [28.0, 3.0, 0.9, 1.0]],
    // The rave stabs (`x_rave`): three stabs and a rest, and stabs in pairs.
    &[[0.0, 1.5, 1.0, 0.0], [3.0, 1.5, 1.0, 0.0], [6.0, 1.5, 1.0, 1.0], [12.0, 1.5, 0.6, 0.0], [16.0, 1.5, 1.0, 0.0], [19.0, 1.5, 1.0, 0.0], [22.0, 1.5, 1.0, 2.0], [28.0, 1.5, 0.6, 1.0], [30.0, 1.2, 0.5, 0.0]],
    &[[2.0, 1.0, 1.0, 0.0], [3.0, 1.0, 0.8, 0.0], [10.0, 1.0, 1.0, 1.0], [11.0, 1.0, 0.8, 1.0], [18.0, 1.0, 1.0, 0.0], [19.0, 1.0, 0.8, 0.0], [26.0, 1.0, 1.0, 2.0], [27.0, 1.0, 0.8, 2.0], [30.0, 1.0, 0.5, 1.0], [31.0, 1.0, 0.5, 1.0]],
];
const RIFF_NAMES: [&str; 8] = ["a single stab", "long chords", "three-three-two", "offbeat stabs", "dotted", "piano riff", "rave stabs", "stabs in pairs"];
/// [step, length, note of the pentatonic, vowel].
const VOX_PATS: [&[[f64; 4]]; 4] = [
    &[[3.0, 1.5, 0.0, 0.0], [6.0, 1.0, 0.0, 0.0], [19.0, 1.5, 0.0, 0.0], [22.0, 2.0, 2.0, 1.0]],
    &[[10.0, 1.0, 0.0, 0.0], [11.0, 1.0, 0.0, 2.0], [14.0, 2.0, 1.0, 0.0], [30.0, 1.5, 0.0, 1.0]],
    &[[2.0, 1.0, 2.0, 0.0], [5.0, 1.0, 0.0, 0.0], [8.0, 2.0, 0.0, 1.0], [26.0, 1.0, 0.0, 0.0], [27.0, 1.0, 0.0, 2.0]],
    &[[7.0, 1.0, 0.0, 0.0], [15.0, 1.0, 0.0, 0.0], [23.0, 1.0, 0.0, 0.0], [30.0, 1.0, 2.0, 1.0], [31.0, 1.0, 0.0, 0.0]],
];
// The break ("Jungle and drum and bass" in spec.md; see `play_step`).
/// [slot of 32, voice, weight, level]: the six breaks, from the plainest to
/// the busiest. A voice is 0 the kick, 1 the snare, 2 a ghost (the snare,
/// soft and dull), 3 a closed hat, 4 the ride, 5 an open hat. A hit plays
/// when its weight is at least 1 less the dial. Written from the shape of
/// the styles and from no record.
pub const BREAKS: [&[[f64; 4]]; 12] = [
    // halftime
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 3.0, 0.6, 0.5], [2.0, 3.0, 0.5, 0.38], [4.0, 3.0, 0.6, 0.5], [6.0, 0.0, 0.6, 0.6], [6.0, 3.0, 0.5, 0.38], [8.0, 1.0, 1.0, 1.0], [8.0, 3.0, 0.6, 0.5], [10.0, 3.0, 0.5, 0.38], [12.0, 3.0, 0.6, 0.5], [14.0, 2.0, 0.5, 0.34], [14.0, 3.0, 0.5, 0.38], [16.0, 0.0, 1.0, 1.0], [16.0, 3.0, 0.6, 0.5], [18.0, 3.0, 0.5, 0.38], [19.0, 0.0, 0.6, 0.6], [20.0, 3.0, 0.6, 0.5], [22.0, 3.0, 0.5, 0.38], [24.0, 1.0, 1.0, 1.0], [24.0, 3.0, 0.6, 0.5], [26.0, 3.0, 0.5, 0.38], [28.0, 5.0, 0.5, 0.55], [30.0, 2.0, 0.4, 0.26], [30.0, 3.0, 0.5, 0.38]],
    // two-step
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 3.0, 0.5, 0.34], [2.0, 3.0, 0.6, 0.58], [4.0, 1.0, 1.0, 1.0], [4.0, 3.0, 0.5, 0.34], [6.0, 3.0, 0.6, 0.58], [8.0, 3.0, 0.5, 0.34], [10.0, 0.0, 0.8, 0.85], [10.0, 3.0, 0.6, 0.58], [12.0, 1.0, 1.0, 1.0], [12.0, 3.0, 0.5, 0.34], [14.0, 3.0, 0.6, 0.58], [15.0, 2.0, 0.5, 0.34], [16.0, 0.0, 1.0, 1.0], [16.0, 3.0, 0.5, 0.34], [18.0, 3.0, 0.6, 0.58], [20.0, 1.0, 1.0, 1.0], [20.0, 3.0, 0.5, 0.34], [22.0, 3.0, 0.6, 0.58], [24.0, 3.0, 0.5, 0.34], [26.0, 0.0, 0.8, 0.85], [26.0, 3.0, 0.6, 0.58], [28.0, 1.0, 1.0, 1.0], [28.0, 3.0, 0.5, 0.34], [30.0, 3.0, 0.6, 0.58], [31.0, 2.0, 0.4, 0.26]],
    // roller
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 3.0, 0.6, 0.5], [1.0, 3.0, 0.4, 0.26], [2.0, 3.0, 0.6, 0.5], [3.0, 3.0, 0.4, 0.26], [4.0, 1.0, 1.0, 1.0], [4.0, 3.0, 0.6, 0.5], [5.0, 3.0, 0.4, 0.26], [6.0, 3.0, 0.6, 0.5], [7.0, 2.0, 0.5, 0.34], [7.0, 3.0, 0.4, 0.26], [8.0, 3.0, 0.6, 0.5], [9.0, 3.0, 0.4, 0.26], [10.0, 0.0, 0.8, 0.85], [10.0, 3.0, 0.6, 0.5], [11.0, 3.0, 0.4, 0.26], [12.0, 1.0, 1.0, 1.0], [12.0, 3.0, 0.6, 0.5], [13.0, 3.0, 0.4, 0.26], [14.0, 2.0, 0.4, 0.26], [14.0, 3.0, 0.6, 0.5], [15.0, 3.0, 0.4, 0.26], [16.0, 0.0, 1.0, 1.0], [16.0, 3.0, 0.6, 0.5], [17.0, 3.0, 0.4, 0.26], [18.0, 3.0, 0.6, 0.5], [19.0, 3.0, 0.4, 0.26], [20.0, 1.0, 1.0, 1.0], [20.0, 3.0, 0.6, 0.5], [21.0, 3.0, 0.4, 0.26], [22.0, 0.0, 0.8, 0.85], [22.0, 3.0, 0.6, 0.5], [23.0, 2.0, 0.3, 0.3], [23.0, 3.0, 0.4, 0.26], [24.0, 3.0, 0.6, 0.5], [25.0, 3.0, 0.4, 0.26], [26.0, 0.0, 0.7, 0.85], [26.0, 3.0, 0.6, 0.5], [27.0, 3.0, 0.4, 0.26], [28.0, 1.0, 1.0, 1.0], [28.0, 3.0, 0.6, 0.5], [29.0, 3.0, 0.4, 0.26], [30.0, 2.0, 0.5, 0.34], [30.0, 3.0, 0.6, 0.5], [31.0, 3.0, 0.4, 0.26]],
    // shuffle
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 3.0, 0.45, 0.26], [1.0, 3.0, 0.6, 0.5], [2.0, 3.0, 0.45, 0.26], [3.0, 3.0, 0.6, 0.5], [4.0, 1.0, 1.0, 1.0], [4.0, 3.0, 0.45, 0.26], [5.0, 3.0, 0.6, 0.5], [6.0, 3.0, 0.45, 0.26], [7.0, 3.0, 0.6, 0.5], [8.0, 3.0, 0.45, 0.26], [9.0, 3.0, 0.6, 0.5], [10.0, 0.0, 0.8, 0.85], [10.0, 3.0, 0.45, 0.26], [11.0, 3.0, 0.6, 0.5], [12.0, 1.0, 1.0, 1.0], [12.0, 3.0, 0.45, 0.26], [13.0, 2.0, 0.5, 0.34], [13.0, 3.0, 0.6, 0.5], [14.0, 3.0, 0.45, 0.26], [15.0, 3.0, 0.6, 0.5], [16.0, 0.0, 1.0, 1.0], [16.0, 3.0, 0.45, 0.26], [17.0, 3.0, 0.6, 0.5], [18.0, 3.0, 0.45, 0.26], [19.0, 0.0, 0.8, 0.85], [19.0, 3.0, 0.6, 0.5], [20.0, 1.0, 1.0, 1.0], [20.0, 3.0, 0.45, 0.26], [21.0, 3.0, 0.6, 0.5], [22.0, 3.0, 0.45, 0.26], [23.0, 3.0, 0.6, 0.5], [24.0, 3.0, 0.45, 0.26], [25.0, 3.0, 0.6, 0.5], [26.0, 0.0, 0.7, 0.85], [26.0, 3.0, 0.45, 0.26], [27.0, 3.0, 0.6, 0.5], [28.0, 1.0, 1.0, 1.0], [28.0, 3.0, 0.45, 0.26], [29.0, 2.0, 0.4, 0.26], [29.0, 3.0, 0.6, 0.5], [30.0, 3.0, 0.45, 0.26], [31.0, 3.0, 0.6, 0.5]],
    // funk break
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 4.0, 0.6, 0.46], [2.0, 0.0, 0.8, 0.85], [2.0, 4.0, 0.5, 0.36], [4.0, 1.0, 1.0, 1.0], [4.0, 4.0, 0.6, 0.46], [6.0, 4.0, 0.5, 0.36], [7.0, 2.0, 0.5, 0.34], [8.0, 4.0, 0.6, 0.46], [9.0, 2.0, 0.4, 0.26], [10.0, 0.0, 0.7, 0.85], [10.0, 4.0, 0.5, 0.36], [11.0, 0.0, 0.8, 0.85], [12.0, 1.0, 1.0, 1.0], [12.0, 4.0, 0.6, 0.46], [14.0, 4.0, 0.5, 0.36], [15.0, 2.0, 0.3, 0.3], [16.0, 0.0, 1.0, 1.0], [16.0, 4.0, 0.6, 0.46], [18.0, 0.0, 0.8, 0.85], [18.0, 4.0, 0.5, 0.36], [20.0, 1.0, 1.0, 1.0], [20.0, 4.0, 0.6, 0.46], [22.0, 4.0, 0.5, 0.36], [23.0, 2.0, 0.5, 0.34], [24.0, 4.0, 0.6, 0.46], [25.0, 2.0, 0.4, 0.26], [26.0, 0.0, 0.7, 0.85], [26.0, 4.0, 0.5, 0.36], [28.0, 2.0, 0.3, 0.3], [28.0, 4.0, 0.6, 0.46], [30.0, 1.0, 1.0, 1.0], [30.0, 4.0, 0.5, 0.36]],
    // tearout
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 4.0, 0.6, 0.46], [2.0, 4.0, 0.5, 0.36], [4.0, 1.0, 1.0, 1.0], [4.0, 4.0, 0.6, 0.46], [6.0, 0.0, 0.8, 0.85], [6.0, 4.0, 0.5, 0.36], [7.0, 2.0, 0.5, 0.34], [8.0, 4.0, 0.6, 0.46], [9.0, 2.0, 0.4, 0.26], [10.0, 0.0, 0.7, 0.85], [10.0, 4.0, 0.5, 0.36], [12.0, 1.0, 1.0, 1.0], [12.0, 4.0, 0.6, 0.46], [14.0, 5.0, 0.5, 0.55], [15.0, 1.0, 0.7, 0.8], [16.0, 0.0, 1.0, 1.0], [16.0, 4.0, 0.6, 0.46], [18.0, 4.0, 0.5, 0.36], [20.0, 1.0, 1.0, 1.0], [20.0, 4.0, 0.6, 0.46], [22.0, 0.0, 0.7, 0.85], [22.0, 4.0, 0.5, 0.36], [23.0, 2.0, 0.3, 0.3], [24.0, 4.0, 0.6, 0.46], [25.0, 2.0, 0.5, 0.34], [26.0, 4.0, 0.5, 0.36], [27.0, 0.0, 0.8, 0.85], [28.0, 1.0, 1.0, 1.0], [28.0, 4.0, 0.6, 0.46], [30.0, 5.0, 0.5, 0.55], [31.0, 1.0, 0.7, 0.8]],
    // The second set (`x_break_set`; "New ground", batch 4): six more that
    // the same dial picks from with the switch on. Two more voices: 7 a
    // clap, and 8 to 10 the low, the middle and the high tom of the machine
    // percussion. A slot may be a part of one (the footwork in threes).
    // The boom bap's kick goes with the bass: see `play_step`.
    // boom bap
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 3.0, 0.6, 0.5], [2.0, 3.0, 0.5, 0.36], [4.0, 1.0, 1.0, 1.0], [4.0, 3.0, 0.6, 0.5], [6.0, 3.0, 0.5, 0.36], [7.0, 0.0, 0.8, 0.85], [7.0, 2.0, 0.4, 0.26], [8.0, 3.0, 0.6, 0.5], [10.0, 0.0, 0.6, 0.7], [10.0, 3.0, 0.5, 0.36], [11.0, 3.0, 0.4, 0.26], [12.0, 1.0, 1.0, 1.0], [12.0, 3.0, 0.6, 0.5], [14.0, 3.0, 0.5, 0.36], [15.0, 2.0, 0.4, 0.26], [16.0, 0.0, 1.0, 1.0], [16.0, 3.0, 0.6, 0.5], [18.0, 3.0, 0.5, 0.36], [19.0, 0.0, 0.6, 0.7], [20.0, 1.0, 1.0, 1.0], [20.0, 3.0, 0.6, 0.5], [22.0, 3.0, 0.5, 0.36], [23.0, 0.0, 0.8, 0.85], [23.0, 2.0, 0.4, 0.26], [24.0, 3.0, 0.6, 0.5], [25.0, 2.0, 0.4, 0.26], [26.0, 3.0, 0.5, 0.36], [28.0, 1.0, 1.0, 1.0], [28.0, 3.0, 0.6, 0.5], [30.0, 5.0, 0.5, 0.5]],
    // electro
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 3.0, 0.6, 0.5], [1.0, 3.0, 0.4, 0.3], [2.0, 3.0, 0.6, 0.5], [3.0, 3.0, 0.4, 0.3], [4.0, 1.0, 1.0, 1.0], [4.0, 3.0, 0.6, 0.5], [5.0, 3.0, 0.4, 0.3], [6.0, 0.0, 0.8, 0.85], [6.0, 3.0, 0.6, 0.5], [7.0, 3.0, 0.4, 0.3], [8.0, 3.0, 0.6, 0.5], [9.0, 3.0, 0.4, 0.3], [10.0, 0.0, 0.8, 0.85], [10.0, 3.0, 0.6, 0.5], [11.0, 3.0, 0.4, 0.3], [12.0, 1.0, 1.0, 1.0], [12.0, 3.0, 0.6, 0.5], [13.0, 3.0, 0.4, 0.3], [14.0, 5.0, 0.5, 0.55], [15.0, 3.0, 0.4, 0.3], [16.0, 0.0, 1.0, 1.0], [16.0, 3.0, 0.6, 0.5], [17.0, 3.0, 0.4, 0.3], [18.0, 3.0, 0.6, 0.5], [19.0, 3.0, 0.4, 0.3], [20.0, 1.0, 1.0, 1.0], [20.0, 3.0, 0.6, 0.5], [21.0, 3.0, 0.4, 0.3], [22.0, 0.0, 0.8, 0.85], [22.0, 3.0, 0.6, 0.5], [23.0, 3.0, 0.4, 0.3], [24.0, 3.0, 0.6, 0.5], [25.0, 3.0, 0.4, 0.3], [26.0, 0.0, 0.8, 0.85], [26.0, 3.0, 0.6, 0.5], [27.0, 3.0, 0.4, 0.3], [28.0, 1.0, 1.0, 1.0], [28.0, 3.0, 0.6, 0.5], [29.0, 3.0, 0.4, 0.3], [30.0, 5.0, 0.5, 0.55], [31.0, 0.0, 0.6, 0.7]],
    // dembow
    &[[0.0, 0.0, 1.0, 1.0], [0.0, 3.0, 0.5, 0.3], [2.0, 3.0, 0.5, 0.5], [3.0, 1.0, 0.8, 0.85], [4.0, 0.0, 0.9, 0.9], [4.0, 3.0, 0.5, 0.3], [6.0, 1.0, 1.0, 1.0], [6.0, 3.0, 0.5, 0.5], [8.0, 0.0, 1.0, 1.0], [8.0, 3.0, 0.5, 0.3], [10.0, 3.0, 0.5, 0.5], [11.0, 1.0, 0.8, 0.85], [12.0, 0.0, 0.9, 0.9], [12.0, 3.0, 0.5, 0.3], [14.0, 1.0, 1.0, 1.0], [14.0, 3.0, 0.5, 0.5], [15.0, 3.0, 0.4, 0.26], [16.0, 0.0, 1.0, 1.0], [16.0, 3.0, 0.5, 0.3], [18.0, 3.0, 0.5, 0.5], [19.0, 1.0, 0.8, 0.85], [20.0, 0.0, 0.9, 0.9], [20.0, 3.0, 0.5, 0.3], [22.0, 1.0, 1.0, 1.0], [22.0, 3.0, 0.5, 0.5], [24.0, 0.0, 1.0, 1.0], [24.0, 3.0, 0.5, 0.3], [26.0, 3.0, 0.5, 0.5], [27.0, 1.0, 0.8, 0.85], [28.0, 0.0, 0.9, 0.9], [28.0, 3.0, 0.5, 0.3], [30.0, 1.0, 1.0, 1.0], [30.0, 3.0, 0.5, 0.5], [31.0, 2.0, 0.4, 0.3]],
    // grime
    &[[0.0, 0.0, 1.0, 1.0], [2.0, 3.0, 0.5, 0.4], [3.0, 0.0, 0.8, 0.85], [6.0, 3.0, 0.5, 0.4], [8.0, 1.0, 1.0, 1.0], [10.0, 0.0, 0.8, 0.85], [13.0, 7.0, 0.7, 0.8], [14.0, 3.0, 0.5, 0.4], [16.0, 0.0, 1.0, 1.0], [18.0, 3.0, 0.5, 0.4], [19.0, 0.0, 0.8, 0.85], [22.0, 5.0, 0.5, 0.5], [24.0, 1.0, 1.0, 1.0], [27.0, 0.0, 0.7, 0.8], [28.0, 7.0, 0.7, 0.8], [30.0, 7.0, 0.6, 0.7]],
    // footwork
    &[[0.0, 0.0, 1.0, 1.0], [2.0, 3.0, 0.5, 0.34], [3.0, 0.0, 0.8, 0.85], [4.0, 7.0, 1.0, 1.0], [6.0, 0.0, 0.8, 0.85], [8.0, 3.0, 0.5, 0.34], [10.0, 0.0, 0.8, 0.85], [12.0, 7.0, 1.0, 1.0], [13.0, 0.0, 0.7, 0.8], [14.0, 3.0, 0.5, 0.34], [16.0, 0.0, 1.0, 1.0], [18.0, 3.0, 0.5, 0.34], [19.0, 0.0, 0.8, 0.85], [20.0, 7.0, 1.0, 1.0], [22.0, 0.0, 0.8, 0.85], [24.0, 3.0, 0.5, 0.34], [26.0, 0.0, 0.8, 0.85], [27.0, 10.0, 0.6, 0.7], [28.0, 7.0, 1.0, 1.0], [29.0, 0.0, 0.7, 0.8], [30.0, 9.0, 0.6, 0.75], [31.0, 8.0, 0.6, 0.8]],
    // footwork in threes: written in twenty-four slots, stretched over the thirty-two
    &[[0.0 * 4.0 / 3.0, 0.0, 1.0, 1.0], [1.0 * 4.0 / 3.0, 3.0, 0.5, 0.34], [2.0 * 4.0 / 3.0, 0.0, 0.8, 0.85], [3.0 * 4.0 / 3.0, 7.0, 1.0, 1.0], [5.0 * 4.0 / 3.0, 0.0, 0.8, 0.85], [7.0 * 4.0 / 3.0, 3.0, 0.5, 0.34], [8.0 * 4.0 / 3.0, 0.0, 0.8, 0.85], [9.0 * 4.0 / 3.0, 7.0, 1.0, 1.0], [10.0 * 4.0 / 3.0, 0.0, 0.7, 0.8], [12.0 * 4.0 / 3.0, 0.0, 1.0, 1.0], [13.0 * 4.0 / 3.0, 3.0, 0.5, 0.34], [14.0 * 4.0 / 3.0, 0.0, 0.8, 0.85], [15.0 * 4.0 / 3.0, 7.0, 1.0, 1.0], [17.0 * 4.0 / 3.0, 0.0, 0.8, 0.85], [18.0 * 4.0 / 3.0, 10.0, 0.6, 0.7], [19.0 * 4.0 / 3.0, 9.0, 0.6, 0.75], [20.0 * 4.0 / 3.0, 0.0, 0.8, 0.85], [21.0 * 4.0 / 3.0, 7.0, 1.0, 1.0], [22.0 * 4.0 / 3.0, 0.0, 0.7, 0.8], [23.0 * 4.0 / 3.0, 8.0, 0.6, 0.8]],
];
pub const BREAK_NAMES: [&str; 12] = ["halftime", "two-step", "roller", "shuffle", "funk break", "tearout", "boom bap", "electro", "dembow", "grime", "footwork", "footwork in threes"];

/// Which of the six breaks a riddim plays: the dial picks a neighbouring
/// pair and the seed one of the two (a fifth of the dial apart they are
/// one table each).
/// (With `x_break_set` on, `set`, the same choice from the second six: 6
/// to 11.)
pub fn break_kind(seed: f64, dial: f64, set: bool) -> usize {
    (((dial * 5.0) + 0.01 + (hash(seed, 0.0, 283.0) * 0.98)).floor() as i64).clamp(0, 5) as usize + if set { 6 } else { 0 }
}
/// Switch-up: the next of its six while the second phrase plays.
pub fn next_break(kind: usize, sw: bool) -> usize {
    if sw { ((kind + 1) % 6) + ((kind / 6) * 6) } else { kind }
}

/// One cycle of the break as it is played, after the chop: each hit is
/// [slot (a half slot after a stutter or a rush), voice, level, weight,
/// semitones]. Voice 6 is the crash. A cycle is thirty-two slots: one bar
/// at double time, two otherwise. `mode` is the builds': 0 as the dials
/// say, 1 clean and whole (after a drop), 2 cut by the dial's own odds
/// (the end of a build), 3 the same with no hole (a breath follows).
/// It depends on nothing but what it is given: the sequencer plays it and
/// the conductor aims throws by it.
pub fn break_bar(seed: f64, cycle: i64, kind: usize, x: f64, chop: f64, mode: u8) -> Vec<[f64; 5]> {
    let least = if mode == 1 { 0.0 } else { 1.0 - x };
    let mut hits: Vec<[f64; 5]> = BREAKS[kind.min(11)].iter().filter(|e| (e[2] + 0.001) >= least).map(|e| [e[0], e[1], e[3], e[2], 0.0]).collect();
    // (The funk break and the tearout have a crash on the one of every
    // eighth cycle.)
    if (4..=5).contains(&kind) && cycle.rem_euclid(8) == 0 && (mode == 1 || x >= 0.4) {
        hits.push([0.0, 6.0, 1.0, 0.6, 0.0]);
    }
    if chop <= 0.0 || mode == 1 {
        return hits;
    }
    // One number a cycle says whether it is cut and how. Never the first
    // of four; the fourth more often and the eighth nearly always.
    let h = hash(seed, cycle as f64, 281.0);
    let odds = if mode >= 2 {
        chop
    } else if cycle.rem_euclid(4) == 0 {
        0.0
    } else if cycle.rem_euclid(8) == 7 {
        chop * 0.9
    } else if cycle.rem_euclid(4) == 3 {
        chop * 0.5
    } else {
        chop * 0.15
    };
    if h >= odds {
        return hits;
    }
    let first = (((h * 61.7) % 1.0) * 7.0).floor().min(6.0) as i64;
    let mut cuts = vec![first];
    // (Over 60% of the dial two cuts may share a cycle.)
    if chop > 0.6 && ((h * 113.9) % 1.0) < ((chop - 0.6) * 1.5) {
        cuts.push((first + 1 + (((h * 271.3) % 1.0) * 6.0).floor().min(5.0) as i64) % 7);
    }
    for c in cuts {
        match c {
            // Echo: the second half replays the first.
            0 => {
                hits.retain(|e| e[1] == 6.0 || e[0] < 16.0);
                let again: Vec<[f64; 5]> = hits.iter().filter(|e| e[1] != 6.0 && e[0] < 16.0).map(|e| [e[0] + 16.0, e[1], e[2], e[3], e[4]]).collect();
                hits.extend(again);
            }
            // Turn: the third and the seventh beats change places.
            1 => {
                for e in hits.iter_mut().filter(|e| e[1] != 6.0) {
                    if e[0] >= 8.0 && e[0] < 12.0 {
                        e[0] += 16.0;
                    } else if e[0] >= 24.0 && e[0] < 28.0 {
                        e[0] -= 16.0;
                    }
                }
            }
            // Back: the last four beats in the order 8, 7, 6, 5.
            2 => {
                for e in hits.iter_mut().filter(|e| e[1] != 6.0 && e[0] >= 16.0) {
                    let s = (e[0] / 4.0).floor();
                    e[0] += (11.0 - (2.0 * s)) * 4.0;
                }
            }
            // Stutter: the last two beats are the first, four times at
            // half its length.
            3 => {
                hits.retain(|e| e[1] == 6.0 || e[0] < 24.0);
                let src: Vec<[f64; 5]> = hits.iter().filter(|e| e[1] != 6.0 && e[0] < 4.0).copied().collect();
                for k in 0..4 {
                    for e in src.iter() {
                        hits.push([24.0 + (2.0 * k as f64) + (e[0] * 0.5), e[1], e[2], e[3], e[4]]);
                    }
                }
            }
            // Rush: the last beat is four snare hits (eight over 60% of
            // the dial), each a semitone lower than the one before.
            4 => {
                hits.retain(|e| !(e[0] >= 28.0 && e[1] < 3.0));
                let nn = if chop > 0.6 { 8 } else { 4 };
                for i in 0..nn {
                    hits.push([28.0 + (i as f64 * 4.0 / nn as f64), 1.0, 0.55 + (0.45 * i as f64 / (nn - 1) as f64), 1.0, -(i as f64)]);
                }
            }
            // Hole: the last two beats are silent.
            5 => {
                if mode != 3 {
                    hits.retain(|e| e[1] == 6.0 || e[0] < 24.0);
                }
            }
            // Dip: the last two beats one and three semitones down.
            _ => {
                for e in hits.iter_mut().filter(|e| e[1] != 6.0) {
                    if e[0] >= 28.0 {
                        e[4] -= 3.0;
                    } else if e[0] >= 24.0 {
                        e[4] -= 1.0;
                    }
                }
            }
        }
    }
    hits
}

const MICRO_TAP: f64 = 0.48;
/// The pad's level at full: set by measurement against the skank.
const PAD_LEVEL: f64 = 0.3;
/// The supersaw's levels (`x_super`), each set by measurement against
/// what it takes over from: the stab, the organ's pad, and for the
/// arpeggio's pluck the acid voice.
const SUPER_LEVEL: f64 = 2.2;
const SUPER_PAD_LEVEL: f64 = 0.34;
const SUPER_PLUCK_LEVEL: f64 = 1.65;

/// A reveal asked for by hand: a visitor, and how long it stays.
#[derive(Clone, Debug)]
pub struct Visit {
    pub voice: u8,
    pub from: i64,
    pub to: i64,
    pub a: f64,
}

/// The map from a step to its time, where a dial of time is up (`x_rit`,
/// `x_lift`; "New ground", batch 8; `warpFor` in `engine/seq.scd` says the
/// whole of it): points of (step, seconds) with straight lines between,
/// a sixteenth at the riddim's tempo, the main drop, and a sixteenth
/// before it and after.
#[derive(Clone, Debug)]
pub struct Warp {
    pub pts: Vec<(f64, f64)>,
    pub base: f64,
    pub main: Option<i64>,
    pub d1: f64,
    pub d: f64,
    /// The step a glide into the next track's tempo begins on (`x_mix`).
    pub glide_from: Option<i64>,
}

#[derive(Default)]
pub struct SeqState {
    pub running: bool,
    pub riddim: Option<Rc<Riddim>>,
    pub riddim_start: f64,
    /// The length of the step being played: `base_dur` with the dials of
    /// time at rest.
    pub step_dur: f64,
    /// What an odd step is late by (the swing and the shuffle), for a
    /// grace note sent a step ahead (`visit`).
    pub swing_odd: f64,
    /// A sixteenth at the riddim's tempo.
    pub base_dur: f64,
    /// None with `x_rit` and `x_lift` at rest: then a step's time is the
    /// step times `base_dur`, as it always was.
    pub warp: Option<Rc<Warp>>,
    warp_key: Option<[f64; 11]>,
    warp_made: Option<Rc<Warp>>,
    pub next_step: i64,
    wall0: f64,
    logical0: f64,
    last_bass: Option<f64>,
    last_mid: Option<f64>,
    /// The bass has just played a flat second: the next note slides from it.
    slide_next: bool,
    /// Shifts the clock, to visit another moment.
    pub offset: f64,
    manual: Vec<Visit>,
    /// For a render: how many bars a visitor asked in by hand stays (0:
    /// its own four, as from the panel).
    pub visit_bars: i64,
    /// MORE_CREATIVE_SOUNDS.md: what the desk's new machines were last
    /// told (the chord, the returns' gate, the width), the number of the
    /// last catch, vowel and snag, and which recording and which place of
    /// it the voice as a synth plays.
    tones_now: [f64; 4],
    chop_now: Option<f64>,
    width_now: Option<f64>,
    tick_id: f64,
    ms_at: (f64, f64, f64),
    /// The flip (`x_plot_twist`): how the drums are flipped, and the step.
    flip_mode: usize,
    step_now: i64,
    /// A relay's sides (`x_relay_sides`): where the voice, the lead and
    /// the horn are put while the script has two of them trading.
    side_of: [Option<f64>; 3],
    /// A relay's waiting part (`x_relay_wide`: 1 the acid line, 2 the
    /// vocoder), and whether the vocoder has been told; the step a choir's
    /// bloom is over by (`x_stereo_blooms`); the riddim's root, for
    /// `x_just`.
    held: usize,
    hold_sent: bool,
    bloom_to: i64,
    just_root: f64,
    /// The step the tape's backwards ghost runs to.
    ghost_until: i64,
    /// How many steps in a row the bass has been out (cut, in the airlock,
    /// or with an empty bar), and whether its next note is a return.
    bass_quiet: i64,
    bass_armed: bool,
    /// For tests and for comparing the engines: notes are kept here, with
    /// their time in seconds, and not sent (see `perf`).
    pub trace: Option<Vec<(u8, f64, NoteArgs)>>,
    sent_key: Option<(f64, Option<[f64; 26]>, i64, i64)>,
    /// In the breath before a drop (`x_drop_gap`) nothing is played but
    /// the one sound that has it to itself: a note begun there on a cut
    /// strip would ring on over the drop when the strip opened.
    hush: bool,
    /// Key change (`x_key`): the copy of the riddim a step in another key
    /// is played from (the riddim, the key, the copy), and the key the
    /// tunnel is tuned to.
    keyed: Option<(Rc<Riddim>, i32, Rc<Riddim>)>,
    tuned_key: i32,
}

//          level shape open  res   grit  pulse pluck string inharm tremor swell bloom ghost attack glide
const PERSONS: [[f64; 15]; 5] = [
    [0.06, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.6, 0.3], // abyssal
    [0.5, 0.25, 0.45, 0.85, 0.0, 0.0, 0.1, 0.0, 0.0, 0.3, 0.6, 0.2, 0.1, 0.6, 1.0], // liquid
    [0.7, 0.8, 0.5, 0.2, 0.9, 0.8, 0.0, 0.0, 0.0, 0.1, 0.0, 0.7, 0.0, 0.0, 0.1], // mechanical
    [0.6, 0.15, 0.6, 0.2, 0.0, 0.0, 0.9, 0.85, 0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.3], // organic
    [0.55, 0.3, 0.7, 0.5, 0.1, 0.1, 0.0, 0.0, 0.9, 0.7, 0.4, 0.4, 0.9, 0.3, 0.6], // extraterrestrial
];

/// The bass's character at a moment: a blend of the five personalities.
#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub level: f64,
    pub shape: f64,
    pub open: f64,
    pub res: f64,
    pub grit: f64,
    pub pulse: f64,
    pub pluck: f64,
    pub string: f64,
    pub inharm: f64,
    pub tremor: f64,
    pub swell: f64,
    pub bloom: f64,
    pub ghost: f64,
    pub attack: f64,
    pub glide: f64,
}

/// Smooth noise over the bars, 0 to 1: a random value every `period` bars,
/// eased between.
fn drift(seed: f64, chan: f64, bar: f64, period: f64) -> f64 {
    let k = (bar / period).floor();
    let mut x = (bar / period) - k;
    let u = |i: f64| prng::first((seed * 13.0) + (chan * 2003.0) + (i * 6007.0));
    let a = u(k);
    let b = u(k + 1.0);
    x = x * x * (3.0 - (2.0 * x));
    a + ((b - a) * x)
}

/// A number from 0 to 1 that depends only on what it is given.
pub fn hash(seed: f64, a: f64, b: f64) -> f64 {
    prng::first((seed * 3.0) + (a * 7919.0) + (b * 104729.0) + 31.0)
}

/// A number that goes with no other (`hashM` in seq.scd). `hash` is a
/// straight line in its salt and in what it is given, so two of its
/// numbers a fixed step apart are a fixed distance apart: where the first
/// is under a threshold the second has only part of its range, and a
/// share drawn bar by bar comes in a cycle of three. This mixes the three
/// first. For a second number beside a `hash`, and for shares by bar.
pub fn hash_m(seed: f64, a: f64, b: f64) -> f64 {
    prng::first(prng::seed_mix(prng::seed_mix(seed, a), b))
}

fn at(pattern: Option<&Pattern>, bar: i64) -> &[[f64; 5]] {
    match pattern {
        Some(p) if !p.is_empty() => &p[bar.rem_euclid(p.len() as i64) as usize],
        _ => &[],
    }
}

/// Figure `i` of four of a groove palette (`x_world_rhythm`): the
/// sixteenths of a bar that sound. 0 the figures there were; 1 Brazil's;
/// 2 West Africa's bells; 3 a Gnawa lope; 4 broken beat; 5 Euclid's, five,
/// seven and nine hits spread as evenly as sixteen steps allow and begun
/// one step later every eight bars. See seq.scd.
pub fn world_fig(pal: usize, i: i64, bar: i64) -> Vec<i64> {
    let i = i.rem_euclid(4) as usize;
    if pal >= 5 {
        let k = [5i64, 7, 9, 7][i];
        let rot = bar.div_euclid(8) + i as i64;
        (0..k).map(|j| (((j * 16) / k) + rot).rem_euclid(16)).collect()
    } else {
        const FIGS: [[&[i64]; 4]; 5] = [
            [&[0, 3, 6, 8, 11, 14], &[0, 3, 6, 10, 12], &[0, 3, 6, 9, 12, 14], &[0, 3, 7, 10, 14]],
            [&[0, 3, 6, 10, 13], &[0, 2, 5, 7, 9, 12, 14], &[0, 3, 5, 7, 10, 12, 14], &[0, 2, 4, 7, 9, 11, 14]],
            [&[0, 3, 5, 7, 9, 12, 15], &[0, 3, 6, 7, 10, 13, 15], &[0, 2, 5, 7, 10, 12, 15], &[0, 3, 5, 8, 10, 13]],
            [&[0, 3, 5, 8, 11, 14], &[0, 3, 5, 8, 11, 13], &[0, 2, 5, 8, 11, 14], &[0, 3, 6, 8, 11, 14]],
            [&[0, 3, 6, 10, 13, 15], &[0, 3, 6, 9, 12], &[0, 3, 7, 10, 13], &[0, 2, 5, 8, 11, 15]],
        ];
        FIGS[pal][i].to_vec()
    }
}

/// What the evolving cell (`x_mutate`) makes of one place of a figure.
#[derive(Clone, Copy, Debug)]
pub struct Mutated {
    pub play: bool,
    pub flip: Option<f64>,
    pub ratchet: bool,
    pub soft: bool,
}

/// The melodica's hook for one reveal: two bars of [step 0 to 31,
/// semitones above the key's root, length in steps, level].
pub fn motif_of(r: &Riddim, a: f64) -> Vec<[f64; 4]> {
    motif_in(r, a, r.mode.penta())
}
/// The same on five notes given (`x_exotic_scale`).
pub fn motif_in(r: &Riddim, a: f64, penta: [f64; 5]) -> Vec<[f64; 4]> {
    let mut rn = Rng::new(seed_mix(r.seed, (a * 999983.0).floor() + 5.0));
    let all: [[f64; 5]; 6] = [
        [0.0, 6.0, 12.0, 20.0, 24.0],
        [2.0, 8.0, 14.0, 16.0, 26.0],
        [0.0, 3.0, 6.0, 16.0, 22.0],
        [4.0, 10.0, 12.0, 22.0, 28.0],
        [0.0, 8.0, 11.0, 14.0, 24.0],
        [2.0, 6.0, 16.0, 19.0, 22.0],
    ];
    let steps = all[((rn.next() * 6.0).floor() as usize).min(5)];
    let k = 3 + ((rn.next() * 3.0).floor() as usize).min(2);
    let mut idx = 2 + ((rn.next() * 3.0).floor() as i64).min(2);
    let steps = &steps[..k];
    let mut out = Vec::new();
    for (i, &st) in steps.iter().enumerate() {
        let last = i == k - 1;
        let len = if last { 7.0 } else { ((steps[i + 1] - st) - 0.5).min(6.0) };
        if i > 0 {
            idx = (idx + [-2i64, -1, -1, 1, 1, -1][((rn.next() * 6.0).floor() as usize).min(5)]).clamp(0, 6);
        }
        if last {
            // (The fifth where these five have it: on the exotic scales
            // the fourth place is the fourth or the raised fourth.)
            let fifth = penta.iter().position(|x| *x == 7.0).unwrap_or(3) as i64;
            idx = [0i64, fifth, 5][((rn.next() * 3.0).floor() as usize).min(2)];
        }
        let semi = penta[(idx % 5) as usize] + (12 * (idx / 5)) as f64;
        out.push([st, semi, len, if i == 0 { 1.0 } else { 0.75 + (rn.next() * 0.2) }]);
    }
    out
}

/// The horn's answer to that hook: one to three notes an octave under it.
pub fn answer_of(r: &Riddim, a: f64, motif: &[[f64; 4]]) -> Vec<[f64; 4]> {
    let mut rn = Rng::new(seed_mix(r.seed, (a * 999983.0).floor() + 6.0));
    let penta: [f64; 5] = r.mode.penta();
    let last_note = motif.last().unwrap();
    let start = ((last_note[0] + 2.0) / 2.0).ceil() * 2.0;
    let space = 32.0 - start;
    let k: usize = if space >= 12.0 {
        3
    } else if space >= 6.0 {
        2
    } else {
        1
    };
    let v1 = rn.next();
    let v2 = rn.next();
    let v3 = rn.next();
    let offs: Vec<f64> = if k == 3 {
        [[0.0, 3.0, 6.0], [0.0, 4.0, 6.0], [0.0, 2.0, 6.0], [0.0, 3.0, 8.0]][((v1 * 4.0).floor() as usize).min(3)].to_vec()
    } else if k == 2 {
        [[0.0, 3.0], [0.0, 4.0], [0.0, 2.0]][((v1 * 3.0).floor() as usize).min(2)].to_vec()
    } else {
        vec![0.0]
    };
    // Up to the fifth, or up to the octave.
    let target: i64 = if last_note[1].rem_euclid(12.0) == 0.0 { 3 } else { 5 };
    (0..k)
        .map(|i| {
            let last = i == k - 1;
            let st = start + offs[i];
            let idx = (target - (k - 1 - i) as i64 - if i == 0 && k > 1 && v2 < 0.4 { 1 } else { 0 }).max(0);
            let len = if last { clip(space - offs[i] + 2.0, 2.0, 7.0) } else { (offs[i + 1] - offs[i]) - 0.5 };
            [st, penta[(idx % 5) as usize] + (12 * (idx / 5)) as f64, len, if last { 1.0 } else { 0.8 + (v3 * 0.15) }]
        })
        .collect()
}

/// How one note of a phrase is played (`x_lead_feel`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phrased {
    pub gain: f64,
    pub slur: bool,
    pub slide: f64,
    pub late: f64,
    pub grace: bool,
    pub lead: f64,
}

/// The lead's phrasing (`x_lead_feel`; NEXT_GEN_SOUNDS.md, 1C): how the
/// notes of a hook (or of the horn's answer) are played as a phrase. A
/// port of `leadPhrase` in `engine/seq.scd`, which says what each part
/// is. It has a generator of its own, four numbers a note whatever comes
/// of them.
pub fn lead_phrase(r: &Riddim, a: f64, notes: &[[f64; 4]], salt: f64, feel: f64) -> Vec<Phrased> {
    let mut rn = Rng::new(seed_mix(r.seed, (a * 999983.0).floor() + salt));
    let k = notes.len();
    let arch = [0.82, 1.05, 0.92, 0.72];
    notes
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let (u1, u2, u3, u4) = (rn.next(), rn.next(), rn.next(), rn.next());
            let x = if k > 1 { i as f64 / (k - 1) as f64 * 3.0 } else { 1.0 };
            let j = (x.floor() as usize).min(2);
            let arc = arch[j] + (arch[j + 1] - arch[j]) * (x - j as f64);
            let near = i > 0 && (e[1] - notes[i.max(1) - 1][1]).abs() <= 5.0 && (e[0] - notes[i.max(1) - 1][0]) <= 4.0;
            let slur = near && u1 < 0.65 * feel;
            Phrased {
                gain: 1.0 + (arc - 1.0) * feel,
                slur,
                slide: (0.045 + 0.04 * u2) * feel,
                late: if i == 0 { 0.0 } else { u3 * 0.024 * feel },
                grace: i > 0 && i == k / 2 && !slur && u4 < 0.25 * feel,
                lead: 0.045 + 0.02 * u2,
            }
        })
        .collect()
}

/// The next note up of the riddim's five, for a grace note.
pub fn step_up(r: &Riddim, semi: f64) -> f64 {
    step_up_in(r.mode.penta(), semi)
}
/// The same on five notes given (`x_exotic_scale`: the hook is written on
/// them, and a note not in the riddim's own five was answered with the
/// second note of the bottom octave).
pub fn step_up_in(penta: [f64; 5], semi: f64) -> f64 {
    let deg: Vec<f64> = (0..20).map(|j| penta[j % 5] + (12 * (j / 5)) as f64).collect();
    deg[deg.iter().position(|d| *d == semi.round()).unwrap_or(0) + 1]
}

fn kick_var(sk: Skeleton) -> Vec<Vec<Vec<[f64; 2]>>> {
    match sk {
        Skeleton::Onedrop => vec![
            vec![vec![[8.0, 1.0], [14.0, 0.55]]],
            vec![vec![[8.0, 1.0]], vec![[8.0, 1.0], [11.0, 0.5]]],
            vec![vec![[0.0, 0.8], [8.0, 1.0]]],
            vec![vec![[8.0, 1.0], [10.0, 0.6]], vec![[8.0, 1.0]]],
        ],
        Skeleton::Rockers => vec![
            vec![vec![[0.0, 1.0], [8.0, 0.95], [14.0, 0.55]]],
            vec![vec![[0.0, 1.0], [6.0, 0.5], [8.0, 0.95]]],
            vec![vec![[0.0, 1.0], [8.0, 0.95]], vec![[0.0, 1.0], [3.0, 0.5], [8.0, 0.95], [11.0, 0.5]]],
            vec![vec![[0.0, 1.0], [4.0, 0.8], [8.0, 0.95], [12.0, 0.8]]],
        ],
        Skeleton::Steppers => vec![
            vec![vec![[0.0, 1.0], [8.0, 1.0]]],
            vec![vec![[0.0, 1.0], [4.0, 0.9], [8.0, 1.0], [12.0, 0.9], [14.0, 0.55]]],
            vec![vec![[0.0, 1.0], [4.0, 0.9], [8.0, 1.0], [12.0, 0.9]], vec![[0.0, 1.0], [4.0, 0.9], [8.0, 1.0], [11.0, 0.55], [12.0, 0.9]]],
            vec![vec![[0.0, 1.0], [4.0, 0.9], [7.0, 0.5], [8.0, 1.0], [12.0, 0.9]]],
        ],
    }
}

impl Controller {
    /// Beatless (`x_beatless`; "New ground", batch 7): a share of the lines
    /// of sixteen bars equal to the dial have no drums. At 1, none at all.
    pub fn beatless_at(&self, r: &Riddim, bar: i64) -> bool {
        let x = self.get("x_beatless");
        x > 0.0 && (x >= 1.0 || ((hash(r.seed, bar.div_euclid(16) as f64, 359.0) * 29.3) % 1.0) < x)
    }

    /// The map from a step to its time for a riddim, or None with both
    /// dials of time at rest: see `Warp`, and `warpFor` in
    /// `engine/seq.scd`.
    fn warp_for(&mut self, r: &Rc<Riddim>) -> Option<Rc<Warp>> {
        let (x_l, x_r) = (self.get("x_lift"), self.get("x_rit"));
        // Mix (`x_mix`): the tempo glides to the next track's over the
        // last bars of this one, a straight line from step to step, and
        // the track is as much longer or shorter as that makes it
        // (`Riddim::seconds`, which the timetable is laid out by).
        let glide = r.mix_out.filter(|m| m.glide && r.airlock == 0);
        if x_l <= 0.0 && x_r <= 0.0 && glide.is_none() {
            return None;
        }
        let base = 60.0 / r.bpm / 4.0;
        let all = r.bars * 16;
        let end = (r.bars - r.airlock) * 16;
        let gap = self.get("feel_gap").clamp(0.0, 1.0);
        let mut main: Option<i64> = None;
        if x_l > 0.0 {
            self.cond_ensure(r);
            main = self.main_at(r).filter(|m| *m > 0 && *m < end);
        }
        // (The wash is the conductor's. With it off the slowing runs into
        // the airlock: see `warpFor` in `engine/seq.scd`.)
        let auto = self.get("cond_auto") > 0.5;
        let key = [r.seed, r.bpm, r.bars as f64, r.airlock as f64, x_l, x_r, main.map(|m| m as f64).unwrap_or(-1.0), gap, if auto { 1.0 } else { 0.0 }, glide.map(|m| m.bpm).unwrap_or(0.0), glide.map(|m| m.bars as f64).unwrap_or(0.0)];
        if self.seq.warp_key != Some(key) {
            let (mut d1, mut d) = (base, base);
            let mut pts: Vec<(f64, f64)> = vec![(0.0, 0.0)];
            let (mut t_now, mut n_now) = (0.0f64, 0i64);
            let mut go = |n: i64, dur: f64, pts: &mut Vec<(f64, f64)>| {
                if n > n_now {
                    t_now += (n - n_now) as f64 * dur;
                    n_now = n;
                    pts.push((n as f64, t_now));
                }
                n_now
            };
            let total = end.div_euclid(16);
            let wash_len = 8.min(total.div_euclid(4)) * 16;
            let quiet = if auto { ((end - wash_len) as f64 + ((1.0 - (0.25 * gap)) * wash_len as f64)).ceil() as i64 } else { end };
            let r0 = quiet - 32;
            let mut at_n = 0;
            if let Some(m) = main {
                let e = 0.03 * x_l;
                let (a, b) = if m >= (end - m) { (e * (end - m) as f64 / m as f64, e) } else { (e, e * m as f64 / (end - m) as f64) };
                d1 = base * (1.0 + a);
                d = base * (1.0 - b);
                at_n = go(m, d1, &mut pts);
            }
            if x_r > 0.0 && all > end && r0 > at_n && quiet <= end {
                let slow = |x: f64, i: i64| 1.0 / (1.0 - (0.3 * x * ((i + 1) as f64 / 32.0).powi(2)));
                let mut extra = 0.0;
                for i in 0..32 {
                    extra += d * (slow(x_r, i) - 1.0);
                }
                let cap = 0.5 * (all - end) as f64 * base;
                let x = if extra > cap { x_r * cap / extra } else { x_r };
                go(r0, d, &mut pts);
                for i in 0..32 {
                    go(r0 + i + 1, d * slow(x, i), &mut pts);
                }
            }
            let mut glide_from = None;
            if let Some(m) = glide {
                // (From this part of the track's sixteenth to the next
                // track's, less what the lift has this part off by: the
                // bars of the glide last what the timetable says.)
                let n = (m.bars * 16).min(end - at_n);
                let to = d + (15.0 / m.bpm) - base;
                glide_from = Some(end - n);
                go(end - n, d, &mut pts);
                for i in 0..n {
                    go(end - n + i + 1, d + ((to - d) * (i as f64 + 0.5) / n as f64), &mut pts);
                }
            }
            go(end, d, &mut pts);
            if all > end {
                pts.push((all as f64, all as f64 * base));
            }
            self.seq.warp_made = Some(Rc::new(Warp { pts, base, main, d1, d, glide_from }));
            self.seq.warp_key = Some(key);
        }
        self.seq.warp_made.clone()
    }
    /// The map for the riddim the sequencer has now.
    fn seq_warp(&mut self) {
        self.seq.warp = match self.seq.riddim.clone() {
            Some(r) => self.warp_for(&r),
            None => None,
        };
    }
    /// The time of a step, in seconds from the riddim's start. With no
    /// map, the old arithmetic exactly.
    pub fn time_of(&self, n: f64) -> f64 {
        let Some(w) = &self.seq.warp else { return n * self.seq.base_dur };
        let last = *w.pts.last().unwrap();
        if n >= last.0 {
            last.1 + ((n - last.0) * w.base)
        } else if n <= 0.0 {
            n * w.base
        } else {
            let i = w.pts.iter().position(|pt| pt.0 > n).unwrap();
            let (a, b) = (w.pts[i - 1], w.pts[i]);
            a.1 + ((n - a.0) * (b.1 - a.1) / (b.0 - a.0))
        }
    }
    /// The step at a time.
    pub fn step_at(&self, t: f64) -> f64 {
        let Some(w) = &self.seq.warp else { return t / self.seq.base_dur };
        let last = *w.pts.last().unwrap();
        if t >= last.1 {
            last.0 + ((t - last.1) / w.base)
        } else if t <= 0.0 {
            t / w.base
        } else {
            let i = w.pts.iter().position(|pt| pt.1 > t).unwrap();
            let (a, b) = (w.pts[i - 1], w.pts[i]);
            a.0 + ((t - a.1) * (b.0 - a.0) / (b.1 - a.1))
        }
    }
    /// The bar the clock is in.
    fn bar_now(&self) -> i64 {
        if self.seq.warp.is_none() {
            ((self.seq_now() - self.seq.riddim_start) / (self.seq.base_dur * 16.0)).floor() as i64
        } else {
            (self.step_at(self.seq_now() - self.seq.riddim_start) / 16.0).floor() as i64
        }
    }
    /// A sixteenth of the echo's at step n: the riddim's, or under the
    /// tempo lift this part of the track's (the slowing is not in it).
    pub fn echo_dur(&self, n: i64) -> f64 {
        match &self.seq.warp {
            None => self.seq.base_dur,
            Some(w) => {
                // (Through a glide into the next track, `x_mix`, the bar's.)
                if let Some(g) = w.glide_from.filter(|g| n >= *g) {
                    let b = n.max(g).div_euclid(16) * 16;
                    return self.time_of((b + 1) as f64) - self.time_of(b as f64);
                }
                if w.main.map(|m| n < m).unwrap_or(false) {
                    w.d1
                } else {
                    w.d
                }
            }
        }
    }

    /// A clock that follows the engine's frames exactly, set from the wall
    /// clock when the band starts, so notes keep sample-exact spacing.
    pub fn seq_now(&self) -> f64 {
        self.seq.wall0 + (self.logical() - self.seq.logical0) + self.seq.offset
    }
    pub(crate) fn seq_sync(&mut self) {
        self.seq.wall0 = self.wall;
        self.seq.logical0 = self.logical();
    }

    /// How much of the bass each personality has at a bar: five shares
    /// that add up to one.
    pub fn person_weights(&self, r: &Riddim, pos: f64, lean: i32) -> [f64; 5] {
        let seed = r.seed;
        let x = clip(self.get("x_persona"), 0.0, 1.0);
        let power = if x <= 0.667 { round_to(3.0 + (6.0 * x), 0.1) } else { 7.0 * (40.0f64 / 7.0).powf((x - 0.667) * 3.0) };
        let periods = [41.0, 53.0, 67.0, 47.0, 59.0];
        let mut w = [0.0; 5];
        for i in 0..5 {
            w[i] = drift(seed, 20.0 + i as f64, pos, periods[i]);
        }
        // Above the seventh power the weights are measured against the one
        // ahead: raised that high by themselves they would all be too
        // small to divide by.
        if power <= 7.0 {
            for v in w.iter_mut() {
                *v = v.powf(power);
            }
        } else {
            let m = w.iter().cloned().fold(f64::MIN, f64::max).max(0.0001);
            for v in w.iter_mut() {
                *v = (*v / m).powf(power);
            }
        }
        if lean >= 0 {
            w[lean as usize] += 0.5;
        }
        let sum: f64 = w.iter().sum::<f64>().max(0.001);
        for v in w.iter_mut() {
            *v /= sum;
        }
        w
    }

    fn character(&self, r: &Riddim, pos: f64, lean: i32, wander: f64, crunch: f64, deep: f64) -> Character {
        let w = self.person_weights(r, pos, lean);
        let mut v = [0.0; 15];
        let far = clip(wander / 0.7, 0.0, 1.5);
        for k in 0..15 {
            let mean: f64 = PERSONS.iter().map(|p| p[k]).sum::<f64>() / 5.0;
            let mix: f64 = (0..5).map(|i| PERSONS[i][k] * w[i]).sum();
            v[k] = clip(mean + ((mix - mean) * far), 0.0, 1.0);
        }
        // The dials still count: Crunchier is more grit and more of the
        // character, Deeper closes it and pulls it back.
        Character {
            level: clip(v[0] * (0.55 + (crunch * 0.9)) * (1.25 - (deep * 0.4)), 0.0, 1.2),
            shape: v[1],
            open: clip(v[2] - ((deep - 0.65) * 0.4), 0.0, 1.0),
            res: v[3],
            grit: clip(v[4] + ((crunch - 0.5) * 0.6), 0.0, 1.0),
            pulse: v[5],
            pluck: v[6],
            string: v[7],
            inharm: v[8],
            tremor: v[9],
            swell: v[10],
            bloom: v[11],
            ghost: v[12],
            attack: v[13],
            glide: v[14],
        }
    }

    /// The kick's pattern at a bar, or None where it is the riddim's own.
    pub fn kick_for(&self, r: &Riddim, bar: i64) -> Option<Pattern> {
        let x = self.get("x_kick_ver");
        let total = (r.bars - r.airlock).max(1);
        let ver = ((bar * 3).div_euclid(total)).clamp(0, 2);
        let mut list = kick_var(r.skeleton);
        // Four on the floor and dancehall keep their four kicks: the
        // version that halves the steppers is not theirs. Nor is it with
        // Steppers (`x_steppers`) at full, where four kicks are the point.
        if r.feel.map(|f| f[9] > 0.5 || f[11] > 0.5 || f[17] >= 0.99).unwrap_or(false) {
            list.remove(0);
        }
        let seed = r.seed;
        if x <= 0.0 || ver == 0 || hash(seed, ver as f64, 91.0) >= x {
            return None;
        }
        let n = list.len();
        // (`hash_m`: with `hash` this draw went with the one above, and
        // the middle third was one variation on nearly every track.)
        let mut i = ((hash_m(seed, 1.0, 92.0) * n as f64).floor() as usize).min(n - 1);
        // The last third never has the middle third's.
        if ver == 2 {
            i = (i + 1 + ((hash_m(seed, 2.0, 92.0) * (n - 1) as f64).floor() as usize).min(n - 2)) % n;
        }
        Some(list[i].iter().map(|bar| bar.iter().map(|e| [e[0], e[1], 0.0, 0.0, 0.0]).collect::<Bar>()).collect())
    }

    /// The drums of a bar as the sequencer plays them, for the visualizer's
    /// score (VISUALIZER_SPEC.md, section 11.1, `drums`): the kick, the
    /// snare and the hats, each a list of [step of the bar, level, and for
    /// the snare its tone, for a hat its length]. It is `play_step`'s own
    /// arithmetic on the dials as they stand, read and never played: this
    /// third's kick (`kick_for`), the break in place of the written drums
    /// (`break_bar`, with the boom bap's kick on the bass's notes), no
    /// drums in a beatless line or the airlock, and the hits a half-time
    /// peak keeps. `storied` is false where the script in hand is another
    /// riddim's: then no bar is in a half-time peak or a switch-up, and
    /// the break is cut as the dials say.
    /// Not in it, and the score says of them what it said before: what the
    /// plan has out of a block, a build's cut and its roll, the
    /// conductor's mutes. And these, which are small or another voice's:
    /// the ghost notes, the pocket's pickup and breath, the rolls into the
    /// echo, the driving hats, the hats of a triplet bar, an 808 that has
    /// a kick's place, the break's swing, its toms and its crash, and the
    /// boom bap's kick under a bass that is on the echo's rhythm.
    /// See `vizDrums` in `engine/seq.scd`.
    pub fn drums_at(&self, r: &Riddim, bar: i64, storied: bool) -> [Vec<[f64; 3]>; 3] {
        let mut out: [Vec<[f64; 3]>; 3] = Default::default();
        if bar >= (r.bars - r.airlock) || self.beatless_at(r, bar) {
            return out;
        }
        let story = if storied { self.story_at(r, bar) } else { Story::default() };
        let x_break = self.get("x_break");
        let half = self.get("x_half_drop") > 0.0 && story.half;
        let (kick, snare, hat) = (r.pattern("kick"), r.pattern("snare"), r.pattern("hat"));
        if x_break <= 0.0 {
            let ver = self.kick_for(r, bar);
            let kp: Option<&Pattern> = ver.as_ref().or(kick);
            let keep = |pat: Option<&Pattern>, e: &[f64; 5], odd: i64| -> bool {
                !half || {
                    let evs: Vec<&[f64; 5]> = at(pat, bar).iter().filter(|x| odd == 0 || x[1] >= 0.75).collect();
                    ((bar * evs.len() as i64) + evs.iter().filter(|x| x[0] < e[0]).count() as i64).rem_euclid(2) == odd
                }
            };
            for e in at(kp, bar) {
                if keep(kp, e, 0) {
                    out[0].push([e[0], e[1], 0.0]);
                }
            }
            for e in at(snare, bar) {
                if e[1] < 0.75 || keep(snare, e, 1) {
                    out[1].push([e[0], e[1], e[2]]);
                }
            }
            for e in at(hat, bar) {
                out[2].push([e[0], e[1], e[2]]);
            }
        } else {
            let double = (self.get("x_break_double") > 0.5) != half;
            let kind = next_break(break_kind(r.seed, self.get("x_break_kind"), self.get("x_break_set") > 0.5), story.switch.is_some());
            let x_squash = self.get("x_break_squash");
            let squash = 1.0 - (0.7 * x_squash);
            let x_bclap = self.get("x_break_clap");
            let (cycle, b0, span) = if double { (bar, 0.0, 2.0) } else { (bar.div_euclid(2), (bar.rem_euclid(2) * 16) as f64, 1.0) };
            let mode = if storied { self.break_mode(r, bar, double) } else { 0 };
            let mut bass_pat: Option<&Pattern> = Some(&r.bass);
            if let Some(b) = r.block_at(bar) {
                bass_pat = r.bass_phrases.get(b.bass);
            }
            if let Some(k) = story.switch {
                bass_pat = r.switches.get(k);
            }
            let bass_on = |st: i64| at(bass_pat, bar).iter().any(|e| e[0] == st as f64);
            let taken_at = |st: f64| -> bool {
                let s0 = b0 + (st * span);
                BREAKS[6].iter().any(|e| e[0] >= s0 && e[0] < (s0 + span) && (e[1] == 1.0 || (e[1] == 0.0 && e[2] >= 1.0)))
            };
            let lock_kick = kind == 6 && at(bass_pat, bar).iter().any(|e| !taken_at(e[0]));
            for h in break_bar(r.seed, cycle, kind, x_break, self.get("x_break_chop"), mode) {
                if h[0] < b0 || h[0] >= (b0 + (16.0 * span)) {
                    continue;
                }
                let st = (h[0] - b0) / span;
                let v = h[1] as i64;
                let lv = if v >= 1 { h[2].powf(squash) } else { h[2] };
                match v {
                    0 => {
                        if !(lock_kick && h[3] < 1.0) {
                            out[0].push([st, lv, 0.0]);
                        }
                    }
                    1 => out[1].push([st, lv, 0.85]),
                    2 => out[1].push([st, lv, 0.2 + (0.3 * x_squash)]),
                    3..=5 => out[2].push([st, lv, [0.03, 0.4, 0.16][(v - 3) as usize]]),
                    7 => {
                        if x_bclap > 0.0 {
                            out[1].push([st, lv * x_bclap, 0.85]);
                        }
                    }
                    _ => {}
                }
            }
            if lock_kick && x_break >= 0.2 {
                for st in 0..16 {
                    if bass_on(st) && !bass_on(st - 1) && !taken_at(st as f64) {
                        out[0].push([st as f64, 0.85, 0.0]);
                    }
                }
            }
        }
        // (One order: by the step, then the level, then the third number.)
        for v in out.iter_mut() {
            v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        }
        out
    }

    /// Each chord note, moved into the octave starting at `low_midi`.
    pub fn chord_hz(&self, r: &Riddim, chord: &[i32], low_midi: i32, count: usize) -> Vec<f64> {
        let mut notes: Vec<i32> = chord
            .iter()
            .map(|semi| {
                let mut m = r.root + semi;
                while m < low_midi {
                    m += 12;
                }
                while m >= (low_midi + 12) {
                    m -= 12;
                }
                m
            })
            .collect();
        notes.sort();
        notes.iter().take(count).map(|m| midicps(*m as f64)).collect()
    }

    /// The chord sounding now, for anything outside the band that wants to
    /// be in key (the vocoder).
    pub fn chord_now(&self, low_midi: i32, count: usize) -> Vec<f64> {
        match &self.seq.riddim {
            None => vec![110.0, 130.8, 164.8, 196.0],
            Some(r) => {
                let bar = self.bar_now().max(0);
                let k = self.key_at(r, bar);
                if k == 0 {
                    self.chord_hz(r, r.chord_at(bar), low_midi, count)
                } else {
                    let moved: Vec<i32> = r.chord_at(bar).iter().map(|s| s + k).collect();
                    self.chord_hz(r, &moved, low_midi, count)
                }
            }
        }
    }

    /// How the builds have the break cut in the cycle `bar` is in (see
    /// `break_bar`): clean around a drop, and by the dial's own odds over
    /// the last two bars of a build.
    pub(crate) fn break_mode(&self, r: &Riddim, bar: i64, double: bool) -> u8 {
        let b0 = if double { bar } else { bar - bar.rem_euclid(2) };
        let (.., ret_now, _, _, _) = self.drop_info(b0);
        let (.., ret_near, _, _, _) = self.drop_info(if double { b0 - 1 } else { b0 + 1 });
        let bi = self.build_info(r, b0 * 16);
        if ret_now || ret_near || (bi.active && bi.in_peak && bi.since_drop < 32) {
            1
        } else if bi.active && bi.in_build && (bi.build_step.div_euclid(16) + 2) >= bi.build_bars {
            if bi.gap_steps > 0 { 3 } else { 2 }
        } else {
            0
        }
    }

    fn note(&mut self, v: u8, when: f64, p: NoteArgs) {
        if self.seq.hush {
            return;
        }
        // (The flip, `x_plot_twist`: with the drums at half the pace a hat
        // off the beat and a snare or a clap off beat three are not played.)
        if self.seq.flip_mode == 1 && ((v == voice::HAT && self.seq.step_now % 4 != 0) || ((v == voice::SNARE || v == voice::CLAP) && self.seq.step_now != 8)) {
            return;
        }
        // (Quieter clap, `x_clap_quiet`: every clap down by up to 12 dB.)
        let mut p = p;
        if v == voice::CLAP {
            let cq = self.get("x_clap_quiet");
            if cq > 0.0 {
                p[np::AMP] *= 0.25f64.powf(cq) as f32;
            }
        }
        // (A relay's two voices, `x_relay_sides`: each to its side.)
        if let Some(side) = match v {
            voice::MELODICA => self.seq.side_of[1],
            voice::HORN => self.seq.side_of[2],
            _ => None,
        } {
            p[np::PAN] = side as f32;
        }
        if let Some(t) = self.seq.trace.as_mut() {
            t.push((v, when, p));
            return;
        }
        // (The voice as a synth, `x_mic_synth`: the share of thirty-two-bar
        // stretches in which the lead's notes are played by a loop of a
        // recording, where there is one, and not by the band; over a half
        // the pad's chords have a quiet layer of it. See seq.scd.)
        // (Just intonation, `x_just`: the sigh's notes and the swarm's are
        // moved toward the pure intervals over the riddim's root.)
        if v == voice::SIGH || v == voice::MELODICA {
            let xj = self.get("x_just");
            if xj > 0.0 && (v == voice::SIGH || self.get("x_lead_weird") > (5.0 / 6.0)) {
                let root = self.seq.just_root;
                let at: &[usize] = if v == voice::SIGH { &[np::F0, np::F0 + 1, np::F0 + 2, np::F0 + 3] } else { &[np::FREQ, np::FROM] };
                for &i in at {
                    let hz = p[i] as f64;
                    if hz > 20.0 {
                        let pc = (prng::cpsmidi(hz).round() - root).rem_euclid(12.0) as usize;
                        p[i] = (hz * 2f64.powf([0.0, 11.73, 3.91, 15.64, -13.69, -1.96, -9.78, 1.96, 13.69, -15.64, 17.6, -11.73][pc.min(11)] * xj / 1200.0)) as f32;
                    }
                }
            }
        }
        let xs = self.get("x_mic_synth");
        let (a, pos, turn) = self.seq.ms_at;
        let g = |x: f32, d: f64| if x.is_nan() { d } else { x as f64 };
        if xs > 0.5 && v == voice::ORGAN && g(p[np::ATTACK], 0.0) >= 0.15 {
            for i in 0..3 {
                let mut f = g(p[np::F0 + i], 0.0);
                if f <= 0.0 {
                    continue;
                }
                while f < 220.0 {
                    f *= 2.0;
                }
                self.mic_synth(a, pos, f, g(p[np::DUR], 1.0) + g(p[np::ATTACK], 0.0), (g(p[np::AMP], 0.2) * 2.5 * 0.5).min(1.0), [-0.7, 0.0, 0.7][i], when);
            }
        }
        if xs > 0.0 && turn < xs && v == voice::MELODICA && self.mic_synth(a, pos, g(p[np::FREQ], 440.0), g(p[np::DUR], 0.5), (g(p[np::AMP], 0.4) * 2.5).min(1.3), g(p[np::PAN], 0.0), when) {
            return;
        }
        let frame = self.frame_in(when.max(0.01));
        self.events.push(Event::Note { frame, voice: v, p });
    }
    /// The number of the next catch, vowel or snag: the engine acts when
    /// it changes.
    fn tick_id(&mut self) -> f64 {
        self.seq.tick_id = (self.seq.tick_id + 1.0) % 4096.0;
        self.seq.tick_id + 1.0
    }

    /// Raise a frequency by octaves until the sub is allowed to play it.
    fn safe_hz(&self, mut hz: f64) -> f64 {
        while hz < (self.lowest * 0.995) {
            hz *= 2.0;
        }
        hz
    }

    /// Which groove palette (`x_world_rhythm`): see `world_fig`.
    fn pal_of(&self) -> usize {
        let w = self.get("x_world_rhythm");
        if w < 0.1 { 0 } else { ((w * 5.0).round() as usize).clamp(1, 5) }
    }
    /// The five notes the leads and the voice are made of
    /// (`x_exotic_scale`): the riddim's own; from a sixth the Hijaz's
    /// first five; from a half the double harmonic's; and at the top the
    /// riddim's own but for the four bars before a drop, in whole tones.
    fn five_of(&self, r: &Riddim, n: Option<i64>) -> [f64; 5] {
        let x = self.get("x_exotic_scale");
        if x < 0.17 {
            r.mode.penta()
        } else if x < 0.5 {
            [0.0, 1.0, 4.0, 5.0, 7.0]
        } else if x < 0.84 {
            [0.0, 2.0, 3.0, 6.0, 7.0]
        } else {
            match n.map(|n| self.build_info(r, n)) {
                Some(bi) if bi.active && bi.in_build && (bi.build_bars * 16 - bi.build_step) <= 64 => [0.0, 2.0, 4.0, 6.0, 8.0],
                _ => r.mode.penta(),
            }
        }
    }
    /// The scale for the arpeggio and for what the singing drums and the
    /// vocoder are tuned to (`x_exotic_scale` with `x_scale_wide` up): a
    /// note of the chord that is not in the scale's seven is moved a
    /// semitone to one that is. See seq.scd.
    fn scale_snap(&self, hz: f64, r: &Riddim) -> f64 {
        let x = self.get("x_exotic_scale");
        if x < 0.17 || x >= 0.84 || self.get("x_scale_wide") <= 0.5 {
            return hz;
        }
        let seven: [i64; 7] = if x < 0.5 { [0, 1, 4, 5, 7, 8, 10] } else { [0, 2, 3, 6, 7, 8, 11] };
        let pc = ((69.0 + 12.0 * (hz / 440.0).log2()).round() as i64 - r.root as i64).rem_euclid(12);
        if seven.contains(&pc) {
            hz
        } else {
            hz * 2f64.powf(if seven.contains(&((pc + 1) % 12)) { 1.0 } else { -1.0 } / 12.0)
        }
    }
    /// The evolving cell (`x_mutate`): what becomes of place `pos` of a
    /// figure in bar `bar`, which sounds as written if `hit`. See seq.scd.
    fn mut_of(&self, seed: f64, bar: i64, pos: i64, hit: bool) -> Mutated {
        let x = self.get("x_mutate");
        let ph = bar.rem_euclid(16);
        let amt = x * if ph < 4 { 0.0 } else if ph >= 12 { 1.8 } else { 1.0 };
        let key = (bar.div_euclid(4) * 64 + pos) as f64;
        if amt <= 0.0 || pos == 0 {
            Mutated { play: hit, flip: None, ratchet: false, soft: false }
        } else if hit {
            if hash(seed, key, 5507.0) < (0.12 * amt) {
                Mutated { play: false, flip: None, ratchet: false, soft: false }
            } else {
                Mutated {
                    play: true,
                    flip: if hash(seed, key, 5511.0) < (0.15 * amt) { Some([1.0, 14.0, 12.0][((hash_m(seed, key, 5512.0) * 3.0).floor() as usize).min(2)]) } else { None },
                    ratchet: hash_m(seed, key, 5513.0) < (0.1 * amt),
                    soft: false,
                }
            }
        } else {
            Mutated { play: hash(seed, key, 5509.0) < (0.06 * amt), flip: None, ratchet: false, soft: true }
        }
    }
    /// Hit by hit across the speakers (`x_stereo_move`): where the `k`th
    /// note of a lead or of the voice is put. None at 0.
    fn hop_pan(&self, k: i64) -> Option<f64> {
        let mv = self.get("x_stereo_move");
        if mv <= 0.0 {
            None
        } else {
            Some([-0.75, 0.65, -0.25, 0.85, 0.0][k.rem_euclid(5) as usize] * mv * (0.5 + (0.5 * self.get("x_spread"))))
        }
    }
    /// The lead's other ways of playing (`x_lead_style`): an ostinato, fog
    /// calls, sparks. See `leadStyle` in seq.scd.
    #[allow(clippy::too_many_arguments)]
    fn lead_style(&mut self, vz: &Visit, n: i64, when: f64, r: &Riddim, trim: f64, crunch: f64, deep: f64) {
        let style = self.get("x_lead_style");
        let rel = n - vz.from;
        let bar = n.div_euclid(16);
        let step = n.rem_euclid(16);
        let seed = r.seed;
        let ka = (vz.a * 1000.0).floor();
        let base = r.root as f64 + 36.0;
        let pal = self.pal_of();
        let step_dur = self.seq.step_dur;
        let mk = |freq: f64, dur: f64, amp: f64, pan: Option<f64>| {
            let mut p = note_args();
            p[np::FREQ] = midicps(freq) as f32;
            p[np::DUR] = dur as f32;
            p[np::AMP] = amp as f32;
            p[np::CRUNCH] = crunch as f32;
            p[np::DEEP] = deep as f32;
            if let Some(x) = pan {
                p[np::PAN] = x as f32;
            }
            p
        };
        if style < 0.4 {
            let len = if pal > 0 { 16 } else { [5i64, 7, 16][((hash(seed, ka, 5601.0) * 3.0).floor() as usize).min(2)] };
            let pos = rel.rem_euclid(len);
            let cell: Vec<i64> = match len {
                5 => vec![0, 2, 3],
                7 => vec![0, 2, 4, 5],
                _ => world_fig(pal, ((hash_m(seed, ka, 5602.0) * 4.0).floor() as i64).min(3) + bar.rem_euclid(2), bar),
            };
            let mu = self.mut_of(seed, bar, pos, cell.contains(&pos));
            if mu.play {
                let h = hash(seed, ka + pos as f64, 5603.0);
                let h2 = hash_m(seed, ka + pos as f64, 5604.0);
                let alt = [1.0, 7.0][((hash_m(seed, ka, 5605.0) * 2.0).floor() as usize).min(1)];
                let semi = mu.flip.unwrap_or(if h2 < 0.25 { alt } else { 0.0 });
                let vel = if mu.soft { 0.35 } else if pos == 0 { 1.25 } else { 0.35 + (0.75 * h) };
                let p = mk(base + semi, step_dur * (0.5 + (1.2 * h2)), vel * 0.8 * trim, self.hop_pan(pos));
                self.note(voice::MELODICA, when, p);
                if mu.ratchet {
                    let p = mk(base + semi, step_dur * 0.4, vel * 0.5 * trim, self.hop_pan(pos + 1));
                    self.note(voice::MELODICA, when + (step_dur * 0.5), p);
                }
            }
        } else if style < 0.7 {
            let q = rel.rem_euclid(64);
            let blk = rel.div_euclid(64) as f64;
            let set = [0.0, 7.0, if r.mode.is_major() { 4.0 } else { 3.0 }, 10.0];
            let pick = |j: f64| set[((hash_m(seed, ka + (blk * 2.0) + j, 5611.0) * 4.0).floor() as usize).min(3)];
            if q == 0 && (vz.to - n) >= 16 {
                let p = mk(base + pick(0.0), (6.0 + (hash(seed, ka + blk, 5612.0) * 8.0).floor()) * step_dur, 0.9 * trim, self.hop_pan(blk as i64 * 2));
                self.note(voice::MELODICA, when, p);
            }
            if q == 32 && (vz.to - n) >= 16 && hash_m(seed, ka + blk, 5613.0) < 0.6 {
                let mut p = mk(base + pick(1.0), (6.0 + (hash_m(seed, ka + blk, 5614.0) * 8.0).floor()) * step_dur, 0.8 * trim, self.hop_pan(blk as i64 * 2 + 1));
                p[np::FROM] = midicps(base + pick(0.0)) as f32;
                p[np::SLIDE] = (0.25 + (0.35 * hash_m(seed, ka + blk, 5615.0))) as f32;
                p[np::LEAD_SLUR] = 1.0;
                self.note(voice::MELODICA, when, p);
            }
        } else if hash_m(seed, ka + bar as f64, 5621.0) < 0.6 {
            let kb = ka + bar as f64;
            let k = 2 + ((hash_m(seed, kb, 5622.0) * 3.0).floor() as i64).min(2);
            let s0 = (16 - k) - [0i64, 1, 2, 0][((hash_m(seed, kb, 5623.0) * 4.0).floor() as usize).min(3)];
            let i = step - s0;
            if i >= 0 && i < k {
                let five = self.five_of(r, Some(n));
                let dir = if hash_m(seed, kb, 5625.0) < 0.5 { 1 } else { -1 };
                let idx = (((hash_m(seed, kb, 5624.0) * 3.0).floor() as i64).min(2) + 2 + (i * dir)).clamp(0, 6);
                let p = mk(
                    base + five[(idx % 5) as usize] + (12 * (idx / 5)) as f64,
                    step_dur * 0.45,
                    (0.7 + (0.3 * hash(seed, ka + n as f64, 5626.0))) * trim,
                    Some(self.hop_pan(i).unwrap_or(0.45)),
                );
                self.note(voice::MELODICA, when, p);
            }
        }
    }

    /// What one visitor plays on step n.
    #[allow(clippy::too_many_arguments)]
    fn visit(&mut self, vz: &Visit, n: i64, when: f64, r: &Riddim, chord: &[i32], trim: f64, crunch: f64, deep: f64) {
        let rel = n - vz.from;
        let bar = n.div_euclid(16);
        let step = n.rem_euclid(16);
        let seed = r.seed;
        let a = vz.a;
        let step_dur = self.seq.step_dur;
        let tone = |p: &mut NoteArgs| {
            p[np::CRUNCH] = crunch as f32;
            p[np::DEEP] = deep as f32;
        };
        match vz.voice {
            voice::MELODICA if self.get("x_lead_style") >= 0.125 => self.lead_style(vz, n, when, r, trim, crunch, deep),
            voice::MELODICA => {
                // The last time round, only its first two notes: it trails off.
                let last_lap = (vz.to - n) <= 32;
                let feel = self.get("x_lead_feel");
                let five = self.five_of(r, None);
                let mo = motif_in(r, a, five);
                let ph = if feel > 0.0 { Some(lead_phrase(r, a, &mo, 3719.0, feel)) } else { None };
                let hz = |semi: f64| midicps(r.root as f64 + 36.0 + semi) as f32;
                let swing_odd = self.seq.swing_odd;
                for (i, e) in mo.iter().enumerate() {
                    if e[0] == rel.rem_euclid(32) as f64 && (!last_lap || e[0] < 14.0) {
                        let mut p = note_args();
                        p[np::FREQ] = hz(e[1]);
                        p[np::DUR] = (e[2] * step_dur) as f32;
                        p[np::AMP] = (e[3] * trim) as f32;
                        tone(&mut p);
                        let mut at = when;
                        // As a phrase (`lead_phrase`).
                        if let Some(ph) = &ph {
                            let q = ph[i];
                            let joined = ph.get(i + 1).is_some_and(|nx| nx.slur) && (!last_lap || mo[i + 1][0] < 14.0);
                            p[np::DUR] = ((e[2] + if joined { 0.35 } else { 0.0 }) * step_dur) as f32;
                            p[np::AMP] = (e[3] * q.gain * trim) as f32;
                            if q.slur {
                                p[np::FROM] = hz(mo[i - 1][1]);
                                p[np::SLIDE] = q.slide as f32;
                                p[np::LEAD_SLUR] = 1.0;
                            } else if q.grace {
                                p[np::FROM] = hz(step_up_in(five, e[1]));
                                p[np::SLIDE] = 0.03;
                                p[np::LEAD_SLUR] = 1.0;
                            }
                            at = when + q.late;
                        }
                        // (Hit by hit across the speakers, `x_stereo_move`.)
                        if let Some(x) = self.hop_pan(i as i64) {
                            p[np::PAN] = x as f32;
                        }
                        self.note(voice::MELODICA, at, p);
                    }
                    // A grace note is sent a step ahead of the note it leads to.
                    if let Some(ph) = &ph {
                        let q = ph[i];
                        if q.grace && e[0] == (rel + 1).rem_euclid(32) as f64 && (n + 1) < vz.to && ((vz.to - (n + 1)) > 32 || e[0] < 14.0) {
                            let odd = n.rem_euclid(2) == 1;
                            let at = when - if odd { swing_odd } else { 0.0 } + step_dur + if odd { 0.0 } else { swing_odd } + q.late - q.lead;
                            let mut p = note_args();
                            p[np::FREQ] = hz(step_up_in(five, e[1]));
                            p[np::DUR] = q.lead as f32;
                            p[np::AMP] = (e[3] * q.gain * 0.5 * trim) as f32;
                            tone(&mut p);
                            if let Some(x) = self.hop_pan(i as i64) {
                                p[np::PAN] = x as f32;
                            }
                            self.note(voice::MELODICA, at, p);
                        }
                    }
                }
            }
            voice::PERC => {
                // The heartbeat, low: one-two, one-two. Over it a higher
                // drum that talks, and a shaker on the offbeats.
                let low = midicps(r.root as f64 + 24.0);
                let h = hash(seed, (a * 1000.0).floor() + bar.rem_euclid(2) as f64, step as f64);
                for e in [[0.0, 1.0], [2.0, 0.6], [8.0, 0.9], [10.0, 0.55]] {
                    if e[0] == step as f64 {
                        let mut p = note_args();
                        p[np::FREQ] = low as f32;
                        p[np::AMP] = (e[1] * trim) as f32;
                        p[np::DECAY] = 0.2;
                        p[np::SLAP] = 0.1;
                        p[np::PAN] = -0.2;
                        tone(&mut p);
                        self.note(voice::PERC, when, p);
                    }
                }
                // (With a groove palette up the drum that talks is on a
                // figure of the palette, but for the heartbeat's places.)
                let pal = self.pal_of();
                let talks = if pal > 0 {
                    world_fig(pal, (a * 1000.0).floor() as i64 + bar.rem_euclid(2), bar).contains(&step) && ![0, 2, 8, 10].contains(&step)
                } else {
                    [3, 5, 6, 7, 11, 13, 14, 15].contains(&step) && h < 0.35
                };
                if talks {
                    let mut p = note_args();
                    p[np::FREQ] = midicps(r.root as f64 + 36.0 + [0.0, if r.mode.is_major() { 4.0 } else { 3.0 }, 7.0, 5.0][((h * 11.43).floor() as usize).min(3)]) as f32;
                    p[np::AMP] = ((0.5 + (h * 0.8)) * trim) as f32;
                    p[np::DECAY] = 0.1;
                    p[np::SLAP] = 0.35;
                    p[np::PAN] = 0.3;
                    tone(&mut p);
                    self.note(voice::PERC, when, p);
                }
                if [2, 6, 10, 14].contains(&step) {
                    let mut p = note_args();
                    p[np::AMP] = (0.3 * trim) as f32;
                    p[np::SHAKE] = 1.0;
                    p[np::PAN] = 0.1;
                    tone(&mut p);
                    self.note(voice::PERC, when, p);
                }
            }
            voice::SIGH => {
                if rel.rem_euclid(32) == 0 && (vz.to - n) >= 16 {
                    let hz = self.chord_hz(r, chord, 60, 4);
                    let mut p = note_args();
                    p[np::F0] = hz[0] as f32;
                    p[np::F0 + 1] = hz[2 % hz.len()] as f32;
                    p[np::DUR] = ((vz.to - n).min(32) as f64 * step_dur * 0.9) as f32;
                    p[np::AMP] = trim as f32;
                    p[np::DEEP] = deep as f32;
                    self.note(voice::SIGH, when, p);
                }
            }
            voice::HORN => {
                // Its last time round the horn has the last word: one note,
                // held, that falls off at its end.
                let last_lap = (vz.to - n) <= 32;
                let answer = answer_of(r, a, &motif_in(r, a, self.five_of(r, None)));
                let count = answer.len();
                let feel = self.get("x_lead_feel");
                let ph = if feel > 0.0 { Some(lead_phrase(r, a, &answer, 3720.0, feel)) } else { None };
                let hz = |semi: f64| midicps(r.root as f64 + 24.0 + semi) as f32;
                let swing_odd = self.seq.swing_odd;
                for (i, e) in answer.iter().enumerate() {
                    let fin = i == count - 1;
                    if e[0] == rel.rem_euclid(32) as f64 && (!last_lap || fin) {
                        let mut p = note_args();
                        p[np::FREQ] = hz(e[1]);
                        p[np::DUR] = (e[2] * step_dur * if last_lap { 1.4 } else { 1.0 }) as f32;
                        p[np::AMP] = (e[3] * trim) as f32;
                        p[np::FALL] = if last_lap { 1.0 } else { 0.0 };
                        tone(&mut p);
                        let mut at = when;
                        // As a phrase (`lead_phrase`). The last word, alone,
                        // is joined to nothing.
                        if let Some(ph) = &ph {
                            let q = ph[i];
                            let joined = !last_lap && ph.get(i + 1).is_some_and(|nx| nx.slur);
                            p[np::DUR] = ((e[2] * if last_lap { 1.4 } else { 1.0 } + if joined { 0.35 } else { 0.0 }) * step_dur) as f32;
                            p[np::AMP] = (e[3] * q.gain * trim) as f32;
                            if !last_lap && q.slur {
                                p[np::FROM] = hz(answer[i - 1][1]);
                                p[np::SLIDE] = q.slide as f32;
                                p[np::LEAD_SLUR] = 1.0;
                            } else if !last_lap && q.grace {
                                p[np::FROM] = hz(step_up(r, e[1]));
                                p[np::SLIDE] = 0.03;
                                p[np::LEAD_SLUR] = 1.0;
                            }
                            at = when + q.late;
                        }
                        self.note(voice::HORN, at, p);
                    }
                    if let Some(ph) = &ph {
                        let q = ph[i];
                        if q.grace && e[0] == (rel + 1).rem_euclid(32) as f64 && (vz.to - (n + 1)) > 32 {
                            let odd = n.rem_euclid(2) == 1;
                            let at = when - if odd { swing_odd } else { 0.0 } + step_dur + if odd { 0.0 } else { swing_odd } + q.late - q.lead;
                            let mut p = note_args();
                            p[np::FREQ] = hz(step_up(r, e[1]));
                            p[np::DUR] = q.lead as f32;
                            p[np::AMP] = (e[3] * q.gain * 0.5 * trim) as f32;
                            p[np::FALL] = 0.0;
                            tone(&mut p);
                            self.note(voice::HORN, at, p);
                        }
                    }
                }
            }
            voice::DRONE => {
                // One note for the whole visit, on the root two octaves
                // up, its fifth, and the ninth (the flat second in
                // Phrygian). (A key change inside the visit ends the
                // note, and it begins again in the new key.)
                if rel == 0 || (step == 0 && self.key_at(r, bar) != self.key_at(r, bar - 1)) {
                    let hz = midicps(r.root as f64) * 4.0;
                    let (mut end, mut b) = (vz.to, bar + 1);
                    while (b * 16) < end {
                        if self.key_at(r, b) != self.key_at(r, b - 1) {
                            end = b * 16;
                        } else {
                            b += 1;
                        }
                    }
                    let mut p = note_args();
                    p[np::F0] = hz as f32;
                    p[np::F0 + 1] = (hz * 1.5) as f32;
                    p[np::F0 + 2] = (hz * if r.mode == Mode::Phrygian { 16.0 / 15.0 } else { 9.0 / 8.0 }) as f32;
                    p[np::DUR] = ((end - n) as f64 * step_dur) as f32;
                    p[np::AMP] = trim as f32;
                    p[np::DEEP] = deep as f32;
                    self.note(voice::DRONE, when, p);
                }
            }
            voice::SIREN => {
                if rel == 0 {
                    let lo = 450.0 + (a * 250.0);
                    let mut p = note_args();
                    p[np::DUR] = ((vz.to - vz.from) as f64 * step_dur) as f32;
                    p[np::LO] = lo as f32;
                    p[np::HI] = (lo * (1.6 + (((a * 7.0) % 1.0) * 0.8))) as f32;
                    p[np::RATE] = ([0.5, 1.0, 1.0, 2.0][((((a * 17.0) % 1.0) * 4.0).floor() as usize).min(3)] / (step_dur * 4.0)) as f32;
                    p[np::SHAPE] = (((a * 13.0) % 1.0) * 3.0).floor().min(2.0) as f32;
                    p[np::FALL] = if ((a * 29.0) % 1.0) < 0.4 { 1.0 } else { 0.0 };
                    p[np::AMP] = trim as f32;
                    self.note(voice::SIREN, when, p);
                }
            }
            _ => {}
        }
    }

    /// A riddim record as JSON, for the page's marks. The plan and its
    /// phrases are left out: they are long, and the seed and the dials
    /// (`feel`) give them back.
    pub fn send_riddim(&mut self) {
        let Some(r) = self.seq.riddim.clone() else { return };
        let bar = self.bar_now().max(0);
        let blk = r.block_at(bar);
        let num = |x: f64| jnum(round_to(x, 0.0001));
        let pat = |p: &Pattern, w: usize| -> String {
            format!("[{}]", p.iter().map(|b| format!("[{}]", b.iter().map(|e| format!("[{}]", e[..w].iter().map(|x| num(*x)).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","))
        };
        // With a plan, the bass plays the phrase of the block it is in.
        let bass = match blk {
            Some(b) if !r.bass_phrases.is_empty() => &r.bass_phrases[b.bass],
            _ => &r.bass,
        };
        let mut f = vec![
            format!("\"airlock\":{}", r.airlock),
            format!("\"bars\":{}", r.bars),
            format!("\"bpm\":{}", num(r.bpm)),
            format!("\"chordBars\":[{}]", r.chord_bars.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")),
            format!("\"chords\":[{}]", r.chords.iter().map(|c| format!("[{}]", c.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",")),
            format!("\"lag\":{}", num(r.lag)),
            format!("\"name\":{}", jstr(&r.name)),
            format!(
                "\"patterns\":{{\"bass\":{},\"hat\":{},\"kick\":{},\"organ\":{},\"skank\":{},\"snare\":{},\"stab\":{}}}",
                pat(bass, 5),
                pat(&r.hat, 3),
                pat(&r.kick, 2),
                pat(&r.organ, 3),
                pat(&r.skank, 3),
                pat(&r.snare, 3),
                pat(&r.stab, 3)
            ),
            format!("\"root\":{}", r.root),
            format!("\"seed\":{}", num(r.seed)),
            format!("\"skeleton\":{}", jstr(r.skeleton.name())),
            format!("\"swing\":{}", num(r.swing)),
        ];
        if let Some(b) = blk {
            f.push(format!("\"block\":{}", jstr(&b.label)));
        }
        if let Some(feel) = r.feel {
            // (The last number is the catalog's, and is sent only where
            // the track has a line: `catApply` in `engine/riddim.scd`.)
            f.push(format!("\"feel\":[{}]", feel.iter().take(if feel[25] > 0.0 { 26 } else { 25 }).map(|x| num(*x)).collect::<Vec<_>>().join(",")));
        }
        if r.mode != Mode::None {
            f.push(format!("\"mode\":{}", jstr(r.mode.name())));
        }
        if let Some(s) = r.script_seed {
            f.push(format!("\"scriptSeed\":{}", num(s)));
        }
        f.sort();
        self.seq.sent_key = Some((r.seed, r.feel, r.bars, bar.div_euclid(8)));
        self.msgs.push(format!("{{\"t\":\"riddim\",\"riddim\":{{{}}}}}", f.join(",")));
    }

    fn set_riddim(&mut self, r: Rc<Riddim>, start: f64, force: bool) {
        // A riddim written again under a character dial keeps its tempo:
        // then the echo time is left alone, in case a hand has moved it.
        let (moved, changed) = match &self.seq.riddim {
            None => (true, true),
            Some(old) => (force || old.seed != r.seed || old.bpm != r.bpm, old.seed != r.seed || old.bars != r.bars || old.feel != r.feel),
        };
        self.seq.base_dur = 60.0 / r.bpm / 4.0;
        self.seq.step_dur = self.seq.base_dur;
        self.seq.riddim_start = start;
        self.seq.last_bass = None;
        self.seq.last_mid = None;
        self.seq.slide_next = false;
        if moved {
            // The first bass note of a riddim is a return.
            self.seq.bass_quiet = 0;
            self.seq.bass_armed = true;
        }
        if changed {
            self.seq.manual.clear();
        }
        let bpm = r.bpm;
        // The tunnel is tuned to the riddim's key.
        self.ctl(crate::events::ctl::TN_ROOT, midicps(r.root as f64));
        // The flanger (`x_chorus_kind`) sweeps over eight bars of it.
        self.ctl(crate::events::ctl::CH_BAR, self.seq.step_dur * 16.0);
        self.seq.tuned_key = 0;
        self.seq.riddim = Some(r);
        self.seq_warp();
        // The echo is in time with the riddim: three sixteenths.
        if moved {
            self.set_key("tape_bpm", bpm);
            let t = self.seq.step_dur * 3.0;
            self.set_key("echo.time", t);
        }
        if changed {
            self.send_riddim();
        }
    }

    /// Schedule everything that happens on one step. n counts sixteenths
    /// from the start of the riddim; `when` is seconds from now.
    ///
    /// Key change (`x_key`): where the conductor has the band in another
    /// key, the step is played from a copy of the riddim with its root
    /// moved, so that every voice that finds its pitch from the root
    /// follows, and the riddim's own record, which the generator, the plan
    /// and the clock read, is not touched. With the dial at rest the copy
    /// is never made. The tunnel is tuned again where the key changes.
    fn play_step(&mut self, n: i64, when: f64) {
        let home = self.seq.riddim.clone().unwrap();
        self.cond_ensure(&home);
        // (Time: the step's own length, where a dial of time is up.)
        self.seq.warp = self.warp_for(&home);
        self.seq.step_dur = if self.seq.warp.is_none() { self.seq.base_dur } else { self.time_of((n + 1) as f64) - self.time_of(n as f64) };
        let k = self.key_at(&home, n.div_euclid(16));
        let r = if k == 0 {
            home.clone()
        } else {
            let fresh = match &self.seq.keyed {
                Some((h, was, _)) => !Rc::ptr_eq(h, &home) || *was != k,
                None => true,
            };
            if fresh {
                let mut c = (*home).clone();
                c.home_root = Some(home.root);
                c.root = home.root + k;
                self.seq.keyed = Some((home.clone(), k, Rc::new(c)));
            }
            self.seq.keyed.as_ref().unwrap().2.clone()
        };
        self.play_step_in(r, n, when);
        // The tease (`x_mix_tease`): over the last bars of a drum bridge
        // the next track's first hook, from its own record and in its
        // key, as that track will play it from the step the hook begins
        // on. The dial is how loud.
        if let Some((g, next)) = self.tease_at(n) {
            let from = g.b.unwrap_or(0.0) as i64;
            let at = tease_from(&g);
            let vz = Visit { voice: voice::of(g.voice.unwrap_or("")).unwrap_or(voice::MELODICA), from, to: from + (g.to - at), a: g.a.unwrap_or(0.5) };
            let n2 = from + (n - at);
            let chord = next.chord_at(n2.div_euclid(16)).clone();
            let trim = dbamp(self.get("band_trim")) * self.get("x_mix_tease").clamp(0.0, 1.0);
            let (crunch, deep) = (self.get("feel_crunch"), self.get("feel_deep"));
            let t = when + if n % 2 == 1 { self.seq.swing_odd } else { 0.0 };
            self.visit(&vz, n2, t, &next, &chord, trim, crunch, deep);
        }
        if self.seq.trace.is_none() && k != self.seq.tuned_key {
            self.seq.tuned_key = k;
            self.ctl(crate::events::ctl::TN_ROOT, midicps((home.root + k) as f64));
        }
    }
    fn play_step_in(&mut self, r: Rc<Riddim>, n: i64, when: f64) {
        let step_dur = self.seq.step_dur;
        let bar = n.div_euclid(16);
        let step = n.rem_euclid(16);
        let chord = r.chord_at(bar).clone();
        // (`x_shuffle`: the odd sixteenths later still, by up to a fifth of
        // one, whatever the riddim's own swing.)
        // The break (`x_break`; "Jungle and drum and bass" in spec.md, and
        // `engine/seq.scd` says what each dial does). At double time every
        // voice plays straight: the riddim's swing leans what are the
        // break's off eighths, and its lag would drag the break.
        let x_break = self.get("x_break");
        let brk = x_break > 0.0;
        // Half-time drops (`x_half_drop`; "New ground", batch 8;
        // `engine/seq.scd` says the whole of it): for the peak after a drop
        // that drew it the drums change pace and the grid stays.
        let half = self.get("x_half_drop") > 0.0 && {
            self.cond_ensure(&r);
            self.story_at(&r, bar).half
        };
        let beatless = self.beatless_at(&r, bar);
        let brk_double = (self.get("x_break_double") > 0.5) != (half && brk);
        let half_keep = |pat: Option<&Pattern>, e: &[f64; 5], odd: i64| -> bool {
            !half || brk || {
                let evs: Vec<&[f64; 5]> = at(pat, bar).iter().filter(|x| odd == 0 || x[1] >= 0.75).collect();
                ((bar * evs.len() as i64) + evs.iter().filter(|x| x[0] < e[0]).count() as i64).rem_euclid(2) == odd
            }
        };
        let straight = brk && brk_double;
        let swing = if step % 2 == 1 { ((if straight { 0.0 } else { r.swing }) + (self.get("x_shuffle") * 0.2)) * step_dur } else { 0.0 };
        self.seq.swing_odd = ((if straight { 0.0 } else { r.swing }) + (self.get("x_shuffle") * 0.2)) * step_dur;
        let trim = dbamp(self.get("band_trim"));
        let t = when + swing;
        let td = t + if straight { 0.0 } else { r.lag };
        // The character dials for the sound, read at every step so that
        // they are heard on the next note.
        let mut crunch = self.get("feel_crunch");
        let mut deep = self.get("feel_deep");
        let mut organic = crate::prng::feel_flip(self.get("feel_synth"));
        // Synth down: the chord voices also sit further back, to -5 dB.
        let back = trim * (1.0 - (organic * 0.44));
        // Wander: every voice's tone drifts slowly as the bars go by.
        let wander = self.get("feel_wander");
        let seed = r.seed;
        let pos = bar as f64 + (step as f64 / 16.0);
        let dr = |chan: f64, period: f64, span: f64| (drift(seed, chan, pos, period) - 0.5) * 2.0 * span * wander;
        // The stab's filter, the hat's length and the snare's tone drift by
        // a dial of their own.
        let x_drift = self.get("x_drift");
        let dr2 = |chan: f64, period: f64, span: f64| (drift(seed, chan, pos, period) - 0.5) * 2.0 * span * x_drift;
        let mono = self.get("x_mono_bass") > 0.5;
        let phaser = self.get("x_phaser");
        // The second batch of experiments. Each at 0 leaves every note as
        // it was.
        let x_voic = self.get("x_voicing");
        let x_ghost = self.get("x_ghosts");
        let x_oct = self.get("x_octave");
        let x_tail = self.get("x_tail");
        // The contemporary batch. Each at 0 leaves every note as it was.
        let x_fm = self.get("x_chord_fm");
        let x_fold = self.get("x_fold");
        let x_micro = self.get("x_micro");
        let x_stut = self.get("x_stutter");
        let x_ext = self.get("x_ext9");
        let x_b2 = self.get("x_b2_bass");
        let x_line_slide = self.get("x_line_slide");
        let mut x_drive_hat = self.get("x_drive_hat");
        let mut x_seq = self.get("x_seq");
        let x_squelch = self.get("x_squelch");
        let x_trip = self.get("x_triplets");
        // The shared pocket (`x_pocket`): the upper parts keep a few fixed
        // relationships in time, length and weight, the same in every bar,
        // so that they are heard as players who play together; the kick
        // and the bass are left on the grid. A riddim with swing or lag
        // gets the dub pocket: the rim sits behind, the skank a little
        // ahead, the offbeat hat just behind, and the organ lets go early
        // to leave room for the next hit. A straight one (four on the
        // floor, dancehall) gets the club pocket: the closed hats lead the
        // open ones, the clap sits back, and in every second bar the clap
        // on four is heavier and the hat after it shorter, to show where
        // the bar turns. At full the offsets are 2 to 5 ms. And the eighth
        // bar of some blocks has one small departure, the same kind for
        // sixteen bars: the hats take a breath from beat four, the rim
        // adds a soft pickup, or one hit is missed. At 0 nothing changes.
        let x_subj = self.get("x_subject");
        // House (the Lab's House section): what each does is said in
        // `engine/seq.scd`. Each at 0 leaves every note as it was.
        let x_punch = self.get("x_kick_punch");
        // Now and then (`x_some_clap`, `x_some_shaker`, `x_some_clave`): the
        // dial is the share of tracks that have it, where the preset itself
        // has none. See `some` in seq.scd.
        // The machine's clap (`x_clap_machine`): by so much every clap is the
        // drum machine's.
        // (A clap that a track has now and then, `x_some_clap`, is the
        // machine's whatever the dial.)
        // The clap from track to track (`x_clap_wander`): the share of
        // tracks whose clap is not the preset's. Of a hundred of those, 45
        // have it half hands and half machine, 45 have none (the snare
        // plays) and 10 have the hands; and where a break has a clap
        // written in, the snare has its place.
        let cw_on = hash(seed, 0.0, 347.0) < self.get("x_clap_wander");
        let cw_pick = hash_m(seed, 0.0, 349.0);
        let x_clap_machine = if self.get("x_clap") <= 0.0 && hash_m(seed, 0.0, 331.0) < self.get("x_some_clap") {
            1.0
        } else if cw_on {
            if cw_pick < 0.45 { 0.5 } else { 0.0 }
        } else {
            self.get("x_clap_machine")
        };
        let some = |v: f64, share: f64, salt: f64| if v <= 0.0 && hash_m(seed, 0.0, salt) < share { 0.5 } else { v };
        let x_clap = if cw_on && cw_pick >= 0.45 && cw_pick < 0.9 && self.get("x_clap") > 0.0 { 0.0 } else { some(self.get("x_clap"), self.get("x_some_clap"), 331.0) };
        // Lighter clap (`x_clap_ease`): the backbeat's clap is quieter by up
        // to 6 dB, the one on two a further 30% under the one on four, its
        // tail a third shorter, and its two bands move up and down four
        // semitones over eight bars. [level, tail, pitch], each 1 at 0.
        let x_ease = self.get("x_clap_ease");
        let ease = [
            10f64.powf(-0.3 * x_ease) * if step < 8 { 1.0 - (0.3 * x_ease) } else { 1.0 },
            1.0 - (0.35 * x_ease),
            2f64.powf(x_ease * (1.0 - (4.0 * (((((bar.rem_euclid(8)) * 16) + step) as f64 / 128.0) - 0.5).abs())) / 3.0),
        ];
        let mut x_shaker = some(self.get("x_shaker"), self.get("x_some_shaker"), 337.0);
        let mut x_congas = self.get("x_congas");
        let x_hc = self.get("x_house_chords");
        let x_busy = self.get("x_riff_busy");
        let mut x_piano = self.get("x_piano");
        // Supersaw and arpeggiator ("New ground", batch 3, in spec.md):
        // what each dial does is said in `engine/seq.scd`. Each at 0
        // leaves every note as it was.
        let x_super = self.get("x_super");
        // (The supersaw's share goes by its root, and what it takes over
        // from by the root of the rest: see `engine/seq.scd`.)
        let (super_in, super_out) = (x_super.sqrt(), (1.0 - x_super).sqrt());
        let mut x_arp = self.get("x_arp");
        // Machine drums, machine percussion and the gated room ("New
        // ground", batch 4, in spec.md): what each dial does is said in
        // `engine/seq.scd`. Each at 0 leaves every note as it was.
        let x_kit = self.get("x_kit");
        let some_clave = self.get("x_machine_perc") <= 0.0 && hash_m(seed, 0.0, 353.0) < self.get("x_some_clave");
        let mut x_mperc = if some_clave { 0.4 } else { self.get("x_machine_perc") };
        let x_gate = self.get("x_gate");
        let mut x_layer = self.get("x_bass_layer");
        // The 808 and the second kind of bass layer ("New ground", batch
        // 5, in spec.md): what each dial does is said in `engine/seq.scd`.
        // Each at 0 leaves every note as it was.
        let (x_alt, x_808) = (self.get("x_bass_alt"), self.get("x_808"));
        let mut eight_now = false;
        let x_kind = if x_alt > 0.0 { if x_alt < 0.5 { 3.0 } else { 4.0 } } else { (self.get("x_bass_kind") * 2.0).round() };
        let x_riser = self.get("x_riser");
        let mut x_vox = self.get("x_vox");
        // The Story dials (`STORY_PLAN.md`; the conductor's `story_at` says
        // where a bar stands in the track): each at 0 leaves every note
        // as it was.
        self.cond_ensure(&r);
        let story = self.story_at(&r, bar);
        // Saved for the drop (`x_saved`): on a share of the tracks equal
        // to the dial, one voice of those the preset has up is kept out
        // until the main drop, and plays from there on.
        let mut x_pad = self.get("x_pad");
        let mut saved: Option<usize> = None;
        {
            let x_saved = self.get("x_saved");
            let hs = hash(r.seed, 0.0, 307.0);
            if let (true, Some(mt)) = (x_saved > 0.0 && hs < x_saved, story.main_to) {
                let up: Vec<usize> = [x_congas, x_shaker, x_piano, x_vox, x_pad, x_layer, x_seq, x_drive_hat, x_arp, x_mperc].iter().enumerate().filter(|(_, v)| **v > 0.05).map(|(i, _)| i).collect();
                if !up.is_empty() && n < mt {
                    let which = up[prng::ix((hs * 61.7) % 1.0, up.len())];
                    saved = Some(which);
                    *[&mut x_congas, &mut x_shaker, &mut x_piano, &mut x_vox, &mut x_pad, &mut x_layer, &mut x_seq, &mut x_drive_hat, &mut x_arp, &mut x_mperc][which] = 0.0;
                }
            }
        }
        // The arpeggio has a share of the blocks of eight bars, and the
        // dial is the share. (After `saved`: an arpeggio kept for the drop
        // has no blocks until then.)
        // (`hash` goes up by 0.67 from one block to the next: times 29.3
        // the step is 0.62, and the blocks under a threshold are spread
        // without a pattern. See `engine/seq.scd`.)
        let arp_on = x_arp > 0.0 && ((hash(r.seed, bar.div_euclid(8) as f64, 311.0) * 29.3) % 1.0) < x_arp;
        // The reese as it moves (`x_reese_move`): with the bass layer a
        // reese, its filter rides over each note on one of four shapes,
        // another every eight bars: opening, closing, one swell, or a wobble
        // in time (a half, a quarter, an eighth or a triplet eighth). Under
        // the wobble bass (`feel_bass` 16) it is always the wobble.
        let x_reese = self.get("x_reese_move");
        let reese: Option<(usize, f64)> = if x_layer > 0.0 && x_kind == 2.0 && x_reese > 0.0 {
            let hr = hash(r.seed, n.div_euclid(128) as f64, 293.0);
            let shape = if r.feel.map(|f| f[3] == 16.0).unwrap_or(false) { 3 } else { ((hr * 4.0).floor() as usize).min(3) };
            let per = [8.0, 4.0, 2.0, 4.0 / 3.0][((((hr * 61.7) % 1.0) * 4.0).floor() as usize).min(3)];
            Some((shape, 1.0 / (per * step_dur)))
        } else {
            None
        };
        // More bass (MORE_BASS.md): the wobble's figure (`x_wobble`), its
        // FM answer (`x_wobble_fm`) and the square articulated
        // (`x_square_art`), each in a share of the two-bar phrases (the
        // answer: of the blocks of eight bars) equal to its dial. What
        // each does is said in `engine/seq.scd`. Each at 0 leaves every
        // note as it was.
        let (x_wob, x_wob_fm, x_sq_art) = (self.get("x_wobble"), self.get("x_wobble_fm"), self.get("x_square_art"));
        let share = |x: f64, per: i64, salt: f64| x > 0.0 && (x >= 1.0 || ((hash(r.seed, bar.div_euclid(per) as f64, salt) * 29.3) % 1.0) < x);
        let wob_on = reese.is_some() && share(x_wob, 2, 337.0);
        let wob_fm = wob_on && share(x_wob_fm, 8, 347.0);
        let wob_fig = ((hash_m(r.seed, 0.0, 349.0) * 3.0).floor() as usize).min(2);
        let sq_art = x_layer > 0.0 && x_kind == 3.0 && share(x_sq_art, 2, 353.0);
        // Dirt (`x_bass_dirt`): the reese layer's notes are a driven voice
        // that speaks (`engine/seq.scd` says what is drawn for a note).
        let x_dirt = if x_layer > 0.0 && x_kind == 2.0 { self.get("x_bass_dirt") } else { 0.0 };
        // (Deep space, `feel_bass` 20: the answers have more of their
        // harmonics than the anchor.)
        let space_bass = r.feel.map(|f| f[3] == 20.0).unwrap_or(false);
        // (Rave stabs, `x_rave`: one of two riffs of their own, by the seed.)
        let riff_ix = if self.get("x_rave") > 0.5 { 6 + ((hash(r.seed, 0.0, 257.0) * 2.0).floor() as usize).min(1) } else { (((x_busy * 4.0) + (hash(r.seed, 0.0, 257.0) * 2.0)).floor() as i64).clamp(0, 5) as usize };
        let life_end = r.bars - r.airlock;
        let x_pocket = self.get("x_pocket");
        let club = r.swing == 0.0 && r.lag == 0.0;
        let pk = x_pocket * 0.001;
        let (pk_snare, pk_skank, pk_open, pk_closed) = if club { (2.0 * pk, -2.0 * pk, 3.0 * pk, -3.0 * pk) } else { (5.0 * pk, if step < 8 { -4.0 * pk } else { -3.0 * pk }, 2.0 * pk, 0.0) };
        let pk_hat = if step % 4 == 2 { pk_open } else { pk_closed };
        let pk_turns = club && bar.rem_euclid(2) == 1;
        let in_lock = bar >= (r.bars - r.airlock);
        // Triplet drop (`x_drop_trip`): the bars after a drop are in
        // triplets, but for the first beat of the drop's own bar, which is
        // the phrase's. Where the kick is four on the floor it is the
        // gallop of the psytrance triplets, on the phrase's notes; else
        // six notes to the bar (below).
        let drop_trip = story.trip && !in_lock && !(story.trip_first && step < 4);
        let trip_four = self.get("x_four_floor") > 0.5;
        let trip_gallop = drop_trip && trip_four;
        // (The first beat of a drop's own bar is the phrase's here too: in
        // a triplet bar the drop had no note on its downbeat, and no heavy
        // first note, since both are written in the straight bass.)
        let drop_beat = |s: &Self| {
            step < 4 && {
                let b = s.build_info(&r, n);
                b.in_peak && b.since_drop < 4 && b.xi > 0.0
            }
        };
        let in_triplet = trip_gallop || (x_trip > 0.0 && !in_lock && (x_trip >= 0.99 || hash(seed, bar.div_euclid(4) as f64, 211.0) < (x_trip * 0.85)) && !drop_beat(self));
        // (Not under a line of the catalog, whose rhythm is its own: see `lined`.)
        let in_triplet = in_triplet && r.catalog.is_none();
        // (One number for the block, and the kind made out of one for the
        // sixteen bars: see `ext`. Triplet bars are left alone.)
        let turn: i64 = if x_pocket > 0.0 && !in_triplet && bar.rem_euclid(8) == 7 && hash(seed, bar.div_euclid(8) as f64, 227.0) < x_pocket { ((hash(seed, bar.div_euclid(16) as f64, 229.0) * 3.0).floor() as i64).min(2) } else { -1 };
        // The chord with one note suspended, for four bars at a time: the
        // ninth where the root was (a semitone lower where the scale has no
        // whole tone there), or the eleventh where the third was. The bass
        // still has the root.
        let ext = |ch: &[i32]| -> Vec<i32> {
            let mut c = ch.to_vec();
            // (One number, and a second made out of it: two from this
            // generator with seeds a fixed step apart would move together.)
            let he = hash(seed, bar.div_euclid(4) as f64, 173.0);
            if x_ext <= 0.0 || he >= x_ext || c.is_empty() {
                return c;
            }
            let scale: [i32; 7] = r.mode.scale();
            if ((he * 53.9) % 1.0) < 0.6 {
                c[0] += if scale.contains(&(c[0] + 2).rem_euclid(12)) { 2 } else { 1 };
            } else if c.len() > 1 {
                c[1] = c[0] + 5;
            }
            c
        };
        // The metal chord's colour is one of four, for sixteen bars at a
        // time.
        let fm_ratio = [2.0, 3.0, 1.414, 2.76][((hash(seed, bar.div_euclid(16) as f64, 113.0) * 4.0).floor() as usize).min(3)];
        let metal = |p: &mut NoteArgs| {
            if x_fm > 0.0 {
                p[np::FM] = x_fm as f32;
                p[np::FM_RATIO] = fm_ratio as f32;
            }
        };
        let voiced = |freqs: Vec<f64>| -> Vec<f64> {
            if x_voic <= 0.0 {
                return freqs;
            }
            let mut rv = Rng::new((seed * 5.0) + (bar.div_euclid(4) as f64 * 4409.0) + 71.0);
            let a = rv.next();
            let b = rv.next();
            if a >= x_voic {
                return freqs;
            }
            let mut f = freqs;
            f.sort_by(|x, y| x.partial_cmp(y).unwrap());
            let top = f.len() - 1;
            match ((b * 4.0).floor() as usize).min(3) {
                0 => f[top - 1] /= 2.0, // drop 2
                1 => f[1] *= 2.0,       // open
                2 => f[0] *= 2.0,       // first inversion
                _ => f[top] /= 2.0,     // the top note underneath
            }
            f.sort_by(|x, y| x.partial_cmp(y).unwrap());
            f
        };
        // A drum hit's own unevenness: level and lateness.
        let hand = |salt: f64| -> (f64, f64) {
            if x_ghost <= 0.0 {
                (1.0, 0.0)
            } else {
                (1.0 + ((hash(seed, n as f64, salt) - 0.5) * 0.36 * x_ghost), (hash(seed, n as f64, salt + 0.5) - 0.3) * 0.014 * x_ghost)
            }
        };
        let blk = r.block_at(bar);
        let off: &[&str] = blk.map(|b| b.off.as_slice()).unwrap_or(&[]);
        let dyn_ = blk.map(|b| b.dyn_).unwrap_or(1.0);
        let ch = self.character(&r, pos, blk.map(|b| b.lean).unwrap_or(-1), wander, crunch, deep);
        // Classic basslines (music/catalog.rs): the track plays a line of
        // the catalog. Whatever would put another note, another moment or
        // another phrase in its place stands down below: the triplets, the
        // octave under a downbeat, the flat second, the note a drop is
        // given and its octave, the echo's rhythm and the change of key
        // (those two in conductor.rs).
        let lined = r.catalog.is_some();
        let mut bass_pat: Option<&Pattern> = Some(&r.bass);
        let mut mid_pat: Option<&Pattern> = None;
        if let Some(b) = blk {
            bass_pat = r.bass_phrases.get(b.bass);
            if b.mid {
                mid_pat = r.mid_phrases[b.bass].as_ref();
            }
        }
        // Switch-up (`x_switch`): the bass has come back from a drop with
        // its chapter's second phrase.
        if let Some(k) = story.switch {
            bass_pat = r.switches.get(k);
        }
        // The bass on the echo's rhythm (`x_echo_bass`; "New ground", batch
        // 6; `engine/seq.scd` says the whole of it): the notes of the
        // phrase's first bar, in order, every three sixteenths from the
        // one. (Whatever reads the bass's phrase from here on reads this.)
        let eb_pat: Pattern;
        if let (Some(tb), Some(bp)) = (story.echo_bass, bass_pat) {
            if !bp.is_empty() && !bp[0].is_empty() {
                let first: Vec<[f64; 5]> = bp[0].iter().take(11).cloned().collect();
                let size = if first.len() <= 6 { 1usize } else { 2 };
                let mut cyc: Vec<Vec<[f64; 5]>> = vec![vec![]; size];
                for (i, e) in first.iter().enumerate() {
                    let st = i * 3;
                    let mut x = *e;
                    x[0] = (st % 16) as f64;
                    x[2] = e[2].min(3.0);
                    cyc[st / 16].push(x);
                }
                eb_pat = (0..size as i64).map(|i| cyc[(i - tb).rem_euclid(size as i64) as usize].clone()).collect();
                bass_pat = Some(&eb_pat);
            }
        }
        crunch = clip(crunch + dr(7.0, 21.0, 0.25), 0.0, 1.0);
        deep = clip(deep + dr(8.0, 31.0, 0.2), 0.0, 1.0);
        organic = clip(organic + dr(9.0, 27.0, 0.3), 0.0, 1.0);
        let tone = |p: &mut NoteArgs, chordal: bool| {
            p[np::CRUNCH] = crunch as f32;
            p[np::DEEP] = deep as f32;
            if chordal {
                p[np::ORGANIC] = organic as f32;
            }
        };

        if self.seq.trace.is_some() {
            self.cond_ensure(&r);
        } else {
            self.cond_hook(&r, Hook::Step(n), when);
        }
        // Builds and drops ("Builds and drops" in spec.md; the conductor's
        // `build_info` says where a step stands in a build): what each
        // dial does is said in `engine/seq.scd`. Each at 0 leaves every
        // note as it was.
        self.seq.flip_mode = self.flip_at(n);
        self.seq.step_now = step;
        // (The relay's sides: the first voice 0.35 of the way to the left
        // at full, the second as far to the right.)
        self.seq.side_of = [None; 3];
        self.seq.held = self.hold_at(n);
        self.seq.just_root = r.root as f64;
        let x_sides = self.get("x_relay_sides");
        if x_sides > 0.0 {
            for g in self.reveals_at(n) {
                if let (Some(b), Some(i)) = (g.b, ["micinst", "melodica", "horn"].iter().position(|v| Some(*v) == g.voice)) {
                    self.seq.side_of[i] = Some(0.35 * x_sides * b);
                }
            }
        }
        let bi = self.build_step(&r, n);
        self.seq.hush = false;
        let (mut roll_on, mut hold_back, mut peak_vox) = (false, false, 0.0);
        let (mut cut_mul, mut bright_add, mut acid_mul, mut acid_res) = (1.0, 0.0, 1.0, 0.0);
        let mut riser_new = self.get("x_breakdown") > 0.0 || self.get("x_pitch_riser") > 0.0;
        let mut off: Vec<&str> = off.to_vec();
        let mut dyn_ = dyn_;
        if bi.active && !in_lock {
            // A breakdown is the chords' moment: where the plan has the
            // stab sitting this block out, it plays all the same.
            if bi.in_break && bi.is_floor {
                off.retain(|v| *v != "stab");
            }
            self.seq.hush = bi.in_gap;
            roll_on = bi.in_build && bi.xs > 0.0;
            hold_back = bi.in_break && bi.xi > 0.25;
            riser_new = riser_new || bi.manual;
            // The peak after a drop: nobody sits out, nothing is played
            // under full weight, and the vocal chops come more often.
            if bi.in_peak {
                off.clear();
                dyn_ = dyn_.max(if bi.xi > 0.5 { 1.04 } else { 1.0 });
                peak_vox = 0.2 * bi.xi;
            }
            // Filter build: the stab's filter, the piano's brightness and
            // the acid line's filter start a breakdown closed and are wide
            // open at its end, and stay a little open through the peak.
            if bi.xf > 0.0 {
                let bf = bi.xf;
                let pr = bi.break_prog;
                let oc = pr * pr * (3.0 - (2.0 * pr));
                if bi.in_break {
                    cut_mul = (1.0 - (0.68 * bf)) + (1.83 * bf * oc);
                    bright_add = (0.9 * bf * oc) - (0.45 * bf);
                    acid_mul = (1.0 - (0.55 * bf)) + (1.65 * bf * oc);
                    acid_res = 0.18 * bf * oc;
                } else if bi.in_peak {
                    cut_mul = 1.0 + (0.2 * bf);
                    bright_add = 0.1 * bf;
                    acid_mul = cut_mul;
                }
            }
        }
        let off: &[&str] = &off;
        let hush = self.seq.hush;
        // A return is the first bass note that sounds after the bass has
        // been out for half a bar or more: cut by the conductor or by a
        // hand, in the airlock, or through a bar its phrase leaves empty.
        // That note, wherever in the bar it falls, is the one played crisp
        // and at full weight.
        let bass_out = in_lock || self.muted_at("bass", n) || (!in_triplet && at(bass_pat, bar).is_empty());
        if bass_out {
            self.seq.bass_quiet += 1;
            if self.seq.bass_quiet >= 8 {
                self.seq.bass_armed = true;
            }
        } else {
            self.seq.bass_quiet = 0;
        }
        let ret_bar = self.is_bass_return(n);
        let (d_ret4, d_ret2, d_ret_now, d_in_riser, d_near_drop, d_auto) = self.drop_info(bar);

        // What this bar is doing, for the page's "Now playing".
        if step == 0 {
            let mut doing: Vec<String> = Vec::new();
            if in_lock {
                doing.push("airlock: the band is out and the echo carries it".into());
            } else {
                if !off.is_empty() {
                    doing.push(format!("{} sitting out", off.join(" and ")));
                }
                if drop_trip {
                    doing.push("triplet drop".into());
                } else if in_triplet {
                    doing.push("triplet bars".into());
                }
                if beatless {
                    doing.push("beatless".into());
                }
                if half {
                    doing.push(if brk && brk_double { "double-time drop" } else { "half-time drop" }.into());
                }
                doing.extend(self.story2_at(n));
                // (Key change: the copy the step is played from knows home.)
                if let Some(h) = r.home_root {
                    let by = match (r.root - h).rem_euclid(12) {
                        2 => "up a tone",
                        3 => "up a minor third",
                        5 => "up a fourth",
                        10 => "down a tone",
                        9 => "down a minor third",
                        7 => "down a fourth",
                        _ => "away",
                    };
                    doing.push(format!("in {}, {} from home", NOTE_NAMES[r.root.rem_euclid(12) as usize], by));
                }
                if story.on {
                    if story.intro {
                        doing.push("intro".into());
                    } else if story.outro {
                        doing.push("outro".into());
                    } else if let Some(mt) = story.main_to {
                        let left = (mt - n).div_euclid(16);
                        if left > 0 && left <= 16 {
                            doing.push(format!("main drop in {} bar{}", left, if left == 1 { "" } else { "s" }));
                        } else if left <= 0 {
                            doing.push("after the main drop".into());
                        }
                    }
                    if story.switch.is_some() {
                        doing.push("new bass".into());
                    }
                    if story.echo_bass.is_some() {
                        doing.push("bass on the echo's rhythm".into());
                    }
                    if let Some(w) = saved {
                        doing.push(format!("{} saved for the drop", ["congas", "shaker", "piano", "vocal chops", "pad", "bass layer", "acid sequence", "driving hats", "arpeggio", "machine percussion"][w]));
                    }
                }
                if brk {
                    let kind = next_break(break_kind(seed, self.get("x_break_kind"), self.get("x_break_set") > 0.5), story.switch.is_some());
                    let cyc = if brk_double { bar } else { bar.div_euclid(2) };
                    let whole = break_bar(seed, cyc, kind, x_break, 0.0, 0);
                    let cut = break_bar(seed, cyc, kind, x_break, self.get("x_break_chop"), self.break_mode(&r, bar, brk_double));
                    doing.push(format!("break: {}{}", BREAK_NAMES[kind], if cut != whole { ", chopped" } else { "" }));
                }
                if x_ext > 0.0 {
                    let he = hash(seed, bar.div_euclid(4) as f64, 173.0);
                    if he < x_ext {
                        doing.push(if ((he * 53.9) % 1.0) < 0.6 { "a ninth in the chord".into() } else { "an eleventh in the chord".into() });
                    }
                }
                if arp_on && !in_triplet {
                    doing.push(format!(
                        "arpeggio {}{}",
                        ["up", "down", "up and down", "in an order of its own"][((self.get("x_arp_shape") * 4.0).floor() as usize).min(3)],
                        [", eighths", ", sixteenths", ", in threes"][((self.get("x_arp_rate") * 3.0).floor() as usize).min(2)]
                    ));
                }
                if x_seq > 0.0 && !(arp_on && !in_triplet) {
                    let len = [7, 9, 11, 13][((hash(seed, bar.div_euclid(16) as f64, 191.0) * 4.0).floor() as usize).min(3)];
                    doing.push(format!("acid sequence in {}", len));
                }
                if x_squelch > 0.0 && hash(seed, bar.div_euclid(2) as f64, 197.0) < (0.25 + (0.65 * x_squelch)) {
                    doing.push("squelch burst".into());
                }
                if ret_bar {
                    doing.push("the bass returns".into());
                }
                if bi.in_peak {
                    doing.push("drop peak".into());
                }
                if bi.in_build {
                    doing.push("build".into());
                } else if bi.in_break {
                    doing.push("breakdown".into());
                }
                if x_hc > 0.0 && !off.iter().any(|o| *o == "stab") {
                    doing.push(format!("chords: {}", RIFF_NAMES[riff_ix]));
                }
                if let Some((shape, _)) = reese {
                    if wob_on {
                        doing.push(format!("reese wobble figure {}{}{}", wob_fig + 1, if bar.rem_euclid(8) >= 6 { ", turnaround" } else { "" }, if wob_fm { ", FM answer" } else { "" }));
                    } else {
                        doing.push(format!("reese {}", ["opening", "closing", "swelling", "wobbling"][shape]));
                    }
                }
                if sq_art {
                    doing.push("square articulated".into());
                }
                if x_vox > 0.0 && !self.muted_at("stab", n) && hash(seed, bar.div_euclid(4) as f64, 271.0) < (0.25 + (0.6 * x_vox) + peak_vox) {
                    doing.push("vocal chops".into());
                }
                let b16 = bar.rem_euclid(16);
                if riser_new {
                    if bi.in_build && (x_riser > 0.0 || bi.xp > 0.0) {
                        doing.push("riser".into());
                    }
                } else if x_riser > 0.0 && (d_in_riser || (!d_auto && (b16 >= 12 || ((6..=7).contains(&b16) && hash(seed, bar.div_euclid(16) as f64, 263.0) < x_riser)))) {
                    doing.push("riser".into());
                }
            }
            self.push_now(doing.join(", "));
        }
        // (The breath begins inside a bar.)
        if hush && bi.gap_step == 0 {
            self.push_now("pre-drop breath".into());
        }

        // Beatless: the drums of this line of sixteen bars are out, and a
        // build is on the chords.
        if beatless {
            roll_on = false;
        }
        // The last bars of a riddim are the airlock: the band is silent.
        // Instruments the plan has sitting this block out are silent too.
        let pat = |name: &str| -> Option<&Pattern> {
            if in_lock || off.iter().any(|o| *o == name) || (beatless && ["kick", "snare", "hat"].contains(&name)) {
                None
            } else {
                r.pattern(name)
            }
        };
        if in_lock {
            bass_pat = None;
            mid_pat = None;
        }

        // The bass is two synths a note: the body, a clean fundamental,
        // and the character, everything above it.
        // On psytrance triplet bars (`x_triplets`), the 16th bass pattern is
        // replaced by K-T-T 8th-note triplets (two crisp notes at 1/3 and 2/3
        // of each beat inside 4/4).
        if in_triplet && bass_pat.is_some() {
            if [0, 4, 8, 12].contains(&step) {
                let mut root_semi = chord[0].rem_euclid(12);
                let low_s = crate::prng::cpsmidi(self.lowest).ceil() as i32 - r.root;
                while (root_semi - 12) >= low_s {
                    root_semi -= 12;
                }
                for ti in [1i64, 2] {
                    let bass_ret = !bass_out && self.seq.bass_armed;
                    self.seq.bass_armed = self.seq.bass_armed && bass_out;
                    let b2 = x_b2 > 0.0 && r.mode == Mode::Phrygian && bar.rem_euclid(2) == 1 && step == 12 && ti == 2 && hash(seed, bar.div_euclid(2) as f64, 179.0) < (x_b2 * 0.5);
                    let semi = if b2 { (root_semi - root_semi.rem_euclid(12)) + 1 } else { root_semi };
                    // (A triplet drop is on the note the phrase would be
                    // holding there.)
                    let held = if trip_gallop {
                        let evs = at(bass_pat, bar);
                        let st = step as f64 + (ti as f64 * 4.0 / 3.0);
                        evs.iter().filter(|e| e[0] <= st).last().or(evs.first()).map(|e| e[1])
                    } else {
                        None
                    };
                    let hz = self.safe_hz(midicps(r.root as f64 + held.unwrap_or(semi as f64)));
                    let slide_next = self.seq.slide_next;
                    let from = match self.seq.last_bass {
                        Some(l) if slide_next => l,
                        _ => hz,
                    };
                    let slide = if slide_next { step_dur * 0.6 } else { 0.02 };
                    let tt = t + (step_dur * 4.0 * ti as f64 / 3.0);
                    let dur_t = step_dur * 1.15;
                    let lv = (if ti == 2 { 0.98 } else if bass_ret { 1.0 } else { 0.9 }) * trim * if bass_ret { dyn_.max(1.0) } else { dyn_ };
                    let mut p = note_args();
                    p[np::FREQ] = hz as f32;
                    p[np::FROM] = from as f32;
                    p[np::SLIDE] = slide as f32;
                    p[np::DUR] = dur_t as f32;
                    p[np::AMP] = lv as f32;
                    p[np::DEEP] = deep as f32;
                    p[np::ATTACK] = 0.004;
                    p[np::PRES] = self.get("bass_presence") as f32;
                    p[np::TONE] = (0.2 + (ch.shape * 0.5)) as f32;
                    p[np::SHAPE] = (ch.shape * 0.5) as f32;
                    p[np::REL] = 0.03;
                    p[np::TAIL] = 0.0;
                    self.note(voice::BASS, tt, p);
                    let mut p = note_args();
                    p[np::FREQ] = hz as f32;
                    p[np::FROM] = from as f32;
                    p[np::SLIDE] = slide as f32;
                    p[np::DUR] = dur_t as f32;
                    p[np::TAIL] = 0.0;
                    p[np::AMP] = (lv * ch.level) as f32;
                    p[np::ATTACK] = 0.004;
                    p[np::PULSE_HZ] = (1.0 / step_dur) as f32;
                    p[np::GHOST] = 0.0;
                    growl_args(&mut p, &ch);
                    if bass_ret {
                        p[np::SWELL] = 0.0;
                    }
                    if x_fold > 0.0 {
                        p[np::FOLD] = x_fold as f32;
                    }
                    self.note(voice::GROWL, tt, p);
                    self.seq.last_bass = Some(hz);
                    self.seq.slide_next = b2;
                }
            }
        } else {
        // The bass on the drop (`x_drop_impact`): where the phrase has no
        // note on the downbeat of the bar a drop lands in (a house roll
        // plays between the kicks), it is given one, on the phrase's lowest
        // note and two and a half steps long, in place of whatever the
        // phrase had before its third step. It is the first note after the
        // drop, so it is the one made heavier below.
        let mut bass_evs: Vec<[f64; 5]> = at(bass_pat, bar).to_vec();
        // Triplet drop, the broad kind: six notes to the bar, each on the
        // note the phrase would be holding there. In the drop's own bar
        // the first beat is the phrase's.
        if story.trip && !in_lock && !trip_four && !bass_evs.is_empty() && !lined {
            let src = bass_evs.clone();
            bass_evs = if story.trip_first { src.iter().filter(|e| e[0] < 4.0).cloned().collect() } else { vec![] };
            for k in 0..6 {
                let st = k as f64 * 16.0 / 6.0;
                if story.trip_first && st < 4.0 {
                    continue;
                }
                let semi = src.iter().filter(|e| e[0] <= st).last().or(src.first()).map(|e| e[1]).unwrap_or(0.0);
                bass_evs.push([st, semi, 2.2, 0.95, 0.0]);
            }
        }
        if bi.in_peak && bi.since_drop < 16 && bi.xi > 0.0 && !bass_evs.is_empty() && bass_evs.iter().all(|x| x[0] != 0.0) && !lined {
            let low = bass_evs.iter().map(|x| x[1]).fold(f64::INFINITY, f64::min);
            bass_evs.retain(|x| x[0] >= 3.0);
            bass_evs.insert(0, [0.0, low, 2.5, 1.0, 0.0]);
        }
        // (The 808's share, `x_808`: the dial is the share of the notes of
        // the phrase's four bars, the downbeats first. See
        // `engine/seq.scd`.)
        let eight_at = |st: f64| -> bool {
            if x_808 <= 0.0 {
                return false;
            }
            let b0 = bar - bar.rem_euclid(4);
            let (mut all, mut downs) = (0.0, 0.0);
            for k in 0..4 {
                for e in at(bass_pat, b0 + k) {
                    all += 1.0;
                    if e[0].floor() == 0.0 {
                        downs += 1.0;
                    }
                }
            }
            let d = downs / f64::max(all, 1.0);
            let h = (hash(r.seed, (bar.rem_euclid(4) * 16) as f64 + st.floor(), 331.0) * 29.3) % 1.0;
            x_808 >= 1.0 || if st.floor() == 0.0 { (h * d) < x_808 } else { (d + (h * (1.0 - d))) < x_808 }
        };
        // (Whether a kick is written on this step, the riddim's or the
        // break's: an 808 that takes a kick's place has the kick's weight
        // on its front. Under the boom bap the kick goes with the bass.)
        let kick_here = x_808 > 0.0 && {
            let own = pat("kick");
            if own.is_none() {
                false
            } else if brk {
                let kind = next_break(break_kind(seed, self.get("x_break_kind"), self.get("x_break_set") > 0.5), story.switch.is_some());
                let (cycle, base, span) = if brk_double { (bar, (step * 2) as f64, 2.0) } else { (bar.div_euclid(2), ((bar.rem_euclid(2) * 16) + step) as f64, 1.0) };
                // (The boom bap's kick by the rule the break has for it
                // below, not on every note: see `kickHere` in
                // `engine/seq.scd`.)
                let bass_on = |st: i64| !in_triplet && at(bass_pat, bar).iter().any(|e| e[0] == st as f64);
                let taken_at = |st: f64| -> bool {
                    let b0 = if brk_double { st * 2.0 } else { (bar.rem_euclid(2) * 16) as f64 + st };
                    BREAKS[6].iter().any(|e| e[0] >= b0 && e[0] < (b0 + span) && (e[1] == 1.0 || (e[1] == 0.0 && e[2] >= 1.0)))
                };
                let lock_kick = kind == 6 && !in_triplet && at(bass_pat, bar).iter().any(|e| !taken_at(e[0]));
                break_bar(seed, cycle, kind, x_break, self.get("x_break_chop"), self.break_mode(&r, bar, brk_double)).iter().any(|h| h[1] == 0.0 && h[0] >= base && h[0] < (base + span) && !(lock_kick && h[3] < 1.0))
                    || (lock_kick && x_break >= 0.2 && bass_on(step) && !bass_on(step - 1) && !taken_at(step as f64))
            } else {
                let ver = self.kick_for(&r, bar);
                let kp = ver.as_ref().or(own);
                at(kp, bar).iter().any(|e| e[0] == step as f64 && half_keep(kp, e, 0))
            }
        };
        for e in bass_evs.iter() {
            if e[0].floor() != step as f64 {
                continue;
            }
            // (A note between two sixteenths, of the broad triplets: on
            // its own moment, without the swing.)
            let t = if e[0] > e[0].floor() { when + ((e[0] - e[0].floor()) * step_dur) } else { t };
            let bass_ret = !bass_out && self.seq.bass_armed;
            self.seq.bass_armed = self.seq.bass_armed && bass_out;
            // The flat second (`x_b2_bass`): the last note of a bar, where
            // it is late in the bar, in the octave it was in.
            let b2 = x_b2 > 0.0 && !lined && r.mode == Mode::Phrygian && e[0] >= 10.0 && bass_evs.iter().all(|x| x[0] <= e[0]) && hash(seed, bar.div_euclid(2) as f64, 179.0) < (x_b2 * 0.5);
            let hz0 = self.safe_hz(midicps(r.root as f64 + if b2 { (e[1] - e[1].rem_euclid(12.0)) + 1.0 } else { e[1] }));
            // The phrase's downbeat an octave down, where the sub is
            // allowed the note.
            let hz = if x_oct > 0.0 && !lined && e[0] == 0.0 && bar % 2 == 0 && (hz0 / 2.0) >= (self.lowest * 0.995) && hash(seed, bar.div_euclid(8) as f64, 3.0) < (x_oct * 0.6) { hz0 / 2.0 } else { hz0 };
            let tail = if e[2] >= 4.0 { x_tail } else { 0.0 };
            let mut rn = Rng::new((seed * 3.0) + (n as f64 * 7919.0) + 17.0);
            let soft = rn.next() < ch.attack;
            let mut attack = if soft { 0.03 + (rn.next() * 0.09) } else { 0.004 };
            // Sub-step rolling/gallop bass notes and drop returns keep a crisp 4 ms attack.
            if e[2] < 1.0 || bass_ret {
                attack = 0.004;
            }
            let eff_dyn = if bass_ret { dyn_.max(1.0) } else { dyn_ };
            let mut eff_lv = if bass_ret { e[3].max(1.0) } else { e[3] };
            // The first bass note after a drop (`x_drop_impact`), by as
            // much as the dial says: up to half as loud again, on the
            // body, the character and the layer; the body deeper, with
            // more of its harmonics on the front, and from half the dial
            // an octave down where the sub is allowed the note.
            let (mut slam, mut hz_s) = (0.0, hz);
            if bass_ret && bi.in_peak && bi.since_drop < 16 && bi.xi > 0.0 {
                slam = bi.xi;
                eff_lv *= 1.0 + (0.5 * slam);
                attack = 0.003;
                if slam >= 0.5 && !lined && (hz / 2.0) >= (self.lowest * 0.995) {
                    hz_s = hz / 2.0;
                }
            }
            // (The note after a flat second slides down from it. A slide
            // written in a line of the catalog is played by as much as
            // `x_line_slide` says: at 0 every note of a line is struck.)
            let slide_next = self.seq.slide_next;
            let sl = if lined { e[4] * x_line_slide } else { e[4] };
            let from = match self.seq.last_bass {
                Some(l) if sl > 0.0 || slide_next => l,
                _ => hz,
            };
            let slide = (sl * step_dur * 0.45 * (0.4 + (ch.glide * 2.2))).max(if slide_next { step_dur * 0.8 } else { 0.03 });
            let dur = e[2] * step_dur;
            let mut body_dur = dur;
            let mut rel = -1.0;
            // One bass note at a time: a note that would still be sounding
            // when the next begins, its release included, is cut to end
            // there instead.
            if mono {
                let mut nexts: Vec<f64> = bass_evs.iter().filter(|x| x[0] > e[0]).map(|x| x[0]).collect();
                // (The next bar may be the next block's phrase.)
                let next_pat = match r.block_at(bar + 1) {
                    Some(nb) if !r.bass_phrases.is_empty() => r.bass_phrases.get(nb.bass),
                    _ => bass_pat,
                };
                nexts.extend(at(next_pat, bar + 1).iter().map(|x| x[0] + 16.0));
                let first = nexts.iter().cloned().fold(f64::INFINITY, f64::min);
                let gap = ((if first.is_finite() { first } else { 64.0 }) - e[0]) * step_dur;
                if (attack + dur + 0.08 + (deep * 0.14)) > gap {
                    rel = 0.03;
                    body_dur = (gap - attack - rel).max(0.02);
                }
            }
            let mut p = note_args();
            p[np::FREQ] = hz_s as f32;
            p[np::FROM] = (if from == hz { hz_s } else { from }) as f32;
            p[np::SLIDE] = slide as f32;
            p[np::DUR] = body_dur as f32;
            p[np::AMP] = (eff_lv * trim * eff_dyn) as f32;
            p[np::DEEP] = (deep + (0.35 * slam)).min(1.0) as f32;
            p[np::ATTACK] = attack as f32;
            p[np::PRES] = (self.get("bass_presence") + (0.4 * slam) + if space_bass && e[0] > 0.0 { 0.3 } else { 0.0 }).min(1.0) as f32;
            p[np::TONE] = (0.2 + (ch.shape * 0.5) + (0.3 * slam)) as f32;
            p[np::SHAPE] = (ch.shape * 0.5) as f32;
            p[np::REL] = rel as f32;
            p[np::TAIL] = tail as f32;
            // (The subject: a passing note is first heard in the bass's
            // character alone, and gets its body the block after, when it
            // has grown — never withholding the body on a bass return.)
            // (And under the articulated square a stab off the downbeat is
            // the square's alone.)
            if !(x_subj > 0.0 && e[3] < 0.5 && !bass_ret) && !(sq_art && e[0].floor() > 0.0 && e[2] < 3.0 && !bass_ret) {
                // (The 808 has this note in place of the body, and the
                // kick stands down, unless the bass is cut here.)
                let eight = eight_at(e[0]);
                if eight && !self.muted_at("bass", n) {
                    eight_now = true;
                }
                if eight {
                    p[np::E_FRONT] = if kick_here { 1.0 } else { 0.0 };
                }
                self.note(if eight { voice::EIGHT } else { voice::BASS }, t, p);
            }
            let mut p = note_args();
            p[np::FREQ] = hz as f32;
            p[np::FROM] = from as f32;
            p[np::SLIDE] = slide as f32;
            p[np::DUR] = dur as f32;
            p[np::TAIL] = tail as f32;
            p[np::AMP] = (eff_lv * trim * eff_dyn * ch.level) as f32;
            p[np::ATTACK] = attack as f32;
            p[np::PULSE_HZ] = (1.0 / step_dur) as f32;
            // A ghost is left behind by about one note in three.
            p[np::GHOST] = if rn.next() < 0.35 { ch.ghost as f32 } else { 0.0 };
            growl_args(&mut p, &ch);
            if bass_ret {
                p[np::SWELL] = 0.0;
            }
            if x_fold > 0.0 {
                p[np::FOLD] = x_fold as f32;
            }
            self.note(voice::GROWL, t, p);
            // The keyboard over it (`x_bass_layer`): transpose the whole line
            // up an octave for low keys (by the riddim's root, not per-note)
            // so octave jumps stay octave jumps, and follow glide and tail.
            if x_layer > 0.0 {
                let mult = if midicps(r.root as f64) < 72.0 { 2.0 } else { 1.0 };
                let mut p = note_args();
                p[np::FREQ] = (hz * mult) as f32;
                p[np::FROM] = (from * mult) as f32;
                p[np::SLIDE] = slide as f32;
                let stab = sq_art && e[2] < 3.0;
                p[np::DUR] = if stab { (body_dur * 0.62).max(0.05) } else { body_dur } as f32;
                p[np::AMP] = (eff_lv * trim * eff_dyn * x_layer) as f32;
                p[np::KIND] = x_kind as f32;
                p[np::ATTACK] = attack.min(0.02) as f32;
                p[np::TAIL] = tail as f32;
                tone(&mut p, false);
                // (The reese as it moves, `x_reese_move`: see `reese`.)
                if let Some((shape, rate)) = reese {
                    p[np::R_MOVE] = x_reese as f32;
                    p[np::R_SHAPE] = shape as f32;
                    p[np::R_RATE] = rate as f32;
                }
                if wob_on {
                    p[np::R_SHAPE] = 4.0;
                    p[np::R_RATE] = (1.0 / step_dur) as f32;
                    p[np::R_FIG] = wob_fig as f32;
                    p[np::R_FM] = if wob_fm { 1.0 } else { 0.0 };
                    p[np::R_POS] = ((bar.rem_euclid(8) * 16) as f64 + e[0]) as f32;
                }
                if sq_art {
                    p[np::SQ_ART] = if stab { 1.0 } else { 2.0 };
                }
                if x_dirt > 0.0 {
                    let key = (if bar.rem_euclid(8) == 7 { 7 } else { bar.rem_euclid(4) } * 16) as f64 + e[0];
                    let h = hash_m(r.seed, key, 367.0);
                    let mut art = ((h * 6.0).floor() as usize).min(5);
                    if e[2] < 2.0 {
                        art = [0, 3, 4][art % 3];
                    }
                    let per = [4.0, 2.0, 8.0 / 3.0, 4.0 / 3.0][((((h * 377.3) % 1.0) * 4.0).floor() as usize).min(3)];
                    p[np::D_AMT] = x_dirt as f32;
                    p[np::D_ART] = art as f32;
                    p[np::D_VOW] = ((((h * 61.7) % 1.0) * 4.0).floor() as usize).min(3) as f32;
                    p[np::D_RATE] = (1.0 / (per * step_dur)) as f32;
                }
                self.note(voice::HOUSE_BASS, t, p);
            }
            self.seq.last_bass = Some(hz);
            self.seq.slide_next = b2;
        }
        }
        // The second bass, when the plan has one: the same character an
        // octave up, with a fundamental of its own and no sub.
        for e in at(mid_pat, bar) {
            if e[0] != step as f64 {
                continue;
            }
            let hz = midicps(r.root as f64 + e[1]);
            let mut p = note_args();
            p[np::FREQ] = hz as f32;
            p[np::FROM] = match self.seq.last_mid {
                Some(l) if e[4] > 0.0 => l,
                _ => hz,
            } as f32;
            p[np::SLIDE] = (e[4] * step_dur * 0.6).max(0.03) as f32;
            p[np::DUR] = (e[2] * step_dur) as f32;
            p[np::AMP] = (e[3] * trim * 0.6 * (0.5 + (ch.level * 0.5))) as f32;
            p[np::ATTACK] = 0.006;
            p[np::PULSE_HZ] = (1.0 / step_dur) as f32;
            p[np::FUND] = 0.6;
            p[np::GHOST] = 0.0;
            growl_args(&mut p, &ch);
            self.note(voice::MID, t, p);
            self.seq.last_mid = Some(hz);
        }
        // The kick, as written or as this third of the riddim plays it.
        let kick_own = pat("kick");
        let kick_ver = if kick_own.is_some() { self.kick_for(&r, bar) } else { None };
        let kick_pat: Option<&Pattern> = kick_ver.as_ref().or(kick_own);
        // (Under the break the written kick, snare, ghost notes, pickup,
        // rolls and hats stand down: the break is the drums.)
        // (The moment a kick plays on this step, for the skank.)
        let mut kick_t: Option<f64> = None;
        for e in at(if brk { None } else { kick_pat }, bar) {
            if e[0] != step as f64 || eight_now || !half_keep(kick_pat, e, 0) {
                continue;
            }
            kick_t = Some(td);
            let mut p = note_args();
            p[np::AMP] = (e[1] * trim * hand(1.0).0) as f32;
            tone(&mut p, false);
            if x_punch > 0.0 {
                p[np::PUNCH] = x_punch as f32;
            }
            // (Drop impact, `x_drop_impact`: the kick on the drop itself
            // is longer, falls from higher and has a thump in it.)
            if bi.drop_now && bi.xi > 0.15 {
                p[np::DECAY] = (0.26 * (1.0 + (0.45 * bi.xi))) as f32;
                p[np::K_SWEEP] = (3.5 * (1.0 + (0.25 * bi.xi))) as f32;
                p[np::IMPACT] = bi.xi as f32;
            }
            self.note(voice::KICK, td, p);
            // The kick ducks the bass, the space, the chords (`x_pump`) and
            // the kick rumble, unless
            // it is cut where this hit lands. (Not the soft hits a version
            // adds: every written hit is louder.)
            if (self.get("duck_db") > 0.0 || self.get("x_space_duck") > 0.0 || self.get("x_rumble") > 0.0 || self.get("x_pump") > 0.0) && !self.muted_at("kick", n) && e[1] >= 0.75 {
                let frame = self.frame_in(td.max(0.01));
                if self.seq.trace.is_none() {
                    self.events.push(Event::Duck { frame });
                }
            }
        }
        let snare_pat = pat("snare");
        for e in at(snare_pat, bar) {
            if e[0] != step as f64 || roll_on || brk || (e[1] >= 0.75 && !half_keep(snare_pat, e, 1)) {
                continue;
            }
            // (The clap, `x_clap`: the written hits of the backbeat, not
            // the fills, go over to a clap by as much as the dial says.)
            let h = hand(2.0);
            let clapped = x_clap > 0.0 && e[1] >= 0.75;
            let lv = e[1] * trim * h.0 * if pk_turns && step >= 12 { 1.0 + (0.12 * x_pocket) } else { 1.0 };
            let mut p = note_args();
            p[np::AMP] = (lv * if clapped { 1.0 - (0.85 * x_clap) } else { 1.0 }) as f32;
            p[np::TONE] = clip(e[2] + dr2(13.0, 29.0, 0.3), 0.0, 1.0) as f32;
            tone(&mut p, false);
            if x_kit > 0.0 {
                p[np::MACHINE] = x_kit as f32;
            }
            self.note(voice::SNARE, td + h.1 + pk_snare, p);
            // (The gated room opens on the written hits of the backbeat.)
            if e[1] >= 0.75 && x_gate > 0.0 && !self.muted_at("snare", n) && self.seq.trace.is_none() {
                let frame = self.frame_in((td + h.1 + pk_snare).max(0.01));
                self.events.push(Event::Gate { frame });
            }
            if clapped {
                let mut p = note_args();
                p[np::AMP] = (lv * x_clap * ease[0]) as f32;
                p[np::DECAY] = (0.15 * (1.0 + dr2(14.0, 27.0, 0.3)) * ease[1]) as f32;
                if x_ease > 0.0 {
                    p[np::PITCH] = ease[2] as f32;
                }
                tone(&mut p, false);
                p[np::MACHINE] = x_clap_machine as f32;
                self.note(voice::CLAP, td + h.1 + pk_snare, p);
            }
        }
        // Ghost notes: quiet rim taps on the sixteenths between, a pattern
        // of four bars that changes every sixteen, and from the riddim's
        // second third a soft kick on the "and" of four going into every
        // fourth bar.
        if x_ghost > 0.0 && !in_lock && !brk {
            let g = hash(seed, (bar.div_euclid(16) * 37 + bar.rem_euclid(4)) as f64, step as f64 + 40.0);
            if [3, 6, 7, 10, 11, 13, 15].contains(&step) && snare_pat.is_some() && !roll_on && g < (x_ghost * 0.3) && at(snare_pat, bar).iter().all(|e| e[0] != step as f64) {
                let mut p = note_args();
                p[np::AMP] = ((0.1 + (g * 0.5)) * trim) as f32;
                p[np::TONE] = 0.15;
                tone(&mut p, false);
                if x_kit > 0.0 {
                    p[np::MACHINE] = x_kit as f32;
                }
                self.note(voice::SNARE, td + hand(3.0).1 + pk_snare, p);
            }
            if step == 14
                && bar.rem_euclid(4) == 3
                && kick_own.is_some()
                && (bar * 3) >= r.bars
                && hash(seed, bar.div_euclid(16) as f64, 77.0) < (x_ghost * 0.7)
                // (Not on top of a hit this version's kick has there.)
                && at(kick_pat, bar).iter().all(|e| e[0] != 14.0)
                && !eight_now
            {
                kick_t = Some(td);
                let mut p = note_args();
                p[np::AMP] = (0.45 * trim) as f32;
                tone(&mut p, false);
                if x_punch > 0.0 {
                    p[np::PUNCH] = x_punch as f32;
                }
                self.note(voice::KICK, td, p);
            }
        }
        // The pocket's soft pickup: one rim tap on the last sixteenth.
        if turn == 1 && step == 15 && snare_pat.is_some() && !roll_on && !brk && at(snare_pat, bar).iter().all(|e| e[0] != 15.0) {
            let mut p = note_args();
            p[np::AMP] = (0.22 * trim) as f32;
            p[np::TONE] = 0.15;
            tone(&mut p, false);
            if x_kit > 0.0 {
                p[np::MACHINE] = x_kit as f32;
            }
            self.note(voice::SNARE, td + pk_snare, p);
        }
        // Rolls (`x_stutter`): into the turn of some fourth bars, a run of
        // snare or rim hits that gets louder: four thirty-second notes from
        // the "and" of four, or five that close up from beat four. (The
        // conductor throws about half of them into the echo.)
        if x_stut > 0.0 && !in_lock && !brk && bar.rem_euclid(4) == 3 && snare_pat.is_some() && !roll_on && hash(seed, bar as f64, 163.0) < (x_stut * 0.45) {
            let hs = hash(seed, bar as f64, 163.0);
            let first = if ((hs * 37.3) % 1.0) < 0.5 { 12 } else { 14 };
            if step == first {
                let offs: &[f64] = if first == 12 { &[0.0, 1.25, 2.25, 3.0, 3.5] } else { &[0.0, 0.5, 1.0, 1.5] };
                let tn = if ((hs * 113.9) % 1.0) < 0.5 { 0.15 } else { 0.8 };
                for (i, o) in offs.iter().enumerate() {
                    let mut p = note_args();
                    p[np::AMP] = ((0.35 + (0.5 * i as f64 / (offs.len() - 1) as f64)) * trim) as f32;
                    p[np::TONE] = tn;
                    tone(&mut p, false);
                    if x_kit > 0.0 {
                        p[np::MACHINE] = x_kit as f32;
                    }
                    self.note(voice::SNARE, td + (o * step_dur), p);
                }
            }
        }
        // The build roll (`x_snare_build`): through a build the snare, and
        // the clap with it by as much as `x_clap` says, play a roll that
        // doubles, each hit louder, shorter, brighter and higher than the
        // one before. The written snare, the ghost notes and the rolls
        // into the echo stand down while it plays, and it stops at the
        // breath. (`engine/seq.scd` has the figures.)
        if roll_on {
            let (b_len, k, xs) = (bi.build_bars, bi.build_step, bi.xs);
            let st = k.rem_euclid(16);
            let span = b_len * 16;
            let last = k.div_euclid(16) == (b_len - 1);
            // (Under a break at double time the roll is one step faster,
            // eighths to thirty-seconds of the riddim, which are the
            // break's quarters to sixteenths; and it is tuned with the
            // break. A rate of 0 is two hits a step.)
            let rates: &[i64] = if straight {
                if b_len >= 8 { &[4, 4, 2, 2, 1, 1, 0, 0] } else { &[2, 1, 0, 0] }
            } else if b_len >= 8 {
                &[8, 8, 4, 4, 2, 2, 1, 1]
            } else {
                &[4, 2, 1, 1]
            };
            let roll_tune = if straight { 2f64.powf(self.get("x_break_pitch") / 12.0) } else { 1.0 };
            let every = rates[(k.div_euclid(16) as usize).min(rates.len() - 1)];
            // (The dub hand, `x_dub_build`: from half way the roll ends in
            // triplets six times in ten and never in thirty-seconds, and
            // it climbs in pitch by so much less.)
            let ht = (bi.hb * 53.9) % 1.0;
            // (A small build, `x_once`: no ending, and half the climb.)
            let trip = last && !bi.small && ((xs >= 0.7 && ht < 0.3) || (bi.xd >= 0.5 && ht < 0.6));
            let offs: &[f64] = if last && st >= 8 {
                if trip {
                    if st % 4 == 0 { &[0.0, 4.0 / 3.0, 8.0 / 3.0] } else { &[] }
                } else if (xs >= 0.45 && bi.xd < 0.5 && !bi.small) || straight {
                    &[0.0, 0.5]
                } else {
                    &[0.0]
                }
            } else if every == 0 {
                &[0.0, 0.5]
            } else if st % every == 0 {
                &[0.0]
            } else {
                &[]
            };
            for &o in offs {
                if (k as f64 + o) >= (span - bi.gap_steps) as f64 {
                    continue;
                }
                let pr = (k as f64 + o) / span as f64;
                let vel = (0.3 + (0.7 * pr.powf(1.35))) * (0.45 + (0.55 * xs)) * trim * if o == 0.0 && st % 4 == 0 { 1.12 } else { 1.0 };
                let pitch = (1.0 + (pr * pr * 0.75 * xs * (1.0 - bi.xd) * if bi.small { 0.5 } else { 1.0 })) * roll_tune;
                let mut p = note_args();
                p[np::AMP] = (vel * if x_clap > 0.0 { 1.0 - (0.75 * x_clap) } else { 1.0 }) as f32;
                p[np::TONE] = (0.45 + (0.5 * pr)) as f32;
                p[np::DECAY] = (0.14 - (0.095 * pr)) as f32;
                p[np::PITCH] = pitch as f32;
                tone(&mut p, false);
                if x_kit > 0.0 {
                    p[np::MACHINE] = x_kit as f32;
                }
                self.note(voice::SNARE, td + (o * step_dur), p);
                if x_clap > 0.0 {
                    let mut p = note_args();
                    p[np::AMP] = (vel * x_clap) as f32;
                    p[np::DECAY] = (0.15 - (0.09 * pr)) as f32;
                    p[np::PITCH] = pitch as f32;
                    p[np::PAN] = (0.12 * pr * if (k + if o > 0.0 { 1 } else { 0 }) % 2 == 1 { 1.0 } else { -1.0 }) as f32;
                    tone(&mut p, false);
                    p[np::MACHINE] = x_clap_machine as f32;
                    self.note(voice::CLAP, td + (o * step_dur), p);
                }
            }
        }
        let hat_pat = pat("hat");
        // The break: thirty-two slots a cycle, two to a step at double
        // time and one otherwise, on the kick's, the snare's and the hat's
        // voices and strips, so mutes, throws, the duck and the builds act
        // on it as on the written drums. Where the plan has a drum sitting
        // out the break's is out too, and its snares stand down under the
        // build's roll.
        if brk {
            // (Switch-up: the next of the six while the second phrase plays.)
            let kind = next_break(break_kind(seed, self.get("x_break_kind"), self.get("x_break_set") > 0.5), story.switch.is_some());
            let b_pitch = 2f64.powf(self.get("x_break_pitch") / 12.0);
            // (The footwork in threes has no odd slots to lean.)
            let b_swing = if kind == 11 { 0.0 } else { self.get("x_break_swing") };
            // (Grit: more crunch is more level, so each drum comes down by
            // what was measured, and peaks where it did.)
            let grit = self.get("x_break_grit");
            let b_crunch = clip(crunch + (0.5 * grit), 0.0, 1.0);
            // (The boom bap's kick goes with the bass: where the bar's
            // phrase has a note off the one, the kick plays on the bass's
            // notes and the table's own kicks off the one stand down. Not
            // on a step the backbeat or the one has, and on the first only
            // of notes a sixteenth apart. See `engine/seq.scd`.)
            let bass_on = |st: i64| !in_triplet && at(bass_pat, bar).iter().any(|e| e[0] == st as f64);
            // (A step is taken where the table has its backbeat or a kick
            // at full weight. A bass phrase with no note anywhere else
            // leaves the table its own kicks.)
            let taken_at = |st: f64| -> bool {
                let (b0, sp) = if brk_double { (st * 2.0, 2.0) } else { ((bar.rem_euclid(2) * 16) as f64 + st, 1.0) };
                BREAKS[6].iter().any(|e| e[0] >= b0 && e[0] < (b0 + sp) && (e[1] == 1.0 || (e[1] == 0.0 && e[2] >= 1.0)))
            };
            let lock_kick = kind == 6 && !in_triplet && at(bass_pat, bar).iter().any(|e| !taken_at(e[0]));
            // (Squash, `x_break_squash`: the quiet hits are lifted toward
            // the loud ones, as a break is that has been through a
            // compressor: a hit at a third of the level is at seven tenths
            // at full. The ghost notes have more of the drum in them with it.)
            let squash = 1.0 - (0.7 * self.get("x_break_squash"));
            let (cycle, base, span) = if brk_double { (bar, (step * 2) as f64, 2.0) } else { (bar.div_euclid(2), ((bar.rem_euclid(2) * 16) + step) as f64, 1.0) };
            let slot_dur = step_dur / span;
            let mode = self.break_mode(&r, bar, brk_double);
            let ph_hz = (2200.0 * 2f64.powf(1.1 + (1.1 * (pos * std::f64::consts::TAU / 6.0).sin()))) as f32;
            for h in break_bar(seed, cycle, kind, x_break, self.get("x_break_chop"), mode) {
                if h[0] < base || h[0] >= (base + span) {
                    continue;
                }
                // (An odd slot is later by the break's own swing, up to a
                // third of a slot.)
                let tb = td + ((h[0] - base) * slot_dur) + if (h[0].floor() as i64) % 2 == 1 { b_swing * slot_dur / 3.0 } else { 0.0 };
                let pr = b_pitch * 2f64.powf(h[4] / 12.0);
                let v = h[1] as i64;
                // (Not the kick: its softer hits lifted are more under the
                // bass, and that is the sub's to carry.)
                let h = [h[0], h[1], if v >= 1 { h[2].powf(squash) } else { h[2] }, h[3], h[4]];
                if v == 0 {
                    if kick_own.is_none() || (lock_kick && h[3] < 1.0) || eight_now {
                        continue;
                    }
                    if h[0] == base && kick_t.is_none() {
                        kick_t = Some(tb);
                    }
                    // (Shorter and a fourth higher than the riddim's kick:
                    // there are several to a bar. The voice keeps it over
                    // the lowest note the sub is allowed.)
                    let mut p = note_args();
                    p[np::AMP] = (h[2] * trim * (1.0 - (0.32 * grit))) as f32;
                    p[np::FREQ] = (56.0 * (4.0 / 3.0) * pr) as f32;
                    p[np::DECAY] = (0.156 / pr * (1.0 - (0.3 * grit))) as f32;
                    p[np::CRUNCH] = b_crunch as f32;
                    p[np::DEEP] = deep as f32;
                    if x_punch > 0.0 {
                        p[np::PUNCH] = x_punch as f32;
                    }
                    if bi.drop_now && bi.xi > 0.15 && h[0] == base {
                        p[np::DECAY] = (0.26 * (1.0 + (0.45 * bi.xi))) as f32;
                        p[np::K_SWEEP] = (3.5 * (1.0 + (0.25 * bi.xi))) as f32;
                        p[np::IMPACT] = bi.xi as f32;
                    }
                    self.note(voice::KICK, tb, p);
                    if (self.get("duck_db") > 0.0 || self.get("x_space_duck") > 0.0 || self.get("x_rumble") > 0.0 || self.get("x_pump") > 0.0) && !self.muted_at("kick", n) && h[3] >= 0.75 {
                        let frame = self.frame_in(tb.max(0.01));
                        if self.seq.trace.is_none() {
                            self.events.push(Event::Duck { frame });
                        }
                    }
                } else if v <= 2 {
                    if snare_pat.is_none() || roll_on {
                        continue;
                    }
                    let ghost = v == 2;
                    let clapped = x_clap > 0.0 && !ghost;
                    let lv = h[2] * trim * (1.0 - (0.2 * grit));
                    let mut p = note_args();
                    p[np::AMP] = (lv * if clapped { 1.0 - (0.85 * x_clap) } else { 1.0 }) as f32;
                    p[np::TONE] = if ghost { (0.2 + (0.3 * (1.0 - squash) / 0.7)) as f32 } else { 0.85 };
                    p[np::DECAY] = ((if ghost { 0.07 } else { 0.13 }) / pr * (1.0 - (0.35 * grit))) as f32;
                    p[np::PITCH] = pr as f32;
                    p[np::CRUNCH] = b_crunch as f32;
                    p[np::DEEP] = deep as f32;
                    if x_kit > 0.0 {
                        p[np::MACHINE] = x_kit as f32;
                    }
                    self.note(voice::SNARE, tb, p);
                    // (The gated room opens on the break's backbeat.)
                    if !ghost && h[3] >= 0.75 && x_gate > 0.0 && !self.muted_at("snare", n) && self.seq.trace.is_none() {
                        let frame = self.frame_in(tb.max(0.01));
                        self.events.push(Event::Gate { frame });
                    }
                    if clapped {
                        let mut p = note_args();
                        p[np::AMP] = (lv * x_clap * ease[0]) as f32;
                        p[np::DECAY] = (0.15 / pr * (1.0 - (0.35 * grit)) * ease[1]) as f32;
                        p[np::PITCH] = (pr * ease[2]) as f32;
                        p[np::CRUNCH] = b_crunch as f32;
                        p[np::DEEP] = deep as f32;
                        p[np::MACHINE] = x_clap_machine as f32;
                        self.note(voice::CLAP, tb, p);
                    }
                } else if v <= 5 {
                    if hat_pat.is_none() {
                        continue;
                    }
                    let k = (v - 3) as usize;
                    let mut p = note_args();
                    p[np::AMP] = (h[2] * trim * (1.0 - (0.1 * grit))) as f32;
                    p[np::DECAY] = ([0.03, 0.4, 0.16][k] / pr * (1.0 - (0.3 * grit))) as f32;
                    p[np::PAN] = [0.25, -0.2, 0.32][k];
                    p[np::RING] = [0.0, 0.85, 0.0][k];
                    p[np::H_TUNE] = pr as f32;
                    p[np::PHASER] = phaser as f32;
                    p[np::PH_HZ] = ph_hz;
                    p[np::CRUNCH] = b_crunch as f32;
                    p[np::DEEP] = deep as f32;
                    p[np::ORGANIC] = organic as f32;
                    if x_kit > 0.0 {
                        p[np::MACHINE] = x_kit as f32;
                    }
                    self.note(voice::HAT, tb, p);
                } else if v == 7 {
                    // (The second set's clap, on the snare's strip and out
                    // with it.)
                    // (`x_break_clap`: how loud that clap is, and at 0 it is
                    // not played. At 1 as it was.)
                    let x_bclap = self.get("x_break_clap");
                    if snare_pat.is_none() || roll_on || x_bclap <= 0.0 {
                        continue;
                    }
                    // (`x_break_clap_snare`: the snare has the clap's place.)
                    if self.get("x_break_clap_snare") >= 0.5 || cw_on {
                        let mut p = note_args();
                        p[np::AMP] = (h[2] * trim * (1.0 - (0.2 * grit)) * x_bclap) as f32;
                        p[np::TONE] = 0.85;
                        p[np::DECAY] = (0.13 / pr * (1.0 - (0.35 * grit))) as f32;
                        p[np::PITCH] = pr as f32;
                        p[np::CRUNCH] = b_crunch as f32;
                        p[np::DEEP] = deep as f32;
                        if x_kit > 0.0 {
                            p[np::MACHINE] = x_kit as f32;
                        }
                        self.note(voice::SNARE, tb, p);
                        continue;
                    }
                    let mut p = note_args();
                    p[np::AMP] = (h[2] * trim * (1.0 - (0.2 * grit)) * ease[0] * x_bclap) as f32;
                    p[np::DECAY] = (0.15 / pr * (1.0 - (0.35 * grit)) * ease[1]) as f32;
                    p[np::PITCH] = (pr * ease[2]) as f32;
                    p[np::CRUNCH] = b_crunch as f32;
                    p[np::DEEP] = deep as f32;
                    p[np::MACHINE] = x_clap_machine as f32;
                    self.note(voice::CLAP, tb, p);
                    if h[3] >= 0.75 && x_gate > 0.0 && !self.muted_at("snare", n) && self.seq.trace.is_none() {
                        let frame = self.frame_in(tb.max(0.01));
                        self.events.push(Event::Gate { frame });
                    }
                } else if v >= 8 {
                    // (Its toms, on the hand drums' strip and out as the
                    // congas are.)
                    if self.muted_at("snare", n) || hold_back || beatless {
                        continue;
                    }
                    let k = (v - 6) as usize;
                    let mut p = note_args();
                    p[np::KIND] = 2.0;
                    p[np::FREQ] = (MPERC_HZ[k] * pr) as f32;
                    p[np::AMP] = (h[2] * 0.6 * MPERC_LEVEL[k] * trim) as f32;
                    p[np::DECAY] = (MPERC_DECAY[k] / pr) as f32;
                    p[np::PAN] = MPERC_PAN[k];
                    p[np::CRUNCH] = b_crunch as f32;
                    p[np::DEEP] = deep as f32;
                    self.note(voice::MPERC, tb, p);
                } else if hat_pat.is_some() {
                    // The crash: the sweep's cymbal splash, on the sigh's strip.
                    let mut p = note_args();
                    p[np::DUR] = (8.0 * step_dur) as f32;
                    p[np::AMP] = (0.5 * trim) as f32;
                    p[np::FALL] = 1.0;
                    p[np::LO] = 500.0;
                    p[np::HI] = 11000.0;
                    p[np::IMPACT] = 0.6;
                    self.note(voice::SWEEP, tb, p);
                }
            }
            if lock_kick
                && kick_own.is_some()
                && x_break >= 0.2
                && bass_on(step)
                && !bass_on(step - 1)
                && !taken_at(step as f64)
                && !eight_now
            {
                kick_t = Some(td);
                let mut p = note_args();
                p[np::AMP] = (0.85 * trim * (1.0 - (0.32 * grit))) as f32;
                p[np::FREQ] = (56.0 * (4.0 / 3.0) * b_pitch) as f32;
                p[np::DECAY] = (0.156 / b_pitch * (1.0 - (0.3 * grit))) as f32;
                p[np::CRUNCH] = b_crunch as f32;
                p[np::DEEP] = deep as f32;
                if x_punch > 0.0 {
                    p[np::PUNCH] = x_punch as f32;
                }
                self.note(voice::KICK, td, p);
                if (self.get("duck_db") > 0.0 || self.get("x_space_duck") > 0.0 || self.get("x_rumble") > 0.0 || self.get("x_pump") > 0.0) && !self.muted_at("kick", n) && self.seq.trace.is_none() {
                    let frame = self.frame_in(td.max(0.01));
                    self.events.push(Event::Duck { frame });
                }
            }
        }
        // The hat's phaser: its notches move over six bars, against the
        // eight of everything else. With `x_drive_hat` up, offbeats become a
        // driving open hi-hat and a 16th-note top-loop fills the gaps.
        // On psytrance triplet bars (`x_triplets`), hats lock onto the 3-per-beat
        // triplet grid so 16ths and triplets never clash.
        let hat_play = if brk { None } else { hat_pat };
        if in_triplet && hat_play.is_some() {
            if [0, 4, 8, 12].contains(&step) {
                let ph_hz = (2200.0 * 2f64.powf(1.1 + (1.1 * (pos * std::f64::consts::TAU / 6.0).sin()))) as f32;
                let h = hand(4.0);
                let mut p = note_args();
                p[np::AMP] = ((0.68 + (0.25 * x_drive_hat)) * trim * h.0) as f32;
                p[np::DECAY] = ((0.075 + (0.04 * x_drive_hat)) * (1.0 + dr2(12.0, 23.0, 0.3))) as f32;
                p[np::PAN] = -0.22;
                p[np::PHASER] = phaser as f32;
                p[np::PH_HZ] = ph_hz;
                tone(&mut p, true);
                if x_kit > 0.0 {
                    p[np::MACHINE] = x_kit as f32;
                }
                self.note(voice::HAT, td + (step_dur * 4.0 / 3.0) + h.1, p);
                let mut p = note_args();
                p[np::AMP] = ((0.48 + (0.2 * x_drive_hat)) * trim * h.0) as f32;
                p[np::DECAY] = 0.025;
                p[np::PAN] = 0.26;
                p[np::PHASER] = phaser as f32;
                p[np::PH_HZ] = ph_hz;
                tone(&mut p, true);
                if x_kit > 0.0 {
                    p[np::MACHINE] = x_kit as f32;
                }
                self.note(voice::HAT, td + (step_dur * 8.0 / 3.0) + h.1, p);
            }
        } else {
        for e in at(hat_play, bar) {
            if e[0] != step as f64 || (x_drive_hat > 0.0 && [2, 6, 10, 14].contains(&step)) {
                continue;
            }
            // (The pocket's breath, or in the club pocket its missed hit.)
            if (turn == 0 && step >= 12) || (turn == 2 && club && step == 14) {
                continue;
            }
            let h = hand(4.0);
            let mut p = note_args();
            p[np::AMP] = (e[1] * trim * h.0) as f32;
            p[np::DECAY] = (e[2] * (1.0 + dr2(12.0, 23.0, 0.5)) * if pk_turns && step == 14 { 1.0 - (0.4 * x_pocket) } else { 1.0 }) as f32;
            p[np::PHASER] = phaser as f32;
            p[np::PH_HZ] = (2200.0 * 2f64.powf(1.1 + (1.1 * (pos * std::f64::consts::TAU / 6.0).sin()))) as f32;
            tone(&mut p, true);
            if x_kit > 0.0 {
                p[np::MACHINE] = x_kit as f32;
            }
            self.note(voice::HAT, td + h.1 + pk_hat, p);
        }
        if x_drive_hat > 0.0 && !in_lock && hat_play.is_some() && !(turn == 0 && step >= 12) {
            let ph_hz = (2200.0 * 2f64.powf(1.1 + (1.1 * (pos * std::f64::consts::TAU / 6.0).sin()))) as f32;
            if [2, 6, 10, 14].contains(&step) {
                let h = hand(4.0);
                let mut p = note_args();
                p[np::AMP] = ((0.78 + (0.34 * x_drive_hat)) * trim * h.0) as f32;
                p[np::DECAY] = ((0.10 + (0.09 * x_drive_hat)) * (1.0 + dr2(12.0, 23.0, 0.35)) * if pk_turns && step == 14 { 1.0 - (0.4 * x_pocket) } else { 1.0 }) as f32;
                p[np::PAN] = [-0.18, 0.22, -0.14, 0.26][((step - 2) / 4) as usize];
                p[np::PHASER] = phaser as f32;
                p[np::PH_HZ] = ph_hz;
                tone(&mut p, true);
                if !(turn == 2 && club && step == 14) {
                    if x_kit > 0.0 {
                        p[np::MACHINE] = x_kit as f32;
                    }
                    self.note(voice::HAT, td + h.1 + pk_hat, p);
                }
            }
            // (Held back through a breakdown when `x_drop_impact` is up.)
            if step % 2 == 1 && x_drive_hat > 0.25 && !hold_back && at(hat_pat, bar).iter().all(|e| e[0] != step as f64) {
                let h = hand(4.0);
                let lv16 = clip((x_drive_hat - 0.25) / 0.75, 0.0, 1.0);
                let mut p = note_args();
                p[np::AMP] = ([0.28, 0.46, 0.32, 0.52][((step / 2) % 4) as usize] * lv16 * trim * h.0) as f32;
                p[np::DECAY] = 0.018 + if step % 4 == 3 { 0.01 } else { 0.0 };
                p[np::PAN] = if (step / 2) % 2 == 1 { -0.32 } else { 0.32 };
                p[np::PHASER] = phaser as f32;
                p[np::PH_HZ] = ph_hz;
                tone(&mut p, true);
                if x_kit > 0.0 {
                    p[np::MACHINE] = x_kit as f32;
                }
                self.note(voice::HAT, td + h.1 + pk_hat, p);
            }
        }
        }
        let freqs = |p: &mut NoteArgs, f: &[f64]| {
            for (i, x) in f.iter().take(4).enumerate() {
                p[np::F0 + i] = *x as f32;
            }
        };
        // The supersaw's share of a stab (`x_super`): what the piano
        // leaves of it, by the dial. Brighter than the stab it takes over
        // from, and its filter snaps open at the front.
        let super_stab = |lvl: f64, decay: f64, fr: &[f64], cut: f64| -> Option<NoteArgs> {
            if x_super <= 0.0 || x_piano >= 1.0 {
                return None;
            }
            let mut p = note_args();
            p[np::AMP] = (lvl * back * (1.0 - x_piano) * super_in * SUPER_LEVEL) as f32;
            p[np::REL] = decay as f32;
            freqs(&mut p, fr);
            p[np::CUTOFF] = (cut * 1.4) as f32;
            p[np::CUT_TO] = (cut * 1.4) as f32;
            p[np::S_PLUCK] = 0.6;
            tone(&mut p, false);
            Some(p)
        };
        // The shaker (`x_shaker`): every sixteenth, on the hat's strip and
        // out when the hat is (including the pocket's breath and missed hit),
        // locked to the hat's pocket timing.
        if x_shaker > 0.0 && !in_lock && !in_triplet && hat_pat.is_some() && !(turn == 0 && step >= 12) && !(turn == 2 && club && step == 14) {
            let h = hand(5.0);
            let mut p = note_args();
            p[np::AMP] = ([0.34, 0.2, 0.42, 0.24][(step % 4) as usize] * x_shaker * trim * h.0) as f32;
            p[np::DECAY] = if step % 4 == 2 { 0.05 } else { 0.03 };
            p[np::PAN] = -0.38;
            tone(&mut p, false);
            p[np::ORGANIC] = 1.0;
            self.note(voice::HAT, td + h.1 + pk_hat, p);
        }
        // Congas (`x_congas`): a loop of two bars on the hand drums' strip,
        // one of four, another every sixteen bars. Below half the dial only
        // the main hits play. Sits out when the conductor drops drums, in
        // triplet bars, and on the pocket's bar-8 beat-4 breath.
        if x_congas > 0.0 && !in_lock && !in_triplet && !self.muted_at("snare", n) && !(turn == 0 && step >= 12) && !hold_back && !beatless {
            let pat_c = CONGA_PATS[((hash(seed, bar.div_euclid(16) as f64, 241.0) * 4.0).floor() as usize).min(3)];
            let rel = (bar.rem_euclid(2) * 16 + step) as f64;
            for e in pat_c {
                if e[0] != rel || !(e[2] >= 0.7 || x_congas > 0.5) {
                    continue;
                }
                let k = e[1] as usize;
                let h = hand(6.0);
                let mut p = note_args();
                p[np::FREQ] = midicps(r.root as f64 + [24.0, 31.0, 31.0, 19.0][k]) as f32;
                p[np::AMP] = (e[2] * (0.3 + (0.35 * x_congas)) * trim * h.0) as f32;
                p[np::DECAY] = [0.2, 0.14, 0.06, 0.3][k];
                p[np::SLAP] = [0.08, 0.15, 0.7, 0.03][k];
                p[np::PAN] = [-0.3, 0.3, 0.45, 0.0][k];
                tone(&mut p, false);
                self.note(voice::PERC, t + h.1, p);
            }
        }
        // Machine percussion (`x_machine_perc`): a cowbell, a clave and three
        // toms on the hand drums' strip, a figure of two bars, one of four,
        // another every sixteen bars. Below half the dial only the main
        // hits play. It sits out where the congas do.
        if x_mperc > 0.0 && !in_lock && !in_triplet && !self.muted_at("snare", n) && !(turn == 0 && step >= 12) && !hold_back && !beatless {
            let which = ((hash(seed, bar.div_euclid(16) as f64, 313.0) * 4.0).floor() as usize).min(3);
            let pat_m = MPERC_PATS[if some_clave { [1, 1, 3, 3][which] } else { which }];
            let rel = (bar.rem_euclid(2) * 16 + step) as f64;
            for e in pat_m {
                if e[0] != rel || !(e[2] >= 0.7 || x_mperc > 0.5) || (some_clave && e[1] != 1.0) {
                    continue;
                }
                let k = e[1] as usize;
                let h = hand(7.0);
                let mut p = note_args();
                p[np::KIND] = k.min(2) as f32;
                p[np::FREQ] = MPERC_HZ[k] as f32;
                p[np::AMP] = (e[2] * (0.3 + (0.35 * x_mperc)) * MPERC_LEVEL[k] * trim * h.0) as f32;
                p[np::DECAY] = MPERC_DECAY[k] as f32;
                p[np::PAN] = MPERC_PAN[k];
                tone(&mut p, false);
                self.note(voice::MPERC, t + h.1, p);
            }
        }
        if x_hc > 0.0 {
            // The house chords (`x_house_chords`): the stab plays a riff of
            // two bars, the same one for the whole riddim. With piano high
            // (`x_piano > 0.4`) shifted chords are built diatonically in the
            // riddim's scale; on synth/deep stabs they plane parallel from
            // the tonic chord (`r.chords[0]`) so bar 2 never double-transposes.
            // When the plan has the stab sitting out, the riff sits out.
            if pat("stab").is_some() {
                let hs = hash(seed, bar.div_euclid(16) as f64, 259.0);
                let rel = (bar.rem_euclid(2) * 16 + step) as f64;
                let pick5 = ((hs * 5.0).floor() as usize).min(4);
                let sh: [f64; 2] = [[-2.0, 3.0], [5.0, 3.0], [-2.0, -5.0], [3.0, 5.0], [7.0, 5.0]][pick5];
                let degs: [usize; 2] = [[5, 6], [3, 6], [2, 3], [6, 5], [4, 3]][pick5];
                let scale: [i32; 7] = r.mode.scale();
                // (In a major key the chord on the seventh degree is
                // diminished: the second's is played in its place.)
                let dia_chord = |d0: usize| -> Vec<i32> {
                    let d = if r.mode == Mode::Ionian && d0 == 6 { 1 } else { d0 };
                    (0..4)
                        .map(|i| {
                            let ix = d + (i * 2);
                            scale[ix % 7] + (12 * (ix / 7) as i32)
                        })
                        .collect()
                };
                for e in HOUSE_RIFFS[riff_ix] {
                    if e[0] != rel || e[2] < (1.0 - x_hc) {
                        continue;
                    }
                    let fr: Vec<f64> = if e[3] == 0.0 {
                        voiced(self.chord_hz(&r, &ext(&chord), 55, 4))
                    } else if x_piano > 0.4 {
                        let dc = dia_chord(degs[e[3] as usize - 1]);
                        voiced(self.chord_hz(&r, &ext(&dc), 55, 4))
                    } else {
                        let ratio = 2f64.powf(sh[e[3] as usize - 1] / 12.0);
                        voiced(self.chord_hz(&r, &ext(&r.chords[0]), 55, 4)).iter().map(|f| f * ratio).collect()
                    };
                    let wt = 0.7 + (0.3 * e[2]);
                    if x_piano < 1.0 && x_super < 1.0 {
                        let mut p = note_args();
                        p[np::AMP] = (wt * back * (1.0 - x_piano) * super_out) as f32;
                        p[np::DECAY] = (e[1] * step_dur * 1.2) as f32;
                        freqs(&mut p, &fr);
                        p[np::CUTOFF] = (1300.0 * 2f64.powf(dr2(11.0, 32.0, 1.1)) * cut_mul) as f32;
                        tone(&mut p, true);
                        metal(&mut p);
                        self.note(voice::STAB, t + pk_skank, p);
                    }
                    if let Some(p) = super_stab(wt, e[1] * step_dur * 1.2, &fr, 1300.0 * 2f64.powf(dr2(11.0, 32.0, 1.1)) * cut_mul) {
                        self.note(voice::SUPER, t + pk_skank, p);
                    }
                    if x_piano > 0.0 {
                        let mut p = note_args();
                        p[np::AMP] = (wt * trim * x_piano) as f32;
                        p[np::DECAY] = ((e[1] * step_dur * 1.6) + 0.12) as f32;
                        freqs(&mut p, &fr);
                        p[np::BRIGHT] = clip(0.5 + dr2(15.0, 26.0, 0.4) + bright_add, 0.0, 1.0) as f32;
                        tone(&mut p, false);
                        self.note(voice::PIANO, t + pk_skank, p);
                    }
                }
            }
        } else {
        for e in at(pat("stab"), bar) {
            if e[0] != step as f64 {
                continue;
            }
            let fr = voiced(self.chord_hz(&r, &ext(&chord), 55, 4));
            // The stab's filter opens and closes over some thirty bars.
            if x_piano < 1.0 && x_super < 1.0 {
                let mut p = note_args();
                p[np::AMP] = (e[1] * back * (1.0 - x_piano) * super_out) as f32;
                p[np::DECAY] = (e[2] * step_dur * 1.2) as f32;
                freqs(&mut p, &fr);
                p[np::CUTOFF] = (1300.0 * 2f64.powf(dr2(11.0, 32.0, 1.1)) * cut_mul) as f32;
                tone(&mut p, true);
                metal(&mut p);
                self.note(voice::STAB, t, p);
            }
            if let Some(p) = super_stab(e[1], e[2] * step_dur * 1.2, &fr, 1300.0 * 2f64.powf(dr2(11.0, 32.0, 1.1)) * cut_mul) {
                self.note(voice::SUPER, t, p);
            }
            if x_piano > 0.0 {
                let mut p = note_args();
                p[np::AMP] = (e[1] * trim * x_piano) as f32;
                p[np::DECAY] = ((e[2] * step_dur * 1.6) + 0.12) as f32;
                freqs(&mut p, &fr);
                p[np::BRIGHT] = clip(0.5 + dr2(15.0, 26.0, 0.4) + bright_add, 0.0, 1.0) as f32;
                tone(&mut p, false);
                self.note(voice::PIANO, t, p);
            }
        }
        }
        for e in at(pat("skank"), bar) {
            // (The dub pocket's missed hit: the skank's last chop.)
            if e[0] != step as f64 || (turn == 2 && !club && step >= 12) {
                continue;
            }
            let mut p = note_args();
            p[np::AMP] = (e[1] * back) as f32;
            freqs(&mut p, &voiced(self.chord_hz(&r, &ext(&chord), 60, 4)));
            tone(&mut p, true);
            metal(&mut p);
            // (Where a kick plays on this step the chop goes with it, at
            // the drums' time and without the pocket: see
            // `engine/seq.scd`.)
            let ts = match kick_t {
                Some(k) if !self.muted_at("kick", n) => k,
                _ => t + pk_skank,
            };
            self.note(voice::SKANK, ts, p);
        }
        for e in at(pat("organ"), bar) {
            if e[0] != step as f64 {
                continue;
            }
            let mut p = note_args();
            p[np::AMP] = (e[1] * back * if !club && step % 2 == 1 { 1.0 - (0.12 * x_pocket) } else { 1.0 }) as f32;
            p[np::DUR] = (e[2] * step_dur * 0.6 * if club { 1.0 } else { 1.0 - (0.25 * x_pocket) }) as f32;
            freqs(&mut p, &voiced(self.chord_hz(&r, &ext(&chord), 53, 3)));
            tone(&mut p, true);
            self.note(voice::ORGAN, t, p);
        }
        // The pad (`x_pad`): the chord held on the organ's voice, with a
        // slow front, from every fourth bar line or the chord's change to
        // the next: one voice on each side, the right one an octave up and
        // half as loud. The front is half a bar to two bars, the same for
        // eight bars, and never over six tenths of the note. It plays where
        // the plan has the chords sitting out (it is what is left then),
        // and not in the airlock.
        if x_pad > 0.0 && step == 0 && !in_lock {
            let cb = |b: i64| r.chord_bars[b.rem_euclid(r.chord_bars.len() as i64) as usize];
            // (A key change ends the held chord: it begins again in the
            // new key.)
            if bar.rem_euclid(4) == 0 || cb(bar) != cb(bar - 1) || self.key_at(&r, bar) != self.key_at(&r, bar - 1) {
                let mut held = 1;
                while held < 4 && (bar + held).rem_euclid(4) != 0 && cb(bar + held) == cb(bar + held - 1) && self.key_at(&r, bar + held) == self.key_at(&r, bar + held - 1) {
                    held += 1;
                }
                let hold = held as f64 * 16.0 * step_dur;
                let front = ([8.0, 16.0, 24.0, 32.0][((hash(seed, bar.div_euclid(8) as f64, 307.0) * 4.0).floor() as usize).min(3)] * step_dur).min(hold * 0.6);
                let fr = self.chord_hz(&r, &ext(&chord), 53, 3);
                for (pan, oct, lv) in [(-0.45, 1.0, 1.0), (0.45, 2.0, 0.5)] {
                    if x_super >= 1.0 {
                        break;
                    }
                    let mut p = note_args();
                    p[np::AMP] = (x_pad * PAD_LEVEL * lv * trim * super_out) as f32;
                    p[np::DUR] = (hold - front) as f32;
                    p[np::ATTACK] = front as f32;
                    p[np::REL] = (8.0 * step_dur) as f32;
                    p[np::PAN] = pan;
                    let up: Vec<f64> = fr.iter().map(|f| f * oct).collect();
                    freqs(&mut p, &up);
                    tone(&mut p, true);
                    self.note(voice::ORGAN, t, p);
                }
                // The supersaw's share of the pad (`x_super`): one voice,
                // the chord and its lowest note an octave up, on the
                // organ's strip. Its filter drifts over some thirty bars,
                // and through a breakdown it opens with the Filter build.
                if x_super > 0.0 {
                    let c0 = 1600.0 * 2f64.powf(dr2(16.0, 29.0, 0.9));
                    // How far the Filter build will have the chords'
                    // filters open at the note's end (`cut_mul` is that at
                    // the step being played).
                    let b = self.build_info(&r, n + (held * 16) - 1);
                    let cut_end = if b.active && b.xf > 0.0 {
                        let (bf, pr) = (b.xf, b.break_prog);
                        let oc = pr * pr * (3.0 - (2.0 * pr));
                        if b.in_break { (1.0 - (0.68 * bf)) + (1.83 * bf * oc) } else if b.in_peak { 1.0 + (0.2 * bf) } else { 1.0 }
                    } else {
                        1.0
                    };
                    let mut p = note_args();
                    p[np::AMP] = (x_pad * SUPER_PAD_LEVEL * trim * super_in) as f32;
                    p[np::S_ATTACK] = front as f32;
                    p[np::DUR] = (hold - front) as f32;
                    p[np::REL] = (8.0 * step_dur) as f32;
                    freqs(&mut p, &[fr[0], fr[1], fr[2], fr[0] * 2.0]);
                    p[np::CUTOFF] = (c0 * cut_mul) as f32;
                    p[np::CUT_TO] = (c0 * cut_end) as f32;
                    tone(&mut p, false);
                    self.note(voice::SUPER_PAD, t, p);
                }
            }
        }
        // The voice as an instrument (`x_mic_inst`): one short slice of one
        // microphone recording, played as a tune of two bars on the
        // riddim's pentatonic, in phrases that come and go, through a
        // phaser that moves. See seq.scd.
        // (A track has from half of the dial to all of it.)
        let x_inst = self.get("x_mic_inst") * (0.5 + (0.5 * hash(seed, 0.0, 431.0)));
        if x_inst > 0.0 && !in_lock && !beatless && self.seq.trace.is_none() && self.clip_count("mic") > 0 {
            let sec = bar.div_euclid(16);
            let sec32 = bar.div_euclid(32) as f64;
            let rel = bar.rem_euclid(2) * 16 + step;
            let fourth = bar.rem_euclid(4) == 3;
            let at = (sec * 64 + if fourth { 32 } else { 0 } + rel) as f64;
            let when = bar as f64 + (step as f64 / 16.0);
            // Its rhythm: one of four syncopated figures of a bar that begin
            // on the one, the next of the four in the second bar and another
            // in the fourth.
            const MIC_PATS: [&[i64]; 4] = [&[0, 3, 6, 8, 11, 14], &[0, 3, 6, 10, 12], &[0, 3, 6, 9, 12, 14], &[0, 3, 7, 10, 14]];
            // (Or four from Brazil, `x_mic_brazil` over a half.)
            const MIC_BRAZIL: [&[i64]; 4] = [&[0, 3, 6, 10, 13], &[0, 2, 5, 7, 9, 12, 14], &[0, 3, 5, 7, 10, 12, 14], &[0, 2, 4, 7, 9, 11, 14]];
            let pal = self.pal_of();
            let fig_i = ((hash(seed, sec as f64, 423.0) * 4.0).floor() as i64).min(3) + bar.rem_euclid(2) + if fourth { 2 } else { 0 };
            // (A groove palette, `x_world_rhythm`, over both when up.)
            let mic_pat: Vec<i64> = if pal > 0 { world_fig(pal, fig_i, bar) } else { (if self.get("x_mic_brazil") >= 0.5 { MIC_BRAZIL } else { MIC_PATS })[fig_i.rem_euclid(4) as usize].to_vec() };
            // With the conductor on, it plays where the story has let it in
            // (the reveals named "voice"); with it off, a phrase of four
            // bars is played or left out by the dial.
            let let_in = if self.get("cond_auto") > 0.5 { self.reveals_at(n).iter().any(|g| g.voice == Some("micinst")) } else { hash_m(seed, bar.div_euclid(4) as f64, 421.0) < (0.35 + (0.65 * x_inst)) };
            // (The evolving cell, `x_mutate`.)
            let mu = self.mut_of(seed, bar, rel, mic_pat.contains(&step));
            // The collage and the choir (`x_mic_collage`, `x_mic_choir`):
            // see seq.scd.
            let x_col = self.get("x_mic_collage");
            let x_choir = self.get("x_mic_choir");
            let wide = 0.5 + (0.5 * self.get("x_spread"));
            let (a_m, p_m, root_hz) = (hash(seed, sec32, 405.0), hash(seed, sec32, 409.0), midicps(r.root as f64));
            let drv = hash(seed, sec as f64, 415.0) * 0.4;
            let swp = 0.5 + (0.5 * (TAU * when / 8.0).sin());
            let odd_bar = bar.rem_euclid(2) == 1;
            let half = bar.div_euclid(2) as f64;
            if let_in && x_col > 0.0 && step == if odd_bar { 1 } else { 9 } && hash_m(seed, half, 445.0) < (0.6 * x_col) {
                let long = hash_m(seed, half, 446.0) < 0.5;
                self.mic_note(a_m, (p_m + 0.2) % 1.0, 1.0, step_dur * if long { 3.0 } else { 2.0 }, 0.8, 0.0, -0.35 * wide, drv, swp, root_hz, t + if long { 0.0 } else { step_dur }, 1.0, 0.0, 0.0);
            }
            if let_in
                && ((mu.soft && mu.play)
                    || if mic_pat.contains(&step) { mu.play && hash(seed, at, 403.0) < (0.45 + (0.55 * x_inst)) } else { hash(seed, at, 404.0) < (0.05 * x_inst) })
            {
                let penta: [f64; 5] = self.five_of(&r, Some(n));
                let turns = if hash(seed, sec as f64, 411.0) < 0.5 { 1.0 } else { 2.0 };
                let idx = (2.0 + (2.4 * (TAU * ((rel as f64 / 32.0 * turns) + hash(seed, sec as f64, 412.0))).sin())).round().clamp(0.0, 4.0) as usize;
                // (Five notes of the scale about the root: the two under it,
                // the root and the two over.)
                let semi = mu.flip.unwrap_or(if fourth && step >= 12 { 0.0 } else { [penta[3] - 12.0, penta[4] - 12.0, penta[0], penta[1], penta[2]][idx] });
                let long = hash(seed, at, 413.0) < 0.4;
                let dur = step_dur * if long { 1.7 } else { 0.9 };
                let ht = hash(seed, sec as f64, 416.0);
                let tn = if ht < 0.25 {
                    0.6
                } else if ht < 0.4 {
                    -0.5
                } else {
                    0.0
                };
                let amp = (0.65 + (0.35 * hash(seed, at, 417.0))) * if mu.soft { 0.5 } else { 1.0 };
                let pan = self.seq.side_of[0].unwrap_or_else(|| self.hop_pan(rel).unwrap_or(0.3 * (TAU * when / 4.0).sin()));
                let hs = hash(seed, at, 439.0);
                let tune = |semi: f64| 2f64.powf(semi / 12.0);
                if x_col > 0.0 && step.rem_euclid(2) == 1 && hs < (0.3 * x_col) {
                    self.mic_note(a_m, (p_m + 0.37) % 1.0, 1.0, step_dur * 0.5, amp * 0.63, 0.5, 0.55 * wide, drv, swp, 0.0, t, 0.0, 0.0, 0.0);
                } else if x_col > 0.0 && bar.rem_euclid(4) >= 2 && hs >= (0.3 * x_col) && hs < (0.65 * x_col) {
                    let up = if hash(seed, sec as f64, 447.0) < 0.7 { 7.0 } else { 12.0 };
                    self.mic_note((a_m + 0.41) % 1.0, (p_m + 0.61) % 1.0, tune(semi + up), dur, amp, tn, 0.75 * wide, drv, swp, root_hz, t, 0.0, 0.0, 0.0);
                } else if x_col > 0.0 && fourth && step >= 12 && hash(seed, at, 441.0) < (0.15 * x_col) {
                    let k = if hash_m(seed, at, 442.0) < 0.5 { 3 } else { 4 };
                    for j in 0..k {
                        let u = j as f64 / (k - 1) as f64;
                        self.mic_note(a_m, p_m, tune(semi), step_dur * 0.4, amp * (0.5 + (0.5 * u)), tn, (u - 0.5) * 1.3 * wide, drv, swp, root_hz, t + (j as f64 * step_dur * 0.5), 0.0, 0.0, 0.0);
                    }
                } else {
                    let droop = if x_col > 0.0 && long && odd_bar && step >= 10 && hash(seed, at, 443.0) < (0.2 * x_col) { 3.0 + (4.0 * hash_m(seed, at, 444.0)) } else { 0.0 };
                    self.mic_note(a_m, p_m, tune(semi), dur, amp, tn, if x_col > 0.0 { pan - (0.35 * wide * x_col) } else { pan }, drv, swp, root_hz, t, 0.0, droop, 0.0);
                    if x_choir > 0.0 && long && odd_bar && step >= 8 && hash(seed, half, 449.0) < x_choir {
                        self.seq.bloom_to = n + 4;
                        self.mic_note(a_m, p_m, tune(semi + 7.0), dur * 1.6, amp * 0.45, -0.5, -0.75, drv, swp, root_hz, t + 0.018, 0.0, 0.0, 1.0);
                        let other = if hash(seed, at, 451.0) < 0.6 { -12.0 } else { 3.0 };
                        self.mic_note(a_m, p_m, tune(semi + other), dur * 1.6, amp * 0.35, -0.5, 0.75, drv, swp, root_hz, t + 0.029, 0.0, 0.0, 1.0);
                    }
                }
                if mu.ratchet {
                    self.mic_note(a_m, p_m, tune(semi), step_dur * 0.4, amp * 0.6, tn, pan, drv, swp, root_hz, t + (step_dur * 0.5), 0.0, 0.0, 0.0);
                }
            }
        }
        // (The double-time flip: a soft hat on every odd sixteenth.)
        if self.seq.flip_mode == 2 && step.rem_euclid(2) == 1 && !in_lock && !beatless {
            let mut p = note_args();
            p[np::AMP] = (0.3 * trim) as f32;
            p[np::DECAY] = 0.03;
            tone(&mut p, false);
            self.note(voice::HAT, t, p);
        }
        // MORE_CREATIVE_SOUNDS.md: what the sequencer tells the desk's new
        // machines. With the dials at 0 nothing is sent. See seq.scd.
        self.seq.ms_at = (hash(seed, bar.div_euclid(32) as f64, 461.0), hash(seed, bar.div_euclid(32) as f64, 463.0), (hash(seed, bar.div_euclid(32) as f64, 467.0) * 29.3) % 1.0);
        if self.seq.trace.is_none() {
            use crate::events::ctl as c;
            if self.get("x_resonator") > 0.0 || self.get("x_vocode_inst") > 0.0 {
                let fr = self.chord_hz(&r, &chord, 60, 4);
                let mut f = [0.0f64; 4];
                for (i, x) in fr.iter().take(4).enumerate() {
                    f[i] = self.scale_snap(*x, &r);
                }
                if f != self.seq.tones_now {
                    self.seq.tones_now = f;
                    for (i, x) in f.iter().enumerate() {
                        self.ctl(c::SQ_F0 + i, *x);
                    }
                }
            }
            // The stereo story.
            {
                let x = self.get("x_stereo_story");
                let mut w = 1.0;
                if x > 0.0 && bi.active {
                    let left = (bi.build_bars * 16 - bi.build_step) as f64;
                    if bi.in_gap {
                        w = 1.0 - (0.82 * x);
                    } else if bi.in_build && left <= 64.0 {
                        w = 1.0 - (0.82 * x * (1.0 - (left / 64.0)));
                    } else if bi.in_peak && bi.since_drop < 128 {
                        w = 1.0 + (0.35 * x * (1.0 - (bi.since_drop as f64 / 128.0)));
                    }
                }
                // (And in two of the spotlights, where no drop has it.)
                if x > 0.0 && w == 1.0 {
                    let names = self.story2_at(n);
                    if names.iter().any(|s| s == "skeleton") {
                        w = 1.0 - (0.5 * x);
                    } else if names.iter().any(|s| s == "shadows only") {
                        w = 1.0 + (0.25 * x);
                    }
                }
                // (`x_stereo_blooms`: and a quarter wider for the four
                // sixteenths of a choir's bloom, and through the wash that
                // ends the riddim.)
                if x > 0.0 && w == 1.0 && self.get("x_stereo_blooms") >= 0.5 && ((n < self.seq.bloom_to && n >= self.seq.bloom_to - 4) || self.wash_at(n)) {
                    w = 1.0 + (0.25 * x);
                }
                let hold = self.seq.held == 2;
                if hold != self.seq.hold_sent {
                    self.seq.hold_sent = hold;
                    self.ctl_at(c::VC_HOLD, if hold { 1.0 } else { 0.0 }, t);
                }
                if (w - self.seq.width_now.unwrap_or(1.0)).abs() > 0.0001 {
                    self.seq.width_now = Some(w);
                    self.ctl_at(c::SQ_WIDTH, w, t);
                }
            }
            // The space chopper.
            {
                let x = self.get("x_space_chop");
                let mut g = 1.0;
                if x > 0.0 && !in_lock && !beatless {
                    let pal = self.pal_of();
                    let hk = ((hash(seed, bar.div_euclid(16) as f64, 5701.0) * 4.0).floor() as i64).min(3);
                    let fig = if pal > 0 {
                        world_fig(pal, hk, bar)
                    } else {
                        match hk {
                            0 => vec![0, 3, 6, 8, 10, 13],
                            1 => world_fig(5, 0, bar),
                            2 => world_fig(5, 1, bar),
                            _ => vec![0, 3, 5, 8, 11, 13],
                        }
                    };
                    if !fig.contains(&step) {
                        g = 10f64.powf(-24.0 * x / 20.0);
                    }
                }
                if (g - self.seq.chop_now.unwrap_or(1.0)).abs() > 0.0001 {
                    self.seq.chop_now = Some(g);
                    self.ctl_at(c::SQ_CHOP, g, t);
                }
            }
            // The glitch catch. None in a break or in the breath before a
            // drop.
            {
                let x = self.get("x_glitch_catch");
                let ph = bar.div_euclid(8) as f64;
                if x > 0.0 && !in_lock && !beatless && !bi.in_break && !bi.in_gap && bar.rem_euclid(8) == 7 && hash(seed, ph, 5101.0) < (0.5 * x) && hash(seed, ph - 1.0, 5101.0) >= (0.5 * x) {
                    let mode = ((hash_m(seed, ph, 5102.0) * 4.0).floor() as i64).min(3);
                    let from = if hash_m(seed, ph, 5103.0) < 0.5 { 12 } else { 8 };
                    let catch = |me: &mut Self, len: f64, reps: f64, mode: f64| {
                        let id = me.tick_id();
                        me.ctl_at(c::GL_LEN, len, t);
                        me.ctl_at(c::GL_REPS, reps, t);
                        me.ctl_at(c::GL_MODE, mode, t);
                        me.ctl_at(c::GL_ID, id, t);
                    };
                    if mode == 3 {
                        for (at, len, reps) in [(12, 2.0, 1.0), (14, 1.0, 1.0), (15, 0.5, 2.0)] {
                            if step == at {
                                catch(self, step_dur * len, reps, 3.0);
                            }
                        }
                    } else if step == from {
                        let len = step_dur * [1.0, 2.0, 0.5, 0.667][((hash_m(seed, ph, 5104.0) * 4.0).floor() as usize).min(3)];
                        catch(self, len, (((16 - from) as f64 * step_dur) / len).round().clamp(2.0, 16.0), mode as f64);
                    }
                }
            }
            // The flare on a throw (`x_listen_throws`, with `x_fx_listen`
            // up): as the conductor throws something into the echo.
            if self.get("x_fx_listen") > 0.0 && self.get("x_listen_throws") > 0.5 && self.throw_in(n, 0) {
                let id = self.tick_id();
                self.ctl_at(c::FX_FLARE_ID, id, t);
            }
            // The vocoder's stepped vowels.
            if self.get("x_vocode_inst") > 0.0 && self.get("x_vocode_src") > 0.67 && !in_lock && !beatless {
                let sec = bar.div_euclid(16) as f64;
                let fig = world_fig(self.pal_of(), ((hash(seed, sec, 5801.0) * 4.0).floor() as i64).min(3) + bar.rem_euclid(2), bar);
                if fig.contains(&step) {
                    let one = ((hash(seed, sec, 5802.0) * 4.0).floor() as i64).min(3);
                    let two = (one + 1 + ((hash(seed, sec, 5803.0) * 3.0).floor() as i64).min(2)) % 4;
                    let id = self.tick_id();
                    self.ctl_at(c::VC_VOWEL, if hash(seed, n as f64, 5804.0) < 0.5 { one } else { two } as f64, t);
                    self.ctl_at(c::VC_STEPDUR, step_dur, t);
                    self.ctl_at(c::VC_STEP_ID, id, t);
                }
            }
            // A snag of the tape.
            {
                let x = self.get("x_tape_age");
                if x > 0.0 && hash_m(seed, bar as f64, 5901.0) < (x / 18.0) && step == ((hash_m(seed, bar as f64, 5902.0) * 16.0).floor() as i64).min(15) {
                    let id = self.tick_id();
                    self.ctl_at(c::TP_SNAG_AMT, 0.09 * (1.0 - 2f64.powf(-(1.5 + (2.5 * hash_m(seed, bar as f64, 5903.0))) / 12.0)), t);
                    self.ctl_at(c::TP_SNAG_ID, id, t);
                }
                // Its backwards ghost (`x_tape_ghost`): half a bar before
                // a throw into the echo, on this share of them, and not
                // while one is going.
                if x > 0.0 && self.get("x_tape_ghost") > 0.0 && (n >= self.seq.ghost_until || n <= self.seq.ghost_until - 8) && self.ghost_at(n) && hash(seed, n as f64, 5905.0) < x {
                    self.seq.ghost_until = n + 8;
                    let id = self.tick_id();
                    self.ctl_at(c::TP_GHOST_LEN, 8.0 * step_dur, t);
                    self.ctl_at(c::TP_GHOST_ID, id, t);
                }
            }
        }
        // Clicks and taps (`x_micro`): two small sounds on the hand drums'
        // strip, each going round in a cycle of its own, five sixteenths
        // and seven, against the sixteen of the bar. Which has which, and
        // which steps of each cycle sound, is new every sixteen bars; the
        // dial is how many of them do. They play on through the drops and
        // stop for the airlock.
        if x_micro > 0.0 && !in_lock && !beatless {
            let sec = bar.div_euclid(16);
            let k = n - (sec * 256);
            let per: i64 = if hash(seed, sec as f64, 149.0) < 0.5 { 5 } else { 7 };
            let kp = k.rem_euclid(per);
            let kq = k.rem_euclid(12 - per);
            let hp = hash(seed, (sec * 16 + kp) as f64, 149.5);
            let hq = hash(seed, (sec * 16 + kq) as f64, 151.5);
            // (The evolving cell on these too, `x_mutate` with
            // `x_mutate_wide` up: see seq.scd.)
            let wide = self.get("x_mutate") > 0.0 && self.get("x_mutate_wide") > 0.5;
            let as_is = |hit: bool| Mutated { play: hit, flip: None, ratchet: false, soft: false };
            let (hit_p, hit_q) = (hp < (0.08 + (0.3 * x_micro)), hq < (0.06 + (0.2 * x_micro)) || (kq == 0 && x_micro > 0.3));
            let mu_p = if wide { self.mut_of(seed, bar, 32 + kp, hit_p) } else { as_is(hit_p) };
            let mu_q = if wide { self.mut_of(seed, bar, 44 + kq, hit_q) } else { as_is(hit_q) };
            if mu_p.play {
                // A ping on a note of the riddim's pentatonic, three or
                // four octaves over the root, a little late, to the right.
                let penta: [f64; 5] = r.mode.penta();
                let h2 = (hp * 71.3) % 1.0;
                let mut hz = midicps(r.root as f64 + 48.0 + penta[((h2 * 5.0).floor() as usize).min(4)] + if kp % 2 == 1 { 12.0 } else { 0.0 });
                while hz < 800.0 {
                    hz *= 2.0;
                }
                let mut p = note_args();
                p[np::MODE] = 1.0;
                p[np::FREQ] = hz as f32;
                p[np::DECAY] = (0.018 + (h2 * 0.037)) as f32;
                p[np::AMP] = ((0.63 + (h2 * 0.37)) * trim * MICRO_PING * if mu_p.soft { 0.5 } else { 1.0 }) as f32;
                p[np::PAN] = (0.45 + (h2 * 0.4)) as f32;
                self.note(voice::PERC, t + (hp * 0.012), p);
                if mu_p.ratchet {
                    p[np::AMP] = ((0.63 + (h2 * 0.37)) * trim * MICRO_PING * 0.6) as f32;
                    self.note(voice::PERC, t + (hp * 0.012) + (step_dur * 0.5), p);
                }
            }
            if mu_q.play {
                // A tap, a block of wood, to the left.
                let h3 = hash(seed, sec as f64, 152.5);
                let mut p = note_args();
                p[np::MODE] = 2.0;
                p[np::FREQ] = (520.0 * 2f64.powf(h3 * 0.8)) as f32;
                p[np::DECAY] = (0.025 + (hq * 0.035)) as f32;
                p[np::AMP] = (if kq == 0 { 1.0 } else { 0.6 } * trim * MICRO_TAP * if mu_q.soft { 0.5 } else { 1.0 }) as f32;
                p[np::PAN] = -0.6;
                self.note(voice::PERC, t, p);
                if mu_q.ratchet {
                    p[np::AMP] = (if kq == 0 { 1.0 } else { 0.6 } * trim * MICRO_TAP * 0.6) as f32;
                    self.note(voice::PERC, t + (step_dur * 0.5), p);
                }
            }
        }
        // Hypnotic polymetric techno sequence (`x_seq`): odd-length (7, 9, 11,
        // or 13 step) modular/acid cells cycling against the 4/4 bar on the
        // stab strip, with unsynced 23- and 13-bar filter drift. When
        // `x_squelch` is up, the sequence morphs toward FM/formant squelch.
        // (It is a part of its own: a block of the plan that has the chord
        // stab sitting out does not take it away. It used to, and under
        // the locked bass styles, which vary the upper layers, it was gone
        // for eight bars at a time.)
        // (Where the arpeggio has a block, the sequence sits it out: the
        // two are never heard at once. In a bar of triplets the arpeggio
        // is out and the sequence has the bar, as it always had.)
        // (And it waits where a relay has the other voice's turn.)
        if x_seq > 0.0 && !in_lock && !(arp_on && !in_triplet) && self.seq.held != 1 {
            let sec = bar.div_euclid(16);
            let k = n - (sec * 256);
            let len: i64 = [7, 9, 11, 13][((hash(seed, sec as f64, 191.0) * 4.0).floor() as usize).min(3)];
            let pos_c = k.rem_euclid(len);
            let h = hash(seed, (sec * 16 + pos_c) as f64, 193.0);
            // (The evolving cell on the sequence too: see seq.scd.)
            let hit_a = pos_c == 0 || h < (0.22 + (0.58 * x_seq));
            let mu = if self.get("x_mutate") > 0.0 && self.get("x_mutate_wide") > 0.5 {
                self.mut_of(seed, bar, if pos_c == 0 { 0 } else { 16 + pos_c }, hit_a)
            } else {
                Mutated { play: hit_a, flip: None, ratchet: false, soft: false }
            };
            if mu.play {
                let cell: [f64; 5] = match r.mode {
                    Mode::Phrygian => [0.0, 1.0, 7.0, 10.0, 12.0],
                    Mode::Ionian => [0.0, 4.0, 7.0, 11.0, 12.0],
                    Mode::Mixolydian => [0.0, 4.0, 7.0, 10.0, 12.0],
                    _ => [0.0, 3.0, 7.0, 10.0, 12.0],
                };
                let h2 = (h * 73.1) % 1.0;
                let semi = mu.flip.unwrap_or(if pos_c == 0 { 0.0 } else { cell[((h2 * 5.0).floor() as usize).min(4)] });
                let mut hz = midicps(r.root as f64 + 24.0 + semi + if ((h * 31.7) % 1.0) < 0.28 { 12.0 } else { 0.0 });
                while hz < 200.0 {
                    hz *= 2.0;
                }
                let cut = 420.0 * 2f64.powf(1.2 + (drift(seed, 31.0, pos, 23.0) * 1.9) + (drift(seed, 32.0, pos, 13.0) * 0.7));
                let acc = if pos_c == 0 || ((h * 59.3) % 1.0) < 0.3 { 0.85 } else { 0.25 };
                let fm_r = [2.0, 2.76, 1.414, 3.5][((hash(seed, sec as f64, 194.0) * 4.0).floor() as usize).min(3)];
                let mut p = note_args();
                p[np::FREQ] = hz as f32;
                p[np::AMP] = ((0.55 + (0.35 * acc)) * trim * (0.45 + (0.55 * x_seq)) * if mu.soft { 0.5 } else { 1.0 }) as f32;
                p[np::DUR] = (step_dur * (0.7 + (acc * 0.65))) as f32;
                p[np::PAN] = if pos_c % 2 == 1 { 0.34 } else { -0.34 };
                p[np::CUTOFF] = (cut * acid_mul) as f32;
                p[np::ACID_RES] = (0.45 + (0.35 * acc) + acid_res) as f32;
                p[np::ACID_ACCENT] = acc as f32;
                p[np::ACID_SQUELCH] = (x_squelch * 0.75) as f32;
                p[np::ACID_FM_RATIO] = fm_r as f32;
                p[np::ACID_CHIRP_HZ] = (16.0 + (h2 * 30.0)) as f32;
                p[np::ACID_VOWEL] = ((h + drift(seed, 33.0, pos, 19.0)) % 1.0) as f32;
                tone(&mut p, false);
                self.note(voice::ACID_STAB, t, p);
                if mu.ratchet {
                    p[np::AMP] = ((0.55 + (0.35 * acc)) * trim * (0.45 + (0.55 * x_seq)) * 0.6) as f32;
                    p[np::DUR] = (step_dur * (0.7 + (acc * 0.65)) * 0.5) as f32;
                    self.note(voice::ACID_STAB, t + (step_dur * 0.5), p);
                }
            }
        }
        // The arpeggiator (`x_arp`), on the stab's strip: the bar's chord
        // as the stab would play it, one note at a time over one to three
        // octaves, on the acid voice or, by `x_super`, a supersaw pluck.
        // What its dials do, where it sits out and how its filter moves
        // are said in `engine/seq.scd`.
        if arp_on && !in_lock && !in_triplet && !self.muted_at("stab", n) {
            let rate = ((self.get("x_arp_rate") * 3.0).floor() as i64).clamp(0, 2);
            let shape = ((self.get("x_arp_shape") * 4.0).floor() as i64).clamp(0, 3);
            let span = 1 + ((self.get("x_arp_span") * 3.0).floor() as i32).clamp(0, 2);
            if rate > 0 || step % 2 == 0 {
                let k = n - (bar.div_euclid(16) * 256);
                let base: Vec<f64> = voiced(self.chord_hz(&r, &ext(&chord), 55, 4)).into_iter().map(|hz| self.scale_snap(hz, &r)).collect();
                let mut ladder: Vec<f64> = Vec::new();
                for o in 0..span {
                    for f in &base {
                        let x = f * 2f64.powi(o);
                        if ladder.iter().all(|y| ((x / y) - 1.0).abs() > 0.001) {
                            ladder.push(x);
                        }
                    }
                }
                ladder.sort_by(|x, y| x.partial_cmp(y).unwrap());
                let size = ladder.len();
                let up: Vec<usize> = (0..size).collect();
                let order: Vec<usize> = match shape {
                    0 => up,
                    1 => up.into_iter().rev().collect(),
                    2 => {
                        if size < 3 {
                            up
                        } else {
                            up.iter().copied().chain((1..size - 1).rev()).collect()
                        }
                    }
                    _ => {
                        // (Numbers drawn one after another from one
                        // generator: see `engine/seq.scd`.)
                        let mut rv = Rng::new((seed * 7.0) + 313.0);
                        let keys: Vec<f64> = (0..size).map(|_| rv.next()).collect();
                        let mut o = up;
                        o.sort_by(|a, b| keys[*a].partial_cmp(&keys[*b]).unwrap());
                        o
                    }
                };
                let len_o = order.len() as i64;
                let ix = if rate == 2 { (k.div_euclid(16) + k.rem_euclid(3)).rem_euclid(len_o) } else { (if rate == 0 { k.div_euclid(2) } else { k }).rem_euclid(len_o) };
                let hz = ladder[order[ix as usize]];
                let first = if rate == 2 { k.rem_euclid(3) == 0 } else { ix == 0 };
                let acc = if first { 0.85 } else if step % 4 == 0 { 0.5 } else { 0.25 };
                let cut = 520.0 * 2f64.powf(1.0 + (drift(seed, 34.0, pos, 17.0) * 1.8) + (drift(seed, 35.0, pos, 11.0) * 0.6));
                let lv = (0.5 + (0.4 * acc)) * trim * (0.4 + (0.6 * x_arp));
                let len = step_dur * if rate == 0 { 2.0 } else { 1.0 } * (0.6 + (0.5 * acc));
                let pn = if ix % 2 == 1 { 0.3 } else { -0.3 };
                if x_super < 1.0 {
                    let mut p = note_args();
                    p[np::FREQ] = hz as f32;
                    p[np::AMP] = (lv * super_out) as f32;
                    p[np::DUR] = len as f32;
                    p[np::PAN] = pn;
                    p[np::CUTOFF] = (cut * acid_mul) as f32;
                    p[np::ACID_RES] = (0.35 + (0.3 * acc) + acid_res) as f32;
                    p[np::ACID_ACCENT] = acc as f32;
                    tone(&mut p, false);
                    self.note(voice::ACID_STAB, t, p);
                }
                if x_super > 0.0 {
                    let mut p = note_args();
                    p[np::AMP] = (lv * super_in * SUPER_PLUCK_LEVEL) as f32;
                    p[np::REL] = (len + 0.05) as f32;
                    freqs(&mut p, &[hz, hz, hz * 2.0, hz * 2.0]);
                    p[np::CUTOFF] = (cut * 1.3 * cut_mul) as f32;
                    p[np::CUT_TO] = (cut * 1.3 * cut_mul) as f32;
                    p[np::S_PLUCK] = (0.5 + (0.5 * acc)) as f32;
                    p[np::PAN] = pn;
                    tone(&mut p, false);
                    self.note(voice::SUPER, t, p);
                }
            }
        }
        // Forest / darkpsy duelling FM & formant squelches (`x_squelch`):
        // gated 16th-note creature bursts on the perc strip, alternating
        // high-formant right vs low-FM left across the stereo field.
        if x_squelch > 0.0 && !in_lock {
            let ph = bar.div_euclid(2);
            let hb = hash(seed, ph as f64, 197.0);
            if hb < (0.25 + (0.65 * x_squelch)) {
                let b_start: i64 = [2, 6, 10, 14, 18, 22, 26][((((hb * 29.3) % 1.0) * 7.0).floor() as usize).min(6)];
                let b_len: i64 = 2 + ((((hb * 53.7) % 1.0) * 4.0).floor() as i64).min(3);
                let rel = (bar.rem_euclid(2) * 16) + step;
                if rel >= b_start && rel < (b_start + b_len) {
                    let idx = rel - b_start;
                    let hs = hash(seed, (ph * 32 + rel) as f64, 199.0);
                    let side: f64 = if (ph + idx.div_euclid(2)).rem_euclid(2) == 1 { 1.0 } else { -1.0 };
                    let penta: [f64; 5] = r.mode.penta();
                    let oct = if side > 0.0 { 36.0 } else { 24.0 };
                    let mut hz = midicps(r.root as f64 + oct + penta[((hs * 5.0).floor() as usize).min(4)]);
                    while hz < 220.0 {
                        hz *= 2.0;
                    }
                    let fm_r = [1.414, 2.0, 2.76, 3.5, 5.13][((((hs * 41.9) % 1.0) * 5.0).floor() as usize).min(4)];
                    let mut p = note_args();
                    p[np::FREQ] = hz as f32;
                    p[np::AMP] = ((0.88 + (0.42 * ((hs * 17.3) % 1.0))) * trim * (0.45 + (0.55 * x_squelch))) as f32;
                    p[np::DUR] = (step_dur * (0.65 + (((hs * 23.1) % 1.0) * 0.9))) as f32;
                    p[np::PAN] = (side * 0.72) as f32;
                    p[np::CUTOFF] = if side > 0.0 { 1800.0 } else { 750.0 };
                    p[np::ACID_RES] = 0.72;
                    p[np::ACID_ACCENT] = 0.85;
                    p[np::ACID_SQUELCH] = (0.65 + (0.35 * x_squelch)) as f32;
                    p[np::ACID_FM_RATIO] = fm_r as f32;
                    p[np::ACID_CHIRP_HZ] = (20.0 + (((hs * 67.1) % 1.0) * 42.0)) as f32;
                    p[np::ACID_VOWEL] = ((hs * 83.7) % 1.0) as f32;
                    tone(&mut p, false);
                    self.note(voice::ACID_PERC, t, p);
                }
            }
        }
        // The riser (`x_riser`), on the sigh's strip: climbs into conductor
        // drop returns (4 bars for long drops, 2 bars for 2-bar drops) and
        // crashes on the return downbeat; with the conductor off, or on long
        // stretches with no nearby drop, falls back to 16-bar phrase boundaries
        // without ever building straight into a drop.
        // With breakdowns or the pitched riser on (`x_breakdown`,
        // `x_pitch_riser`), or in a build asked for by hand, risers lead
        // only into the drops that have a build: one sweep from the start
        // of the build to the breath, the noise by as much as `x_riser`
        // says and the climbing tone by `x_pitch_riser`, which starts on
        // the riddim's root (220 to 440 Hz) and goes up one octave over a
        // four-bar build and two over an eight-bar one.
        if riser_new {
            if bi.riser_start > 0 && !in_lock && (x_riser > 0.0 || bi.xp > 0.0) {
                let mut hz = midicps(r.root as f64 + 36.0);
                while hz < 220.0 {
                    hz *= 2.0;
                }
                while hz >= 440.0 {
                    hz /= 2.0;
                }
                let mut p = note_args();
                p[np::DUR] = ((((bi.riser_start * 16) - bi.gap_steps).max(8)) as f64 * step_dur) as f32;
                p[np::AMP] = trim as f32;
                p[np::FALL] = 0.0;
                p[np::LO] = 500.0;
                p[np::HI] = 9000.0;
                p[np::NOISE_MIX] = if x_riser > 0.0 { ((0.4 + (0.6 * x_riser)) * if bi.small { 0.6 } else { 1.0 }) as f32 } else { 0.0 };
                p[np::PITCH_MIX] = if bi.xp > 0.0 { (0.4 + (0.6 * bi.xp)) as f32 } else { 0.0 };
                p[np::ROOT_HZ] = hz as f32;
                p[np::OCTAVES] = if bi.riser_start >= 8 { 2.0 } else { 1.0 };
                self.note(voice::SWEEP, t, p);
            }
        } else if x_riser > 0.0 && step == 0 && !in_lock {
            let lv_r = (0.4 + (0.6 * x_riser)) * trim;
            let b16 = bar.rem_euclid(16);
            let sweep = |me: &mut Self, steps: f64, amp: f64, fall: f32, lo: f32, hi: f32| {
                let mut p = note_args();
                p[np::DUR] = (steps * step_dur) as f32;
                p[np::AMP] = amp as f32;
                p[np::FALL] = fall;
                p[np::LO] = lo;
                p[np::HI] = hi;
                me.note(voice::SWEEP, t, p);
            };
            if d_auto {
                if d_ret4 && (bar + 4) <= life_end {
                    sweep(self, 64.0, lv_r, 0.0, 500.0, 9000.0);
                } else if d_ret2 && (bar + 2) <= life_end {
                    sweep(self, 32.0, lv_r * 0.75, 0.0, 700.0, 7500.0);
                } else if b16 == 12 && !d_near_drop && (bar + 4) <= life_end && hash(seed, bar.div_euclid(16) as f64, 263.0) < x_riser {
                    sweep(self, 64.0, lv_r * 0.85, 0.0, 500.0, 9000.0);
                }
                // (Not under the crash of a drop impact, below.)
                if d_ret_now && bar > 0 && !(bi.drop_now && bi.xi > 0.0) {
                    sweep(self, 16.0, lv_r * 0.85, 1.0, 600.0, 10000.0);
                }
            } else {
                if b16 == 12 && (bar + 4) <= life_end {
                    sweep(self, 64.0, lv_r, 0.0, 500.0, 9000.0);
                }
                if b16 == 6 && hash(seed, bar.div_euclid(16) as f64, 263.0) < x_riser {
                    sweep(self, 32.0, lv_r * 0.7, 0.0, 700.0, 7000.0);
                }
                if b16 == 0 && bar > 0 {
                    sweep(self, 16.0, lv_r * 0.8, 1.0, 600.0, 10000.0);
                }
            }
        }
        // The crash on a drop. Drop impact (`x_drop_impact`): a downward
        // sweep with a splash of cymbal on its front, a bar long, or a bar
        // and a half over half the dial. Without it, where risers lead
        // into builds, the riser's own crash as it was.
        // (The dub hand, `x_dub_build`, takes the crash down, to nothing
        // at full: the kick and the bass are the drop.)
        if bi.drop_now && !in_lock && bar > 0 {
            if bi.xi > 0.0 {
                if bi.xd < 1.0 {
                    let mut p = note_args();
                    p[np::DUR] = (if bi.xi > 0.5 { 24.0 } else { 16.0 } * step_dur) as f32;
                    p[np::AMP] = ((0.55 + (0.45 * bi.xi)) * (1.0 - bi.xd) * trim * if bi.small { 0.5 } else { 1.0 }) as f32;
                    p[np::FALL] = 1.0;
                    p[np::LO] = 500.0;
                    p[np::HI] = 11000.0;
                    p[np::IMPACT] = bi.xi as f32;
                    // (The crash's bell, `x_crash_bell`: the share of
                    // drops whose crash has the cymbal's ringing tones
                    // under its noise. All of them at 1, as it was.)
                    let x_bell = self.get("x_crash_bell");
                    if !(x_bell >= 1.0 || (hash(seed, bar as f64, 977.0) * 29.3) % 1.0 < x_bell) {
                        p[np::BELL] = 0.0;
                    }
                    self.note(voice::SWEEP, t, p);
                }
            } else if riser_new && x_riser > 0.0 {
                let mut p = note_args();
                p[np::DUR] = (16.0 * step_dur) as f32;
                p[np::AMP] = ((0.4 + (0.6 * x_riser)) * trim * 0.85) as f32;
                p[np::FALL] = 1.0;
                p[np::LO] = 600.0;
                p[np::HI] = 10000.0;
                self.note(voice::SWEEP, t, p);
            }
        }
        // Vocal chops (`x_vox`), on the melodica's strip: a figure of two
        // bars, one of four, another every sixteen bars with its notes and
        // vowels moved round, kept in vocal register (200 to 400 Hz) so
        // fundamentals sit below every vowel's F1, and silent when chords are
        // dropped by the conductor.
        if x_vox > 0.0 && !in_lock && !self.muted_at("stab", n) && hash(seed, bar.div_euclid(4) as f64, 271.0) < (0.25 + (0.6 * x_vox) + peak_vox) {
            let hv = hash(seed, bar.div_euclid(16) as f64, 269.0);
            let rel = (bar.rem_euclid(2) * 16 + step) as f64;
            let penta: [f64; 5] = r.mode.penta();
            let h2 = (hv * 61.7) % 1.0;
            for (i, e) in VOX_PATS[((hv * 4.0).floor() as usize).min(3)].iter().enumerate() {
                if e[0] != rel {
                    continue;
                }
                let mut f_vox = midicps(r.root as f64 + 24.0 + penta[(e[2] as usize + (h2 * 5.0).floor() as usize) % 5]);
                while f_vox < 200.0 {
                    f_vox *= 2.0;
                }
                let mut p = note_args();
                p[np::FREQ] = f_vox as f32;
                p[np::DUR] = (e[1] * step_dur) as f32;
                p[np::AMP] = ((0.5 + (0.5 * x_vox)) * trim) as f32;
                p[np::VOWEL] = ((e[3] as usize + (h2 * 3.0).floor() as usize) % 3) as f32;
                p[np::PAN] = if i % 2 == 1 { 0.3 } else { -0.3 };
                p[np::SCOOP] = (0.2 + (((hv * 31.3) % 1.0) * 0.6)) as f32;
                tone(&mut p, false);
                self.note(voice::VOX, t, p);
            }
        }
        // The one sound in the breath before a drop (`x_drop_gap`; the
        // conductor's `build_info` says which, and leaves its strip open):
        // a vocal chop on the root (two of them, a vowel apart, in a breath
        // of two beats), a clap, the tonic chord with its filter open, or
        // a spoken line or a recording. It falls on the breath's first step.
        if hush && bi.cue_kind > 0 {
            let (gs, hb) = (bi.gap_step, bi.hb);
            self.seq.hush = false;
            match bi.cue_kind {
                1 => {
                    if gs == 0 || (gs == 2 && bi.gap_steps >= 8) {
                        let mut f_vox = midicps(r.root as f64 + 24.0);
                        while f_vox < 200.0 {
                            f_vox *= 2.0;
                        }
                        let mut p = note_args();
                        p[np::FREQ] = f_vox as f32;
                        p[np::DUR] = (1.5 * step_dur) as f32;
                        p[np::AMP] = ((0.6 + (0.4 * x_vox)) * trim) as f32;
                        p[np::VOWEL] = (((((hb * 29.3) % 1.0) * 3.0).floor() as i64).min(2) + gs.div_euclid(2)).rem_euclid(3) as f32;
                        p[np::PAN] = 0.0;
                        p[np::SCOOP] = 0.3;
                        tone(&mut p, false);
                        self.note(voice::VOX, t, p);
                    }
                }
                2 => {
                    if gs == 0 {
                        let mut p = note_args();
                        p[np::AMP] = trim as f32;
                        p[np::DECAY] = 0.15;
                        tone(&mut p, false);
                        p[np::MACHINE] = x_clap_machine as f32;
                        self.note(voice::CLAP, td, p);
                    }
                }
                3 => {
                    if gs == 0 {
                        let fr = self.chord_hz(&r, &r.chords[0], 55, 4);
                        if x_piano < 1.0 && x_super < 1.0 {
                            let mut p = note_args();
                            p[np::AMP] = (back * (1.0 - x_piano) * super_out) as f32;
                            p[np::DECAY] = (2.0 * step_dur * 1.2) as f32;
                            freqs(&mut p, &fr);
                            p[np::CUTOFF] = 2800.0;
                            tone(&mut p, true);
                            metal(&mut p);
                            self.note(voice::STAB, t, p);
                        }
                        if let Some(p) = super_stab(1.0, 2.0 * step_dur * 1.2, &fr, 2800.0) {
                            self.note(voice::SUPER, t, p);
                        }
                        if x_piano > 0.0 {
                            let mut p = note_args();
                            p[np::AMP] = (trim * x_piano) as f32;
                            p[np::DECAY] = ((2.0 * step_dur * 1.6) + 0.12) as f32;
                            freqs(&mut p, &fr);
                            p[np::BRIGHT] = 0.9;
                            tone(&mut p, false);
                            self.note(voice::PIANO, t, p);
                        }
                    }
                }
                _ => {
                    if gs == 0 && self.seq.trace.is_none() {
                        // (The voice stops at the drop: the downbeat is the band's.)
                        let (a, b) = ((hb * 71.3) % 1.0, (hb * 43.1) % 1.0);
                        let most = Some((bi.gap_steps as f64 * step_dur) - 0.03);
                        if self.get("x_mc") > 0.3 && self.clip_count("news") > 0 {
                            let hz = self.chord_hz(&r, &chord, 55, 4);
                            self.news_play(a, &hz, t, b, most);
                        } else {
                            self.mic_play(a, b, t, most);
                        }
                    }
                }
            }
            self.seq.hush = true;
        }
        // The visitors: whoever the conductor's script has let in at this
        // step, and whoever a hand has asked for.
        self.seq.manual.retain(|m| n < m.to);
        if !in_lock {
            // (Not this track's own where the next one's is teased,
            // `x_mix_tease`: the strip is let through for that one.)
            let teased = self.tease_at(n).and_then(|(g, _)| voice::of(g.voice?));
            let mut all: Vec<Visit> = self
                .reveals_at(n)
                .iter()
                .filter_map(|g| Some(Visit { voice: voice::of(g.voice?)?, from: g.from, to: g.to, a: g.a.unwrap_or(0.5) }))
                .collect();
            all.extend(self.seq.manual.iter().cloned());
            for vz in all {
                if n >= vz.from && n < vz.to && !(beatless && vz.voice == voice::PERC) && Some(vz.voice) != teased {
                    self.visit(&vz, n, t, &r, &chord, trim, crunch, deep);
                }
            }
        }
    }

    pub fn seq_tick(&mut self) {
        if !self.seq.running {
            // Stopped: the clock is the wall clock.
            self.seq_sync();
            return;
        }
        // (Time: the map from a step to its time as the dials have it now,
        // before any step's time is worked out. A preset loaded with the
        // lift up changed the map between one step of a tick and the next:
        // the first was sent by the old map and the rest by the new, all
        // at once and late, and a move of the conductor's landed after
        // the one that should have followed it.)
        let warp_was = self.seq.warp.clone();
        self.seq_warp();
        let mut moved = false;
        let mut now = self.seq_now();
        let mut pick = self.schedule(now);
        let cur = self.seq.riddim.clone().unwrap();
        // (Or the same riddim written again, after a character dial moved.)
        let fresh = pick.riddim.seed != cur.seed || pick.start != self.seq.riddim_start;
        if fresh {
            // A new riddim, which begins in the quiet of the airlock: the
            // moment to set this clock by the wall clock again.
            // (Not where the last track was mixed into this one, `x_mix`:
            // there is no airlock to hide the grid moving in. See `tick`
            // in `engine/seq.scd`.)
            if pick.riddim.mix_in.is_none() {
                self.seq_sync();
            }
            now = self.seq_now();
            pick = self.schedule(now);
            // Steps of the riddim that is going are already on their way,
            // up to the lookahead: the conductor's moves among them must
            // not land after the new riddim's first.
            self.cond_jump();
            // The station moves the dials here, between riddims.
            // And the riddim's lean goes on (music/lean.rs).
            self.riddim_dials(&pick, true, true);
            self.set_riddim(pick.riddim.clone(), pick.start, false);
            // (From the first sixteenth, where this tick is no later for
            // it than a step may be: see `tick` in `engine/seq.scd`.)
            self.seq.next_step = (self.step_at(now - LATE - self.seq.riddim_start).ceil() as i64).max(0);
        } else if pick.riddim.feel != cur.feel || pick.riddim.mix_in != cur.mix_in || pick.riddim.mix_out != cur.mix_out || pick.riddim.bars != cur.bars {
            // The same riddim written again in place: the steps already
            // sent stay sent, or they would sound twice.
            self.set_riddim(pick.riddim.clone(), pick.start, false);
        }
        // The map has moved under the riddim in play: the conductor's
        // moves on their way were timed by the old one (see `tick` in
        // `engine/seq.scd`).
        if !fresh {
            let same = match (&warp_was, &self.seq.warp) {
                (None, None) => true,
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                _ => false,
            };
            if !same {
                moved = true;
                self.cond_remap();
            }
        }
        let horizon = now + LOOKAHEAD;
        let mut step_time = self.seq.riddim_start + self.time_of(self.seq.next_step as f64);
        // This tick is late (the machine was busy, or asleep, or the clock
        // was moved on): steps whose moment has passed are left out, and
        // the band comes in on the next sixteenth that can still sound on
        // time. Sent late they would all sound at once. The conductor sets
        // the desk for the step it lands on.
        if step_time < (now - LATE) {
            let was = step_time;
            self.seq.next_step = (self.step_at(now - LATE - self.seq.riddim_start).ceil() as i64).max(0);
            step_time = self.seq.riddim_start + self.time_of(self.seq.next_step as f64);
            // (Further on than anything on its way reaches: the clock was
            // put forward, after a pause or a sleep. The conductor's moves
            // still on their way were for the old place; they landed after
            // the new place's first and stayed, a filter up or a strip
            // muted until the track ended. Not on an ordinary late tick,
            // where they have already run.)
            if !fresh && !moved && (step_time - was) > (LOOKAHEAD + LATENCY) {
                self.cond_remap();
            }
        } else if !moved && step_time > (horizon + (self.seq.base_dur * 2.0)) {
            // The clock has gone back within the riddim: play from there,
            // and the conductor's moves already on their way are dropped.
            self.cond_jump();
            self.seq.next_step = (self.step_at(now - self.seq.riddim_start).ceil() as i64).max(0);
            step_time = self.seq.riddim_start + self.time_of(self.seq.next_step as f64);
        }
        while step_time < horizon {
            let n = self.seq.next_step;
            self.play_step(n, step_time - now + LATENCY);
            self.seq.next_step += 1;
            step_time = self.seq.riddim_start + self.time_of(self.seq.next_step as f64);
        }
    }

    pub fn send_band(&mut self) {
        if !self.seq.running {
            // Stopped: still show what the broadcast has reached.
            let pick = self.schedule(self.seq_now());
            self.seq.base_dur = 60.0 / pick.riddim.bpm / 4.0;
        self.seq.step_dur = self.seq.base_dur;
            self.seq.riddim_start = pick.start;
            self.seq.riddim = Some(pick.riddim);
            self.seq_warp();
            // (The key shown is read from the conductor's script: this
            // riddim's, not the last one played.)
            if let Some(r) = self.seq.riddim.clone() {
                self.cond_ensure(&r);
            }
        }
        let Some(r) = self.seq.riddim.clone() else { return };
        let bar = self.bar_now();
        // The riddim's record follows the riddim, stopped or playing, and
        // the plan's block.
        if self.seq.sent_key != Some((r.seed, r.feel, r.bars, bar.max(0).div_euclid(8))) {
            self.send_riddim();
        }
        let label = r.block_at(bar.max(0)).map(|b| format!(", {}", b.label)).unwrap_or_default();
        let m = format!(
            "{{\"t\":\"band\",\"band\":{{\"playing\":{},\"bar\":{},\"bars\":{},\"bpm\":{},\"key\":{},\"skeleton\":{},\"name\":{},\"seed\":{},\"held\":{},\"offset\":{}}}}}",
            if self.seq.running { 1 } else { 0 },
            bar,
            r.bars,
            jnum(r.bpm),
            jstr(&format!("{}{}", NOTE_NAMES[(r.root + self.key_at(&r, bar.max(0))).rem_euclid(12) as usize], if r.mode == Mode::Phrygian { " phrygian" } else if r.mode.is_major() { " major" } else { " minor" })),
            jstr(r.skeleton.name()),
            jstr(&format!("{}{}", r.name, label)),
            jstr(&format!("{}", r.seed as i64)),
            if self.clock.held.is_some() { 1 } else { 0 },
            jnum(round_to(self.seq.offset, 0.01))
        );
        self.push_band(m);
        // (The visualizer's revision: has what a score would say changed?)
        self.viz_check();
    }

    pub fn seq_begin(&mut self) {
        self.seq_sync();
        let pick = self.schedule(self.seq_now());
        self.seq.base_dur = 60.0 / pick.riddim.bpm / 4.0;
        self.seq.step_dur = self.seq.base_dur;
        self.seq.riddim_start = pick.start;
        self.seq.riddim = Some(pick.riddim);
        self.seq_warp();
    }

    fn seq_start(&mut self) {
        if !self.seq.running {
            self.seq_sync();
            let pick = self.schedule(self.seq_now());
            self.riddim_dials(&pick, true, true);
            self.set_riddim(pick.riddim, pick.start, true);
            self.seq.next_step = (self.step_at(self.seq_now() - self.seq.riddim_start).ceil() as i64).max(0);
            self.seq.running = true;
            let r = self.seq.riddim.clone().unwrap();
            self.cond_hook(&r, Hook::Start, 0.0);
        }
        self.send_band();
    }
    fn seq_stop(&mut self) {
        self.seq.running = false;
        // (The conductor gives back what it borrowed first, and then every
        // leaning dial goes back where the hand left it. The other way
        // round, a dial that both leaned and was borrowed, the chopped
        // space in a plot twist's second act, was given back to the
        // track's own place after the lean had let go of it, and that
        // place was the hand's from then on.)
        if let Some(r) = self.seq.riddim.clone() {
            self.cond_hook(&r, Hook::Stop, 0.0);
        }
        self.lean_clear();
        // What only the steps set goes back to rest: the returns' gate
        // (Stop on a closed sixteenth of the space chopper left the echo
        // and the chamber 16 dB down, and the recordings and the room
        // tone through them, until the next Start), the desk's width and
        // the vocoder's hold.
        if self.seq.chop_now.is_some_and(|g| (g - 1.0).abs() > 0.0001) {
            self.seq.chop_now = Some(1.0);
            self.ctl_at(crate::events::ctl::SQ_CHOP, 1.0, 0.0);
        }
        if self.seq.width_now.is_some_and(|w| (w - 1.0).abs() > 0.0001) {
            self.seq.width_now = Some(1.0);
            self.ctl_at(crate::events::ctl::SQ_WIDTH, 1.0, 0.0);
        }
        if self.seq.hold_sent {
            self.seq.hold_sent = false;
            self.ctl_at(crate::events::ctl::VC_HOLD, 0.0, 0.0);
        }
        self.send_band();
    }

    /// play | stop | skip | hold | unhold | broadcast
    pub fn band_op(&mut self, op: &str) {
        let now = self.seq_now();
        match op {
            "play" => self.seq_start(),
            "stop" => self.seq_stop(),
            // Skip: move this machine's clock to the next riddim.
            "skip" => {
                self.clock_hold(now, false);
                self.seq.offset += (self.end_of(now) - now) + 0.2;
            }
            "hold" => self.clock_hold(now, true),
            "unhold" => self.clock_hold(now, false),
            // Back to the broadcast as everyone would hear it.
            "broadcast" => {
                self.clock_hold(now, false);
                self.seq.offset = 0.0;
            }
            _ => {}
        }
        self.send_band();
    }

    /// The whole machine from one button. Start is the band with the
    /// conductor on. Stop is everything that makes sound.
    pub fn show_op(&mut self, op: &str) {
        match op {
            "start" => {
                self.set_key("cond_auto", 1.0);
                self.seq_start();
            }
            "stop" => {
                self.seq_stop();
                self.tape_stop();
                self.set_key("room_on", 0.0);
                // A cloud left frozen would never die away.
                self.set_key("cloud_freeze_now", 0.0);
            }
            _ => {}
        }
        self.send_band();
    }

    /// "Play one now", from the Lab: a visitor comes in at the next bar
    /// line, for four bars (the siren for one).
    pub fn seq_visit(&mut self, v: u8, x: f64) {
        if x > 0.5 && self.seq.running {
            let from = ((self.seq.next_step + 1) as f64 / 16.0).ceil() as i64 * 16;
            let a = self.rng.f() as f64;
            let len = match v {
                voice::SIREN => 16,
                voice::DRONE => 128,
                _ if self.seq.visit_bars > 0 => self.seq.visit_bars * 16,
                _ => 64,
            };
            self.seq.manual.push(Visit { voice: v, from, to: from + len, a });
        }
    }
    /// "Hook and answer now": the melodica and the horn together.
    pub fn seq_visit_horn(&mut self, x: f64) {
        if x > 0.5 && self.seq.running {
            let from = ((self.seq.next_step + 1) as f64 / 16.0).ceil() as i64 * 16;
            let a = self.rng.f() as f64;
            for v in [voice::MELODICA, voice::HORN] {
                self.seq.manual.push(Visit { voice: v, from, to: from + 64, a });
            }
        }
    }

    /// Every note the band would play over `bars` bars from `bar` of the
    /// riddim at the clock's moment, as played (swing, lag, hands,
    /// returns), with its time in seconds from the first of those bars.
    /// Nothing is sent. `/sd/dev/perf` posts the same from SuperCollider.
    pub fn perf(&mut self, bar: i64, bars: i64) -> Vec<(u8, f64, NoteArgs)> {
        let pick = self.schedule(self.seq_now());
        // (Between tracks: this riddim's lean, as when it starts.)
        self.riddim_dials(&pick, true, false);
        self.seq.base_dur = 60.0 / pick.riddim.bpm / 4.0;
        self.seq.step_dur = self.seq.base_dur;
        self.seq.riddim_start = pick.start;
        self.seq.riddim = Some(pick.riddim);
        self.seq_warp();
        self.seq.last_bass = None;
        self.seq.last_mid = None;
        self.seq.slide_next = false;
        self.seq.bass_quiet = 0;
        self.seq.bass_armed = true;
        self.seq.trace = Some(Vec::new());
        let base_dur = self.seq.base_dur;
        for n in (bar * 16)..((bar + bars) * 16) {
            let when = if self.seq.warp.is_none() { (n - (bar * 16)) as f64 * base_dur } else { self.time_of(n as f64) - self.time_of((bar * 16) as f64) };
            self.play_step(n, when);
        }
        self.lean_clear();
        self.seq.trace.take().unwrap_or_default()
    }

    /// The visualizer's score for the riddim at the clock's moment, as it
    /// would be with the band playing (this riddim's lean on the desk, as
    /// `perf` and `dump` have it), for `spacedub-cli viz-score` and the
    /// tests. Nothing is sent.
    pub fn viz_score_at_clock(&mut self) -> String {
        let pick = self.schedule(self.seq_now());
        self.riddim_dials(&pick, true, false);
        self.seq.base_dur = 60.0 / pick.riddim.bpm / 4.0;
        self.seq.step_dur = self.seq.base_dur;
        self.seq.riddim_start = pick.start;
        self.seq.riddim = Some(pick.riddim.clone());
        self.cond_ensure(&pick.riddim);
        self.seq_warp();
        self.viz_check();
        let s = self.viz_score_json().unwrap_or_else(|| "null".into());
        self.lean_clear();
        s
    }

    /// The clock moved to a bar of the riddim (for renders and tests).
    pub fn goto_bar(&mut self, bar: f64) {
        let t = self.seq_now() - self.seq.offset;
        let pk = self.schedule(t);
        let pos = t - pk.start;
        self.seq.offset = (bar * 240.0 / pk.riddim.bpm) - pos;
    }
}

fn growl_args(p: &mut NoteArgs, ch: &Character) {
    p[np::SHAPE] = ch.shape as f32;
    p[np::OPEN] = ch.open as f32;
    p[np::RES] = ch.res as f32;
    p[np::GRIT] = ch.grit as f32;
    p[np::PULSE] = ch.pulse as f32;
    p[np::PLUCK] = ch.pluck as f32;
    p[np::STRING] = ch.string as f32;
    p[np::INHARM] = ch.inharm as f32;
    p[np::TREMOR] = ch.tremor as f32;
    p[np::SWELL] = ch.swell as f32;
    p[np::BLOOM] = ch.bloom as f32;
}
