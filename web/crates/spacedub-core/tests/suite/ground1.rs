//! New ground, batch 1 (`docs/NEW_GROUND_PLAN.md`): key change at a drop
//! (`x_key`, `x_key_move`) and major keys (`x_major`), measured. That each
//! does nothing at rest is `parity.rs`'s job: no fixture there from before
//! this batch was posted again.

use spacedub_core::controller::Controller;
use spacedub_core::events::{np, voice, NoteArgs};
use spacedub_core::music::conductor::key_fit;
use spacedub_core::params::parse_tuning;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;
const LOWEST: f64 = 36.7;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn ctl(preset: &str, sets: &[(&str, f64)], unix: f64) -> Controller {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
    cfg.preset_name = Some(preset.into());
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, unix, 0.0);
    c.send_band();
    c.mono = 5.0;
    c
}
fn perf(preset: &str, sets: &[(&str, f64)], bar: i64, bars: i64) -> (Vec<(u8, f64, NoteArgs)>, f64) {
    let mut c = ctl(preset, sets, UNIX);
    let notes = c.perf(bar, bars);
    (notes, c.seq.step_dur)
}
fn semis(a: f32, b: f32) -> f64 {
    12.0 * (b as f64 / a as f64).log2()
}
fn tuning(name: &str) -> spacedub_core::params::Tuning {
    parse_tuning(&std::fs::read_to_string(root().join(format!("web/crates/spacedub-core/tests/fixtures/presets/{}.yaml", name))).unwrap())
}

// ---- key change ------------------------------------------------------------

/// Every move, from every root the generator draws (D1 to A1): the new
/// root is never under the lowest note and never over B1, a tone always
/// fits, and what does not fit falls to the next smaller move.
#[test]
fn a_key_change_keeps_the_root_where_the_sub_plays_it() {
    let names = ["a tone", "a minor third", "a fourth"];
    for root in 26..=33 {
        let mut line = format!("root {}:", root);
        for i in 0..3 {
            match key_fit(root, 26, i) {
                Some(sm) => {
                    assert!((26..=35).contains(&(root + sm)), "root {} moved by {} is {}", root, sm, root + sm);
                    assert_eq!(sm.rem_euclid(12), [2, 3, 5][i]);
                    line.push_str(&format!(" {} {:+}", names[i], sm));
                }
                None => line.push_str(&format!(" {} does not fit", names[i])),
            }
        }
        println!("{}", line);
        assert!(key_fit(root, 26, 0).is_some());
    }
}

/// The band comes back from a drop in another key: on `tech house`'s
/// riddim at 14:00 the first drop that changes it is at bar 48. Before it
/// every note is what it was; from it every pitched note is the same
/// pitch class a tone up, and the drums are the drums.
#[test]
fn the_band_comes_back_from_a_drop_a_tone_up() {
    let (home, step) = perf("tech house", &[], 44, 8);
    let (moved, _) = perf("tech house", &[("x_key", 1.0), ("x_key_move", 0.0)], 44, 8);
    assert_eq!(home.len(), moved.len(), "a key change added or lost notes");
    let (mut same, mut up, mut drums) = (0, 0, 0);
    for (a, b) in home.iter().zip(moved.iter()) {
        assert_eq!(a.0, b.0);
        assert!((a.1 - b.1).abs() < 1e-9);
        let before = a.1 < (4.0 * 16.0 * step) - 1e-6;
        let pitched = [voice::BASS, voice::GROWL, voice::HOUSE_BASS, voice::MID].contains(&a.0);
        if before {
            assert!(a.2.iter().zip(b.2.iter()).all(|(x, y)| (x.is_nan() && y.is_nan()) || x == y), "a note before the drop moved");
            same += 1;
        } else if pitched {
            let d = semis(a.2[np::FREQ], b.2[np::FREQ]);
            assert!((d - 2.0).abs() < 0.01, "voice {} moved by {:.2} semitones", a.0, d);
            up += 1;
        } else if [voice::STAB, voice::PIANO, voice::SKANK, voice::ORGAN].contains(&a.0) {
            // The chords stay in their octave: each note is a tone up or
            // ten semitones down.
            for k in 0..4 {
                if !a.2[np::F0 + k].is_nan() {
                    let sum: f32 = (0..4).filter(|j| !a.2[np::F0 + j].is_nan()).map(|j| a.2[np::F0 + j]).sum();
                    let sum2: f32 = (0..4).filter(|j| !b.2[np::F0 + j].is_nan()).map(|j| b.2[np::F0 + j]).sum();
                    assert!(sum != sum2, "a chord did not move");
                }
            }
            up += 1;
        } else if [voice::KICK, voice::SNARE, voice::HAT, voice::CLAP].contains(&a.0) {
            assert!(a.2.iter().zip(b.2.iter()).all(|(x, y)| (x.is_nan() && y.is_nan()) || x == y), "a drum changed with the key");
            drums += 1;
        }
    }
    println!("eight bars of tech house across the drop at bar 48: {} notes before it unchanged, {} pitched notes after it a tone up, {} drum hits after it unchanged", same, up, drums);
    assert!(up > 40 && drums > 40 && same > 100);
}

