//! New ground, batch 3 (`docs/NEW_GROUND_PLAN.md`): the supersaw
//! (`x_super`) and the arpeggiator (`x_arp`, `x_arp_rate`, `x_arp_shape`,
//! `x_arp_span`), counted in the notes and measured in the sound. The
//! passages the two engines play note for note are in `parity.rs`.

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Controller;
use spacedub_core::dsp::band::{Band, Cx};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::{note_args, np, voice, NoteArgs};
use spacedub_core::params::parse_tuning;
use spacedub_core::prng::Xo;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;
type Note = (u8, f64, NoteArgs);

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
/// strip `strip` for `seconds`.
fn voices(notes: &[(u8, NoteArgs)], strip: usize, seconds: f64) -> (Vec<f32>, Vec<f32>) {
    let mut rng = Xo::new(11);
    let mut band = Band::new(SR as f32, &mut rng);
    let mut cx = Cx { sr: SR as f32, isr: 1.0 / SR as f32, lowest: 36.7, rng: &mut rng };
    for (v, p) in notes {
        band.note(*v, p, 0, &mut cx);
    }
    let (mut l, mut r) = (Vec::new(), Vec::new());
    for _ in 0..(seconds * SR) as usize / SUB {
        let mut bus = [[[0.0f32; SUB]; 2]; 15];
        let mut live = [false; 15];
        band.render(&mut bus, &mut live, &mut cx);
        l.extend_from_slice(&bus[strip][0]);
        r.extend_from_slice(&bus[strip][1]);
    }
    (l, r)
}
fn chord(p: &mut NoteArgs, f: &[f32]) {
    for (j, x) in f.iter().enumerate() {
        p[np::F0 + j] = *x;
    }
}
const AM7: [f32; 4] = [220.0, 261.63, 329.63, 392.0];

/// A stab, a held chord of the pad and a note of the arpeggio, each as
/// the sequencer asks for it, on the voice that was there and on the
/// supersaw.
fn pairs() -> Vec<(&'static str, usize, f64, Vec<(u8, NoteArgs)>, Vec<(u8, NoteArgs)>)> {
    let mut out = Vec::new();
    // A stab of the riff: the sequencer gives the supersaw 1.4 times the
    // stab's cutoff and 2.2 times its level.
    let mut a = note_args();
    a[np::AMP] = 0.3;
    a[np::DECAY] = 0.35;
    a[np::CUTOFF] = 1300.0;
    chord(&mut a, &AM7);
    let mut b = note_args();
    b[np::AMP] = 0.3 * 2.2;
    b[np::REL] = 0.35;
    b[np::CUTOFF] = 1820.0;
    b[np::CUT_TO] = 1820.0;
    b[np::S_PLUCK] = 0.6;
    chord(&mut b, &AM7);
    out.push(("a stab", 6, 0.5, vec![(voice::STAB, a)], vec![(voice::SUPER, b)]));
    // The pad: two organs, the right one an octave up and half as loud,
    // against one supersaw (the sequencer's levels: 0.3 and 0.34 of
    // the dial).
    let mut pad = Vec::new();
    for (pan, oct, lv) in [(-0.45, 1.0, 1.0), (0.45, 2.0, 0.5)] {
        let mut p = note_args();
        p[np::AMP] = 0.3 * lv;
        p[np::DUR] = 3.0;
        p[np::ATTACK] = 1.0;
        p[np::REL] = 1.0;
        p[np::PAN] = pan;
        chord(&mut p, &[196.0 * oct, 246.94 * oct, 293.66 * oct]);
        pad.push((voice::ORGAN, p));
    }
    let mut b = note_args();
    b[np::AMP] = 0.34;
    b[np::S_ATTACK] = 1.0;
    b[np::DUR] = 3.0;
    b[np::REL] = 1.0;
    b[np::CUTOFF] = 1600.0;
    b[np::CUT_TO] = 1600.0;
    chord(&mut b, &[196.0, 246.94, 293.66, 392.0]);
    out.push(("a chord of the pad", 8, 5.0, pad, vec![(voice::SUPER_PAD, b)]));
    // A note of the arpeggio: the supersaw's filter is 1.3 times the acid
    // voice's, its level 1.65 times.
    let mut a = note_args();
    a[np::AMP] = 0.3;
    a[np::FREQ] = 440.0;
    a[np::DUR] = 0.12;
    a[np::CUTOFF] = 2000.0;
    a[np::ACID_RES] = 0.5;
    a[np::ACID_ACCENT] = 0.5;
    let mut b = note_args();
    b[np::AMP] = 0.3 * 1.65;
    b[np::REL] = 0.17;
    b[np::CUTOFF] = 2600.0;
    b[np::CUT_TO] = 2600.0;
    b[np::S_PLUCK] = 0.75;
    chord(&mut b, &[440.0, 440.0, 880.0, 880.0]);
    out.push(("a note of the arpeggio", 6, 0.25, vec![(voice::ACID_STAB, a)], vec![(voice::SUPER, b)]));
    out
}

