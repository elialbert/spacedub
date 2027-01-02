//! New ground, batch 2 (`docs/NEW_GROUND_PLAN.md`): the chorus, the
//! ensemble and the flanger on the chord strips (`x_chorus`,
//! `x_chorus_kind`), measured. The effect moves no note, so `parity.rs`
//! has nothing new; that it is not there at 0 is the first test here.

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Controller;
use spacedub_core::dsp::desk::{Chorus, Stereo, ZERO};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::{ctl, np, voice, NoteArgs, BAND, FX};
use spacedub_core::machine::Machine;
use spacedub_core::params::parse_tuning;
use spacedub_core::prng::Xo;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;
/// The kind dial's three places.
const KINDS: [(&str, f32); 3] = [("chorus", 0.0), ("ensemble", 0.5), ("flanger", 1.0)];

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn repo(preset: &str) -> Machine {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
    cfg.preset_name = Some(preset.into());
    Machine::new(cfg, UNIX)
}
fn tuning(name: &str) -> spacedub_core::params::Tuning {
    parse_tuning(&std::fs::read_to_string(root().join(format!("web/crates/spacedub-core/tests/fixtures/presets/{}.yaml", name))).unwrap())
}

/// A chorus on its own, fed by `src` (the same on both sides) for
/// `seconds` after two to settle: what went in, and the two sides out.
/// `bar` is the riddim's bar in seconds, which the flanger sweeps by.
fn through(mix: f32, kind: f32, bar: f32, seconds: f64, mut src: impl FnMut(usize) -> f32) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut c = ctl::defaults();
    c[ctl::CH_MIX] = mix;
    c[ctl::CH_KIND] = kind;
    c[ctl::CH_BAR] = bar;
    let mut ch = Chorus::new(SR as f32);
    let (mut dry, mut l, mut r) = (Vec::new(), Vec::new(), Vec::new());
    for b in 0..((seconds + 2.0) * SR) as usize / SUB {
        let mut io: Stereo = ZERO;
        for i in 0..SUB {
            let v = src(b * SUB + i);
            io[0][i] = v;
            io[1][i] = v;
        }
        let d = io[0];
        ch.process(&mut io, true, &c);
        if b >= (2.0 * SR) as usize / SUB {
            dry.extend_from_slice(&d);
            l.extend_from_slice(&io[0]);
            r.extend_from_slice(&io[1]);
        }
    }
    (dry, l, r)
}
fn noise(mix: f32, kind: f32) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut rng = Xo::new(7);
    through(mix, kind, 0.25, 30.0, move |_| rng.bi() * 0.05)
}
fn tone(mix: f32, kind: f32, hz: f64, bar: f32, seconds: f64) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    through(mix, kind, bar, seconds, move |n| ((n as f64 * hz * std::f64::consts::TAU / SR).sin() * 0.05) as f32)
}
/// The loudest and the quietest twentieth of a second, in dB against `re`.
fn swing(x: &[f32], re: f64) -> (f64, f64) {
    let lv: Vec<f64> = x.chunks(2400).filter(|c| c.len() == 2400).map(|c| db(rms(c)) - re).collect();
    (lv.iter().cloned().fold(f64::MIN, f64::max), lv.iter().cloned().fold(f64::MAX, f64::min))
}

