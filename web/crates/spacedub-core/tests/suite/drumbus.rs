//! The drum bus (`x_drum_squash`, `x_drum_drive`, `x_drum_snap`: one drive
//! and one compressor over the kick's, the snare's, the hat's and the hand
//! drums' strips) and the melodica mellowed (`x_melodica_mellow`), measured
//! in the sound. Neither moves a note, so there is nothing of them in
//! `parity.rs`.

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Config;
use spacedub_core::dsp::band::{Band, Cx};
use spacedub_core::dsp::desk::{DrumBus, Stereo, DRUM_REF, ZERO};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::{ctl, note_args, np, voice};
use spacedub_core::machine::Machine;
use spacedub_core::prng::Xo;

const SR: f64 = 48000.0;
const UNIX: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// A drum of a sort: a tone at 180 Hz that dies away in a tenth of a
/// second, every half second at `loud`, and one at `quiet` between each
/// two. Four seconds.
fn hits(loud: f32, quiet: f32) -> Vec<f32> {
    (0..(4.0 * SR) as usize)
        .map(|i| {
            let t = i as f64 / SR;
            let at = |t0: f64, a: f32| if t >= t0 { a * ((-(t - t0) / 0.03).exp() * (2.0 * std::f64::consts::PI * 180.0 * (t - t0)).sin()) as f32 } else { 0.0 };
            let beat = (t / 0.5).floor() * 0.5;
            at(beat, loud) + at(beat + 0.25, quiet) * if t >= beat + 0.25 { 1.0 } else { 0.0 }
        })
        .collect()
}
/// `dry` across the bus with the three dials set: what the desk has after
/// it (the drums as they went in, and what the bus added).
fn bus(dry: &[f32], squash: f32, drive: f32, snap: f32) -> Vec<f32> {
    let mut c = ctl::defaults();
    c[ctl::DB_SQUASH] = squash;
    c[ctl::DB_DRIVE] = drive;
    c[ctl::DB_SNAP] = snap;
    let mut b = DrumBus::new(SR as f32);
    let mut out = Vec::new();
    for blk in dry.chunks_exact(SUB) {
        let mut drums: Stereo = ZERO;
        drums[0].copy_from_slice(blk);
        drums[1].copy_from_slice(blk);
        let mut desk = drums;
        if b.wanted(&c) {
            b.process(&drums, &mut desk, &c);
        }
        out.extend_from_slice(&desk[0]);
    }
    out
}
/// The loud hits' and the quiet hits' levels over the last two seconds:
/// the 60 ms from 20 ms after each begins (its body, not its front).
fn bodies(x: &[f32]) -> (f64, f64) {
    let part = |off: f64| -> f64 {
        let mut v = Vec::new();
        for k in 4..8 {
            let a = ((k as f64 * 0.5 + off + 0.02) * SR) as usize;
            v.extend_from_slice(&x[a..a + (0.06 * SR) as usize]);
        }
        db(rms(&v))
    };
    (part(0.0), part(0.25))
}

/// With both dials at 0 the bus is not run and the desk has the drums as
/// they were, whatever Snap is at; and a preset played with Snap moved is
/// the same sound, sample for sample.
#[test]
fn at_rest_the_bus_adds_nothing() {
    let dry = hits(DRUM_REF, 0.02);
    assert!(bus(&dry, 0.0, 0.0, 1.0) == dry);
    let play = |sets: &[(&str, f64)]| {
        let mut cfg = Config::from_repo(&root(), SR, -21600.0);
        cfg.preset_name = Some("hip hop".into());
        let mut m = Machine::new(cfg, UNIX);
        m.p("x_drum_squash", 0.0);
        m.p("x_drum_drive", 0.0);
        for (k, v) in sets {
            m.p(k, *v);
        }
        m.cmd("show\tstart");
        m.skip(2.0);
        m.capture(12.0)
    };
    let a = play(&[]);
    assert!(db(rms(&a.0)) > -50.0);
    assert!(a == play(&[("x_drum_snap", 1.0)]), "Drum snap alone moved the sound");
    assert!(a != play(&[("x_drum_squash", 0.5)]), "Drum squash is not heard");
    assert!(a != play(&[("x_drum_drive", 0.5)]), "Drum drive is not heard");
}

