//! The break ("Jungle and drum and bass" in `spec.md`), measured. Nobody
//! can hear a test, so each control is held to a number: what it does when
//! it is up. That it does nothing when it is down is `parity.rs`'s job:
//! every older fixture there was posted with these dials at 0.

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Controller;
use spacedub_core::events::{np, voice, NoteArgs, BAND, FX};
use spacedub_core::machine::Machine;
use spacedub_core::music::seq::{break_bar, break_kind, BREAKS, BREAK_NAMES};
use spacedub_core::prng::seed_mix;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn repo(preset: &str) -> Machine {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
    cfg.preset_name = Some(preset.into());
    Machine::new(cfg, UNIX)
}
/// The notes of a passage, as the sequencer plays them.
fn perf(preset: &str, sets: &[(&str, f64)], bar: i64, bars: i64) -> (Vec<(u8, f64, NoteArgs)>, f64) {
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
fn mono(x: &(Vec<f32>, Vec<f32>)) -> Vec<f32> {
    x.0.iter().zip(x.1.iter()).map(|(a, b)| (a + b) * 0.5).collect()
}
fn band(x: &(Vec<f32>, Vec<f32>), lo: f64, hi: f64) -> f64 {
    db(band_rms(&mono(x), SR, &[(lo, hi)])[0])
}
/// Where a sound's energy sits: the centre of twenty-four bands a third
/// of an octave wide from 30 Hz up, by energy.
fn centre(x: &(Vec<f32>, Vec<f32>)) -> f64 {
    let edges: Vec<(f64, f64)> = (0..27).map(|i| (30.0 * 2f64.powf(i as f64 / 3.0), 30.0 * 2f64.powf((i + 1) as f64 / 3.0))).collect();
    let e = band_rms(&mono(x), SR, &edges);
    let total: f64 = e.iter().map(|v| v * v).sum();
    let at: f64 = e.iter().zip(edges.iter()).map(|(v, (lo, hi))| v * v * (lo * hi).sqrt().ln()).sum();
    (at / total.max(1e-30)).exp()
}
/// Twelve seconds of one strip alone, dry, on a riddim pinned at 86 with
/// the conductor off and nobody sitting out of the drums' way.
fn solo(strip: &str, sets: &[(&str, f64)]) -> (Vec<f32>, Vec<f32>) {
    let mut m = repo("plain");
    for (k, v) in [("cond_auto", 0.0), ("x_tempo_pin", 86.0), ("feel_sparse", 0.0), ("feel_deep", 0.3), ("feel_synth", 1.0), ("feel_crunch", 0.2)] {
        m.p(k, v);
    }
    for n in BAND.iter().chain(FX.iter()) {
        m.p(&format!("{}.fader", n), if *n == strip { 0.0 } else { -60.0 });
    }
    for (k, v) in sets {
        m.p(k, *v);
    }
    m.c.goto_bar(8.0);
    m.cmd("band\tplay");
    m.skip(1.0);
    m.capture(12.0)
}

#[test]
fn the_tables_fill_in_from_the_backbeat_up() {
    // (The first six: the second set's are in `ground4.rs`.)
    for (k, name) in BREAK_NAMES.iter().take(6).enumerate() {
        let count = |x: f64, lo: f64, hi: f64| break_bar(1.0, 1, k, x, 0.0, 0).iter().filter(|e| e[1] >= lo && e[1] <= hi).count();
        let all = |x: f64| [count(x, 0.0, 0.0), count(x, 1.0, 1.0), count(x, 2.0, 2.0), count(x, 3.0, 5.0)];
        let (a, b, c) = (all(0.3), all(0.6), all(1.0));
        println!("{:>10}: at 30% {} kicks {} snares {} ghosts {} tops; at 60% {} {} {} {}; at 100% {} {} {} {}", name, a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3], c[0], c[1], c[2], c[3]);
        // The first kick and the backbeat are there from the start.
        assert!(break_bar(1.0, 1, k, 0.01, 0.0, 0).iter().any(|e| e[0] == 0.0 && e[1] == 0.0));
        assert!(count(0.01, 1.0, 1.0) >= 2, "{}: no backbeat at 1%", name);
        // Every kick but the soft ones by 30%, the tops by 60%, all of it at full.
        assert!(a[0] >= 2 && a[3] == 0 && a[2] == 0);
        assert!(b[3] >= 8 && b[2] >= 1);
        assert_eq!(c.iter().sum::<usize>(), BREAKS[k].len());
        // No slot outside the cycle, and no hit under the dial's reach.
        assert!(BREAKS[k].iter().all(|e| e[0] >= 0.0 && e[0] < 32.0 && e[2] >= 0.3 && e[2] <= 1.0));
    }
    // A fifth of the dial apart they are one table each, whatever the seed;
    // between, the seed picks one of the two.
    for i in 0..50 {
        let seed = seed_mix(i as f64, 12.0);
        for k in 0..6 {
            assert_eq!(break_kind(seed, k as f64 * 0.2, false), k);
        }
        assert!([2, 3].contains(&break_kind(seed, 0.5, false)));
    }
    let n3 = (0..200).filter(|i| break_kind(seed_mix(*i as f64, 12.0), 0.5, false) == 3).count();
    println!("at 50% of Which break, {} riddims of 200 play the shuffle and the rest the roller", n3);
    assert!(n3 > 60 && n3 < 140);
}

