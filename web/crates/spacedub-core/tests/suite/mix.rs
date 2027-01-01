//! Mix between tracks (`x_mix` and its four; spec.md, "Mix between
//! tracks"): the timetable, the glide of the tempo and what is cut on
//! the way out of a track and into the next.

use spacedub_core::controller::Controller;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn at(preset: &str, unix: f64, sets: &[(&str, f64)]) -> Controller {
    let mut cfg = crate::kept(&root(), SR, TZ);
    cfg.preset_name = Some(preset.into());
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, unix, 0.0);
    c.send_band();
    c.mono = 5.0;
    c.perf(0, 1);
    c
}

#[test]
fn at_rest_every_track_washes_out() {
    let c = at("tech house", UNIX, &[]);
    for e in c.day_list(UNIX) {
        assert!(e.riddim.mix_in.is_none() && e.riddim.mix_out.is_none() && e.riddim.airlock >= 1);
    }
}

#[test]
fn the_day_is_in_sets_and_the_tracks_are_the_same_tracks() {
    let off = at("tech house", UNIX, &[]).day_list(UNIX);
    let c = at("tech house", UNIX, &[("x_mix", 1.0)]);
    let on = c.day_list(UNIX);
    let (mut run, mut runs) = (1usize, Vec::new());
    for (i, e) in on.iter().enumerate() {
        let r = &e.riddim;
        // The same tracks in the same order: only their edges differ.
        if i < 200 {
            assert_eq!(r.seed, off[i].riddim.seed, "track {}", i);
            assert_eq!(r.bpm, off[i].riddim.bpm);
        }
        assert!((e.end - e.start - r.seconds()).abs() < 1e-6 || i + 1 == on.len());
        if i + 1 < on.len() {
            assert!((on[i + 1].start - e.end).abs() < 1e-9);
            // One track's way out is the next one's way in.
            assert_eq!(r.mix_out.map(|m| (m.kind, m.bars, m.glide)), on[i + 1].riddim.mix_in.map(|m| (m.kind, m.bars, m.glide)), "track {}", i);
        }
        match r.mix_out {
            Some(m) => {
                assert_eq!(r.airlock, 0);
                assert_eq!(m.bpm, on[i + 1].riddim.bpm);
                run += 1;
            }
            None => {
                assert!(r.airlock >= 1);
                runs.push(run);
                run = 1;
            }
        }
    }
    // (The day's last set is cut by the day.)
    runs.pop();
    runs.pop();
    println!("sets of a day of tech house: {:?}", &runs[..12]);
    assert!(runs.iter().all(|n| (4..=7).contains(n)), "{:?}", runs);
    let kinds: Vec<u8> = on.iter().filter_map(|e| e.riddim.mix_out.map(|m| m.kind)).collect();
    for k in 1..=3u8 {
        assert!(kinds.contains(&k), "no mix of kind {} in the day", k);
    }
}

#[test]
fn the_tempo_glides_to_the_next_tracks_and_the_track_ends_on_time() {
    let list = at("tech house", UNIX, &[("x_mix", 1.0), ("x_mix_kind", 1.0), ("x_lift", 0.0)]).day_list(UNIX);
    let e = list.iter().find(|e| e.riddim.mix_out.is_some_and(|m| m.glide && m.bpm != e.riddim.bpm)).unwrap().clone();
    let c = at("tech house", e.start + 1.0, &[("x_mix", 1.0), ("x_mix_kind", 1.0), ("x_lift", 0.0)]);
    let r = c.seq.riddim.clone().unwrap();
    assert_eq!(r.seed, e.riddim.seed);
    let m = r.mix_out.unwrap();
    let end = r.bars * 16;
    assert!((c.time_of(end as f64) - (e.end - e.start)).abs() < 1e-6, "{} against {}", c.time_of(end as f64), e.end - e.start);
    let first = c.time_of(1.0) - c.time_of(0.0);
    let last = c.time_of(end as f64) - c.time_of((end - 1) as f64);
    println!("{} to {} BPM over {} bars: the first sixteenth {:.5} s, the last {:.5} (the next track's {:.5})", r.bpm, m.bpm, m.bars, first, last, 15.0 / m.bpm);
    assert!((first - (15.0 / r.bpm)).abs() < 1e-9);
    assert!((last - (15.0 / m.bpm)).abs() < (15.0 / r.bpm - 15.0 / m.bpm).abs() / (m.bars * 16) as f64);
    // A change over the glide's limit jumps: no map, and a stop.
    let list = at("tech house", UNIX, &[("x_mix", 1.0), ("x_mix_glide", 0.0)]).day_list(UNIX);
    for e in list.iter().filter(|e| e.riddim.mix_out.is_some_and(|m| m.bpm != e.riddim.bpm)) {
        let m = e.riddim.mix_out.unwrap();
        assert!(!m.glide && m.kind == 4);
    }
}