/// Squash: hits at the reference level with hits 26 dB under them between.
/// At full the loud ones' bodies are within 4 dB of where they were and
/// the quiet ones come up by 9 dB or more, so the two are 9 dB or more
/// nearer; at half, by about half of that. Nothing leaves the bus over its
/// ceiling (3.5 dB over the reference), whatever Snap lets through. A
/// slower Snap lets more of the front through (a decibel of this tone's,
/// which has no click on it; more of a drum's).
#[test]
fn the_squash_holds_the_hits_and_lifts_what_is_between() {
    let dry = hits(DRUM_REF, DRUM_REF * 0.05);
    let (l0, q0) = bodies(&dry);
    let mut last = 0.0;
    for sq in [0.25, 0.5, 1.0] {
        let wet = bus(&dry, sq, 0.0, 0.3);
        let (l, q) = bodies(&wet);
        println!("squash {:.0}%: the loud hits' bodies {:+.1} dB, the quiet hits' {:+.1} dB, the loudest sample {:.1} dB against {:.1}", sq * 100.0, l - l0, q - q0, db(peak(&wet)), db(peak(&dry)));
        assert!((l - l0).abs() < 4.0, "squash {}: the loud hits moved {:.1} dB", sq, l - l0);
        assert!((q - q0) - (l - l0) > last + 1.0, "squash {}: the quiet hits are no nearer the loud", sq);
        last = (q - q0) - (l - l0);
        assert!(peak(&wet) <= DRUM_REF as f64 * 1.5 + 1e-6);
    }
    assert!(last >= 9.0, "at full the quiet hits are only {:.1} dB nearer the loud", last);
    // (The front: the loudest sample of the first 10 ms of a hit.)
    let front = |x: &[f32]| peak(&x[(3.0 * SR) as usize..(3.01 * SR) as usize]);
    let (shut, open) = (front(&bus(&dry, 1.0, 0.0, 0.0)), front(&bus(&dry, 1.0, 0.0, 1.0)));
    println!("at full, the front of a hit: {:.1} dB with Snap at 0, {:.1} dB at 100%, {:.1} dry", db(shut), db(open), db(front(&dry)));
    assert!(db(open) > db(shut) + 0.5);
    // And hits four times the reference (every drum's fader at the top):
    // still under the ceiling.
    let hot = bus(&hits(DRUM_REF * 4.0, DRUM_REF), 1.0, 0.0, 1.0);
    assert!(peak(&hot) <= DRUM_REF as f64 * 1.5 + 1e-6 && hot.iter().all(|x| x.is_finite()));
}

/// Drive: the loud hits come down and are flat on top, the quiet ones
/// come up, and nothing is louder than it went in at the reference.
#[test]
fn the_drive_flattens_the_hits_and_lifts_the_quiet() {
    let dry = hits(DRUM_REF, DRUM_REF * 0.05);
    let (l0, q0) = bodies(&dry);
    let mut was = (0.0, 0.0);
    for dr in [0.2, 0.5, 1.0] {
        let wet = bus(&dry, 0.0, dr, 0.3);
        let (l, q) = bodies(&wet);
        // (Odd harmonics of the hit's 180 Hz: what a clipper adds.)
        let h = band_rms(&wet, SR, &[(100.0, 300.0), (480.0, 1000.0)]);
        println!("drive {:.0}%: the loud hits' bodies {:+.1} dB, the quiet hits' {:+.1} dB, the loudest sample {:+.1} dB, 480 Hz to 1 kHz {:.1} dB under the tone", dr * 100.0, l - l0, q - q0, db(peak(&wet)) - db(peak(&dry)), db(h[0]) - db(h[1]));
        assert!(q - q0 > was.1 && l - l0 < q - q0 && peak(&wet) < peak(&dry));
        was = (l - l0, q - q0);
    }
    assert!(was.1 > 5.0 && was.1 < 7.0, "at full the quiet is {:.1} dB up", was.1);
}

