//! Between tracks (`x_between`, `music/lean.rs`): each riddim leans a few
//! of the preset's dials when it starts. The tests are the plan's
//! (`docs/BETWEEN_TRACKS_PLAN.md`): at 0 nothing moves; the three rules
//! that keep the preset the preset; how far; a function of the time; the
//! hand's value is what is saved.

use spacedub_core::controller::Controller;
use spacedub_core::music::lean::{lean_dial, LEAN_FEEL, LEAN_N};
use spacedub_core::params::{dial_kind, Desk};
use std::collections::BTreeMap;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const U0: f64 = 1798315200.0;
const PRESETS: [&str; 6] = ["space echo", "black ark", "deep house", "jungle dub", "ukg bounce", "dubstep"];

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn machine(preset: &str, sets: &[(&str, f64)]) -> Controller {
    let mut cfg = crate::kept(&root(), SR, TZ);
    cfg.preset_name = Some(preset.into());
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c
}
struct Sim {
    c: Controller,
    frame: f64,
    wall0: f64,
}
impl Sim {
    fn new(preset: &str, sets: &[(&str, f64)], wall0: f64) -> Sim {
        let mut c = machine(preset, sets);
        c.begin(0.0, wall0, 0.0);
        let mut s = Sim { c, frame: 0.0, wall0 };
        s.c.command("show\tstart");
        s.c.take_events();
        s.c.msgs.clear();
        s
    }
    fn run(&mut self, seconds: f64) {
        for _ in 0..((seconds * SR / 1024.0).round() as usize) {
            self.frame += 1024.0;
            let t = self.frame / SR;
            self.c.tick(self.frame, self.wall0 + t, t);
            self.c.take_events();
            self.c.msgs.clear();
        }
    }
    fn leans(&self) -> BTreeMap<String, (f64, f64)> {
        self.c.lean.map.iter().map(|(id, c)| (self.c.desk.params[*id].key.clone(), (*c, self.c.desk.values[*id]))).collect()
    }
}

/// The clock's seven as dials, from the feel a riddim was written with.
fn seven(f: [f64; 26]) -> [f64; 7] {
    [f[1], f[4], ((1.0 - f[2]) * 10000.0).round() / 10000.0, f[13], f[6], f[7], f[8]]
}

/// The plan's "Never": none of these may be on the list.
const NEVER: [&str; 40] = [
    "feel_slow", "x_fast", "x_tempo_pin", "x_house_bpm", "feel_short", "feel_gap", "feel_bass", "x_break_kind", "x_bass_kind",
    "x_bass_alt", "x_chorus_kind", "x_ring_tune", "x_arp_rate", "x_arp_shape", "x_arp_span", "x_key_move", "x_phrygian", "x_major",
    "x_b2_bass", "x_key", "duck_db", "bass_shelf_db", "bus_drive", "bus_makeup", "x_808", "x_bass_layer", "x_rumble", "x_between",
    "x_fx_colour", "cond_density", "cond_wetness", "cond_tension", "cond_auto", "lean_on", "x_four_floor", "x_dancehall",
    "x_steppers", "x_break_double", "x_break_set", "x_grime_ab",
];

#[test]
fn the_list_is_dials_that_may_lean() {
    let d = Desk::new();
    let mut seen = vec![];
    for i in 0..LEAN_N {
        let ld = lean_dial(i);
        assert!(d.index.contains_key(ld.key), "{} is not on the desk", ld.key);
        assert!(!seen.contains(&ld.key), "{} is on the list twice", ld.key);
        seen.push(ld.key);
        assert!(dial_kind(ld.key) != 2, "{} is of the timetable", ld.key);
        assert!(!NEVER.contains(&ld.key), "{} is one the plan says never leans", ld.key);
        let (strip, what) = ld.key.split_once('.').unwrap_or(("", ld.key));
        assert!(strip.is_empty() && !what.starts_with("glue_") && !what.ends_with("_db"), "{} is a level or a strip's", ld.key);
        let p = &d.params[d.id(ld.key)];
        assert!(p.save && p.lo == 0.0 && p.hi > 0.0, "{}: {} to {}", ld.key, p.lo, p.hi);
        assert!(ld.w > 0.0 && ld.w <= 1.0 && !ld.more.is_empty() && !ld.less.is_empty() && ld.more != ld.less);
        if let Some(g) = ld.gate {
            assert!(d.index.contains_key(g), "{}'s gate {} is not on the desk", ld.key, g);
        }
        // The clock's seven come first, and are the riddim's.
        if i < LEAN_FEEL {
            assert_eq!(dial_kind(ld.key), 1, "{}", ld.key);
        }
    }
}