/// At 0 the bus is not touched, whatever the kind; and with the dial up
/// noise comes out as loud as it went in, in every kind, with the bottom
/// left alone and the two sides no longer the same.
#[test]
fn noise_comes_out_as_loud_as_it_went_in() {
    for (name, kind) in KINDS {
        let (dry, l, r) = noise(0.0, kind);
        assert!(dry == l && dry == r, "{}: at 0 the strip is not what it was", name);
        for mix in [0.25, 0.5, 1.0] {
            let (dry, l, r) = noise(mix, kind);
            let low = |x: &[f32]| db(band_rms(x, SR, &[(20.0, 110.0)])[0]);
            let sub = |x: &[f32]| db(band_rms(x, SR, &[(20.0, 80.0)])[0]);
            let side: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a - b) * 0.5).collect();
            let band = [(200.0, 8000.0)];
            let width = db(band_rms(&side, SR, &band)[0]) - db(band_rms(&l, SR, &band)[0]);
            let (dl, dr, dlow) = (db(rms(&l)) - db(rms(&dry)), db(rms(&r)) - db(rms(&dry)), low(&l) - low(&dry));
            println!("{} at {:.0}%: noise {:+.2} dB left, {:+.2} right; under 110 Hz {:+.2}, under 80 Hz {:+.2}; side against one side {:.1} dB; peak {:.3}", name, mix * 100.0, dl, dr, dlow, sub(&l) - sub(&dry), width, peak(&l));
            // (The half a decibel lost at 100% is the top octave of white
            // noise, which a delay line read between its samples dulls.)
            assert!(dl.abs() <= 0.7 && dr.abs() <= 0.7, "{} at {}: the level moved by {:.2} and {:.2} dB", name, mix, dl, dr);
            assert!(dlow.abs() <= 0.3 && (sub(&l) - sub(&dry)).abs() <= 0.1, "{} at {}: under 110 Hz moved by {:.2} dB", name, mix, dlow);
            assert!(width > -30.0, "{} at {}: it is mono", name, mix);
            assert!(l.iter().chain(r.iter()).all(|x| x.is_finite()));
        }
    }
}

/// What a steady tone does in each kind. The chorus and the ensemble move
/// it up and down as the delayed copies come into step and out; the most a
/// tone can gain is 3 dB with the chorus, 5.7 with the ensemble and 6.5
/// with the flanger's feedback, at 100%. At 45% (`lovers rock`) the chorus
/// is gentler, and still plain: the dial goes by its root. A tone under 160 Hz is never louder, and loses under a decibel.
#[test]
fn a_steady_tone_swells_and_thins_and_never_by_more_than_it_should() {
    // (A bar of a quarter of a second: the flanger goes there and back in
    // two seconds, and a tone at 1 kHz passes a peak and a trough.)
    let most = [3.0, 5.7, 6.5];
    let (mut tops, mut dips) = ([0.0f64; 3], [0.0f64; 3]);
    for (i, (name, kind)) in KINDS.iter().enumerate() {
        for hz in [400.0, 1000.0, 2500.0] {
            let (dry, l, r) = tone(1.0, *kind, hz, 0.25, 24.0);
            let re = db(rms(&dry));
            let (hi, lo) = swing(&l, re);
            let (hi_r, _) = swing(&r, re);
            println!("{} at 100%, {} Hz: the loudest twentieth of a second {:+.1} dB (right {:+.1}), the quietest {:+.1}; over the whole {:+.2}", name, hz, hi, hi_r, lo, db(rms(&l)) - re);
            assert!(hi <= most[i] + 0.15 && hi_r <= most[i] + 0.15, "{} at {} Hz: a tone came out {:.2} dB up", name, hz, hi.max(hi_r));
            tops[i] = tops[i].max(hi);
            dips[i] = dips[i].min(lo);
        }
        // (Not at every pitch: the ensemble's three lines all but cancel
        // each other at some, and a tone there only thins.)
        assert!(tops[i] > 1.5 && dips[i] < -3.0, "{} does not move a tone: {:+.1} to {:+.1}", name, dips[i], tops[i]);
    }
    // The flanger's feedback is what takes it past the chorus's 3 dB.
    assert!(tops[2] > tops[0] + 2.0, "the flanger has no feedback: {:.1} against the chorus's {:.1}", tops[2], tops[0]);
    let (dry, l, _) = tone(0.45, 0.0, 1000.0, 2.5, 24.0);
    let (hi, lo) = swing(&l, db(rms(&dry)));
    println!("chorus at 45%, 1 kHz: {:+.1} to {:+.1} dB", lo, hi);
    // (The delayed copy 5 dB under the dry: 2.7 dB up when they meet, 9
    // down when they part.)
    assert!(hi > 2.2 && hi < 2.9 && lo < -6.0 && lo > -9.5);
    for (name, kind) in KINDS {
        let (dry, l, _) = tone(1.0, kind, 100.0, 0.25, 12.0);
        let (hi, lo) = swing(&l, db(rms(&dry)));
        println!("{} at 100%, 100 Hz: {:+.2} to {:+.2} dB", name, lo, hi);
        // (Never up; down by what the split still has of it in its top half.)
        assert!(hi < 0.3 && lo > -1.0, "{}: a tone at 100 Hz moved by {:+.2} to {:+.2}", name, lo, hi);
    }
}

