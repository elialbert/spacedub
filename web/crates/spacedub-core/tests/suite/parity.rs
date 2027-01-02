//! The composition, held to the SuperCollider engine line for line.
//!
//! `fixtures/sc_dump_N.txt` are what the SuperCollider engine posted for
//! `/sd/dev/day` and `/sd/dev/dump` on 2026-12-26 (with conductor.scd's lost
//! gestures fixed), at
//! eleven moments and settings (and two more from 2026-12-27, and three with
//! breakdowns in them from 2026-12-28; `sc_dump_8` was posted again that day
//! when `pressure` got crisp returns): every riddim of the day, and for the one
//! playing its record, every block of its plan with the bass phrases in
//! full, and every gesture of the conductor's script. This engine must
//! post the same. Two dumps that match are the same music.

use spacedub_core::controller::{Config, Controller};
use spacedub_core::prng::{round_to, sc_float};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

struct Case {
    n: usize,
    preset: &'static str,
    unix: f64,
    sets: &'static [(&'static str, f64)],
    station: Option<(&'static str, &'static str)>,
}

/// The local time zone the fixtures were made in: US Central, standard.
const TZ: f64 = -21600.0;

const SECOND_AND_THIRD: &[(&str, f64)] = &[
    ("x_melodica", 0.5), ("x_perc", 0.5), ("x_sigh", 0.5), ("x_siren", 0.5), ("x_horn", 0.5), ("x_brake", 0.5),
    ("x_versions", 0.5), ("x_kick_ver", 0.5), ("x_voicing", 0.5), ("x_ghosts", 0.5), ("x_octave", 0.5), ("x_tail", 0.5),
];
const EVERYTHING: &[(&str, f64)] = &[
    ("x_causal", 1.0), ("x_news_drops", 1.0), ("x_kick_throw", 1.0), ("x_strip_sweep", 1.0), ("x_recede", 1.0),
    ("x_melodica", 1.0), ("x_horn", 1.0), ("x_perc", 1.0), ("x_sigh", 1.0), ("x_siren", 1.0), ("x_brake", 1.0),
    ("x_versions", 1.0), ("x_kick_ver", 1.0), ("x_offbeat", 0.6), ("x_phrase4", 0.5), ("x_poly", 0.5),
];

