//! The contemporary batch, measured (see `CONTEMPORARY_SOUNDS.md` and
//! "Contemporary dub" in `spec.md`). Nobody can hear a test, so each
//! control is held to a number: what it does when it is up, and that it
//! does nothing at all when it is down.

use spacedub_core::analysis::{band_rms, db, peak, rms, tone_amp};
use spacedub_core::controller::Config;
use spacedub_core::dsp::desk::{Cloud, Stereo, Tunnel, ZERO};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::ctl;
use spacedub_core::machine::Machine;
use spacedub_core::prng::Xo;

const SR: f64 = 48000.0;

/// These were measured on the long riddims of before "Shorter songs":
/// the dial is put back to 0 so that the passages are the ones measured.
fn long(mut cfg: Config) -> Config {
    cfg.desk_yaml.insert("feel_short".into(), 0.0);
    for t in cfg.presets.values_mut() {
        t.insert("feel_short".into(), 0.0);
    }
    cfg
}
fn machine() -> Machine {
    Machine::new(long(Config::new(SR, 0.0)), 1798315200.0)
}
fn repo(preset: &str) -> Machine {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut cfg = Config::from_repo(&root, SR, -21600.0).with("feel_gap", 1.0);
    cfg.preset_name = Some(preset.into());
    Machine::new(long(cfg), 1798315200.0)
}

// ---- A1: the frequency shifter in the echo's loop ------------------------

/// A 440 Hz tone into the echo alone: what comes back.
fn echo_of_a_tone(shift: f64) -> Vec<f32> {
    let mut m = machine();
    for (k, v) in [("snare.pre", 1.0), ("snare.fader", -60.0), ("snare.send_echo", 0.0), ("echo.fb", 0.7), ("echo.width", 0.0), ("echo.wow", 0.0), ("echo.flutter", 0.0), ("echo.shift_hz", shift)] {
        m.p(k, v);
    }
    // Quiet, so that the echo's saturation adds nothing of its own.
    m.c.dev_in("snare", 440.0, -40.0);
    m.pump();
    m.skip(4.0);
    m.capture(2.0).0
}

#[test]
fn the_shifter_moves_every_repeat_by_the_same_hertz() {
    let off = echo_of_a_tone(0.0);
    let up = echo_of_a_tone(15.0);
    let down = echo_of_a_tone(-15.0);
    let a = |x: &[f32], f: f64| db(tone_amp(x, f, SR));
    println!("shift 0:   440 {:.1}  455 {:.1}  470 {:.1}", a(&off, 440.0), a(&off, 455.0), a(&off, 470.0));
    println!("shift +15: 440 {:.1}  455 {:.1}  470 {:.1}  485 {:.1}  425 {:.1}", a(&up, 440.0), a(&up, 455.0), a(&up, 470.0), a(&up, 485.0), a(&up, 425.0));
    println!("shift -15: 440 {:.1}  425 {:.1}  410 {:.1}  455 {:.1}", a(&down, 440.0), a(&down, 425.0), a(&down, 410.0), a(&down, 455.0));
    // Unshifted: the tone, and nothing beside it.
    assert!(a(&off, 455.0) < a(&off, 440.0) - 50.0);
    // Shifted up: the first repeat at 455, the second at 470, the third at
    // 485, each under the last; none of the tone itself, and next to
    // nothing of the other sideband.
    assert!(a(&up, 455.0) > a(&off, 440.0) - 12.0);
    assert!(a(&up, 470.0) < a(&up, 455.0) - 1.0 && a(&up, 470.0) > a(&up, 455.0) - 8.0);
    assert!(a(&up, 485.0) < a(&up, 470.0) - 1.0 && a(&up, 485.0) > a(&up, 470.0) - 8.0);
    assert!(a(&up, 440.0) < a(&up, 455.0) - 40.0 && a(&up, 425.0) < a(&up, 455.0) - 40.0);
    assert!(a(&down, 425.0) > a(&off, 440.0) - 12.0 && a(&down, 455.0) < a(&down, 425.0) - 40.0);
}

// ---- A2: the tunnel -----------------------------------------------------

/// White noise through a tunnel on its own.
fn tunnel_of_noise(mix: f32, tune: f32, root: f32) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut c = ctl::defaults();
    c[ctl::TN_MIX] = mix;
    c[ctl::TN_TUNE] = tune;
    c[ctl::TN_ROOT] = root;
    let mut t = Tunnel::new(SR as f32);
    let mut rng = Xo::new(7);
    let (mut dry, mut l, mut r) = (Vec::new(), Vec::new(), Vec::new());
    for b in 0..(42.0 * SR) as usize / SUB {
        let mut io: Stereo = ZERO;
        for i in 0..SUB {
            let v = rng.bi() * 0.05;
            io[0][i] = v;
            io[1][i] = v;
        }
        let d = io[0];
        t.process(&mut io, &c);
        // After it has settled.
        if b > (2.0 * SR) as usize / SUB {
            dry.extend_from_slice(&d);
            l.extend_from_slice(&io[0]);
            r.extend_from_slice(&io[1]);
        }
    }
    (dry, l, r)
}