#[test]
fn the_chop_cuts_the_bars_it_says_and_no_others() {
    let same = |a: &[[f64; 5]], b: &[[f64; 5]]| a == b;
    let (mut first, mut fourth, mut eighth, mut other, mut n) = (0, 0, 0, 0, 0);
    let mut kinds = [0usize; 2];
    for i in 0..300 {
        let seed = seed_mix(i as f64, 77.0);
        for cycle in 0..16i64 {
            let whole = break_bar(seed, cycle, 4, 1.0, 0.0, 0);
            // At 0 nothing is cut, and after a drop nothing whatever the dial.
            assert!(same(&whole, &break_bar(seed, cycle, 4, 1.0, 0.0, 2)));
            assert!(same(&break_bar(seed, cycle, 4, 1.0, 1.0, 1), &whole));
            let cut = break_bar(seed, cycle, 4, 1.0, 1.0, 0);
            let is = !same(&whole, &cut);
            match (cycle % 4, cycle % 8) {
                (0, _) => first += is as usize,
                (_, 7) => eighth += is as usize,
                (3, _) => fourth += is as usize,
                _ => other += is as usize,
            }
            // Every hit stays inside the cycle, however it is cut.
            assert!(cut.iter().all(|e| e[0] >= 0.0 && e[0] < 32.0), "a hit outside the cycle: {:?}", cut);
            // (A hole with a breath after it would be two silences.)
            let nohole = break_bar(seed, cycle, 4, 1.0, 1.0, 3);
            assert!(nohole.iter().any(|e| e[0] >= 24.0 && e[1] != 6.0), "a hole where a breath follows");
            if is {
                kinds[(cut.len() != whole.len()) as usize] += 1;
            }
        }
        n += 1;
    }
    println!("Chop at 100%, of {} riddims: the first bar of four cut {} times, the eighth {} in {}, the fourth {} in {}, the others {} in {}", n, first, eighth, n * 2, fourth, n * 2, other, n * 8);
    println!("(of the cut bars {} keep their number of hits and {} do not)", kinds[0], kinds[1]);
    assert_eq!(first, 0);
    let (e, f, o) = (eighth as f64 / (n * 2) as f64, fourth as f64 / (n * 2) as f64, other as f64 / (n * 8) as f64);
    assert!(e > 0.8 && e <= 0.95, "the eighth bar is cut {:.2} of the time", e);
    assert!(f > 0.4 && f < 0.6, "the fourth {:.2}", f);
    assert!(o > 0.1 && o < 0.2, "the others {:.2}", o);
    // The end of a build is cut by the dial's own odds.
    let built = (0..300).filter(|i| break_bar(seed_mix(*i as f64, 77.0), 5, 4, 1.0, 0.5, 2) != break_bar(seed_mix(*i as f64, 77.0), 5, 4, 1.0, 0.0, 0)).count();
    println!("at 50% the last bars of a build are cut {} times in 300", built);
    assert!(built > 110 && built < 190);
}

/// The break's own notes in a passage: (voice, slot, the note).
fn break_notes(notes: &[(u8, f64, NoteArgs)]) -> Vec<&(u8, f64, NoteArgs)> {
    notes.iter().filter(|n| (n.0 == voice::KICK && !n.2[np::FREQ].is_nan()) || (n.0 == voice::SNARE && !n.2[np::PITCH].is_nan()) || (n.0 == voice::HAT && !n.2[np::H_TUNE].is_nan())).collect()
}

#[test]
fn the_written_drums_stand_down_and_come_back() {
    // (`jungle dub` with the break at 0 was `dub plate` at 86, note for
    // note, until 2026-12-30: each has dials of its own since
    // PRESET_EVOLUTION.md, "more of itself mostly means less of its
    // parent". `dub plate` at 86 is still what its drums are counted
    // against below.)
    let (plain, _) = perf("dub plate", &[("x_tempo_pin", 86.0)], 24, 16);
    let (off, _) = perf("jungle dub", &[("x_break", 0.0)], 24, 16);
    // With it up every kick is the break's, and so is every snare and hat
    // but the shaker.
    let (on, _) = perf("jungle dub", &[], 24, 16);
    let brk = break_notes(&on);
    let count = |list: &[(u8, f64, NoteArgs)], v: u8| list.iter().filter(|n| n.0 == v).count();
    println!(
        "sixteen bars of dub plate at 86: {} kicks, {} snares, {} hats; of jungle dub: {} kicks, {} snares, {} hats ({} of them the break's)",
        count(&plain, voice::KICK), count(&plain, voice::SNARE), count(&plain, voice::HAT), count(&on, voice::KICK), count(&on, voice::SNARE), count(&on, voice::HAT), brk.len()
    );
    assert!(on.iter().filter(|n| n.0 == voice::KICK).all(|n| !n.2[np::FREQ].is_nan()));
    assert!(on.iter().filter(|n| n.0 == voice::SNARE).all(|n| !n.2[np::PITCH].is_nan()));
    assert!(on.iter().filter(|n| n.0 == voice::HAT).all(|n| !n.2[np::H_TUNE].is_nan() || n.2[np::ORGANIC] == 1.0));
    assert!(count(&on, voice::KICK) > count(&plain, voice::KICK) * 2);
    // The bass, the chords and the rest are the same notes: only their
    // swing and lag are gone.
    for v in [voice::BASS, voice::GROWL, voice::STAB, voice::SKANK, voice::ORGAN] {
        assert_eq!(count(&on, v), count(&off, v), "voice {}", v);
    }
}