const CASES: &[Case] = &[
    Case { n: 0, preset: "e1", unix: 1798315200.0, sets: &[], station: None },                  // 14:00
    Case { n: 1, preset: "plain", unix: 1798275600.0, sets: &[], station: None },               // 03:00, the day before's
    Case { n: 2, preset: "phrygian", unix: 1798336800.0, sets: &[], station: None },            // 20:00
    Case { n: 3, preset: "odd time", unix: 1798300800.0, sets: &[], station: None },            // 10:00
    Case { n: 4, preset: "e1", unix: 1798315200.0, sets: SECOND_AND_THIRD, station: None },
    Case { n: 5, preset: "e1", unix: 1798315200.0, sets: &[], station: Some(("e1", "deep night")) },
    Case { n: 6, preset: "e1", unix: 1798340400.0, sets: &[], station: Some(("e1", "deep night")) }, // 21:00
    Case { n: 7, preset: "e1", unix: 1798358400.0, sets: &[], station: Some(("e1", "deep night")) }, // 02:00
    Case { n: 8, preset: "pressure", unix: 1798381800.0, sets: EVERYTHING, station: None },
    Case { n: 9, preset: "melodic", unix: 1798175400.0, sets: &[("feel_bass", 4.0)], station: None },
    Case { n: 10, preset: "deep night", unix: 1798456200.0, sets: &[("band_hand", 1.0)], station: None },
    // The bass's subject, on a restless riddim and on Eli's (2026-12-27).
    Case { n: 11, preset: "e1", unix: 1798315200.0, sets: &[("x_subject", 1.0), ("feel_short", 0.0)], station: None },
    Case { n: 12, preset: "melodic", unix: 1798322400.0, sets: &[("x_subject", 0.5), ("feel_restless", 1.0)], station: None },
    // Builds and drops: the house presets' scripts, with their breakdowns
    // and peaks (2026-12-28).
    Case { n: 13, preset: "deep house", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 14, preset: "tech house", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 15, preset: "piano house", unix: 1798315200.0, sets: &[], station: None },
    // The break and the tempo pin: the day at 86 BPM, and a script whose
    // throws are aimed at the break's hits.
    Case { n: 16, preset: "jungle dub", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 17, preset: "ragga jungle", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 18, preset: "halftime", unix: 1798315200.0, sets: &[], station: None },
    // The bass styles of the eighth batch: reese steps, the wobble, and
    // the sub roller.
    Case { n: 19, preset: "techstep", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 20, preset: "dubstep", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 21, preset: "techstep", unix: 1798315200.0, sets: &[("feel_bass", 14.0)], station: None },
    // The MC's fast cadence by itself is in `ragga jungle`'s script (17);
    // and the last two presets of the batch.
    Case { n: 22, preset: "atmo dnb", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 23, preset: "liquid", unix: 1798315200.0, sets: &[], station: None },
    // The Story dials (`STORY_PLAN.md`): the intro, the placed breakdowns
    // and the main dub drop, the outro, the signature move, every
    // chapter's second phrase (locked styles, free ones, and the forms),
    // and under a break the throws aimed at the next break.
    Case { n: 24, preset: "tech house", unix: 1798315200.0, sets: &[("x_arc", 1.0), ("x_intro", 0.8), ("x_outro", 0.8), ("x_motif", 1.0), ("x_switch", 1.0), ("x_once", 1.0)], station: None },
    Case { n: 25, preset: "dub plate", unix: 1798315200.0, sets: &[("x_arc", 1.0), ("x_intro", 0.5), ("x_outro", 0.8), ("x_motif", 1.0), ("x_switch", 1.0)], station: None },
    Case { n: 26, preset: "jungle dub", unix: 1798315200.0, sets: &[("x_arc", 1.0), ("x_intro", 0.9), ("x_outro", 0.6), ("x_motif", 0.6), ("x_switch", 1.0), ("x_drop_trip", 1.0)], station: None },
    Case { n: 27, preset: "techno", unix: 1798315200.0, sets: &[("x_arc", 0.6), ("x_intro", 1.0), ("x_outro", 1.0), ("x_motif", 0.5), ("x_switch", 1.0)], station: None },
    Case { n: 28, preset: "e1", unix: 1798315200.0, sets: &[("x_switch", 1.0), ("x_intro", 0.3), ("x_arc", 0.4), ("x_offbeat", 0.6), ("x_phrase4", 0.5), ("x_poly", 0.5), ("feel_restless", 1.0), ("x_drop_gap", 0.5)], station: None },
    Case { n: 29, preset: "dubstep", unix: 1798322400.0, sets: &[("x_arc", 1.0), ("x_intro", 1.0), ("x_outro", 0.6), ("x_motif", 0.3), ("x_switch", 0.9)], station: None },
    // Gap between tracks at a half (it rests at 0.4, 2026-12-28): the day is
    // dealt with shorter airlocks. Every case above holds it at 1, the gap
    // their dumps were posted with (`with("feel_gap", 1.0)` below); post
    // them again with `feel_gap=1`.
    Case { n: 30, preset: "e1", unix: 1798315200.0, sets: &[("feel_gap", 0.5)], station: None },
    // (14:10: at 14:00 this day is seconds from the end of a riddim, and a
    // dump is posted some seconds after its moment.)
    Case { n: 31, preset: "tech house", unix: 1798315800.0, sets: &[("feel_gap", 0.5)], station: None },
    // New ground, batch 0 (`docs/NEW_GROUND_PLAN.md`): three presets made
    // of dials that were there.
    Case { n: 32, preset: "trip hop", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 33, preset: "deep 140", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 34, preset: "minimal", unix: 1798315200.0, sets: &[], station: None },
    // Key change (`x_key`, batch 1): the bars the key changes at are
    // posted after the gestures. Every drop with the move a tone where the
    // root is A1 and a minor third is asked; every drop a fourth, an octave
    // down; and the main drop alone.
    Case { n: 35, preset: "tech house", unix: 1798315200.0, sets: &[("x_key", 1.0), ("x_key_move", 0.5)], station: None },
    Case { n: 36, preset: "dub plate", unix: 1798315200.0, sets: &[("x_key", 1.0), ("x_key_move", 1.0)], station: None },
    Case { n: 37, preset: "melodic", unix: 1798315200.0, sets: &[("x_key", 0.5), ("x_key_move", 0.25)], station: None },
    // Major keys (`x_major`, batch 1): a day of major riddims with the
    // hook and its answer in the script, and a day half major.
    Case { n: 38, preset: "melodic", unix: 1798315200.0, sets: &[("x_major", 1.0), ("x_melodica", 1.0), ("x_horn", 1.0)], station: None },
    Case { n: 39, preset: "piano house", unix: 1798315200.0, sets: &[("x_major", 0.5)], station: None },
    // And the two presets of the batch.
    Case { n: 40, preset: "lovers rock", unix: 1798318800.0, sets: &[], station: None },
    Case { n: 41, preset: "dub disco", unix: 1798318800.0, sets: &[], station: None },
    // New ground, batch 2: the two presets Eli asked for beside it.
    Case { n: 42, preset: "hip hop", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 43, preset: "chill hip hop", unix: 1798315200.0, sets: &[], station: None },
    // New ground, batch 3: `psydub` and `melodic techno`.
    Case { n: 44, preset: "psydub", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 45, preset: "melodic techno", unix: 1798315200.0, sets: &[], station: None },
    // New ground, batch 4. Steppers (`x_steppers`): a day with half of its
    // riddims moved to four kicks, each named for what it is. The second
    // set of breaks (`x_break_set`) under Switch-up: the throws of the
    // drums aimed at the footwork's hits, and at the next of its six where
    // the bass has its second phrase.
    Case { n: 46, preset: "dub plate", unix: 1798315200.0, sets: &[("x_steppers", 0.5)], station: None },
    Case { n: 47, preset: "jungle dub", unix: 1798315200.0, sets: &[("x_break_set", 1.0), ("x_break_kind", 0.8), ("x_arc", 1.0), ("x_switch", 1.0), ("x_kick_throw", 1.0)], station: None },
    // And the three presets of the batch.
    Case { n: 48, preset: "electro", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 49, preset: "dancehall", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 50, preset: "steppers", unix: 1798315200.0, sets: &[], station: None },
    // New ground, batch 5. The three bass styles: grime, with a new figure
    // in every block of the plan; the log drum under the subject; slides,
    // and the second phrase the bass comes back from a drop with.
    Case { n: 51, preset: "pressure", unix: 1798315200.0, sets: &[("feel_bass", 17.0)], station: None },
    Case { n: 52, preset: "deep house", unix: 1798315200.0, sets: &[("feel_bass", 18.0), ("x_subject", 0.6)], station: None },
    Case { n: 53, preset: "jungle dub", unix: 1798315200.0, sets: &[("feel_bass", 19.0), ("x_switch", 1.0)], station: None },
    // And the four presets of the batch.
    Case { n: 54, preset: "grime", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 55, preset: "amapiano", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 56, preset: "footwork", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 57, preset: "digital dub", unix: 1798315200.0, sets: &[], station: None },
    // More bass, step 1 (posted 2026-12-29, after the merge into `main`).
    // Its three candidate presets: Wobble phrasing and the FM answer,
    // Grime in A and B with the square articulated, and the Deep space
    // bass. And Grime in A and B under Switch-up, whose phrase is a B of
    // the same A.
    Case { n: 58, preset: "dubstep wobble", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 59, preset: "grime hook", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 60, preset: "deep 140 space", unix: 1798315200.0, sets: &[], station: None },
    Case { n: 61, preset: "grime hook", unix: 1798315200.0, sets: &[("x_switch", 1.0), ("x_arc", 1.0)], station: None },
    // New ground, batches 6 to 8: `ambient dub` as saved (Beatless, the ring
    // modulator), and the key the tape brake decides at every brake.
    Case { n: 62, preset: "ambient dub", unix: 1798315200.0, sets: &[], station: None },
    // (Two minutes before the others: this riddim ends six seconds after
    // their moment, and a dump is posted nine seconds after its clock is set.)
    Case { n: 63, preset: "space echo", unix: 1798315080.0, sets: &[("x_brake_key", 1.0)], station: None },
    // Between tracks (`x_between`): the day with every riddim's lean in its
    // feel, the script from the dials as this riddim leans them, and the
    // lean itself ("DUMP lean", "DUMP this track:") at the end.
    // (Two minutes before, as 63 is: see there.)
    Case { n: 64, preset: "space echo", unix: 1798315080.0, sets: &[("x_between", 1.0)], station: None },
    Case { n: 65, preset: "deep house", unix: 1798315200.0, sets: &[("x_between", 0.5)], station: None },
    Case { n: 66, preset: "jungle dub", unix: 1798322400.0, sets: &[("x_between", 1.0)], station: None },
    // The voice as an instrument is the story's (`x_mic_inst`): where the
    // conductor lets it in, on two presets and two days.
    Case { n: 67, preset: "dub plate", unix: 1798315200.0, sets: &[("x_mic_inst", 0.5)], station: None },
    Case { n: 68, preset: "acid warehouse", unix: 1798322400.0, sets: &[("x_mic_inst", 1.0)], station: None },
    // Sitting out (`x_sit_out`): a layer fades right out and comes back.
    Case { n: 69, preset: "techno", unix: 1798315200.0, sets: &[("x_sit_out", 1.0)], station: None },
    Case { n: 70, preset: "steppers", unix: 1798322400.0, sets: &[("x_sit_out", 0.5)], station: None },
    // Story 2.0 (MORE_CREATIVE_SOUNDS.md, batch 5): spotlights, relays, the
    // volume story and the plot twists, each a last pass of the script.
    Case { n: 71, preset: "techno", unix: 1798315200.0, sets: &[("x_spotlight", 1.0), ("x_relay", 1.0)], station: None },
    Case { n: 72, preset: "steppers", unix: 1798322400.0, sets: &[("x_volume_story", 1.0), ("x_plot_twist", 1.0)], station: None },
    Case { n: 73, preset: "dub plate", unix: 1798315200.0, sets: &[("x_plot_twist", 1.0), ("x_spotlight", 0.5)], station: None },
    Case { n: 74, preset: "jungle dub", unix: 1798315200.0, sets: &[("x_plot_twist", 1.0), ("x_relay", 0.6), ("x_volume_story", 0.5)], station: None },
    Case { n: 75, preset: "deep house", unix: 1798315200.0, sets: &[("x_spotlight", 1.0), ("x_relay", 1.0), ("x_volume_story", 1.0), ("x_plot_twist", 1.0)], station: None },
    Case { n: 76, preset: "techno", unix: 1798322400.0, sets: &[("x_plot_twist", 1.0)], station: None },
    Case { n: 77, preset: "acid warehouse", unix: 1798329600.0, sets: &[("x_plot_twist", 1.0)], station: None },
    // The wildcard (`x_wildcard`): a guest of its own for a track.
    Case { n: 78, preset: "techno", unix: 1798315200.0, sets: &[("x_wildcard", 1.0)], station: None },
    Case { n: 79, preset: "dub plate", unix: 1798322400.0, sets: &[("x_wildcard", 1.0)], station: None },
    Case { n: 80, preset: "steppers", unix: 1798329600.0, sets: &[("x_wildcard", 1.0), ("x_wander", 0.5)], station: None },
    // The pools, and the wander's four dials with a range of their own
    // (Eli's answers of 2026-12-31 evening), at three hours.
    Case { n: 81, preset: "techno", unix: 1798315200.0, sets: &[("x_lead_weird", 0.42), ("x_lead_weird_b", 0.75), ("x_lead_weird_c", 0.95), ("x_lead_style", 0.25), ("x_lead_style_b", 0.55), ("x_world_rhythm_b", 0.4), ("x_world_rhythm_c", 0.6), ("echo.pingpong", 0.65), ("x_space_chop", 0.4), ("x_fx_listen", 0.33), ("x_resonator", 0.4), ("x_wander", 1.0), ("x_wander_move", 1.0)], station: None },
    Case { n: 82, preset: "dub plate", unix: 1798322400.0, sets: &[("x_lead_weird", 0.42), ("x_lead_weird_b", 0.75), ("x_lead_weird_c", 0.95), ("x_lead_style", 0.25), ("x_lead_style_b", 0.55), ("x_world_rhythm_b", 0.4), ("x_world_rhythm_c", 0.6), ("echo.pingpong", 0.65), ("x_space_chop", 0.4), ("x_fx_listen", 0.33), ("x_resonator", 0.4), ("x_wander", 1.0), ("x_wander_move", 1.0)], station: None },
    Case { n: 83, preset: "steppers", unix: 1798329600.0, sets: &[("x_lead_weird", 0.42), ("x_lead_weird_b", 0.75), ("x_lead_weird_c", 0.95), ("x_lead_style", 0.25), ("x_lead_style_b", 0.55), ("x_world_rhythm_b", 0.4), ("x_world_rhythm_c", 0.6), ("echo.pingpong", 0.65), ("x_space_chop", 0.4), ("x_fx_listen", 0.33), ("x_resonator", 0.4), ("x_wander", 0.6), ("x_plot_twist", 1.0)], station: None },
    // BASSLINE_VARIETY.md: a locked style unlocked, notes that are not
    // the chord's (all kinds, and each alone), the turnaround bar, a
    // style drawn for the track, and three or four chords.
    Case { n: 84, preset: "techno", unix: 1798315200.0, sets: &[("x_bass_unlock", 1.0), ("feel_restless", 1.0)], station: None },
    Case { n: 85, preset: "darkpsy", unix: 1798315200.0, sets: &[("x_bass_unlock", 0.6), ("x_bass_notes", 1.0)], station: None },
    Case { n: 86, preset: "dub plate", unix: 1798315200.0, sets: &[("x_bass_notes", 1.0), ("x_switch", 1.0)], station: None },
    Case { n: 87, preset: "dubstep", unix: 1798322400.0, sets: &[("x_bass_notes", 0.7), ("x_bass_notes_kind", 0.4), ("x_chords_more", 1.0)], station: None },
    Case { n: 88, preset: "tech house", unix: 1798315200.0, sets: &[("x_bass_turn", 1.0), ("feel_bass_b", 12.0), ("feel_bass_c", 13.0), ("x_bass_notes", 0.5), ("x_bass_notes_kind", 0.6)], station: None },
    Case { n: 89, preset: "steppers", unix: 1798329600.0, sets: &[("x_bass_turn", 0.3), ("x_chords_more", 1.0), ("x_bass_notes", 1.0), ("x_bass_notes_kind", 0.9), ("x_bass_unlock", 0.3)], station: None },
    Case { n: 90, preset: "deep house", unix: 1798315200.0, sets: &[("feel_bass_b", 11.0), ("x_chords_more", 0.5), ("x_bass_turn", 0.6), ("x_bass_unlock", 1.0)], station: None },
    Case { n: 91, preset: "jungle dub", unix: 1798315200.0, sets: &[("x_bass_notes", 1.0), ("x_bass_turn", 1.0), ("x_chords_more", 1.0), ("feel_bass_b", 19.0), ("feel_bass_c", 4.0)], station: None },
    // (A wobble's one note a bar: the turnaround's first kind leaves it as it was and gives way to the next.)
    Case { n: 92, preset: "dubstep", unix: 1798315200.0, sets: &[("x_bass_turn", 1.0)], station: None },
    Case { n: 93, preset: "dubstep", unix: 1798322400.0, sets: &[("x_bass_turn", 0.4), ("x_bass_notes", 1.0)], station: None },
    // (Unlock's second kind on bars that end in their third beat: deep sub, the wobble, slides, deep space.)
    Case { n: 94, preset: "deep house", unix: 1798322400.0, sets: &[("x_bass_unlock", 1.0), ("feel_restless", 1.0)], station: None },
    Case { n: 95, preset: "dubstep", unix: 1798315200.0, sets: &[("x_bass_unlock", 1.0), ("feel_restless", 1.0)], station: None },
    Case { n: 96, preset: "dubstep", unix: 1798329600.0, sets: &[("x_bass_unlock", 1.0), ("feel_restless", 1.0), ("feel_bass", 19.0)], station: None },
    Case { n: 97, preset: "dubstep", unix: 1798322400.0, sets: &[("x_bass_unlock", 1.0), ("feel_restless", 1.0), ("feel_bass", 20.0)], station: None },
    Case { n: 98, preset: "deep house", unix: 1798329600.0, sets: &[("x_bass_unlock", 1.0), ("feel_restless", 1.0), ("feel_bass", 14.0)], station: None },
    // A wide relay (`x_relay_wide`, 2027-01-01): the acid line and the lead,
    // and with no sequence the vocoder and the lead.
    Case { n: 99, preset: "techno", unix: 1798315200.0, sets: &[("x_relay", 1.0), ("x_relay_wide", 1.0), ("x_seq", 0.8)], station: None },
    Case { n: 100, preset: "techno", unix: 1798315200.0, sets: &[("x_relay", 1.0), ("x_relay_wide", 1.0), ("x_seq", 0.0), ("x_vocode_inst", 0.5)], station: None },
    Case { n: 101, preset: "acid throat", unix: 1798329600.0, sets: &[("x_relay", 1.0), ("x_relay_wide", 1.0)], station: None },
    // Styles inside a track and the join across a bar line.
    Case { n: 102, preset: "tech house", unix: 1798315200.0, sets: &[("x_bass_within", 1.0), ("x_bass_join", 1.0)], station: None },
    Case { n: 103, preset: "dub plate", unix: 1798401600.0, sets: &[("x_bass_within", 0.5), ("x_bass_join", 0.5), ("x_chords_more", 1.0)], station: None },
    Case { n: 104, preset: "techno", unix: 1798322400.0, sets: &[("x_bass_within", 1.0), ("x_bass_join", 1.0), ("x_bass_notes", 0.0)], station: None },
    // Mix between tracks (`x_mix`): the day in sets, the planner's kinds,
    // a track that is come into and left, and the stop and jump.
    Case { n: 105, preset: "tech house", unix: 1798315200.0, sets: &[("x_mix", 1.0)], station: None },
    Case { n: 106, preset: "techno", unix: 1798322400.0, sets: &[("x_mix", 1.0), ("x_mix_glide", 3.0)], station: None },
    Case { n: 107, preset: "tech house", unix: 1798315500.0, sets: &[("x_mix", 1.0), ("x_mix_kind", 2.0), ("x_mix_bars", 16.0)], station: None },
    // Hold on a mixed track: the track with no mix (`clock_hold`).
    Case { n: 108, preset: "tech house", unix: 1798315800.0, sets: &[("x_mix", 1.0), ("band_hold", 1.0)], station: None },
    Case { n: 109, preset: "techno", unix: 1798323600.0, sets: &[("x_mix", 1.0), ("x_mix_glide", 3.0), ("band_hold", 1.0)], station: None },
    // The tease (`x_mix_tease`): the next track's hook written on a drum bridge.
    Case { n: 110, preset: "tech house", unix: 1798315200.0, sets: &[("x_mix", 1.0), ("x_mix_kind", 1.0), ("x_melodica", 0.6), ("x_mix_tease", 1.0)], station: None },
    Case { n: 111, preset: "deep house", unix: 1798322400.0, sets: &[("x_mix", 1.0), ("x_mix_kind", 1.0), ("x_mix_tease", 0.5)], station: None },
    // Classic basslines, from the tests' own catalog (`catalog` 2, which is
    // no dial: every track draws a line): the day and a track with a line,
    // at three moments, one of them mixed into the next. (A station's
    // two presets are the tests' in this engine and the repository's in
    // the other, which `feel_gap` at 1 makes two timetables: the station
    // is in `catalog.rs`, and was looked at on the dev engine by hand.)
    Case { n: 112, preset: "steppers", unix: 1798315200.0, sets: &[("catalog", 2.0)], station: None },
    Case { n: 113, preset: "lovers rock", unix: 1798322400.0, sets: &[("catalog", 2.0), ("x_switch", 1.0), ("x_echo_bass", 1.0), ("x_key", 1.0)], station: None },
    Case { n: 114, preset: "dub plate", unix: 1798336800.0, sets: &[("catalog", 2.0), ("x_mix", 1.0)], station: None },
    // And from the repository's (`catalog` 1), at the first track of a
    // day, which draws a line. A line added to `config/riddims.tsv` or
    // taken out deals these again: they are posted again with it.
    Case { n: 115, preset: "steppers", unix: 1798315200.0, sets: &[("catalog", 1.0)], station: None },
];