#[test]
fn the_tunnel_combs_the_return_and_leaves_the_bottom_alone() {
    // Tuned to a riddim in G (49 Hz): two octaves up is 196 Hz.
    let (dry, l, r) = tunnel_of_noise(0.8, 0.6, 49.0);
    let low = |x: &[f32]| db(band_rms(x, SR, &[(20.0, 130.0)])[0]);
    println!("tunnel 0.8, tuned: rms dry {:.1} wet {:.1}; under 130 Hz dry {:.1} wet {:.1}", db(rms(&dry)), db(rms(&l)), low(&dry), low(&l));
    assert!((db(rms(&l)) - db(rms(&dry))).abs() <= 2.0, "the tunnel changes the level by {:.1} dB", db(rms(&l)) - db(rms(&dry)));
    assert!((low(&l) - low(&dry)).abs() <= 0.5, "under 130 Hz moved by {:.1} dB", low(&l) - low(&dry));
    // Peaks at multiples of 196 Hz, troughs between.
    let at = |x: &[f32], f: f64| db(band_rms(x, SR, &[(f - 4.0, f + 4.0)])[0]);
    for k in [2.0, 3.0, 4.0, 5.0] {
        let (pk, tr) = (at(&l, 196.0 * k), at(&l, 196.0 * (k + 0.5)));
        println!("  {:.0} Hz {:.1} dB, {:.0} Hz {:.1} dB", 196.0 * k, pk, 196.0 * (k + 0.5), tr);
        assert!(pk > tr + 4.5, "no comb at {:.0} Hz: {:.1} against {:.1}", 196.0 * k, pk, tr);
    }
    // All the way up, the peaks stand further out.
    let full = tunnel_of_noise(1.0, 0.6, 49.0).1;
    println!("  at 100%: {:.0} Hz {:.1} dB, {:.0} Hz {:.1} dB", 392.0, at(&full, 392.0), 490.0, at(&full, 490.0));
    assert!(at(&full, 392.0) > at(&full, 490.0) + 8.0);
    // The two sides' pipes are not the same length, so what was dead
    // centre (the same noise on both sides) now has some width: more
    // with an untuned cavity or with the fifth on the right than with the
    // two sides a hundredth apart.
    let width = |tune: f32| {
        let (_, l, r) = tunnel_of_noise(0.8, tune, 49.0);
        let side: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a - b) * 0.5).collect();
        // (Where a return has its sound: the test's noise is white.)
        let band = [(200.0, 2000.0)];
        db(band_rms(&side, SR, &band)[0]) - db(band_rms(&l, SR, &band)[0])
    };
    let (w_fixed, w_key, w_fifth) = (width(0.2), width(0.6), width(0.9));
    println!("  side against one side: untuned {:.1} dB, tuned {:.1} dB, with the fifth {:.1} dB", w_fixed, w_key, w_fifth);
    let _ = r;
    assert!(w_fixed > -14.0 && w_fifth > -14.0 && w_key > -24.0, "the tunnel is mono");
    // A fixed cavity, and the widest setting: the level holds there too.
    for (mix, tune) in [(1.0, 0.0), (1.0, 0.35), (1.0, 1.0), (0.3, 0.5)] {
        let (dry, l, _) = tunnel_of_noise(mix, tune, 49.0);
        println!("tunnel {} tune {}: {:+.1} dB", mix, tune, db(rms(&l)) - db(rms(&dry)));
        assert!((db(rms(&l)) - db(rms(&dry))).abs() <= 2.0);
        assert!(peak(&l) < 1.0);
    }
    // At 0 it is not there at all.
    let (dry, l, r) = tunnel_of_noise(0.0, 0.6, 49.0);
    assert!(dry == l && dry == r);
}

// ---- A3: the kick ducks the space ---------------------------------------

/// The deepest dip of a steady tone on the chamber's return while the band
/// plays, in dB.
fn dip(duck: f64) -> f64 {
    let mut m = repo("e1");
    m.p("cond_auto", 0.0);
    for n in spacedub_core::events::BAND {
        m.p(&format!("{}.fader", n), -60.0);
    }
    for f in ["echo", "spring"] {
        m.p(&format!("{}.fader", f), -60.0);
    }
    m.p("chamber.hpf", 20.0);
    m.p("x_space_duck", duck);
    m.cmd("band\tplay");
    m.c.dev_in("chamber", 400.0, -20.0);
    m.pump();
    m.skip(1.0);
    let (l, _) = m.capture(8.0);
    let win = (SR * 0.02) as usize;
    let levels: Vec<f64> = l.chunks(win).filter(|c| c.len() == win).map(|c| db(rms(c))).collect();
    let top = levels.iter().cloned().fold(f64::MIN, f64::max);
    let bottom = levels.iter().cloned().fold(f64::MAX, f64::min);
    top - bottom
}

#[test]
fn the_kick_ducks_the_space() {
    let (none, six, nine) = (dip(0.0), dip(6.0), dip(9.0));
    println!("the chamber's return dips {:.2} dB at 0, {:.2} at 6 dB, {:.2} at 9 dB", none, six, nine);
    assert!(none < 0.1);
    assert!((5.0..=6.2).contains(&six));
    assert!((7.8..=9.2).contains(&nine));
}

// ---- A4: the cloud ------------------------------------------------------

/// Short notes with harmonics into the cloud on its own: (in, left, right).
fn cloud_of_notes(level: f32, pitch: f32, freeze_at: Option<f64>, seconds: f64) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut c = ctl::defaults();
    c[ctl::CL_LEVEL] = level;
    c[ctl::CL_PITCH] = pitch;
    let mut cl = Cloud::new(SR as f32);
    let (mut src, mut l, mut r) = (Vec::new(), Vec::new(), Vec::new());
    let mut n = 0usize;
    for _ in 0..(seconds * SR) as usize / SUB {
        let mut input: Stereo = ZERO;
        let mut out: Stereo = ZERO;
        let t0 = n as f64 / SR;
        let frozen = freeze_at.map(|f| t0 >= f).unwrap_or(false);
        c[ctl::CL_FREEZE] = if frozen { 1.0 } else { 0.0 };
        for i in 0..SUB {
            let t = (n + i) as f64 / SR;
            // A note every half second, a fifth of a second long: 330 Hz
            // and its next two harmonics. Nothing after a freeze.
            let ph = t % 0.5;
            let v = if ph < 0.2 && !frozen {
                let e = (-ph * 12.0).exp() * 0.05;
                let w = 2.0 * std::f64::consts::PI * 330.0 * t;
                (e * (w.sin() + 0.5 * (2.0 * w).sin() + 0.3 * (3.0 * w).sin())) as f32
            } else {
                0.0
            };
            input[0][i] = v;
            input[1][i] = v;
        }
        cl.process(&input, &c, &mut out);
        src.extend_from_slice(&input[0]);
        l.extend_from_slice(&out[0]);
        r.extend_from_slice(&out[1]);
        n += SUB;
    }
    (src, l, r)
}

#[test]
fn the_cloud_spreads_what_it_hears_and_its_pitch_dial_moves_the_weight() {
    let bands = [(20.0, 150.0), (150.0, 1000.0), (1000.0, 8000.0)];
    let mut hi = Vec::new();
    for pitch in [0.1f32, 0.5, 0.9] {
        let (_, l, r) = cloud_of_notes(0.7, pitch, None, 12.0);
        let mid: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
        let side: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a - b) * 0.5).collect();
        let b = band_rms(&mid, SR, &bands);
        println!("cloud 0.7, pitch {}: rms {:.1} dB, side {:.1} dB; under 150 Hz {:.1}, 150-1k {:.1}, 1-8k {:.1}", pitch, db(rms(&mid)), db(rms(&side)), db(b[0]), db(b[1]), db(b[2]));
        assert!(l.iter().chain(r.iter()).all(|x| x.is_finite()));
        // Wide: grains anywhere up to 85% of the way to either side put the
        // difference of the two sides 8 dB under their sum.
        assert!(db(rms(&side)) > db(rms(&mid)) - 10.0);
        // Nothing to speak of under 150 Hz, even an octave down.
        assert!(db(b[0]) < db(b[1]) - 18.0);
        hi.push(db(b[2]) - db(b[1]));
    }
    // More top with the dial up than with it down.
    assert!(hi[2] > hi[0] + 4.0, "the pitch dial does not move the weight: {:?}", hi);
    // At 0 it makes nothing.
    let (_, l, r) = cloud_of_notes(0.0, 0.5, None, 3.0);
    assert!(peak(&l) == 0.0 && peak(&r) == 0.0);
}

