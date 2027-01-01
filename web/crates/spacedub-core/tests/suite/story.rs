//! Story (`STORY_PLAN.md`; "Story: the ninth batch" in `spec.md`), measured.
//! Every track has one main drop, and eight dials make the rest of the
//! track point at it. Nobody can hear a test, so each dial is held to
//! what it writes: how many pitched risers a track has, what the bass
//! plays after a drop, where its notes fall, when the bass first comes in,
//! where the main drop is put. That the dials do nothing at 0 is
//! `parity.rs`'s job (every fixture before sc_dump_24 and sc_perf_31 was
//! first posted with them at 0), and that the two engines agree is its job
//! too (dumps 24 to 29, passages 31 to 36).

use spacedub_core::controller::Controller;
use spacedub_core::events::{np, voice, NoteArgs};
use spacedub_core::music::conductor::{life_end, GType, Gesture};

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const U0: f64 = 1798315200.0;
const STORY_DIALS: [&str; 8] = ["x_once", "x_switch", "x_drop_trip", "x_intro", "x_arc", "x_saved", "x_outro", "x_motif"];

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
/// A preset with the Story dials at rest, and then `sets`.
fn controller(preset: &str, unix: f64, sets: &[(&str, f64)]) -> Controller {
    // (The dials of New ground's batches 6 and 8 that `dub plate` and
    // `piano house` have since been given are held at rest: the bass on
    // the echo's rhythm takes a drop from Switch-up, and the tempo lift
    // moves what these tests measure in seconds. `tests/ground6.rs` has
    // them up.)
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_echo_bass", 0.0).with("x_half_drop", 0.0).with("x_rit", 0.0).with("x_lift", 0.0);
    cfg.preset_name = Some(preset.to_string());
    let mut c = Controller::new(cfg);
    for k in STORY_DIALS {
        c.p(k, 0.0);
    }
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, unix, 0.0);
    c.send_band();
    c.mono = 5.0;
    c
}
type Note = (u8, f64, NoteArgs);
/// Every note of the riddim in play at `unix`, and the controller after.
fn track(preset: &str, unix: f64, sets: &[(&str, f64)]) -> (Vec<Note>, Controller) {
    let mut c = controller(preset, unix, sets);
    c.perf(0, 1);
    let bars = c.seq.riddim.clone().unwrap().bars;
    let n = c.perf(0, bars);
    (n, c)
}
/// The notes of one voice in bars [from, to): (position in sixteenths from
/// the first bar line, frequency).
fn voice_in(notes: &[Note], c: &Controller, v: u8, from: i64, to: i64) -> Vec<(f64, f64)> {
    let sd = c.seq.step_dur;
    notes.iter().filter(|x| x.0 == v).map(|x| ((x.1 / sd) - (from * 16) as f64, x.2[np::FREQ] as f64)).filter(|x| x.0 > -0.3 && x.0 < ((to - from) * 16) as f64 - 0.3).collect()
}
fn script(c: &Controller) -> Vec<Gesture> {
    let r = c.seq.riddim.clone().unwrap();
    c.make_script(&r, c.seq.riddim_start)
}
/// Several moments of a day: other riddims.
fn moments() -> Vec<f64> {
    (0..8).map(|k| U0 + (k as f64 * 2711.0)).collect()
}

/// With all eight at rest a track has no story: no intro, no outro, no
/// signature throw, and no bar stands anywhere in one.
#[test]
fn at_rest_there_is_no_story() {
    for preset in ["e1", "tech house", "dub plate", "jungle dub"] {
        let (_, c) = track(preset, U0, &[]);
        let r = c.seq.riddim.clone().unwrap();
        let sc = script(&c);
        assert!(sc.iter().all(|g| !g.name.starts_with("intro") && !g.name.starts_with("outro") && !g.name.starts_with("signature")), "{}", preset);
        for bar in 0..r.bars {
            let st = c.story_at(&r, bar);
            assert!(!st.on && !st.trip && st.switch.is_none() && st.main_to.is_none(), "{} bar {}", preset, bar);
        }
    }
}

