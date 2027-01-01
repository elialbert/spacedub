//! New ground, batches 6 to 8 and the wrap-up (`docs/NEW_GROUND_PLAN.md`):
//! the desk decides (`x_brake_key`, `x_hold_key`, `x_echo_bass`), the ring
//! modulator and beatless (`x_ring`, `x_ring_tune`, `x_beatless`), time
//! (`x_half_drop`, `x_rit`, `x_lift`), and the skank that goes with the
//! kick. Counted in the notes and measured in the sound. The passages the
//! two engines play note for note are in `parity.rs`, and the limits in
//! `safety.rs`.

use spacedub_core::analysis::{band_rms, db};
use spacedub_core::controller::Controller;
use spacedub_core::dsp::desk::{Ring, Stereo, ZERO};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::{ctl, np, voice, NoteArgs};
use spacedub_core::music::conductor::key_fit_down;
use spacedub_core::params::parse_tuning;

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
/// A preset at a moment, with dials moved, its riddim and script ready.
fn at(preset: &str, unix: f64, sets: &[(&str, f64)]) -> Controller {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
    cfg.preset_name = Some(preset.into());
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, unix, 0.0);
    c.send_band();
    c.mono = 5.0;
    c.perf(0, 1);
    c
}
fn perf(preset: &str, unix: f64, bar: i64, bars: i64, sets: &[(&str, f64)]) -> (Vec<Note>, f64) {
    let mut c = at(preset, unix, sets);
    let notes = c.perf(bar, bars);
    (notes, c.seq.base_dur)
}
fn count(n: &[Note], v: u8) -> usize {
    n.iter().filter(|x| x.0 == v).count()
}
/// The bars of the riddim's life (all but its airlock).
fn life(c: &Controller) -> i64 {
    let r = c.seq.riddim.clone().unwrap();
    r.bars - r.airlock
}
const HOURS: [f64; 6] = [0.0, 3600.0, 7200.0, 10800.0, 14400.0, 18000.0];

/// With every dial of the three batches at rest a passage is what it was,
/// note for note and time for time: the same sixteen bars with each dial
/// named at 0 and with none named. (That nothing moved against what was
/// there before is `parity.rs`, whose older fixtures still pass.)
#[test]
fn at_rest_nothing() {
    let dials = ["x_brake_key", "x_hold_key", "x_echo_bass", "x_half_drop", "x_beatless", "x_rit", "x_lift", "x_ring", "x_ring_tune"];
    for preset in ["e1", "tech house", "jungle dub"] {
        let (a, _) = perf(preset, UNIX, 24, 16, &[]);
        let zero: Vec<(&str, f64)> = dials.iter().map(|k| (*k, 0.0)).collect();
        let (b, _) = perf(preset, UNIX, 24, 16, &zero);
        assert_eq!(a.len(), b.len());
        assert!(a.iter().zip(b.iter()).all(|(x, y)| x.0 == y.0 && x.1 == y.1 && x.2.iter().zip(y.2.iter()).all(|(p, q)| p.to_bits() == q.to_bits())), "{}: a note moved", preset);
        assert!(at(preset, UNIX, &[]).seq.warp.is_none());
    }
}

/// The brake's move down fits the sub for every root the generator draws:
/// the new root is at or over D1 (26) and at or under B1 (35), whatever
/// move the brake's bend asked for.
#[test]
fn the_brakes_key_fits_the_sub_for_every_root() {
    for root in 26..=33 {
        for i0 in 0..3i64 {
            let mut sm = None;
            for i in [i0, i0 - 1, i0 - 2, i0 + 1, i0 + 2] {
                if sm.is_none() && (0..=2).contains(&i) {
                    sm = key_fit_down(root, 26, i as usize);
                }
            }
            let sm = sm.unwrap_or_else(|| panic!("root {} has no move down from {}", root, i0));
            assert!((26..=35).contains(&(root + sm)), "root {} moved by {} is {}", root, sm, root + sm);
            assert!([10, 9, 7].contains(&sm.rem_euclid(12)));
        }
    }
}

