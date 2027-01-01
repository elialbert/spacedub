//! House (the Lab's House section; "House" in `spec.md`), measured. Nobody
//! can hear a test, so each control is held to a number: what it does when
//! it is up. That it does nothing when it is down is `parity.rs`'s job:
//! every fixture there was posted with these dials at 0.

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Controller;
use spacedub_core::events::{voice, BAND, FX};
use spacedub_core::machine::Machine;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn repo(preset: &str) -> Machine {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
    cfg.preset_name = Some(preset.into());
    Machine::new(cfg, 1798315200.0)
}

/// Twelve seconds of one strip alone, dry: the plain preset, four on the
/// floor, the conductor off, every other fader down and no returns.
fn solo(strip: &str, sets: &[(&str, f64)]) -> (Vec<f32>, Vec<f32>) {
    solo_from(strip, sets, 0.0)
}
/// The same from another bar of the riddim.
fn solo_from(strip: &str, sets: &[(&str, f64)], bar: f64) -> (Vec<f32>, Vec<f32>) {
    let mut m = repo("plain");
    for (k, v) in [("cond_auto", 0.0), ("x_four_floor", 1.0), ("feel_slow", 0.0), ("feel_sparse", 0.0), ("feel_deep", 0.3), ("feel_synth", 1.0), ("x_house_bpm", 1.0), ("feel_bass", 6.0)] {
        m.p(k, v);
    }
    for n in BAND.iter().chain(FX.iter()) {
        m.p(&format!("{}.fader", n), if *n == strip { 0.0 } else { -60.0 });
    }
    for (k, v) in sets {
        m.p(k, *v);
    }
    if bar > 0.0 {
        m.c.goto_bar(bar);
    }
    m.cmd("band\tplay");
    m.skip(1.0);
    m.capture(12.0)
}
fn mono(x: &(Vec<f32>, Vec<f32>)) -> Vec<f32> {
    x.0.iter().zip(x.1.iter()).map(|(a, b)| (a + b) * 0.5).collect()
}
fn lv(x: &(Vec<f32>, Vec<f32>)) -> (f64, f64) {
    (db(peak(&x.0).max(peak(&x.1))), db(rms(&mono(x))))
}
fn band(x: &(Vec<f32>, Vec<f32>), lo: f64, hi: f64) -> f64 {
    db(band_rms(&mono(x), SR, &[(lo, hi)])[0])
}

#[test]
fn the_clap_stands_where_the_snare_stood() {
    let snare = solo("snare", &[]);
    let clap = solo("snare", &[("x_clap", 1.0)]);
    let (sp, sr) = lv(&snare);
    let (cp, cr) = lv(&clap);
    println!("snare alone: peak {:.1} rms {:.1}; with the clap at 100%: peak {:.1} rms {:.1}; the clap under 300 Hz {:.1}, 800 to 3k {:.1}", sp, sr, cp, cr, band(&clap, 20.0, 300.0), band(&clap, 800.0, 3000.0));
    assert!((cp - sp).abs() <= 4.0, "the clap peaks {:.1} dB from the snare", cp - sp);
    // (What is under 300 Hz is the 15% of the drum that is left.)
    assert!(band(&clap, 20.0, 300.0) < band(&clap, 800.0, 3000.0) - 12.0);
}

#[test]
fn the_punched_kick_is_shorter_and_no_heavier() {
    let plain = solo("kick", &[]);
    let punch = solo("kick", &[("x_kick_punch", 1.0)]);
    println!(
        "kick: 35-70 Hz {:.1} -> {:.1}, 70-160 {:.1} -> {:.1}, 160-1k {:.1} -> {:.1}, 1-8k {:.1} -> {:.1}; peak {:.1} -> {:.1}",
        band(&plain, 35.0, 70.0), band(&punch, 35.0, 70.0), band(&plain, 70.0, 160.0), band(&punch, 70.0, 160.0),
        band(&plain, 160.0, 1000.0), band(&punch, 160.0, 1000.0), band(&plain, 1000.0, 8000.0), band(&punch, 1000.0, 8000.0), lv(&plain).0, lv(&punch).0
    );
    assert!(band(&punch, 35.0, 70.0) <= band(&plain, 35.0, 70.0) + 0.1, "the punch put more into the sub");
    assert!(band(&punch, 1000.0, 8000.0) > band(&plain, 1000.0, 8000.0) + 2.0);
    // (Its click is noise from the band's one generator: 2 dB, where 1 was
    // luck with what the other voices had drawn.)
    assert!(lv(&punch).0 <= lv(&plain).0 + 2.0);
}