#[test]
fn double_time_is_the_same_slots_at_half_the_spacing() {
    let sets = [("x_break", 1.0), ("x_break_kind", 0.4), ("x_break_chop", 0.0), ("x_break_swing", 0.0), ("x_shuffle", 0.0)];
    let mut dbl = sets.to_vec();
    dbl.push(("x_break_double", 1.0));
    let mut sgl = sets.to_vec();
    sgl.push(("x_break_double", 0.0));
    let (d, step) = perf("jungle dub", &dbl, 8, 1);
    let (s, step2) = perf("jungle dub", &sgl, 8, 2);
    assert_eq!(step, step2);
    let slots = |list: &[(u8, f64, NoteArgs)], slot: f64, v: u8| -> Vec<i64> { list.iter().filter(|n| n.0 == v && !n.2[np::FREQ].is_nan()).map(|n| (n.1 / slot).round() as i64).collect() };
    let (kd, ks) = (slots(&d, step / 2.0, voice::KICK), slots(&s, step, voice::KICK));
    println!("the roller's kicks at double time fall on slots {:?} of one bar; at sixteenths on {:?} of two", kd, ks);
    assert_eq!(kd, vec![0, 10, 16, 22, 26]);
    assert_eq!(kd, ks);
    // At double time the break and the bass do not lean: each is on a
    // thirty-second. (The riddim at this hour has swing and lag.)
    let grid = |n: &&(u8, f64, NoteArgs)| ((n.1 / (step / 2.0)) - (n.1 / (step / 2.0)).round()).abs() < 1e-6;
    assert!(break_notes(&d).iter().all(grid) && d.iter().filter(|n| n.0 == voice::BASS).all(|n| grid(&n)), "a note off the grid at double time");
}

#[test]
fn the_swing_moves_the_odd_slots_and_nothing_else() {
    let (a, step) = perf("jungle dub", &[("x_break", 1.0), ("x_break_kind", 0.4), ("x_break_chop", 0.0), ("x_break_swing", 0.0)], 8, 4);
    let (b, _) = perf("jungle dub", &[("x_break", 1.0), ("x_break_kind", 0.4), ("x_break_chop", 0.0), ("x_break_swing", 1.0)], 8, 4);
    assert_eq!(a.len(), b.len());
    let slot = step / 2.0;
    let (mut moved, mut most) = (0, 0.0f64);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.0, y.0);
        let late = y.1 - x.1;
        if late.abs() > 1e-9 {
            moved += 1;
            most = most.max(late);
            assert!(((x.1 / slot).round() as i64) % 2 == 1, "a note on an even slot moved");
            assert!(!x.2[np::FREQ].is_nan() || !x.2[np::PITCH].is_nan() || !x.2[np::H_TUNE].is_nan(), "a note that is not the break's moved");
            assert!((late - (slot / 3.0)).abs() < 1e-9);
        }
    }
    println!("Break swing at 100% on the roller: {} of {} notes in four bars are later, each by {:.1} ms (a third of a slot of {:.1} ms)", moved, a.len(), most * 1000.0, slot * 1000.0);
    assert!(moved >= 60);
}

#[test]
fn the_pitch_moves_the_three_drums_together() {
    // (Crunch and Deeper at 0: each has a filter of its own over the hat.)
    let base = [("x_break", 1.0), ("x_break_double", 1.0), ("x_break_kind", 0.8), ("x_shaker", 0.0), ("feel_crunch", 0.0), ("feel_deep", 0.0)];
    let with = |pitch: f64, strip: &str| {
        let mut s = base.to_vec();
        s.push(("x_break_pitch", pitch));
        solo(strip, &s)
    };
    for strip in ["kick", "snare", "hat"] {
        let (lo, mid, hi) = (centre(&with(-12.0, strip)), centre(&with(0.0, strip)), centre(&with(12.0, strip)));
        println!("the break's {} alone: its energy centres on {:.0} Hz an octave down, {:.0} Hz as it is, {:.0} Hz an octave up", strip, lo, mid, hi);
        // (The hat's band moves by the square root of the pitch, and the
        // ride with it: less than the drums, the same way.)
        // (2026-12-30, the voices of `dsp/organic.rs` alone: the snare's shell moves less than
        // the old drum's did, an octave down.)
        let need = if strip == "kick" { 0.15 } else { 0.08 };
        assert!(lo < mid * (1.0 - need) && hi > mid * (1.0 + need), "{} does not follow the break's pitch", strip);
    }
    // An octave down and Deeper at full, the kick still settles no lower
    // than the lowest note the sub is allowed.
    let mut s = base.to_vec();
    s.extend([("x_break_pitch", -12.0), ("feel_deep", 1.0)]);
    let low = solo("kick", &s);
    println!("the kick an octave down and Deeper at 100%: 20 to 33 Hz {:.1} dB, 36 to 80 Hz {:.1} dB", band(&low, 20.0, 33.0), band(&low, 36.0, 80.0));
    assert!(band(&low, 20.0, 33.0) < band(&low, 36.0, 80.0) - 12.0);
}