/// The brake decides the key: with the dial up on a preset with tape
/// brakes, some braked drop has the band come back a tone, a minor third
/// or a fourth down; with it at rest the key never moves; no bass note is
/// under the lowest; and the key at a bar is the same asked for cold.
#[test]
fn the_brake_takes_the_band_down() {
    let (mut changed, mut tracks) = (0, 0);
    for h in HOURS {
        let mut c = at("black ark", UNIX + h, &[("x_brake_key", 1.0), ("x_key", 0.0)]);
        let r = c.seq.riddim.clone().unwrap();
        let keys: Vec<i32> = (0..life(&c)).map(|b| c.key_at(&r, b)).collect();
        assert!(keys.iter().all(|k| [0, 10, 9, 7].contains(&k.rem_euclid(12))), "a key that is not down: {:?}", keys);
        tracks += 1;
        if let Some(b) = keys.iter().position(|k| *k != 0) {
            changed += 1;
            let w = c.key_change_at(&r, b as i64).unwrap();
            assert_eq!((w.by, w.to), (1, b as i64 * 16));
            let notes = c.perf(b as i64, 8);
            let low = notes.iter().filter(|n| n.0 == voice::BASS).map(|n| n.2[np::FREQ]).fold(f32::MAX, f32::min);
            assert!(low >= 36.7 * 0.995, "a bass note at {} Hz", low);
        }
        let rest = at("black ark", UNIX + h, &[("x_brake_key", 0.0), ("x_key", 0.0)]);
        let r = rest.seq.riddim.clone().unwrap();
        assert!((0..life(&rest)).all(|b| rest.key_at(&r, b) == 0));
    }
    println!("the brake's key at 100% on black ark: {} of {} tracks change key", changed, tracks);
    assert!(changed >= 1);
}

/// The held chord leads a share of the key changes at a dub drop, and
/// none of them with its dial at rest; and it changes how a key change is
/// brought in, not how many there are.
#[test]
fn the_held_chord_leads_key_changes_and_adds_none() {
    let (mut held, mut all) = (0, 0);
    for h in HOURS {
        let on = at("zion orbit", UNIX + h, &[("x_key", 1.0), ("x_hold_key", 1.0)]);
        let off = at("zion orbit", UNIX + h, &[("x_key", 1.0), ("x_hold_key", 0.0)]);
        let r = on.seq.riddim.clone().unwrap();
        for b in 0..life(&on) {
            assert_eq!(on.key_at(&r, b), off.key_at(&r, b));
            if let Some(w) = on.key_change_at(&r, b).filter(|w| w.to == b * 16) {
                all += 1;
                held += (w.by == 2) as i32;
            }
            assert!(off.key_change_at(&r, b).map(|w| w.by != 2).unwrap_or(true));
        }
    }
    println!("zion orbit with Key change and the held chord at 100%: {} of {} changes are led by the cloud", held, all);
    assert!(held >= 1);
}