/// The flanger's sweep is eight bars of the riddim there and back: with a
/// bar of half a second a tone's level comes round every four seconds, and
/// with a bar of a second every eight.
#[test]
fn the_flanger_sweeps_over_eight_bars() {
    for bar in [0.5f32, 1.0] {
        let period = (bar as f64 * 8.0 * 20.0) as usize;
        let (_, l, _) = tone(1.0, 1.0, 1000.0, bar, bar as f64 * 8.0 * 5.0);
        let lv: Vec<f64> = l.chunks(2400).filter(|c| c.len() == 2400).map(|c| db(rms(c))).collect();
        // Against itself one sweep later, and half a sweep later.
        let apart = |lag: usize| (0..lv.len() - lag).map(|i| (lv[i] - lv[i + lag]).abs()).sum::<f64>() / (lv.len() - lag) as f64;
        println!("flanger, a bar of {} s: a twentieth of a second differs from the one {} s later by {:.2} dB, from the one {} s later by {:.2}", bar, bar * 8.0, apart(period), bar * 4.0, apart(period / 2));
        assert!(apart(period) < 0.3 && apart(period / 2) > 1.0);
    }
}

/// Twelve seconds of one strip of `melodic` alone and dry, the conductor
/// off, with the pad on the organ.
fn solo(strip: &str, sets: &[(&str, f64)]) -> (Vec<f32>, Vec<f32>) {
    let mut m = repo("melodic");
    // (`melodic` has the chorus up since 2026-12-30: it starts from none.)
    // (And without the bass's wander, which it has since 2027-01-01: the
    // riddim these levels were taken on.)
    for (k, v) in [("cond_auto", 0.0), ("feel_sparse", 0.0), ("x_pad", 0.6), ("x_phase_chords", 0.0), ("x_chorus", 0.0), ("x_bass_free", 0.0), ("x_bass_turn", 0.0), ("x_bass_notes", 0.0)] {
        m.p(k, v);
    }
    for n in BAND.iter().chain(FX.iter()) {
        m.p(&format!("{}.fader", n), if *n == strip { 0.0 } else { -60.0 });
    }
    for (k, v) in sets {
        m.p(k, *v);
    }
    m.cmd("band\tplay");
    m.skip(1.0);
    m.capture(12.0)
}

