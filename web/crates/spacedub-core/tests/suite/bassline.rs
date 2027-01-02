//! BASSLINE_VARIETY.md: more variety in the bass's notes. What the five
//! dials and the two drawn styles write is compared with SuperCollider's
//! in `parity.rs` (cases 84 to 91, passages 117 to 119). Here: what each
//! may and may not change, over many riddims, and the sub's limits.

use spacedub_core::music::riddim::{generate, Feel, Pattern, Riddim};
use spacedub_core::prng::cpsmidi;
use spacedub_core::safety::LOWEST_HZ;

const SEEDS: usize = 240;

fn seed(i: usize) -> f64 {
    1000.0 + (i as f64 * 7919.0)
}
fn feel(bass: f64) -> Feel {
    Feel { bass, ..Default::default() }
}
fn write(i: usize, f: &Feel) -> Riddim {
    generate(seed(i), None, f, LOWEST_HZ)
}
fn steps(p: &Pattern) -> Vec<Vec<f64>> {
    p.iter().map(|bar| bar.iter().map(|e| e[0]).collect()).collect()
}
fn low_of(r: &Riddim) -> f64 {
    cpsmidi(LOWEST_HZ).ceil() - r.root as f64
}

/// None of the seven moves the timetable or the drums: a riddim's length,
/// tempo, key, mode, skeleton and drum patterns are what they were.
#[test]
fn the_timetable_and_the_drums_do_not_move() {
    let ups: [Feel; 7] = [
        Feel { unlock: 1.0, ..feel(6.0) },
        Feel { notes: 1.0, ..feel(6.0) },
        Feel { turn: 1.0, ..feel(6.0) },
        Feel { chords: 1.0, ..feel(6.0) },
        Feel { bass_b: 11.0, bass_c: 3.0, ..feel(6.0) },
        Feel { bass_b: 11.0, bass_c: 3.0, within: 1.0, ..feel(6.0) },
        Feel { join: 1.0, chords: 1.0, ..feel(6.0) },
    ];
    for i in 0..SEEDS {
        let a = write(i, &feel(6.0));
        for f in &ups {
            let b = write(i, f);
            assert_eq!((a.bars, a.bpm, a.airlock, a.root, a.mode, a.skeleton), (b.bars, b.bpm, b.airlock, b.root, b.mode, b.skeleton), "seed {}: {:?}", i, f);
            assert_eq!((&a.kick, &a.snare, &a.hat, &a.skank, &a.organ, &a.stab), (&b.kick, &b.snare, &b.hat, &b.skank, &b.organ, &b.stab), "seed {}: the drums and chords' patterns, {:?}", i, f);
            assert_eq!(a.plan.len(), b.plan.len());
        }
    }
}

/// Nothing is written under the lowest note the sub is allowed, or more
/// than an octave and a fifth over it, whatever is up and whatever the
/// style.
#[test]
fn nothing_under_the_lowest_note() {
    for style in [0.0, 1.0, 4.0, 6.0, 7.0, 9.0, 11.0, 12.0, 14.0, 16.0, 19.0, 20.0] {
        let f = Feel { unlock: 1.0, notes: 1.0, turn: 1.0, chords: 1.0, restless: 1.0, ..feel(style) };
        for i in 0..80 {
            let r = write(i, &f);
            let low = low_of(&r);
            for p in r.bass_phrases.iter().chain(r.switches.iter()) {
                for e in p.iter().flatten() {
                    assert!(e[1] >= low, "style {} seed {}: a note {} under the lowest {}", style, i, e[1], low);
                    assert!(e[1] <= (low + 19.0).max(12.0), "style {} seed {}: a note {} over the top", style, i, e[1]);
                    assert!(e[0] >= 0.0 && e[0] < 16.0 && e[2] > 0.0, "style {} seed {}: {:?}", style, i, e);
                }
            }
        }
    }
}