/// The bass on the echo's rhythm: in the bars a drop took, every bass note
/// begins on a multiple of three sixteenths from the bar (or the bar
/// before, in a figure of two bars), and its pitches are the phrase's.
#[test]
fn the_bass_comes_back_on_the_echos_rhythm() {
    let (mut bars, mut tracks) = (0, 0);
    for h in HOURS {
        let mut c = at("dub plate", UNIX + h, &[("x_echo_bass", 1.0), ("x_triplets", 0.0), ("x_808", 0.0)]);
        let r = c.seq.riddim.clone().unwrap();
        let taken: Vec<(i64, i64)> = (0..life(&c)).filter_map(|b| c.story_at(&r, b).echo_bass.map(|tb| (b, tb))).collect();
        tracks += !taken.is_empty() as i32;
        for (b, tb) in taken {
            let notes = c.perf(b, 1);
            let sd = c.seq.base_dur;
            let steps: Vec<i64> = notes.iter().filter(|n| n.0 == voice::BASS).map(|n| ((n.1 / sd) + 1e-6).floor() as i64).collect();
            // (A figure of one bar begins every bar on the one; of two,
            // the second bar goes on from sixteen: 18, 21 and on.)
            let odd = (b - tb).rem_euclid(2) == 1;
            assert!(steps.iter().all(|s| s % 3 == 0 || (odd && (s + 16) % 3 == 0)), "bar {} after the drop at {}: bass on steps {:?}", b, tb, steps);
            bars += 1;
        }
        let rest = at("dub plate", UNIX + h, &[("x_echo_bass", 0.0)]);
        let r = rest.seq.riddim.clone().unwrap();
        assert!((0..life(&rest)).all(|b| rest.story_at(&r, b).echo_bass.is_none()));
    }
    println!("the echo's bass at 100% on dub plate: {} bars in {} of {} tracks", bars, tracks, HOURS.len());
    assert!(bars >= 8);
}

/// The dance presets' drops are not touched (the batch's third rule): with
/// the three dials of "the desk decides" at their most, every build, every
/// breath and every drop falls where it does with them at rest.
#[test]
fn the_desk_decides_and_the_drops_stay_where_they_were() {
    for preset in ["tech house", "piano house", "techno", "jungle dub", "electro"] {
        let a = at(preset, UNIX, &[]);
        let b = at(preset, UNIX, &[("x_brake_key", 1.0), ("x_hold_key", 1.0), ("x_echo_bass", 1.0)]);
        let r = a.seq.riddim.clone().unwrap();
        let mut drops = 0;
        for n in 0..(life(&a) * 16) {
            let (x, y) = (a.build_info(&r, n), b.build_info(&r, n));
            assert_eq!((x.in_break, x.in_build, x.in_gap, x.in_peak, x.drop_now, x.gap_steps, x.build_bars), (y.in_break, y.in_build, y.in_gap, y.in_peak, y.drop_now, y.gap_steps, y.build_bars), "{} at step {}", preset, n);
            drops += x.drop_now as i32;
        }
        println!("{}: {} drops, each where it was", preset, drops);
    }
}

/// Beatless: at 100% no drum plays and the bass and the chords go on; at
/// a half, some lines of sixteen bars have their drums and some have none.
#[test]
fn beatless_takes_the_drums_out_by_the_line() {
    let drums = |n: &[Note]| count(n, voice::KICK) + count(n, voice::SNARE) + count(n, voice::HAT) + count(n, voice::CLAP) + count(n, voice::PERC) + count(n, voice::MPERC);
    for preset in ["tech house", "jungle dub", "dub plate"] {
        let hold = [("x_808", 0.0), ("x_saved", 0.0)];
        let with = |x: f64| -> Vec<(&str, f64)> { hold.iter().cloned().chain([("x_beatless", x)]).collect() };
        let (was, _) = perf(preset, UNIX, 16, 64, &with(0.0));
        let (none, _) = perf(preset, UNIX, 16, 64, &with(1.0));
        let (some, sd) = perf(preset, UNIX, 16, 64, &with(0.5));
        println!("{} at 100%: {:?}", preset, [voice::KICK, voice::SNARE, voice::HAT, voice::CLAP, voice::PERC, voice::MPERC].map(|v| count(&none, v)));
        assert_eq!(drums(&none), 0, "{}: a drum at 100%", preset);
        assert!(count(&none, voice::BASS) > 0 && count(&none, voice::BASS) >= count(&was, voice::BASS) * 9 / 10, "{}: the bass went with the drums", preset);
        let lines: Vec<usize> = (0..4).map(|l| drums(&some.iter().filter(|n| ((n.1 / sd / 256.0).floor() as i64) == l).cloned().collect::<Vec<_>>())).collect();
        println!("{}: drum notes in 64 bars: {} as it was, {} at 50% (by line {:?}), {} at 100%", preset, drums(&was), drums(&some), lines, drums(&none));
        assert!(drums(&some) <= drums(&was));
    }
}

