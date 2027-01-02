//! Classic basslines (spec.md, "Classic basslines"; `music/catalog.rs`):
//! the file is read and a bad line refused, only a Roots dub preset
//! draws a line, the same moment draws the same one, and a line is
//! played as it is written whatever the dials would do to a bass.

use spacedub_core::controller::Controller;
use spacedub_core::events::{np, voice};
use spacedub_core::music::catalog::Catalog;
use spacedub_core::music::clock::Entry;
use spacedub_core::prng::cpsmidi;
use std::sync::Arc;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
/// The tests' own catalog: every track draws a line.
pub fn synthetic() -> Arc<Catalog> {
    Arc::new(Catalog::parse(&std::fs::read_to_string(root().join("web/crates/spacedub-core/tests/fixtures/riddims.tsv")).unwrap()))
}
fn at(preset: Option<&str>, cat: Arc<Catalog>, unix: f64, sets: &[(&str, f64)]) -> Controller {
    let mut cfg = crate::kept(&root(), SR, TZ);
    cfg.preset_name = preset.map(|p| p.to_string());
    cfg.catalog = Some(cat);
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, unix, 0.0);
    c.send_band();
    c.mono = 5.0;
    c
}
fn lines_of(list: &[Entry]) -> Vec<Option<usize>> {
    list.iter().map(|e| e.riddim.catalog).collect()
}

#[test]
fn the_file_is_read_and_a_line_that_cannot_be_played_as_written_is_refused() {
    let c = synthetic();
    assert_eq!(c.lines.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["syn-one", "syn-two", "syn-four", "syn-fast"]);
    assert_eq!((c.version, c.odds), (7.0, (1.0, 1.0)));
    assert_eq!(c.refused.len(), 2, "{:?}", c.refused);
    assert!(c.refused[0].starts_with("syn-wide: 24 semitones"), "{:?}", c.refused);
    assert!(c.refused[1].starts_with("syn-off: an onset off the sixteenths"), "{:?}", c.refused);
    // A pickup is written before the loop and played at its end.
    let two = &c.lines[1];
    assert!(two.notes.last().map(|n| n.onset == 30 && n.pickup && n.pitch == -5).unwrap());
    // A slide is the fifth number of a note, and few notes have one.
    assert_eq!(c.lines[0].notes.iter().map(|n| n.slide).collect::<Vec<_>>(), [0.0, 0.0, 2.0, 0.0]);
    assert!(Catalog::shipped().lines.iter().all(|l| l.notes.iter().filter(|n| n.slide > 0.0).count() <= 3));
    // What is played is what is written: every onset, length, pitch and
    // level, in its order, and nothing else.
    for cat in [c.clone(), Catalog::shipped()] {
        for l in &cat.lines {
            let pat = l.pattern();
            assert_eq!(pat.len(), l.bars);
            let back: Vec<(i32, f64, i32, f64)> = pat.iter().enumerate().flat_map(|(b, bar)| bar.iter().map(move |e| ((b as i32 * 16) + e[0] as i32, e[2], e[1] as i32, e[3]))).collect();
            assert_eq!(back, l.notes.iter().map(|n| (n.onset, n.len, n.pitch, n.level)).collect::<Vec<_>>(), "{}", l.id);
            // (And its slides, which are the file's: no other note has one.)
            assert!(pat.iter().flatten().all(|e| e[0] == e[0].floor()));
            assert_eq!(pat.iter().flatten().map(|e| e[4]).collect::<Vec<_>>(), l.notes.iter().map(|n| n.slide).collect::<Vec<_>>(), "{}", l.id);
            assert_eq!(l.chord_plan().len(), l.bars);
        }
    }
    // A chord for each bar: the file's, or the one the bar's notes are in.
    assert_eq!(c.lines[2].chord_plan(), [0, 0, 6, 3]);
    assert_eq!(c.lines[1].chord_plan(), [0, 3]);
}

#[test]
fn the_catalog_of_the_repository_is_whole() {
    let c = Catalog::shipped();
    assert!(c.refused.is_empty(), "config/riddims.tsv has lines that are not played: {:?}", c.refused);
    assert!((10..=20).contains(&c.lines.len()), "{} lines", c.lines.len());
    let major = c.lines.iter().filter(|l| l.mode.is_major()).count();
    assert!(major * 3 >= c.lines.len() * 2, "{} of {} lines are major: two thirds are to be", major, c.lines.len());
    assert_eq!(c.odds, (1.0, 3.0));
    // Every line has a place on the sub as it is calibrated, and is
    // allowed at the tempos the Roots dub presets play.
    for l in &c.lines {
        assert!(l.root_for(30, spacedub_core::safety::LOWEST_HZ).is_some(), "{} has no root", l.id);
        assert!(l.bpm.0 <= 84.0 && l.bpm.1 >= 132.0, "{}: {:?}", l.id, l.bpm);
    }
    // The list of presets is the Roots dub category of both pages.
    for page in ["panel/static/index.html", "web/app/index.html"] {
        let text = std::fs::read_to_string(root().join(page)).unwrap();
        let row = text.lines().find(|l| l.trim_start().starts_with("['Roots dub', [")).unwrap_or_else(|| panic!("{} has no Roots dub category", page));
        let inner = &row[row.find(", [").unwrap() + 3..row.rfind("]]").unwrap()];
        let names: Vec<String> = inner.split(',').map(|s| s.trim().trim_matches('\'').to_string()).collect();
        assert_eq!(names, c.presets, "{}", page);
    }
}