/// Once a track (`x_once`): a track has as many pitched risers as it has
/// builds with the dial at rest, and one with it at full: the one into the
/// main drop. No other build is anything but a small one.
#[test]
fn the_pitched_riser_comes_once_a_track() {
    let (mut before, mut after, mut tracks) = (0usize, 0usize, 0usize);
    for preset in ["tech house", "piano house", "forest psy", "club 128"] {
        for unix in moments() {
            let pitched = |n: &[Note]| n.iter().filter(|x| x.0 == voice::SWEEP && x.2[np::PITCH_MIX] > 0.0).count();
            let (n0, c0) = track(preset, unix, &[]);
            let (n1, c1) = track(preset, unix, &[("x_once", 1.0)]);
            let r = c1.seq.riddim.clone().unwrap();
            let at = format!("{} at {}", preset, unix);
            let main = c1.story_at(&r, 0).main_to;
            let (p0, p1) = (pitched(&n0), pitched(&n1));
            if p0 == 0 {
                continue;
            }
            tracks += 1;
            before += p0;
            after += p1;
            assert_eq!(p1, 1, "{}: {} pitched risers with Once a track at full ({} at rest)", at, p1, p0);
            let mt = main.expect("a track with a build has a main drop");
            // The riser that is left ends on the main drop.
            let sd = c1.seq.step_dur;
            let s = n1.iter().find(|x| x.0 == voice::SWEEP && x.2[np::PITCH_MIX] > 0.0).unwrap();
            let end = (s.1 + s.2[np::DUR] as f64) / sd;
            assert!(end <= mt as f64 + 0.01 && end > (mt - 16) as f64, "{}: the riser ends at step {:.1}, the main drop is at {}", at, end, mt);
            // Every step of every other build is in a small one.
            for n in 0..life_end(&r) {
                let bi = c1.build_info(&r, n);
                if bi.in_break {
                    assert!(bi.main != bi.small, "{}: step {} is in a build that is neither the main one nor small", at, n);
                    if bi.small {
                        assert!(bi.xp == 0.0 && bi.gap_steps <= 2 && bi.cue_kind == 0, "{}: step {}", at, n);
                    }
                }
            }
            let _ = c0;
        }
    }
    println!("{} tracks: {} pitched risers at rest ({:.1} a track), {} with Once a track at full", tracks, before, before as f64 / tracks as f64, after);
    assert!(tracks >= 20 && before > (tracks * 2));
}

/// Switch-up (`x_switch`): after the main drop the bass plays other notes
/// than it would have, for the peak at least; it is the chapter's second
/// phrase; and once the plan has changed the bass by itself the notes are
/// the plan's again.
#[test]
fn the_bass_comes_back_with_another_phrase() {
    let mut seen = 0;
    for (preset, sets) in [("tech house", &[][..]), ("dub plate", &[][..]), ("techno", &[][..]), ("e1", &[("x_drop_gap", 0.5)][..]), ("dubstep", &[][..])] {
        for unix in moments().into_iter().take(4) {
            let with = |x: f64| {
                let mut v = sets.to_vec();
                v.push(("x_switch", x));
                track(preset, unix, &v)
            };
            let (n0, c0) = with(0.0);
            // (At half the dial it is the main drop's alone: a lesser drop's
            // odds are twice the dial less one.)
            let (n1, c1) = with(0.5);
            let r = c1.seq.riddim.clone().unwrap();
            let Some(mt) = c1.story_at(&r, 0).main_to else { continue };
            let mb = mt / 16;
            let at = format!("{} at {}", preset, unix);
            let chap = |b: i64| r.block_at(b).map(|k| k.chap);
            // (Past the bar of the drop itself, whose first note is the
            // heavy one either way.)
            let st = c1.story_at(&r, mb + 1);
            assert_eq!(st.switch, chap(mb), "{}: the bar after the main drop", at);
            let k = st.switch.unwrap();
            let plan_ph = &r.bass_phrases[r.block_at(mb + 1).unwrap().bass];
            if r.switches[k] == *plan_ph {
                continue;
            }
            let (a, b) = (voice_in(&n0, &c0, voice::BASS, mb + 1, mb + 5), voice_in(&n1, &c1, voice::BASS, mb + 1, mb + 5));
            // (A bar the script has the bass out of is no evidence.)
            if a.is_empty() && b.is_empty() {
                continue;
            }
            seen += 1;
            assert_ne!(a, b, "{}: the same bass in the four bars after the main drop", at);
            // And it holds for the peak and to the end of the chapter, and
            // no further.
            let hold = if c1.build_info(&r, mt).is_floor { 16 } else { 8 };
            let end = (mb..(r.bars - r.airlock)).find(|b| *b >= mb + hold && chap(*b) != chap(mb));
            for b in mb..end.unwrap_or(mb + hold) {
                assert_eq!(c1.story_at(&r, b).switch, Some(k), "{}: bar {}", at, b);
            }
            if let Some(e) = end {
                assert!(c1.story_at(&r, e).switch.is_none(), "{}: bar {} is in the next chapter", at, e);
                let (a, b) = (voice_in(&n0, &c0, voice::BASS, e, e + 4), voice_in(&n1, &c1, voice::BASS, e, e + 4));
                let fr = |v: &[(f64, f64)]| v.iter().map(|x| ((x.0 * 100.0).round() as i64, (x.1 * 10.0).round() as i64)).collect::<Vec<_>>();
                assert_eq!(fr(&a), fr(&b), "{}: the plan's bass from bar {}", at, e);
            }
        }
    }
    println!("{} main drops with another phrase after them", seen);
    assert!(seen >= 8);
}

