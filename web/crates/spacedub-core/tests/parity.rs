//! The composition, held to the SuperCollider engine line for line.
//!
//! `fixtures/sc_dump_N.txt` are what the SuperCollider engine posted for
//! `/sd/dev/day` and `/sd/dev/dump` on 2026-12-26 (with conductor.scd's lost
//! gestures fixed), at
//! eleven moments and settings: every riddim of the day, and for the one
//! playing its record, every block of its plan with the bass phrases in
//! full, and every gesture of the conductor's script. This engine must
//! post the same. Two dumps that match are the same music.

use spacedub_core::controller::{Config, Controller};
use spacedub_core::prng::{round_to, sc_float};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

struct Case {
    n: usize,
    preset: &'static str,
    unix: f64,
    sets: &'static [(&'static str, f64)],
    station: Option<(&'static str, &'static str)>,
}

/// The local time zone the fixtures were made in: US Central, standard.
const TZ: f64 = -21600.0;

const SECOND_AND_THIRD: &[(&str, f64)] = &[
    ("x_melodica", 0.5), ("x_perc", 0.5), ("x_sigh", 0.5), ("x_siren", 0.5), ("x_horn", 0.5), ("x_brake", 0.5),
    ("x_versions", 0.5), ("x_kick_ver", 0.5), ("x_voicing", 0.5), ("x_ghosts", 0.5), ("x_octave", 0.5), ("x_tail", 0.5),
];
const EVERYTHING: &[(&str, f64)] = &[
    ("x_causal", 1.0), ("x_news_drops", 1.0), ("x_kick_throw", 1.0), ("x_strip_sweep", 1.0), ("x_recede", 1.0),
    ("x_melodica", 1.0), ("x_horn", 1.0), ("x_perc", 1.0), ("x_sigh", 1.0), ("x_siren", 1.0), ("x_brake", 1.0),
    ("x_versions", 1.0), ("x_kick_ver", 1.0), ("x_offbeat", 0.6), ("x_phrase4", 0.5), ("x_poly", 0.5),
];

const CASES: &[Case] = &[
    Case { n: 0, preset: "e1", unix: 1798315200.0, sets: &[], station: None },                  // 14:00
    Case { n: 1, preset: "plain", unix: 1798275600.0, sets: &[], station: None },               // 03:00, the day before's
    Case { n: 2, preset: "phrygian", unix: 1798336800.0, sets: &[], station: None },            // 20:00
    Case { n: 3, preset: "odd time", unix: 1798300800.0, sets: &[], station: None },            // 10:00
    Case { n: 4, preset: "e1", unix: 1798315200.0, sets: SECOND_AND_THIRD, station: None },
    Case { n: 5, preset: "e1", unix: 1798315200.0, sets: &[], station: Some(("e1", "deep night")) },
    Case { n: 6, preset: "e1", unix: 1798340400.0, sets: &[], station: Some(("e1", "deep night")) }, // 21:00
    Case { n: 7, preset: "e1", unix: 1798358400.0, sets: &[], station: Some(("e1", "deep night")) }, // 02:00
    Case { n: 8, preset: "pressure", unix: 1798381800.0, sets: EVERYTHING, station: None },
    Case { n: 9, preset: "melodic", unix: 1798175400.0, sets: &[("feel_bass", 4.0)], station: None },
    Case { n: 10, preset: "deep night", unix: 1798456200.0, sets: &[("band_hand", 1.0)], station: None },
];

fn dump(case: &Case) -> Vec<String> {
    let mut cfg = Config::from_repo(&root(), 48000.0, TZ);
    cfg.preset_name = Some(case.preset.to_string());
    let mut c = Controller::new(cfg);
    for (k, v) in case.sets {
        c.p(k, *v);
    }
    c.begin(0.0, case.unix, 0.0);
    // As the engine does every half second: this deals the day.
    c.send_band();
    if let Some((day, night)) = case.station {
        c.station_set(true, day, night);
    }
    // The dials have rested: a changed day is dealt again.
    c.mono = 5.0;
    let list = c.day_list(case.unix);
    let mut out = vec![format!("DAY {} riddims", list.len())];
    for (i, e) in list.iter().enumerate() {
        let r = &e.riddim;
        out.push(format!("DAY {} +{}min {} bpm {} bars {} seed {}", i, sc_float(round_to((e.start - list[0].start) / 60.0, 0.1)), sc_float(r.bpm), r.bars, r.name, r.seed as i64));
    }
    let now = c.seq_now();
    out.extend(c.dump(now));
    out
}