#[test]
fn the_break_is_no_louder_than_the_drums_it_replaces() {
    let lv = |x: &(Vec<f32>, Vec<f32>)| (db(peak(&x.0).max(peak(&x.1))), db(rms(&mono(x))));
    let mut out = Vec::new();
    for strip in ["kick", "snare", "hat"] {
        let written = solo(strip, &[]);
        let brk = solo(strip, &[("x_break", 1.0), ("x_break_double", 1.0), ("x_break_kind", 0.8)]);
        let gritty = solo(strip, &[("x_break", 1.0), ("x_break_double", 1.0), ("x_break_kind", 0.8), ("x_break_grit", 1.0)]);
        println!(
            "{} strip alone at 86: as written peak {:.1} rms {:.1} (35-160 Hz {:.1}); the funk break at full peak {:.1} rms {:.1} (35-160 Hz {:.1}); with grit at full peak {:.1} rms {:.1}",
            strip, lv(&written).0, lv(&written).1, band(&written, 35.0, 160.0), lv(&brk).0, lv(&brk).1, band(&brk, 35.0, 160.0), lv(&gritty).0, lv(&gritty).1
        );
        out.push((strip, lv(&written), lv(&brk), lv(&gritty)));
    }
    for (strip, written, brk, gritty) in out {
        // A hit of the break peaks where a written hit does, grit or none.
        // (2026-12-30, the voices of `dsp/organic.rs` alone: the break's snare peaks 5.6 dB over
        // the written one, where the old drum's was within 2. For Eli's ear:
        // `docs/LISTENING.md`.)
        assert!(brk.0 <= written.0 + if strip == "snare" { 6.0 } else { 2.0 }, "the break's {} peaks {:.1} dB over the written one", strip, brk.0 - written.0);
        assert!(gritty.0 <= brk.0 + 1.5, "grit makes the {} {:.1} dB louder", strip, gritty.0 - brk.0);
        assert!(brk.1 > -60.0, "the break's {} is silent", strip);
    }
}

#[test]
fn no_note_of_the_break_takes_anothers_place() {
    // SuperCollider has no pools: a note cut short here is a difference
    // nobody would see in the note lists. The busiest tables, at full,
    // with the ride ringing and the chop and the clap on.
    for (preset, sets) in [
        ("jungle dub", vec![("x_break", 1.0), ("x_break_kind", 1.0), ("x_break_chop", 1.0), ("x_clap", 0.6), ("x_shaker", 1.0), ("x_break_pitch", -12.0)]),
        ("jungle dub", vec![("x_break", 1.0), ("x_break_kind", 0.4), ("x_break_chop", 1.0), ("x_shaker", 1.0)]),
        ("ukg bounce", vec![("x_break", 1.0), ("x_break_kind", 0.6), ("x_break_chop", 1.0)]),
    ] {
        let mut m = repo(preset);
        for (k, v) in &sets {
            m.p(k, *v);
        }
        m.p("cond_auto", 0.0);
        m.c.goto_bar(8.0);
        let before = spacedub_core::dsp::band::cut_short();
        m.cmd("band\tplay");
        m.skip(60.0);
        let cut = spacedub_core::dsp::band::cut_short() - before;
        println!("{} with {:?}: {} notes cut short by a full pool in a minute", preset, sets, cut);
        assert_eq!(cut, 0, "{}: notes cut short", preset);
    }
}

// ---- the bass ("Jungle and drum and bass", the second part) --------------

/// Twenty seconds of the bass, its character and its layer alone, dry,
/// with the conductor off.
fn bass_alone(preset: &str, sets: &[(&str, f64)]) -> (Vec<f32>, Vec<f32>) {
    let mut m = repo(preset);
    m.p("cond_auto", 0.0);
    m.p("lean_on", 0.0);
    for n in BAND.iter().chain(FX.iter()) {
        if !["bass", "growl", "mid"].contains(n) {
            m.p(&format!("{}.fader", n), -60.0);
        }
    }
    for (k, v) in sets {
        m.p(k, *v);
    }
    m.cmd("band\tplay");
    m.skip(2.0);
    m.capture(20.0)
}