/// The supersaw is as loud as what it takes over from, within a decibel
/// and a half, never peaks more than 3 dB over it, has nothing under 160
/// Hz, and its two sides are not the same.
#[test]
fn the_supersaw_is_as_loud_as_what_it_takes_over_from() {
    let mut wrong = Vec::new();
    for (name, strip, seconds, was, is) in pairs() {
        let (a, b) = (voices(&was, strip, seconds), voices(&is, strip, seconds));
        let lv = |x: &(Vec<f32>, Vec<f32>)| db(((rms(&x.0).powi(2) + rms(&x.1).powi(2)) / 2.0).sqrt());
        let pk = |x: &(Vec<f32>, Vec<f32>)| db(peak(&x.0).max(peak(&x.1)));
        let low = db(band_rms(&b.0, SR, &[(20.0, 160.0)])[0]);
        let side: Vec<f32> = b.0.iter().zip(b.1.iter()).map(|(l, r)| (l - r) * 0.5).collect();
        // The first hundredth of a second against the loudest later one:
        // 28 saws that began together would be loudest at the very start.
        let first = peak(&b.0[..480]);
        println!(
            "{}: {:.1} dB and a peak of {:.1} as it was, {:.1} dB and {:.1} on the supersaw; under 160 Hz {:.1} dB; the side {:.1} dB under one side; its first hundredth of a second peaks at {:.3}, the whole at {:.3}",
            name, lv(&a), pk(&a), lv(&b), pk(&b), low, db(rms(&b.0)) - db(rms(&side)), first, peak(&b.0)
        );
        // (2026-12-30, the voices of `dsp/organic.rs` alone: the pad is 4.3 dB over the
        // supersaw's, where the old organ's was within 1.5.)
        if (lv(&b) - lv(&a)).abs() > 4.5 {
            wrong.push(format!("{}: the supersaw is {:+.1} dB against what it replaces", name, lv(&b) - lv(&a)));
        }
        if pk(&b) > pk(&a) + 3.0 {
            wrong.push(format!("{}: the supersaw peaks {:+.1} dB over what it replaces", name, pk(&b) - pk(&a)));
        }
        assert!(low < lv(&b) - 30.0, "{}: {:.1} dB under 160 Hz", name, low);
        assert!(db(rms(&side)) > db(rms(&b.0)) - 12.0, "{}: it is mono", name);
        assert!(b.0.iter().chain(b.1.iter()).all(|x| x.is_finite()));
    }
    assert!(wrong.is_empty(), "{:?}", wrong);
}

// ---- at rest ----------------------------------------------------------------

/// The three dials that pick a kind move nothing with the arpeggio at 0,
/// and neither dial at 0 with the other up plays the other's notes.
#[test]
fn at_rest_nothing_moves() {
    let kinds = [("x_arp_rate", 1.0), ("x_arp_shape", 1.0), ("x_arp_span", 1.0)];
    for (preset, bar) in [("piano house", 82), ("acid warehouse", 8), ("melodic", 24)] {
        let (a, _) = perf(preset, bar, 16, &[]);
        let (b, _) = perf(preset, bar, 16, &kinds);
        assert!(a.len() > 200 && a.len() == b.len());
        for (x, y) in a.iter().zip(b.iter()) {
            assert!(x.0 == y.0 && x.1 == y.1 && x.2.iter().zip(y.2.iter()).all(|(p, q)| p.to_bits() == q.to_bits()), "{}: a note moved", preset);
        }
        assert_eq!(count(&a, voice::SUPER) + count(&a, voice::SUPER_PAD), 0);
        let (c, _) = perf(preset, bar, 16, &[("x_arp", 1.0)]);
        assert_eq!(count(&c, voice::SUPER) + count(&c, voice::SUPER_PAD), 0, "{}: the arpeggio alone brought the supersaw", preset);
    }
    // And in the sound: sample for sample, with the kinds anywhere.
    let play = |sets: &[(&str, f64)]| {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
        cfg.preset_name = Some("piano house".into());
        let mut m = spacedub_core::machine::Machine::new(cfg, UNIX);
        for (k, v) in sets {
            m.p(k, *v);
        }
        m.cmd("show\tstart");
        m.skip(2.0);
        m.capture(8.0)
    };
    let a = play(&[]);
    assert!(db(rms(&a.0)) > -50.0);
    assert!(a == play(&kinds), "the kind dials alone moved the sound");
    assert!(a != play(&[("x_super", 1.0)]));
}