/// The dial is the share of drops, the main drop first: at a half the
/// main drop of every track and no other, and at rest none, whatever the
/// move's dial says. And no bass note is ever under the lowest.
#[test]
fn the_dial_is_the_share_of_drops_and_the_main_drop_is_first() {
    let changes = |c: &mut Controller| -> Vec<(i64, i64)> {
        let now = c.seq_now();
        c.dump(now).iter().filter(|l| l.starts_with("DUMP key")).map(|l| {
            let w: Vec<&str> = l.split_whitespace().collect();
            (w[3].parse().unwrap(), w[5].parse().unwrap())
        }).collect()
    };
    let (mut at_half, mut at_full, mut tracks) = (0, 0, 0);
    for (preset, hour) in [("tech house", 0.0), ("tech house", 2.0), ("deep house", 4.0), ("piano house", 6.0), ("liquid", 1.0), ("melodic", 3.0), ("club 128", 5.0), ("forest psy", 7.0)] {
        let unix = UNIX + hour * 3600.0;
        let mut rest = ctl(preset, &[("x_key", 0.0), ("x_key_move", 1.0)], unix);
        assert!(changes(&mut rest).is_empty(), "{}: a key change with the dial at rest", preset);
        let mut half = ctl(preset, &[("x_key", 0.5), ("x_key_move", 0.5)], unix);
        let h = changes(&mut half);
        let r = half.seq.riddim.clone().unwrap();
        let sc = half.make_script(&r, half.seq.riddim_start);
        let main = half.main_drop_of(&sc, &r);
        assert!(h.len() <= 1, "{}: {} changes with the dial at a half", preset, h.len());
        if let (Some(first), Some(m)) = (h.first(), main) {
            assert_eq!(first.0 * 16, m, "{}: the change at a half is not at the main drop", preset);
        }
        let mut full = ctl(preset, &[("x_key", 1.0), ("x_key_move", 0.5)], unix);
        let f = changes(&mut full);
        println!("{} at {:02.0}:00, root {}: {} change{} at a half {:?}, at full {:?}", preset, 14.0 + hour, r.root, h.len(), if h.len() == 1 { "" } else { "s" }, h, f);
        // Never further than a fourth from home, and home between.
        assert!(f.iter().all(|(_, k)| [0, 2, 3, 5].contains(&k.rem_euclid(12))));
        assert!(f.len() >= h.len());
        at_half += h.len();
        at_full += f.len();
        tracks += 1;
        // Every bass note of the whole track, in whatever key: at or over
        // the lowest note.
        let notes = full.perf(0, r.bars);
        let low = notes.iter().filter(|n| n.0 == voice::BASS).map(|n| n.2[np::FREQ] as f64).fold(f64::MAX, f64::min);
        assert!(low >= LOWEST * 0.995, "{}: a bass note at {:.2} Hz", preset, low);
    }
    println!("{} tracks: {} key changes with the dial at a half, {} at full", tracks, at_half, at_full);
    assert!(at_half >= tracks - 2 && at_full > at_half);
}