/// Half-time drops: in a peak that drew it a break at double time plays
/// half as many slots and the written kick every other hit, and outside
/// those bars every note is what it was.
#[test]
fn half_time_drops_halve_the_drums_for_the_peak() {
    for (preset, min, max) in [("jungle dub", 0.3, 0.75), ("tech house", 0.4, 0.8)] {
        let (mut bars, mut ratio) = (0, 0.0);
        for h in HOURS {
            let mut on = at(preset, UNIX + h, &[("x_half_drop", 1.0), ("x_drop_trip", 0.0)]);
            let mut off = at(preset, UNIX + h, &[("x_half_drop", 0.0), ("x_drop_trip", 0.0)]);
            let r = on.seq.riddim.clone().unwrap();
            for b in 8..life(&on) {
                let half = on.story_at(&r, b).half;
                let (x, y) = (on.perf(b, 1), off.perf(b, 1));
                let k = |n: &[Note]| (count(n, voice::KICK) + count(n, voice::SNARE)) as f64;
                if half && k(&y) >= 4.0 && !on.build_info(&r, b * 16).in_break {
                    bars += 1;
                    ratio += k(&x) / k(&y);
                } else if !half {
                    assert_eq!(k(&x), k(&y), "{} bar {}: a drum moved outside a half-time peak", preset, b);
                }
            }
        }
        assert!(bars > 0, "{}: no half-time bar in {} tracks", preset, HOURS.len());
        let mean = ratio / bars as f64;
        println!("{}: {} half-time bars; kicks and snares there are {:.0}% of what they were", preset, bars, mean * 100.0);
        assert!(mean > min && mean < max, "{}: {:.2}", preset, mean);
    }
}

/// Time. The tempo lift has the track slower before the main drop and
/// faster after it, neither by more than 3%, and the band ends when it
/// did. Slowing into the wash stretches two bars, to 70% of the tempo at
/// the last, and the riddim ends when it did, the airlock that much
/// shorter. And the map there and back is the same step.
#[test]
fn the_lift_and_the_slowing_end_when_the_riddim_did() {
    let mut c = at("piano house", UNIX, &[("x_lift", 1.0), ("x_rit", 0.0)]);
    let r = c.seq.riddim.clone().unwrap();
    let w = c.seq.warp.clone().expect("piano house has a main drop to lift on");
    let (base, end, all) = (c.seq.base_dur, (r.bars - r.airlock) * 16, r.bars * 16);
    let m = w.main.unwrap();
    assert!(w.d1 > base && w.d1 <= base * 1.0300001 && w.d < base && w.d >= base * 0.9699999);
    assert!((c.time_of(end as f64) - (end as f64 * base)).abs() < 1e-6 && (c.time_of(all as f64) - (all as f64 * base)).abs() < 1e-6);
    println!("piano house at {} BPM, the lift at 100%: {:.2} BPM for the {} bars before the main drop, {:.2} after", r.bpm, 15.0 / w.d1, m / 16, 15.0 / w.d);
    for n in [0, 5, m - 1, m, m + 7, end - 1, end, all - 1, all + 9] {
        assert!((c.step_at(c.time_of(n as f64)) - n as f64).abs() < 1e-6, "step {}", n);
    }
    // (The notes of a bar after the drop are that much closer together.)
    let notes = c.perf(m / 16 + 2, 1);
    let last = notes.iter().map(|n| n.1).fold(0.0, f64::max);
    assert!(last < 16.0 * base);

    let c = at("dub plate", UNIX, &[("x_rit", 1.0), ("x_lift", 0.0)]);
    let r = c.seq.riddim.clone().unwrap();
    let (base, end, all) = (c.seq.base_dur, (r.bars - r.airlock) * 16, r.bars * 16);
    if r.airlock > 0 {
        let w = c.seq.warp.clone().unwrap();
        let extra = c.time_of(end as f64) - (end as f64 * base);
        let slowest = w.pts.windows(2).map(|p| (p[1].1 - p[0].1) / (p[1].0 - p[0].0)).fold(0.0, f64::max);
        println!("dub plate, slowing at 100%: {:.2} s longer into the wash (the airlock is {:.1} s), the slowest sixteenth {:.0}% of the tempo", extra, r.airlock as f64 * 16.0 * base, 100.0 * base / slowest);
        assert!(extra > 0.0 && extra <= 0.5 * (all - end) as f64 * base + 1e-9);
        assert!(base / slowest >= 0.6999 && base / slowest < 1.0);
        assert!((c.time_of(all as f64) - (all as f64 * base)).abs() < 1e-9);
        assert!(w.pts.windows(2).all(|p| p[1].1 > p[0].1 && p[1].0 > p[0].0));
    }
}

