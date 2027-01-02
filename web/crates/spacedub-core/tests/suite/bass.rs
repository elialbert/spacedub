//! More bass (`MORE_BASS.md`): the wobble's figure (`x_wobble`) and its FM
//! answer (`x_wobble_fm`), the square articulated (`x_square_art`), grime
//! in eight-bar A and B (`x_grime_ab`) and the deep space bass (`feel_bass`
//! 20), counted in the notes and measured in the sound. The limits are in
//! `safety.rs`.

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Controller;
use spacedub_core::dsp::band::{wobble_at, Band, Cx};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::{note_args, np, voice, NoteArgs};
use spacedub_core::music::riddim::{generate, Feel};
use spacedub_core::params::parse_tuning;
use spacedub_core::prng::{seed_mix, Xo};

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;
type Note = (u8, f64, NoteArgs);
type Pair = (Vec<f32>, Vec<f32>);

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn tuning(name: &str) -> spacedub_core::params::Tuning {
    parse_tuning(&std::fs::read_to_string(root().join(format!("web/crates/spacedub-core/tests/fixtures/presets/{}.yaml", name))).unwrap())
}

/// `bars` bars of a preset as played, from `bar` of the riddim at 14:00,
/// with dials moved: the notes, and a sixteenth in seconds.
fn perf(preset: &str, bar: i64, bars: i64, sets: &[(&str, f64)]) -> (Vec<Note>, f64) {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
    cfg.preset_name = Some(preset.into());
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, UNIX, 0.0);
    c.send_band();
    c.mono = 5.0;
    let notes = c.perf(bar, bars);
    (notes, c.seq.step_dur)
}
fn count(n: &[Note], v: u8) -> usize {
    n.iter().filter(|x| x.0 == v).count()
}

/// Notes played by the band alone, with nothing after it: the two sides of
/// strip `strip` for `seconds`. Each note starts `at` seconds in.
fn voices(notes: &[(u8, f64, NoteArgs)], strip: usize, seconds: f64) -> Pair {
    let mut rng = Xo::new(11);
    let mut band = Band::new(SR as f32, &mut rng);
    let mut cx = Cx { sr: SR as f32, isr: 1.0 / SR as f32, lowest: 36.7, rng: &mut rng };
    let (mut l, mut r) = (Vec::new(), Vec::new());
    for b in 0..(seconds * SR) as usize / SUB {
        for (v, at, p) in notes {
            if ((at * SR) as usize) / SUB == b {
                band.note(*v, p, 0, &mut cx);
            }
        }
        let mut bus = [[[0.0f32; SUB]; 2]; 15];
        let mut live = [false; 15];
        band.render(&mut bus, &mut live, &mut cx);
        l.extend_from_slice(&bus[strip][0]);
        r.extend_from_slice(&bus[strip][1]);
    }
    (l, r)
}
fn lv(x: &Pair) -> f64 {
    db(((rms(&x.0).powi(2) + rms(&x.1).powi(2)) / 2.0).sqrt())
}
fn pk(x: &Pair) -> f64 {
    db(peak(&x.0).max(peak(&x.1)))
}
fn part(x: &Pair, a: f64, b: f64) -> Pair {
    (x.0[(a * SR) as usize..(b * SR) as usize].to_vec(), x.1[(a * SR) as usize..(b * SR) as usize].to_vec())
}
fn band_db(x: &Pair, lo: f64, hi: f64) -> f64 {
    db(band_rms(&x.0, SR, &[(lo, hi)])[0])
}