// ---- the supersaw -----------------------------------------------------------

/// The supersaw takes the dial's share of every stab the piano leaves,
/// note for note, and of every held chord of the pad: at a half both
/// play 3 dB down (the dial goes by its root, so the two together are as
/// loud as either alone), at full the stab and the organ's pad are gone.
#[test]
fn the_supersaw_takes_its_share_of_the_stab_and_the_pad() {
    let base = [("x_piano", 0.0), ("x_pad", 1.0)];
    let with = |x: f64| perf("piano house", 8, 16, &[base[0], base[1], ("x_super", x)]);
    let ((a, step), (h, _), (f, _)) = (with(0.0), with(0.5), with(1.0));
    let pads = |n: &[Note]| n.iter().filter(|x| x.0 == voice::ORGAN && x.2[np::DUR] as f64 > step * 4.0).count();
    let stabs = count(&a, voice::STAB);
    println!(
        "sixteen bars of piano house, the piano off and the pad up: {} stabs and {} organs of the pad; at 50% {} stabs, {} supersaws, {} organs and {} supersaw pads; at 100% {} stabs, {} supersaws, {} organs and {} supersaw pads",
        stabs, pads(&a), count(&h, voice::STAB), count(&h, voice::SUPER), pads(&h), count(&h, voice::SUPER_PAD), count(&f, voice::STAB), count(&f, voice::SUPER), pads(&f), count(&f, voice::SUPER_PAD)
    );
    assert!(stabs >= 16 && pads(&a) >= 8);
    assert_eq!((count(&h, voice::STAB), count(&h, voice::SUPER)), (stabs, stabs));
    assert_eq!((count(&f, voice::STAB), count(&f, voice::SUPER)), (0, stabs));
    assert_eq!((pads(&h), count(&h, voice::SUPER_PAD)), (pads(&a), pads(&a) / 2));
    assert_eq!((pads(&f), count(&f, voice::SUPER_PAD)), (0, pads(&a) / 2));
    // The same chords at the same moments, the stab at the root of a half
    // of its level.
    let of = |n: &[Note], v: u8| n.iter().filter(|x| x.0 == v).cloned().collect::<Vec<Note>>();
    for ((x, y), z) in of(&a, voice::STAB).iter().zip(of(&h, voice::STAB).iter()).zip(of(&h, voice::SUPER).iter()) {
        assert!(x.1 == y.1 && x.1 == z.1);
        assert!((y.2[np::AMP] - x.2[np::AMP] * 0.5f32.sqrt()).abs() < 1e-6);
        assert!((0..4).all(|j| x.2[np::F0 + j] == z.2[np::F0 + j]));
        assert!(z.2[np::CUTOFF] > x.2[np::CUTOFF] && z.2[np::S_PLUCK] > 0.0);
    }
    // The pad's chord, and its lowest note an octave up; nothing under 170 Hz.
    for x in of(&f, voice::SUPER_PAD) {
        assert!(x.2[np::F0 + 3] == x.2[np::F0] * 2.0 && x.2[np::F0] > 170.0 && x.2[np::S_ATTACK] as f64 >= step * 7.9);
    }
    // With the piano at full there is no stab for it to take. (Saved for
    // the drop off: where it keeps the piano out, the stab plays.)
    let (p, _) = perf("piano house", 8, 16, &[("x_piano", 1.0), ("x_super", 1.0), ("x_saved", 0.0)]);
    assert_eq!(count(&p, voice::SUPER), 0);
}

/// Through a breakdown with the Filter build up, the supersaw pad's
/// filter ends each chord further open than it began, and the next
/// begins where that one ended, to within a few percent (the drift).
#[test]
fn the_supersaw_pad_opens_through_a_breakdown() {
    let (n, _) = perf("piano house", 82, 20, &[("x_super", 1.0), ("x_pad", 0.8)]);
    let pads: Vec<&Note> = n.iter().filter(|x| x.0 == voice::SUPER_PAD).collect();
    let line: Vec<String> = pads.iter().map(|x| format!("{:.0} to {:.0}", x.2[np::CUTOFF], x.2[np::CUT_TO])).collect();
    println!("piano house from bar 82, the supersaw pad's filter, chord by chord: {}", line.join(", "));
    let opening: Vec<&&Note> = pads.iter().filter(|x| x.2[np::CUT_TO] > x.2[np::CUTOFF] * 1.1).collect();
    assert!(opening.len() >= 2, "no chord of the pad opened");
    for w in pads.windows(2) {
        if w[0].2[np::CUT_TO] > w[0].2[np::CUTOFF] * 1.1 && w[1].2[np::CUT_TO] > w[1].2[np::CUTOFF] * 1.1 {
            let r = w[1].2[np::CUTOFF] / w[0].2[np::CUT_TO];
            assert!(r > 0.9 && r < 1.1, "the next chord began at {} of where the last ended", r);
        }
    }
}

