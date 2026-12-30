//! The next-generation sounds (NEXT_GEN_SOUNDS.md), measured in the sound:
//! the warm grit (`x_warm_crunch`), the four lead instruments
//! (`x_lead_voice`) and the newer visitors, keys and drums
//! (`x_organic_vox`, `x_organic_keys`, `x_organic_drums`). They are the
//! desk's dials and move no note, so there is nothing of them in
//! `parity.rs`; the lead's phrasing (`x_lead_feel`) does, and is there.
//!
//! What a voice sounds like against SuperCollider's is not measured here:
//! `scripts/dev-voices.py` does that, a note at a time from both engines.

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Config;
use spacedub_core::dsp::band::{cut_short, Band, Cx};
use spacedub_core::dsp::organic::Dials;
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::{note_args, np, voice, NoteArgs};
use spacedub_core::machine::Machine;
use spacedub_core::music::seq::{lead_phrase, motif_of};
use spacedub_core::prng::Xo;

const UNIX: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `times` notes of a voice, `secs` apart, alone, with the dials given:
/// the two sides.
fn play(v: u8, p: &NoteArgs, d: Dials, mellow: f32, secs: f64, times: usize, sr: f64) -> (Vec<f32>, Vec<f32>) {
    let mut rng = Xo::new(11);
    let mut band = Band::new(sr as f32, &mut rng);
    band.dials = d;
    band.mellow = mellow;
    let mut cx = Cx { sr: sr as f32, isr: 1.0 / sr as f32, lowest: 36.7, rng: &mut rng };
    let (mut l, mut r) = (Vec::new(), Vec::new());
    for _ in 0..times {
        band.note(v, p, 0, &mut cx);
        for _ in 0..(secs * sr) as usize / SUB {
            let mut bus = [[[0.0f32; SUB]; 2]; 15];
            let mut live = [false; 15];
            band.render(&mut bus, &mut live, &mut cx);
            for i in 0..SUB {
                l.push(bus.iter().map(|b| b[0][i]).sum());
                r.push(bus.iter().map(|b| b[1][i]).sum());
            }
        }
    }
    (l, r)
}
fn mono(x: &(Vec<f32>, Vec<f32>)) -> Vec<f32> {
    x.0.iter().zip(x.1.iter()).map(|(a, b)| (a + b) * 0.5).collect()
}
fn lead_note(freq: f32) -> NoteArgs {
    let mut p = note_args();
    p[np::FREQ] = freq;
    p[np::DUR] = 0.6;
    p[np::AMP] = 0.4;
    p
}
fn chord(crunch: f32) -> NoteArgs {
    let mut p = note_args();
    for (j, f) in [220.0, 261.6, 329.6, 392.0].iter().enumerate() {
        p[np::F0 + j] = *f;
    }
    p[np::AMP] = 0.4;
    p[np::CRUNCH] = crunch;
    p
}
fn dials(f: impl Fn(&mut Dials)) -> Dials {
    let mut d = Dials::default();
    f(&mut d);
    d
}