/// A bass note as the sequencer sends it to the body, and to the 808.
#[allow(dead_code)]
fn bass(hz: f32, dur: f32, pres: f32, deep: f32) -> NoteArgs {
    let mut p = note_args();
    p[np::FREQ] = hz;
    p[np::FROM] = hz;
    p[np::SLIDE] = 0.03;
    p[np::DUR] = dur;
    p[np::AMP] = 1.0;
    p[np::DEEP] = deep;
    p[np::ATTACK] = 0.004;
    p[np::PRES] = pres;
    p[np::TONE] = 0.4;
    p[np::SHAPE] = 0.2;
    p[np::REL] = -1.0;
    p[np::TAIL] = 0.0;
    p
}
#[allow(dead_code)]
fn kick() -> NoteArgs {
    let mut p = note_args();
    p[np::AMP] = 1.0;
    p[np::CRUNCH] = 0.3;
    p[np::DEEP] = 0.5;
    p
}
fn layer(hz: f32, dur: f32, kind: f32) -> NoteArgs {
    let mut p = note_args();
    p[np::FREQ] = hz;
    p[np::FROM] = hz;
    p[np::SLIDE] = 0.03;
    p[np::DUR] = dur;
    p[np::AMP] = 1.0;
    p[np::KIND] = kind;
    p[np::ATTACK] = 0.004;
    p[np::TAIL] = 0.0;
    p[np::CRUNCH] = 0.3;
    p[np::DEEP] = 0.5;
    p
}


fn feel(bass: f64, ab: f64) -> Feel {
    Feel { slow: 0.3, sparse: 0.2, static_: 0.5, restless: 0.5, bass, ab, ..Feel::default() }
}
/// A reese note as the sequencer sends it: the steady wobble at `rate`
/// Hz, or (`fig` given) the score from sixteenth `pos` at 140 BPM.
fn reese(hz: f32, dur: f32, mv: f32, score: Option<(f32, f32, bool)>) -> NoteArgs {
    let mut p = layer(hz, dur, 2.0);
    p[np::R_MOVE] = mv;
    p[np::R_SHAPE] = 3.0;
    p[np::R_RATE] = 140.0 / 60.0;
    if let Some((fig, pos, fm)) = score {
        p[np::R_SHAPE] = 4.0;
        p[np::R_RATE] = 140.0 / 60.0 * 4.0;
        p[np::R_FIG] = fig;
        p[np::R_POS] = pos;
        p[np::R_FM] = if fm { 1.0 } else { 0.0 };
    }
    p
}
const STEP: f64 = 60.0 / 140.0 / 4.0;
/// A band's level in a stretch shorter than the analysis reads at once:
/// the stretch in the middle of silence. For one stretch against another
/// of the same length.
fn short_db(x: &Pair, lo: f64, hi: f64) -> f64 {
    let n = 16384usize.saturating_sub(x.0.len()) / 2 + 1;
    let mut v = vec![0.0f32; n];
    v.extend_from_slice(&x.0);
    v.extend(std::iter::repeat(0.0).take(n));
    db(band_rms(&v, SR, &[(lo, hi)])[0])
}

// ---- the wobble's figure ------------------------------------------------------

/// The figures are written around the halftime snare: every one, in both
/// its forms, has the filter shut on the 9th and the 25th sixteenth, and
/// shut where each gesture begins, so that a new note or a new rate never
/// starts with a jump. The turnaround is the fourth phrase of eight bars
/// and no other. With the FM answer on, the answers leave the reese.
#[test]
fn the_figures_are_shut_around_the_snare() {
    for fig in 0..3 {
        let mut turn_differs = false;
        for phrase in 0..4 {
            let base = phrase as f32 * 32.0;
            for snare in [8.0f32, 24.0] {
                for d in [0.0f32, 0.5, 1.0, 1.5] {
                    let (r, a) = wobble_at(fig, base + snare + d, false);
                    assert!(r == 0.0 && a == 0.0, "figure {} phrase {} at {}: {} {}", fig, phrase, snare + d, r, a);
                }
            }
            let mut open = 0.0f32;
            let mut last = 0.0f32;
            for k in 0..3200 {
                let at = base + k as f32 / 100.0;
                let (r, a) = wobble_at(fig, at, false);
                assert_eq!(a, 0.0);
                // (No jump: a hundredth of a sixteenth moves it a little.)
                assert!((r - last).abs() < 0.08, "figure {} at {}: {} after {}", fig, at, r, last);
                last = r;
                open += r / 3200.0;
                let (r0, _) = wobble_at(fig, at - base, false);
                if phrase == 3 && (r - r0).abs() > 0.01 {
                    turn_differs = true;
                }
                if phrase < 3 {
                    assert_eq!(r, r0);
                }
                let (rf, af) = wobble_at(fig, at, true);
                assert!((rf + af - r).abs() < 1e-5 && (rf == 0.0 || af == 0.0));
            }
            // The filter is open some of the time and shut most of it.
            assert!((0.2..0.5).contains(&open), "figure {} phrase {}: open {:.2}", fig, phrase, open);
        }
        assert!(turn_differs);
    }
}