/// It is on the stab, the skank and the organ (the melodica's test is the
/// next one) and on nothing else: the bass, the kick, the snare and the
/// hat with the dial at full are sample for sample what they were. On the
/// three it changes the sound, leaves the level within a decibel and a
/// half, and adds nothing under 160 Hz.
#[test]
fn the_chorus_is_on_the_chord_strips_and_no_others() {
    let dry = crate::both(
        || {
            crate::par(&["bass", "kick", "snare", "hat"], |&strip| {
                let (a, b) = crate::both(|| solo(strip, &[]), || solo(strip, &[("x_chorus", 1.0), ("x_chorus_kind", 1.0)]));
                assert!(a == b, "the chorus reached the {}", strip);
            })
        },
        || crate::par(&["stab", "skank", "organ"], |&strip| (solo(strip, &[]), solo(strip, &[("x_chorus_kind", 1.0)]), crate::par(&KINDS, |(_, kind)| solo(strip, &[("x_chorus", 1.0), ("x_chorus_kind", *kind as f64)])))),
    )
    .1;
    for (strip, (a, kind_alone, wet)) in ["stab", "skank", "organ"].into_iter().zip(dry) {
        println!("{} alone: {:.1} dB", strip, db(rms(&a.0)));
        assert!(db(rms(&a.0)) > -70.0, "the {} is silent: nothing was tested", strip);
        // (The kind alone, with the amount at 0, is nothing.)
        assert!(a == kind_alone, "{}: the kind dial alone moved the sound", strip);
        for ((name, _), b) in KINDS.into_iter().zip(wet) {
            // (The difference of the two is no measure of the bottom: the
            // split turns the phase of what it leaves alone.)
            let low = |x: &(Vec<f32>, Vec<f32>)| db(band_rms(&x.0, SR, &[(20.0, 110.0)])[0]);
            let side = |x: &(Vec<f32>, Vec<f32>)| db(rms(&x.0.iter().zip(x.1.iter()).map(|(l, r)| (l - r) * 0.5).collect::<Vec<f32>>()));
            let d = db(rms(&b.0)) - db(rms(&a.0));
            println!("{} with the {} at 100%: {:+.2} dB; under 110 Hz {:.1} dB, where it was {:.1}; the side {:.1} dB, where it was {:.1}", strip, name, d, low(&b), low(&a), side(&b), side(&a));
            // (Notes, not noise: a chord can sit in the flanger's troughs
            // for bars at a time.)
            assert!(d.abs() <= 2.5, "{} with the {}: the level moved by {:.2} dB", strip, name, d);
            assert!(side(&b) > side(&a) + 3.0 || side(&b) > db(rms(&b.0)) - 12.0, "{} with the {}: no wider", strip, name);
            assert!(low(&b) <= low(&a) + 0.5, "{} with the {}: it added bottom", strip, name);
        }
    }
}

/// The melodica is a visitor: with the conductor off only a hand brings it
/// in, so it is fed a tone here. The chorus is on its strip.
#[test]
fn the_chorus_is_on_the_melodica() {
    let run = |strip: &str, chorus: f64| {
        let mut m = repo("plain");
        for n in BAND.iter().chain(FX.iter()) {
            m.p(&format!("{}.fader", n), if *n == strip { 0.0 } else { -60.0 });
        }
        m.p("x_chorus", chorus);
        m.c.dev_in(strip, 1000.0, -30.0);
        m.pump();
        m.skip(1.0);
        m.capture(12.0)
    };
    let (a, b) = (run("melodica", 0.0), run("melodica", 1.0));
    let (hi, lo) = swing(&b.0, db(rms(&a.0)));
    println!("a tone on the melodica's strip with the chorus at 100%: {:+.1} to {:+.1} dB", lo, hi);
    assert!(hi > 1.5 && lo < -3.0 && hi <= 3.15);
    // And not on the horn's, the visitor beside it.
    assert!(run("horn", 0.0) == run("horn", 1.0), "the chorus reached the horn");
}

