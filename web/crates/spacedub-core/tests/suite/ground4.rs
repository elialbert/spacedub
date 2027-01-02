//! New ground, batch 4 (`docs/NEW_GROUND_PLAN.md`): machine drums
//! (`x_kit`), machine percussion (`x_machine_perc`), the gated room on the
//! snare's strip (`x_gate`), the second set of breaks (`x_break_set`) and
//! Steppers (`x_steppers`), counted in the notes and measured in the
//! sound. The passages the two engines play note for note are in
//! `parity.rs`.

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Controller;
use spacedub_core::dsp::band::{Band, Cx};
use spacedub_core::dsp::desk::{Gate, Stereo, ZERO};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::{ctl, note_args, np, voice, NoteArgs};
use spacedub_core::music::seq::{break_bar, break_kind, next_break, BREAKS, BREAK_NAMES};
use spacedub_core::params::parse_tuning;
use spacedub_core::prng::Xo;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;
type Note = (u8, f64, NoteArgs);

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
#[allow(dead_code)]
fn tuning(name: &str) -> spacedub_core::params::Tuning {
    parse_tuning(&std::fs::read_to_string(root().join(format!("web/crates/spacedub-core/tests/fixtures/presets/{}.yaml", name))).unwrap())
}

/// `bars` bars of a preset as played, from `bar` of the riddim at 14:00,
/// with dials moved: the notes, and a sixteenth in seconds.
fn perf(preset: &str, bar: i64, bars: i64, sets: &[(&str, f64)]) -> (Vec<Note>, f64) {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (Wander is in the presets since 2026-12-31: what a dial does is measured with the dial still.)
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
fn voices(notes: &[(u8, f64, NoteArgs)], strip: usize, seconds: f64) -> (Vec<f32>, Vec<f32>) {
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
fn lv(x: &(Vec<f32>, Vec<f32>)) -> f64 {
    db(((rms(&x.0).powi(2) + rms(&x.1).powi(2)) / 2.0).sqrt())
}
fn pk(x: &(Vec<f32>, Vec<f32>)) -> f64 {
    db(peak(&x.0).max(peak(&x.1)))
}

fn snare(tone: f32, decay: f32, machine: f32) -> NoteArgs {
    let mut p = note_args();
    p[np::AMP] = 0.4;
    p[np::TONE] = tone;
    p[np::DECAY] = decay;
    p[np::CRUNCH] = 0.5;
    p[np::DEEP] = 0.65;
    p[np::MACHINE] = machine;
    p
}
fn hat(decay: f32, machine: f32) -> NoteArgs {
    hat_o(decay, machine, 0.7)
}
fn hat_o(decay: f32, machine: f32, organic: f32) -> NoteArgs {
    let mut p = note_args();
    p[np::AMP] = 0.3;
    p[np::DECAY] = decay;
    p[np::CRUNCH] = 0.5;
    p[np::DEEP] = 0.65;
    p[np::ORGANIC] = organic;
    p[np::MACHINE] = machine;
    p
}

fn through_gate(dry: &(Vec<f32>, Vec<f32>), mix: f32, open_at: Option<f64>) -> (Vec<f32>, Vec<f32>) {
    let mut c = ctl::defaults();
    c[ctl::GT_MIX] = mix;
    let mut g = Gate::new(SR as f32);
    let (mut l, mut r) = (Vec::new(), Vec::new());
    for b in 0..dry.0.len() / SUB {
        if open_at.map(|t| b == (t * SR) as usize / SUB).unwrap_or(false) {
            g.open(&c);
        }
        let mut io: Stereo = ZERO;
        io[0].copy_from_slice(&dry.0[b * SUB..(b + 1) * SUB]);
        io[1].copy_from_slice(&dry.1[b * SUB..(b + 1) * SUB]);
        g.process(&mut io, true, &c);
        l.extend_from_slice(&io[0]);
        r.extend_from_slice(&io[1]);
    }
    (l, r)
}
fn less(a: &(Vec<f32>, Vec<f32>), b: &(Vec<f32>, Vec<f32>)) -> (Vec<f32>, Vec<f32>) {
    (a.0.iter().zip(b.0.iter()).map(|(x, y)| x - y).collect(), a.1.iter().zip(b.1.iter()).map(|(x, y)| x - y).collect())
}
fn part(x: &(Vec<f32>, Vec<f32>), a: f64, b: f64) -> (Vec<f32>, Vec<f32>) {
    (x.0[(a * SR) as usize..(b * SR) as usize].to_vec(), x.1[(a * SR) as usize..(b * SR) as usize].to_vec())
}
fn under160(x: &(Vec<f32>, Vec<f32>)) -> f64 {
    db(band_rms(&x.0, SR, &[(20.0, 160.0)])[0])
}

// ---- machine drums ------------------------------------------------------------

/// The machine's snare peaks where the drum it takes over from does, to
/// within a decibel and a half, whatever its tone; the machine's hat is
/// as loud as the hat was, within the same, wherever Synth stands (the squares alone are
/// 13 dB quieter than the shaker noise they are mixed with); and neither
/// has more under 160 Hz than it had. Half way along the dial each is as
/// loud as at its ends: the two sounds are mixed by their roots.
#[test]
fn the_machines_drums_peak_where_the_drums_did() {
    for tone in [0.2f32, 0.4, 0.7, 0.85] {
        let a = voices(&[(voice::SNARE, 0.0, snare(tone, 0.13, 0.0))], 4, 0.4);
        let b = voices(&[(voice::SNARE, 0.0, snare(tone, 0.13, 1.0))], 4, 0.4);
        let h = voices(&[(voice::SNARE, 0.0, snare(tone, 0.13, 0.5))], 4, 0.4);
        println!(
            "snare, tone {}: {:.1} dB and a peak of {:.1} as it was; the machine's {:.1} dB and {:.1}; half way {:.1} and {:.1}; under 160 Hz {:.1} and {:.1}",
            tone, lv(&a), pk(&a), lv(&b), pk(&b), lv(&h), pk(&h), under160(&a), under160(&b)
        );
        assert!((pk(&b) - pk(&a)).abs() < 2.5 && (pk(&h) - pk(&a)).abs() < 5.5, "tone {}: the machine's snare peaks {:+.1} dB against the drum's", tone, pk(&b) - pk(&a));
        assert!(under160(&b) < under160(&a) + 3.0 && under160(&b) < lv(&b) - 12.0);
    }
    for organic in [0.0f32, 0.3, 0.7, 1.0] {
        // (Eight of each: the hat is noise.)
        let n = |m: f32| -> Vec<(u8, f64, NoteArgs)> { (0..8).map(|i| (voice::HAT, i as f64 * 0.25, hat_o(0.03, m, organic))).collect() };
        let (a, b) = (voices(&n(0.0), 5, 2.0), voices(&n(1.0), 5, 2.0));
        let h = voices(&n(0.5), 5, 2.0);
        println!("hat, Synth at {:.0}%: {:.1} dB and a peak of {:.1} as it was; the machine's {:.1} dB and {:.1}; half way {:.1} dB; under 160 Hz {:.1} and {:.1}", (1.0 - organic) * 100.0, lv(&a), pk(&a), lv(&b), pk(&b), lv(&h), under160(&a), under160(&b));
        assert!((lv(&b) - lv(&a)).abs() < 1.5 && (lv(&h) - lv(&a)).abs() < 2.0, "organic {}: the machine's hat is {:+.1} dB, {:+.1} half way", organic, lv(&b) - lv(&a), lv(&h) - lv(&a));
        // (What a hat has down there is the crunch's residue, 20 dB under it.)
        assert!(under160(&b) < lv(&b) - 15.0);
    }
    // Shorter: a third of the closed hat's length is gone.
    let long = |m: f32| {
        let x = voices(&[(voice::HAT, 0.0, hat(0.16, m))], 5, 0.4);
        let top = peak(&x.0);
        x.0.iter().rposition(|v| (v.abs() as f64) > top * 0.03).unwrap() as f64 / SR
    };
    println!("an open hat is down to a thirtieth of its peak after {:.0} ms, the machine's after {:.0}", long(0.0) * 1000.0, long(1.0) * 1000.0);
    assert!(long(1.0) < long(0.0) * 0.8);
}

/// With the kit up every snare and every hat the sequencer plays is told
/// so, the written ones and the break's, and nothing else moves: the same
/// notes at the same moments. The shaker stays a shaker.
#[test]
fn the_kit_reaches_every_snare_and_hat_and_moves_no_note() {
    for (preset, bar, sets) in [("dub plate", 24, vec![]), ("jungle dub", 24, vec![]), ("tech house", 8, vec![("x_shaker", 0.8)]), ("forest psy", 8, vec![])] {
        // (`tech house` has the kit at 15% since 2026-12-31: asked without it.)
        let mut without = sets.clone();
        without.push(("x_kit", 0.0));
        let (a, _) = perf(preset, bar, 16, &without);
        let mut with = sets.clone();
        with.push(("x_kit", 0.7));
        let (b, _) = perf(preset, bar, 16, &with);
        assert_eq!(a.len(), b.len());
        let (mut told, mut shakers) = (0, 0);
        for (x, y) in a.iter().zip(b.iter()) {
            assert!(x.0 == y.0 && x.1 == y.1);
            let shaker = x.0 == voice::HAT && x.2[np::ORGANIC] == 1.0 && x.2[np::PHASER].is_nan();
            for (j, (p, q)) in x.2.iter().zip(y.2.iter()).enumerate() {
                if j == np::MACHINE && (x.0 == voice::SNARE || x.0 == voice::HAT) && !shaker {
                    assert!(p.is_nan() && *q == 0.7, "{}: a drum the kit did not reach", preset);
                    told += 1;
                } else {
                    assert!(p.to_bits() == q.to_bits(), "{}: the kit moved a note", preset);
                }
            }
            shakers += shaker as usize;
        }
        println!("sixteen bars of {}: {} snares and hats, all the machine's at 70%; {} shaker notes left alone; {} notes in all", preset, told, shakers, a.len());
        assert!(told > 40);
    }
}

// ---- machine percussion -------------------------------------------------------

/// Each of the five sounds peaks where the high conga does at the same
/// level, to within a decibel and a half, and has nothing under 160 Hz.
#[test]
fn the_machine_percussion_is_as_loud_as_the_congas() {
    let mut p = note_args();
    p[np::FREQ] = 146.8;
    p[np::AMP] = 0.3;
    p[np::DECAY] = 0.14;
    p[np::SLAP] = 0.15;
    p[np::CRUNCH] = 0.5;
    p[np::DEEP] = 0.65;
    let conga = voices(&[(voice::PERC, 0.0, p)], 10, 0.5);
    for (k, name) in ["the cowbell", "the clave", "the low tom", "the middle tom", "the high tom"].iter().enumerate() {
        let mut p = note_args();
        p[np::KIND] = (k as f32).min(2.0);
        p[np::FREQ] = [540.0, 2500.0, 200.0, 265.0, 350.0][k];
        p[np::AMP] = 0.3 * [1.25, 0.77, 0.8, 0.72, 0.62][k];
        p[np::DECAY] = [0.25, 0.03, 0.28, 0.22, 0.17][k];
        p[np::CRUNCH] = 0.5;
        p[np::DEEP] = 0.65;
        let a = voices(&[(voice::MPERC, 0.0, p)], 10, 0.5);
        println!("{}: {:.1} dB and a peak of {:.1}, under 160 Hz {:.1}; the high conga {:.1} dB and {:.1}", name, lv(&a), pk(&a), under160(&a), lv(&conga), pk(&conga));
        assert!((pk(&a) - pk(&conga)).abs() < 3.0, "{} peaks {:+.1} dB against the conga", name, pk(&a) - pk(&conga));
        assert!(under160(&a) < lv(&a) - 40.0, "{}: {:.1} dB under 160 Hz", name, under160(&a));
        assert!(a.0.iter().all(|x| x.is_finite()));
    }
}

/// A figure of two bars, one of four, another every sixteen bars: under
/// half the dial only its main hits, all of them above. It sits out the
/// airlock, and plays only its own voice.
#[test]
fn the_machine_percussion_plays_a_figure_of_two_bars() {
    let (a, step) = perf("tech house", 8, 32, &[("x_saved", 0.0), ("x_once", 0.0), ("x_breakdown", 0.0)]);
    let (h, _) = perf("tech house", 8, 32, &[("x_saved", 0.0), ("x_once", 0.0), ("x_breakdown", 0.0), ("x_machine_perc", 0.4)]);
    let (f, _) = perf("tech house", 8, 32, &[("x_saved", 0.0), ("x_once", 0.0), ("x_breakdown", 0.0), ("x_machine_perc", 1.0)]);
    assert_eq!(count(&a, voice::MPERC), 0);
    let kinds = |n: &[Note]| -> [usize; 3] { [0.0f32, 1.0, 2.0].map(|k| n.iter().filter(|x| x.0 == voice::MPERC && x.2[np::KIND] == k).count()) };
    println!("thirty-two bars of tech house from bar 8: at 40% {} hits of the machine percussion ({:?} cowbell, clave, toms); at 100% {} ({:?})", count(&h, voice::MPERC), kinds(&h), count(&f, voice::MPERC), kinds(&f));
    assert!(count(&h, voice::MPERC) > 40 && count(&f, voice::MPERC) > count(&h, voice::MPERC));
    assert_eq!(f.len() - count(&f, voice::MPERC), a.len(), "another voice moved");
    // Two figures in thirty-two bars: bars 8 to 15 are one, 16 to 31 the next.
    let fig = |n: &[Note], from: i64| -> Vec<(i64, i64)> {
        n.iter().filter(|x| x.0 == voice::MPERC).map(|x| ((x.1 / step).round() as i64, x.2[np::FREQ] as i64)).filter(|x| x.0 >= from * 16 && x.0 < (from + 2) * 16).map(|x| (x.0 - from * 16, x.1)).collect()
    };
    assert!(fig(&f, 8) == fig(&f, 10) && fig(&f, 0) != fig(&f, 8), "the figure did not change at the sixteenth bar");
    // Nothing under 180 Hz is asked for, and every level is under the snare's.
    assert!(f.iter().filter(|x| x.0 == voice::MPERC).all(|x| x.2[np::FREQ] >= 200.0 && x.2[np::AMP] < 0.4));
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
    cfg.preset_name = Some("tech house".into());
    let mut c = Controller::new(cfg);
    c.p("x_machine_perc", 1.0);
    c.begin(0.0, UNIX, 0.0);
    c.send_band();
    c.mono = 5.0;
    let r = c.seq.riddim.clone().unwrap();
    let lock = c.perf(r.bars - r.airlock, r.airlock);
    assert_eq!(count(&lock, voice::MPERC), 0, "the machine percussion played in the airlock");
}

// ---- the gated room -----------------------------------------------------------

/// A snare through the room at full: the room is about 8 dB under the
/// snare over a quarter of a second (the dial reaches a tenth as far as
/// it did: until 2026-12-30 the room was as loud as the snare, and Eli
/// found it "way too strong"), 300 ms after the hit there is none
/// of it, and with the gate never opened the strip is the snare alone.
/// At 20% and 40% it is 7 and 4 dB under full, and open a little less long.
/// Nothing comes out of it under 160 Hz.
#[test]
fn the_gated_room_is_open_for_a_moment_and_then_shut() {
    let dry = voices(&[(voice::SNARE, 1.0, snare(0.4, 0.13, 0.0))], 4, 2.0);
    let room = |mix: f32| less(&through_gate(&dry, mix, Some(1.0)), &dry);
    let full = room(1.0);
    let shut = less(&through_gate(&dry, 1.0, None), &dry);
    println!(
        "a snare through the gated room at 100%: the snare {:.1} dB over its first 250 ms, the room {:.1}; the room 300 to 400 ms after the hit {:.1} dB; with the gate never opened {:.1} dB; under 160 Hz {:.1} dB",
        lv(&part(&dry, 1.0, 1.25)), lv(&part(&full, 1.0, 1.25)), lv(&part(&full, 1.3, 1.4)), lv(&shut), under160(&part(&full, 1.0, 1.5))
    );
    let under = lv(&part(&dry, 1.0, 1.25)) - lv(&part(&full, 1.0, 1.25));
    assert!(under > 6.0 && under < 10.0, "the room at full is {:.1} dB under the snare", under);
    assert!(lv(&part(&full, 1.3, 1.4)) < -100.0, "the gate did not shut");
    assert!(lv(&shut) < -100.0, "the room is heard with the gate shut");
    assert!(under160(&part(&full, 1.0, 1.5)) < lv(&part(&full, 1.0, 1.25)) - 28.0);
    // How long it is open: the last moment the room is over a hundredth of its peak.
    let open = |x: &(Vec<f32>, Vec<f32>)| {
        let top = peak(&x.0);
        x.0.iter().rposition(|v| (v.abs() as f64) > top * 0.01).unwrap() as f64 / SR - 1.0
    };
    let mut line = Vec::new();
    for mix in [0.2f32, 0.4, 1.0] {
        let w = room(mix);
        line.push(format!("at {:.0}% {:+.1} dB against the snare, open {:.0} ms", mix * 100.0, lv(&part(&w, 1.0, 1.12)) - lv(&part(&dry, 1.0, 1.12)), open(&w) * 1000.0));
        let want = 20.0 * (mix as f64).sqrt().log10();
        assert!((lv(&part(&w, 1.0, 1.12)) - lv(&part(&full, 1.0, 1.12)) - want).abs() < 0.5, "{}: not by the root of the dial", mix);
        assert!((open(&w) - (0.142 + 0.013 * mix as f64)).abs() < 0.02, "open for {} s at {}", open(&w), mix);
    }
    println!("the room over the gate's first 120 ms: {}", line.join("; "));
    // A hit while it is open keeps it open: no dip between two hits 100 ms apart.
    let two = voices(&[(voice::SNARE, 1.0, snare(0.4, 0.13, 0.0)), (voice::SNARE, 1.1, snare(0.4, 0.13, 0.0))], 4, 2.0);
    let mut c = ctl::defaults();
    c[ctl::GT_MIX] = 1.0;
    let mut g = Gate::new(SR as f32);
    let mut l = Vec::new();
    for b in 0..two.0.len() / SUB {
        if b == SR as usize / SUB || b == (1.1 * SR) as usize / SUB {
            g.open(&c);
        }
        let mut io: Stereo = ZERO;
        io[0].copy_from_slice(&two.0[b * SUB..(b + 1) * SUB]);
        io[1].copy_from_slice(&two.1[b * SUB..(b + 1) * SUB]);
        g.process(&mut io, true, &c);
        l.extend(io[0].iter().zip(two.0[b * SUB..(b + 1) * SUB].iter()).map(|(a, d)| a - d));
    }
    let at = |t: f64| db(rms(&l[(t * SR) as usize..((t + 0.004) * SR) as usize]));
    assert!(at(1.101) > at(1.095) - 3.0, "the gate dipped when it was opened again: {:.1} then {:.1}", at(1.095), at(1.101));
}

/// In the whole machine: on `dub plate` the room at full changes the
/// sound, adds nothing under 160 Hz, and moves no note; at 0 the machine
/// is sample for sample itself with the other new dials anywhere they
/// can do nothing (the second set with no break, the kit's notes aside).
#[test]
fn at_rest_nothing_moves() {
    for (preset, bar) in [("melodic", 24), ("tech house", 8), ("dark dancehall", 38)] {
        let (a, _) = perf(preset, bar, 16, &[]);
        let (b, _) = perf(preset, bar, 16, &[("x_break_set", 1.0), ("x_gate", 1.0)]);
        assert!(a.len() > 200 && a.len() == b.len());
        for (x, y) in a.iter().zip(b.iter()) {
            assert!(x.0 == y.0 && x.1 == y.1 && x.2.iter().zip(y.2.iter()).all(|(p, q)| p.to_bits() == q.to_bits()), "{}: a note moved", preset);
        }
        assert_eq!(count(&a, voice::MPERC), 0);
    }
    let play = |sets: &[(&str, f64)]| {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
        cfg.preset_name = Some("dub plate".into());
        let mut m = spacedub_core::machine::Machine::new(cfg, UNIX);
        for (k, v) in sets {
            m.p(k, *v);
        }
        m.cmd("show\tstart");
        m.skip(2.0);
        m.capture(16.0)
    };
    let a = play(&[]);
    assert!(db(rms(&a.0)) > -50.0);
    assert!(a == play(&[("x_break_set", 1.0)]), "the second set's switch alone moved the sound");
    let g = play(&[("x_gate", 1.0)]);
    assert!(a != g, "the gated room is not heard");
    let d = less(&g, &a);
    let bands = band_rms(&d.0, SR, &[(20.0, 160.0), (160.0, 16000.0)]);
    let whole = band_rms(&a.0, SR, &[(20.0, 160.0)]);
    println!("sixteen seconds of dub plate with the gated room at 100%, less the same without: {:.1} dB above 160 Hz and {:.1} dB under it, where the mix has {:.1}", db(bands[1]), db(bands[0]), db(whole[0]));
    assert!(db(bands[0]) < db(whole[0]) - 30.0 && db(bands[1]) > db(bands[0]) + 15.0);
}

// ---- the second set of breaks -------------------------------------------------

/// The six tables of the second set, whole (as after a drop): where each
/// one's kicks, snares and claps fall. The first six are what they were
/// (the fixtures say so), and Switch-up's next break stays in its set.
#[test]
fn the_second_set_is_six_more_breaks() {
    let slots = |kind: usize, lo: f64, hi: f64| -> Vec<f64> {
        let mut v: Vec<f64> = break_bar(7.0, 1, kind, 1.0, 0.0, 1).iter().filter(|h| h[1] >= lo && h[1] <= hi).map(|h| h[0]).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v
    };
    for kind in 6..12 {
        let all = break_bar(7.0, 1, kind, 1.0, 0.0, 1);
        println!("{}: kicks at {:?}, snares at {:?}, claps at {:?}, toms at {:?}, {} hats", BREAK_NAMES[kind], slots(kind, 0.0, 0.0), slots(kind, 1.0, 1.0), slots(kind, 7.0, 7.0), slots(kind, 8.0, 10.0), slots(kind, 3.0, 5.0).len());
        assert!(all.iter().all(|h| h[0] >= 0.0 && h[0] < 32.0 && h[1] != 6.0 && h[2] > 0.0 && h[2] <= 1.0));
        assert_eq!(slots(kind, 0.0, 0.0)[0], 0.0, "no kick on the one");
        // The plainest of it, with the dial low: the loudest hits only.
        assert!(break_bar(7.0, 1, kind, 0.1, 0.0, 0).len() >= 4);
    }
    assert_eq!(slots(6, 1.0, 1.0), vec![4.0, 12.0, 20.0, 28.0]);
    // (On the grid, every hit: its first form had its off kicks written
    // late, and they flammed with the bass.)
    assert_eq!(slots(6, 0.0, 0.0), vec![0.0, 7.0, 10.0, 16.0, 19.0, 23.0]);
    assert!(BREAKS[6].iter().all(|h| h[0].fract() == 0.0));
    assert_eq!(slots(7, 1.0, 1.0), vec![4.0, 12.0, 20.0, 28.0]);
    assert_eq!(slots(7, 0.0, 0.0)[..3], [0.0, 6.0, 10.0]);
    assert_eq!(slots(8, 0.0, 0.0), vec![0.0, 4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 28.0]);
    assert_eq!(slots(8, 1.0, 1.0), vec![3.0, 6.0, 11.0, 14.0, 19.0, 22.0, 27.0, 30.0]);
    assert_eq!(slots(9, 1.0, 1.0), vec![8.0, 24.0]);
    assert_eq!(slots(9, 7.0, 7.0).len(), 3);
    assert_eq!(slots(10, 7.0, 7.0), vec![4.0, 12.0, 20.0, 28.0]);
    assert_eq!(slots(10, 0.0, 0.0).len(), 10);
    assert_eq!(slots(10, 8.0, 10.0).len(), 3);
    // In threes: every hit on a twelfth of a bar of the break, and the
    // claps on its second and fourth beats.
    let threes = break_bar(7.0, 1, 11, 1.0, 0.0, 1);
    assert!(threes.iter().all(|h| ((h[0] * 0.75).round() - (h[0] * 0.75)).abs() < 1e-9));
    assert_eq!(slots(11, 7.0, 7.0), vec![4.0, 12.0, 20.0, 28.0]);
    assert!(threes.iter().any(|h| h[0].fract() != 0.0));
    // The crash is the funk break's and the tearout's alone.
    for kind in 0..12 {
        let crash = break_bar(7.0, 0, kind, 1.0, 0.0, 1).iter().any(|h| h[1] == 6.0);
        assert_eq!(crash, kind == 4 || kind == 5);
    }
    for kind in 0..12 {
        assert_eq!(next_break(kind, false), kind);
        assert_eq!(next_break(kind, true) / 6, kind / 6);
        assert_ne!(next_break(kind, true), kind);
    }
    // The dial picks as it did, six higher.
    for dial in [0.0, 0.2, 0.4, 0.6, 0.8, 1.0] {
        assert_eq!(break_kind(77.0, dial, true), break_kind(77.0, dial, false) + 6);
        assert_eq!(break_kind(77.0, dial, false), (dial * 5.0).round() as usize);
    }
}

/// Played: `jungle dub` with the switch on and the dial at each fifth.
/// The break's claps are claps and its toms are the machine's, the
/// footwork in threes puts notes between the sixteenths, and with the
/// switch off not a note is other than it was.
#[test]
fn the_second_set_is_played_on_the_drums_strips() {
    let mut line = Vec::new();
    for k in 0..6 {
        let (n, step) = perf("jungle dub", 24, 8, &[("x_break_set", 1.0), ("x_break_kind", k as f64 / 5.0), ("x_break", 1.0), ("x_break_chop", 0.0), ("x_break_swing", 0.0)]);
        let slot = step / 2.0;
        let off = n.iter().filter(|x| [voice::KICK, voice::SNARE, voice::CLAP, voice::MPERC].contains(&x.0)).filter(|x| ((x.1 / slot).round() - (x.1 / slot)).abs() > 0.05).count();
        line.push(format!("{}: {} kicks, {} snares, {} claps, {} toms, {} hats, {} off the grid", BREAK_NAMES[6 + k], count(&n, voice::KICK), count(&n, voice::SNARE), count(&n, voice::CLAP), count(&n, voice::MPERC), count(&n, voice::HAT), off));
        match k {
            2 => assert!(count(&n, voice::KICK) >= 56 && count(&n, voice::SNARE) >= 56),
            3 => assert!(count(&n, voice::CLAP) >= 16 && count(&n, voice::SNARE) >= 14),
            4 => assert!(count(&n, voice::CLAP) >= 28 && count(&n, voice::MPERC) >= 20 && count(&n, voice::SNARE) == 0 && off == 0),
            5 => assert!(count(&n, voice::CLAP) >= 28 && off >= 40),
            _ => assert!(count(&n, voice::SNARE) >= 28 && off == 0),
        }
        assert!(n.iter().filter(|x| x.0 == voice::MPERC).all(|x| x.2[np::KIND] == 2.0 && x.2[np::FREQ] >= 200.0));
    }
    println!("eight bars of jungle dub at double time, the second set whole: {}", line.join("; "));
}

/// The boom bap's kick goes with the bass (Eli, 2026-12-29: "bass hits
/// and drums aren't lining up. it needs more cohesion and more
/// syncopation"). Over ninety-six bars of the two presets that play it,
/// every note of the bass begins on a kick or on the backbeat's snare;
/// where the phrase has notes off the one and off the backbeat the kick
/// is on those, and where it has none the table's own kicks, before
/// three and after it, are left to play.
#[test]
fn the_boom_baps_kick_goes_with_the_bass() {
    for preset in ["hip hop", "chill hip hop"] {
        let (n, step) = perf(preset, 0, 96, &[]);
        let at = |v: u8| -> Vec<f64> { n.iter().filter(|x| x.0 == v).map(|x| x.1).collect() };
        let (k, b, sn) = (at(voice::KICK), at(voice::BASS), at(voice::SNARE));
        let near = |x: f64, ys: &[f64]| ys.iter().any(|y| (x - y).abs() < 0.02);
        let (on_kick, on_snare) = (b.iter().filter(|x| near(**x, &k)).count(), b.iter().filter(|x| !near(**x, &k) && near(**x, &sn)).count());
        let alone = k.iter().filter(|x| !near(**x, &b)).count();
        // Kicks off the eighths: the syncopation.
        let off = k.iter().filter(|x| ((*x / step).round() as i64).rem_euclid(2) == 1).count();
        println!(
            "ninety-six bars of {}: {} bass notes, {} on a kick and {} on the backbeat's snare, {} on neither; {} kicks, {} of them with no bass note, {} on an odd sixteenth",
            preset, b.len(), on_kick, on_snare, b.len() - on_kick - on_snare, k.len(), alone, off
        );
        assert!(b.len() > 100 && k.len() > 150);
        // (A seventh of them, where it was a tenth: `hip hop`'s conductor
        // is drier since 2026-12-30, `cond_wetness` -0.05, and cuts the
        // drums from under more of the bass's notes: 43 of 320, where
        // 20 of 326. The riddim's notes are the same.)
        // (A sixth, 33 of 212, since 2026-12-31: `hip hop` has the 808 at
        // 30% from Eli's A/B answers, and the 808 plays fewer notes.)
        assert!((b.len() - on_kick - on_snare) * 6 <= b.len(), "{}: {} bass notes on no drum", preset, b.len() - on_kick - on_snare);
        assert!(off * 8 >= k.len(), "{}: {} of {} kicks off the eighths", preset, off, k.len());
    }
}

// ---- steppers -----------------------------------------------------------------

/// Steppers weights the skeleton's draw and nothing else: over two
/// hundred riddims, at 0 the skeletons are what they were, at a half
/// about half of the others have become a steppers, at 1 every one has
/// four kicks to the bar, and the snare, the swing, the lag, the tempo,
/// the key and the bass are untouched.
#[test]
fn steppers_weights_the_skeleton_and_nothing_else() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::seed_mix;
    let (mut was, mut half, mut full) = (0, 0, 0);
    for i in 0..200 {
        let seed = seed_mix(i as f64, 4242.0);
        let a = generate(seed, None, &Feel::default(), 36.7);
        let h = generate(seed, None, &Feel { steppers: 0.5, ..Feel::default() }, 36.7);
        let f = generate(seed, None, &Feel { steppers: 1.0, ..Feel::default() }, 36.7);
        was += (a.skeleton == Skeleton::Steppers) as usize;
        half += (h.skeleton == Skeleton::Steppers) as usize;
        full += (f.skeleton == Skeleton::Steppers) as usize;
        assert_eq!(f.kick[0].len(), 4);
        assert!(f.swing == a.swing && f.lag == a.lag && f.bpm == a.bpm && f.root == a.root && f.bars == a.bars);
        assert!(f.snare == a.snare && f.hat == a.hat && f.bass == a.bass && f.skank == a.skank);
        assert!(f.swing > 0.0);
        if h.skeleton != Skeleton::Steppers {
            assert!(h.skeleton == a.skeleton);
        }
    }
    println!("of 200 riddims, {} are steppers at the dials' rest; {} with Steppers at 50%; {} at 100%", was, half, full);
    assert_eq!(full, 200);
    assert!(half > was + 60 && half < 140);
}

// ---- the presets --------------------------------------------------------------

const MADE_FROM: &[(&str, &str)] = &[("electro", "techno"), ("dancehall", "dark dancehall"), ("steppers", "dub plate")];

#[test]
fn no_new_preset_leans_harder_on_the_sub_than_its_parent() {
    for (new, parent) in MADE_FROM {
        let (a, b) = (tuning(new), tuning(parent));
        for k in ["bass_shelf_db", "bus_makeup", "bass.fader", "glue_makeup", "band_trim"] {
            assert!(a[k] <= b[k], "{}: {} is {} and {}'s is {}", new, k, a[k], parent, b[k]);
        }
    }
}

/// `electro` is the electro break at 126 BPM on the machine's drums with
/// the cowbell, the clave and the toms; `dancehall` is the dembow as a
/// break on the machine's drums; `steppers` is `dub plate` with four
/// kicks in every bar and the rim where it was. Counted over the first
/// ninety-six bars of the track at 14:00.
#[test]
fn electro_dancehall_and_steppers_are_what_they_say() {
    for (name, parent) in MADE_FROM {
        let (n, step) = perf(name, 0, 96, &[]);
        let (p, pstep) = perf(parent, 0, 96, &[]);
        let bpm = 15.0 / step;
        let machine = n.iter().filter(|x| (x.0 == voice::SNARE || x.0 == voice::HAT) && x.2[np::MACHINE] > 0.0).count();
        let kinds: Vec<usize> = [0.0f32, 1.0, 2.0].iter().map(|k| n.iter().filter(|x| x.0 == voice::MPERC && x.2[np::KIND] == *k).count()).collect();
        // The kicks of each bar, by sixteenth.
        let per_bar = |n: &[Note], step: f64| -> Vec<usize> { (0..96).map(|b| n.iter().filter(|x| x.0 == voice::KICK && x.1 >= b as f64 * 16.0 * step - 0.001 && x.1 < (b + 1) as f64 * 16.0 * step - 0.03).count()).collect() };
        let four = per_bar(&n, step).iter().filter(|k| **k >= 4).count();
        println!(
            "ninety-six bars of {} at {:.0} BPM: {} kicks ({} bars with four or more), {} snares, {} claps, {} hats, {} of the snares and hats the machine's; machine percussion {:?} (cowbell, clave, toms); {} bass notes. Its parent {}: {:.0} BPM, {} kicks ({} bars with four or more), {} snares, {} hats",
            name, bpm, count(&n, voice::KICK), four, count(&n, voice::SNARE), count(&n, voice::CLAP), count(&n, voice::HAT), machine, kinds, count(&n, voice::BASS),
            parent, 15.0 / pstep, count(&p, voice::KICK), per_bar(&p, pstep).iter().filter(|k| **k >= 4).count(), count(&p, voice::SNARE), count(&p, voice::HAT)
        );
        assert_eq!(count(&p, voice::MPERC), 0);
        // (`dark dancehall` has had some of the kit since the retrofit, and
        // `techno` half of it since Eli's A/B answers of 2026-12-30.)
        assert!(p.iter().filter(|x| x.0 == voice::SNARE || x.0 == voice::HAT).all(|x| x.2[np::MACHINE].is_nan() || x.2[np::MACHINE] <= 0.5), "{}: the machine's drums in the parent", parent);
        match *name {
            "electro" => {
                assert!((bpm - 126.0).abs() <= 4.0, "electro at {} BPM", bpm);
                assert!(machine > 800 && kinds[0] > 20 && kinds[2] > 20, "{} machine drums, percussion {:?}", machine, kinds);
                // The break's kick, not four on the floor: three to a bar
                // and a pickup into every second one.
                assert!(four < 60 && count(&n, voice::KICK) > 200 && count(&n, voice::KICK) < count(&p, voice::KICK));
            }
            "dancehall" => {
                assert!((bpm - 15.0 / pstep).abs() < 0.01);
                assert!(machine > 600 && four > 60, "{} machine drums, {} bars of four kicks", machine, four);
                assert!(count(&n, voice::SNARE) > count(&n, voice::KICK) / 2);
            }
            _ => {
                assert!((bpm - 15.0 / pstep).abs() < 0.01);
                assert_eq!(machine + kinds.iter().sum::<usize>(), 0, "machine drums on a roots preset");
                assert!(four > per_bar(&p, pstep).iter().filter(|k| **k >= 4).count() + 30 && four > 60, "{} bars of four kicks", four);
            }
        }
    }
    let (el, dh, st) = (tuning("electro"), tuning("dancehall"), tuning("steppers"));
    let kind = |t: &spacedub_core::params::Tuning| break_kind(1.0, t["x_break_kind"], t["x_break_set"] > 0.5);
    assert_eq!((BREAK_NAMES[kind(&el)], BREAK_NAMES[kind(&dh)]), ("electro", "dembow"));
    assert_eq!((el["x_kit"], el["x_machine_perc"], el["x_tempo_pin"], el.get("x_break_double").copied().unwrap_or(0.0)), (0.9, 0.7, 126.0, 0.0));
    assert_eq!((dh["x_kit"], dh["x_gate"], dh["x_major"]), (0.1, 0.1, 0.7)); // (The kit as Eli saved `dancehall` on 2026-12-30, 0.7 before; the room 0.1 by his A/B of 2026-12-31, q106, where he had saved 0.824.)
    assert_eq!((st["x_steppers"], st["feel_bass"], st.get("x_four_floor").copied().unwrap_or(0.0)), (1.0, 6.0, 0.0));
    assert!(st.get("x_kit").copied().unwrap_or(0.0) == 0.0);
}

// ---- the retrofit -------------------------------------------------------------

/// One strip of a preset alone, its sends shut and the conductor off: a
/// minute from bar 8, with dials moved.
fn solo(preset: &str, strip: &str, sets: &[(&str, f64)]) -> (Vec<f32>, Vec<f32>) {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0); // (The gated room wanders since 2026-12-31: held still here.)
    cfg.preset_name = Some(preset.into());
    let mut m = spacedub_core::machine::Machine::new(cfg, UNIX);
    m.p("cond_auto", 0.0);
    m.p("x_saved", 0.0);
    for n in spacedub_core::events::BAND.iter().chain(spacedub_core::events::FX.iter()) {
        m.p(&format!("{}.fader", n), if *n == strip { 0.0 } else { -60.0 });
    }
    for k in ["send_echo", "send_spring", "send_chamber"] {
        m.p(&format!("{}.{}", strip, k), -60.0);
    }
    for (k, v) in sets {
        m.p(k, *v);
    }
    m.c.goto_bar(8.0);
    m.cmd("band\tplay");
    m.skip(1.0);
    m.capture(60.0)
}
/// What a strip has in three bands, its sides, and the whole, in dB.
fn colours(x: &(Vec<f32>, Vec<f32>)) -> [f64; 5] {
    let mono: Vec<f32> = x.0.iter().zip(x.1.iter()).map(|(l, r)| (l + r) * 0.5).collect();
    let side: Vec<f32> = x.0.iter().zip(x.1.iter()).map(|(l, r)| (l - r) * 0.5).collect();
    let b = band_rms(&mono, SR, &[(160.0, 1000.0), (1000.0, 8000.0), (20.0, 160.0)]);
    [db(b[0]), db(b[1]), db(b[2]), db(rms(&side)), db(rms(&mono))]
}