/// `dubstep` with Wobble phrasing: at 100% every reese note is on the
/// score, with the figure of the riddim and the sixteenth it starts on;
/// at 50% about half of the two-bar phrases; and nothing else that is
/// played moves at all. The FM answer is by the block of eight bars.
#[test]
fn wobble_phrasing_is_a_share_of_the_phrases_and_moves_nothing_else() {
    let (off, step) = perf("dubstep", 24, 32, &[]);
    let (full, _) = perf("dubstep", 24, 32, &[("x_wobble", 1.0), ("x_wobble_fm", 0.5)]);
    let (half, _) = perf("dubstep", 24, 32, &[("x_wobble", 0.5)]);
    let t0 = off.iter().map(|n| n.1).fold(f64::MAX, f64::min);
    assert_eq!(off.len(), full.len());
    assert_eq!(off.len(), half.len());
    let (mut layers, mut scored_half, mut fm, mut figs) = (0, 0, 0, std::collections::BTreeSet::new());
    for ((a, b), h) in off.iter().zip(full.iter()).zip(half.iter()) {
        assert_eq!((a.0, a.1), (b.0, b.1));
        if a.0 != voice::HOUSE_BASS {
            assert!(a.2.iter().zip(b.2.iter()).all(|(x, y)| x.to_bits() == y.to_bits()));
            assert!(a.2.iter().zip(h.2.iter()).all(|(x, y)| x.to_bits() == y.to_bits()));
            continue;
        }
        layers += 1;
        assert_eq!(a.2[np::R_SHAPE], 3.0);
        assert!(a.2[np::R_FIG].is_nan() && a.2[np::R_POS].is_nan());
        assert_eq!(b.2[np::R_SHAPE], 4.0);
        assert!((b.2[np::R_RATE] as f64 - 1.0 / step).abs() < 1e-3);
        // (Where in the eight bars: the passage starts on a block.)
        let at = ((b.1 - t0) / step).rem_euclid(128.0);
        assert!((b.2[np::R_POS] as f64 - at).abs() < 0.6, "{} against {}", b.2[np::R_POS], at);
        figs.insert(b.2[np::R_FIG] as i32);
        fm += (b.2[np::R_FM] > 0.5) as usize;
        scored_half += (h.2[np::R_SHAPE] == 4.0) as usize;
        for (k, (x, y)) in a.2.iter().zip(b.2.iter()).enumerate() {
            if ![np::R_SHAPE, np::R_RATE, np::R_FIG, np::R_POS, np::R_FM].contains(&k) {
                assert_eq!(x.to_bits(), y.to_bits());
            }
        }
    }
    println!("dubstep, 32 bars: {} reese notes; at 50% {} are on the score; the FM voice answers in {} of them at 50%; figure {:?}", layers, scored_half, fm, figs);
    assert!(layers >= 24 && figs.len() == 1);
    assert!(scored_half * 5 >= layers && scored_half * 5 <= layers * 4);
    assert!(fm > 0 && fm < layers);
    // Where the reese does not move there is no score.
    let (still, _) = perf("dubstep", 24, 8, &[("x_wobble", 1.0), ("x_reese_move", 0.0)]);
    assert!(still.iter().filter(|n| n.0 == voice::HOUSE_BASS).all(|n| n.2[np::R_SHAPE].is_nan() && n.2[np::R_FIG].is_nan()));
}