#[test]
fn the_kick_plays_through_every_mix_but_the_stop() {
    for kind in 1..=4u8 {
        let sets = [("x_mix", 1.0), ("x_mix_kind", kind as f64)];
        let list = at("tech house", UNIX, &sets).day_list(UNIX);
        let (a, b) = (list[0].clone(), list[1].clone());
        assert_eq!(a.riddim.mix_out.unwrap().kind, kind);
        let c = at("tech house", a.start + 1.0, &sets);
        let end = a.riddim.bars * 16;
        let tail = a.riddim.mix_out.unwrap().bars * 16;
        let kick_out = (end - tail..end).filter(|n| c.muted_at("kick", *n)).count();
        let bass_out = (end - tail..end).filter(|n| c.muted_at("bass", *n)).count();
        let c2 = at("tech house", b.start + 1.0, &sets);
        assert!(b.riddim.mix_in.is_some());
        let kick_in = (0..128).filter(|n| c2.muted_at("kick", *n)).count();
        let bass_in = (0..128).filter(|n| c2.muted_at("bass", *n)).count();
        println!("kind {}: of the last {} steps the kick is cut for {} and the bass for {}; of the next track's first 128 the kick {} and the bass {}", kind, tail, kick_out, bass_out, kick_in, bass_in);
        assert_eq!(kick_in, 0);
        match kind {
            1 => assert!(kick_out == 0 && bass_out == tail as usize && bass_in == 128),
            2 => assert!(kick_out <= 8 && bass_out == tail as usize && bass_in == 0),
            3 => assert!(kick_out == 0 && bass_out == (tail / 2) as usize && bass_in == 64),
            _ => assert!(kick_out == 8 && bass_out == 8 && bass_in == 0),
        }
    }
}

/// Hold on a track that is mixed into and out of: the track as it is
/// with no mix, from the same start, round and round.
#[test]
fn hold_loops_a_mixed_track_as_the_track_it_is_with_no_mix() {
    let sets = [("x_mix", 1.0)];
    let off = at("tech house", UNIX, &[]).day_list(UNIX);
    let list = at("tech house", UNIX, &sets).day_list(UNIX);
    // (Nothing is kept where nothing is mixed.)
    assert!(list.iter().all(|e| e.plain.is_some() == (e.riddim.mix_in.is_some() || e.riddim.mix_out.is_some())));
    assert!(off.iter().all(|e| e.plain.is_none()));
    let (i, e) = list.iter().enumerate().find(|(_, e)| e.riddim.mix_in.is_some() && e.riddim.mix_out.is_some()).unwrap();
    let plain = e.plain.clone().unwrap();
    assert_eq!((plain.seed, plain.bars, plain.airlock), (off[i].riddim.seed, off[i].riddim.bars, off[i].riddim.airlock));
    assert!(plain.mix_in.is_none() && plain.mix_out.is_none() && plain.airlock >= 1);
    let life = plain.seconds();
    let bar = 240.0 / plain.bpm;
    for (what, now, wraps) in [("in the way in", e.start + 2.5 * bar, 0.0), ("in the middle", e.start + 40.5 * bar, 0.0), ("in the way out", e.end - 2.5 * bar, 1.0)] {
        let mut c = at("tech house", now, &sets);
        c.band_op("play");
        c.tick(0.0, now, 5.0);
        let was = c.seq.riddim.clone().unwrap();
        assert!(was.mix_in.is_some() && was.mix_out.is_some(), "{}", what);
        let step_was = c.seq.next_step;
        c.band_op("hold");
        let p = c.schedule(now);
        assert!(p.riddim.mix_in.is_none() && p.riddim.mix_out.is_none() && p.riddim.airlock == plain.airlock && p.riddim.bars == plain.bars, "{}", what);
        assert!((p.start - (e.start + wraps * life)).abs() < 1e-6, "{}: {} s from the track's start", what, p.start - e.start);
        // Round and round, a whole life at a time.
        let later = c.schedule(now + 2.5 * life);
        let turns = (later.start - e.start) / life;
        assert!((turns - turns.round()).abs() < 1e-9 && turns.round() >= 2.0, "{}: {}", what, turns);
        // The band goes over to it in place: no way in or out in its
        // script, and where the hand was not past its end the steps go on.
        c.tick(0.03 * SR, now + 0.03, 5.03);
        let r = c.seq.riddim.clone().unwrap();
        assert!(r.mix_in.is_none() && r.mix_out.is_none(), "{}", what);
        println!("{}: step {} before and {} after, bar {} of {} (its own {} and an airlock of {})", what, step_was, c.seq.next_step, c.seq.next_step / 16, r.bars, r.bars - r.airlock, r.airlock);
        if wraps == 0.0 {
            assert!((c.seq.next_step - step_was).abs() <= 8, "{}", what);
        } else {
            assert!(c.seq.next_step < step_was && c.seq.next_step >= 0);
        }
        // Let go: the broadcast, with its mix.
        c.band_op("unhold");
        assert!(c.schedule(now).riddim.mix_out.is_some());
    }
}