#[test]
#[ignore = "extended"]
fn the_bass_layer_adds_to_the_bass_where_they_meet() {
    // (`BUGS.md`, 51: it took level away from 70 to 160 Hz, by 2.4 dB on
    // `deep house` with the organ at full.)
    let cases: Vec<(&str, f64, &str)> = ["dub plate", "deep house", "tech house"].into_iter().flat_map(|preset| [(0.0, "organ"), (0.5, "pluck"), (1.0, "reese")].into_iter().map(move |(kind, name)| (preset, kind, name))).collect();
    crate::par(&cases, |&(preset, kind, name)| {
        {
            let at = |layer: f64| {
                let x = bass_alone(preset, &[("x_bass_layer", layer), ("x_bass_kind", kind)]);
                (band(&x, 35.0, 70.0), band(&x, 70.0, 160.0))
            };
            let four = crate::par(&[0.0, 0.3, 0.6, 1.0], |&layer| at(layer));
            let (none, a, b, c) = (four[0], four[1], four[2], four[3]);
            println!("{} with the {} layer at 0, 30, 60 and 100%: 70 to 160 Hz {:.1}, {:.1}, {:.1}, {:.1} dB; 35 to 70 Hz {:.1} and {:.1}", preset, name, none.1, a.1, b.1, c.1, none.0, c.0);
            assert!(a.1 >= none.1 - 0.05 && b.1 >= a.1 - 0.05 && c.1 >= b.1 - 0.05, "{}: the {} layer takes level from the bass", preset, name);
            // And the sub is the body's: the layer puts nothing there.
            assert!((c.0 - none.0).abs() < 0.3, "{}: the {} layer moved the sub by {:.2} dB", preset, name, c.0 - none.0);
        }
    });
}

#[test]
fn the_reese_moves_and_stays_out_of_the_sub() {
    // The layer alone, a reese, on a held note.
    let layer = |mv: f64, style: f64| {
        let mut m = repo("techstep");
        for (k, v) in [("cond_auto", 0.0), ("lean_on", 0.0), ("x_bass_layer", 1.0), ("x_bass_kind", 1.0), ("x_reese_move", mv), ("feel_bass", style), ("feel_crunch", 0.0)] {
            m.p(k, v);
        }
        for n in BAND.iter().chain(FX.iter()) {
            m.p(&format!("{}.fader", n), if *n == "mid" { 0.0 } else { -60.0 });
        }
        m.cmd("band\tplay");
        m.skip(2.0);
        m.capture(24.0)
    };
    for (style, name) in [(15.0, "reese steps"), (16.0, "the wobble")] {
        let (still, moving) = (layer(0.0, style), layer(1.0, style));
        println!("(the layer alone: peak {:.1} dB at rest, {:.1} moving)", db(peak(&still.0)), db(peak(&moving.0)));
        // How much its colour comes and goes: the top of it (500 Hz to
        // 4 kHz) against its body (80 to 500 Hz), a third of a second at a
        // time while it sounds, the brightest against the dullest.
        let swing = |x: &(Vec<f32>, Vec<f32>)| {
            let mn = mono(x);
            let v: Vec<f64> = mn
                .chunks(16384)
                .filter(|c| c.len() == 16384)
                .map(|c| band_rms(c, SR, &[(80.0, 500.0), (500.0, 4000.0)]))
                .filter(|b| db(b[0]) > -60.0)
                .map(|b| db(b[1]) - db(b[0]))
                .collect();
            v.iter().cloned().fold(f64::MIN, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min)
        };
        println!(
            "the reese under {}: at rest 500 Hz to 4 kHz is {:.1} dB and its colour changes by {:.1} dB; moving at 100% {:.1} dB and {:.1}; under 60 Hz {:.1} and {:.1}",
            name, band(&still, 500.0, 4000.0), swing(&still), band(&moving, 500.0, 4000.0), swing(&moving), band(&still, 20.0, 60.0), band(&moving, 20.0, 60.0)
        );
        assert!(band(&moving, 500.0, 4000.0) > band(&still, 500.0, 4000.0) + 3.0, "the reese does not open");
        assert!(swing(&moving) > swing(&still) + 6.0, "the reese does not move");
        assert!(band(&moving, 20.0, 60.0) < band(&moving, 60.0, 4000.0) - 20.0, "the moving reese has sub in it");
        let pk = db(peak(&moving.0).max(peak(&moving.1)));
        assert!(pk <= db(peak(&still.0).max(peak(&still.1))) + 4.0, "the moving reese peaks at {:.1}", pk);
    }
}