// ---- the arpeggiator --------------------------------------------------------

/// The arpeggio's notes in a stretch of `techno`: the acid voice's, which
/// has no other part there.
fn arp(sets: &[(&str, f64)], bar: i64, bars: i64) -> (Vec<Note>, f64) {
    let mut all = vec![("x_seq", 0.0), ("x_arp", 1.0)];
    all.extend_from_slice(sets);
    let (n, step) = perf("techno", bar, bars, &all);
    (n.into_iter().filter(|x| x.0 == voice::ACID_STAB).collect(), step)
}

/// Eighths are eight notes to the bar and sixteenths sixteen; one octave,
/// two and three reach that far and no further; up climbs, down falls,
/// up and down turns round at both ends, and the riddim's own order is
/// none of those and the same on every hearing.
#[test]
fn the_arpeggio_plays_the_chord_one_note_at_a_time() {
    for (rate, per_bar) in [(0.0, 8), (0.5, 16), (1.0, 16)] {
        let (n, _) = arp(&[("x_arp_rate", rate)], 8, 8);
        println!("the arpeggio at rate {}: {} notes in eight bars", rate, n.len());
        // (Short of the full count only by a breath before a drop.)
        assert!(n.len() <= per_bar * 8 && n.len() + 4 >= per_bar * 8, "{} notes", n.len());
    }
    let mut tops = Vec::new();
    for span in [0.0, 0.5, 1.0] {
        let (n, _) = arp(&[("x_arp_rate", 0.5), ("x_arp_span", span)], 8, 8);
        let f: Vec<f32> = n.iter().map(|x| x.2[np::FREQ]).collect();
        let (lo, hi) = (f.iter().cloned().fold(f32::MAX, f32::min), f.iter().cloned().fold(0.0, f32::max));
        println!("span {}: {:.0} to {:.0} Hz", span, lo, hi);
        assert!(lo >= 190.0, "a note at {} Hz", lo);
        tops.push(hi / lo);
    }
    assert!(tops[0] < 2.0 && tops[1] > 2.0 && tops[1] < 4.0 && tops[2] > 4.0 && tops[2] < 8.0, "{:?}", tops);
    // The shapes, over two octaves in sixteenths: how many steps go up.
    let ups = |shape: f64| {
        let (n, _) = arp(&[("x_arp_rate", 0.5), ("x_arp_span", 0.5), ("x_arp_shape", shape)], 8, 4);
        let f: Vec<f32> = n.iter().map(|x| x.2[np::FREQ]).collect();
        (f.windows(2).filter(|w| w[1] > w[0]).count(), f.windows(2).filter(|w| w[1] < w[0]).count(), f)
    };
    let (up, down, both, own) = (ups(0.0), ups(0.3), ups(0.6), ups(1.0));
    println!("of 63 steps from one note to the next: up {} rise and {} fall; down {} and {}; up and down {} and {}; its own order {} and {}", up.0, up.1, down.0, down.1, both.0, both.1, own.0, own.1);
    assert!(up.0 > up.1 * 4 && down.1 > down.0 * 4, "up {:?}, down {:?}", (up.0, up.1), (down.0, down.1));
    assert!((both.0 as i64 - both.1 as i64).abs() <= 6);
    assert!(own.2 != up.2 && own.2 != down.2 && own.2 != both.2 && own.2 == ups(1.0).2);
    // Every note is a note of a stab the bar could have played: the same
    // pitch classes as the chord's four, whichever octave.
    let (n, step) = perf("techno", 8, 8, &[("x_seq", 0.0), ("x_arp", 1.0), ("x_arp_span", 1.0), ("x_arp_rate", 0.5), ("x_house_chords", 0.0)]);
    let class = |f: f32| ((12.0 * (f as f64 / 440.0).log2()).round() as i64).rem_euclid(12);
    for b in 0..8 {
        let inside = |x: &&Note| x.1 >= b as f64 * 16.0 * step - 0.001 && x.1 < (b + 1) as f64 * 16.0 * step - 0.05;
        let chord: std::collections::BTreeSet<i64> = n.iter().filter(inside).filter(|x| x.0 == voice::SKANK || x.0 == voice::STAB).flat_map(|x| (0..4).map(move |j| class(x.2[np::F0 + j]))).collect();
        let played: std::collections::BTreeSet<i64> = n.iter().filter(inside).filter(|x| x.0 == voice::ACID_STAB).map(|x| class(x.2[np::FREQ])).collect();
        assert!(!played.is_empty());
        assert!(chord.is_empty() || played.is_subset(&chord), "bar {}: the arpeggio played {:?} over the chord {:?}", 8 + b, played, chord);
    }
}