/// `dubstep` with Dirt: every reese note carries it, with a gesture, a
/// pair of vowels and a rate; the notes of four bars have more than
/// two gestures among them and the four bars come round again, but for
/// the eighth bar; a note under two sixteenths has a gesture that needs
/// no time; and nothing else that is played moves at all.
#[test]
fn dirt_is_on_every_reese_note_as_a_riff_and_moves_nothing_else() {
    // (The preset has Dirt since 2027-01-01: at 0 here.)
    let (off, step) = perf("dubstep", 24, 16, &[("x_bass_dirt", 0.0)]);
    let (on, _) = perf("dubstep", 24, 16, &[("x_bass_dirt", 0.7)]);
    let t0 = off.iter().map(|n| n.1).fold(f64::MAX, f64::min);
    assert_eq!(off.len(), on.len());
    let mut by_place: std::collections::BTreeMap<(i64, i64), Vec<(i64, i32)>> = Default::default();
    let (mut layers, mut arts) = (0, std::collections::BTreeSet::new());
    for (a, b) in off.iter().zip(on.iter()) {
        assert_eq!((a.0, a.1), (b.0, b.1));
        if a.0 != voice::HOUSE_BASS {
            assert!(a.2.iter().zip(b.2.iter()).all(|(x, y)| x.to_bits() == y.to_bits()));
            continue;
        }
        layers += 1;
        assert!(a.2[np::D_AMT].is_nan() && a.2[np::D_ART].is_nan());
        assert!((b.2[np::D_AMT] - 0.7).abs() < 1e-6);
        let (art, vow) = (b.2[np::D_ART] as i32, b.2[np::D_VOW] as i32);
        assert!((0..6).contains(&art) && (0..4).contains(&vow) && b.2[np::D_RATE] > 0.5);
        if (b.2[np::DUR] as f64) < 1.5 * step {
            assert!([0, 3, 4].contains(&art), "a short note has gesture {}", art);
        }
        arts.insert(art);
        let at = ((b.1 - t0) / step).round() as i64;
        let (bar, st) = (at.div_euclid(16), at.rem_euclid(16));
        if bar % 8 != 7 {
            by_place.entry((bar % 4, st)).or_default().push((bar, art * 10 + vow));
        }
        for (k, (x, y)) in a.2.iter().zip(b.2.iter()).enumerate() {
            if ![np::D_AMT, np::D_ART, np::D_VOW, np::D_RATE].contains(&k) {
                assert_eq!(x.to_bits(), y.to_bits());
            }
        }
    }
    println!("dubstep, 16 bars: {} reese notes, gestures {:?}", layers, arts);
    assert!(layers >= 12 && arts.len() >= 3);
    // (A long note and a short one at the same place may differ: the
    // short one's gesture is folded into three.)
    let same = by_place.values().filter(|v| v.len() > 1).filter(|v| v.iter().all(|x| x.1 == v[0].1)).count();
    let many = by_place.values().filter(|v| v.len() > 1).count();
    assert!(many >= 3 && same * 10 >= many * 8, "{} of {} places say the same thing each time", same, many);
    // Without the reese there is no Dirt.
    let (organ, _) = perf("dubstep", 24, 8, &[("x_bass_dirt", 1.0), ("x_bass_kind", 0.0)]);
    assert!(organ.iter().filter(|n| n.0 == voice::HOUSE_BASS).all(|n| n.2[np::D_AMT].is_nan()));
}