#[test]
fn only_a_roots_dub_preset_draws_a_line() {
    let syn = synthetic();
    let day = |preset: Option<&str>| lines_of(&at(preset, syn.clone(), UNIX, &[]).day_list(UNIX));
    let roots = day(Some("steppers"));
    assert!(roots.iter().all(|l| l.is_some()), "{:?}", roots);
    // The fast line's tempos are nobody's: it is never drawn.
    assert!(roots.iter().all(|l| *l != Some(3)));
    // Another category, a session with no preset, and a station with one
    // foot outside the category: the generator's alone.
    assert!(day(Some("tech house")).iter().all(|l| l.is_none()));
    assert!(day(None).iter().all(|l| l.is_none()));
    let mut c = at(Some("steppers"), syn.clone(), UNIX, &[]);
    c.station_set(true, "steppers", "tech house", 86400.0);
    assert!(lines_of(&c.day_list(UNIX)).iter().all(|l| l.is_none()));
    c.station_set(true, "steppers", "melodic", 86400.0);
    assert!(lines_of(&c.day_list(UNIX)).iter().all(|l| l.is_some()));
    // With no catalog, or an empty one, the day is the day there was.
    let plain = at(Some("steppers"), Arc::new(Catalog::default()), UNIX, &[]).day_list(UNIX);
    assert!(lines_of(&plain).iter().all(|l| l.is_none()));
    let other = at(Some("tech house"), Arc::new(Catalog::default()), UNIX, &[]).day_list(UNIX);
    let same = at(Some("tech house"), syn, UNIX, &[]).day_list(UNIX);
    assert_eq!(other.iter().map(|e| (e.riddim.seed, e.start, e.riddim.name.clone())).collect::<Vec<_>>(), same.iter().map(|e| (e.riddim.seed, e.start, e.riddim.name.clone())).collect::<Vec<_>>());
}

#[test]
fn the_same_moment_draws_the_same_line_and_no_line_twice_running() {
    let syn = synthetic();
    let a = at(Some("steppers"), syn.clone(), UNIX, &[]).day_list(UNIX);
    let b = at(Some("steppers"), syn.clone(), UNIX + 40000.0, &[]).day_list(UNIX);
    let key = |l: &[Entry]| l.iter().map(|e| (e.riddim.catalog, e.riddim.root, e.start, e.riddim.bass.clone())).collect::<Vec<_>>();
    assert_eq!(key(&a), key(&b));
    let ls = lines_of(&a);
    assert!(ls.windows(2).all(|w| w[0] != w[1]), "{:?}", ls);
    // The tempo, the drums and the length are the generator's: the day
    // is the same tracks at the same times, each with or without a line.
    let plain = at(Some("steppers"), Arc::new(Catalog::default()), UNIX, &[]).day_list(UNIX);
    assert_eq!(a.len(), plain.len());
    for (x, y) in a.iter().zip(plain.iter()) {
        assert_eq!((x.riddim.seed, x.riddim.bpm, x.riddim.bars, x.start, &x.riddim.kick, x.riddim.skeleton), (y.riddim.seed, y.riddim.bpm, y.riddim.bars, y.start, &y.riddim.kick, y.riddim.skeleton));
    }
    // The key is the line's own where the sub allows it, its mode always,
    // and the name says whose line it is.
    for e in &a {
        let l = &syn.lines[e.riddim.catalog.unwrap()];
        assert_eq!(e.riddim.mode, l.mode);
        assert!(e.riddim.name.starts_with(&format!("{}: ", l.title)), "{}", e.riddim.name);
        assert_eq!(e.riddim.chord_bars.len(), l.bars.max(2));
        assert!(e.riddim.switches.is_empty() && e.riddim.mid_phrases.iter().all(|m| m.is_none()));
        assert!(e.riddim.bass_phrases.iter().all(|p| *p == l.pattern()));
    }
    // The catalog of the repository: about one track in three.
    let real = at(Some("steppers"), Catalog::shipped(), UNIX, &[]);
    let mut n = (0, 0);
    for d in 0..6 {
        let ls = lines_of(&real.day_list(UNIX + (d as f64 * 86400.0)));
        n = (n.0 + ls.iter().filter(|l| l.is_some()).count(), n.1 + ls.len());
        let drawn: Vec<usize> = ls.iter().flatten().cloned().collect();
        assert!(drawn.windows(2).all(|w| w[0] != w[1]), "{:?}", drawn);
    }
    let share = n.0 as f64 / n.1 as f64;
    assert!(share > 0.22 && share < 0.45, "{} of {} tracks drew a line", n.0, n.1);
}