/// Triplet drop (`x_drop_trip`): in the bars after the main drop the bass
/// falls on thirds. Where the kick is four on the floor, on the second and
/// third third of each beat; elsewhere six notes to the bar, the first on
/// the one. The drop's own bar starts on the phrase: a note on the
/// downbeat.
#[test]
fn the_bars_after_the_drop_are_in_triplets() {
    let mut seen = 0;
    for (preset, gallop) in [("tech house", true), ("techno", true), ("dub plate", false), ("jungle dub", false), ("pressure", false)] {
        for unix in moments().into_iter().take(4) {
            let (n, c) = track(preset, unix, &[("x_drop_trip", 1.0), ("x_drop_impact", 0.6)]);
            let r = c.seq.riddim.clone().unwrap();
            let Some(mt) = c.story_at(&r, 0).main_to else { continue };
            let mb = mt / 16;
            let at = format!("{} at {}", preset, unix);
            for b in mb..(mb + 4) {
                let st = c.story_at(&r, b);
                assert!(st.trip && st.trip_first == (b == mb), "{}: bar {}", at, b);
            }
            assert!(!c.story_at(&r, mb + 4).trip, "{}: a fifth bar of triplets", at);
            // (A bar the script has the bass out of has no notes to place.)
            if (mb..(mb + 4)).any(|b| c.muted_at("bass", b * 16 + 8)) {
                continue;
            }
            let first = voice_in(&n, &c, voice::BASS, mb, mb + 1);
            assert!(first.first().map(|x| x.0.abs() < 0.3).unwrap_or(false), "{}: the drop's bar begins {:?}", at, first.first());
            for b in (mb + 1)..(mb + 4) {
                let got = voice_in(&n, &c, voice::BASS, b, b + 1);
                if got.is_empty() {
                    continue;
                }
                seen += 1;
                let want: Vec<f64> = if gallop { (0..4).flat_map(|q| [q as f64 * 4.0 + 4.0 / 3.0, q as f64 * 4.0 + 8.0 / 3.0]).collect() } else { (0..6).map(|k| k as f64 * 16.0 / 6.0).collect() };
                assert_eq!(got.len(), want.len(), "{}: bar {} has {} bass notes", at, b, got.len());
                for (g, w) in got.iter().zip(want.iter()) {
                    assert!((g.0 - w).abs() < 0.02, "{}: bar {}: a bass note at step {:.2}, not {:.2}", at, b, g.0, w);
                }
            }
        }
    }
    println!("{} bars of triplets", seen);
    assert!(seen >= 20);
}

/// Intro (`x_intro`): the bass is not heard before the intro's last bar
/// line, something plays in every bar from the first, the bass is there in
/// the two bars after, and no drop of the script begins in the eight bars
/// after it.
#[test]
fn the_band_comes_in_a_voice_at_a_time() {
    for (preset, x, len) in [("tech house", 1.0, 16), ("dub plate", 0.5, 8), ("jungle dub", 0.9, 16), ("e1", 0.2, 4), ("techno", 0.5, 8)] {
        for unix in moments().into_iter().take(4) {
            let (n, c) = track(preset, unix, &[("x_intro", x)]);
            let r = c.seq.riddim.clone().unwrap();
            let sc = script(&c);
            let at = format!("{} at {}", preset, unix);
            let Some(g) = sc.iter().find(|g| g.name == "intro") else {
                // (A track too short for one, or a breakdown too near.)
                assert!((r.bars - r.airlock) < 48 || sc.iter().any(|g| g.typ == GType::Breakdown && g.from < 24 * 16), "{}: no intro", at);
                continue;
            };
            let bars = g.to / 16;
            assert!(g.from == 0 && (bars == len || ((r.bars - r.airlock) < 96 && bars == 8) || sc.iter().any(|b| b.typ == GType::Breakdown && b.from < (len + 8) * 16)), "{}: an intro of {} bars", at, bars);
            for n16 in 0..g.to {
                assert!(c.muted_at("bass", n16), "{}: the bass is open at step {}", at, n16);
            }
            assert!(!c.muted_at("bass", g.to), "{}: the bass is not back", at);
            let sd = c.seq.step_dur;
            for b in 0..bars {
                // A voice that is not cut plays in the bar.
                let any = n.iter().any(|x| {
                    let st = (x.1 / sd).floor() as i64;
                    st >= b * 16 && st < (b + 1) * 16 && x.0 != voice::BASS && x.0 != voice::GROWL && x.0 != voice::MID && x.0 <= voice::SNARE + 4 && !c.muted_at(spacedub_core::events::BAND[x.0 as usize], st)
                });
                assert!(any, "{}: nothing plays in bar {} of the intro", at, b);
            }
            assert!(sc.iter().all(|m| !(m.typ == GType::Mute && !m.name.starts_with("intro") && m.from < g.to + 128)), "{}: a drop in or just after the intro", at);
            assert!(c.story_at(&r, 0).intro && !c.story_at(&r, bars).intro);
        }
    }
}