/// Unlock: a locked style's onsets are what they were, bar for bar, and
/// only pitches differ; and in most riddims some block does differ. The
/// free styles are not touched at all.
#[test]
fn unlock_moves_pitch_and_never_the_rhythm() {
    for style in [6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 13.0, 14.0, 16.0, 20.0] {
        let mut moved = 0;
        for i in 0..60 {
            let a = write(i, &feel(style));
            let b = write(i, &Feel { unlock: 1.0, ..feel(style) });
            assert_eq!(a.bass_phrases.len(), b.bass_phrases.len());
            let mut any = false;
            for (p, q) in a.bass_phrases.iter().zip(b.bass_phrases.iter()) {
                assert_eq!(steps(p), steps(q), "style {} seed {}: the rhythm moved", style, i);
                for (x, y) in p.iter().flatten().zip(q.iter().flatten()) {
                    assert_eq!((x[2], x[3], x[4]), (y[2], y[3], y[4]), "style {} seed {}: more than a pitch moved", style, i);
                    any |= x[1] != y[1];
                }
            }
            moved += any as usize;
        }
        println!("style {}: {} riddims of 60 have a turn", style, moved);
        assert!(moved >= 45, "style {}: only {} riddims of 60 changed", style, moved);
    }
    for style in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 17.0] {
        for i in 0..40 {
            assert_eq!(write(i, &feel(style)).bass_phrases, write(i, &Feel { unlock: 1.0, ..feel(style) }).bass_phrases, "style {} seed {}", style, i);
        }
    }
}

/// More notes: the pass never makes two notes overlap that did not, a
/// rolling bass keeps every onset and gains none, a locked style gains
/// nothing on a step its kick has, and an added note is short and quiet.
/// And it does add: about a note a bar at full on the free styles.
#[test]
fn added_notes_are_short_and_make_room() {
    let overlaps = |p: &Pattern| -> usize { p.iter().map(|bar| bar.windows(2).filter(|w| (w[0][0] + w[0][2]) > w[1][0] + 1e-9).count()).sum() };
    let mut added = [0usize; 2];
    let mut bars = [0usize; 2];
    for (k, style) in [1.0, 2.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 11.0, 12.0, 14.0, 16.0, 19.0].into_iter().enumerate() {
        for i in 0..60 {
            let a = write(i, &feel(style));
            let b = write(i, &Feel { notes: 1.0, ..feel(style) });
            let kicks: Vec<f64> = a.kick[0].iter().map(|e| e[0]).collect();
            for (p, q) in a.bass_phrases.iter().zip(b.bass_phrases.iter()) {
                assert!(overlaps(q) <= overlaps(p), "style {} seed {}: the pass made notes overlap", style, i);
                if style == 7.0 || style == 9.0 {
                    assert_eq!(steps(p), steps(q), "style {} seed {}: a rolling bass's rhythm moved", style, i);
                }
                for (bar_a, bar_b) in p.iter().zip(q.iter()) {
                    for e in bar_b {
                        if !bar_a.iter().any(|x| x[0] == e[0]) {
                            assert!(e[2] <= 1.0 && e[3] <= 0.8, "style {} seed {}: an added note {:?}", style, i, e);
                            assert!(!(style >= 6.0 && kicks.contains(&e[0])), "style {} seed {}: a note added on the kick at {}", style, i, e[0]);
                            added[(k >= 4) as usize] += 1;
                        }
                    }
                    bars[(k >= 4) as usize] += 1;
                }
            }
        }
    }
    println!("added notes a bar: the free styles {:.2}, the locked {:.2}", added[0] as f64 / bars[0] as f64, added[1] as f64 / bars[1] as f64);
    assert!(added[0] as f64 / bars[0] as f64 > 0.4, "the free styles gained {:.2} notes a bar", added[0] as f64 / bars[0] as f64);
    assert!(added[1] > 0);
}

/// The turnaround bar: a phrase laid out as it is becomes four bars, the
/// first three as they were, and the plan says so where the fourth is
/// another bar.
#[test]
fn the_turnaround_is_the_last_bar_only() {
    let mut turned = 0;
    for i in 0..SEEDS {
        let a = write(i, &feel(6.0));
        let b = write(i, &Feel { turn: 1.0, ..feel(6.0) });
        for (k, (p, q)) in a.bass_phrases.iter().zip(b.bass_phrases.iter()).enumerate() {
            if b.plan[k].label.contains("a turnaround bar") {
                // (Four bars, or in threes the six or twelve it had.)
                let n = q.len();
                assert!(n == 4 || (b.plan[k].label.contains("in threes") && n == p.len()), "seed {} block {}: {} bars", i, k, n);
                for j in 0..n - 1 {
                    assert_eq!(q[j], p[j % p.len()], "seed {} block {}: bar {} moved", i, k, j);
                }
                turned += (q[n - 1] != p[(n - 1) % p.len()]) as usize;
            } else {
                assert_eq!(p, q, "seed {} block {}", i, k);
            }
        }
    }
    assert!(turned > SEEDS * 10, "only {} turnaround bars differ", turned);
}