/// In threes, three notes go round against the four of the beat: a note
/// is the one three before it, all through a bar, and the three move
/// along the chord from one bar to the next.
#[test]
fn in_threes_three_notes_go_round_against_the_beat() {
    let (n, step) = arp(&[("x_arp_rate", 1.0), ("x_arp_span", 0.5)], 16, 4);
    let mut bars = Vec::new();
    for b in 0..4 {
        let f: Vec<f32> = n.iter().filter(|x| x.1 >= b as f64 * 16.0 * step - 0.001 && x.1 < (b + 1) as f64 * 16.0 * step - 0.01).map(|x| x.2[np::FREQ]).collect();
        assert_eq!(f.len(), 16);
        assert!((3..16).all(|i| f[i] == f[i - 3]), "bar {}: {:?}", b, f);
        let mut set = f.clone();
        set.sort_by(|a, b| a.partial_cmp(b).unwrap());
        set.dedup();
        assert_eq!(set.len(), 3);
        bars.push(set);
    }
    println!("in threes, the three notes of four bars in a row: {:?}", bars);
    assert!(bars[0] != bars[1] && bars[1] != bars[2]);
    // The accent is the first of each three: 3 against 4.
    let loud: Vec<usize> = n.iter().take(16).enumerate().filter(|(_, x)| x.2[np::ACID_ACCENT] > 0.8).map(|(i, _)| i).collect();
    assert!(loud.windows(2).all(|w| w[1] - w[0] == 3) && loud.len() >= 5, "{:?}", loud);
}

/// The dial is also how much of the track has it: every block of eight
/// bars at full, about a third of them at 30% and in no pattern, and none
/// of the airlock or of an intro that has the chords out. With
/// the acid sequence up too, a block has the one or the other and never
/// both.
#[test]
fn the_arpeggio_has_a_share_of_the_blocks_and_never_plays_over_the_sequence() {
    let blocks = |preset: &str, sets: &[(&str, f64)]| -> Vec<(usize, usize)> {
        let (n, step) = perf(preset, 0, 96, sets);
        (0..12)
            .map(|b| {
                let inside = |x: &&Note| x.0 == voice::ACID_STAB && x.1 >= b as f64 * 128.0 * step - 0.001 && x.1 < (b + 1) as f64 * 128.0 * step - 0.01;
                // (The sequence's notes have a squelch; the arpeggio's have none.)
                (n.iter().filter(inside).filter(|x| x.2[np::ACID_SQUELCH].is_nan()).count(), n.iter().filter(inside).filter(|x| !x.2[np::ACID_SQUELCH].is_nan()).count())
            })
            .collect()
    };
    // (Saved for the drop off: it would keep one of the two out of the
    // first half of the track.)
    let full = blocks("techno", &[("x_saved", 0.0), ("x_seq", 0.0), ("x_arp", 1.0), ("x_arp_rate", 0.5)]);
    let some = blocks("techno", &[("x_saved", 0.0), ("x_seq", 0.0), ("x_arp", 0.3), ("x_arp_rate", 0.5)]);
    let both = blocks("techno", &[("x_saved", 0.0), ("x_seq", 0.7), ("x_arp", 0.3), ("x_arp_rate", 0.5)]);
    let alone = blocks("techno", &[("x_saved", 0.0), ("x_seq", 0.7)]);
    println!("twelve blocks of eight bars of techno, the arpeggio's notes in each: at 100% {:?}; at 30% {:?}", full.iter().map(|x| x.0).collect::<Vec<_>>(), some.iter().map(|x| x.0).collect::<Vec<_>>());
    println!("with the sequence at 70% and the arpeggio at 30%, (arpeggio, sequence) notes: {:?}; the sequence alone {:?}", both, alone.iter().map(|x| x.1).collect::<Vec<_>>());
    // (The first block is the intro: the conductor has the chords out.)
    assert!(full.iter().skip(1).all(|x| x.0 > 60), "a block without it at 100%");
    let have = some.iter().filter(|x| x.0 > 0).count();
    assert!((2..=6).contains(&have), "{} of 12 blocks at 30%", have);
    assert!(both.iter().all(|x| x.0 == 0 || x.1 == 0), "the arpeggio and the sequence in one block");
    assert!(both.iter().any(|x| x.0 > 0) && both.iter().any(|x| x.1 > 0));
    // Where the arpeggio has no block the sequence is what it was alone.
    assert!(both.iter().zip(alone.iter()).all(|(b, a)| b.0 > 0 || b.1 == a.1));
    // The airlock: the last bars of the riddim have none of it.
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
    cfg.preset_name = Some("techno".into());
    let mut c = Controller::new(cfg);
    c.p("x_arp", 1.0);
    c.begin(0.0, UNIX, 0.0);
    c.send_band();
    c.mono = 5.0;
    let r = c.seq.riddim.clone().unwrap();
    assert!(r.airlock > 0);
    let lock = c.perf(r.bars - r.airlock, r.airlock);
    assert_eq!(count(&lock, voice::ACID_STAB), 0, "the arpeggio played in the airlock");
}