/// Arc (`x_arc`): with breakdowns the main one returns within eight bars
/// of three fifths of the way through and is the track's last, at the
/// longest length the Breakdowns dial has; no dub drop is in the sixteen
/// bars before it begins. Without breakdowns the main drop is the dub drop
/// nearest three fifths of the way, with the same sixteen bars before it.
#[test]
fn the_main_drop_is_placed() {
    let (mut floors, mut dubs, mut named) = (0, 0, 0);
    for preset in ["tech house", "techno", "forest psy", "dub plate", "pressure", "jungle dub"] {
        let c = controller(preset, U0, &[("x_arc", 1.0)]);
        for e in c.day_list(U0).iter().take(40) {
            let r = &e.riddim;
            let sc = c.make_script(r, e.start);
            let total = r.bars - r.airlock;
            let ws = total - 8.min(total / 4);
            let at = format!("{}, seed {}", preset, r.seed);
            let bds: Vec<&Gesture> = sc.iter().filter(|g| g.typ == GType::Breakdown).collect();
            let drops = |from: i64| sc.iter().filter(|g| g.typ == GType::Mute && !g.name.starts_with("intro") && g.name != "clearsub" && g.to > from - 256 && g.from < from).count();
            if let Some(main) = bds.iter().max_by_key(|g| g.to) {
                floors += 1;
                let mb = main.to / 16;
                let top = (((ws - 16) / 16) * 16).max(16);
                let want = ((((ws as f64 * 0.6) / 16.0) + 0.5).floor() as i64 * 16).clamp(16, top);
                assert_eq!(mb, want, "{}: the main breakdown returns at bar {}", at, mb);
                assert!((mb as f64 - (ws as f64 * 0.6)).abs() <= 8.0 || mb == top || mb == 16, "{}", at);
                assert_eq!(drops(main.from), 0, "{}: a drop in the sixteen bars before the main breakdown", at);
                for b in bds.iter().filter(|b| b.to != main.to) {
                    assert!(b.to + 256 <= main.from, "{}: a breakdown with no room before the main one", at);
                }
            } else {
                let life = life_end(r);
                let aim = (life as f64 * 0.6).floor() as i64;
                let cand: Vec<&Gesture> = sc.iter().filter(|g| g.typ == GType::Mute && ["bassdrop", "bassroom", "drumsonly", "subout"].contains(&g.name.as_str()) && (g.to - g.from) >= 64 && g.to < life).collect();
                // (The sub's own return is a target only under the dub
                // hand: the nearest of those that are.)
                let hand = c.get("x_dub_build") >= 0.5;
                let Some(main) = cand.iter().filter(|g| hand || g.name != "subout").min_by_key(|g| ((g.to - aim).abs(), g.to)) else { continue };
                dubs += 1;
                assert_eq!(drops(main.from), 0, "{}: a drop in the sixteen bars before the main drop", at);
                // And it is the one the rest of the story calls the main
                // drop (the riser, the new bass, "main drop in N bars").
                // (A track has one only where a build dial is up.)
                if let Some(to) = c.main_drop_of(&sc, r) {
                    named += 1;
                    assert_eq!(to, main.to, "{}: the story's main drop is another", at);
                }
            }
        }
    }
    println!("{} placed breakdowns, {} main dub drops, {} of them named by the story", floors, dubs, named);
    assert!(floors >= 60 && dubs >= 60 && named >= 30);
}