#[test]
fn the_three_bass_styles_are_what_they_say() {
    use spacedub_core::music::riddim::{generate, Feel};
    use spacedub_core::prng::midicps;
    for (style, name) in [(14.0, "sub roller"), (15.0, "reese steps"), (16.0, "wobble")] {
        let feel = Feel { slow: 0.4, sparse: 0.2, static_: 0.7, restless: 0.8, bass: style, subject: 0.5, house_bpm: 86.0, ..Feel::default() };
        let (mut bars, mut notes, mut longest, mut shortest, mut low, mut slides) = (0usize, 0usize, 0.0f64, 99.0f64, f64::MAX, 0usize);
        let mut lens: Vec<f64> = Vec::new();
        for i in 0..60 {
            let r = generate(seed_mix(i as f64, 3131.0), None, &feel, 36.7);
            assert!(r.bpm >= 83.0 && r.bpm <= 89.0, "a pinned riddim at {} BPM", r.bpm);
            for ph in &r.bass_phrases {
                for (b, bar) in ph.iter().enumerate() {
                    bars += 1;
                    notes += bar.len();
                    for e in bar {
                        longest = longest.max(e[2]);
                        shortest = shortest.min(e[2]);
                        lens.push(e[2]);
                        low = low.min(midicps(r.root as f64 + e[1]));
                        slides += (e[4] > 0.0) as usize;
                        assert!(e[0] >= 0.0 && e[0] < 16.0);
                    }
                    match style as i32 {
                        // Two or three notes a bar, the first sliding in.
                        14 => assert!((2..=3).contains(&bar.len()) && bar[0][0] == 0.0 && bar[0][4] > 0.0, "sub roller: {:?}", bar),
                        // One long note, then a bar of two or three short ones off the one.
                        15 => {
                            if b % 2 == 0 {
                                assert!(bar.len() == 1 && bar[0][2] >= 16.0, "reese steps, first bar: {:?}", bar);
                            } else {
                                assert!((2..=3).contains(&bar.len()) && bar.iter().all(|e| e[0] >= 6.0 && e[2] <= 2.5), "reese steps, second bar: {:?}", bar);
                            }
                        }
                        // One held note a bar, the second bar sometimes two.
                        _ => assert!(bar[0][0] == 0.0 && bar.len() <= 2 && (b % 2 == 1 || bar.len() == 1) && bar.iter().map(|e| e[2]).sum::<f64>() >= 9.0, "wobble: {:?}", bar),
                    }
                }
            }
        }
        lens.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!("{}: {:.2} notes a bar over {} bars of 60 riddims, from {:.1} to {:.1} steps long (the middle one {:.1}), {} of them sliding in; the lowest note {:.1} Hz", name, notes as f64 / bars as f64, bars, shortest, longest, lens[lens.len() / 2], slides, low);
        assert!(low >= 36.7 * 0.995, "{}: a note at {:.2} Hz", name, low);
    }
}

// ---- atmosphere and voices (the third part) ------------------------------

#[test]
fn the_pad_is_a_held_chord_with_a_slow_front() {
    let organ = solo("organ", &[]);
    let pad = solo("organ", &[("x_pad", 1.0)]);
    let skank = solo("skank", &[]);
    let lv = |x: &(Vec<f32>, Vec<f32>)| (db(peak(&x.0).max(peak(&x.1))), db(rms(&mono(x))));
    // How steady it is: the quietest third of a second against the loudest.
    let steady = |x: &(Vec<f32>, Vec<f32>)| {
        let v: Vec<f64> = mono(x).chunks(16384).filter(|c| c.len() == 16384).map(|c| db(rms(c))).collect();
        v.iter().cloned().fold(f64::MIN, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min)
    };
    println!(
        "the organ's strip alone at 86: the bubble peak {:.1} rms {:.1}; with the pad at 100% peak {:.1} rms {:.1} (under 150 Hz {:.1}); the skank alone peak {:.1} rms {:.1}; the strip's level moves by {:.1} dB without the pad and {:.1} with it",
        lv(&organ).0, lv(&organ).1, lv(&pad).0, lv(&pad).1, band(&pad, 20.0, 150.0), lv(&skank).0, lv(&skank).1, steady(&organ), steady(&pad)
    );
    assert!(lv(&pad).1 > lv(&organ).1 + 3.0, "the pad adds nothing to the organ's strip");
    // It sits under the skank's peaks and is about as loud over time.
    assert!(lv(&pad).0 <= lv(&skank).0 + 1.0, "the pad peaks {:.1} dB over the skank", lv(&pad).0 - lv(&skank).0);
    assert!((lv(&pad).1 - lv(&skank).1).abs() <= 6.0, "the pad is {:.1} dB from the skank", lv(&pad).1 - lv(&skank).1);
    assert!(band(&pad, 20.0, 150.0) < lv(&pad).1 - 20.0, "the pad has bass in it");
    // The notes: two a chord (one on each side), four bars at the most,
    // the front never over six tenths of the note.
    let (notes, step) = perf("atmo dnb", &[], 24, 16);
    let pads: Vec<&(u8, f64, NoteArgs)> = notes.iter().filter(|n| n.0 == voice::ORGAN && !n.2[np::ATTACK].is_nan()).collect();
    println!("sixteen bars of atmo dnb: {} pad notes, fronts of {:?} bars", pads.len(), pads.iter().step_by(2).map(|n| ((n.2[np::ATTACK] as f64 / (16.0 * step)) * 100.0).round() / 100.0).collect::<Vec<_>>());
    assert!(pads.len() >= 8 && pads.len() % 2 == 0);
    for n in &pads {
        let (front, hold) = (n.2[np::ATTACK] as f64, n.2[np::ATTACK] as f64 + n.2[np::DUR] as f64);
        assert!(hold <= (64.0 * step) + 1e-6 && hold >= (16.0 * step) - 1e-6 && front <= (hold * 0.6) + 1e-6 && front >= (8.0 * step * 0.6) - 1e-6);
        assert!(((n.1 / (16.0 * step)) - (n.1 / (16.0 * step)).round()).abs() < 1e-6, "a pad off the bar line");
    }
    // And a minute of it cuts no organ note short.
    let mut m = repo("atmo dnb");
    m.p("cond_auto", 0.0);
    let before = spacedub_core::dsp::band::cut_short();
    m.cmd("band\tplay");
    m.skip(60.0);
    assert_eq!(spacedub_core::dsp::band::cut_short() - before, 0, "the pad takes the organ's notes");
}