/// The score in the sound, a bar-long note against the steady wobble it
/// replaces at the same Reese movement: it peaks no higher, it has no
/// more under 110 Hz, and its gaps are gaps: from 500 Hz to 2 kHz the
/// shut filter around the snare is 12 dB or more under the open one.
/// The answering voice is the same on both sides, has nothing under 110
/// Hz that the reese had not, and peaks near where the reese does.
#[test]
fn the_score_has_gaps_and_is_no_louder() {
    for hz in [73.4f32, 98.0, 146.8] {
        for mv in [0.6f32, 0.85, 1.0] {
            let dur = (16.0 * STEP) as f32;
            let old = voices(&[(voice::HOUSE_BASS, 0.0, reese(hz, dur, mv, None))], 2, 2.0);
            let new = voices(&[(voice::HOUSE_BASS, 0.0, reese(hz, dur, mv, Some((0.0, 0.0, false))))], 2, 2.0);
            // (Figure 1: open over its second sixteenth, shut on its 9th.)
            let open = part(&new, 1.0 * STEP, 3.0 * STEP);
            let shut = part(&new, 7.5 * STEP, 9.5 * STEP);
            let contrast = short_db(&open, 500.0, 2000.0) - short_db(&shut, 500.0, 2000.0);
            println!(
                "{} Hz, movement {}: peak {:.1} dBFS (the steady wobble {:.1}); under 110 Hz {:.1} dB ({:.1}); 500 Hz to 2 kHz, open over shut {:.1} dB; 160 to 500 Hz {:.1} dB",
                hz, mv, pk(&new), pk(&old), band_db(&new, 20.0, 110.0), band_db(&old, 20.0, 110.0), contrast, short_db(&open, 160.0, 500.0) - short_db(&shut, 160.0, 500.0)
            );
            assert!(pk(&new) <= pk(&old) + 0.5);
            assert!(band_db(&new, 20.0, 110.0) <= (band_db(&old, 20.0, 110.0) + 0.5).max(-55.0));
            assert!(contrast >= 12.0);
            // The answers, the last six sixteenths of the turnaround.
            let pos = 96.0 + 16.0;
            let plain = voices(&[(voice::HOUSE_BASS, 0.0, reese(hz, dur, mv, Some((0.0, pos, false))))], 2, 2.0);
            let ans = voices(&[(voice::HOUSE_BASS, 0.0, reese(hz, dur, mv, Some((0.0, pos, true))))], 2, 2.0);
            let (a, b) = (part(&ans, 10.0 * STEP, 16.0 * STEP), part(&plain, 10.0 * STEP, 16.0 * STEP));
            println!("    the answers: FM peak {:.1} dBFS, {:.1} dB rms; the reese's {:.1}, {:.1}; under 110 Hz {:.1} dB ({:.1})", pk(&a), lv(&a), pk(&b), lv(&b), short_db(&a, 20.0, 110.0), short_db(&b, 20.0, 110.0));
            assert!(pk(&a) <= pk(&old) + 0.5 && pk(&a) >= pk(&b) - 9.0);
            assert!(short_db(&a, 20.0, 110.0) <= short_db(&b, 20.0, 110.0) + 1.0);
            // (Before the answers the two are the same note.)
            let (a0, b0) = (part(&ans, 0.0, 9.0 * STEP), part(&plain, 0.0, 9.0 * STEP));
            assert!(a0.0.iter().zip(b0.0.iter()).all(|(x, y)| (x - y).abs() < 1e-4));
        }
    }
}

// ---- the square articulated ---------------------------------------------------

/// The articulated stab against the square it replaces, on the note the
/// sequencer gives each (the stab 62% of the length): it peaks no higher,
/// it has no more under 110 Hz, and 40 ms after it ends it is 40 dB or
/// more under its peak, where the plain square is still sounding at the
/// end of the written note.
#[test]
fn the_stab_is_cut_and_no_louder() {
    for hz in [73.4f32, 98.0, 130.8] {
        for steps in [1.5f64, 2.0] {
            let dur = steps * STEP;
            let old = voices(&[(voice::HOUSE_BASS, 0.0, layer(hz, dur as f32, 3.0))], 2, 1.0);
            let mut p = layer(hz, (dur * 0.62).max(0.05) as f32, 3.0);
            p[np::SQ_ART] = 1.0;
            let new = voices(&[(voice::HOUSE_BASS, 0.0, p)], 2, 1.0);
            let end = 0.003 + dur * 0.62 + 0.025;
            let (gap_new, gap_old) = (part(&new, end + 0.04, end + 0.08), part(&old, end + 0.04, end + 0.08));
            let (front_new, front_old) = (part(&new, 0.0, 0.03), part(&old, 0.0, 0.03));
            println!(
                "{} Hz, {} sixteenths: peak {:.1} dBFS (the square {:.1}); its first 30 ms {:.1} dB ({:.1}); the whole note {:.1} dB ({:.1}); 40 ms after its end {:.1} dB (the square there {:.1}); under 110 Hz {:.1} dB ({:.1})",
                hz, steps, pk(&new), pk(&old), lv(&front_new), lv(&front_old), lv(&new), lv(&old), pk(&gap_new), pk(&gap_old), band_db(&new, 20.0, 110.0), band_db(&old, 20.0, 110.0)
            );
            assert!(pk(&new) <= pk(&old) + 1.0);
            // (Or next to nothing: a note over 110 Hz has none to speak of.)
            assert!(band_db(&new, 20.0, 110.0) <= (band_db(&old, 20.0, 110.0) + 0.5).max(-55.0));
            assert!(pk(&gap_new) <= pk(&new) - 40.0);
            assert!(pk(&gap_old) > pk(&gap_new) + 20.0);
        }
        // A held note: the same length, cut in 25 ms.
        let dur = 6.0 * STEP;
        let old = voices(&[(voice::HOUSE_BASS, 0.0, layer(hz, dur as f32, 3.0))], 2, 1.5);
        let mut p = layer(hz, dur as f32, 3.0);
        p[np::SQ_ART] = 2.0;
        let new = voices(&[(voice::HOUSE_BASS, 0.0, p)], 2, 1.5);
        assert!(pk(&new) <= pk(&old) + 1.0);
        assert!(lv(&new) <= lv(&old) + 1.5);
    }
}