/// The warm grit: with Crunch up, a held voice has far less above 6 kHz
/// (where the crunch's steps and held samples are) and is as loud; with
/// Crunch at 0 the dial is not in the sound, sample for sample.
#[test]
fn the_warm_grit_takes_the_hash_off_and_keeps_the_level() {
    let sr = 48000.0;
    for (name, v, p) in [("melodica", voice::MELODICA, {
        let mut p = lead_note(440.0);
        p[np::CRUNCH] = 0.5;
        p
    }), ("piano", voice::PIANO, chord(0.5)), ("stab", voice::STAB, chord(0.5)), ("organ", voice::ORGAN, chord(0.5))]
    {
        let old = mono(&play(v, &p, Dials::default(), 0.7, 2.0, 1, sr));
        let new = mono(&play(v, &p, dials(|d| d.warm = 1.0), 0.7, 2.0, 1, sr));
        let top = |x: &[f32]| db(band_rms(x, sr, &[(6000.0, 20000.0)])[0]);
        println!("{}: above 6 kHz {:.1} dB as it was, {:.1} warm; level {:+.2} dB", name, top(&old), top(&new), db(rms(&new)) - db(rms(&old)));
        assert!(top(&new) < top(&old) - 10.0, "{}: only {:.1} dB less above 6 kHz", name, top(&old) - top(&new));
        assert!((db(rms(&new)) - db(rms(&old))).abs() < 1.0);
        assert!(new.iter().all(|x| x.is_finite()));
        // Half way it is between the two.
        let half = mono(&play(v, &p, dials(|d| d.warm = 0.5), 0.7, 2.0, 1, sr));
        assert!(top(&half) < top(&old) - 3.0 && top(&half) > top(&new));
        // With no Crunch the dial does nothing.
        let mut clean = p;
        clean[np::CRUNCH] = 0.0;
        assert!(play(v, &clean, Dials::default(), 0.7, 1.0, 1, sr) == play(v, &clean, dials(|d| d.warm = 1.0), 0.7, 1.0, 1, sr), "{}: the warm grit is heard with Crunch at 0", name);
    }
    // And the drums and the bass keep the sampler: the dial is not theirs.
    let mut k = note_args();
    k[np::CRUNCH] = 0.6;
    for v in [voice::KICK, voice::SNARE, voice::HAT, voice::BASS, voice::ACID_STAB] {
        assert!(play(v, &k, Dials::default(), 0.0, 0.5, 1, sr) == play(v, &k, dials(|d| d.warm = 1.0), 0.0, 0.5, 1, sr));
    }
}