/// A style drawn for the track: the preset's counts twice, so with two
/// others up it has half the tracks. Every block of the plan is the
/// drawn style, and the riddim's record says which where it is not the
/// preset's.
#[test]
fn a_track_draws_its_bass_style() {
    let f = Feel { bass_b: 8.0, bass_c: 7.0, ..feel(6.0) };
    let mut n = [0usize; 3];
    for i in 0..600 {
        let r = write(i, &f);
        let s = r.plan[0].style;
        assert!(r.plan.iter().all(|b| b.style == s), "seed {}: the style changed inside a track", i);
        assert_eq!(r.bass_drawn, if s == 6 { None } else { Some(s) });
        n[[6, 8, 7].iter().position(|x| *x == s).unwrap()] += 1;
    }
    println!("of 600 tracks: on the beat {}, offbeat pump {}, rolling 16ths {}", n[0], n[1], n[2]);
    assert!((250..=350).contains(&n[0]) && (110..=190).contains(&n[1]) && (110..=190).contains(&n[2]), "{:?}", n);
    // (With neither up, nothing is drawn.)
    assert!((0..100).all(|i| write(i, &feel(6.0)).bass_drawn.is_none()));
}

/// Styles inside a track (`x_bass_within`): at full every track with
/// styles to draw from starts on the style it drew and changes style at
/// every chapter, to another of the preset's and never to one that is
/// not; chapters are four to six blocks; at a half about half the
/// tracks change; and with no second style up, or at 0, none does.
#[test]
fn styles_change_inside_a_track() {
    let f = Feel { bass_b: 12.0, bass_c: 13.0, ..feel(11.0) };
    let (mut changed_full, mut changed_half) = (0, 0);
    for i in 0..300 {
        let one = write(i, &f);
        let r = write(i, &Feel { within: 1.0, ..f });
        assert_eq!(r.plan[0].style, one.plan[0].style, "seed {}: the first chapter is the style the track drew", i);
        assert!(r.plan.iter().all(|b| [11, 12, 13].contains(&b.style)), "seed {}: a style that is not the preset's", i);
        let mut runs: Vec<(i32, usize)> = vec![];
        for b in &r.plan {
            match runs.last_mut() {
                Some(l) if l.0 == b.style => l.1 += 1,
                _ => runs.push((b.style, 1)),
            }
        }
        // (The last chapter is as long as the track lets it be.)
        for (k, run) in runs.iter().enumerate() {
            assert!(run.1 <= 6 && (k == runs.len() - 1 || run.1 >= 4), "seed {}: chapters {:?}", i, runs);
        }
        if r.plan.len() > 6 {
            assert!(runs.len() >= 2, "seed {}: {} blocks and one style", i, r.plan.len());
        }
        changed_full += (runs.len() >= 2) as usize;
        let h = write(i, &Feel { within: 0.5, ..f });
        changed_half += h.plan.iter().any(|b| b.style != h.plan[0].style) as usize;
        let none = write(i, &Feel { within: 1.0, ..feel(11.0) });
        assert!(none.plan.iter().all(|b| b.style == 11), "seed {}: nothing to draw from, and it changed", i);
    }
    println!("of 300 tracks: the style changes on {} at full and on {} at a half", changed_full, changed_half);
    assert!(changed_full >= 270 && (110..=190).contains(&changed_half));
}