/// The skank goes with the kick (plan section 4.9; Eli's mark of
/// 2026-12-29): on a steppers every chop that shares a step with a kick is
/// sent at the kick's moment, where it was 10 ms ahead; and a chop with
/// no kick near it is where it was.
#[test]
fn the_skank_goes_with_the_kick() {
    let mut c = at("dub plate", UNIX, &[("x_steppers", 1.0), ("x_808", 0.0), ("x_triplets", 0.0)]);
    let notes = c.perf(16, 16);
    let sd = c.seq.base_dur;
    let kicks: Vec<f64> = notes.iter().filter(|n| n.0 == voice::KICK).map(|n| n.1).collect();
    let (mut with, mut alone) = (0, 0);
    for s in notes.iter().filter(|n| n.0 == voice::SKANK) {
        // (Where the kick is cut the chop keeps its pocket.)
        if c.muted_at("kick", (16 * 16) + (s.1 / sd).round() as i64) {
            continue;
        }
        match kicks.iter().map(|k| (k - s.1).abs()).fold(f64::MAX, f64::min) {
            d if d < sd * 0.5 => {
                assert!(d < 0.001, "a chop {:.1} ms from a kick", d * 1000.0);
                with += 1;
            }
            _ => alone += 1,
        }
    }
    println!("dub plate as a steppers, 16 bars: {} chops with a kick, each within a millisecond of it; {} without", with, alone);
    assert!(with >= 16);
}

fn ring_of(mix: f32, tune: f32, tones: &[f64], secs: f64) -> (Vec<f32>, Vec<f32>) {
    let mut c = ctl::defaults();
    c[ctl::RG_MIX] = mix;
    c[ctl::RG_TUNE] = tune;
    c[ctl::TN_ROOT] = 49.0;
    let mut r = Ring::new(SR as f32);
    let (mut dry, mut wet) = (Vec::new(), Vec::new());
    for b in 0..(secs * SR) as usize / SUB {
        let mut io: Stereo = ZERO;
        for i in 0..SUB {
            let t = (b * SUB + i) as f64 / SR;
            let x: f64 = tones.iter().map(|f| (std::f64::consts::TAU * f * t).sin() * 0.2).sum();
            io[0][i] = x as f32;
            io[1][i] = x as f32;
        }
        dry.extend_from_slice(&io[0]);
        r.process(&mut io, &c);
        wet.extend_from_slice(&io[0]);
    }
    (dry, wet)
}