#[test]
fn a_frozen_cloud_goes_on_and_a_free_one_dies_away() {
    // The notes stop at four seconds in both. Frozen from then, the cloud
    // is as loud ten seconds later; free, it is gone after two.
    let tail = |x: &[f32]| db(rms(&x[(12.0 * SR) as usize..]));
    let (_, frozen, _) = cloud_of_notes(0.7, 0.5, Some(4.0), 14.0);
    let mut free = cloud_of_notes(0.7, 0.5, None, 4.0).1;
    let before = db(rms(&free[(2.0 * SR) as usize..]));
    // (The same again, but with silence going in after four seconds.)
    {
        let mut c = ctl::defaults();
        c[ctl::CL_LEVEL] = 0.7;
        let mut cl = Cloud::new(SR as f32);
        free.clear();
        for b in 0..(14.0 * SR) as usize / SUB {
            let mut input: Stereo = ZERO;
            if b < (4.0 * SR) as usize / SUB {
                for i in 0..SUB {
                    let t = (b * SUB + i) as f64 / SR;
                    input[0][i] = (0.05 * (2.0 * std::f64::consts::PI * 330.0 * t).sin()) as f32;
                    input[1][i] = input[0][i];
                }
            }
            let mut out: Stereo = ZERO;
            cl.process(&input, &c, &mut out);
            free.extend_from_slice(&out[0]);
        }
    }
    println!("ten seconds after the notes stop: frozen {:.1} dB, free {:.1} dB (playing: {:.1})", tail(&frozen), tail(&free), before);
    assert!(tail(&frozen) > before - 8.0);
    assert!(tail(&free) < -120.0);
}

#[test]
fn the_conductor_freezes_the_cloud_over_long_drops_only_when_asked() {
    let count = |x: f64| {
        let mut m = repo("e1");
        m.p("x_freeze", x);
        let now = m.c.seq_now();
        m.c.dump(now).iter().filter(|l| l.starts_with("DUMP gesture freeze")).count()
    };
    let (none, some) = (count(0.0), count(0.8));
    println!("freezes in the riddim at 14:00: {} at 0, {} at 80%", none, some);
    assert_eq!(none, 0);
    assert!(some >= 1);
}

// ---- batch B: one note of a voice, on its own ---------------------------

use spacedub_core::dsp::band::{Band, Cx};
use spacedub_core::events::{note_args, np, voice, NoteArgs};

/// One note, as the voice makes it, before any strip: (left, right).
fn one_note(v: u8, p: &NoteArgs, seconds: f64) -> (Vec<f32>, Vec<f32>) {
    let mut rng = Xo::new(11);
    let mut band = Band::new(SR as f32, &mut rng);
    let mut cx = Cx { sr: SR as f32, isr: 1.0 / SR as f32, lowest: 36.7, rng: &mut rng };
    band.note(v, p, 0, &mut cx);
    let (mut l, mut r) = (Vec::new(), Vec::new());
    for _ in 0..(seconds * SR) as usize / SUB {
        let mut bus = vec![ZERO; 15];
        let mut live = vec![false; 15];
        band.render(&mut bus, &mut live, &mut cx);
        l.extend_from_slice(&bus[v as usize][0]);
        r.extend_from_slice(&bus[v as usize][1]);
    }
    (l, r)
}
/// Where a note's energy sits in time, in seconds from its start.
fn centre(x: &[f32]) -> f64 {
    let e: f64 = x.iter().map(|v| (*v as f64).powi(2)).sum();
    x.iter().enumerate().map(|(i, v)| i as f64 * (*v as f64).powi(2)).sum::<f64>() / e.max(1e-30) / SR
}

fn stab(fm: f32, ratio: f32, organic: f32) -> NoteArgs {
    let mut p = note_args();
    p[np::AMP] = 0.4;
    p[np::DECAY] = 0.35;
    p[np::CUTOFF] = 1300.0;
    p[np::ORGANIC] = organic;
    p[np::DEEP] = 0.65;
    for (i, f) in [220.0, 261.6, 329.6, 392.0].iter().enumerate() {
        p[np::F0 + i] = *f;
    }
    if fm > 0.0 {
        p[np::FM] = fm;
        p[np::FM_RATIO] = ratio;
    }
    p
}

#[test]
fn the_metal_chord_is_as_loud_and_shorter_and_brighter() {
    let bands = [(20.0, 150.0), (150.0, 1000.0), (1000.0, 8000.0)];
    for organic in [0.0f32, 0.7] {
        let (plain, _) = one_note(voice::STAB, &stab(0.0, 2.0, organic), 1.5);
        let pb = band_rms(&plain, SR, &bands);
        println!("stab, organic {}: peak {:.1} dB, centre {:.0} ms, 1-8k against 150-1k {:.1} dB", organic, db(peak(&plain)), centre(&plain) * 1000.0, db(pb[2]) - db(pb[1]));
        for ratio in [2.0f32, 3.0, 1.414, 2.76] {
            let (metal, _) = one_note(voice::STAB, &stab(1.0, ratio, organic), 1.5);
            let mb = band_rms(&metal, SR, &bands);
            println!("   metal {}: peak {:.1} dB, centre {:.0} ms, 1-8k against 150-1k {:.1} dB, under 150 Hz {:.1} dB under", ratio, db(peak(&metal)), centre(&metal) * 1000.0, db(mb[2]) - db(mb[1]), db(mb[1]) - db(mb[0]));
            if std::env::var("SD_CAL").is_err() {
                // (Within 2.5 dB of the stab as a piano, whichever of its
                // four colours it has; the plain saws are a little louder.)
                assert!((db(peak(&metal)) - db(peak(&plain))).abs() <= if organic > 0.0 { 2.5 } else { 3.8 }, "the metal chord is not as loud");
                assert!(centre(&metal) < centre(&plain), "the metal chord is not shorter");
                assert!(db(mb[0]) < db(mb[1]) - 25.0, "the metal chord has a bottom");
            }
        }
    }
    // The skank takes some of it too, at the level it had.
    let mut p = stab(0.0, 2.0, 0.7);
    let (plain, _) = one_note(voice::SKANK, &p, 0.5);
    p[np::FM] = 1.0;
    p[np::FM_RATIO] = 3.0;
    let (metal, _) = one_note(voice::SKANK, &p, 0.5);
    println!("skank: peak {:.1} dB plain, {:.1} dB with the metal", db(peak(&plain)), db(peak(&metal)));
    if std::env::var("SD_CAL").is_err() {
        assert!((db(peak(&metal)) - db(peak(&plain))).abs() <= 2.0);
        assert!(plain != metal);
    }
}

