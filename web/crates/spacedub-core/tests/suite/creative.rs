//! MORE_CREATIVE_SOUNDS.md, measured in the sound: the desk's new machines
//! (`dsp/creative.rs`), the weird leads and the story's new moves give the
//! sub nothing and stay under the ceiling. What they write (the lead's
//! styles, the palettes, the evolving cell, the scales, the story's last
//! pass, the wildcard) is compared with SuperCollider's in `parity.rs`
//! (cases 71 to 80, passages 102 to 108).

use spacedub_core::analysis::{band_rms, db, peak};
use spacedub_core::machine::Machine;

const UNIX: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// (Under 100 Hz, under 25 Hz, the peak), all in dB, of `secs` of a
/// preset from `bar` with the dials given; and the peak a while after Stop.
pub fn take(preset: &str, sets: &[(&str, f64)], conductor: bool, bar: f64, secs: f64, sr: f64) -> (f64, f64, f64, f64) {
    take_after(preset, sets, conductor, bar, secs, sr, 12.0)
}
/// The same, with how long after Stop the last second is listened to.
pub fn take_after(preset: &str, sets: &[(&str, f64)], conductor: bool, bar: f64, secs: f64, sr: f64, after: f64) -> (f64, f64, f64, f64) {
    let mut cfg = crate::kept(&root(), sr, -21600.0).with("feel_gap", 1.0).with("x_between", 0.0).with("x_wander", 0.0).with("x_wander_move", 0.0);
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
    let (l, r) = m.capture(secs);
    m.cmd(if conductor { "show\tstop" } else { "band\tstop" });
    m.capture(after);
    let (tl, tr) = m.capture(1.0);
    assert!(l.iter().chain(r.iter()).all(|v| v.is_finite()), "{} with {:?}: not a number", preset, sets);
    let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
    let b = band_rms(&mono, sr, &[(0.0, 100.0), (0.0, 25.0)]);
    (db(b[0]), db(b[1]), db(peak(&l).max(peak(&r))), db(peak(&tl).max(peak(&tr))))
}

/// Each of the desk's new machines at full, by itself, on a techno with
/// the hands off: what is under 100 Hz is what it was (half a decibel:
/// the glue compressor hears the rest of the mix), and the mix leaves
/// under the limiter's ceiling.
#[test]
fn each_new_machine_at_full_leaves_the_sub_alone() {
    let cases: [&[(&str, f64)]; 12] = [
        &[("echo.pingpong", 1.0)],
        // (The first repeat on the other side and the pad's sides need
        // something off the middle.)
        &[("echo.pingpong", 1.0), ("x_spread", 1.0), ("x_stereo_move", 1.0), ("x_pad", 1.0)],
        &[("x_stereo_move", 1.0)],
        &[("x_spectral_pan", 1.0)],
        &[("x_space_chop", 1.0)],
        &[("x_resonator", 1.0)],
        &[("x_fx_listen", 1.0)],
        &[("x_tape_age", 1.0)],
        &[("x_vocode_inst", 1.0), ("x_vocode_src", 0.5)],
        &[("x_vocode_inst", 1.0), ("x_vocode_src", 0.9)],
        &[("x_glitch_catch", 1.0)],
        &[("x_stereo_story", 1.0)],
    ];
    let (rest, fulls) = crate::both(|| take("techno", &[], false, 40.0, 12.0, 48000.0), || crate::par(&cases, |sets| take("techno", sets, false, 40.0, 12.0, 48000.0)));
    for (sets, full) in cases.into_iter().zip(fulls) {
        println!("{:?}: under 100 Hz {:.2} dB ({:.2} at rest), under 25 Hz {:.1} ({:.1}), peak {:.2}", sets, full.0, rest.0, full.1, rest.1, full.2);
        assert!((full.0 - rest.0).abs() <= 0.5, "{:?}: {:.2} dB under 100 Hz, {:.2} at rest", sets, full.0, rest.0);
        assert!(full.1 <= rest.1 + 1.0 || full.1 < -60.0, "{:?}: {:.1} dB under 25 Hz, {:.1} at rest", sets, full.1, rest.1);
        assert!(full.2 <= spacedub_core::safety::LIM_DB + 0.01, "{:?}: peak {:.2}", sets, full.2);
    }
}