#[test]
fn at_nought_nothing_moves() {
    for preset in PRESETS {
        // (The presets have the dial at 50% since 2026-12-29: `held` is
        // the preset from before it, with no such dial in the file.)
        let held = |sets: &[(&str, f64)]| {
            let mut cfg = crate::kept(&root(), SR, TZ);
            for y in cfg.presets.values_mut() {
                y.remove("x_between");
            }
            cfg.preset_name = Some(preset.into());
            let mut c = Controller::new(cfg);
            for (k, v) in sets {
                c.p(k, *v);
            }
            c
        };
        let a = held(&[]).day_list(U0);
        let b = machine(preset, &[("x_between", 0.0)]).day_list(U0);
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b.iter()) {
            assert!(x.riddim.seed == y.riddim.seed && x.riddim.feel == y.riddim.feel && x.start == y.start, "{}", preset);
        }
        let mut s = Sim::new(preset, &[("x_between", 0.0), ("x_wander", 0.0), ("x_wander_move", 0.0), ("x_bass_free", 0.0)], U0);
        let before: Vec<f64> = s.c.desk.values.clone();
        s.run(2.0);
        assert!(s.c.lean.map.is_empty() && s.c.lean.text.is_empty());
        // (What the conductor plays moves: only the list's dials are looked at.)
        for i in 0..LEAN_N {
            let id = s.c.desk.id(lean_dial(i).key);
            assert_eq!(s.c.desk.values[id], before[id], "{} {}", preset, lean_dial(i).key);
        }
    }
}

/// Over a whole day of riddims on six presets with the dial at 1.
#[test]
fn the_three_rules_and_how_far() {
    for preset in PRESETS {
        let c0 = machine(preset, &[("x_between", 0.0), ("x_wander", 0.0), ("x_wander_move", 0.0), ("x_bass_free", 0.0)]);
        let c = machine(preset, &[("x_between", 1.0), ("x_wander", 0.0), ("x_wander_move", 0.0), ("x_bass_free", 0.0)]);
        let plain = c0.day_list(U0);
        let list = c.day_list(U0);
        // The timetable is the preset's: no riddim's length or tempo moves.
        assert_eq!(plain.len(), list.len(), "{}: the day has another number of riddims", preset);
        let base = c.feel_now();
        let (mut counts, mut far, mut shared, mut feels) = (vec![], vec![], 0, 0);
        let mut last: Vec<usize> = vec![];
        for (e0, e) in plain.iter().zip(list.iter()) {
            assert!(e0.start == e.start && e0.end == e.end && e0.riddim.bpm == e.riddim.bpm && e0.riddim.bars == e.riddim.bars, "{}: riddim {} of the day moved in time", preset, e.k);
            let f = e.riddim.feel.unwrap();
            // What is not of the clock's seven is the preset's.
            for j in [0, 3, 5, 9, 10, 11, 12, 14, 15, 16, 17, 18] {
                // (The bass style is the track's where the preset gives it
                // others to draw: `feel_bass_b` and after.)
                if j == 3 && (base.bass_b + base.bass_c + base.bass_d) > 0.0 {
                    continue;
                }
                assert_eq!(f[j], base.key()[j], "{}: the feel's {} moved", preset, j);
            }
            // (A pool's draw, a lead or a palette for the track, is not
            // one of Between's few.)
            let lean: Vec<(usize, f64, usize)> = c.lean_compute(Some((e.day, e.k)), e.start).into_iter().filter(|l| l.2 < LEAN_N).collect();
            assert!(lean.len() <= 6, "{}: {} dials lean", preset, lean.len());
            let mut n_far = 0;
            for (id, v, i) in &lean {
                let p = &c.desk.params[*id];
                let ld = lean_dial(*i);
                assert_eq!(p.key, ld.key);
                // (The clock's seven lean from the feel, in twentieths.)
                let centre = if *i < LEAN_FEEL { (c.centre(*id) / 0.05).round() * 0.05 } else { c.centre(*id) };
                let step = if *i < LEAN_FEEL { 0.05 } else { 0.001 * (p.hi - p.lo) };
                assert!(centre > p.lo + 0.0004 * (p.hi - p.lo), "{}: {} was at the bottom and leans", preset, p.key);
                assert!(*v > p.lo + 0.0004 * (p.hi - p.lo), "{}: {} was up and is at the bottom", preset, p.key);
                assert!(*v <= p.hi, "{}: {} is past the top", preset, p.key);
                let room = (centre - p.lo).min(p.hi - centre).min(0.3 * (p.hi - p.lo));
                assert!((v - centre).abs() <= (ld.w * room) + step + 1e-9, "{}: {} leans {} from {}", preset, p.key, v, centre);
                if (v - centre).abs() > 0.1 * (p.hi - p.lo) {
                    n_far += 1;
                }
                if let Some(g) = ld.gate {
                    assert!(c.get(g) > 0.0, "{}: {} leans with {} off", preset, p.key, g);
                }
            }
            // The feel the riddim was written with is the lean's.
            for (id, v, i) in lean.iter().filter(|l| l.2 < LEAN_FEEL) {
                let got = seven(f)[*i];
                assert!((got - v).abs() < 1e-6, "{}: {} was written at {} and shows {}", preset, c.desk.params[*id].key, got, v);
                feels += 1;
            }
            let now: Vec<usize> = lean.iter().map(|l| l.2).collect();
            shared += now.iter().filter(|i| last.contains(i)).count();
            last = now;
            counts.push(lean.len());
            far.push(n_far);
        }
        counts.sort();
        far.sort();
        let total: usize = counts.iter().sum();
        println!("{}: {} riddims, {} to {} dials lean (median {}), median {} of them a tenth of the range or more, {} of {} the same as the riddim before, {} of the clock's", preset, list.len(), counts[0], counts[counts.len() - 1], counts[counts.len() / 2], far[far.len() / 2], shared, total, feels);
        assert!(counts[counts.len() / 2] >= 3, "{}: the median riddim leans {} dials", preset, counts[counts.len() / 2]);
        // Two tracks in a row seldom differ in the same thing.
        assert!(shared * 8 <= total, "{}: {} of {} leans were the riddim before's too", preset, shared, total);
    }
}