/// Every note the bass plays over `bars` bars from `bar`, as (sixteenth
/// from the top of the riddim, semitones from the root).
fn bass_notes(c: &mut Controller, root: i32, bpm: f64, bar: i64, bars: i64) -> Vec<(i64, i32)> {
    let step = 15.0 / bpm;
    c.perf(bar, bars).iter().filter(|n| n.0 == voice::BASS || n.0 == voice::EIGHT).map(|n| ((bar * 16) + ((n.1 / step) + 0.25).floor() as i64, cpsmidi(n.2[np::FREQ] as f64).round() as i32 - root)).collect()
}

#[test]
fn a_line_is_played_as_written_whatever_the_dials_would_do_to_a_bass() {
    let syn = synthetic();
    // Everything that puts another note, moment or phrase under a bass.
    let sets = [("x_octave", 1.0), ("x_b2_bass", 1.0), ("x_drop_trip", 1.0), ("x_echo_bass", 1.0), ("x_switch", 1.0), ("x_key", 1.0), ("x_key_move", 1.0), ("x_drop_impact", 1.0), ("x_trip", 0.6), ("x_808", 0.5)];
    let list = at(Some("steppers"), syn.clone(), UNIX, &sets).day_list(UNIX);
    // (The track's start and its place in the day: a riddim is not a
    // thing two threads may hold.)
    let picks: Vec<(f64, usize)> = [0usize, 1, 2].iter().filter_map(|i| list.iter().position(|e| e.riddim.catalog == Some(*i) && e.riddim.bars >= 96)).map(|k| (list[k].start, k)).collect();
    assert_eq!(picks.len(), 3);
    drop(list);
    crate::par(&picks, |(start, k)| {
        let e = at(Some("steppers"), syn.clone(), UNIX, &sets).day_list(UNIX)[*k].clone();
        assert_eq!(e.start, *start);
        let r = &e.riddim;
        let l = &syn.lines[r.catalog.unwrap()];
        let span = (l.bars * 16) as i64;
        let mut c = at(Some("steppers"), syn.clone(), e.start + 1.0, &sets);
        let life = r.bars - r.airlock;
        let got = bass_notes(&mut c, r.root, r.bpm, 0, life);
        assert!(got.len() as i64 > life, "{}: {} bass notes in {} bars", l.id, got.len(), life);
        for (n, semi) in &got {
            let at = n.rem_euclid(span) as i32;
            assert!(l.notes.iter().any(|x| x.onset == at && x.pitch == *semi), "{}: a bass note at sixteenth {} of the loop, {} semitones from the root, in bar {}", l.id, at, semi, n / 16);
        }
        // And the whole of it, in phase with the track's clock: some loop
        // that nothing cuts has every note of the line.
        let whole = (0..(life * 16 / span)).any(|k| l.notes.iter().all(|x| got.contains(&((k * span) + x.onset as i64, x.pitch))));
        assert!(whole, "{}: no loop of the line is played whole", l.id);
        // After a drop it is back where the clock has it, as it is when
        // the track is joined in the middle.
        let mut c2 = at(Some("steppers"), syn.clone(), e.start + 1.0, &sets);
        let mid = (life / 2) - ((life / 2) % 8) + 3;
        let joined = bass_notes(&mut c2, r.root, r.bpm, mid, 16);
        let there: Vec<(i64, i32)> = got.iter().filter(|(n, _)| *n >= mid * 16 && *n < (mid + 16) * 16).cloned().collect();
        // (The first note of a passage is a return, which no rule here moves.)
        assert_eq!(joined, there, "{}", l.id);
        // No note is under the sub's lowest.
        let low = cpsmidi(c.lowest).ceil() as i32;
        assert!(got.iter().all(|(_, s)| r.root + s >= low));
    });
}

#[test]
fn leaving_roots_dub_leaves_the_line() {
    let syn = synthetic();
    let mut c = at(Some("steppers"), syn, UNIX, &[]);
    let now = c.seq_now();
    assert!(c.schedule(now).riddim.catalog.is_some());
    // (The day is dealt again once the dials have rested a moment.)
    c.preset_load("tech house");
    let now = c.seq_now();
    c.schedule(now);
    c.mono += 5.0;
    assert!(c.schedule(now).riddim.catalog.is_none());
    assert!(lines_of(&c.day_list(UNIX)).iter().all(|l| l.is_none()));
    // And back: the same track, the same line, the same place in it.
    c.preset_load("steppers");
    c.schedule(now);
    c.mono += 5.0;
    let (a, b) = (c.schedule(now), at(Some("steppers"), synthetic(), UNIX, &[]).schedule(now));
    assert_eq!((a.riddim.catalog, a.start, a.riddim.root), (b.riddim.catalog, b.start, b.riddim.root));
}