/// On the presets that have the bus up, with Squash and Drive at their
/// most and the drums' faders at the top: the sub sees no more than with
/// the bus at rest (half a decibel at the most, under 160 Hz), and the
/// mix leaves under the limiter's ceiling.
#[test]
#[ignore = "extended"]
fn the_bus_at_its_most_gives_the_sub_no_more() {
    for preset in ["hip hop", "jungle dub", "tech house", "grime"] {
        let play = |x: f64| {
            let mut cfg = Config::from_repo(&root(), SR, -21600.0).with("feel_gap", 1.0);
            cfg.preset_name = Some(preset.into());
            let mut m = Machine::new(cfg, UNIX);
            for f in ["kick.fader", "snare.fader", "hat.fader", "perc.fader"] {
                m.p(f, 6.0);
            }
            m.p("x_drum_squash", x);
            m.p("x_drum_drive", x);
            m.p("x_drum_snap", 1.0);
            m.c.goto_bar(20.0);
            m.cmd("show\tstart");
            let (l, r) = m.capture(60.0);
            assert!(l.iter().chain(r.iter()).all(|v| v.is_finite()));
            let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
            (db(band_rms(&mono, SR, &[(0.0, 160.0)])[0]), db(peak(&l).max(peak(&r))))
        };
        let (rest, most) = (play(0.0), play(1.0));
        println!("{} with the drums' faders at the top: under 160 Hz {:.1} dB with the bus at its most, {:.1} at rest; peaks {:.2} and {:.2}", preset, most.0, rest.0, most.1, rest.1);
        assert!(most.0 <= rest.0 + 0.5, "{}: under 160 Hz {:.1} dB with the bus, {:.1} without", preset, most.0, rest.0);
        assert!(most.1 <= spacedub_core::safety::LIM_DB + 0.01);
    }
}

/// One note of the melodica, alone: a second of A4.
fn melodica(mellow: f32) -> Vec<f32> {
    let mut rng = Xo::new(11);
    let mut band = Band::new(SR as f32, &mut rng);
    band.mellow = mellow;
    let mut cx = Cx { sr: SR as f32, isr: 1.0 / SR as f32, lowest: 36.7, rng: &mut rng };
    let mut p = note_args();
    p[np::FREQ] = 440.0;
    p[np::DUR] = 0.6;
    p[np::AMP] = 0.4;
    band.note(voice::MELODICA, &p, 0, &mut cx);
    let mut l = Vec::new();
    for _ in 0..(1.5 * SR) as usize / SUB {
        let mut bus = [[[0.0f32; SUB]; 2]; 15];
        let mut live = [false; 15];
        band.render(&mut bus, &mut live, &mut cx);
        l.extend_from_slice(&bus[9][0]);
    }
    l
}

/// The melodica mellowed: quieter (8 dB at full, 5 at 70%), with 5 dB less
/// above 2 kHz for what it has under it, and a slower front. At 0 the
/// dial is not in the sound.
#[test]
fn the_mellow_melodica_is_darker_slower_and_quieter() {
    let dry = melodica(0.0);
    let mut was = (db(rms(&dry)), 0.0);
    let tilt = |x: &[f32]| {
        let b = band_rms(x, SR, &[(250.0, 2000.0), (2000.0, 8000.0)]);
        db(b[1]) - db(b[0])
    };
    was.1 = tilt(&dry);
    let (lv0, tilt0) = was;
    // (The front: how long until the note is at half its loudest.)
    let front = |x: &[f32]| x.iter().position(|v| v.abs() as f64 >= 0.5 * peak(x)).unwrap() as f64 / SR * 1000.0;
    for m in [0.35, 0.7, 1.0] {
        let x = melodica(m);
        println!("mellow {:.0}%: {:+.1} dB; above 2 kHz {:.1} dB under what is below it ({:.1} at rest); at half its loudest after {:.0} ms ({:.0})", m * 100.0, db(rms(&x)) - lv0, -tilt(&x), -tilt0, front(&x), front(&dry));
        assert!(db(rms(&x)) < was.0 && tilt(&x) < was.1);
        was = (db(rms(&x)), tilt(&x));
    }
    assert!(lv0 - was.0 > 3.0 && lv0 - was.0 < 9.0, "at full it is {:.1} dB quieter", lv0 - was.0);
    assert!(tilt0 - was.1 > 5.0, "at full only {:.1} dB less above 2 kHz", tilt0 - was.1);
    assert!(front(&melodica(1.0)) > front(&dry) + 10.0);
}