/// With the band playing and the dial at 0 the machine is sample for
/// sample what it is with the kind anywhere: nothing runs. And turned up
/// and back down, it is out of the way again within two seconds.
#[test]
fn at_rest_it_is_not_there_and_it_goes_away_when_turned_down() {
    let play = |kind: f64, up_for: f64| {
        let mut m = repo("melodic");
        // (`melodic` has the chorus up since 2026-12-30: at rest is said.)
        m.p("x_chorus", 0.0);
        m.p("x_chorus_kind", kind);
        m.cmd("show\tstart");
        if up_for > 0.0 {
            m.p("x_chorus", 1.0);
            m.skip(up_for);
            m.p("x_chorus", 0.0);
            m.skip(2.0);
        } else {
            m.skip(2.0);
        }
        m.capture(10.0)
    };
    let a = play(0.0, 0.0);
    assert!(db(rms(&a.0)) > -50.0);
    assert!(a == play(1.0, 0.0) && a == play(0.5, 0.0), "the kind dial alone moved the sound");
    // (The run with the dial up is the longer by `up_for`, so the two are
    // not the same bars: what is compared is that it ends clean.)
    let b = play(1.0, 6.0);
    assert!(b.0.iter().chain(b.1.iter()).all(|x| x.is_finite()));
}

/// The two presets of batch 1 have what the plan gave them: `lovers rock`
/// the chorus at 45%, `dub disco` the ensemble at 35%.
#[test]
fn lovers_rock_has_the_chorus_and_dub_disco_the_ensemble() {
    let kind = |v: f64| ((v.clamp(0.0, 1.0) * 3.0).floor().min(2.0)) as usize;
    let (lr, dd) = (tuning("lovers rock"), tuning("dub disco"));
    // (2026-12-30: the numbers are the files' since PRESET_EVOLUTION.md was applied.)
    assert_eq!((lr["x_chorus"], kind(lr["x_chorus_kind"])), (0.52, 0));
    assert_eq!((dd["x_chorus"], kind(dd["x_chorus_kind"])), (0.42, 1));
}

// ---- the presets Eli asked for while the batch was built --------------------

const MADE_FROM: &[(&str, &str)] = &[("hip hop", "trip hop"), ("chill hip hop", "trip hop")];

#[test]
fn no_new_preset_leans_harder_on_the_sub_than_its_parent() {
    for (new, parent) in MADE_FROM {
        let (a, b) = (tuning(new), tuning(parent));
        for k in ["bass_shelf_db", "bus_makeup", "bass.fader", "glue_makeup", "band_trim"] {
            assert!(a[k] <= b[k], "{}: {} is {} and {}'s is {}", new, k, a[k], parent, b[k]);
        }
    }
}

/// Sixteen bars of a preset as played, from bar 8 of the riddim at 14:00:
/// the notes, a sixteenth in seconds, the tempo.
fn perf(preset: &str) -> (Vec<(u8, f64, NoteArgs)>, f64, f64) {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
    cfg.preset_name = Some(preset.into());
    let mut c = Controller::new(cfg);
    c.begin(0.0, UNIX, 0.0);
    c.send_band();
    c.mono = 5.0;
    let notes = c.perf(8, 16);
    let bpm = c.seq.riddim.clone().unwrap().bpm;
    (notes, c.seq.step_dur, bpm)
}