#[test]
fn dumps_match_supercollider_line_for_line() {
    assert!(root().join("config/presets/e1.yaml").exists(), "the repository's presets are not where the test expects them");
    for case in CASES {
        let want = std::fs::read_to_string(root().join(format!("web/crates/spacedub-core/tests/fixtures/sc_dump_{}.txt", case.n))).unwrap();
        let want: Vec<&str> = want.lines().collect();
        let got = dump(case);
        for (i, (w, g)) in want.iter().zip(got.iter()).enumerate() {
            assert_eq!(w, g, "case {} ({} at {}), line {}", case.n, case.preset, case.unix, i + 1);
        }
        assert_eq!(want.len(), got.len(), "case {}: a different number of lines", case.n);
    }
}

/// Nothing the generator writes goes below the lowest note the sub is
/// allowed: D1.
#[test]
fn no_bass_note_below_the_lowest() {
    use spacedub_core::music::riddim::{generate, Feel};
    use spacedub_core::prng::{midicps, seed_mix};
    let mut low = f64::MAX;
    let feels = [
        Feel::default(),
        Feel { slow: 0.38, sparse: 0.32, static_: 0.29, restless: 0.89, phrygian: 0.33, offbeat: 0.5, phrase4: 0.5, poly: 0.5, bass: 0.0, four_floor: 0.0, fast: 0.0, dancehall: 0.0 },
        Feel { slow: 0.0, sparse: 0.0, static_: 0.88, restless: 0.35, phrygian: 0.65, offbeat: 0.0, phrase4: 0.0, poly: 0.0, bass: 6.0, four_floor: 1.0, fast: 0.0, dancehall: 0.0 },
        Feel { slow: 0.0, sparse: 0.0, static_: 0.85, restless: 0.55, phrygian: 1.0, offbeat: 0.0, phrase4: 0.0, poly: 0.0, bass: 7.0, four_floor: 1.0, fast: 0.72, dancehall: 0.0 },
    ];
    for i in 0..500 {
        let r = generate(seed_mix(i as f64, 777.0), None, &feels[i % 4], 36.7);
        for ph in r.bass_phrases.iter().chain(std::iter::once(&r.bass)) {
            for bar in ph {
                for e in bar {
                    low = low.min(midicps(r.root as f64 + e[1]));
                }
            }
        }
    }
    assert!(low >= 36.7 * 0.995, "a bass note at {:.2} Hz", low);
}

/// The same seed always gives the same numbers as sclang's generator.
#[test]
fn the_generator_repeats() {
    use spacedub_core::prng::{seed_mix, Rng};
    let mut r = Rng::new(12345.0);
    let a: Vec<f64> = (0..4).map(|_| r.next()).collect();
    let mut r = Rng::new(12345.0);
    let b: Vec<f64> = (0..4).map(|_| r.next()).collect();
    assert_eq!(a, b);
    // The first riddim of 2026-12-26's day, as SuperCollider listed it.
    assert_eq!(seed_mix(spacedub_core::music::clock::day_seed(spacedub_core::music::clock::day_of(1798315200.0, TZ)), 1.0) as i64, 906639792);
}

#[test]
fn four_on_the_floor_and_on_the_beat_bass() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::seed_mix;
    let feel = Feel { slow: 0.0, sparse: 0.0, static_: 0.88, bass: 6.0, restless: 0.35, phrygian: 0.65, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 1.0, fast: 0.0, dancehall: 0.0 };
    for i in 0..20 {
        let r = generate(seed_mix(i as f64, 999.0), None, &feel, 36.7);
        assert_eq!(r.skeleton, Skeleton::Steppers);
        assert_eq!(r.swing, 0.0);
        assert_eq!(r.lag, 0.0);
        let kicks: Vec<f64> = r.kick[0].iter().map(|e| e[0]).collect();
        assert_eq!(kicks, vec![0.0, 4.0, 8.0, 12.0]);
        let snares: Vec<f64> = r.snare[0].iter().map(|e| e[0]).collect();
        assert_eq!(snares, vec![4.0, 12.0]);
        for ph in &r.bass_phrases {
            for bar in ph {
                let steps: Vec<f64> = bar.iter().map(|e| e[0]).collect();
                assert_eq!(steps, vec![0.0, 4.0, 8.0, 12.0], "riddim {} drifted off the beat", i);
            }
        }
    }
}

#[test]
fn rolling_16ths_and_tempo_boost() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::seed_mix;
    let feel = Feel { slow: 0.0, sparse: 0.0, static_: 0.85, bass: 7.0, restless: 0.55, phrygian: 1.0, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 1.0, fast: 0.72, dancehall: 0.0 };
    let want = vec![1.0, 2.0, 3.0, 5.0, 6.0, 7.0, 9.0, 10.0, 11.0, 13.0, 14.0, 15.0];
    for i in 0..20 {
        let r = generate(seed_mix(i as f64, 1001.0), None, &feel, 36.7);
        assert_eq!(r.skeleton, Skeleton::Steppers);
        assert!(r.bpm >= 136.0 && r.bpm <= 171.0, "bpm {} out of darkpsy range", r.bpm);
        for ph in &r.bass_phrases {
            for bar in ph {
                let steps: Vec<f64> = bar.iter().map(|e| e[0]).collect();
                assert_eq!(steps, want, "riddim {} drifted off K-B-B-B rolling 16ths", i);
                assert!(bar.iter().all(|e| e[2] < 1.0), "rolling 16ths note length should stay < 1 step");
            }
        }
    }
}