#[test]
fn the_bass_layer_has_no_sub_of_its_own() {
    let growl = solo("growl", &[]);
    println!("the growl alone: peak {:.1} rms {:.1}", lv(&growl).0, lv(&growl).1);
    for (kind, name) in [(0.0, "organ"), (0.5, "pluck"), (1.0, "reese")] {
        let x = solo("mid", &[("x_bass_layer", 1.0), ("x_bass_kind", kind)]);
        println!("the {} layer alone: peak {:.1} rms {:.1}; under 60 Hz {:.1}, 70-160 {:.1}, 160-1k {:.1}, 1-8k {:.1}", name, lv(&x).0, lv(&x).1, band(&x, 20.0, 60.0), band(&x, 70.0, 160.0), band(&x, 160.0, 1000.0), band(&x, 1000.0, 8000.0));
        assert!(lv(&x).1 > -45.0, "the {} layer is all but silent", name);
        assert!(band(&x, 20.0, 60.0) < lv(&x).1 - 20.0, "the {} layer has sub in it", name);
    }
}

#[test]
fn the_riff_plays_on_the_stab_and_the_piano_is_as_loud() {
    let plain = solo("stab", &[]);
    let riff = solo("stab", &[("x_house_chords", 1.0), ("x_riff_busy", 1.0)]);
    let piano = solo("stab", &[("x_house_chords", 1.0), ("x_riff_busy", 1.0), ("x_piano", 1.0)]);
    println!("the stab as written: peak {:.1} rms {:.1}; the riff: peak {:.1} rms {:.1}; the riff on the piano: peak {:.1} rms {:.1}, under 150 Hz {:.1}", lv(&plain).0, lv(&plain).1, lv(&riff).0, lv(&riff).1, lv(&piano).0, lv(&piano).1, band(&piano, 20.0, 150.0));
    assert!(lv(&riff).1 > lv(&plain).1 + 3.0, "the riff plays no more than the stab did");
    assert!((lv(&piano).1 - lv(&riff).1).abs() <= 4.0, "the piano is {:.1} dB from the stab", lv(&piano).1 - lv(&riff).1);
    assert!(band(&piano, 20.0, 150.0) < lv(&piano).1 - 20.0);
}

#[test]
fn the_other_house_parts_sound_and_stay_out_of_the_sub() {
    for (strip, dial, lo) in [("hat", "x_shaker", 1000.0), ("perc", "x_congas", 140.0), ("melodica", "x_vox", 250.0), ("sigh", "x_riser", 250.0)] {
        // (From the twelfth bar: the riser climbs into the sixteenth.)
        let off = solo_from(strip, &[], 12.0);
        let on = solo_from(strip, &[(dial, 1.0)], 12.0);
        println!("{} at 100% on the {} strip: peak {:.1} rms {:.1} (without: rms {:.1}); under {} Hz {:.1}", dial, strip, lv(&on).0, lv(&on).1, lv(&off).1, lo * 0.5, band(&on, 20.0, lo * 0.5));
        assert!(lv(&on).1 > lv(&off).1 + 3.0 && lv(&on).1 > -55.0, "{} adds nothing", dial);
        assert!(band(&on, 20.0, lo * 0.5) < lv(&on).1 - 12.0, "{} is low", dial);
    }
}