/// Everything of the spec at once and at full, with the story on, on four
/// presets: the mix leaves under the ceiling, the sub has no more than at
/// rest (a decibel: the story moves what plays), nothing is there under
/// 25 Hz that was not, and Stop is silence.
#[test]
#[ignore = "extended"]
fn every_new_dial_at_full_keeps_the_sub_and_the_ceiling() {
    let all: Vec<(&str, f64)> = vec![
        ("x_lead_weird", 0.1), ("x_lead_style", 0.25), ("x_lead_rough", 1.0), ("x_melodica", 1.0),
        ("echo.pingpong", 1.0), ("x_stereo_move", 1.0), ("x_stereo_story", 1.0), ("x_spectral_pan", 1.0),
        ("x_space_chop", 1.0), ("x_resonator", 1.0), ("x_glitch_catch", 1.0), ("x_fx_listen", 1.0), ("x_tape_age", 1.0),
        ("x_vocode_inst", 1.0), ("x_vocode_src", 0.5), ("x_spotlight", 1.0), ("x_relay", 1.0), ("x_volume_story", 1.0),
        ("x_plot_twist", 1.0), ("x_world_rhythm", 0.6), ("x_mutate", 1.0), ("x_exotic_scale", 0.33), ("x_wildcard", 1.0),
    ];
    // (Every case side by side, and a preset at rest once for a rate: it
    // was rendered again beside each of the six weird leads.)
    let mut places: Vec<(&str, f64, f64)> = Vec::new();
    let mut cases: Vec<(usize, f64)> = Vec::new();
    for (preset, bar) in [("techno", 24.0), ("dub plate", 40.0), ("jungle dub", 24.0), ("grime", 24.0)] {
        for sr in [48000.0, 44100.0] {
            if sr != 48000.0 && preset != "techno" {
                continue;
            }
            places.push((preset, bar, sr));
            for weird in [0.1, 0.25, 0.42, 0.58, 0.75, 0.95] {
                if weird != 0.1 && preset != "techno" {
                    continue;
                }
                cases.push((places.len() - 1, weird));
            }
        }
    }
    // (Twenty seconds after Stop where the other tests listen at twelve:
    // the echo's tail after a hit of the world rhythm is at -70 dB after
    // twelve, -93 after eighteen and nothing after forty-five, measured
    // 2027-01-02 on `techno`. It is a tail dying away, and what is asked
    // is that Stop ends in silence.)
    let (rests, fulls) = crate::both(
        || crate::par(&places, |&(preset, bar, sr)| take_after(preset, &[], true, bar, 50.0, sr, 20.0)),
        || {
            crate::par(&cases, |&(place, weird)| {
                let (preset, bar, sr) = places[place];
                let mut sets = all.clone();
                sets[0].1 = weird;
                take_after(preset, &sets, true, bar, 50.0, sr, 20.0)
            })
        },
    );
    for ((place, weird), full) in cases.iter().zip(fulls) {
        let ((preset, _, sr), rest) = (places[*place], rests[*place]);
        println!("{} at {} Hz, weird lead {}: under 100 Hz {:.1} dB at full, {:.1} at rest; under 25 Hz {:.1} and {:.1}; peak {:.2}; after Stop {:.0} dB ({:.0} at rest)", preset, sr, weird, full.0, rest.0, full.1, rest.1, full.2, full.3, rest.3);
        assert!(full.0 <= rest.0 + 1.0, "{} at {}: {:.1} dB under 100 Hz, {:.1} at rest", preset, sr, full.0, rest.0);
        assert!(full.1 <= rest.1 + 1.0 || full.1 < -60.0, "{} at {}: {:.1} dB under 25 Hz, {:.1} at rest", preset, sr, full.1, rest.1);
        assert!(full.2 <= spacedub_core::safety::LIM_DB + 0.01);
        assert!(full.3 < -80.0 || full.3 <= rest.3 + 3.0, "{} at {}: {:.0} dB a while after Stop, {:.0} at rest", preset, sr, full.3, rest.3);
    }
}