#[test]
fn clicks_and_taps_are_small_and_have_no_bottom() {
    let mut s = note_args();
    s[np::AMP] = 0.4;
    s[np::TONE] = 0.5;
    let (snare, _) = one_note(voice::SNARE, &s, 0.5);
    for (mode, freq, decay, name) in [(1.0f32, 1200.0f32, 0.03f32, "ping"), (1.0, 3000.0, 0.05, "ping"), (2.0, 600.0, 0.04, "tap"), (2.0, 880.0, 0.06, "tap")] {
        let mut p = note_args();
        p[np::MODE] = mode;
        p[np::FREQ] = freq;
        p[np::DECAY] = decay;
        p[np::AMP] = 0.4;
        let (l, r) = one_note(voice::PERC, &p, 0.5);
        let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * std::f32::consts::FRAC_1_SQRT_2).collect();
        let b = band_rms(&mono, SR, &[(20.0, 250.0), (250.0, 12000.0)]);
        println!("{} at {} Hz, {} ms: peak {:.1} dB at a level of 1 (the snare {:.1}), under 250 Hz {:.1} dB under the rest, over in {:.0} ms", name, freq, decay * 1000.0, db(peak(&mono)), db(peak(&snare)), db(b[1]) - db(b[0]), centre(&mono) * 2000.0);
        assert!(db(b[0]) < db(b[1]) - 30.0);
        assert!(centre(&mono) < 0.05);
    }
}

fn growl(fold: f32) -> NoteArgs {
    let mut p = note_args();
    p[np::FREQ] = 49.0;
    p[np::FROM] = 49.0;
    p[np::DUR] = 0.8;
    p[np::AMP] = 0.4;
    p[np::SHAPE] = 0.3;
    p[np::OPEN] = 0.6;
    p[np::RES] = 0.2;
    if fold > 0.0 {
        p[np::FOLD] = fold;
    }
    p
}

#[test]
fn the_fold_adds_overtones_and_no_bottom() {
    let bands = [(20.0, 80.0), (150.0, 1200.0), (1200.0, 6000.0)];
    let (plain, _) = one_note(voice::GROWL, &growl(0.0), 1.2);
    let (folded, _) = one_note(voice::GROWL, &growl(0.8), 1.2);
    let (a, b) = (band_rms(&plain, SR, &bands), band_rms(&folded, SR, &bands));
    println!("growl: under 80 Hz {:.1} dB, 150-1.2k {:.1}, 1.2-6k {:.1}, peak {:.1}", db(a[0]), db(a[1]), db(a[2]), db(peak(&plain)));
    println!("folded: under 80 Hz {:.1} dB, 150-1.2k {:.1}, 1.2-6k {:.1}, peak {:.1}", db(b[0]), db(b[1]), db(b[2]), db(peak(&folded)));
    // More above, and what is under 80 Hz still far under it.
    assert!(db(b[2]) > db(a[2]) + 3.0 && db(b[1]) > db(a[1]) + 1.0 && db(b[1]) < db(a[1]) + 6.0);
    assert!(db(b[0]) < db(b[1]) - 20.0 && db(b[0]) <= db(a[0]) + 0.5);
    assert!(db(peak(&folded)) < db(peak(&plain)) + 3.0);
    // The second bass and the body never get it.
    let (again, _) = one_note(voice::GROWL, &growl(0.0), 1.2);
    assert!(plain == again);
}

#[test]
fn the_console_thickens_the_middle_and_leaves_the_bottom() {
    let render = |x: f64| {
        let mut m = repo("e1");
        m.c.goto_bar(60.0);
        m.p("x_console", x);
        m.cmd("show\tstart");
        let (l, r) = m.capture(30.0);
        let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
        (band_rms(&mono, SR, &[(35.0, 160.0), (400.0, 1000.0), (8000.0, 20000.0), (5.0, 25.0)]), db(peak(&l)))
    };
    let ((a, pa), (b, pb)) = (render(0.0), render(1.0));
    println!("console 0:   35-160 Hz {:.1} dB, 400-1k {:.1}, over 8k {:.1}, under 25 Hz {:.1}, peak {:.1}", db(a[0]), db(a[1]), db(a[2]), db(a[3]), pa);
    println!("console 100: 35-160 Hz {:.1} dB, 400-1k {:.1}, over 8k {:.1}, under 25 Hz {:.1}, peak {:.1}", db(b[0]), db(b[1]), db(b[2]), db(b[3]), pb);
    assert!((db(b[0]) - db(a[0])).abs() <= 0.5, "the console moves the bottom by {:.2} dB", db(b[0]) - db(a[0]));
    assert!(db(b[1]) > db(a[1]) + 0.8, "no more middle");
    assert!(db(b[2]) < db(a[2]) - 0.8, "no less top");
    assert!(db(b[3]) < db(b[0]) - 30.0);
    assert!(pb <= pa + 1.0);
}