#[test]
fn the_pump_dips_the_chords_at_the_kick() {
    let riff = [("x_house_chords", 1.0), ("x_riff_busy", 1.0)];
    let a = solo("stab", &riff);
    let b = solo("stab", &[riff[0], riff[1], ("x_pump", 9.0)]);
    println!("the riff: rms {:.1}; pumped by 9 dB: {:.1}", lv(&a).1, lv(&b).1);
    assert!(lv(&b).1 < lv(&a).1 - 0.5);
}

/// Every note of eight bars, as played.
fn notes(preset: &str, sets: &[(&str, f64)]) -> (Vec<(u8, f64, spacedub_core::events::NoteArgs)>, f64) {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
    cfg.preset_name = Some(preset.to_string());
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, 1798315200.0, 0.0);
    c.send_band();
    c.mono = 5.0;
    let n = c.perf(16, 16);
    let bpm = c.day_list(1798315200.0).iter().map(|e| e.riddim.bpm).fold(0.0, f64::max);
    (n, bpm)
}

#[test]
fn the_shuffle_moves_the_odd_sixteenths_and_nothing_else() {
    let (a, _) = notes("club 128", &[("x_shuffle", 0.0)]);
    let (b, _) = notes("club 128", &[("x_shuffle", 1.0)]);
    assert_eq!(a.len(), b.len());
    let (mut moved, mut most) = (0, 0.0f64);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.0, y.0);
        if (y.1 - x.1).abs() > 1e-9 {
            moved += 1;
            most = most.max(y.1 - x.1);
        }
    }
    println!("shuffle at 100%: {} of {} notes later, by {:.1} ms", moved, a.len(), most * 1000.0);
    assert!(moved > 20 && most > 0.015 && most < 0.03);
}

#[test]
fn house_bass_keeps_octave_jumps_and_ducks_with_the_kick() {
    use spacedub_core::events::np;
    // Tech house (`house roll`) has root notes and an octave-up note (`tone 4`):
    // `HOUSE_BASS` must keep the 2:1 ratio instead of collapsing to unison.
    let (n, _) = notes("tech house", &[]);
    let mut freqs: Vec<f32> = n.iter().filter(|x| x.0 == voice::HOUSE_BASS).map(|x| x.2[np::FREQ]).collect();
    freqs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let lo = *freqs.first().expect("houseBass notes");
    let hi = *freqs.last().expect("houseBass notes");
    assert!(hi / lo > 1.9, "houseBass octave collapsed: lo={:.1} Hz hi={:.1} Hz", lo, hi);
    // And `mid` (carrying houseBass) ducks under `duck_db`.
    let dry = solo("mid", &[("x_bass_layer", 1.0), ("x_bass_kind", 0.0), ("duck_db", 0.0)]);
    let ducked = solo("mid", &[("x_bass_layer", 1.0), ("x_bass_kind", 0.0), ("duck_db", 6.0)]);
    assert!(lv(&ducked).1 < lv(&dry).1 - 1.0, "mid strip did not duck under duck_db: {:.1} vs {:.1}", lv(&ducked).1, lv(&dry).1);
}