/// The four lead instruments, at three rates: each sounds, is finite, has
/// nothing under 160 Hz, and sits where the melodica with Mellow at 70%
/// does (the reed and the flute as loud on average; the mallet and the
/// kora, which die away, peaking a few dB over it).
#[test]
fn the_four_leads_sit_where_the_melodica_does() {
    let mut wrong = Vec::new();
    for sr in [44100.0, 48000.0, 96000.0] {
        for freq in [311.0f32, 440.0, 880.0] {
            let p = lead_note(freq);
            let old = mono(&play(voice::MELODICA, &p, Dials::default(), 0.7, 2.5, 4, sr));
            for (kind, name) in [(0.2, "reed"), (0.45, "flute"), (0.7, "mallet"), (0.95, "kora")] {
                let x = play(voice::MELODICA, &p, dials(|d| d.lead = kind), 0.7, 2.5, 4, sr);
                let m = mono(&x);
                assert!(m.iter().all(|v| v.is_finite()));
                let low = db(band_rms(&m, sr, &[(0.0, 160.0)])[0]);
                let (lv, pk) = (db(rms(&m)) - db(rms(&old)), db(peak(&m)) - db(peak(&old)));
                if sr == 48000.0 {
                    println!("{} at {} Hz: level {:+.1} dB and peak {:+.1} dB against the melodica; under 160 Hz {:.0} dB", name, freq, lv, pk, low);
                }
                assert!(low < -70.0, "{} at {} Hz, {} Hz: {:.1} dB under 160 Hz", name, freq, sr, low);
                if (kind < 0.5 && lv.abs() >= 2.5) || (kind > 0.5 && !(0.0..8.0).contains(&pk)) {
                    wrong.push(format!("{} at {} Hz, {}: level {:+.1} dB, peak {:+.1} dB against the melodica", name, freq, sr, lv, pk));
                }
                // The two sides are not one signal: it is wider than a point.
                assert!(x.0 != x.1);
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The dial's four quarters are the four instruments, and 0 is the melodica.
    let d = |x: f32| dials(|d| d.lead = x).lead_kind();
    assert_eq!([d(0.0), d(0.01), d(0.25), d(0.26), d(0.5), d(0.51), d(0.75), d(0.76), d(1.0)], [0, 1, 1, 2, 2, 3, 3, 4, 4]);
}

/// A note that is played harder is brighter, on the reed and the mallet:
/// the band's trim does not come into it.
#[test]
fn a_harder_note_is_a_brighter_one() {
    let sr = 48000.0;
    for (kind, name) in [(0.2, "reed"), (0.7, "mallet")] {
        let tilt = |amp: f32, trim: f32| {
            let mut p = lead_note(440.0);
            p[np::AMP] = amp * trim;
            let m = mono(&play(voice::MELODICA, &p, dials(|d| {
                d.lead = kind;
                d.trim = trim;
            }), 0.3, 2.5, 6, sr));
            let b = band_rms(&m, sr, &[(250.0, 1500.0), (1500.0, 8000.0)]);
            db(b[1]) - db(b[0])
        };
        let (soft, hard) = (tilt(0.5, 0.4), tilt(1.0, 0.4));
        println!("{}: above 1.5 kHz {:.1} dB under the rest played soft, {:.1} played hard", name, -soft, -hard);
        assert!(hard > soft + 1.0, "{}: {:.1} and {:.1}", name, soft, hard);
        assert!((tilt(1.0, 0.1) - hard).abs() < 1.5, "{}: the trim changes the tone", name);
    }
}

/// The lead's phrasing: nothing of it at 0 (the sequencer does not ask),
/// and with it up a phrase is the same notes, with some joined, some late
/// and now and then a grace note, the same on every hearing.
#[test]
fn the_phrasing_is_a_function_of_the_seed() {
    let mut cfg = Config::from_repo(&root(), 48000.0, -21600.0).with("feel_gap", 1.0);
    cfg.preset_name = Some("dub plate".into());
    let mut m = Machine::new(cfg, UNIX);
    m.cmd("show\tstart");
    let r = m.c.seq.riddim.clone().unwrap();
    let (mut slurs, mut graces, mut notes) = (0, 0, 0);
    for i in 0..40 {
        let a = i as f64 / 40.0;
        let mo = motif_of(&r, a);
        let ph = lead_phrase(&r, a, &mo, 3719.0, 1.0);
        assert_eq!(ph, lead_phrase(&r, a, &mo, 3719.0, 1.0));
        assert_eq!(ph.len(), mo.len());
        assert!(!ph[0].slur && !ph[0].grace && ph[0].late == 0.0);
        for (j, q) in ph.iter().enumerate() {
            assert!(q.gain > 0.7 && q.gain < 1.06 && q.late >= 0.0 && q.late <= 0.024 && q.lead >= 0.045 && q.lead <= 0.065);
            assert!(!(q.slur && q.grace));
            if q.slur {
                assert!((mo[j][1] - mo[j - 1][1]).abs() <= 5.0 && mo[j][0] - mo[j - 1][0] <= 4.0);
            }
            slurs += q.slur as usize;
            graces += q.grace as usize;
            notes += 1;
        }
        // At a tenth of the dial it is nearly the notes as they were.
        for q in lead_phrase(&r, a, &mo, 3719.0, 0.1) {
            assert!((q.gain - 1.0).abs() < 0.03 && q.late < 0.0025);
        }
    }
    println!("{} notes in forty hooks at full: {} joined to the one before, {} with a grace note", notes, slurs, graces);
    assert!(slurs > 5 && graces > 0);
}

/// A minute of a preset with the lead and the horn let in, on each of the
/// lead instruments with the phrasing and the warm grit at full: no note
/// gives way to another for want of a voice, and the mix leaves under the
/// limiter's ceiling with no more under 160 Hz than it had.
#[test]
fn a_minute_with_the_lead_in_keeps_every_note_and_the_sub() {
    let run = |lead: f64, on: f64| {
        let mut cfg = Config::from_repo(&root(), 48000.0, -21600.0).with("feel_gap", 1.0);
        cfg.preset_name = Some("dub plate".into());
        let mut m = Machine::new(cfg, UNIX);
        m.p("cond_auto", 0.0);
        m.p("x_lead_voice", lead);
        m.p("x_lead_feel", on);
        m.p("x_warm_crunch", on);
        m.p("x_organic_vox", on);
        m.p("x_organic_keys", on);
        m.p("x_organic_drums", on);
        m.p("melodica.fader", 0.0);
        m.p("horn.fader", 0.0);
        m.c.goto_bar(8.0);
        m.cmd("show\tstart");
        let before = cut_short();
        // (A visit asked for by hand is four bars: asked again as it ends.)
        let (mut l, mut r) = (Vec::new(), Vec::new());
        let four_bars = 4.0 * 240.0 / m.c.seq.riddim.clone().unwrap().bpm;
        for _ in 0..(60.0 / four_bars).ceil() as usize {
            m.p("visit_melodica", 1.0);
            m.p("visit_horn", 1.0);
            let (a, b) = m.capture(four_bars + 0.02);
            l.extend(a);
            r.extend(b);
        }
        assert!(l.iter().chain(r.iter()).all(|v| v.is_finite()));
        let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
        (db(band_rms(&mono, 48000.0, &[(0.0, 160.0)])[0]), db(peak(&l).max(peak(&r))), cut_short() - before)
    };
    let rest = run(0.0, 0.0);
    assert_eq!(rest.2, 0);
    for lead in [0.0, 0.2, 0.45, 0.7, 0.95] {
        let x = run(lead, 1.0);
        println!("dub plate, lead at {}: under 160 Hz {:.1} dB ({:.1} at rest), peak {:.2} dB, {} notes cut short", lead, x.0, rest.0, x.1, x.2);
        assert_eq!(x.2, 0, "lead {}: notes cut short", lead);
        assert!(x.0 <= rest.0 + 0.5, "lead {}: {:.1} dB under 160 Hz, {:.1} at rest", lead, x.0, rest.0);
        assert!(x.1 <= spacedub_core::safety::LIM_DB + 0.01);
    }
}

/// The newer visitors, keys and drums (`x_organic_vox`, `x_organic_keys`,
/// `x_organic_drums`), at three rates: each sits where
/// the one it stands in for does (the measured levels are in `spec.md`),
/// has no more under 160 Hz, and half way along the dial the two together
/// are about as loud.
#[test]
fn the_newer_voices_sit_where_the_old_ones_do() {
    // (A chord on `root`: a minor seventh.)
    fn four(p: &mut NoteArgs, root: f32) {
        for (j, r) in [1.0, 1.189, 1.498, 1.782].iter().enumerate() {
            p[np::F0 + j] = root * r;
        }
    }
    let note = |f: &dyn Fn(&mut NoteArgs)| {
        let mut p = note_args();
        p[np::AMP] = 0.4;
        f(&mut p);
        p
    };
    let cases: Vec<(&str, u8, NoteArgs, f64, usize, f64)> = vec![
        ("horn", voice::HORN, note(&|p| { p[np::FREQ] = 220.0; p[np::DUR] = 0.6; }), 2.0, 6, 3.0),
        ("horn, high", voice::HORN, note(&|p| { p[np::FREQ] = 392.0; p[np::DUR] = 0.4; }), 2.0, 6, 3.0),
        ("horn, low and falling", voice::HORN, note(&|p| { p[np::FREQ] = 147.0; p[np::DUR] = 0.8; p[np::FALL] = 1.0; }), 2.0, 6, 3.0),
        ("sigh", voice::SIGH, note(&|p| { p[np::F0] = 196.0; p[np::F0 + 1] = 293.7; p[np::DUR] = 3.0; }), 5.0, 3, 3.0),
        ("chop, ah", voice::VOX, note(&|p| { p[np::FREQ] = 260.0; p[np::DUR] = 0.15; }), 0.6, 12, 4.0),
        ("chop, eh", voice::VOX, note(&|p| { p[np::FREQ] = 392.0; p[np::DUR] = 0.2; p[np::VOWEL] = 1.0; }), 0.6, 12, 4.0),
        ("chop, oh", voice::VOX, note(&|p| { p[np::FREQ] = 196.0; p[np::DUR] = 0.2; p[np::VOWEL] = 2.0; }), 0.6, 12, 4.0),
        ("siren", voice::SIREN, note(&|p| { p[np::DUR] = 2.5; p[np::LO] = 520.0; p[np::HI] = 1150.0; p[np::RATE] = 4.0; }), 3.0, 2, 4.0),
        ("siren, two notes, sinking", voice::SIREN, note(&|p| { p[np::DUR] = 2.5; p[np::LO] = 450.0; p[np::HI] = 900.0; p[np::RATE] = 2.0; p[np::SHAPE] = 2.0; p[np::FALL] = 1.0; }), 3.0, 2, 4.0),
        ("drone", voice::DRONE, note(&|p| { p[np::F0] = 147.0; p[np::F0 + 1] = 220.0; p[np::F0 + 2] = 165.0; p[np::DUR] = 12.0; }), 14.0, 1, 1.5),        // The newer keys (`x_organic_keys`).
        ("piano", voice::PIANO, note(&|p| { four(p, 220.0); p[np::DECAY] = 0.5; }), 2.0, 8, 4.0),
        ("piano, high and bright", voice::PIANO, note(&|p| { four(p, 440.0); p[np::DECAY] = 0.4; p[np::BRIGHT] = 0.9; p[np::AMP] = 0.3; }), 2.0, 8, 4.5),
        ("stab, saws", voice::STAB, note(&|p| { four(p, 220.0); p[np::DECAY] = 0.3; }), 1.5, 8, 3.0),
        ("stab, tines", voice::STAB, note(&|p| { four(p, 220.0); p[np::DECAY] = 0.3; p[np::ORGANIC] = 1.0; }), 1.5, 8, 3.0),
        ("stab, metal", voice::STAB, note(&|p| { four(p, 220.0); p[np::DECAY] = 0.3; p[np::FM] = 1.0; p[np::FM_RATIO] = 2.0; }), 1.5, 8, 3.0),
        ("skank, pulses", voice::SKANK, note(&|p| four(p, 220.0)), 0.6, 16, 3.0),
        ("skank, strings", voice::SKANK, note(&|p| { four(p, 220.0); p[np::ORGANIC] = 1.0; }), 0.6, 16, 3.5),
        ("organ", voice::ORGAN, note(&|p| { four(p, 220.0); p[np::DUR] = 0.08; }), 0.6, 12, 3.0),
        ("pad", voice::ORGAN, note(&|p| { four(p, 220.0); p[np::DUR] = 3.0; p[np::ATTACK] = 0.8; p[np::REL] = 1.2; }), 6.0, 2, 3.0),
        ("supersaw", voice::SUPER, note(&|p| { four(p, 220.0); p[np::REL] = 0.4; p[np::S_PLUCK] = 0.5; }), 1.5, 8, 3.0),
        ("supersaw, a pad", voice::SUPER_PAD, note(&|p| { four(p, 220.0); p[np::S_ATTACK] = 0.8; p[np::DUR] = 3.0; p[np::REL] = 1.2; p[np::CUTOFF] = 900.0; p[np::CUT_TO] = 2400.0; }), 6.0, 2, 3.0),
        // The newer drums (`x_organic_drums`).
        ("rim", voice::SNARE, note(&|p| p[np::TONE] = 0.15), 0.6, 24, 3.0),
        ("snare", voice::SNARE, note(&|p| p[np::TONE] = 0.85), 0.6, 24, 3.0),
        ("snare, a ghost", voice::SNARE, note(&|p| { p[np::TONE] = 0.5; p[np::AMP] = 0.12; }), 0.6, 24, 3.0),
        ("hat", voice::HAT, note(&|p| { p[np::DECAY] = 0.035; p[np::AMP] = 0.3; }), 0.3, 32, 3.0),
        ("hat, open", voice::HAT, note(&|p| { p[np::DECAY] = 0.4; p[np::AMP] = 0.3; }), 0.8, 16, 3.0),
        ("hat, a ride", voice::HAT, note(&|p| { p[np::DECAY] = 0.4; p[np::AMP] = 0.3; p[np::RING] = 1.0; }), 0.8, 16, 3.0),
        ("hat, a shaker", voice::HAT, note(&|p| { p[np::DECAY] = 0.05; p[np::AMP] = 0.3; p[np::ORGANIC] = 1.0; }), 0.3, 32, 3.0),
        ("clap", voice::CLAP, note(&|_| {}), 0.6, 24, 3.0),
        ("hand drum", voice::PERC, note(&|p| { p[np::FREQ] = 190.0; p[np::DECAY] = 0.2; p[np::SLAP] = 0.1; }), 0.6, 24, 3.0),
        ("hand drum, high", voice::PERC, note(&|p| { p[np::FREQ] = 392.0; p[np::DECAY] = 0.1; p[np::SLAP] = 0.35; p[np::AMP] = 0.3; }), 0.6, 24, 3.0),
        ("shaker", voice::PERC, note(&|p| { p[np::SHAKE] = 1.0; p[np::AMP] = 0.12; }), 0.3, 32, 3.0),
    ];
    let mut wrong = Vec::new();
    for sr in [48000.0, 44100.0, 96000.0] {
        for (name, v, p, secs, times, within) in &cases {
            let old = mono(&play(*v, p, Dials::default(), 0.0, *secs, *times, sr));
            let all = |x: f32| dials(|d| { d.vox = x; d.keys = x; d.drums = x; });
            let new = mono(&play(*v, p, all(1.0), 0.0, *secs, *times, sr));
            let half = mono(&play(*v, p, all(0.5), 0.0, *secs, *times, sr));
            assert!(new.iter().chain(half.iter()).all(|x| x.is_finite()));
            let low = |x: &[f32]| db(band_rms(x, sr, &[(0.0, 160.0)])[0]);
            let (lv, pk, hf) = (db(rms(&new)) - db(rms(&old)), db(peak(&new)) - db(peak(&old)), db(rms(&half)) - db(rms(&old)));
            if sr == 48000.0 {
                println!("{}: level {:+.1} dB, peak {:+.1} dB against the old one; half way {:+.1} dB; under 160 Hz {:.0} dB (the old one {:.0})", name, lv, pk, hf, low(&new), low(&old));
            }
            if lv.abs() > *within || pk > 4.0 || hf.abs() > *within || (low(&new) > low(&old) + 4.0 && low(&new) > -70.0) {
                wrong.push(format!("{} at {}: level {:+.1}, peak {:+.1}, half way {:+.1}, under 160 Hz {:.1} against {:.1}", name, sr, lv, pk, hf, low(&new), low(&old)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The newer horn's brass comes into the note after it has begun: its
/// first 40 ms have less above 1 kHz, for what is under it, than the note
/// has a tenth of a second on. The old horn is bright from the start.
#[test]
fn the_newer_horn_speaks_before_its_brass() {
    let sr = 48000.0;
    let mut p = note_args();
    p[np::FREQ] = 220.0;
    p[np::DUR] = 0.6;
    p[np::AMP] = 0.4;
    // (A stretch too short for `band_rms`: its power between two
    // frequencies, by the sums themselves, under a raised cosine.)
    let power = |x: &[f32], lo: f64, hi: f64| {
        let n = x.len() as f64;
        let (k0, k1) = ((lo * n / sr).ceil() as usize, (hi * n / sr).floor() as usize);
        (k0..=k1)
            .map(|k| {
                let (mut re, mut im) = (0.0f64, 0.0f64);
                for (i, v) in x.iter().enumerate() {
                    let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos();
                    let a = std::f64::consts::TAU * k as f64 * i as f64 / n;
                    re += *v as f64 * w * a.cos();
                    im -= *v as f64 * w * a.sin();
                }
                re * re + im * im
            })
            .sum::<f64>()
    };
    let tilt = |x: &[f32], from: f64, to: f64| {
        let part = &x[(from * sr) as usize..(to * sr) as usize];
        10.0 * (power(part, 1000.0, 5000.0) / power(part, 150.0, 1000.0)).log10()
    };
    let new = mono(&play(voice::HORN, &p, dials(|d| d.vox = 1.0), 0.0, 1.5, 1, sr));
    let (front, body) = (tilt(&new, 0.0, 0.04), tilt(&new, 0.1, 0.25));
    let old = mono(&play(voice::HORN, &p, Dials::default(), 0.0, 1.5, 1, sr));
    println!("the newer horn: above 1 kHz {:.1} dB under the rest in its first 40 ms, {:.1} a tenth of a second on (the old horn {:.1} and {:.1})", -front, -body, -tilt(&old, 0.0, 0.04), -tilt(&old, 0.1, 0.25));
    assert!(body > front + 3.0, "{:.1} and {:.1}", front, body);
}

/// The crash on a drop has a cymbal's tones under its noise with the
/// drums' dial up, and is no more than a few dB louder for them; a sweep
/// that is not a crash is not touched. A drum that is a machine's
/// (`x_kit`) and the clicks and taps stay the old voices, sample for
/// sample: the dial is not theirs.
#[test]
fn the_crash_gets_bronze_and_the_machines_are_left_alone() {
    let sr = 48000.0;
    let up = dials(|d| d.drums = 1.0);
    let mut crash = note_args();
    crash[np::DUR] = 1.6;
    crash[np::AMP] = 0.2;
    crash[np::FALL] = 1.0;
    crash[np::LO] = 500.0;
    crash[np::HI] = 11000.0;
    crash[np::IMPACT] = 0.6;
    let old = mono(&play(voice::SWEEP, &crash, Dials::default(), 0.0, 2.5, 3, sr));
    let new = mono(&play(voice::SWEEP, &crash, up, 0.0, 2.5, 3, sr));
    let tones = |x: &[f32]| db(band_rms(x, sr, &[(1300.0, 3700.0)])[0]);
    println!("the crash: {:+.1} dB with the bronze under it; from 1.3 to 3.7 kHz {:+.1} dB", db(rms(&new)) - db(rms(&old)), tones(&new) - tones(&old));
    assert!(tones(&new) > tones(&old) + 6.0);
    assert!(db(rms(&new)) - db(rms(&old)) < 4.0 && db(peak(&new)) - db(peak(&old)) < 6.0);
    assert!(db(band_rms(&new, sr, &[(0.0, 400.0)])[0]) < db(band_rms(&old, sr, &[(0.0, 400.0)])[0]) + 1.0);
    let mut riser = crash;
    riser[np::FALL] = 0.0;
    assert!(play(voice::SWEEP, &riser, Dials::default(), 0.0, 2.0, 1, sr) == play(voice::SWEEP, &riser, up, 0.0, 2.0, 1, sr));
    let mut p = note_args();
    p[np::AMP] = 0.4;
    p[np::TONE] = 0.8;
    p[np::MACHINE] = 1.0;
    for v in [voice::SNARE, voice::HAT] {
        assert!(play(v, &p, Dials::default(), 0.0, 0.5, 2, sr) == play(v, &p, up, 0.0, 0.5, 2, sr));
    }
    let mut tap = note_args();
    tap[np::MODE] = 2.0;
    tap[np::FREQ] = 600.0;
    tap[np::DECAY] = 0.03;
    assert!(play(voice::PERC, &tap, Dials::default(), 0.0, 0.5, 2, sr) == play(voice::PERC, &tap, up, 0.0, 0.5, 2, sr));
    let mut k = note_args();
    k[np::AMP] = 0.8;
    assert!(play(voice::KICK, &k, Dials::default(), 0.0, 0.5, 2, sr) == play(voice::KICK, &k, up, 0.0, 0.5, 2, sr));
}

/// Every newer voice at once, on loud presets at three rates, their
/// faders as saved: the mix leaves under the limiter's ceiling, the sub
/// sees no more than with the dials at rest (half a decibel, under 160
/// Hz), nothing is there under 25 Hz that was not, no note gives way for
/// want of a voice, and Stop is silence.
#[test]
#[ignore = "extended"]
fn every_dial_at_full_keeps_the_sub_and_the_ceiling() {
    for (preset, bar) in [("piano house", 24.0), ("hip hop", 20.0), ("jungle dub", 24.0), ("dub plate", 40.0), ("ukg bounce", 24.0), ("atmo dnb", 24.0)] {
        for sr in [48000.0, 44100.0, 96000.0] {
            if sr != 48000.0 && preset != "piano house" && preset != "jungle dub" {
                continue;
            }
            let run = |on: f64| {
                let mut cfg = Config::from_repo(&root(), sr, -21600.0).with("feel_gap", 1.0);
                cfg.preset_name = Some(preset.into());
                let mut m = Machine::new(cfg, UNIX);
                for k in ["x_lead_feel", "x_warm_crunch", "x_organic_vox", "x_organic_keys", "x_organic_drums"] {
                    m.p(k, on);
                }
                m.p("x_lead_voice", on * 0.7);
                m.c.goto_bar(bar);
                m.cmd("show\tstart");
                let before = cut_short();
                let (l, r) = m.capture(50.0);
                let cut = cut_short() - before;
                m.cmd("show\tstop");
                m.capture(12.0);
                let (tl, tr) = m.capture(1.0);
                assert!(l.iter().chain(r.iter()).all(|v| v.is_finite()));
                let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
                let b = band_rms(&mono, sr, &[(0.0, 160.0), (0.0, 25.0)]);
                (db(b[0]), db(b[1]), db(peak(&l).max(peak(&r))), cut, db(peak(&tl).max(peak(&tr))))
            };
            let (rest, full) = (run(0.0), run(1.0));
            println!("{} at {} Hz: under 160 Hz {:.1} dB at full, {:.1} at rest; under 25 Hz {:.1} and {:.1}; peak {:.2}; {} notes cut short; after Stop {:.0} dB ({:.0} at rest)", preset, sr, full.0, rest.0, full.1, rest.1, full.2, full.3, full.4, rest.4);
            assert!(full.0 <= rest.0 + 0.5, "{} at {}: {:.1} dB under 160 Hz, {:.1} at rest", preset, sr, full.0, rest.0);
            // (Under 25 Hz it is 60 dB down or more either way, after the
            // subsonic filter: a few dB between two takes there is the take.)
            assert!(full.1 <= rest.1 + 1.0 || full.1 < -60.0, "{} at {}: {:.1} dB under 25 Hz, {:.1} at rest", preset, sr, full.1, rest.1);
            assert!(full.2 <= spacedub_core::safety::LIM_DB + 0.01);
            assert_eq!(full.3, 0, "{} at {}: notes cut short", preset, sr);
            // (A drone or a pad held when Stop comes rings on in the rooms
            // for longer than this at rest too: no later than it did.)
            assert!(full.4 < -80.0 || full.4 <= rest.4 + 3.0, "{} at {}: {:.0} dB a while after Stop, {:.0} at rest", preset, sr, full.4, rest.4);
        }
    }
}