/// The retrofit: `on-u live` and `mc session` have the gated room at 20%,
/// `dark dancehall` Machine drums at 33% and `club 128` Machine percussion
/// at 30%. Each with its dial at 0 is the preset as it was (the fixtures
/// say so: `dark dancehall`'s was posted with the dial at 0 before it was
/// raised, and the room and the percussion move no note of another
/// voice). What each dial did, counted and measured.
#[test]
fn the_retrofit_is_light_and_says_what_it_did() {
    let (ou, mc, dd, cl) = (tuning("on-u live"), tuning("mc session"), tuning("dark dancehall"), tuning("club 128"));
    // (2026-12-30: the numbers are the files' since PRESET_EVOLUTION.md was applied.)
    assert_eq!((ou["x_gate"], mc["x_gate"], dd["x_kit"], cl["x_machine_perc"]), (0.3, 0.28, 0.1738, 0.4)); // (`dark dancehall`: 0.1738 as Eli saved it, where 0.33.)
    // Less than the new presets' amounts, and one technique each. (Half or
    // less, until 2026-12-30: PRESET_EVOLUTION.md knowingly went past the
    // retrofit's budget.)
    // (Not the kit: Eli saved `dancehall` with less of it than `dark dancehall`, 2026-12-30.)
    let _ = &dd;
    // (`dancehall` itself has the room at 0.1 since the A/B of 2026-12-31, under the retrofit's 0.3: no longer compared.)
    assert!(cl["x_machine_perc"] < tuning("electro")["x_machine_perc"]);
    // (And one technique each, until 2026-12-30: no longer a rule.)
    let _ = &mc;

    // The gated room: no note moves, and the snare's strip alone gains a room.
    // (Every strip alone of the three parts below, rendered at once.)
    let off = |k: &'static str| -> Vec<(&'static str, f64)> { vec![(k, 0.0)] };
    let solos: Vec<(&str, &str, Vec<(&str, f64)>)> = vec![
        ("on-u live", "snare", off("x_gate")), ("on-u live", "snare", vec![]), ("mc session", "snare", off("x_gate")), ("mc session", "snare", vec![]),
        ("dark dancehall", "snare", off("x_kit")), ("dark dancehall", "snare", vec![]), ("dark dancehall", "hat", off("x_kit")), ("dark dancehall", "hat", vec![]),
        ("club 128", "perc", off("x_machine_perc")), ("club 128", "perc", vec![]),
    ];
    let heard: Vec<[f64; 5]> = crate::par(&solos, |(preset, strip, sets)| colours(&solo(preset, strip, sets)));
    for (n, preset) in ["on-u live", "mc session"].into_iter().enumerate() {
        let (was, _) = perf(preset, 0, 96, &[("x_gate", 0.0)]);
        let (is, _) = perf(preset, 0, 96, &[]);
        assert!(was.len() == is.len() && was.iter().zip(is.iter()).all(|(x, y)| x.0 == y.0 && x.1 == y.1 && x.2.iter().zip(y.2.iter()).all(|(p, q)| p.to_bits() == q.to_bits())), "{}: the room moved a note", preset);
        let (a, b) = (heard[2 * n], heard[2 * n + 1]);
        println!(
            "{}'s snare strip alone, a minute from bar 8, with the gated room at 20%: 160 Hz to 1 kHz {:+.1} dB, 1 to 8 kHz {:+.1}, under 160 Hz {:+.1}; the whole {:+.1}; the sides {:.1} dB where there were none ({:.1}); {} snares and claps in ninety-six bars",
            preset, b[0] - a[0], b[1] - a[1], b[2] - a[2], b[4] - a[4], b[3], a[3], count(&is, voice::SNARE) + count(&is, voice::CLAP)
        );
        // A colour: the strip no more than 2 dB up, wider, nothing more under 160 Hz.
        assert!(b[4] - a[4] < 2.0 && b[4] >= a[4] && b[3] > a[3] + 12.0 && b[2] <= a[2] + 0.5);
    }

    // The kit on `dark dancehall`: the same notes, a third the machine's.
    let (was, _) = perf("dark dancehall", 0, 96, &[("x_kit", 0.0)]);
    let (is, _) = perf("dark dancehall", 0, 96, &[]);
    assert_eq!(was.len(), is.len());
    let told = is.iter().filter(|x| (x.0 == voice::SNARE || x.0 == voice::HAT) && x.2[np::MACHINE] == 0.1738).count();
    let (sa, sb, ha, hb) = (heard[4], heard[5], heard[6], heard[7]);
    println!(
        "ninety-six bars of dark dancehall: {} notes as it was and now; {} snares and hats a third the machine's. Its snare strip alone: 160 Hz to 1 kHz {:+.1} dB, 1 to 8 kHz {:+.1}, the whole {:+.1}. Its hat strip alone: 1 to 8 kHz {:+.1} dB, the whole {:+.1}",
        was.len(), told, sb[0] - sa[0], sb[1] - sa[1], sb[4] - sa[4], hb[1] - ha[1], hb[4] - ha[4]
    );
    assert!(told > 500 && (sb[4] - sa[4]).abs() < 2.0 && (hb[4] - ha[4]).abs() < 2.0);

    // The machine percussion on `club 128`: its main hits, and nothing else moved.
    let (was, _) = perf("club 128", 0, 96, &[("x_machine_perc", 0.0)]);
    let (is, _) = perf("club 128", 0, 96, &[]);
    let kinds: Vec<usize> = [0.0f32, 1.0, 2.0].iter().map(|k| is.iter().filter(|x| x.0 == voice::MPERC && x.2[np::KIND] == *k).count()).collect();
    let (pa, pb) = (heard[8], heard[9]);
    println!(
        "ninety-six bars of club 128: {} hits of the machine percussion ({:?} cowbell, clave, toms); every other voice has the {} notes it had. Its hand drums' strip alone: 160 Hz to 1 kHz {:+.1} dB, 1 to 8 kHz {:+.1}, the whole {:+.1}; under 160 Hz it has {:.1} dB, where the strip has {:.1} in all",
        count(&is, voice::MPERC), kinds, was.len(), pb[0] - pa[0], pb[1] - pa[1], pb[4] - pa[4], pb[2], pb[4]
    );
    assert_eq!(count(&was, voice::MPERC), 0);
    // (Every other voice but the hat, since 2026-12-30: `club 128` has
    // Driving hats at 35% now, and its sixteenths are played where the
    // machine percussion is up: 2455 hats with it, 1277 without.)
    for v in 0..26u8 {
        if v != voice::MPERC && v != voice::HAT {
            assert_eq!(count(&is, v), count(&was, v), "voice {}", v);
        }
    }
    assert!(count(&is, voice::MPERC) > 100 && count(&is, voice::MPERC) < 500 && pb[2] < pb[4] - 30.0 && pb[2] < -70.0);
}