/// The repository's config with the presets as they were when the
/// fixtures were posted (`tests/fixtures/presets`, copied from
/// `config/presets` by whoever posts fixtures again): a preset saved from
/// the panel since is another preset, and SuperCollider has not been asked
/// about it.
fn posted() -> Config {
    crate::kept(&root(), 48000.0, TZ)
}

/// `catalog` among a case's dials is no dial: it is which catalog of
/// classic basslines the case draws from, as `setup` in
/// scripts/dev-post.py has it. None unless the case says (`posted`), 1
/// the repository's, 2 the tests' own.
fn catalog_of(c: &mut Controller, sets: &[(&str, f64)]) {
    match sets.iter().filter(|(k, _)| *k == "catalog").last().map(|(_, v)| *v as i64) {
        Some(1) => c.catalog = spacedub_core::music::catalog::Catalog::shipped(),
        Some(2) => c.catalog = crate::catalog::synthetic(),
        _ => {}
    }
}

// (Every fixture is posted with Between tracks at 0, which the presets
// have had at 50% since 2026-12-29, unless its case names the dial: the
// fixtures of before that are the presets without it, and a case of
// `x_between` says how much.)
fn dump(case: &Case) -> Vec<String> {
    let mut cfg = posted().with("feel_gap", 1.0).with("x_between", 0.0);
    cfg.preset_name = Some(case.preset.to_string());
    let mut c = Controller::new(cfg);
    // (`band_hold` is no dial: Hold is pressed once the dials are set, as
    // `setup` in scripts/dev-post.py does.)
    let hold = case.sets.iter().any(|(k, v)| *k == "band_hold" && *v > 0.5);
    let sets: Vec<(&str, f64)> = case.sets.iter().filter(|(k, _)| *k != "band_hold" && *k != "catalog").cloned().collect();
    catalog_of(&mut c, case.sets);
    for (k, v) in &sets {
        c.p(k, *v);
    }
    c.begin(0.0, case.unix, 0.0);
    // As the engine does every half second: this deals the day.
    c.send_band();
    if let Some((day, night)) = case.station {
        c.station_set(true, day, night, 86400.0);
        // The mix is taken at the start of the riddim in play, and where
        // that riddim starts depends on the dials the mix has just set. So
        // what one switching-on leaves depends on the dials of before it.
        // Asked for three times more, each after the dials have rested and
        // the day is dealt again, it has settled, whatever was there
        // before. (The fixtures are posted the same way: `setup` in
        // scripts/dev-post.py.)
        for k in 0..3 {
            c.mono = 5.0 * (k + 1) as f64;
            c.send_band();
            c.station_set(true, day, night, 86400.0);
            for (k, v) in &sets {
                c.p(k, *v);
            }
        }
    }
    // The dials have rested: a changed day is dealt again.
    c.mono += 5.0;
    if hold {
        c.band_op("hold");
    }
    let list = c.day_list(case.unix);
    let mut out = vec![format!("DAY {} riddims", list.len())];
    for (i, e) in list.iter().enumerate() {
        let r = &e.riddim;
        out.push(format!("DAY {} +{}min {} bpm {} bars {} seed {}", i, sc_float(round_to((e.start - list[0].start) / 60.0, 0.1)), sc_float(r.bpm), r.bars, r.name, r.seed as i64));
    }
    let now = c.seq_now();
    out.extend(c.dump(now));
    out
}