#[test]
fn it_is_a_function_of_the_time() {
    // The day dealt twice is the same day.
    let a = machine("space echo", &[("x_between", 1.0)]).day_list(U0);
    let b = machine("space echo", &[("x_between", 1.0)]).day_list(U0);
    for (x, y) in a.iter().zip(b.iter()) {
        assert!(x.riddim.seed == y.riddim.seed && x.riddim.feel == y.riddim.feel && x.start == y.start);
    }
    // Joined half way through a riddim, the desk is the one of a machine
    // that played it from before it started.
    let e = a.iter().find(|e| e.start > U0 + 600.0 && (e.end - e.start) > 120.0).unwrap();
    let mut early = Sim::new("space echo", &[("x_between", 1.0)], e.start - 20.0);
    early.run(80.0);
    let mut late = Sim::new("space echo", &[("x_between", 1.0)], e.start + 60.0);
    late.run(0.5);
    assert!(!late.leans().is_empty(), "nothing leans on the riddim joined");
    assert_eq!(early.leans(), late.leans());
    assert_eq!(early.c.lean.text, late.c.lean.text);
    println!("this track: {}", late.c.lean.text);
}

#[test]
fn the_hand_keeps_its_place() {
    let mut s = Sim::new("space echo", &[("x_between", 1.0)], U0);
    s.run(1.0);
    let leans = s.leans();
    assert!(leans.len() >= 3, "{:?}", leans);
    // A save in the middle of a leaned riddim has where the hand left
    // each dial, and nothing has "changed since".
    let saved = s.c.tuning();
    for (k, (centre, now)) in &leans {
        assert!((now - centre).abs() > 1e-6, "{} leans nowhere", k);
        assert_eq!(saved[k], *centre, "{}", k);
    }
    assert!(s.c.preset_changes().iter().all(|(k, _, _)| k == "x_between"), "{:?}", s.c.preset_changes());
    // A dial a hand moves is the hand's until the next riddim starts.
    let (key, (centre, _)) = leans.iter().find(|(k, _)| (0..LEAN_FEEL).all(|i| lean_dial(i).key != k.as_str())).unwrap();
    let to = (centre * 0.5).max(0.02);
    s.c.p(key, to);
    s.run(1.0);
    assert_eq!(s.c.get(key), to);
    s.c.p("x_between", 0.9);
    s.run(1.0);
    assert_eq!(s.c.get(key), to, "the dial itself moved and took {} from the hand", key);
    // Stop puts every dial back where the hand left it.
    s.c.command("show\tstop");
    assert!(s.c.lean.map.is_empty() && s.c.lean.text.is_empty());
    for (k, (centre, _)) in &leans {
        if k != key {
            assert_eq!(s.c.get(k), *centre, "{}", k);
        }
    }
    // And one of the clock's seven a hand moves re-writes the riddim from
    // where the hand put it, with no lean on that dial.
    let mut found = false;
    for hour in 0..12 {
        let mut s = Sim::new("space echo", &[("x_between", 1.0)], U0 + 3600.0 * hour as f64);
        s.run(0.5);
        let leans = s.leans();
        if let Some((key, _)) = leans.iter().find(|(k, _)| (0..LEAN_FEEL).any(|i| lean_dial(i).key == k.as_str())) {
            s.c.p(key, 0.35);
            s.run(2.0);
            assert_eq!(s.c.get(key), 0.35, "{} was leant again under the hand", key);
            let wrote = seven(s.c.seq.riddim.as_ref().unwrap().feel.unwrap());
            let i = (0..LEAN_FEEL).find(|i| lean_dial(*i).key == key.as_str()).unwrap();
            assert!((wrote[i] - 0.35).abs() < 1e-6, "{} was written at {}", key, wrote[i]);
            found = true;
            break;
        }
    }
    assert!(found, "no riddim in twelve hours leans one of the clock's seven");
}