#[test]
fn offbeat_pump_and_dark_gallop_bass() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::{midicps, seed_mix};
    let f_off = Feel { slow: 0.0, sparse: 0.0, static_: 0.85, bass: 8.0, restless: 0.4, phrygian: 0.78, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 1.0, fast: 0.12, dancehall: 0.0 };
    let f_gal = Feel { slow: 0.0, sparse: 0.0, static_: 0.86, bass: 9.0, restless: 0.52, phrygian: 1.0, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 1.0, fast: 0.62, dancehall: 0.0 };
    let want_off = vec![2.0, 6.0, 10.0, 14.0];
    let want_gal = vec![2.0, 3.0, 6.0, 7.0, 10.0, 11.0, 14.0, 15.0];
    for i in 0..20 {
        let ro = generate(seed_mix(i as f64, 1002.0), None, &f_off, 36.7);
        assert_eq!(ro.skeleton, Skeleton::Steppers);
        for ph in &ro.bass_phrases {
            for bar in ph {
                let steps: Vec<f64> = bar.iter().map(|e| e[0]).collect();
                assert_eq!(steps, want_off, "riddim {} drifted off offbeat pump", i);
                assert!(bar.iter().all(|e| midicps(ro.root as f64 + e[1]) >= 36.7 * 0.995));
            }
        }
        let rg = generate(seed_mix(i as f64, 1003.0), None, &f_gal, 36.7);
        assert_eq!(rg.skeleton, Skeleton::Steppers);
        for ph in &rg.bass_phrases {
            for bar in ph {
                let steps: Vec<f64> = bar.iter().map(|e| e[0]).collect();
                assert_eq!(steps, want_gal, "riddim {} drifted off dark gallop", i);
                assert!(bar.iter().all(|e| e[2] < 1.0), "dark gallop note length should stay < 1 step");
                assert!(bar.iter().all(|e| midicps(rg.root as f64 + e[1]) >= 36.7 * 0.995));
            }
        }
    }
}

#[test]
fn dancehall_dembow_and_tight_bass_returns() {
    use spacedub_core::music::riddim::{generate, Feel, Skeleton};
    use spacedub_core::prng::{midicps, seed_mix};
    let f_dh = Feel { slow: 0.42, sparse: 0.0, static_: 0.8, bass: 10.0, restless: 0.5, phrygian: 0.72, offbeat: 0.0, phrase4: 0.0, poly: 0.0, four_floor: 0.0, fast: 0.0, dancehall: 1.0 };
    for i in 0..20 {
        let r = generate(seed_mix(i as f64, 1004.0), None, &f_dh, 36.7);
        assert_eq!(r.skeleton, Skeleton::Steppers);
        assert_eq!(r.swing, 0.0);
        assert_eq!(r.lag, 0.0);
        let sn: Vec<f64> = r.snare[0].iter().map(|e| e[0]).collect();
        assert_eq!(sn, vec![3.0, 6.0, 11.0, 14.0], "dancehall snare should be 3-3-2 dembow");
        for ph in &r.bass_phrases {
            for bar in ph {
                assert!(!bar.is_empty());
                assert!(bar.iter().all(|e| midicps(r.root as f64 + e[1]) >= 36.7 * 0.995));
            }
        }
    }
    // With x_tight_drops (or x_four_floor / x_dancehall), every subout drop ends on a 4-bar boundary and has no clearsub.
    let mut cfg = Config::from_repo(&root(), 48000.0, TZ);
    cfg.preset_name = Some("dark rumble".into());
    let mut c = Controller::new(cfg);
    c.begin(0.0, 1798315200.0, 0.0);
    let dump = c.dump(c.seq_now());
    assert!(dump.iter().all(|l| !l.contains("clearsub")), "tight drops should never mute growl/mid after subout");
    for l in dump.iter().filter(|l| l.starts_with("DUMP gesture mute subout")) {
        let span = l.split_whitespace().nth(4).unwrap();
        let (a, b): (i64, i64) = {
            let mut it = span.split('-');
            (it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap())
        };
        assert_eq!(a % 64, 0, "subout start not on 4-bar boundary: {}", l);
        assert_eq!(b % 64, 0, "subout return not on 4-bar boundary: {}", l);
    }
}