/// `hip hop` is the break nearly whole near 92 BPM with the piano's stabs
/// and no pad; `chill hip hop` is slower and softer, with fewer drum hits
/// in a bar, an electric piano under the chorus, a pad, and no MC.
#[test]
fn hip_hop_and_chill_hip_hop_are_what_they_say() {
    let count = |n: &[(u8, f64, NoteArgs)], v: u8| n.iter().filter(|x| x.0 == v).count();
    let mut drums = Vec::new();
    for (name, want) in [("hip hop", 92.0), ("chill hip hop", 76.0)] {
        let (notes, step, bpm) = perf(name);
        assert!((bpm - want).abs() <= want * 0.03 + 0.5, "{} at {} BPM", name, bpm);
        // Every kick and snare is the break's: the written drums stand down.
        assert!(notes.iter().filter(|n| n.0 == voice::KICK).all(|n| !n.2[np::FREQ].is_nan()));
        assert!(notes.iter().filter(|n| n.0 == voice::SNARE).all(|n| !n.2[np::PITCH].is_nan()));
        let (k, s, h) = (count(&notes, voice::KICK), count(&notes, voice::SNARE), count(&notes, voice::HAT));
        // (The organ's own bubble is a step long; the pad's chords are longer.)
        let pad = notes.iter().filter(|n| n.0 == voice::ORGAN && n.2[np::DUR] as f64 > step * 4.0).count();
        let late = notes.iter().filter(|n| n.0 == voice::HAT || n.0 == voice::SNARE).filter(|n| ((n.1 / step) - (n.1 / step).round()).abs() > 0.05).count();
        println!("sixteen bars of {} at {} BPM: {} kicks, {} snares, {} hats and rides ({} of the snares and hats swung late), {} bass notes, {} stabs of the riff, {} skanks, {} held chords of the pad", name, bpm, k, s, h, late, count(&notes, voice::BASS), count(&notes, voice::STAB), count(&notes, voice::SKANK), pad);
        assert!(count(&notes, voice::STAB) >= 16, "{}: no riff", name);
        assert!(k >= 16 && late > 0, "{}: {} kicks, {} swung", name, k, late);
        drums.push((k + s + h, pad));
    }
    assert!(drums[1].0 < drums[0].0, "chill hip hop has as many drum hits as hip hop: {} and {}", drums[1].0, drums[0].0);
    assert!(drums[0].1 == 0 && drums[1].1 >= 4, "the pads: {} in hip hop, {} in chill hip hop", drums[0].1, drums[1].1);
    let (hh, ch) = (tuning("hip hop"), tuning("chill hip hop"));
    // (The siren was pinned at 0 here until Eli saved the preset with it at
    // 23%, 2026-12-29.)
    // (2026-12-30: the numbers are the files' since PRESET_EVOLUTION.md was applied.)
    assert_eq!((ch["x_chorus"], ch["x_mc"], ch["x_drop_impact"]), (0.6, 0.0, 0.0));
    assert!(hh.get("x_chorus").copied().unwrap_or(0.0) == 0.0 && hh["x_mc"] > 0.5);
}

/// For comparing the two engines by hand (`spec.md`, "New ground", batch
/// 2): with `SPACEDUB_GROUND2_WAV` naming a folder, a tone on the stab's
/// strip through each kind is written there, as the dev SuperCollider
/// engine was asked for the same.
#[test]
fn tones_for_comparing_the_engines() {
    let Ok(dir) = std::env::var("SPACEDUB_GROUND2_WAV") else { return };
    let mut cases: Vec<(String, f64, f64, f64)> = vec![("dry1k".into(), 1000.0, 0.0, 0.0), ("dry400".into(), 400.0, 0.0, 0.0), ("dry100".into(), 100.0, 0.0, 0.0)];
    for (kn, k) in [("cho", 0.1), ("ens", 0.5), ("fla", 0.9)] {
        for m in [0.5, 1.0] {
            cases.push((format!("{}{}_1k", kn, (m * 100.0) as i32), 1000.0, k, m));
        }
        cases.push((format!("{}100_400", kn), 400.0, k, 1.0));
    }
    cases.push(("ens100_100".into(), 100.0, 0.5, 1.0));
    cases.push(("fla100_100".into(), 100.0, 0.9, 1.0));
    for (name, hz, kind, mix) in cases {
        let mut m = repo("plain");
        for (k, v) in [("stab.fader", 0.0), ("stab.send_echo", -60.0), ("stab.send_spring", -60.0), ("stab.send_chamber", -60.0), ("stab.hpf", 20.0), ("x_phase_chords", 0.0)] {
            m.p(k, v);
        }
        m.p("x_chorus_kind", kind);
        m.p("x_chorus", mix);
        m.c.dev_in("stab", hz, -30.0);
        m.pump();
        m.skip(1.5);
        let (l, r) = m.capture(24.0);
        std::fs::write(format!("{}/{}.wav", dir, name), spacedub_core::wav::encode(&l, &r, SR as u32)).unwrap();
    }
}