#[test]
fn dumps_match_supercollider_line_for_line() {
    assert!(root().join("web/crates/spacedub-core/tests/fixtures/presets/e1.yaml").exists(), "the repository's presets are not where the test expects them");
    // Every case is tried, so that one run says all the fixtures a change
    // moved (each has to be posted again by the SuperCollider engine).
    let mut moved = Vec::new();
    for case in CASES {
      let same = std::panic::catch_unwind(|| {
        let want = std::fs::read_to_string(root().join(format!("web/crates/spacedub-core/tests/fixtures/sc_dump_{}.txt", case.n))).unwrap();
        let want: Vec<&str> = want.lines().collect();
        let got: Vec<String> = dump(case);
        // SD_DUMP_TO=FOLDER writes what this engine said, to diff by hand.
        if let Ok(to) = std::env::var("SD_DUMP_TO") {
            let _ = std::fs::write(format!("{}/rust_dump_{}.txt", to, case.n), got.join("\n") + "\n");
        }
        for (i, (w, g)) in want.iter().zip(got.iter()).enumerate() {
            assert_eq!(w, g, "case {} ({} at {}), line {}", case.n, case.preset, case.unix, i + 1);
        }
        assert_eq!(want.len(), got.len(), "case {}: a different number of lines", case.n);
      });
      if same.is_err() {
          moved.push(case.n);
      }
    }
    assert!(moved.is_empty(), "dumps that differ from SuperCollider's: {:?}", moved);
}

/// Nothing the generator writes goes below the lowest note the sub is
/// allowed: D1.
#[test]
fn no_bass_note_below_the_lowest() {
    use spacedub_core::music::riddim::{generate, Feel};
    use spacedub_core::prng::{midicps, seed_mix};
    let mut low = f64::MAX;
    let feels = [
        Feel::default(),
        Feel { slow: 0.38, sparse: 0.32, static_: 0.29, restless: 0.89, phrygian: 0.33, offbeat: 0.5, phrase4: 0.5, poly: 0.5, bass: 0.0, four_floor: 0.0, fast: 0.0, dancehall: 0.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, ..Default::default() },
        Feel { slow: 0.0, sparse: 0.0, static_: 0.88, restless: 0.35, phrygian: 0.65, offbeat: 0.0, phrase4: 0.0, poly: 0.0, bass: 6.0, four_floor: 1.0, fast: 0.0, dancehall: 0.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, ..Default::default() },
        Feel { slow: 0.0, sparse: 0.0, static_: 0.85, restless: 0.55, phrygian: 1.0, offbeat: 0.0, phrase4: 0.0, poly: 0.0, bass: 7.0, four_floor: 1.0, fast: 0.72, dancehall: 0.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, ..Default::default() },
    ];
    for i in 0..500 {
        let r = generate(seed_mix(i as f64, 777.0), None, &feels[i % 4], 36.7);
        for ph in r.bass_phrases.iter().chain(std::iter::once(&r.bass)) {
            for bar in ph {
                for e in bar {
                    low = low.min(midicps(r.root as f64 + e[1]));
                }
            }
        }
    }
    assert!(low >= 36.7 * 0.995, "a bass note at {:.2} Hz", low);
}

/// The same seed always gives the same numbers as sclang's generator.
#[test]
fn the_generator_repeats() {
    use spacedub_core::prng::{seed_mix, Rng};
    let mut r = Rng::new(12345.0);
    let a: Vec<f64> = (0..4).map(|_| r.next()).collect();
    let mut r = Rng::new(12345.0);
    let b: Vec<f64> = (0..4).map(|_| r.next()).collect();
    assert_eq!(a, b);
    // The first riddim of 2026-12-26's day, as SuperCollider listed it.
    assert_eq!(seed_mix(spacedub_core::music::clock::day_seed(spacedub_core::music::clock::day_of(1798315200.0, TZ)), 1.0) as i64, 906639792);
}

#[test]
fn four_on_the_floor_and_on_the_beat_bass() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::seed_mix;
    let feel = Feel { slow: 0.0, sparse: 0.0, static_: 0.88, bass: 6.0, restless: 0.35, phrygian: 0.65, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 1.0, fast: 0.0, dancehall: 0.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, ..Default::default() };
    for i in 0..20 {
        let r = generate(seed_mix(i as f64, 999.0), None, &feel, 36.7);
        assert_eq!(r.skeleton, Skeleton::Steppers);
        assert_eq!(r.swing, 0.0);
        assert_eq!(r.lag, 0.0);
        let kicks: Vec<f64> = r.kick[0].iter().map(|e| e[0]).collect();
        assert_eq!(kicks, vec![0.0, 4.0, 8.0, 12.0]);
        let snares: Vec<f64> = r.snare[0].iter().map(|e| e[0]).collect();
        assert_eq!(snares, vec![4.0, 12.0]);
        for ph in &r.bass_phrases {
            for bar in ph {
                let steps: Vec<f64> = bar.iter().map(|e| e[0]).collect();
                assert_eq!(steps, vec![0.0, 4.0, 8.0, 12.0], "riddim {} drifted off the beat", i);
            }
        }
    }
}

#[test]
fn rolling_16ths_and_tempo_boost() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::seed_mix;
    let feel = Feel { slow: 0.0, sparse: 0.0, static_: 0.85, bass: 7.0, restless: 0.55, phrygian: 1.0, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 1.0, fast: 0.72, dancehall: 0.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, ..Default::default() };
    let want = vec![1.0, 2.0, 3.0, 5.0, 6.0, 7.0, 9.0, 10.0, 11.0, 13.0, 14.0, 15.0];
    for i in 0..20 {
        let r = generate(seed_mix(i as f64, 1001.0), None, &feel, 36.7);
        assert_eq!(r.skeleton, Skeleton::Steppers);
        assert!(r.bpm >= 136.0 && r.bpm <= 171.0, "bpm {} out of darkpsy range", r.bpm);
        for ph in &r.bass_phrases {
            for bar in ph {
                let steps: Vec<f64> = bar.iter().map(|e| e[0]).collect();
                assert_eq!(steps, want, "riddim {} drifted off K-B-B-B rolling 16ths", i);
                assert!(bar.iter().all(|e| e[2] < 1.0), "rolling 16ths note length should stay < 1 step");
            }
        }
    }
}

#[test]
fn offbeat_pump_and_dark_gallop_bass() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::{midicps, seed_mix};
    let f_off = Feel { slow: 0.0, sparse: 0.0, static_: 0.85, bass: 8.0, restless: 0.4, phrygian: 0.78, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 1.0, fast: 0.12, dancehall: 0.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, ..Default::default() };
    let f_gal = Feel { slow: 0.0, sparse: 0.0, static_: 0.86, bass: 9.0, restless: 0.52, phrygian: 1.0, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 1.0, fast: 0.62, dancehall: 0.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, ..Default::default() };
    let want_off = vec![2.0, 6.0, 10.0, 14.0];
    let want_gal = vec![2.0, 3.0, 6.0, 7.0, 10.0, 11.0, 14.0, 15.0];
    for i in 0..20 {
        let ro = generate(seed_mix(i as f64, 1002.0), None, &f_off, 36.7);
        assert_eq!(ro.skeleton, Skeleton::Steppers);
        for ph in &ro.bass_phrases {
            for bar in ph {
                let steps: Vec<f64> = bar.iter().map(|e| e[0]).collect();
                assert_eq!(steps, want_off, "riddim {} drifted off offbeat pump", i);
                assert!(bar.iter().all(|e| midicps(ro.root as f64 + e[1]) >= 36.7 * 0.995));
            }
        }
        let rg = generate(seed_mix(i as f64, 1003.0), None, &f_gal, 36.7);
        assert_eq!(rg.skeleton, Skeleton::Steppers);
        for ph in &rg.bass_phrases {
            for bar in ph {
                let steps: Vec<f64> = bar.iter().map(|e| e[0]).collect();
                assert_eq!(steps, want_gal, "riddim {} drifted off dark gallop", i);
                assert!(bar.iter().all(|e| e[2] < 1.0), "dark gallop note length should stay < 1 step");
                assert!(bar.iter().all(|e| midicps(rg.root as f64 + e[1]) >= 36.7 * 0.995));
            }
        }
    }
}