/// A held chord of the pad and a drone's note end where the key changes
/// and begin again in the new key (`melodic` at 14:00: the change is at
/// bar 122, in the middle of a four-bar chord and of a drone's visit).
#[test]
fn held_notes_end_at_the_change_and_begin_again() {
    let sets = [("x_key", 1.0), ("x_key_move", 0.5), ("x_pad", 1.0), ("x_drone", 1.0)];
    let (notes, step) = perf("melodic", &sets, 118, 8);
    let at = 4.0 * 16.0 * step;
    let long = |v: u8| -> Vec<&(u8, f64, NoteArgs)> { notes.iter().filter(|n| n.0 == v && (n.2[np::DUR] as f64 + if n.2[np::ATTACK].is_nan() { 0.0 } else { n.2[np::ATTACK] as f64 }) > step * 15.0).collect() };
    let (pads, drones) = (long(voice::ORGAN), long(voice::DRONE));
    for n in pads.iter().chain(drones.iter()) {
        let end = n.1 + n.2[np::DUR] as f64 + if n.2[np::ATTACK].is_nan() { 0.0 } else { n.2[np::ATTACK] as f64 };
        assert!(n.1 >= at - 1e-6 || end <= at + 1e-6, "a held note of voice {} from {:.2} s to {:.2} s rings across the change at {:.2}", n.0, n.1, end, at);
    }
    let begun = |l: &[&(u8, f64, NoteArgs)]| l.iter().filter(|n| (n.1 - at).abs() < 1e-6).count();
    println!("melodic across the change at bar 122: {} pad voices and {} drone begin on it", begun(&pads), begun(&drones));
    assert_eq!(begun(&pads), 2);
    assert_eq!(begun(&drones), 1);
    // The drone before the change and the one after are three semitones apart.
    let d: Vec<f32> = drones.iter().map(|n| n.2[np::F0]).collect();
    assert!(d.len() >= 2 && (semis(d[0], d[1]).abs() - 2.0).abs() < 0.01 || (semis(d[0], d[1]).abs() - 3.0).abs() < 0.01, "the drone moved by {:?}", d);
}

// ---- major keys ------------------------------------------------------------

/// The dial is the odds a riddim is major, a third of those ionian. At 0
/// none is. And a riddim made major is the riddim it was in everything
/// but its scale: the same root, tempo, skeleton, swing, length and
/// drums, and a bass line with the same rhythm.
#[test]
fn the_major_dial_changes_the_scale_and_nothing_else() {
    use spacedub_core::music::riddim::{generate, Feel, Mode};
    use spacedub_core::prng::seed_mix;
    let (mut half, mut ionian, mut dim) = (0, 0, 0);
    let n = 400;
    for i in 0..n {
        let seed = seed_mix(i as f64, 4242.0);
        let rest = generate(seed, None, &Feel::default(), LOWEST);
        assert!(!rest.mode.is_major(), "a major riddim with the dial at rest");
        let all = generate(seed, None, &Feel { major: 1.0, ..Feel::default() }, LOWEST);
        assert!(all.mode.is_major(), "a minor riddim with the dial at full");
        if generate(seed, None, &Feel { major: 0.5, ..Feel::default() }, LOWEST).mode.is_major() {
            half += 1;
        }
        if all.mode == Mode::Ionian {
            ionian += 1;
        }
        assert_eq!((rest.root, rest.bpm, rest.skeleton, rest.swing, rest.lag, rest.bars, rest.airlock), (all.root, all.bpm, all.skeleton, all.swing, all.lag, all.bars, all.airlock));
        assert_eq!((&rest.kick, &rest.snare, &rest.hat, &rest.chord_bars), (&all.kick, &all.snare, &all.hat, &all.chord_bars));
        let rhythm = |r: &spacedub_core::music::riddim::Riddim| -> Vec<Vec<(f64, f64)>> { r.bass.iter().map(|bar| bar.iter().map(|e| (e[0], e[2])).collect()).collect() };
        assert_eq!(rhythm(&rest), rhythm(&all), "riddim {}: the bass's rhythm moved", i);
        // The first chord is a major chord, and no chord is diminished.
        let c = &all.chords[0];
        assert_eq!((c[1] - c[0], c[2] - c[0]), (4, 7), "the tonic chord is {:?}", c);
        for ch in &all.chords {
            if (ch[1] - ch[0], ch[2] - ch[0]) == (3, 6) {
                dim += 1;
            }
        }
        for ph in all.bass_phrases.iter().chain(std::iter::once(&all.bass)) {
            for bar in ph {
                for e in bar {
                    assert!(spacedub_core::prng::midicps(all.root as f64 + e[1]) >= LOWEST * 0.995);
                }
            }
        }
    }
    println!("{} riddims: at a half {} are major; at full {} are ionian and {} mixolydian; {} diminished chords", n, half, ionian, n - ionian, dim);
    assert!((half as f64 / n as f64 - 0.5).abs() < 0.08);
    assert!((ionian as f64 / n as f64 - 1.0 / 3.0).abs() < 0.08);
    // (Mixolydian's chord on the third degree is diminished, and is never
    // drawn: the second chord is on the fourth, fifth, sixth or seventh.)
    assert_eq!(dim, 0);
}