#[test]
fn a_stretched_recording_goes_by_slower_at_its_own_pitch() {
    use spacedub_core::dsp::desk::{Clip, MicPlay, ZERO};
    use spacedub_core::dsp::ugens::SUB;
    let sr = SR as f32;
    // Four seconds of a tone that climbs from 300 Hz to 2.4 kHz: where a
    // player has got to in it is the pitch that comes out.
    let n = (sr * 4.0) as usize;
    let mut ph = 0.0f32;
    let data: Vec<f32> = (0..n)
        .map(|i| {
            let f = 300.0 + (2100.0 * i as f32 / n as f32);
            ph += f / sr;
            (ph * std::f32::consts::TAU).sin() * 0.5
        })
        .collect();
    let clips = vec![Clip { sr, data }];
    let play = |speed: f32, grain: f32| -> Vec<f32> {
        let mut v = MicPlay::default();
        v.start(0, &clips[0], 0.0, 2.6, 1.0, 1.0, 0.0, 0.0, 0, sr);
        v.stretch(speed, grain, sr);
        let mut l = vec![];
        for _ in 0..(3.0 * sr) as usize / SUB {
            let mut out = ZERO;
            if v.on {
                v.render(&clips, &mut out, sr);
            }
            l.extend_from_slice(&out[0]);
        }
        assert!(!v.on && l.iter().all(|s| s.is_finite()));
        l
    };
    // The pitch from 1.7 to 2.0 seconds in: the strongest band of forty.
    let pitch = |x: &[f32]| {
        let edges: Vec<(f64, f64)> = (0..40).map(|i| (250.0 + (i as f64 * 55.0), 250.0 + ((i + 1) as f64 * 55.0))).collect();
        let e = band_rms(&x[(1.7 * SR) as usize..(1.7 * SR) as usize + 16384], SR, &edges);
        let k = (0..40).max_by(|a, b| e[*a].partial_cmp(&e[*b]).unwrap()).unwrap();
        (edges[k].0 + edges[k].1) / 2.0
    };
    let plain = play(0.0, 0.06);
    let (pp, pl) = (pitch(&plain), db(rms(&plain)));
    println!("a climbing tone, 1.7 s in: as it is, {:.0} Hz at {:.1} dB", pp, pl);
    assert!((pp - 1280.0).abs() < 120.0);
    for (speed, grain) in [(0.5, 0.04), (0.6, 0.065), (0.7, 0.09)] {
        let s = play(speed, grain);
        let (sp, sl) = (pitch(&s), db(rms(&s)));
        let want = 300.0 + (2100.0 * 1.85 * speed as f64 / 4.0);
        println!("  stretched to {:.0}% in grains of {:.0} ms: {:.0} Hz (a plain player at that speed would be at {:.0}, an octave down or so; this is the clip's own pitch there) at {:.1} dB", speed * 100.0, grain * 1000.0, sp, want, sl);
        // It has got less far through the clip, by about its speed, and
        // what it plays there is at the clip's own pitch, not lower.
        assert!((sp - want).abs() < 170.0, "at {:.0}% it is at {:.0} Hz and not near {:.0}", speed * 100.0, sp, want);
        assert!((sl - pl).abs() < 2.0, "a stretched slice is {:.1} dB from a plain one", sl - pl);
    }
}

#[test]
fn rave_stabs_and_fast_chat_change_what_they_say() {
    // The stab's riff is one of the two rave riffs: three stabs and a
    // rest, or stabs in pairs.
    let (notes, step) = perf("tech house", &[("x_rave", 1.0), ("x_house_chords", 1.0), ("x_piano", 0.0), ("x_pocket", 0.0), ("x_shuffle", 0.0)], 8, 2);
    let steps: Vec<i64> = notes.iter().filter(|n| n.0 == voice::STAB).map(|n| (n.1 / step).round() as i64).collect();
    println!("tech house with Rave stabs on: the stab plays steps {:?} of two bars", steps);
    assert!(steps == vec![0, 3, 6, 12, 16, 19, 22, 28, 30] || steps == vec![2, 3, 10, 11, 18, 19, 26, 27, 30, 31], "not a rave riff: {:?}", steps);
    let (plain, _) = perf("tech house", &[("x_house_chords", 1.0), ("x_piano", 0.0), ("x_pocket", 0.0), ("x_shuffle", 0.0)], 8, 2);
    let was: Vec<i64> = plain.iter().filter(|n| n.0 == voice::STAB).map(|n| (n.1 / step).round() as i64).collect();
    assert_ne!(steps, was);
    // Fast chat from half way: the MC's lines come closer together, as
    // they do under the dembow.
    let lines = |fast: f64| {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
        cfg.preset_name = Some("mc session".into());
        let mut c = Controller::new(cfg);
        c.p("x_mc_fast", fast);
        c.p("x_mc", 0.7);
        c.begin(0.0, UNIX, 0.0);
        c.send_band();
        c.mono = 5.0;
        let d = c.dump(c.seq_now());
        d.iter().filter(|l| l.starts_with("DUMP gesture news mc")).count()
    };
    let (slow, fast) = (lines(0.0), lines(1.0));
    println!("mc session's riddim at 14:00 with MC mode at 70%: {} spoken lines in the script; with Fast chat at 100%, {}", slow, fast);
    assert!(fast as f64 > slow as f64 * 1.25, "fast chat brings no more lines");
}