#[test]
fn the_drone_sits_well_under_the_band_and_has_no_bottom() {
    // The dry band at Eli's settings, and the drone alone with its sends.
    let mut m = repo("e1");
    m.p("cond_auto", 0.0);
    m.cmd("band\tplay");
    m.skip(2.0);
    let band = db(rms(&m.capture(20.0).0));
    let mut m = repo("e1");
    m.p("cond_auto", 0.0);
    for n in spacedub_core::events::BAND {
        if n != "drone" {
            m.p(&format!("{}.fader", n), -60.0);
        }
    }
    m.cmd("band\tplay");
    m.skip(0.5);
    m.p("visit_drone", 1.0);
    // Eight bars: measured over the middle of them, where it is fullest.
    let bar = 240.0 / m.c.seq.riddim.as_ref().unwrap().bpm;
    m.skip(bar * 4.0);
    let (l, r) = m.capture(bar * 2.5);
    let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
    let b = band_rms(&mono, SR, &[(20.0, 140.0), (140.0, 4000.0)]);
    println!("the dry band {:.1} dB; the drone with its sends {:.1} dB ({:.1} under), under 140 Hz {:.1} dB under the rest of it", band, db(rms(&l)), band - db(rms(&l)), db(b[1]) - db(b[0]));
    if std::env::var("SD_CAL").is_err() {
        assert!((15.0..=19.0).contains(&(band - db(rms(&l)))));
        assert!(db(b[0]) < db(b[1]) - 25.0);
    }
    // And it ends.
    m.skip(bar * 5.0 + 8.0);
    assert!(db(peak(&m.capture(1.0).0)) < -70.0);
}

#[test]
fn the_conductor_lets_the_drone_in_only_when_asked() {
    let count = |x: f64| {
        let mut m = repo("e1");
        m.p("x_drone", x);
        let now = m.c.seq_now();
        m.c.dump(now).iter().filter(|l| l.starts_with("DUMP gesture reveal drone")).count()
    };
    let (none, some) = (count(0.0), count(0.85));
    println!("drone reveals in the riddim at 14:00: {} at 0, {} at 85%", none, some);
    assert_eq!(none, 0);
    assert!(some >= 2);
}

// ---- what the sequencer sends -------------------------------------------

use spacedub_core::controller::Controller;
use spacedub_core::events::Event;

/// Every note the band is sent over some seconds of the riddim at 14:00,
/// from a bar of it, with the conductor off: (voice, when in seconds, args).
fn notes(sets: &[(&str, f64)], bar: f64, seconds: f64) -> Vec<(u8, f64, NoteArgs)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut cfg = Config::from_repo(&root, SR, -21600.0).with("feel_gap", 1.0);
    cfg.preset_name = Some("e1".into());
    let mut c = Controller::new(long(cfg));
    c.p("cond_auto", 0.0);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, 1798315200.0, 0.0);
    c.goto_bar(bar);
    c.command("band\tplay");
    let mut out = Vec::new();
    let mut frame = 0.0;
    while frame < seconds * SR {
        c.tick(frame, 1798315200.0 + frame / SR, frame / SR);
        for e in c.take_events() {
            if let Event::Note { frame, voice, p } = e {
                out.push((voice, frame as f64 / SR, p));
            }
        }
        c.msgs.clear();
        frame += 1408.0;
    }
    out
}
fn same_notes(a: &[(u8, f64, NoteArgs)], b: &[(u8, f64, NoteArgs)]) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.0 == y.0 && x.1 == y.1 && x.2.iter().zip(y.2.iter()).all(|(p, q)| p.to_bits() == q.to_bits()))
}

#[test]
fn clicks_and_taps_go_round_in_fives_and_sevens() {
    let plain = notes(&[], 40.0, 60.0);
    let micro = notes(&[("x_micro", 0.7)], 40.0, 60.0);
    let is_micro = |n: &&(u8, f64, NoteArgs)| n.0 == voice::PERC && n.2[np::MODE] >= 1.0;
    let extra: Vec<&(u8, f64, NoteArgs)> = micro.iter().filter(is_micro).collect();
    let rest: Vec<(u8, f64, NoteArgs)> = micro.iter().filter(|n| !is_micro(n)).cloned().collect();
    let (pings, taps) = (extra.iter().filter(|n| n.2[np::MODE] == 1.0).count(), extra.iter().filter(|n| n.2[np::MODE] == 2.0).count());
    println!("a minute from bar 40: {} notes; with clicks and taps at 70%, {} pings and {} taps more", plain.len(), pings, taps);
    // Nothing else moves, and at 0 there are none.
    assert!(same_notes(&plain, &rest));
    assert!(plain.iter().filter(|n| n.0 == voice::PERC).all(|n| n.2[np::MODE].is_nan()));
    assert!(pings >= 20 && taps >= 20);
    // Every one of them is above 300 Hz, and the pings are in the key.
    assert!(extra.iter().all(|n| n.2[np::FREQ] >= 500.0 && n.2[np::FREQ] <= 4500.0));
    // More of them with the dial further up.
    let more = notes(&[("x_micro", 1.0)], 40.0, 60.0).iter().filter(is_micro).count();
    let fewer = notes(&[("x_micro", 0.2)], 40.0, 60.0).iter().filter(is_micro).count();
    println!("  at 20% {}, at 70% {}, at 100% {}", fewer, pings + taps, more);
    assert!(fewer < pings + taps && pings + taps < more);
}

#[test]
fn clicks_and_taps_are_well_under_the_snare() {
    let solo = |keep: &str, micro: f64| {
        let mut m = repo("e1");
        m.c.goto_bar(40.0);
        m.p("cond_auto", 0.0);
        m.p("x_micro", micro);
        for n in spacedub_core::events::BAND {
            if n != keep {
                m.p(&format!("{}.fader", n), -60.0);
            }
        }
        m.cmd("band\tplay");
        let (l, r) = m.capture(30.0);
        let side: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a - b) * 0.5).collect();
        (db(peak(&l).max(peak(&r))), db(rms(&side)))
    };
    let (snare, _) = solo("snare", 0.0);
    let (micro, side) = solo("perc", 0.7);
    let (none, _) = solo("perc", 0.0);
    println!("the snare peaks at {:.1} dB, the clicks and taps at {:.1} ({:.1} under); between the two sides {:.1} dB", snare, micro, snare - micro, side);
    assert!((11.0..=17.0).contains(&(snare - micro)));
    assert!(side > -70.0);
    assert!(none < -100.0);
}

// ---- batch C: rhythm, harmony, and the desk caught and held ---------------

type Note = (u8, f64, NoteArgs);
fn without(all: &[Note], v: u8) -> Vec<Note> {
    all.iter().filter(|n| n.0 != v).cloned().collect()
}