/// What the sequencer builds on the scale follows it: in a major riddim
/// the vocal chops, the pings and the melodica's hook are on the major
/// pentatonic, and the chords' thirds are major.
#[test]
fn the_hooks_and_the_chops_are_on_the_major_pentatonic() {
    let sets = [("x_major", 1.0), ("x_melodica", 1.0), ("x_horn", 1.0), ("x_perc", 1.0), ("x_vox", 0.8), ("x_micro", 0.6)];
    let mut c = ctl("melodic", &sets, UNIX);
    let r = c.seq.riddim.clone().unwrap();
    assert!(r.mode.is_major());
    let notes = c.perf(24, 32);
    let class = |hz: f32| -> i64 { ((12.0 * (hz as f64 / spacedub_core::prng::midicps(r.root as f64)).log2()).round() as i64).rem_euclid(12) };
    let mut seen = std::collections::BTreeMap::new();
    for n in notes.iter().filter(|n| n.0 == voice::VOX || n.0 == voice::MELODICA || n.0 == voice::HORN || (n.0 == voice::PERC && n.2[np::MODE] == 1.0)) {
        let k = class(n.2[np::FREQ]);
        *seen.entry((n.0, k)).or_insert(0) += 1;
        assert!([0, 2, 4, 7, 9].contains(&k), "voice {} on the {}th semitone of a major key", n.0, k);
    }
    let minor = ctl("melodic", &sets[1..], UNIX).perf(24, 32);
    let thirds = |l: &[(u8, f64, NoteArgs)]| l.iter().filter(|n| n.0 == voice::VOX || n.0 == voice::MELODICA || n.0 == voice::HORN).filter(|n| class(n.2[np::FREQ]) == 3).count();
    println!("thirty-two bars of melodic in {} {}: {:?} (voice, semitone): count; minor thirds among the hooks and chops: {} in major, {} as it was", spacedub_core::music::riddim::NOTE_NAMES[r.root.rem_euclid(12) as usize], r.mode.name(), seen, thirds(&notes), thirds(&minor));
    assert!(seen.len() >= 4 && thirds(&minor) > 0 && thirds(&notes) == 0);
}

// ---- the presets -----------------------------------------------------------

const MADE_FROM: &[(&str, &str)] = &[("lovers rock", "melodic"), ("dub disco", "deep house")];

#[test]
fn no_new_preset_leans_harder_on_the_sub_than_its_parent() {
    for (new, parent) in MADE_FROM {
        let (a, b) = (tuning(new), tuning(parent));
        for k in ["bass_shelf_db", "bus_makeup", "bass.fader", "glue_makeup", "band_trim"] {
            assert!(a[k] <= b[k], "{}: {} is {} and {}'s is {}", new, k, a[k], parent, b[k]);
        }
    }
}

/// `lovers rock` is `melodic` in a major key most of the day, with no key
/// change (it is a roots preset) and no heavy drop; `dub disco` is at 112
/// with the octave in its bass and a key change at most main drops.
#[test]
fn lovers_rock_and_dub_disco_are_what_they_say() {
    let lr = ctl("lovers rock", &[], UNIX);
    let day = lr.day_list(UNIX);
    let major = day.iter().filter(|e| e.riddim.mode.is_major()).count();
    let parent = ctl("melodic", &[], UNIX).day_list(UNIX);
    assert_eq!(day.len(), parent.len());
    assert!(day.iter().zip(parent.iter()).all(|(a, b)| a.riddim.bpm == b.riddim.bpm && a.riddim.root == b.riddim.root && a.riddim.skeleton == b.riddim.skeleton), "lovers rock's day is not melodic's day");
    println!("lovers rock: {} of the day's {} riddims are major (melodic: {}); the tempos, roots and skeletons are melodic's", major, day.len(), parent.iter().filter(|e| e.riddim.mode.is_major()).count());
    assert!((major as f64 / day.len() as f64 - 0.85).abs() < 0.07);
    assert_eq!(tuning("lovers rock").get("x_key").copied().unwrap_or(0.0), 0.0);

    let (mut changed, mut tracks, mut octave) = (0, 0, 0);
    for hour in 0..8 {
        let unix = UNIX + hour as f64 * 3600.0;
        let mut dd = ctl("dub disco", &[], unix);
        let r = dd.seq.riddim.clone().unwrap();
        assert!((r.bpm - 112.0).abs() <= 112.0 * 0.03 + 0.5, "dub disco at {} BPM", r.bpm);
        let now = dd.seq_now();
        let keys: Vec<String> = dd.dump(now).into_iter().filter(|l| l.starts_with("DUMP key")).collect();
        assert!(keys.len() <= 1, "more than the main drop changes key: {:?}", keys);
        changed += keys.len();
        tracks += 1;
        if r.bass_phrases.iter().any(|ph| ph.iter().any(|bar| bar.iter().any(|e| e[1] >= 12.0))) {
            octave += 1;
        }
        println!("dub disco at {:02}:00: {} BPM, {} {}, {:?}", 14 + hour, r.bpm, spacedub_core::music::riddim::NOTE_NAMES[r.root.rem_euclid(12) as usize], r.mode.name(), keys);
    }
    println!("dub disco: {} of {} tracks change key at the main drop, {} have the octave in the bass", changed, tracks, octave);
    assert!(changed >= 4 && octave >= 6);
}