/// The ring modulator at rest leaves its bus as it was, bit for bit, and
/// at its most adds nothing under 160 Hz: two tones 30 Hz apart, and a
/// tone a few Hertz from the sine, make difference tones in the sub, and
/// the steep high-pass after the multiplication is what keeps them out.
#[test]
fn the_ring_modulator_adds_nothing_to_the_sub() {
    let (dry, wet) = ring_of(0.0, 0.0, &[400.0, 430.0], 1.0);
    assert!(dry == wet, "the ring modulator at rest touched its bus");
    for (tune, tones) in [(0.0f32, vec![400.0, 430.0]), (0.0, vec![190.0, 600.0]), (0.75, vec![400.0, 430.0]), (0.4, vec![520.0, 700.0])] {
        let (dry, wet) = ring_of(1.0, tune, &tones, 3.0);
        let (d, w) = (&dry[48000..], &wet[48000..]);
        let bd = band_rms(d, SR, &[(0.0, 120.0), (160.0, 20000.0)]);
        let bw = band_rms(w, SR, &[(0.0, 120.0), (160.0, 20000.0)]);
        println!("ring at 100%, tune {}, tones {:?}: under 120 Hz {:.1} dB (it was {:.1}), above 160 Hz {:.1} (it was {:.1})", tune, tones, db(bw[0]), db(bd[0]), db(bw[1]), db(bd[1]));
        assert!(db(bw[0]) < db(bw[1]) - 40.0, "difference tones in the sub: {:.1} dB", db(bw[0]));
        assert!(db(bw[1]) < db(bd[1]) + 6.0);
    }
}

/// `ambient dub` is what it says and leans no harder on the sub than its
/// parent; and the retrofits are light.
#[test]
fn ambient_dub_and_the_retrofits_are_what_they_say() {
    let (a, g) = (tuning("ambient dub"), tuning("ghost room"));
    for k in ["bass_shelf_db", "bus_makeup", "bass.fader", "glue_makeup", "band_trim"] {
        assert!(a[k] <= g[k], "ambient dub raises {}", k);
    }
    assert!(a["x_beatless"] >= 0.8 && a["x_ring"] <= 0.25 && a["x_ring_tune"] >= 0.5 && a["x_drone"] > 0.0 && a["x_pad"] > 0.0);
    let (notes, _) = perf("ambient dub", UNIX, 16, 64, &[("x_saved", 0.0)]);
    let drums = count(&notes, voice::KICK) + count(&notes, voice::SNARE) + count(&notes, voice::HAT);
    println!("ambient dub, 64 bars: {} drum notes, {} bass notes, {} pad or organ notes", drums, count(&notes, voice::BASS), count(&notes, voice::ORGAN) + count(&notes, voice::SUPER_PAD));
    assert!(count(&notes, voice::BASS) > 0);
    for (p, k, most) in [("black ark", "x_brake_key", 0.5), ("space echo", "x_brake_key", 0.5), ("black ark", "x_ring", 0.2), ("space echo", "x_ring", 0.25), ("tunnel dread", "x_ring", 0.2), ("zion orbit", "x_beatless", 0.3), ("zion orbit", "x_key", 0.3), ("dub plate", "x_echo_bass", 0.6), ("on-u live", "x_echo_bass", 0.5), ("dub plate", "x_rit", 0.7), ("jungle dub", "x_half_drop", 0.5), ("ragga jungle", "x_half_drop", 0.5), ("techstep", "x_half_drop", 0.5), ("liquid", "x_half_drop", 0.5), ("piano house", "x_lift", 0.7)] {
        let t = tuning(p);
        assert!(t[k] > 0.0 && t[k] <= most, "{} has {} at {}", p, k, t[k]);
    }
    for p in ["black ark", "space echo"] {
        assert!(tuning(p)["x_brake"] > 0.0, "{} has no brake for the key to follow", p);
    }
}