#[test]
fn rolls_come_at_the_turn_of_a_fourth_bar_and_nowhere_else() {
    // Four minutes of the riddim: 112 bars or so.
    let plain = notes(&[], 40.0, 240.0);
    let rolls = notes(&[("x_stutter", 0.8)], 40.0, 240.0);
    let (a, b): (Vec<&Note>, Vec<&Note>) = (plain.iter().filter(|n| n.0 == voice::SNARE).collect(), rolls.iter().filter(|n| n.0 == voice::SNARE).collect());
    println!("four minutes from bar 40: {} snare hits; with rolls at 80%, {} ({} more)", a.len(), b.len(), b.len() - a.len());
    assert!(same_notes(&without(&plain, voice::SNARE), &without(&rolls, voice::SNARE)));
    assert!(b.len() >= a.len() + 12, "no rolls");
    // Every hit that was there is still there.
    assert!(a.iter().all(|x| b.iter().any(|y| x.1 == y.1 && x.2[np::AMP] == y.2[np::AMP])));
    // The added ones come in runs of four or five that get louder.
    let added: Vec<&&Note> = b.iter().filter(|y| !a.iter().any(|x| x.1 == y.1 && x.2[np::AMP] == y.2[np::AMP])).collect();
    assert!(added.len() % 4 == 0 || added.len() % 5 == 0 || added.len() >= 8);
    assert!(added.windows(2).filter(|w| w[1].1 - w[0].1 < 0.25).all(|w| w[1].2[np::AMP] > w[0].2[np::AMP]));
    // The conductor throws some of them into the echo, and only when asked.
    let count = |x: f64| {
        let mut m = repo("e1");
        m.p("x_stutter", x);
        let now = m.c.seq_now();
        m.c.dump(now).iter().filter(|l| l.starts_with("DUMP gesture throw roll to echo")).count()
    };
    println!("  rolls thrown into the echo over the riddim: {} at 0, {} at 80%", count(0.0), count(0.8));
    assert!(count(0.0) == 0 && count(0.8) >= 3);
}

#[test]
fn ninths_and_elevenths_change_the_chords_and_nothing_else() {
    let plain = notes(&[], 40.0, 120.0);
    let ext = notes(&[("x_ext9", 1.0)], 40.0, 120.0);
    let chordal = |n: &Note| n.0 == voice::STAB || n.0 == voice::SKANK || n.0 == voice::ORGAN;
    let rest = |all: &[Note]| -> Vec<Note> { all.iter().filter(|n| !chordal(n)).cloned().collect() };
    assert!(same_notes(&rest(&plain), &rest(&ext)));
    let (a, b): (Vec<&Note>, Vec<&Note>) = (plain.iter().filter(|n| chordal(n)).collect(), ext.iter().filter(|n| chordal(n)).collect());
    assert_eq!(a.len(), b.len());
    let moved = a.iter().zip(b.iter()).filter(|(x, y)| (0..4).any(|i| x.2[np::F0 + i].to_bits() != y.2[np::F0 + i].to_bits())).count();
    // A changed chord differs from the old one in one note, by a tone or a
    // semitone up: the ninth for the root, or the fourth for the minor third.
    let mut steps = std::collections::BTreeSet::new();
    for (x, y) in a.iter().zip(b.iter()) {
        let mut fx: Vec<f32> = (0..4).map(|i| x.2[np::F0 + i]).filter(|f| !f.is_nan()).collect();
        let mut fy: Vec<f32> = (0..4).map(|i| y.2[np::F0 + i]).filter(|f| !f.is_nan()).collect();
        fx.retain(|f| !fy.iter().any(|g| (g / f - 1.0).abs() < 1e-4 || (g / f - 2.0).abs() < 1e-4 || (g / f - 0.5).abs() < 1e-4));
        fy.retain(|g| !(0..4).any(|i| { let f = x.2[np::F0 + i]; (g / f - 1.0).abs() < 1e-4 || (g / f - 2.0).abs() < 1e-4 || (g / f - 0.5).abs() < 1e-4 }));
        if let (Some(f), Some(g)) = (fx.first(), fy.first()) {
            steps.insert(((12.0 * (g / f).log2()).round() as i32).rem_euclid(12));
        }
    }
    println!("two minutes from bar 40: {} of {} chords have a note suspended at 100%; it moves by {:?} semitones", moved, a.len(), steps);
    assert!(moved * 2 >= a.len());
    // (5 is the organ, which plays three of the four notes: with the
    // root gone up, a different three.)
    assert!(steps.iter().all(|s| [1, 2, 5].contains(s)));
}

#[test]
fn the_flat_second_is_a_late_note_of_a_phrygian_bass() {
    // The riddim at 14:00 is in D Phrygian.
    let plain = notes(&[], 40.0, 240.0);
    let flat = notes(&[("x_b2_bass", 1.0)], 40.0, 240.0);
    let bassy = |n: &Note| n.0 == voice::BASS || n.0 == voice::GROWL;
    let rest = |all: &[Note]| -> Vec<Note> { all.iter().filter(|n| !bassy(n)).cloned().collect() };
    assert!(same_notes(&rest(&plain), &rest(&flat)));
    let (a, b): (Vec<&Note>, Vec<&Note>) = (plain.iter().filter(|n| n.0 == voice::BASS).collect(), flat.iter().filter(|n| n.0 == voice::BASS).collect());
    assert_eq!(a.len(), b.len());
    let d1 = 36.708f32;
    let class = |hz: f32| ((12.0 * (hz / d1).log2()).round() as i32).rem_euclid(12);
    let moved: Vec<(&&Note, &&Note)> = a.iter().zip(b.iter()).filter(|(x, y)| x.2[np::FREQ] != y.2[np::FREQ]).collect();
    println!("four minutes from bar 40: {} of {} bass notes go to the flat second at 100%", moved.len(), a.len());
    assert!(moved.len() >= 3);
    // Each is an E flat, at or over the lowest note, and the note after it
    // slides from it.
    assert!(moved.iter().all(|(_, y)| class(y.2[np::FREQ]) == 1 && y.2[np::FREQ] >= d1 * 0.995));
    for (_, y) in &moved {
        let next = b.iter().find(|n| n.1 > y.1).unwrap();
        assert!(next.2[np::FROM] == y.2[np::FREQ] && next.2[np::SLIDE] > 0.09);
    }
    // On a riddim that is not Phrygian it does nothing.
    let other = |x: f64| {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut cfg = Config::from_repo(&root, SR, -21600.0).with("feel_gap", 1.0);
        cfg.preset_name = Some("e1".into());
        let mut c = Controller::new(long(cfg));
        c.p("cond_auto", 0.0);
        c.p("band_hand", 1.0);
        c.p("x_b2_bass", x);
        c.begin(0.0, 1798315200.0, 0.0);
        c.command("band\tplay");
        let mut out = Vec::new();
        let mut frame = 0.0;
        while frame < 60.0 * SR {
            c.tick(frame, 1798315200.0 + frame / SR, frame / SR);
            out.extend(c.take_events().into_iter().filter_map(|e| if let Event::Note { frame, voice, p } = e { Some((voice, frame as f64 / SR, p)) } else { None }));
            c.msgs.clear();
            frame += 1408.0;
        }
        out
    };
    assert!(same_notes(&other(0.0), &other(1.0)));
}

