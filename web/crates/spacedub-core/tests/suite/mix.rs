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

/// More echo over a mix (`x_mix_echo`): at 0 the desk is as it was; up,
/// the echo climbs on every kind's way out, the last beat is thrown into
/// it, and it is let down over the way in.
#[test]
fn more_echo_over_a_mix_is_off_at_0_and_climbs_with_the_dial() {
    for kind in 1..=4u8 {
        let base = [("x_mix", 1.0), ("x_mix_kind", kind as f64)];
        let list = at("tech house", UNIX, &base).day_list(UNIX);
        let (a, b) = (list[0].clone(), list[1].clone());
        let end = a.riddim.bars * 16;
        let tail = a.riddim.mix_out.unwrap().bars * 16;
        let mut line = format!("kind {}:", kind);
        let mut was = Vec::new();
        for (i, e) in [0.0, 0.6, 1.0].into_iter().enumerate() {
            let sets = [base[0], base[1], ("x_mix_echo", e)];
            let mut c = at("tech house", a.start + 1.0, &sets);
            let out: Vec<f64> = (end - tail..end).map(|n| c.want_at("echo.fb", n)).collect();
            let thrown = (end - tail..end).filter(|n| c.want_at("snare.throw_echo", *n) > 0.5).count();
            let before = c.want_at("echo.fb", end - tail - 1);
            let mut c2 = at("tech house", b.start + 1.0, &sets);
            let inn: Vec<f64> = (0..tail).map(|n| c2.want_at("echo.fb", n)).collect();
            let after = c2.want_at("echo.fb", tail + 16);
            line += &format!(" at {:.0}% the echo goes {:.2} to {:.2} (most {:.2}), {} steps of the snare thrown, and comes in at {:.2} down to {:.2};", e * 100.0, out[0], out[out.len() - 1], out.iter().cloned().fold(0.0, f64::max), thrown, inn[0], inn[inn.len() - 1]);
            if i == 0 {
                was = out.iter().chain(inn.iter()).cloned().collect();
                // (What the kinds did by themselves: the bridge and the build throw no snare.)
                assert!(kind == 4 || thrown == 0);
            } else {
                let top = 0.55 + 0.35 * e;
                // Never under what it was, and never over 0.9.
                for (x, w) in out.iter().chain(inn.iter()).zip(was.iter()) {
                    assert!(*x >= *w - 1e-9 && *x <= w.max(0.9) + 1e-9, "kind {}: {} was {}", kind, x, w);
                }
                // (A build lets the echo down for its drop: that is the build's.)
                assert!(out[(tail / 2) as usize] >= top - 0.011 && (kind == 2 || out[out.len() - 1] >= top - 0.011), "kind {}", kind);
                assert!(inn[0] >= top - 0.011, "kind {}", kind);
                // Let down by the end of the way in, and as it was before and after.
                assert!((inn[inn.len() - 1] - was[was.len() - 1]).abs() < 0.03, "kind {}", kind);
                assert!(before < 0.75 && after < 0.75);
                if kind != 4 {
                    assert_eq!(thrown, if e >= 0.5 { (tail / 64 * 4) as usize } else { 4 }, "kind {}", kind);
                }
            }
        }
        println!("{}", line);
    }
}

/// The tease (`x_mix_tease`): in the last bars of a drum bridge the next
/// track's first hook is played, and nothing else moves.
#[test]
fn the_tease_plays_the_next_tracks_hook_over_a_drum_bridge() {
    use spacedub_core::events::voice;
    let base = [("x_mix", 1.0), ("x_mix_kind", 1.0), ("x_melodica", 0.6)];
    let list = at("tech house", UNIX, &base).day_list(UNIX);
    let mut found = 0;
    for i in 0..6 {
        let (a, b) = (list[i].clone(), list[i + 1].clone());
        if a.riddim.mix_out.is_none() {
            continue;
        }
        let end = a.riddim.bars;
        let tail = a.riddim.mix_out.unwrap().bars;
        let notes = |x: f64| {
            let mut c = at("tech house", a.start + 1.0, &[base[0], base[1], base[2], ("x_mix_tease", x)]);
            let p = c.perf(end - tail, tail);
            let named = c.dump(a.start + 1.0).iter().find(|l| l.starts_with("DUMP gesture mixout")).cloned().unwrap_or_default();
            let cut: Vec<bool> = ((end - tail) * 16..end * 16).map(|n| c.muted_at("melodica", n) && c.muted_at("horn", n) && c.muted_at("sigh", n)).collect();
            (p, named, cut)
        };
        let (off, named_off, cut_off) = notes(0.0);
        let (on, named, cut) = notes(1.0);
        let (half, _, _) = notes(0.5);
        assert!(!named_off.contains("next track") && cut_off.iter().all(|m| *m));
        if !named.contains("next track") {
            // (The next track has no such visitor: nothing is teased.)
            assert_eq!(off.len(), on.len(), "track {}", i);
            continue;
        }
        found += 1;
        let lead = |v: u8| v == voice::MELODICA || v == voice::HORN || v == voice::SIGH;
        let extra: Vec<&(u8, f64, _)> = on.iter().filter(|e| lead(e.0)).collect();
        let bar = 240.0 / a.riddim.bpm;
        println!("track {} into {} ({} into {}): {} notes of the next track's hook, the first {:.2} bars into the {} of the way out; {}", i, i + 1, a.riddim.name, b.riddim.name, extra.len(), extra.first().map_or(-1.0, |e| e.1 / bar), tail, named);
        // Its notes are there, in the last bars only, and nothing else has moved.
        assert!(!extra.is_empty() && off.iter().all(|e| !lead(e.0)), "track {}", i);
        assert_eq!(on.len() - extra.len(), off.len(), "track {}", i);
        let from = (tail - (tail / 2).clamp(1, 4)) as f64 * bar;
        assert!(extra.iter().all(|e| e.1 >= from - 0.1), "track {}", i);
        // The strip is let through for those bars and no others.
        let open = cut.iter().filter(|m| !**m).count() as i64;
        assert_eq!(open, (tail / 2).clamp(1, 4) * 16, "track {}", i);
        assert!(cut[..(cut.len() - open as usize)].iter().all(|m| *m));
        // The dial is how loud.
        let amp = |p: &Vec<(u8, f64, spacedub_core::events::NoteArgs)>| p.iter().filter(|e| lead(e.0)).map(|e| e.2[spacedub_core::events::np::AMP] as f64).sum::<f64>();
        assert!((amp(&half) / amp(&on) - 0.5).abs() < 0.02, "track {}: {}", i, amp(&half) / amp(&on));
    }
    assert!(found >= 1, "no drum bridge of the first six had a hook to tease");
}