/// `grime` with Square articulation at 100%: every layer note is
/// articulated, a stab (under three sixteenths) cut to 62% and a longer
/// one held; the stabs off the downbeat have no body under them and
/// every other note has; and nothing else moves. At 50% it is about
/// half of the two-bar phrases.
#[test]
fn square_articulation_in_the_notes() {
    let (off, step) = perf("grime", 24, 32, &[]);
    let (on, _) = perf("grime", 24, 32, &[("x_square_art", 1.0)]);
    let (half, _) = perf("grime", 24, 32, &[("x_square_art", 0.5)]);
    let bodies = |n: &[Note]| n.iter().filter(|x| x.0 == voice::BASS || x.0 == voice::EIGHT).count();
    let (mut stabs, mut helds) = (0, 0);
    for l in on.iter().filter(|x| x.0 == voice::HOUSE_BASS) {
        let o = off.iter().find(|x| x.0 == voice::HOUSE_BASS && x.1 == l.1).expect("the same layer note");
        let has_body = on.iter().any(|x| (x.0 == voice::BASS || x.0 == voice::EIGHT) && x.1 == l.1);
        if l.2[np::SQ_ART] == 1.0 {
            stabs += 1;
            assert!((l.2[np::DUR] / o.2[np::DUR] - 0.62).abs() < 0.01 || l.2[np::DUR] == 0.05);
            assert!((o.2[np::DUR] as f64) < 3.0 * step + 1e-6);
        } else {
            assert_eq!(l.2[np::SQ_ART], 2.0);
            helds += 1;
            assert_eq!(l.2[np::DUR], o.2[np::DUR]);
            assert!(has_body);
        }
    }
    let layers = count(&on, voice::HOUSE_BASS);
    assert_eq!(layers, count(&off, voice::HOUSE_BASS));
    let bare = bodies(&off) - bodies(&on);
    let arts_half = half.iter().filter(|x| x.0 == voice::HOUSE_BASS && !x.2[np::SQ_ART].is_nan()).count();
    println!("grime, 32 bars: {} square notes, {} stabs and {} held; {} of the {} bass bodies stand down under a stab; at 50% {} notes are articulated", layers, stabs, helds, bare, bodies(&off), arts_half);
    assert!(stabs > helds && helds > 0 && bare > 0 && bare < stabs);
    assert!(arts_half * 5 >= layers && arts_half * 5 <= layers * 4);
    // The drums, the chords and the bass's character are as they were.
    for v in [voice::KICK, voice::SNARE, voice::HAT, voice::GROWL, voice::STAB] {
        assert_eq!(count(&on, v), count(&off, v));
    }
}

// ---- grime in A and B ---------------------------------------------------------