#[test]
fn dancehall_dembow_and_tight_bass_returns() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::{midicps, seed_mix};
    let f_dh = Feel { slow: 0.42, sparse: 0.0, static_: 0.8, bass: 10.0, restless: 0.5, phrygian: 0.72, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 0.0, fast: 0.0, dancehall: 1.0, short: 0.0, subject: 0.0, house_bpm: 0.0, gap: 1.0, major: 0.0, steppers: 0.0, ab: 0.0, ..Default::default() };
    for i in 0..20 {
        let r = generate(seed_mix(i as f64, 1004.0), None, &f_dh, 36.7);
        assert_eq!(r.skeleton, Skeleton::Steppers);
        assert_eq!(r.swing, 0.0);
        assert_eq!(r.lag, 0.0);
        let sn: Vec<f64> = r.snare[0].iter().map(|e| e[0]).collect();
        assert_eq!(sn, vec![3.0, 6.0, 11.0, 14.0], "dancehall snare should be 3-3-2 dembow");
        for ph in &r.bass_phrases {
            for bar in ph {
                assert!(!bar.is_empty());
                assert!(bar.iter().all(|e| midicps(r.root as f64 + e[1]) >= 36.7 * 0.995));
            }
        }
    }
    // With x_tight_drops (or x_four_floor / x_dancehall), every subout drop ends on a 4-bar boundary and has no clearsub.
    let mut cfg = posted().with("feel_gap", 1.0).with("x_between", 0.0);
    cfg.preset_name = Some("dark rumble".into());
    let mut c = Controller::new(cfg);
    c.begin(0.0, 1798315200.0, 0.0);
    let dump = c.dump(c.seq_now());
    assert!(dump.iter().all(|l| !l.contains("clearsub")), "tight drops should never mute growl/mid after subout");
    for l in dump.iter().filter(|l| l.starts_with("DUMP gesture mute subout")) {
        let span = l.split_whitespace().nth(4).unwrap();
        let (a, b): (i64, i64) = {
            let mut it = span.split('-');
            (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap())
        };
        assert_eq!(a % 64, 0, "subout start not on 4-bar boundary: {}", l);
        assert_eq!(b % 64, 0, "subout return not on 4-bar boundary: {}", l);
    }
}

// ---- the notes as played ------------------------------------------------
//
// The dumps above hold what is decided ahead. `fixtures/sc_perf_N.txt` hold
// what the SuperCollider sequencer then plays: every note of a passage with
// its time (swing, lag, the drummer's hands, triplets) and its arguments,
// as `/sd/dev/perf` posted them on 2026-12-27. Each passage has a bass
// return in it. This engine must play the same notes at the same moments.

struct Passage {
    n: usize,
    preset: &'static str,
    unix: f64,
    bar: i64,
    bars: i64,
    sets: &'static [(&'static str, f64)],
}

const LINED: &[(&str, f64)] = &[("catalog", 2.0), ("x_octave", 1.0), ("x_b2_bass", 1.0), ("x_drop_trip", 1.0), ("x_echo_bass", 1.0), ("x_switch", 1.0), ("x_key", 1.0), ("x_drop_impact", 1.0), ("x_arc", 1.0)];
const STORY: &[(&str, f64)] = &[("x_arc", 1.0), ("x_switch", 1.0), ("x_drop_trip", 1.0), ("x_once", 1.0), ("x_saved", 1.0)];
const STORY_INTRO: &[(&str, f64)] = &[("x_intro", 0.5), ("x_arc", 1.0), ("x_switch", 1.0), ("x_drop_trip", 1.0), ("x_once", 1.0), ("x_saved", 1.0)];