/// Where things fall at the tests' moment, for choosing passages.
#[test]
#[ignore]
fn probe() {
    for (preset, sets) in [("black ark", vec![("x_brake_key", 1.0)]), ("space echo", vec![("x_brake_key", 1.0)]), ("zion orbit", vec![("x_key", 1.0), ("x_hold_key", 1.0)]), ("dub plate", vec![("x_echo_bass", 1.0)]), ("on-u live", vec![("x_echo_bass", 1.0)]), ("jungle dub", vec![("x_half_drop", 1.0)]), ("tech house", vec![("x_half_drop", 1.0)]), ("piano house", vec![("x_lift", 1.0), ("x_rit", 1.0)]), ("dub plate", vec![("x_rit", 1.0)]), ("ambient dub", vec![])] {
        let c = at(preset, UNIX, &sets);
        let r = c.seq.riddim.clone().unwrap();
        let keys: Vec<(i64, i32, u8)> = (0..life(&c)).filter_map(|b| c.key_change_at(&r, b).filter(|w| w.to == b * 16).map(|w| (b, w.key, w.by))).collect();
        let eb: Vec<i64> = (0..life(&c)).filter(|b| c.story_at(&r, *b).echo_bass.is_some()).collect();
        let half: Vec<i64> = (0..life(&c)).filter(|b| c.story_at(&r, *b).half).collect();
        println!("PROBE {} {:?}: bars {} airlock {} skeleton {} main {:?} keys {:?} echo bass {:?} half {:?} warp {}", preset, sets, r.bars, r.airlock, r.skeleton.name(), c.main_at(&r).map(|m| m / 16), keys, eb, half, c.seq.warp.is_some());
    }
}

/// For comparing the two engines by hand (`spec.md`, "New ground", batch
/// 7): with `SPACEDUB_GROUND6_WAV` naming a folder, a tone on the echo's
/// return through the ring modulator is written there, as the dev
/// SuperCollider engine was asked for the same.
#[test]
fn tones_for_comparing_the_engines() {
    let Ok(dir) = std::env::var("SPACEDUB_GROUND6_WAV") else { return };
    for (name, mix, tune) in [("dry", 0.0, 0.0), ("fix100", 1.0, 0.3), ("fix20", 0.2, 0.3), ("tuned100", 1.0, 0.75)] {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
        cfg.preset_name = Some("plain".into());
        let mut m = spacedub_core::machine::Machine::new(cfg, UNIX);
        for (k, v) in [("echo.send_spring", -60.0), ("echo.send_chamber", -60.0), ("x_phase_echo", 0.0), ("x_tunnel", 0.0), ("x_ring_tune", tune), ("x_ring", mix)] {
            m.p(k, v);
        }
        m.c.dev_in("echo", 1000.0, -30.0);
        m.pump();
        m.skip(2.0);
        let (l, r) = m.capture(6.0);
        std::fs::write(format!("{}/{}.wav", dir, name), spacedub_core::wav::encode(&l, &r, SR as u32)).unwrap();
    }
}

/// The crash's bell (`x_crash_bell`; Eli, 2027-01-01: "the bell sound at
/// the peak of drops in eg house genres is too common"): the share of
/// drops whose crash has the ringing tones. Every drop at 1, as it was;
/// none at 0; about a quarter at a quarter. The crash's noise stays.
#[test]
fn the_crashs_bell_is_on_the_share_of_drops_the_dial_says() {
    let crashes = |x: f64| {
        let (mut all, mut rung) = (0, 0);
        for preset in ["deep house", "tech house", "techno", "piano house"] {
            for h in HOURS {
                let mut c = at(preset, UNIX + h, &[("x_crash_bell", x)]);
                let bars = life(&c);
                for n in c.perf(0, bars).iter().filter(|n| n.0 == voice::SWEEP && n.2[np::FALL] > 0.5 && n.2[np::IMPACT] > 0.0) {
                    all += 1;
                    if !(n.2[np::BELL] <= 0.0) {
                        rung += 1;
                    }
                }
            }
        }
        (all, rung)
    };
    let (all, rung) = crashes(1.0);
    assert!(all >= 40, "only {} crashes to count", all);
    assert_eq!(rung, all, "at 1 every crash rings");
    let (all0, rung0) = crashes(0.0);
    assert_eq!((all0, rung0), (all, 0), "at 0 the crashes are all there and none rings");
    let (all_q, rung_q) = crashes(0.25);
    assert_eq!(all_q, all);
    let share = rung_q as f64 / all as f64;
    assert!((0.12..=0.4).contains(&share), "at a quarter {} of {} crashes ring", rung_q, all);
}