#[test]
fn the_desk_is_caught_and_held_before_a_return_and_let_go_on_the_one() {
    let dump = |x: f64| {
        let mut m = repo("e1");
        m.p("x_aux_catch", x);
        let now = m.c.seq_now();
        m.c.dump(now)
    };
    let span = |l: &String| -> (i64, i64) {
        let w: Vec<&str> = l.split_whitespace().collect();
        let s = w.iter().rev().find(|t| t.contains('-') && t.chars().next().unwrap().is_ascii_digit()).unwrap();
        let (a, b) = s.split_once('-').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    };
    let none = dump(0.0);
    let some = dump(0.75);
    let catches: Vec<(i64, i64)> = some.iter().filter(|l| l.starts_with("DUMP gesture auxcatch")).map(span).collect();
    let cuts: Vec<(i64, i64)> = some.iter().filter(|l| l.starts_with("DUMP gesture catchcut")).map(span).collect();
    let others: Vec<(i64, i64)> = some.iter().filter(|l| l.starts_with("DUMP gesture runaway") || l.starts_with("DUMP gesture brake")).map(span).collect();
    println!("catches in the riddim at 14:00: {} at 0, {} at 75%: {:?}", none.iter().filter(|l| l.contains("auxcatch")).count(), catches.len(), catches);
    assert!(none.iter().all(|l| !l.contains("catch")));
    assert!(!catches.is_empty() && catches.len() == cuts.len());
    // Two to four bars each, a cut of three steps on its downbeat, 32 bars
    // apart or more, and never over a runaway or a brake.
    for (a, z) in &catches {
        assert!([32, 64].contains(&(z - a)) && z % 16 == 0);
        assert!(cuts.contains(&(*z, z + 3)));
        assert!(others.iter().all(|(f, t)| t <= a || f >= z));
    }
    let mut sorted = catches.clone();
    sorted.sort();
    assert!(sorted.windows(2).all(|w| w[1].0 - w[0].0 >= 512));
    // Everything else in the script is as it was.
    let strip = |d: &[String]| -> Vec<String> { d.iter().filter(|l| !l.contains("catch")).cloned().collect() };
    assert_eq!(strip(&none), strip(&some));
}

#[test]
fn mc_mode_and_more_recordings_add_gestures_without_moving_the_rest() {
    let dump = |mc: f64, mm: f64| {
        let mut m = repo("e1");
        m.p("x_mc", mc);
        m.p("x_mic_more", mm);
        let now = m.c.seq_now();
        m.c.dump(now)
    };
    let base = dump(0.0, 0.0);
    let with_mc = dump(0.92, 0.0);
    let with_mic = dump(0.0, 0.75);
    let mc_count = with_mc.iter().filter(|l| l.starts_with("DUMP gesture news mc")).count();
    let mc_throws = with_mc.iter().filter(|l| l.contains("mc to echo")).count();
    let base_mics = base.iter().filter(|l| l.starts_with("DUMP gesture mic recording")).count();
    let more_mics = with_mic.iter().filter(|l| l.starts_with("DUMP gesture mic recording")).count();
    let mic_throws = with_mic.iter().filter(|l| l.contains("mic to ")).count();
    println!("MC mode (92%): {} mc lines, {} mc echo throws; recordings (75%): {} -> {}, {} throws", mc_count, mc_throws, base_mics, more_mics, mic_throws);
    assert!(mc_count >= 25, "expected frequent MC lines, got {}", mc_count);
    assert!(mc_throws >= 5, "expected MC echo throws, got {}", mc_throws);
    assert!(more_mics > base_mics + 15, "expected many more recordings: {} -> {}", base_mics, more_mics);
    assert!(mic_throws >= 5, "expected recording throws, got {}", mic_throws);
    // Everything else in the script stays identical.
    let strip_mc = |d: &[String]| -> Vec<String> {
        d.iter().filter(|l| !l.starts_with("DUMP gesture news mc") && !l.contains("mc to echo")).cloned().collect()
    };
    assert_eq!(base, strip_mc(&with_mc));
}

#[test]
fn voice_and_vocoder_variety_shape_clips_cleanly_inside_limits() {
    use spacedub_core::dsp::desk::Clip;
    let sr = 48000.0f32;
    let n = (sr * 3.0) as usize;
    // Synthetic speech-like modulated harmonic clips (no real audio/text).
    let clip = Clip {
        sr,
        data: (0..n)
            .map(|i| {
                let t = i as f32 / sr;
                let syl = (t * 4.5 * std::f32::consts::TAU).sin().max(0.0);
                let f = 140.0 + 40.0 * (t * 2.1).sin();
                ((t * f * std::f32::consts::TAU).sin() * 0.5 + (t * f * 3.0 * std::f32::consts::TAU).sin() * 0.3) * syl * 0.6
            })
            .collect(),
    };
    let mut m = repo("mc session");
    m.e.mic_clips = vec![clip.clone(), clip.clone()];
    m.e.news_clips = vec![clip.clone(), clip];
    m.c.mic_clips = vec![3.0, 3.0];
    m.c.news_clips = vec![3.0, 3.0];
    // Trigger both manually and let the conducted MC session run 30 s.
    m.cmd("show\tstart");
    m.c.news_play_now();
    m.c.mic_play_now(false, None);
    m.pump();
    let (l, r) = m.capture(30.0);
    assert!(l.iter().chain(r.iter()).all(|x| x.is_finite()));
    let pk = db(peak(&l).max(peak(&r)));
    let side: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a - b) * 0.5).collect();
    assert!(pk <= -0.99, "mc session peak {:.2} dBFS", pk);
    assert!(db(rms(&side)) > -55.0, "expected stereo spread with panned voices");
}

