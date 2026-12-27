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

fn machine() -> Machine {
    Machine::new(Config::new(SR, 0.0), 1798315200.0)
}
fn repo(preset: &str) -> Machine {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut cfg = Config::from_repo(&root, SR, -21600.0);
    cfg.preset_name = Some(preset.into());
    Machine::new(cfg, 1798315200.0)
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