/// With the switch on, a chapter of the grime bass is one figure in every
/// other block and the same figure with one thing changed between them:
/// A, B, A. B differs from A in its first bar's first step, in what it
/// leaves out, or in its last note of the first bar; the chapter's
/// Switch-up phrase is a B too. Off, the plan is the one it was.
#[test]
fn grime_in_a_and_b() {
    let (mut blocks, mut late, mut cut, mut slide) = (0, 0, 0, 0);
    for i in 0..40 {
        let seed = seed_mix(i as f64, 5151.0);
        let g = generate(seed, None, &feel(17.0, 1.0), 36.7);
        let plain = generate(seed, None, &feel(17.0, 0.0), 36.7);
        assert!(plain.plan.iter().all(|b| !b.label.contains(", A") && !b.label.contains(", B")));
        let mut chap = usize::MAX;
        let mut a: Option<&Vec<Vec<[f64; 5]>>> = None;
        let mut n = 0;
        for b in g.plan.iter() {
            if b.chap != chap {
                chap = b.chap;
                a = None;
                n = 0;
            }
            n += 1;
            if b.mid {
                continue;
            }
            let ph = &g.bass_phrases[b.bass];
            blocks += 1;
            if n % 2 == 1 {
                assert!(b.label.contains("grime bass, A"), "{}", b.label);
                if let Some(first) = a {
                    assert_eq!(first, ph, "A comes back");
                }
                a = Some(ph);
            } else {
                assert!(b.label.contains("grime bass, B"), "{}", b.label);
                let first = a.expect("a B after an A");
                assert_ne!(first, ph);
                let key = |p: &Vec<Vec<[f64; 5]>>| -> Vec<Vec<(f64, f64)>> { p.iter().take(2).map(|bar| bar.iter().map(|e| (e[0], e[2])).collect()).collect() };
                if ph[0].first().map(|e| e[0]) == Some(2.0) {
                    late += 1;
                } else if key(ph) != key(first) {
                    cut += 1;
                    assert!(ph[1].is_empty());
                } else {
                    slide += 1;
                    assert!(ph[0].last().unwrap()[4] > 0.0 && ph[0].last().unwrap()[1] > first[0].last().unwrap()[1]);
                }
            }
        }
    }
    println!("forty grime riddims in A and B: {} blocks; the B's first stab is late in {}, cut to silence in {}, slides up into its last note in {}", blocks, late, cut, slide);
    assert!(late > 10 && cut > 10 && slide > 10);
}

// ---- deep space ---------------------------------------------------------------

/// The deep space bass: a held anchor on the one of the first bar, one
/// to three notes a bar, and the end of the second bar left empty (its
/// last note is over by the 14th sixteenth). In the sequencer the notes
/// off the one have 0.3 more of the presence than the anchor.
#[test]
fn deep_space_leaves_the_end_of_the_phrase_empty() {
    let (mut notes, mut bars) = (0, 0);
    for i in 0..40 {
        let g = generate(seed_mix(i as f64, 5151.0), None, &feel(20.0, 0.0), 36.7);
        for b in g.plan.iter().filter(|b| !b.mid) {
            assert!(b.label.starts_with("deep space bass"), "{}", b.label);
            let ph = &g.bass_phrases[b.bass];
            assert!(ph[0][0][0] == 0.0 && ph[0][0][2] >= 6.0, "{:?}", ph[0]);
            for bar in ph.iter().take(2) {
                assert!((1..=3).contains(&bar.len()));
                bars += 1;
                notes += bar.len();
            }
            assert!(ph[1].iter().all(|e| e[0] + e[2] <= 13.0), "{:?}", ph[1]);
        }
    }
    println!("forty deep space riddims: {:.1} notes a bar", notes as f64 / bars as f64);
    let (n, step) = perf("deep 140 space", 24, 16, &[]);
    let base = tuning("deep 140 space").get("bass_presence").copied().unwrap_or(0.0) as f32;
    let t0 = n.iter().map(|x| x.1).fold(f64::MAX, f64::min);
    let (mut anchors, mut answers) = (0, 0);
    for b in n.iter().filter(|x| x.0 == voice::BASS) {
        let st = ((b.1 - t0) / step).rem_euclid(16.0);
        // (A drop's first note has a little more of its own.)
        if b.2[np::PRES] < base + 0.29 {
            anchors += 1;
        } else {
            answers += 1;
            assert!(st > 0.5 && st < 15.5, "an answer on the one: {}", st);
        }
    }
    println!("deep 140 space, 16 bars: {} anchors at presence {}, {} answers at {}", anchors, base, answers, base + 0.3);
    assert!(anchors >= 8 && answers >= 4);
}