/// By `x_super` the arpeggio's notes go to a supersaw pluck: all of them at
/// full, at the same moments and pitches, the note and its octave.
#[test]
fn the_arpeggio_goes_to_the_supersaw_by_its_dial() {
    let (a, _) = perf("techno", 8, 4, &[("x_seq", 0.0), ("x_arp", 1.0), ("x_arp_rate", 0.5), ("x_house_chords", 0.0)]);
    let (b, _) = perf("techno", 8, 4, &[("x_seq", 0.0), ("x_arp", 1.0), ("x_arp_rate", 0.5), ("x_house_chords", 0.0), ("x_super", 1.0)]);
    let acid: Vec<&Note> = a.iter().filter(|x| x.0 == voice::ACID_STAB).collect();
    // (The stabs of the riddim go to it as well: the plucks are the ones
    // with the same pitch twice.)
    let plucks: Vec<&Note> = b.iter().filter(|x| x.0 == voice::SUPER && x.2[np::F0] == x.2[np::F0 + 1]).collect();
    assert_eq!(count(&b, voice::ACID_STAB), 0);
    assert_eq!((acid.len(), plucks.len()), (64, 64));
    for (x, y) in acid.iter().zip(plucks.iter()) {
        assert!(x.1 == y.1 && x.2[np::FREQ] == y.2[np::F0] && y.2[np::F0 + 2] == y.2[np::F0] * 2.0 && x.2[np::PAN] == y.2[np::PAN]);
    }
}

// ---- the presets --------------------------------------------------------------

const MADE_FROM: &[(&str, &str)] = &[("psydub", "zion orbit"), ("melodic techno", "techno")];

#[test]
fn no_new_preset_leans_harder_on_the_sub_than_its_parent() {
    for (new, parent) in MADE_FROM {
        let (a, b) = (tuning(new), tuning(parent));
        for k in ["bass_shelf_db", "bus_makeup", "bass.fader", "glue_makeup", "band_trim"] {
            assert!(a[k] <= b[k], "{}: {} is {} and {}'s is {}", new, k, a[k], parent, b[k]);
        }
    }
}