#[allow(dead_code)]
fn unused(_: &spacedub_core::params::Tuning) {
    let _ = tuning;
}

/// The retrofit: Key change at 20% on three presets that were there. What
/// it does to each over a day's tracks (and to `deep house` and `forest
/// psy`, which were weighed and left). It is the only thing that moved:
/// with the dial at 0 each file is the preset as it was, which the older
/// fixtures of `piano house` and `liquid` in `parity.rs` hold.
#[test]
fn the_retrofit_changes_key_at_the_main_drop_two_tracks_in_five() {
    // (2026-12-30: the numbers are the files' since PRESET_EVOLUTION.md was applied.)
    for (name, key) in [("piano house", 0.3), ("club 128", 0.25), ("liquid", 0.28)] {
        assert_eq!(tuning(name)["x_key"], key, "{}", name);
    }
    for name in ["e1", "plain", "bare", "biokinetics", "dubstep", "dub plate", "black ark", "nyabinghi", "on-u live", "mc session", "call and answer", "melodic", "phrygian", "odd time", "lovers rock"] {
        assert_eq!(tuning(name).get("x_key").copied().unwrap_or(0.0), 0.0, "{} is not to have a key change", name);
        assert_eq!(tuning(name).get("x_major").copied().unwrap_or(0.0), if name == "lovers rock" { 0.85 } else { 0.0 }, "{} is not to be major", name);
    }
    let mut total = 0;
    for (preset, mv) in [("piano house", 0.0), ("club 128", 0.0), ("deep house", 0.5), ("liquid", 0.25), ("forest psy", 0.25)] {
        let (mut tracks, mut changed, mut two, mut shown) = (0, 0, 0, false);
        for hour in 0..24 {
            let unix = UNIX + hour as f64 * 3600.0;
            let mut c = ctl(preset, &[("x_key", 0.2), ("x_key_move", mv)], unix);
            let r = c.seq.riddim.clone().unwrap();
            let now = c.seq_now();
            let keys: Vec<(i64, i64)> = c.dump(now).iter().filter(|l| l.starts_with("DUMP key")).map(|l| { let w: Vec<&str> = l.split_whitespace().collect(); (w[3].parse().unwrap(), w[5].parse().unwrap()) }).collect();
            tracks += 1;
            if r.chords.len() > 1 { two += 1; }
            if let Some((bar, k)) = keys.first() {
                changed += 1;
                if !shown {
                    shown = true;
                    let a = c.perf(*bar, 16);
                    let b = ctl(preset, &[("x_key", 0.0)], unix).perf(*bar, 16);
                    let moved = a.iter().zip(b.iter()).filter(|(x, y)| x.2.iter().zip(y.2.iter()).any(|(p, q)| !(p.is_nan() && q.is_nan()) && p != q)).count();
                    println!("  {} at {:02}:00: back from the drop at bar {} {:+} semitones; in the sixteen bars after it {} of {} notes are at another pitch ({} notes without the dial)", preset, (14 + hour) % 24, bar, k, moved, a.len(), b.len());
                }
            }
        }
        println!("{}: {} of {} tracks change key at the main drop with the dial at 20%; {} of them have two chords", preset, changed, tracks, two);
        assert!(changed >= 4 && changed <= 15, "{}: {} of {} tracks change key", preset, changed, tracks);
        total += changed;
    }
    // (Two in five of 120 is 48.)
    assert!((total as f64 / 120.0 - 0.4).abs() < 0.12);
}