const PASSAGES: &[Passage] = &[
    Passage { n: 0, preset: "techno", unix: 1798315200.0, bar: 38, bars: 8, sets: &[] },
    Passage { n: 1, preset: "forest psy", unix: 1798315200.0, bar: 38, bars: 8, sets: &[] },
    Passage { n: 2, preset: "dark dancehall", unix: 1798315200.0, bar: 38, bars: 8, sets: &[] },
    Passage { n: 3, preset: "e1", unix: 1798318800.0, bar: 46, bars: 8, sets: &[] },
    Passage { n: 4, preset: "e1", unix: 1798315200.0, bar: 0, bars: 4, sets: &[] },
    Passage { n: 5, preset: "acid warehouse", unix: 1798322400.0, bar: 46, bars: 8, sets: &[] },
    // The shared pocket at full: the dub pocket, and the club pocket.
    Passage { n: 6, preset: "e1", unix: 1798318800.0, bar: 46, bars: 8, sets: &[("x_pocket", 1.0)] },
    Passage { n: 7, preset: "techno", unix: 1798315200.0, bar: 38, bars: 8, sets: &[("x_pocket", 1.0)] },
    Passage { n: 8, preset: "acid warehouse", unix: 1798322400.0, bar: 46, bars: 8, sets: &[("x_pocket", 1.0)] },
    // The bass's subject: passing notes come in without their body.
    Passage { n: 9, preset: "melodic", unix: 1798322400.0, bar: 16, bars: 48, sets: &[("x_subject", 0.5), ("feel_restless", 1.0)] },
    // House: sixteen bars of each preset, with a riser and a crash in them.
    Passage { n: 10, preset: "deep house", unix: 1798315200.0, bar: 8, bars: 16, sets: &[] },
    Passage { n: 11, preset: "tech house", unix: 1798315200.0, bar: 8, bars: 16, sets: &[] },
    Passage { n: 12, preset: "piano house", unix: 1798315200.0, bar: 8, bars: 16, sets: &[] },
    // Builds and drops: two bars of groove, a breakdown with its build and
    // its breath, the drop and the first bars of the peak. Eight bars of
    // breakdown with a four-bar build (the second with the snare out until
    // the build), and twelve with an eight-bar build.
    Passage { n: 13, preset: "deep house", unix: 1798315200.0, bar: 38, bars: 16, sets: &[] },
    Passage { n: 14, preset: "tech house", unix: 1798315200.0, bar: 38, bars: 16, sets: &[] },
    Passage { n: 15, preset: "piano house", unix: 1798315200.0, bar: 82, bars: 20, sets: &[] },
    // The dub hand on the builds (`x_dub_build`), as three dub presets have
    // it: a bass drop's return with a breath and no crash (`dub plate`), the
    // sub's own return made a target, with a roll that stays on its pitch
    // and a crash taken down (`on-u live`), and a steppers' return under
    // crisp returns (`pressure`).
    Passage { n: 16, preset: "dub plate", unix: 1798315200.0, bar: 72, bars: 6, sets: &[] },
    Passage { n: 17, preset: "on-u live", unix: 1798315200.0, bar: 57, bars: 6, sets: &[] },
    Passage { n: 18, preset: "pressure", unix: 1798315200.0, bar: 36, bars: 6, sets: &[] },
    // The break ("Jungle and drum and bass"): sixteen bars of `jungle dub`
    // at double time with cut bars among them, the same with the chop,
    // the swing, the pitch and the grit at their most on the tearout, and
    // sixteen of `ukg bounce`'s two-step at sixteenths.
    Passage { n: 19, preset: "jungle dub", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 20, preset: "jungle dub", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_break", 1.0), ("x_break_kind", 1.0), ("x_break_chop", 1.0), ("x_break_swing", 1.0), ("x_break_pitch", -5.0), ("x_break_grit", 1.0), ("x_clap", 0.5)] },
    Passage { n: 21, preset: "ukg bounce", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    // The rest of the eighth batch's presets, sixteen bars each: `techstep`
    // has the reese-steps bass and a reese that moves, `dubstep` the wobble.
    Passage { n: 22, preset: "ragga jungle", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 23, preset: "halftime", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 24, preset: "techstep", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 25, preset: "dubstep", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    // The sub roller, with the reese opening and closing over it.
    Passage { n: 26, preset: "techstep", unix: 1798315200.0, bar: 8, bars: 16, sets: &[("feel_bass", 14.0), ("x_reese_move", 1.0)] },
    // The pad under a roller, and the rave stabs as a metal chord.
    Passage { n: 27, preset: "atmo dnb", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 28, preset: "liquid", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 29, preset: "tech house", unix: 1798315200.0, bar: 8, bars: 16, sets: &[("x_rave", 1.0), ("x_chord_fm", 0.8), ("x_pad", 1.0)] },
    // A build of `jungle dub`'s at double time: the roll a step faster and
    // tuned with the break, the break cut hard into the drop and clean
    // after it.
    Passage { n: 30, preset: "jungle dub", unix: 1798315200.0, bar: 58, bars: 10, sets: &[("x_snare_build", 0.8), ("x_break_pitch", 3.0), ("x_break_chop", 0.8)] },
    // The Story dials: a small build and a lesser drop; the main drop
    // with the gallop in triplets on the phrase's notes and the second
    // phrase; an intro and its first build; the broad triplets; the next
    // break under the second phrase; and a voice saved for the drop.
    Passage { n: 31, preset: "tech house", unix: 1798315200.0, bar: 44, bars: 8, sets: STORY },
    Passage { n: 32, preset: "tech house", unix: 1798315200.0, bar: 92, bars: 10, sets: STORY },
    Passage { n: 33, preset: "dub plate", unix: 1798315200.0, bar: 0, bars: 12, sets: STORY_INTRO },
    Passage { n: 34, preset: "dub plate", unix: 1798315200.0, bar: 84, bars: 10, sets: STORY_INTRO },
    Passage { n: 35, preset: "jungle dub", unix: 1798315200.0, bar: 60, bars: 10, sets: &[("x_arc", 1.0), ("x_intro", 0.9), ("x_switch", 1.0), ("x_drop_trip", 1.0), ("x_once", 1.0)] },
    Passage { n: 36, preset: "dubstep", unix: 1798322400.0, bar: 56, bars: 10, sets: &[("x_arc", 1.0), ("x_switch", 0.9), ("x_drop_trip", 1.0), ("x_saved", 1.0)] },
    // A drop that lands in a bar of psytrance triplets (`x_triplets`): its
    // first beat is the phrase's, with the note on the downbeat and the
    // heavy first note (2026-12-28, from a review).
    Passage { n: 37, preset: "forest psy", unix: 1798315200.0, bar: 94, bars: 4, sets: &[] },
    // The last bars of a riddim and its airlock, with the gap at a half.
    Passage { n: 38, preset: "e1", unix: 1798315200.0, bar: 124, bars: 6, sets: &[("feel_gap", 0.5)] },
    // Lighter clap (2026-12-28): on the written backbeat, and on a break's.
    // (The five house presets have it at 70%: their passages above were
    // posted again that day, and only clap lines moved.)
    Passage { n: 39, preset: "tech house", unix: 1798315200.0, bar: 8, bars: 16, sets: &[("x_clap_ease", 0.6)] },
    Passage { n: 40, preset: "ukg bounce", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_clap_ease", 1.0)] },
    // New ground, batch 0: sixteen bars of each of its presets.
    Passage { n: 41, preset: "trip hop", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 42, preset: "deep 140", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 43, preset: "minimal", unix: 1798315200.0, bar: 8, bars: 16, sets: &[] },
    // Key change (`x_key`): the bars either side of a drop the band comes
    // back from in another key. A house floor a tone up; a pad and a drone
    // that end at the change and begin again; a minor third up from D1
    // under the tunnel's presets.
    Passage { n: 44, preset: "tech house", unix: 1798315200.0, bar: 44, bars: 8, sets: &[("x_key", 1.0), ("x_key_move", 0.5)] },
    Passage { n: 45, preset: "melodic", unix: 1798315200.0, bar: 118, bars: 8, sets: &[("x_key", 1.0), ("x_key_move", 0.5), ("x_pad", 1.0), ("x_drone", 1.0)] },
    Passage { n: 46, preset: "tunnel dread", unix: 1798315200.0, bar: 34, bars: 6, sets: &[("x_key", 1.0), ("x_key_move", 0.5), ("x_drone", 1.0)] },
    // Major keys (`x_major`): everything that is built on the scale, in a
    // major riddim. The hook and its answer, the hand drums, the vocal
    // chops, the pings and the ninths; and the diatonic piano riff, the
    // acid sequence and the creatures.
    Passage { n: 47, preset: "melodic", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_major", 1.0), ("x_melodica", 1.0), ("x_horn", 1.0), ("x_perc", 1.0), ("x_vox", 0.8), ("x_micro", 0.6), ("x_ext9", 1.0)] },
    Passage { n: 48, preset: "piano house", unix: 1798315200.0, bar: 8, bars: 16, sets: &[("x_major", 1.0), ("x_seq", 0.7), ("x_squelch", 0.5)] },
    // (15:00: the riddim there is mixolydian, and `dub disco` comes back
    // from its main drop at bar 96 a minor third up.)
    Passage { n: 49, preset: "lovers rock", unix: 1798318800.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 50, preset: "dub disco", unix: 1798318800.0, bar: 88, bars: 16, sets: &[] },
    // The retrofit: `liquid` has Key change at 20%, and its track at 14:00
    // comes back from the main drop at bar 94 a tone up, the pad with it.
    // (`sc_dump_23` was posted again for the same: one line more.)
    Passage { n: 51, preset: "liquid", unix: 1798315200.0, bar: 90, bars: 8, sets: &[] },
    // New ground, batch 2: `hip hop` and `chill hip hop`.
    Passage { n: 52, preset: "hip hop", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 53, preset: "chill hip hop", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    // New ground, batch 3. The arpeggio up and down in sixteenths over two
    // octaves, half on the acid voice and half a supersaw pluck, with the
    // pad half supersaw; the supersaw's stabs of a riff and its pad through
    // a breakdown (the filter's end is the Filter build's), under an
    // arpeggio in threes in the riddim's own order over three octaves, on
    // half the blocks; the arpeggio and the acid sequence sharing the
    // blocks, and bars of triplets; and the arpeggio through a key change,
    // on chords with a ninth and another voicing.
    Passage { n: 54, preset: "techno", unix: 1798315200.0, bar: 8, bars: 16, sets: &[("x_arp", 1.0), ("x_arp_rate", 0.5), ("x_arp_shape", 0.6), ("x_arp_span", 0.5), ("x_super", 0.5), ("x_pad", 0.6)] },
    Passage { n: 55, preset: "piano house", unix: 1798315200.0, bar: 82, bars: 20, sets: &[("x_piano", 0.3), ("x_super", 1.0), ("x_pad", 0.8), ("x_arp", 0.5), ("x_arp_rate", 1.0), ("x_arp_shape", 1.0), ("x_arp_span", 1.0)] },
    Passage { n: 56, preset: "forest psy", unix: 1798315200.0, bar: 8, bars: 16, sets: &[("x_arp", 0.6), ("x_arp_shape", 0.3)] },
    Passage { n: 57, preset: "tech house", unix: 1798315200.0, bar: 44, bars: 8, sets: &[("x_key", 1.0), ("x_key_move", 0.5), ("x_arp", 1.0), ("x_arp_rate", 0.5), ("x_ext9", 1.0), ("x_voicing", 1.0), ("x_arp_span", 0.5)] },
    // Its two presets, sixteen bars of each.
    Passage { n: 58, preset: "psydub", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 59, preset: "melodic techno", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    // New ground, batch 4. The second set of breaks at double time with the
    // kit on its drums: the footwork with its claps and toms, chopped and
    // swung; the footwork in threes, whose slots fall between the
    // sixteenths, chopped at full and tuned. The kit and the machine
    // percussion on written drums with the drummer's hands. The boom bap
    // at sixteenths, with its own swing and the break's. A steppers by the
    // dial with the kick by thirds.
    Passage { n: 60, preset: "jungle dub", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_break_set", 1.0), ("x_break_kind", 0.8), ("x_kit", 0.6), ("x_break_chop", 0.8), ("x_break_swing", 0.5), ("x_clap", 0.3), ("x_gate", 1.0)] },
    Passage { n: 61, preset: "jungle dub", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_break_set", 1.0), ("x_break_kind", 1.0), ("x_break_chop", 1.0), ("x_break_swing", 1.0), ("x_break_pitch", 3.0), ("x_break_squash", 0.5)] },
    Passage { n: 62, preset: "tech house", unix: 1798315200.0, bar: 8, bars: 16, sets: &[("x_kit", 1.0), ("x_machine_perc", 1.0), ("x_ghosts", 0.5), ("x_drive_hat", 0.6), ("x_stutter", 1.0)] },
    Passage { n: 63, preset: "trip hop", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_break_set", 1.0), ("x_break_kind", 0.0), ("x_kit", 0.4), ("x_machine_perc", 0.4)] },
    Passage { n: 64, preset: "dub plate", unix: 1798315200.0, bar: 44, bars: 16, sets: &[("x_steppers", 1.0), ("x_kick_ver", 1.0), ("x_ghosts", 0.5)] },
    // The second set under Switch-up: the next of its six with the new bass.
    Passage { n: 65, preset: "jungle dub", unix: 1798315200.0, bar: 60, bars: 10, sets: &[("x_break_set", 1.0), ("x_break_kind", 0.2), ("x_arc", 1.0), ("x_intro", 0.9), ("x_switch", 1.0), ("x_once", 1.0), ("x_machine_perc", 1.0), ("x_saved", 1.0)] },
    // And sixteen bars of each preset of the batch.
    Passage { n: 66, preset: "electro", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 67, preset: "dancehall", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 68, preset: "steppers", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    // New ground, batch 5. The 808 at 70% on the slides with the octave
    // drops and the tails; the 808 on every note under the footwork break
    // at double time, whose kicks stand down where it plays, and on a
    // drop; the log drum bass and its layer; the grime bass under the
    // square with a third of the 808 on a steppers' kick by thirds; and
    // the 808 under the boom bap, whose kick goes with the bass.
    // (`sc_perf_66`, `electro`, was posted again: its layer is the square.)
    Passage { n: 69, preset: "pressure", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_808", 0.7), ("feel_bass", 19.0), ("x_octave", 1.0), ("x_tail", 1.0)] },
    Passage { n: 70, preset: "jungle dub", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_808", 1.0), ("x_break_set", 1.0), ("x_break_kind", 0.8), ("x_drop_impact", 1.0)] },
    Passage { n: 71, preset: "deep house", unix: 1798315200.0, bar: 8, bars: 16, sets: &[("feel_bass", 18.0), ("x_bass_layer", 1.0), ("x_bass_alt", 0.9)] },
    Passage { n: 72, preset: "dub plate", unix: 1798315200.0, bar: 44, bars: 16, sets: &[("feel_bass", 17.0), ("x_bass_layer", 0.7), ("x_bass_alt", 0.25), ("x_808", 0.33), ("x_steppers", 1.0), ("x_kick_ver", 1.0)] },
    Passage { n: 73, preset: "chill hip hop", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_808", 0.5), ("x_ghosts", 0.5)] },
    // And sixteen bars of each preset of the batch.
    Passage { n: 74, preset: "grime", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 75, preset: "amapiano", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 76, preset: "footwork", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 77, preset: "digital dub", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    // More bass, step 1: sixteen bars of each candidate preset; the wobble
    // with the FM voice in every block; and the grime hook after a drop
    // under Switch-up, with half of its phrases articulated.
    Passage { n: 78, preset: "dubstep wobble", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 79, preset: "grime hook", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 80, preset: "deep 140 space", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 81, preset: "dubstep wobble", unix: 1798315200.0, bar: 40, bars: 16, sets: &[("x_wobble_fm", 1.0)] },
    Passage { n: 82, preset: "grime hook", unix: 1798315200.0, bar: 40, bars: 16, sets: &[("x_switch", 1.0), ("x_arc", 1.0), ("x_square_art", 0.5)] },
    // New ground, batches 6 to 8. `ambient dub` as saved; the band back from
    // a tape brake a fourth down; a key change the held chord leads; the
    // bass on the echo's rhythm for eight bars; a break at double time at
    // half its pace for a peak; the written drums at half theirs, with half
    // the lines beatless; and time: the tempo lift across the main drop,
    // and the last bars slowing into the wash, where the two engines have
    // to agree on when a note is as well as what it is.
    Passage { n: 83, preset: "ambient dub", unix: 1798315200.0, bar: 24, bars: 16, sets: &[] },
    Passage { n: 84, preset: "space echo", unix: 1798315200.0, bar: 16, bars: 16, sets: &[("x_brake_key", 1.0)] },
    Passage { n: 85, preset: "zion orbit", unix: 1798315200.0, bar: 16, bars: 16, sets: &[("x_key", 1.0), ("x_hold_key", 1.0), ("x_beatless", 0.0)] },
    Passage { n: 86, preset: "dub plate", unix: 1798315200.0, bar: 128, bars: 16, sets: &[("x_echo_bass", 1.0)] },
    Passage { n: 87, preset: "jungle dub", unix: 1798315200.0, bar: 60, bars: 16, sets: &[("x_half_drop", 1.0)] },
    Passage { n: 88, preset: "tech house", unix: 1798315200.0, bar: 44, bars: 16, sets: &[("x_half_drop", 1.0), ("x_beatless", 0.5)] },
    Passage { n: 89, preset: "piano house", unix: 1798315200.0, bar: 88, bars: 16, sets: &[("x_lift", 1.0), ("x_rit", 1.0)] },
    Passage { n: 90, preset: "dub plate", unix: 1798315200.0, bar: 146, bars: 16, sets: &[("x_rit", 1.0), ("x_steppers", 1.0)] },
    // Between tracks: sixteen bars as played with the riddim's lean on.
    Passage { n: 91, preset: "space echo", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_between", 1.0)] },
    Passage { n: 92, preset: "ukg bounce", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_between", 0.5)] },
    Passage { n: 93, preset: "dubstep", unix: 1798322400.0, bar: 16, bars: 16, sets: &[("x_between", 1.0)] },
    // The lead's phrasing (`x_lead_feel`): a hook and the horn's answer with
    // slurs, and forty-eight bars at full with grace notes.
    Passage { n: 94, preset: "dub plate", unix: 1798315200.0, bar: 128, bars: 16, sets: &[("x_lead_feel", 0.8)] },
    Passage { n: 95, preset: "melodic", unix: 1798322400.0, bar: 16, bars: 48, sets: &[("x_subject", 0.5), ("feel_restless", 1.0), ("x_lead_feel", 1.0)] },
    // Now and then (`x_some_clap`, `x_some_shaker`, `x_some_clave`): on
    // every track, on a preset that has none of the three; and at a share
    // where the track's own draw says which.
    Passage { n: 96, preset: "dark rumble", unix: 1798315200.0, bar: 16, bars: 16, sets: &[("x_some_clap", 1.0), ("x_some_shaker", 1.0), ("x_some_clave", 1.0)] },
    Passage { n: 97, preset: "dark rumble", unix: 1798322400.0, bar: 16, bars: 16, sets: &[("x_some_clap", 0.5), ("x_some_shaker", 0.5), ("x_some_clave", 0.5)] },
    // The clap written into the second set of breaks (`x_break_clap`,
    // `x_break_clap_snare`): gone, and on the snare at half.
    Passage { n: 98, preset: "grime", unix: 1798315200.0, bar: 16, bars: 8, sets: &[("x_break_clap", 0.0)] },
    Passage { n: 99, preset: "footwork", unix: 1798315200.0, bar: 16, bars: 8, sets: &[("x_break_clap", 0.5), ("x_break_clap_snare", 1.0)] },
    // The machine's clap (`x_clap_machine`), on a backbeat and in a break.
    Passage { n: 100, preset: "tech house", unix: 1798315200.0, bar: 16, bars: 8, sets: &[("x_clap_machine", 1.0)] },
    Passage { n: 101, preset: "grime", unix: 1798315200.0, bar: 16, bars: 8, sets: &[("x_clap_machine", 0.6)] },
    // MORE_CREATIVE_SOUNDS.md: the lead's styles (`x_lead_style`: an
    // ostinato, fog calls, sparks), with the evolving cell, a groove
    // palette, the scales and the hit-by-hit places; and the story's flip.
    Passage { n: 102, preset: "techno", unix: 1798315200.0, bar: 16, bars: 32, sets: &[("x_melodica", 1.0), ("x_lead_style", 0.25), ("x_mutate", 1.0), ("x_stereo_move", 1.0)] },
    Passage { n: 103, preset: "dark rumble", unix: 1798315200.0, bar: 16, bars: 32, sets: &[("x_melodica", 1.0), ("x_lead_style", 0.55), ("x_exotic_scale", 0.33)] },
    Passage { n: 104, preset: "grime", unix: 1798315200.0, bar: 16, bars: 32, sets: &[("x_melodica", 1.0), ("x_lead_style", 0.85), ("x_world_rhythm", 0.8), ("x_exotic_scale", 0.67)] },
    Passage { n: 105, preset: "dub plate", unix: 1798315200.0, bar: 16, bars: 32, sets: &[("x_melodica", 1.0), ("x_exotic_scale", 0.33), ("x_stereo_move", 0.7), ("x_lead_feel", 0.6)] },
    Passage { n: 106, preset: "tech house", unix: 1798315200.0, bar: 16, bars: 32, sets: &[("x_melodica", 1.0), ("x_lead_style", 0.25), ("x_world_rhythm", 1.0), ("x_mutate", 0.5)] },
    Passage { n: 107, preset: "techno", unix: 1798322400.0, bar: 32, bars: 48, sets: &[("x_plot_twist", 1.0), ("x_spotlight", 1.0)] },
    Passage { n: 108, preset: "steppers", unix: 1798322400.0, bar: 32, bars: 48, sets: &[("x_plot_twist", 1.0), ("x_exotic_scale", 1.0), ("x_melodica", 1.0), ("x_lead_style", 0.85)] },
    // The clap quieter, and not the preset's on a track (`x_clap_quiet`,
    // `x_clap_wander`): two hours, so two draws, and a break's clap.
    Passage { n: 109, preset: "tech house", unix: 1798315200.0, bar: 16, bars: 16, sets: &[("x_clap_quiet", 0.5), ("x_clap_wander", 1.0)] },
    Passage { n: 110, preset: "tech house", unix: 1798322400.0, bar: 16, bars: 16, sets: &[("x_clap_quiet", 0.5), ("x_clap_wander", 1.0)] },
    Passage { n: 111, preset: "grime", unix: 1798315200.0, bar: 16, bars: 16, sets: &[("x_clap_wander", 1.0)] },
    // The fixes of 2026-12-31, night to MORE_CREATIVE_SOUNDS.md (its section 13):
    // the evolving cell on the acid sequence and the clicks, the groove
    // palette on the hand drums, the scale on the arpeggio, and a relay's
    // two voices each to a side.
    Passage { n: 112, preset: "techno", unix: 1798315200.0, bar: 16, bars: 32, sets: &[("x_seq", 1.0), ("x_arp", 0.0), ("x_saved", 0.0), ("x_micro", 0.8), ("x_mutate", 1.0)] },
    Passage { n: 113, preset: "dub plate", unix: 1798315200.0, bar: 16, bars: 48, sets: &[("x_perc", 1.0), ("x_world_rhythm", 0.6)] },
    Passage { n: 114, preset: "psydub", unix: 1798315200.0, bar: 16, bars: 16, sets: &[("x_arp", 1.0), ("x_exotic_scale", 0.33)] },
    Passage { n: 115, preset: "psydub", unix: 1798315200.0, bar: 16, bars: 16, sets: &[("x_arp", 1.0), ("x_exotic_scale", 0.67)] },
    Passage { n: 116, preset: "techno", unix: 1798315200.0, bar: 16, bars: 48, sets: &[("x_relay", 1.0), ("x_melodica", 1.0), ("x_horn", 1.0)] },
    // BASSLINE_VARIETY.md, as the notes are played.
    Passage { n: 117, preset: "techno", unix: 1798315200.0, bar: 16, bars: 48, sets: &[("x_bass_unlock", 1.0), ("feel_restless", 1.0), ("x_bass_notes", 1.0), ("x_bass_turn", 1.0)] },
    Passage { n: 118, preset: "dub plate", unix: 1798315200.0, bar: 16, bars: 48, sets: &[("x_bass_notes", 1.0), ("x_bass_turn", 0.4), ("x_chords_more", 1.0)] },
    Passage { n: 119, preset: "dubstep", unix: 1798315200.0, bar: 16, bars: 48, sets: &[("x_bass_notes", 1.0), ("x_chords_more", 1.0), ("x_bass_unlock", 0.8), ("x_key", 1.0)] },
    // The acid line waiting its turns in a wide relay.
    Passage { n: 120, preset: "techno", unix: 1798315200.0, bar: 16, bars: 48, sets: &[("x_relay", 1.0), ("x_relay_wide", 1.0), ("x_seq", 0.8), ("x_melodica", 1.0)] },
    // Dirt: a gesture, a pair of vowels and a rate on every reese note.
    Passage { n: 121, preset: "dubstep", unix: 1798315200.0, bar: 24, bars: 16, sets: &[("x_bass_dirt", 0.7)] },
    // Styles inside a track, and the join, as the notes are played.
    Passage { n: 122, preset: "tech house", unix: 1798315200.0, bar: 24, bars: 56, sets: &[("x_bass_within", 1.0), ("x_bass_join", 1.0)] },
    Passage { n: 123, preset: "dub plate", unix: 1798401600.0, bar: 76, bars: 24, sets: &[("x_chords_more", 1.0), ("x_bass_join", 1.0)] },
    // Mix between tracks: each kind's way out of the track
    // it plays at that moment, and two ways into the next.
    Passage { n: 124, preset: "tech house", unix: 1798315200.0, bar: 116, bars: 12, sets: &[("x_mix", 1.0), ("x_mix_kind", 1.0)] },
    Passage { n: 125, preset: "tech house", unix: 1798315200.0, bar: 116, bars: 12, sets: &[("x_mix", 1.0), ("x_mix_kind", 2.0)] },
    Passage { n: 126, preset: "tech house", unix: 1798315200.0, bar: 116, bars: 12, sets: &[("x_mix", 1.0), ("x_mix_kind", 3.0)] },
    Passage { n: 127, preset: "tech house", unix: 1798315200.0, bar: 116, bars: 12, sets: &[("x_mix", 1.0), ("x_mix_kind", 4.0)] },
    Passage { n: 128, preset: "tech house", unix: 1798315500.0, bar: 0, bars: 12, sets: &[("x_mix", 1.0), ("x_mix_kind", 3.0)] },
    Passage { n: 129, preset: "tech house", unix: 1798315500.0, bar: 0, bars: 12, sets: &[("x_mix", 1.0), ("x_mix_kind", 2.0)] },
    // The tease: the next track's hook over the bridge's last four bars.
    Passage { n: 130, preset: "tech house", unix: 1798315200.0, bar: 116, bars: 12, sets: &[("x_mix", 1.0), ("x_mix_kind", 1.0), ("x_melodica", 0.6), ("x_mix_tease", 1.0)] },
    // Classic basslines, from the tests' own catalog: a line under every
    // dial that would put another note, moment or phrase under a bass,
    // through a track's first bars, its middle, and one joined late.
    Passage { n: 131, preset: "steppers", unix: 1798315200.0, bar: 0, bars: 24, sets: LINED },
    Passage { n: 132, preset: "steppers", unix: 1798315200.0, bar: 56, bars: 40, sets: LINED },
    Passage { n: 133, preset: "lovers rock", unix: 1798322400.0, bar: 30, bars: 40, sets: LINED },
    Passage { n: 134, preset: "dub plate", unix: 1798336800.0, bar: 64, bars: 32, sets: &[("catalog", 2.0), ("x_mix", 1.0)] },
    // The repository's catalog: two of its lines as the presets play them.
    Passage { n: 135, preset: "dub plate", unix: 1798284834.0, bar: 8, bars: 32, sets: &[("catalog", 1.0)] },
    Passage { n: 136, preset: "lovers rock", unix: 1798288920.0, bar: 8, bars: 32, sets: &[("catalog", 1.0)] },
];

/// Where SuperCollider's argument `name` is in this engine's note, for a voice.
fn slot(voice: &str, name: &str) -> usize {
    spacedub_core::events::arg_slot(voice, name).unwrap_or_else(|| panic!("an argument this test does not know: {} {}", voice, name))
}

fn voice_name(v: u8) -> &'static str {
    spacedub_core::events::voice_name(v)
}

#[test]
fn played_notes_match_supercollider() {
    let mut moved = Vec::new();
    for ps in PASSAGES {
      let same = std::panic::catch_unwind(|| {
        let want = std::fs::read_to_string(root().join(format!("web/crates/spacedub-core/tests/fixtures/sc_perf_{}.txt", ps.n))).unwrap();
        let want: Vec<&str> = want.lines().filter(|l| l.starts_with("PERF ") && !l.starts_with("PERF riddim")).collect();
        let mut cfg = posted().with("feel_gap", 1.0).with("x_between", 0.0);
        cfg.preset_name = Some(ps.preset.to_string());
        let mut c = Controller::new(cfg);
        catalog_of(&mut c, ps.sets);
        for (k, v) in ps.sets.iter().filter(|(k, _)| *k != "catalog") {
            c.p(k, *v);
        }
        c.begin(0.0, ps.unix, 0.0);
        c.send_band();
        c.mono = 5.0;
        let got = c.perf(ps.bar, ps.bars);
        assert!(want.len() > 40, "passage {}: only {} notes in the fixture", ps.n, want.len());
        for (i, (w, g)) in want.iter().zip(got.iter()).enumerate() {
            let f: Vec<&str> = w.split_whitespace().collect();
            let at = format!("passage {} ({}), note {}: {}", ps.n, ps.preset, i + 1, w);
            let when: f64 = f[1].parse().unwrap();
            assert_eq!(f[2], voice_name(g.0), "{}", at);
            assert!((when - g.1).abs() < 0.00006, "{}: at {} here", at, g.1);
            for kv in f[3..].chunks(2) {
                let s = slot(f[2], kv[0]);
                for (j, x) in kv[1].split('/').enumerate() {
                    let x: f64 = x.parse().unwrap();
                    let y = g.2[s + j] as f64;
                    // (An argument given twice: the last one counts, and
                    // that is the one this engine holds.)
                    let twice = f[3..].chunks(2).filter(|o| o[0] == kv[0]).count() > 1;
                    assert!(twice || (x - y).abs() <= 0.00002 + (x.abs() * 0.0001), "{}: {} is {} here", at, kv[0], y);
                }
            }
        }
        assert_eq!(want.len(), got.len(), "passage {}: a different number of notes", ps.n);
      });
      if same.is_err() {
          moved.push(ps.n);
      }
    }
    assert!(moved.is_empty(), "passages that differ from SuperCollider's: {:?}", moved);
}

/// The lowest note the bass may play is written down twice: SuperCollider
/// reads it from the calibration file, this engine has a constant. They
/// must be the same number, or the two engines fold octaves differently.
#[test]
fn the_lowest_note_is_the_calibration_files() {
    let text = std::fs::read_to_string(root().join("config/calibration.yaml")).unwrap();
    let line = text.lines().find(|l| l.starts_with("lowest_usable_hz:")).expect("lowest_usable_hz in config/calibration.yaml");
    let hz: f64 = line.split(':').nth(1).unwrap().trim().parse().unwrap();
    assert_eq!(hz, spacedub_core::safety::LOWEST_HZ);
}

/// The bass's subject keeps a phrase's landmarks. Counted over forty
/// riddims at restless dials: of the blocks in the first six after a
/// chapter's first, those in which the chapter's opening note and its
/// closing note are both still there (same step, pitch and length).
#[test]
fn the_subject_keeps_a_phrases_landmarks() {
    use spacedub_core::music::riddim::{generate, Feel};
    use spacedub_core::prng::seed_mix;
    let count = |subject: f64| -> (usize, usize, usize) {
        let feel = Feel { slow: 0.4, sparse: 0.3, static_: 0.3, restless: 0.9, subject, ..Feel::default() };
        let (mut there, mut blocks, mut quiet) = (0, 0, 0);
        for i in 0..40 {
            let r = generate(seed_mix(i as f64, 4242.0), None, &feel, 36.7);
            let mut k = 0;
            while k < r.plan.len() {
                // A chapter: the blocks of one style.
                let mut end = k + 1;
                while end < r.plan.len() && r.plan[end].style == r.plan[k].style {
                    end += 1;
                }
                let first = &r.bass_phrases[r.plan[k].bass];
                if let (Some(a), Some(z)) = (first[0].first().copied(), first[1].last().copied()) {
                    for j in (k + 1)..end.min(k + 7) {
                        if r.plan[j].mid {
                            continue;
                        }
                        let ph = &r.bass_phrases[r.plan[j].bass];
                        let has = |bar: usize, e: [f64; 5]| ph[bar].iter().any(|x| x[0] == e[0] && x[1] == e[1] && x[2] == e[2]);
                        blocks += 1;
                        if has(0, a) && has(1, z) {
                            there += 1;
                        }
                    }
                }
                k = end;
            }
            quiet += r.bass_phrases.iter().flatten().flatten().filter(|e| e[3] < 0.5).count();
        }
        (there, blocks, quiet)
    };
    let (plain, n0, _) = count(0.0);
    let (half, n1, _) = count(0.5);
    let (full, n2, quiet) = count(1.0);
    println!(
        "the chapter's first and last notes are both still there in {} of {} early blocks without the subject, {} of {} at 50%, {} of {} at 100%; {} passing notes come in without their body",
        plain, n0, half, n1, full, n2, quiet
    );
    assert!(full as f64 / n2 as f64 > 0.95, "the landmarks moved inside the blocks that keep them");
    assert!((plain as f64 / n0 as f64) < 0.8);
}