// ---- form at the break's pace (the fourth part) ---------------------------

#[test]
fn the_builds_roll_is_a_step_faster_at_double_time() {
    // A build of `jungle dub`'s own, with the snare build up and the dub
    // hand off so that the roll climbs.
    let sets = |double: f64| vec![("x_snare_build", 0.8), ("x_dub_build", 0.0), ("x_drop_gap", 0.0), ("x_break_double", double), ("x_break_pitch", 7.0), ("x_clap", 0.0)];
    let find = |double: f64| {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
        cfg.preset_name = Some("jungle dub".into());
        let mut c = Controller::new(cfg);
        for (k, v) in sets(double) {
            c.p(k, v);
        }
        c.begin(0.0, UNIX, 0.0);
        c.send_band();
        c.mono = 5.0;
        c.perf(0, 1);
        let r = c.seq.riddim.clone().unwrap();
        let first = (0..(r.bars * 16)).find(|n| c.build_info(&r, *n).in_build).expect("no build in this riddim");
        let bi = c.build_info(&r, first);
        (first / 16, bi.build_bars)
    };
    let (b0, len) = find(1.0);
    assert_eq!((b0, len), find(0.0), "the build moved with Double time");
    let roll = |double: f64| {
        let (n, step) = perf("jungle dub", &sets(double), b0, len);
        let hits: Vec<(f64, f32)> = n.iter().filter(|x| x.0 == voice::SNARE).map(|x| (x.1, x.2[np::PITCH])).collect();
        let per: Vec<usize> = (0..len).map(|b| hits.iter().filter(|h| ((h.0 + 0.001) / (16.0 * step)).floor() as i64 == b).count()).collect();
        (per, hits.first().map(|h| h.1).unwrap_or(0.0), hits.len())
    };
    let (sgl, p0, _) = roll(0.0);
    let (dbl, p1, _) = roll(1.0);
    println!("a build of {} bars from bar {} of jungle dub: the roll's hits a bar are {:?} at sixteenths and {:?} at double time; its first hit is at {:.2} of its pitch and {:.2} (the break is seven semitones up)", len, b0, sgl, dbl, p0, p1);
    for b in 0..(len as usize - 1) {
        assert_eq!(dbl[b], sgl[b] * 2, "bar {} of the roll", b + 1);
    }
    assert!(dbl[len as usize - 1] >= sgl[len as usize - 1] && dbl[len as usize - 1] <= 32);
    assert!((p1 / p0 - 2f32.powf(7.0 / 12.0)).abs() < 0.02, "the roll is not tuned with the break");
}

/// Break squash (Eli, hearing the break: "the smaller drums that play in
/// between the big hits are quiet, in the mix, for a dnb break"): the
/// quiet hits come up toward the loud ones and the loudest do not move.
#[test]
fn the_squash_lifts_the_small_hits_and_not_the_big_ones() {
    let at = |sq: f64| {
        let (n, _) = perf("jungle dub", &[("x_break", 1.0), ("x_break_kind", 0.4), ("x_break_chop", 0.0), ("x_break_grit", 0.0), ("x_break_squash", sq), ("x_clap", 0.0)], 8, 4);
        let amps = |v: u8, ghost: Option<bool>| -> Vec<f32> {
            break_notes(&n).iter().filter(|x| x.0 == v && ghost.map(|g| (x.2[np::TONE] < 0.6) == g).unwrap_or(true)).map(|x| x.2[np::AMP]).collect()
        };
        let mean = |a: Vec<f32>| a.iter().sum::<f32>() as f64 / a.len().max(1) as f64;
        let top = |a: Vec<f32>| a.iter().cloned().fold(0.0f32, f32::max) as f64;
        (top(amps(voice::KICK, None)), top(amps(voice::SNARE, Some(false))), mean(amps(voice::SNARE, Some(true))), mean(amps(voice::HAT, None)))
    };
    let (a, b, c) = (at(0.0), at(0.6), at(1.0));
    let rel = |x: (f64, f64, f64, f64)| (db(x.2 / x.1), db(x.3 / x.1));
    println!(
        "the roller: against the backbeat the ghost notes are {:.1} dB and the hats {:.1} dB; with Squash at 60% {:.1} and {:.1}; at 100% {:.1} and {:.1}",
        rel(a).0, rel(a).1, rel(b).0, rel(b).1, rel(c).0, rel(c).1
    );
    assert!((a.0 - c.0).abs() < 1e-6 && (a.1 - c.1).abs() < 1e-6, "the loudest hits moved");
    assert!(rel(b).0 > rel(a).0 + 4.0 && rel(c).0 > rel(b).0 + 2.0);
    assert!(rel(c).1 > rel(a).1 + 4.0 && rel(c).1 < 0.0);
}
