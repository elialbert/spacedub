//! The five parts MORE_CREATIVE_SOUNDS.md's section 14 had left, built on
//! 2027-01-01, each with a dial that rests at 0: the bass's ripple on the
//! tunnel and the chords' phaser (`x_listen_ripple`), the glitch catch
//! that leaves the kick and the bass (`x_glitch_spare`), a relay of the
//! acid line or the vocoder (`x_relay_wide`), just intonation on the sigh
//! and the swarm (`x_just`), and the stereo story on a choir's bloom and
//! the wash (`x_stereo_blooms`). What the relay writes is compared with
//! SuperCollider's in `parity.rs` (cases 99 to 101, passage 120).

use spacedub_core::analysis::{db, rms};
use spacedub_core::dsp::creative::Glitch;
use spacedub_core::dsp::desk::{Stereo, ZERO};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::ctl;
use spacedub_core::machine::Machine;

const UNIX: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `secs` of a preset from `bar`, the two sides.
fn clip(preset: &str, sets: &[(&str, f64)], conductor: bool, bar: f64, secs: f64) -> (Vec<f32>, Vec<f32>) {
    let mut cfg = crate::kept(&root(), 48000.0, -21600.0).with("feel_gap", 1.0).with("x_between", 0.0).with("x_wander", 0.0).with("x_wander_move", 0.0);
    cfg.preset_name = Some(preset.into());
    let mut m = Machine::new(cfg, UNIX);
    for (k, v) in sets {
        m.p(k, *v);
    }
    m.c.goto_bar(bar);
    if conductor {
        m.cmd("show\tstart");
    } else {
        m.p("cond_auto", 0.0);
        m.cmd("band\tplay");
    }
    m.capture(secs)
}

/// How far two clips are apart, in dB under the first.
fn apart(a: &(Vec<f32>, Vec<f32>), b: &(Vec<f32>, Vec<f32>)) -> f64 {
    let d: Vec<f32> = a.0.iter().zip(b.0.iter()).chain(a.1.iter().zip(b.1.iter())).map(|(x, y)| x - y).collect();
    let all: Vec<f32> = a.0.iter().chain(a.1.iter()).copied().collect();
    db(rms(&d)) - db(rms(&all))
}

/// Each switch does something where its dial is up, and each is under the
/// ceiling with the sub where it was.
#[test]
fn each_of_the_five_is_heard_and_keeps_the_sub() {
    // (What is needed for it to be heard; the switch; with the hands on;
    // from which bar, for how many seconds. The relay's first hold is in
    // bars 24 to 32 and the wash is the last eight bars, from the 184th.)
    let cases: [(&[(&str, f64)], &str, bool, f64, f64); 5] = [
        (&[("x_fx_listen", 1.0), ("x_tunnel", 0.7), ("x_phase_chords", 0.6)], "x_listen_ripple", false, 24.0, 10.0),
        (&[("x_glitch_catch", 1.0)], "x_glitch_spare", false, 44.0, 30.0),
        (&[("x_relay", 1.0), ("x_seq", 0.8), ("x_melodica", 1.0)], "x_relay_wide", true, 22.0, 20.0),
        (&[("x_melodica", 1.0), ("x_lead_weird", 1.0), ("x_sigh", 1.0)], "x_just", true, 16.0, 20.0),
        (&[("x_stereo_story", 1.0)], "x_stereo_blooms", true, 180.0, 16.0),
    ];
    crate::par(&cases, |&(base, key, cond, bar, secs)| {
        let mut on: Vec<(&str, f64)> = base.to_vec();
        on.push((key, 1.0));
        // (Techno has some of the five up since 2027-01-01.)
        let mut off: Vec<(&str, f64)> = base.to_vec();
        off.push((key, 0.0));
        let (a, b) = crate::both(|| clip("techno", &off, cond, bar, secs), || clip("techno", &on, cond, bar, secs));
        let far = apart(&a, &b);
        let pk = db(b.0.iter().chain(b.1.iter()).fold(0.0f32, |m, v| m.max(v.abs())) as f64);
        println!("{}: {:.1} dB under the clip apart, peak {:.2}", key, far, pk);
        assert!(b.0.iter().chain(b.1.iter()).all(|v| v.is_finite()), "{}: not a number", key);
        assert!(far > -70.0, "{} changes nothing ({:.1} dB)", key, far);
        assert!(pk <= spacedub_core::safety::LIM_DB + 0.01, "{}: peak {:.2}", key, pk);
        let sub = |x: &(Vec<f32>, Vec<f32>)| {
            let mono: Vec<f32> = x.0.iter().zip(x.1.iter()).map(|(p, q)| (p + q) * 0.5).collect();
            db(spacedub_core::analysis::band_rms(&mono, 48000.0, &[(0.0, 100.0)])[0])
        };
        assert!((sub(&a) - sub(&b)).abs() <= 1.0, "{}: {:.2} dB under 100 Hz, {:.2} without", key, sub(&b), sub(&a));
    });
}

/// The glitch catch with the spare on: what the kick and the bass put on
/// the desk comes out of a catch as it went in, and the rest is replaced.
#[test]
fn a_spared_strip_plays_on_through_a_catch() {
    let sr = 48000.0f32;
    let mut out = [0.0f64; 2];
    for (n, spare) in [0.0f32, 1.0].iter().enumerate() {
        let mut g = Glitch::new(sr);
        let mut c = vec![0.0f32; ctl::N];
        c[ctl::GL_SPARE] = *spare;
        c[ctl::GL_LEN] = 0.1;
        c[ctl::GL_REPS] = 4.0;
        c[ctl::GL_MODE] = 2.0;
        let (mut t, mut worst) = (0usize, 0.0f64);
        for blk in 0..((sr as usize) / SUB) {
            // (A tone that moves, so that a repeat is not what is there.)
            let mut ex: Stereo = ZERO;
            for k in 0..SUB {
                let x = (t as f32 * t as f32 * 2e-6).sin() * 0.5;
                ex[0][k] = x;
                ex[1][k] = x;
                t += 1;
            }
            let mut io = ex;
            if blk == 400 {
                c[ctl::GL_ID] = 1.0;
            }
            g.process(&mut io, &ex, true, &c, sr);
            if blk > 400 && blk < 650 {
                for k in 0..SUB {
                    worst = worst.max((io[0][k] - ex[0][k]).abs() as f64);
                }
            }
        }
        out[n] = worst;
    }
    println!("furthest from what went in, in a catch: {:.4} not spared, {:.6} spared", out[0], out[1]);
    assert!(out[0] > 0.05, "the catch did nothing: {}", out[0]);
    assert!(out[1] < 1e-3, "a spared strip was changed by {}", out[1]);
}