/// Saved for the drop (`x_saved`): before the main drop a track has fewer
/// notes than with the dial at rest (a voice is waiting), and after it the
/// same notes.
#[test]
fn a_voice_waits_for_the_main_drop() {
    let mut seen = 0;
    for preset in ["tech house", "piano house", "nyabinghi", "atmo dnb"] {
        for unix in moments().into_iter().take(4) {
            let (n0, c0) = track(preset, unix, &[]);
            let (n1, c1) = track(preset, unix, &[("x_saved", 1.0)]);
            let r = c1.seq.riddim.clone().unwrap();
            let Some(mt) = c1.story_at(&r, 0).main_to else { continue };
            let sd = c1.seq.step_dur;
            let count = |n: &[Note], c: &Controller, before: bool| n.iter().filter(|x| ((x.1 / c.seq.step_dur) < mt as f64 - 0.5) == before).count();
            let _ = sd;
            let (b0, b1, a0, a1) = (count(&n0, &c0, true), count(&n1, &c1, true), count(&n0, &c0, false), count(&n1, &c1, false));
            seen += 1;
            assert!(b1 < b0, "{} at {}: {} notes before the main drop with a voice saved, {} without", preset, unix, b1, b0);
            assert_eq!(a0, a1, "{} at {}: the notes after the main drop", preset, unix);
        }
    }
    assert!(seen >= 10);
}

/// Outro and Signature move (`x_outro`, `x_motif`): the outro is the last
/// 8 or 16 bars before the wash and nothing of the script's is dropped
/// over it; and the signature throws are of one voice, in the same bar of
/// every sixteen, to one effect and in the last third to the next.
#[test]
fn the_outro_and_the_signature_move() {
    for preset in ["tech house", "dub plate", "jungle dub", "techno"] {
        let c = controller(preset, U0, &[("x_outro", 1.0), ("x_motif", 1.0)]);
        let mut sigs = 0;
        for e in c.day_list(U0).iter().take(30) {
            let r = &e.riddim;
            let sc = c.make_script(r, e.start);
            let total = r.bars - r.airlock;
            let ws = total - 8.min(total / 4);
            let at = format!("{}, seed {}", preset, r.seed);
            if let Some(o) = sc.iter().find(|g| g.name == "outro") {
                assert!(o.to == ws * 16 && [8, 16].contains(&((o.to - o.from) / 16)), "{}: an outro {}-{}", at, o.from, o.to);
                // (The two bars a sub's return has alone may be the outro's first
                // two, now that under the break a sub comes back on an
                // eight-bar line: they cut what that outro has cut already.)
                let own = |g: &Gesture| g.name.starts_with("outro") || (g.name == "clearsub" && g.from == o.from && o.voices.contains(&"growl") && o.voices.contains(&"mid"));
                assert!(sc.iter().all(|g| !(g.typ == GType::Mute && !own(g) && g.to > o.from)), "{}: a drop over the outro {}-{}: {:?}", at, o.from, o.to, sc.iter().filter(|g| g.typ == GType::Mute && g.to > o.from).map(|g| (g.name.clone(), g.from, g.to)).collect::<Vec<_>>());
            } else {
                assert!(total < 64 || sc.iter().any(|g| g.typ == GType::Peak && g.to > (ws - 8) * 16), "{}: no outro", at);
            }
            let sig: Vec<&Gesture> = sc.iter().filter(|g| g.name.starts_with("signature")).collect();
            if sig.is_empty() {
                continue;
            }
            sigs += sig.len();
            let bar0 = ((sig[0].from + 1) / 16) % 16;
            let third = |g: &Gesture| ((g.from + 1) / 16 * 3) / total.max(1);
            let early: Vec<&str> = sig.iter().filter(|g| third(g) < 2).map(|g| g.name.as_str()).collect();
            let late: Vec<&str> = sig.iter().filter(|g| third(g) >= 2).map(|g| g.name.as_str()).collect();
            assert!(sig.iter().all(|g| ((g.from + 1) / 16) % 16 == bar0 && g.voice == sig[0].voice), "{}: the signature moves about", at);
            assert!(early.windows(2).all(|w| w[0] == w[1]) && late.windows(2).all(|w| w[0] == w[1]), "{}", at);
            if let (Some(a), Some(b)) = (early.first(), late.first()) {
                assert_ne!(a, b, "{}: the same effect in the last third", at);
            }
        }
        assert!(sigs > 30, "{}: {} signature throws in thirty tracks", preset, sigs);
    }
}