/// The join (`x_bass_join`): all it adds is a short note on the last
/// sixteenth of a bar whose last note is the next bar's first, a
/// semitone or a tone from that note; the notes that were there keep
/// their place and pitch; and at 0 nothing is added.
#[test]
fn the_join_leads_into_a_repeated_note() {
    let (mut added, mut tracks) = (0, 0);
    for style in [0.0, 1.0, 4.0, 6.0, 11.0] {
        for i in 0..80 {
            let f = Feel { chords: 1.0, ..feel(style) };
            let a = write(i, &f);
            let b = write(i, &Feel { join: 1.0, ..f });
            assert_eq!(a.bass_phrases.len(), b.bass_phrases.len());
            let mut here = 0;
            for (pa, pb) in a.bass_phrases.iter().zip(b.bass_phrases.iter()) {
                assert_eq!(pa.len(), pb.len());
                for (bi, (ba, bb)) in pa.iter().zip(pb.iter()).enumerate() {
                    let new: Vec<_> = bb.iter().filter(|e| !ba.iter().any(|x| x[0] == e[0])).collect();
                    assert!(bb.len() >= ba.len() && new.len() <= 1, "style {} seed {}: {:?} from {:?}", style, i, bb, ba);
                    for x in ba {
                        assert!(bb.iter().any(|e| e[0] == x[0] && e[1] == x[1]), "style {} seed {}: a note moved, {:?} from {:?}", style, i, bb, ba);
                    }
                    for e in new {
                        let next = pa[(bi + 1) % pa.len()].first().unwrap();
                        let last = ba.last().unwrap();
                        assert!(e[0] == 15.0 && e[2] <= 1.0, "style {} seed {}: {:?}", style, i, e);
                        assert!(last[1] == next[1] && next[0] == 0.0, "style {} seed {}: no repeat here, {:?} then {:?}", style, i, last, next);
                        assert!((1.0..=2.0).contains(&(e[1] - next[1]).abs()), "style {} seed {}: {:?} into {:?}", style, i, e, next);
                        here += 1;
                    }
                }
            }
            added += here;
            tracks += (here > 0) as usize;
        }
    }
    println!("of 400 tracks: {} have a joining note, {} in all", tracks, added);
    assert!(tracks >= 60);
}

/// More chords: three or four chords over four bars, none of them
/// diminished, on every riddim at full and on about half at a half; and
/// the bass's root moves with them.
#[test]
fn more_chords_and_none_diminished() {
    let mut half = 0;
    for i in 0..SEEDS {
        for major in [0.0, 1.0] {
            for phrygian in [0.0, 1.0] {
                let r = write(i, &Feel { chords: 1.0, major, phrygian, ..feel(6.0) });
                assert!(r.chords.len() >= 2 && r.chord_bars.len() == 4, "seed {}: {:?} {:?}", i, r.chords, r.chord_bars);
                for c in &r.chords {
                    assert_eq!(c[2] - c[0], 7, "seed {} {:?}: a chord without a perfect fifth, {:?}", i, r.mode, c);
                }
                let roots: std::collections::BTreeSet<i64> = r.bass_phrases[0].iter().filter_map(|bar| bar.first().map(|e| e[1] as i64)).collect();
                assert!(roots.len() >= 2, "seed {}: the bass's first notes are all {:?}", i, roots);
            }
        }
        half += (write(i, &Feel { chords: 0.5, ..feel(6.0) }).chord_bars.len() == 4 && write(i, &feel(6.0)).chord_bars != write(i, &Feel { chords: 0.5, ..feel(6.0) }).chord_bars) as usize;
    }
    println!("at a half: {} of {} riddims have another progression", half, SEEDS);
    assert!((SEEDS * 3 / 10..=SEEDS * 7 / 10).contains(&half), "{}", half);
}

/// Everything up at once, on a locked preset and a free one (dubstep too in the extended tier): the sub has
/// no more than a decibel and a half over what it had, nothing new under
/// 25 Hz, the mix under the ceiling, and Stop is silence.
#[test]
fn the_sub_and_the_ceiling_hold_with_all_of_it_up() {
    let all: [(&str, f64); 6] = [("x_bass_unlock", 1.0), ("x_bass_notes", 1.0), ("x_bass_turn", 1.0), ("x_chords_more", 1.0), ("feel_restless", 1.0), ("x_switch", 1.0)];
    crate::par(&["techno", "dub plate"], |&preset| {
        let (rest, full) = crate::both(|| crate::creative::take(preset, &[], true, 24.0, 24.0, 48000.0), || crate::creative::take(preset, &all, true, 24.0, 24.0, 48000.0));
        println!("{}: under 100 Hz {:.2} dB ({:.2} at rest), under 25 Hz {:.1} ({:.1}), peak {:.2}, after Stop {:.1}", preset, full.0, rest.0, full.1, rest.1, full.2, full.3);
        assert!(full.0 <= rest.0 + 1.5, "{}: {:.2} dB under 100 Hz, {:.2} at rest", preset, full.0, rest.0);
        assert!(full.1 <= rest.1 + 1.5 || full.1 < -60.0, "{}: {:.1} dB under 25 Hz, {:.1} at rest", preset, full.1, rest.1);
        assert!(full.2 <= spacedub_core::safety::LIM_DB + 0.01, "{}: peak {:.2}", preset, full.2);
        assert!(full.3 < -60.0 || full.3 <= rest.3 + 3.0, "{}: {:.1} dB after Stop ({:.1} at rest)", preset, full.3, rest.3);
    });
}