#[test]
fn a_preset_loaded_leans_at_once() {
    let mut s = Sim::new("black ark", &[("x_between", 0.0), ("x_wander", 0.0), ("x_wander_move", 0.0), ("x_bass_free", 0.0)], U0);
    s.run(1.0);
    assert!(s.leans().is_empty());
    s.c.p("x_between", 1.0);
    s.run(1.0);
    let a = s.leans();
    assert!(!a.is_empty());
    // Back to 0: every dial where the hand left it.
    s.c.p("x_between", 0.0);
    s.run(1.0);
    assert!(s.leans().is_empty());
    for (k, (centre, _)) in &a {
        assert_eq!(s.c.get(k), *centre, "{}", k);
    }
    // A preset loaded with the dial up leans straight away, around its own values.
    s.c.p("x_between", 1.0);
    s.run(1.0);
    s.c.command("preset_load\tspace echo");
    s.c.p("x_between", 1.0);
    s.run(1.5);
    let b = s.leans();
    assert!(!b.is_empty());
    let cfg = crate::kept(&root(), SR, TZ);
    let y = &cfg.presets["space echo"];
    for (k, (centre, _)) in &b {
        let p = &s.c.desk.params[s.c.desk.id(k)];
        assert_eq!(*centre, y.get(k).copied().unwrap_or(p.def), "{}", k);
    }
}

/// Every preset has the dial at 50% but the two that are one exact idea
/// and the starting tuning (Eli, 2026-12-29).
#[test]
fn the_presets_have_it_at_a_half() {
    let cfg = crate::kept(&root(), SR, TZ);
    for (name, y) in &cfg.presets {
        let want = if ["plain", "bare", "e1"].contains(&name.as_str()) { None } else { Some(0.5) };
        assert_eq!(y.get("x_between").copied(), want, "{}", name);
    }
}