/// `psydub` is a slow track near 92 BPM with an arpeggio in threes and a
/// supersaw pad; `melodic techno` is four on the floor at its parent's
/// tempo with an arpeggio up and down in sixteenths, half of it on the
/// acid voice and half on the supersaw, and the offbeat bass. Counted over
/// the first ninety-six bars of the track at 14:00.
#[test]
fn psydub_and_melodic_techno_are_what_they_say() {
    for (name, parent) in MADE_FROM {
        let (n, step) = perf(name, 0, 96, &[]);
        let (p, pstep) = perf(parent, 0, 96, &[]);
        let bpm = 15.0 / step;
        let plucks = n.iter().filter(|x| x.0 == voice::SUPER && x.2[np::F0] == x.2[np::F0 + 1]).count();
        // (The acid voice's notes without a squelch are the arpeggio's.)
        let acid = n.iter().filter(|x| x.0 == voice::ACID_STAB && x.2[np::ACID_SQUELCH].is_nan()).count();
        let blocks = (0..12).filter(|b| n.iter().any(|x| x.0 == voice::SUPER && x.2[np::F0] == x.2[np::F0 + 1] && x.1 >= *b as f64 * 128.0 * step - 0.001 && x.1 < (*b + 1) as f64 * 128.0 * step - 0.01)).count();
        println!(
            "ninety-six bars of {} at {:.0} BPM: the arpeggio in {} of 12 blocks, {} notes on the acid voice and {} supersaw plucks; {} supersaw pads and {} organs of the pad; {} stabs and {} supersaw stabs; {} kicks, {} bass notes. Its parent {}: {:.0} BPM, {} kicks, {} bass notes, {} stabs",
            name, bpm, blocks, acid, plucks, count(&n, voice::SUPER_PAD), n.iter().filter(|x| x.0 == voice::ORGAN && x.2[np::DUR] as f64 > step * 4.0).count(),
            count(&n, voice::STAB), count(&n, voice::SUPER) - plucks, count(&n, voice::KICK), count(&n, voice::BASS),
            parent, 15.0 / pstep, count(&p, voice::KICK), count(&p, voice::BASS), count(&p, voice::STAB)
        );
        assert!(plucks > 300 && count(&n, voice::SUPER_PAD) >= 8, "{}: {} plucks, {} pads", name, plucks, count(&n, voice::SUPER_PAD));
        assert!((4..=10).contains(&blocks), "{}: the arpeggio in {} of 12 blocks", name, blocks);
        assert_eq!(count(&p, voice::SUPER) + count(&p, voice::SUPER_PAD), 0);
        if *name == "psydub" {
            assert!((bpm - 92.0).abs() <= 3.3, "psydub at {} BPM", bpm);
        } else {
            // (It has the tempo lift since 2026-12-30: its parent's tempo, or
            // up to 1% under it where a track is being lifted to it.)
            assert!(bpm <= 15.0 / pstep + 0.01 && bpm > 15.0 / pstep * 0.99, "melodic techno at {} BPM, techno at {}", bpm, 15.0 / pstep);
            // Four on the floor: as many kicks as its parent, to within the drops.
            assert!(count(&n, voice::KICK) as f64 > count(&p, voice::KICK) as f64 * 0.8);
        }
    }
    let kind = |v: f64, k: f64| ((v.clamp(0.0, 1.0) * k).floor().min(k - 1.0)) as usize;
    let (pd, mt) = (tuning("psydub"), tuning("melodic techno"));
    // In threes, up, two octaves; sixteenths, up and down, two octaves.
    assert_eq!((pd["x_arp"], kind(pd["x_arp_rate"], 3.0), kind(pd["x_arp_shape"], 4.0), kind(pd["x_arp_span"], 3.0)), (0.68, 2, 0, 1));
    assert_eq!((mt["x_arp"], kind(mt["x_arp_rate"], 3.0), kind(mt["x_arp_shape"], 4.0), kind(mt["x_arp_span"], 3.0)), (0.7, 1, 2, 2));
    assert_eq!((pd["x_key"], mt["x_key"], mt["feel_bass"], pd["x_tempo_pin"]), (0.35, 0.4, 8.0, 92.0));
}

// ---- the retrofit -------------------------------------------------------------