#[test]
fn piano_plays_without_house_chords_and_locked_subject_preserves_grid() {
    let p_only = solo("stab", &[("x_house_chords", 0.0), ("x_piano", 1.0)]);
    assert!(lv(&p_only).1 > -50.0, "x_piano was silent without x_house_chords");
    // Locked-style `x_subject` imprints accent/length contrast while keeping every onset fixed.
    use spacedub_core::music::riddim::{generate, Feel};
    use spacedub_core::prng::seed_mix;
    let f0 = Feel { slow: 0.0, sparse: 0.0, static_: 0.8, bass: 11.0, restless: 0.6, four_floor: 1.0, subject: 0.0, house_bpm: 1.0, ..Feel::default() };
    let f1 = Feel { subject: 0.8, ..f0 };
    let r0 = generate(seed_mix(3.0, 4242.0), None, &f0, 36.7);
    let r1 = generate(seed_mix(3.0, 4242.0), None, &f1, 36.7);
    let steps0: Vec<f64> = r0.bass_phrases[0][0].iter().map(|e| e[0]).collect();
    let steps1: Vec<f64> = r1.bass_phrases[0][0].iter().map(|e| e[0]).collect();
    assert_eq!(steps0, steps1, "locked subject moved an onset");
    let vels0: Vec<f64> = r0.bass_phrases[0][0].iter().map(|e| e[3]).collect();
    let vels1: Vec<f64> = r1.bass_phrases[0][0].iter().map(|e| e[3]).collect();
    assert_ne!(vels0, vels1, "locked subject did not shape accents");
    // The soft half of the accent is still soft in the chapter's second
    // block (the rule that grows a passing note had lifted it by then).
    let softest = |r: &spacedub_core::music::riddim::Riddim, k: usize| r.bass_phrases[r.plan[k].bass].iter().flatten().map(|e| e[3]).fold(9.0f64, f64::min);
    println!("softest bass note, blocks 0 to 3: subject off {:?}, on {:?}", (0..4).map(|k| softest(&r0, k)).collect::<Vec<_>>(), (0..4).map(|k| softest(&r1, k)).collect::<Vec<_>>());
    assert!(softest(&r1, 0) < softest(&r0, 0) - 0.05, "the accent has no soft half");
    assert!(softest(&r1, 1) <= softest(&r1, 0) + 0.01, "the accent's soft half was lifted after one block: {} then {}", softest(&r1, 0), softest(&r1, 1));
}

/// The kick's versions (`x_kick_ver`): which of its variations a third
/// has does not go with whether it has one. (The two draws were a fixed
/// distance apart: at 20% the middle third had one variation on 97% of
/// the tracks that had any.)
#[test]
fn the_kicks_versions_are_all_dealt() {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_kick_ver", 0.2);
    cfg.preset_name = Some("plain".to_string());
    let mut c = Controller::new(cfg);
    c.begin(0.0, 1798315200.0, 0.0);
    let mut r = (*c.day_list(1798315200.0)[0].riddim).clone();
    let total = r.bars - r.airlock;
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut with = 0;
    for s in 0..3000 {
        r.seed = 1000.0 + s as f64;
        if let Some(p) = c.kick_for(&r, (total as f64 / 3.0).ceil() as i64) {
            with += 1;
            *seen.entry(format!("{:?}", p)).or_insert(0) += 1;
        }
    }
    let most = seen.values().copied().max().unwrap_or(0);
    println!("{} of 3000 tracks have another kick in the middle third, in {} ways, the commonest {} times", with, seen.len(), most);
    assert!(with > 450 && with < 750, "{} of 3000 at 20%", with);
    assert!(seen.len() >= 3 && most * 2 < with, "one variation on {} of {}", most, with);
}