/// With the station on, the lean is taken around the station's mix for
/// that riddim, and the timetable is still the station's.
#[test]
fn the_station_leans_too() {
    let make = |x: f64| {
        let mut cfg = crate::kept(&root(), SR, TZ);
        for p in ["space echo", "deep night"] {
            cfg.presets.get_mut(p).unwrap().insert("x_between".into(), x);
        }
        cfg.preset_name = Some("space echo".into());
        cfg.station = Some((true, "space echo".into(), "deep night".into(), 86400.0));
        cfg
    };
    let plain = Controller::new(make(0.0)).day_list(U0);
    let leant = Controller::new(make(1.0)).day_list(U0);
    assert_eq!(plain.len(), leant.len());
    let mut differ = 0;
    for (a, b) in plain.iter().zip(leant.iter()) {
        assert!(a.start == b.start && a.end == b.end && a.riddim.bpm == b.riddim.bpm, "riddim {} moved in time", a.k);
        if a.riddim.feel != b.riddim.feel {
            differ += 1;
        }
    }
    assert!(differ * 2 > plain.len(), "{} of {} riddims were written with a lean", differ, plain.len());
    let mut c = Controller::new(make(1.0));
    c.begin(0.0, U0, 0.0);
    c.command("show\tstart");
    let mut s = Sim { c, frame: 0.0, wall0: U0 };
    s.run(1.0);
    let leans = s.leans();
    assert!(leans.len() >= 3, "{:?}", leans);
    // Where each rests is the station's mix, between the two presets.
    let cfg = make(1.0);
    for (k, (centre, now)) in &leans {
        let p = &s.c.desk.params[s.c.desk.id(k)];
        let a = cfg.presets["space echo"].get(k).copied().unwrap_or(p.def);
        let b = cfg.presets["deep night"].get(k).copied().unwrap_or(p.def);
        assert!(*centre >= a.min(b) - 1e-9 && *centre <= a.max(b) + 1e-9, "{}: rests at {} with the presets at {} and {}", k, centre, a, b);
        assert!((now - centre).abs() > 1e-6);
    }
}

// ---- Wander (`x_wander`, `x_wander_move`) ----

use spacedub_core::music::lean::{wander_at, wander_draws, wander_place, WANDER, WANDER_N};

#[test]
fn wander_gives_every_dial_of_its_list_that_is_up_a_place_for_the_track() {
    for preset in ["acid warehouse", "dubstep", "techno", "jungle dub"] {
        let mut places: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for n in 0..6 {
            let s = Sim::new(preset, &[("x_wander", 1.0), ("x_between", 0.0)], U0 + (n as f64 * 3600.0));
            let leans = s.leans();
            for w in WANDER.iter() {
                let id = s.c.desk.id(w.key);
                let p = &s.c.desk.params[id];
                let r = p.hi - p.lo;
                let gate = w.gate.is_none_or(|g| s.c.centre_key(g) > 0.0005);
                match leans.get(w.key) {
                    // (A dial at the bottom that the wildcard has brought
                    // in as this track's guest, at the guest's level.)
                    Some((c, v)) if *c <= p.lo && spacedub_core::music::lean::WILD.iter().any(|g| g.1.iter().any(|d| d.0 == w.key && (d.1 - *v).abs() < 1e-9)) => {}
                    Some((c, v)) => {
                        assert!(gate && *c > p.lo, "{} {}: wanders from the bottom or behind a shut gate", preset, w.key);
                        assert!(*v >= c.min(p.lo + (0.08 * r)) - 1e-9 && *v >= c - (0.45 * r) - 0.002, "{} {}: {} from {}", preset, w.key, v, c);
                        assert!(*v <= c.max(p.lo + (w.top * r)) + 0.002 && *v <= c + (0.25 * r) + 0.002, "{} {}: {} from {}", preset, w.key, v, c);
                        places.entry(w.key.into()).or_default().push(*v);
                    }
                    None => assert!(!gate || s.c.centre(id) - p.lo <= 0.0005 * r, "{} {}: up and not wandering", preset, w.key),
                }
            }
            // Only the list: with Between at rest nothing else has moved.
            // (And the pools' dials, where a track drew another choice, and
            // the wildcard's guest, which the presets have had since
            // 2027-01-01.)
            assert!(leans.keys().all(|k| WANDER.iter().any(|w| w.key == k.as_str()) || spacedub_core::music::lean::POOL.iter().any(|p| p.0 == k.as_str()) || spacedub_core::music::lean::WILD.iter().any(|g| g.1.iter().any(|d| d.0 == k.as_str()))), "{}: {:?}", preset, leans.keys());
        }
        for (k, v) in &places {
            let (lo, hi) = (v.iter().cloned().fold(f64::MAX, f64::min), v.iter().cloned().fold(f64::MIN, f64::max));
            println!("{} {}: {:?}", preset, k, v);
            assert!(hi - lo > 0.05, "{} {}: six tracks within {} of each other", preset, k, hi - lo);
        }
    }
}