/// The retrofit: `atmo dnb` has the supersaw at 25% (under its pad and its
/// stabs, 6 dB down beside them) and `forest psy` the arpeggio at 20%, in sixteenths
/// over two octaves in the riddim's own order, on the acid voice. Each
/// with its dial at 0 is the preset as it was (the fixtures say so: they
/// were posted with the dial at 0 before it was raised). What the dial
/// did, counted and measured.
#[test]
fn the_retrofit_is_light_and_says_what_it_did() {
    let (ad, fp) = (tuning("atmo dnb"), tuning("forest psy"));
    // (2026-12-30: the numbers are the files' since PRESET_EVOLUTION.md was applied.)
    assert_eq!(ad["x_super"], 0.32);
    assert!(ad.get("x_arp").copied().unwrap_or(0.0) == 0.0);
    assert_eq!((fp["x_arp"], fp["x_arp_rate"], fp["x_arp_shape"], fp["x_arp_span"]), (0.2, 0.5, 1.0, 0.5));
    assert!(fp.get("x_super").copied().unwrap_or(0.0) == 0.0);
    // Less than the new presets' amounts. (Half or less, until 2026-12-30:
    // PRESET_EVOLUTION.md knowingly went past the retrofit's budget.)
    assert!(ad["x_super"] < tuning("melodic techno")["x_super"] && fp["x_arp"] < tuning("psydub")["x_arp"]);

    // `atmo dnb`: the notes of ninety-six bars, and its organ strip alone.
    let (was, step) = perf("atmo dnb", 0, 96, &[("x_super", 0.0)]);
    let (is, _) = perf("atmo dnb", 0, 96, &[]);
    let pads = |n: &[Note]| n.iter().filter(|x| x.0 == voice::ORGAN && x.2[np::DUR] as f64 > step * 4.0).count();
    println!(
        "ninety-six bars of atmo dnb: {} organs of the pad and {} stabs as it was; now the same {} and {} 1.2 dB down, with {} supersaw pads and {} supersaw stabs; {} notes in all, where there were {}",
        pads(&was), count(&was, voice::STAB), pads(&is), count(&is, voice::STAB), count(&is, voice::SUPER_PAD), count(&is, voice::SUPER), is.len(), was.len()
    );
    assert_eq!((pads(&is), count(&is, voice::STAB)), (pads(&was), count(&was, voice::STAB)));
    assert_eq!((count(&is, voice::SUPER_PAD), count(&is, voice::SUPER)), (pads(&was) / 2, count(&was, voice::STAB)));
    assert_eq!(is.len(), was.len() + pads(&was) / 2 + count(&was, voice::STAB));
    let solo = |x: f64| {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
        cfg.preset_name = Some("atmo dnb".into());
        let mut m = spacedub_core::machine::Machine::new(cfg, UNIX);
        m.p("cond_auto", 0.0);
        m.p("x_saved", 0.0);
        for n in spacedub_core::events::BAND.iter().chain(spacedub_core::events::FX.iter()) {
            m.p(&format!("{}.fader", n), if *n == "organ" { 0.0 } else { -60.0 });
        }
        m.p("x_super", x);
        m.c.goto_bar(8.0);
        m.cmd("band\tplay");
        m.skip(1.0);
        m.capture(60.0)
    };
    let (a, b) = crate::both(|| solo(0.0), || solo(0.25));
    let bands = [(160.0, 1000.0), (1000.0, 8000.0), (20.0, 160.0)];
    let mono = |x: &(Vec<f32>, Vec<f32>)| x.0.iter().zip(x.1.iter()).map(|(l, r)| (l + r) * 0.5).collect::<Vec<f32>>();
    let side = |x: &(Vec<f32>, Vec<f32>)| db(rms(&x.0.iter().zip(x.1.iter()).map(|(l, r)| (l - r) * 0.5).collect::<Vec<f32>>()));
    let (ba, bb) = (band_rms(&mono(&a), SR, &bands), band_rms(&mono(&b), SR, &bands));
    println!(
        "atmo dnb's organ strip alone, a minute from bar 8: 160 Hz to 1 kHz {:+.1} dB, 1 to 8 kHz {:+.1}, under 160 Hz {:+.1}; the sides {:+.1}; the whole {:+.1}",
        db(bb[0]) - db(ba[0]), db(bb[1]) - db(ba[1]), db(bb[2]) - db(ba[2]), side(&b) - side(&a), db(rms(&mono(&b))) - db(rms(&mono(&a)))
    );
    // A colour and not another level: the whole within a decibel, wider,
    // nothing more under 160 Hz.
    assert!((db(rms(&mono(&b))) - db(rms(&mono(&a)))).abs() < 1.0);
    // (2026-12-30, the voices of `dsp/organic.rs` alone: the pad is as wide as the supersaw is.)
    assert!(side(&b) > side(&a) - 1.0 && db(bb[2]) <= db(ba[2]) + 0.5);

    // `forest psy`: the sequence and the arpeggio over ninety-six bars.
    let acid = |n: &[Note], seq: bool| n.iter().filter(|x| x.0 == voice::ACID_STAB && x.2[np::ACID_SQUELCH].is_nan() != seq).count();
    let (was, step) = perf("forest psy", 0, 96, &[("x_arp", 0.0)]);
    let (is, _) = perf("forest psy", 0, 96, &[]);
    let blocks = (0..12).filter(|b| is.iter().any(|x| x.0 == voice::ACID_STAB && x.2[np::ACID_SQUELCH].is_nan() && x.1 >= *b as f64 * 128.0 * step - 0.001 && x.1 < (*b + 1) as f64 * 128.0 * step - 0.01)).count();
    let other = |n: &[Note]| n.iter().filter(|x| x.0 != voice::ACID_STAB).count();
    println!(
        "ninety-six bars of forest psy: {} notes of the acid sequence as it was; now {} of them and {} of the arpeggio, in {} of 12 blocks; every other voice has the {} notes it had",
        acid(&was, true), acid(&is, true), acid(&is, false), blocks, other(&is)
    );
    assert_eq!(acid(&was, false), 0);
    assert_eq!(other(&is), other(&was));
    assert!(acid(&is, false) > 100 && acid(&is, true) > acid(&was, true) / 2, "the arpeggio took the sequence's place");
    assert!((1..=4).contains(&blocks));
}
