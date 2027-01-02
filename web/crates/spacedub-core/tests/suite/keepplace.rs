//! The band does not stop when a dial that writes the day again is moved
//! under it.
//!
//! Eli, 2026-12-29, on `ukg bounce` with Tempo lift at 55%: "i'm getting
//! marked pauses in the music when i adjust off the one, odd cycles, tempo
//! lift". On the SuperCollider engine the day was dealt again on the
//! thread that plays the notes, which it held for one to two seconds
//! (`docs/BUGS.md`, 64; fixed in `engine/clock.scd`). This engine deals a
//! day in a few milliseconds and never had the gap: this holds it to that,
//! with the lift up and at rest.

use spacedub_core::analysis::{db, rms};
use spacedub_core::machine::Machine;

const SR: f64 = 48000.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// A minute of `ukg bounce` three and a half minutes into a riddim, the
/// effects' returns shut so that a gap is silence, with dials moved at
/// their seconds. Answers the longest stretch with nothing in it, in
/// seconds, and where it began.
fn longest_gap(lift: f64, moves: &[(f64, &str, f64)]) -> (f64, f64) {
    let mut cfg = crate::kept(&root(), SR, -21600.0);
    cfg.preset_name = Some("ukg bounce".into());
    // (17:06 on the day, less a minute and a half: the riddim he was in.)
    let mut m = Machine::new(cfg, 1798585584.0 - 90.0);
    m.p("x_lift", lift);
    m.p("x_rit", 0.0);
    for k in ["echo.mute", "spring.mute", "chamber.mute"] {
        m.p(k, 1.0);
    }
    m.cmd("show\tstart");
    let mut all: Vec<f32> = Vec::new();
    let mut at = 0.0;
    for (t, k, v) in moves.iter().chain([(60.0, "", 0.0)].iter()) {
        let (l, _) = m.capture(t - at);
        all.extend(l);
        at = *t;
        if !k.is_empty() {
            m.p(k, *v);
        }
    }
    // Tenths of a second, 35 dB or more under the whole.
    let whole = db(rms(&all));
    let quiet: Vec<bool> = all.chunks(4800).map(|c| db(rms(c)) < whole - 35.0).collect();
    let (mut best, mut from, mut run) = (0usize, 0usize, 0usize);
    for (i, q) in quiet.iter().enumerate().skip(10) {
        run = if *q { run + 1 } else { 0 };
        if run > best {
            best = run;
            from = i + 1 - run;
        }
    }
    (best as f64 / 10.0, from as f64 / 10.0)
}

#[test]
fn a_character_dial_moved_leaves_no_gap() {
    let moves: &[(f64, &str, f64)] = &[
        (10.0, "x_offbeat", 0.3), (20.0, "x_poly", 0.6), (30.0, "x_lift", 0.9), (40.0, "x_offbeat", 0.8), (48.0, "x_lift", 0.2), (54.0, "x_poly", 0.1),
    ];
    let runs: [(f64, &[(f64, &str, f64)]); 3] = [(0.55, &[]), (0.55, moves), (0.0, &moves[..2])];
    let gaps = crate::par(&runs, |(lift, moves)| longest_gap(*lift, moves));
    let (still, moved, flat) = (gaps[0], gaps[1], gaps[2]);
    println!("the longest stretch of nothing in a minute of ukg bounce with the lift at 55%: {:.1} s with no dial moved, {:.1} s (at {:.1}) with six moved; with the lift at 0 and two moved, {:.1} s", still.0, moved.0, moved.1, flat.0);
    assert!(moved.0 <= still.0.max(0.6), "the band stopped for {:.1} s at {:.1}", moved.0, moved.1);
    assert!(flat.0 <= still.0.max(0.6));
}