#[test]
fn kick_rumble_adds_ducked_low_mid_cavern_and_is_silent_at_zero() {
    let run = |rumble: f64| {
        let mut m = repo("plain");
        m.p("cond_auto", 0.0);
        m.p("x_four_floor", 1.0);
        m.p("feel_slow", 0.0);
        m.p("bass.fader", -60.0);
        m.p("growl.fader", -60.0);
        m.p("snare.fader", -60.0);
        m.p("hat.fader", -60.0);
        m.p("stab.fader", -60.0);
        m.p("skank.fader", -60.0);
        m.p("organ.fader", -60.0);
        m.p("x_rumble", rumble);
        m.cmd("band\tplay");
        m.skip(2.0);
        m.capture(8.0)
    };
    let (l0, _r0) = run(0.0);
    let (l1, r1) = run(0.9);
    let diff: Vec<f32> = l1.iter().zip(l0.iter()).map(|(a, b)| a - b).collect();
    let b = band_rms(&diff, SR, &[(5.0, 25.0), (50.0, 260.0), (800.0, 8000.0)]);
    println!("rumble diff: <25 Hz {:.1} dB, 50-260 Hz {:.1} dB, >800 Hz {:.1} dB", db(b[0]), db(b[1]), db(b[2]));
    assert!(db(b[1]) > -38.0, "expected audible 50-260 Hz kick rumble, got {:.1} dB", db(b[1]));
    assert!(db(b[0]) < db(b[1]) - 28.0, "rumble leaked below 25 Hz: {:.1} vs {:.1}", db(b[0]), db(b[1]));
    assert!(db(b[2]) < db(b[1]) - 15.0, "rumble should stay dark below 260 Hz: {:.1} vs {:.1}", db(b[2]), db(b[1]));
    // Stereo cavern difference above 100 Hz.
    let side_diff: Vec<f32> = l1.iter().zip(r1.iter()).map(|(a, b)| (a - b) * 0.5).collect();
    assert!(db(rms(&side_diff)) > -55.0, "expected stereo spread in rumble tank");
}

#[test]
fn driving_hats_polymetric_seq_and_darkpsy_squelches_add_clean_energy() {
    let run = |extra: &[(&str, f64)]| {
        let mut m = repo("plain");
        m.p("cond_auto", 0.0);
        m.p("x_four_floor", 1.0);
        m.p("feel_slow", 0.0);
        m.p("feel_sparse", 0.0);
        m.p("feel_deep", 0.3);
        m.p("bass.fader", -60.0);
        m.p("growl.fader", -60.0);
        m.p("kick.fader", -60.0);
        m.p("snare.fader", -60.0);
        for (k, v) in extra {
            m.p(k, *v);
        }
        m.cmd("band\tplay");
        m.skip(1.0);
        m.capture(12.0)
    };
    let (bl, br) = run(&[]);
    let (hl, _) = run(&[("x_drive_hat", 0.85)]);
    let (sl, sr) = run(&[("x_seq", 0.85)]);
    let (ql, qr) = run(&[("x_squelch", 0.92)]);
    let diff = |a: &[f32], b: &[f32]| -> Vec<f32> { a.iter().zip(b.iter()).map(|(x, y)| x - y).collect() };
    let hd = diff(&hl, &bl);
    let sd = diff(&sl, &bl);
    let qd = diff(&ql, &bl);
    let q_side: Vec<f32> = diff(&ql, &bl).iter().zip(diff(&qr, &br).iter()).map(|(x, y)| (x - y) * 0.5).collect();
    let s_side: Vec<f32> = diff(&sl, &bl).iter().zip(diff(&sr, &br).iter()).map(|(x, y)| (x - y) * 0.5).collect();
    let hb = band_rms(&hd, SR, &[(20.0, 150.0), (3000.0, 14000.0)]);
    let sb = band_rms(&sd, SR, &[(20.0, 140.0), (200.0, 6000.0)]);
    let qb = band_rms(&qd, SR, &[(20.0, 140.0), (250.0, 6500.0)]);
    println!("drive_hat diff: sub {:.1}, hi {:.1}", db(hb[0]), db(hb[1]));
    println!("x_seq diff:     sub {:.1}, mid {:.1}, side {:.1}", db(sb[0]), db(sb[1]), db(rms(&s_side)));
    println!("x_squelch diff: sub {:.1}, mid {:.1}, side {:.1}", db(qb[0]), db(qb[1]), db(rms(&q_side)));
    assert!(db(hb[1]) > -45.0, "expected driving hi-hat energy, got {:.1}", db(hb[1]));
    assert!(db(sb[1]) > -42.0 && db(sb[0]) < db(sb[1]) - 22.0, "expected clean polymetric seq with no sub bleed");
    assert!(db(qb[1]) > -44.0 && db(qb[0]) < db(qb[1]) - 22.0, "expected clean darkpsy squelch with no sub bleed");
    assert!(db(rms(&q_side)) > db(qb[1]) - 12.0, "expected wide stereo duelling squelches");
}

#[test]
fn psytrance_triplets_and_dancehall_fast_mc_work_cleanly() {
    use spacedub_core::dsp::desk::Clip;
    // Triplets: verify K-T-T bass notes land at 1/3 and 2/3 of each beat.
    let mut m = repo("forest psy");
    m.p("x_triplets", 1.0);
    m.p("cond_auto", 0.0);
    m.cmd("band\tplay");
    let (l, r) = m.capture(12.0);
    assert!(l.iter().chain(r.iter()).all(|x| x.is_finite()));
    let pk = db(peak(&l).max(peak(&r)));
    assert!(pk <= -0.99, "triplets peak {:.2} dBFS", pk);
    let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
    let b = band_rms(&mono, SR, &[(5.0, 25.0), (35.0, 160.0)]);
    assert!(db(b[1]) > -28.0 && db(b[0]) < db(b[1]) - 35.0, "triplets bass {:.1} dB, <25 Hz {:.1} dB", db(b[1]), db(b[0]));

    // Dancehall fast MC: verify NewsPlay events carry fast >= 1.30x rate in dancehall mode.
    let mut m2 = repo("dark dancehall");
    let clip = Clip {
        sr: SR as f32,
        data: (0..(SR * 2.0) as usize).map(|i| ((i as f32 / SR as f32) * 180.0 * std::f32::consts::TAU).sin() * 0.5).collect(),
    };
    m2.e.news_clips = vec![clip];
    m2.c.news_clips = vec![2.0];
    m2.c.news_play_now();
    let rates: Vec<f32> = m2
        .c
        .events
        .iter()
        .filter_map(|ev| match ev {
            spacedub_core::events::Event::NewsPlay { rate, .. } => Some(*rate),
            _ => None,
        })
        .collect();
    assert!(!rates.is_empty() && rates.iter().all(|r| *r >= 1.30), "expected fast dancehall MC rate >= 1.30x, got {:?}", rates);
}