#[test]
fn the_house_presets_play_house() {
    use spacedub_core::music::riddim::Skeleton;
    for (preset, style) in [("deep house", "deep sub"), ("tech house", "house roll"), ("piano house", "organ house")] {
        // (Without the styles a track may draw in the preset's place:
        // tech house has two since 2027-01-01.)
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("feel_bass_b", 0.0).with("feel_bass_c", 0.0).with("feel_bass_d", 0.0);
        cfg.preset_name = Some(preset.to_string());
        let mut c = Controller::new(cfg);
        c.begin(0.0, 1798315200.0, 0.0);
        c.send_band();
        c.mono = 5.0;
        let list = c.day_list(1798315200.0);
        let (lo, hi) = list.iter().fold((999.0f64, 0.0f64), |(a, b), e| (a.min(e.riddim.bpm), b.max(e.riddim.bpm)));
        assert!(lo >= 117.0 && hi <= 130.0, "{}: {} to {} BPM", preset, lo, hi);
        for e in &list {
            let r = &e.riddim;
            assert_eq!(r.skeleton, Skeleton::Steppers);
            assert!(r.plan.iter().all(|b| b.label.starts_with(style)), "{}: a block that is not {}", preset, style);
            for ph in &r.bass_phrases {
                for bar in ph {
                    assert!(bar.iter().all(|x| spacedub_core::prng::midicps(r.root as f64 + x[1]) >= 36.7 * 0.995));
                }
            }
        }
        let n = c.perf(16, 16);
        let count = |v: u8| n.iter().filter(|x| x.0 == v).count();
        println!(
            "{}: {} riddims, {} to {} BPM; sixteen bars have {} kicks, {} claps, {} bass notes, {} layer notes, {} stabs, {} piano chords, {} hats, {} hand drums, {} chops, {} sweeps",
            preset, list.len(), lo, hi, count(voice::KICK), count(voice::CLAP), count(voice::BASS), count(voice::HOUSE_BASS), count(voice::STAB), count(voice::PIANO), count(voice::HAT), count(voice::PERC), count(voice::VOX), count(voice::SWEEP)
        );
        assert!(count(voice::KICK) >= 56 && count(voice::CLAP) >= 28 && count(voice::HOUSE_BASS) > 20);
    }
}

/// The bass from track to track (`bass_wander` in lean.rs): Free bass
/// spreads the tracks between the preset's bass and a free one, and with
/// Wander on Unlock and More notes are ceilings.
#[test]
fn the_bass_wanders_between_tracks() {
    let day = |sets: &[(&str, f64)]| -> Vec<[f64; 25]> {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
        for (k, v) in sets {
            cfg = cfg.with(k, *v);
        }
        cfg.preset_name = Some("techno".to_string());
        let mut c = Controller::new(cfg);
        c.begin(0.0, 1798315200.0, 0.0);
        c.day_list(1798315200.0).iter().map(|e| e.riddim.feel.unwrap()).collect()
    };
    let span = |d: &[[f64; 25]], i: usize| d.iter().fold((9.0f64, -9.0f64), |(a, b), f| (a.min(f[i]), b.max(f[i])));
    let off = [("x_between", 0.0), ("x_wander", 0.0), ("x_bass_free", 0.0), ("x_bass_notes", 0.4), ("x_bass_unlock", 0.35)];
    let d0 = day(&off);
    // (4 Restless, 2 the generator's `static`, 13 the subject, 19 Unlock, 20 More notes.)
    for i in [4, 2, 13, 19, 20] {
        assert_eq!(span(&d0, i).0, span(&d0, i).1, "with both at 0 every track has the dials as they stand ({})", i);
    }
    let d1 = day(&[("x_between", 0.0), ("x_wander", 1.0), ("x_bass_free", 1.0), ("x_bass_notes", 0.4), ("x_bass_unlock", 0.35)]);
    println!(
        "{} tracks. Restless {:?} (as saved {}), static {:?} ({}), subject {:?} ({}), Unlock {:?}, More notes {:?}",
        d1.len(), span(&d1, 4), d0[0][4], span(&d1, 2), d0[0][2], span(&d1, 13), d0[0][13], span(&d1, 19), span(&d1, 20)
    );
    assert!(span(&d1, 4).0 <= d0[0][4] + 0.1 && span(&d1, 4).1 >= 0.9, "Restless does not reach from the preset's to full");
    assert!(span(&d1, 13).0 <= 0.1 && span(&d1, 13).1 >= d0[0][13] - 0.1, "the subject does not reach from the preset's to none");
    assert!(span(&d1, 20).0 <= 0.05 && span(&d1, 20).1 >= 0.35 && span(&d1, 20).1 <= 0.4 + 1e-9, "More notes is not between nothing and its ceiling");
    assert!(span(&d1, 19).0 <= 0.05 && span(&d1, 19).1 >= 0.3 && span(&d1, 19).1 <= 0.35 + 1e-9, "Unlock is not between nothing and its ceiling");
}