/// The chopper rests (q356): on a stretch that goes down it is at its
/// place when the stretch begins and ends and at nothing in the middle,
/// in about a quarter of the stretches; and no other dial goes under its
/// own floor.
#[test]
fn the_chopper_rests_at_nothing_for_a_stretch() {
    use spacedub_core::music::lean::wander_at_in;
    let j = WANDER.iter().position(|w| w.key == "x_space_chop").unwrap();
    assert!(WANDER[j].rest && WANDER.iter().filter(|w| w.rest).count() == 1);
    let (mut rests, mut all) = (0, 0);
    for k in 0..60 {
        for block in 0..8 {
            let at = |ph: f64| wander_at_in(0.4, 0.0, 1.0, 1.0, 16.0, (block as f64 + ph) * 16.0, 20850, k, j, Some((0.25, 0.5)), true);
            assert_eq!(at(0.0), 0.4);
            let mid = at(0.5);
            all += 1;
            if mid < 0.2 {
                rests += 1;
                assert_eq!((mid, at(0.35), at(0.65)), (0.0, 0.0, 0.0));
                assert!(at(0.1) > 0.2 && at(0.9) > 0.2);
            } else {
                assert!((0.25..=0.5).contains(&mid), "{}", mid);
            }
            // (Without the rest, as every other dial has it: never under the floor.)
            assert!(wander_at_in(0.4, 0.0, 1.0, 1.0, 16.0, (block as f64 + 0.5) * 16.0, 20850, k, j, Some((0.25, 0.5)), false) >= 0.25);
        }
    }
    println!("{} of {} stretches rest", rests, all);
    assert!(rests * 100 >= all * 15 && rests * 100 <= all * 35);
}

#[test]
fn a_dial_moves_inside_the_track_and_comes_back_and_not_all_the_time() {
    // The numbers themselves: out and back within a stretch, never past
    // the dial's ends, and still in about half the stretches.
    let (mut still, mut all) = (0, 0);
    for k in 0..40 {
        for j in 0..WANDER_N {
            for block in 0..6 {
                let len = WANDER[j].bars;
                let at = |ph: f64| wander_at(0.5, 0.0, 1.0, 1.0, len, (block as f64 + ph) * len, 20850, k, j);
                assert_eq!(at(0.0), 0.5);
                let mid = at(0.5);
                assert!((0.05 - 1e-9..=0.95 + 1e-9).contains(&mid), "{}", mid);
                assert!((at(0.25) - 0.5).abs() <= (mid - 0.5).abs() + 0.011);
                all += 1;
                if mid == 0.5 {
                    still += 1;
                }
            }
        }
    }
    assert!((still as f64 / all as f64 - 0.5).abs() < 0.08, "{} of {} stretches still", still, all);
    let moving = (0..200).flat_map(|k| wander_draws(20850, k)).filter(|d| d.1 < 0.6).count();
    assert!((moving as f64 / (200.0 * WANDER_N as f64) - 0.6).abs() < 0.05, "{}", moving);
    assert_eq!(wander_place(0.5, 0.0, 1.0, 1.0, 0.0, 0.9), 0.5);

    // And in the machine: over four minutes of a track some dial leaves
    // its place and every dial is back where the hand left it at the end.
    let mut found = false;
    for n in 0..8 {
        let mut s = Sim::new("acid warehouse", &[("x_wander", 1.0), ("x_wander_move", 1.0)], U0 + (n as f64 * 3600.0));
        let hand: BTreeMap<String, f64> = s.leans().iter().map(|(k, (c, _))| (k.clone(), *c)).collect();
        let place: BTreeMap<String, f64> = s.leans().iter().map(|(k, (_, v))| (k.clone(), *v)).collect();
        let mut far: f64 = 0.0;
        for _ in 0..120 {
            s.run(2.0);
            for (k, (_, v)) in s.leans() {
                if let Some(p) = place.get(&k) {
                    far = far.max((v - p).abs());
                }
            }
        }
        if far > 0.1 {
            found = true;
        }
        s.c.lean_clear();
        for (k, c) in &hand {
            assert!((s.c.get(k) - c).abs() < 1e-6, "{}: {} and the hand left {}", k, s.c.get(k), c);
        }
    }
    assert!(found, "nothing moved on eight tracks");
}
