//! The sequencer when its clock misbehaves: a tick that comes late, a
//! clock put back, and notes that reach the engine after their moment.
//!
//! (From the review of 2026-12-27. A tick 750 ms late once sent every
//! step it had missed 10 ms from then, five bass notes on one frame; a
//! clock put back five seconds left the band silent for five.)

use spacedub_core::controller::{Config, Controller};
use spacedub_core::dsp::engine::Engine;
use spacedub_core::events::{note_args, np, voice, Event};

const SR: f64 = 48000.0;
const U0: f64 = 1798315200.0;

struct Sim {
    c: Controller,
    frame: f64,
    /// Added to the wall clock, to move it.
    shift: f64,
}
impl Sim {
    fn new(preset: &str) -> Sim {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut cfg = Config::from_repo(&root, SR, -21600.0).with("feel_gap", 1.0);
        cfg.preset_name = Some(preset.into());
        let mut c = Controller::new(cfg);
        c.begin(0.0, U0, 0.0);
        c.command("show\tstart");
        c.take_events();
        Sim { c, frame: 0.0, shift: 0.0 }
    }
    /// One tick after `gap` seconds; the notes it sent, as (voice, seconds
    /// after the tick).
    fn tick(&mut self, gap: f64) -> Vec<(u8, f64)> {
        self.frame += (gap * SR).round();
        let t = self.frame / SR;
        self.c.tick(self.frame, U0 + self.shift + t, t);
        self.c.msgs.clear();
        let f0 = self.frame;
        self.c.take_events().iter().filter_map(|e| if let Event::Note { frame, voice, .. } = e { Some((*voice, (*frame as f64 - f0) / SR)) } else { None }).collect()
    }
    fn run(&mut self, seconds: f64) -> Vec<(u8, f64)> {
        let mut out = vec![];
        let n = (seconds / 0.03).round() as usize;
        for i in 0..n {
            for (v, w) in self.tick(0.03) {
                out.push((v, w - ((n - 1 - i) as f64 * 0.03)));
            }
        }
        out
    }
}

/// The bass notes among some notes, in order of time.
fn bass(notes: &[(u8, f64)]) -> Vec<f64> {
    let mut b: Vec<f64> = notes.iter().filter(|n| n.0 == voice::BASS).map(|n| n.1).collect();
    b.sort_by(|a, b| a.partial_cmp(b).unwrap());
    b
}

#[test]
fn a_late_tick_leaves_steps_out_and_does_not_play_them_at_once() {
    for preset in ["darkpsy", "techno", "forest psy", "e1"] {
        // Stalls on both sides of a sixteenth, and long ones.
        for stall in [0.12, 0.2, 0.31, 0.75, 0.97] {
            let mut s = Sim::new(preset);
            s.run(3.0);
            let step = s.c.seq.step_dur;
            let late = s.tick(stall);
            // Nothing is sent for a moment that has passed, and no two
            // bass notes come closer than they are written (a third of a
            // beat in triplet bars, else a sixteenth).
            assert!(late.iter().all(|n| n.1 >= 0.0099), "{} after {} s: a note {:?} already due", preset, stall, late.iter().map(|n| n.1).fold(f64::MAX, f64::min));
            let b = bass(&late);
            for w in b.windows(2) {
                assert!(w[1] - w[0] > step * 0.9, "{} after {} s: bass notes {:.4} s apart, a step is {:.4}", preset, stall, w[1] - w[0], step);
            }
            // And it plays on: notes in every half second after.
            for _ in 0..4 {
                assert!(!s.run(0.5).is_empty(), "{} after {} s: the band did not go on", preset, stall);
            }
        }
    }
}

#[test]
fn a_clock_put_back_plays_on_from_there() {
    for (preset, back) in [("darkpsy", 5.0), ("e1", 5.0), ("techno", 0.6), ("e1", 40.0)] {
        let mut s = Sim::new(preset);
        s.run(20.0);
        s.shift -= back;
        let t = s.frame / SR;
        s.c.resync(s.frame, U0 + s.shift + t, t);
        let after = s.run(0.6);
        assert!(!after.is_empty(), "{}: silent for 0.6 s after the clock went back {} s", preset, back);
        // The desk is where a machine that had always been there has it.
        s.run(10.0);
        let mut d = Sim::new(preset);
        d.shift = -back;
        d.c.resync(0.0, U0 - back, 0.0);
        d.run(30.6);
        for (k, p) in s.c.desk.params.iter().enumerate() {
            if p.key == "tape_bpm" || p.key == "echo.time" {
                continue;
            }
            assert!((s.c.desk.values[k] - d.c.desk.values[k]).abs() < 1e-6, "{} back {} s: {} is {} and should be {}", preset, back, p.key, s.c.desk.values[k], d.c.desk.values[k]);
        }
    }
}

#[test]
fn a_clock_put_forward_plays_on_without_a_burst() {
    let mut s = Sim::new("darkpsy");
    s.run(5.0);
    s.shift += 7.0;
    let t = s.frame / SR;
    s.c.resync(s.frame, U0 + s.shift + t, t);
    let first = s.tick(0.03);
    let b = bass(&first);
    for w in b.windows(2) {
        assert!(w[1] - w[0] > s.c.seq.step_dur * 0.9);
    }
    assert!(first.len() < 40, "{} notes in one tick", first.len());
    assert!(!s.run(0.5).is_empty());
}

#[test]
fn the_engine_leaves_out_notes_that_come_long_after_their_moment() {
    let mut e = Engine::new(SR as f32, 1);
    let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
    e.process(&mut l, &mut r);
    let mut p = note_args();
    p[np::AMP] = 0.5;
    // Half a second late: left out. 20 ms late: played. A control: set.
    e.push(Event::Note { frame: 24000, voice: voice::KICK, p });
    e.push(Event::Ctl { frame: 24000, id: spacedub_core::events::ctl::E_FB as u16, value: 0.33 });
    e.process(&mut l[..4800], &mut r[..4800]);
    assert_eq!(e.dropped, 1);
    assert!((e.ctl[spacedub_core::events::ctl::E_FB] - 0.33).abs() < 1e-6);
    let f = e.frame;
    e.push(Event::Note { frame: f - 960, voice: voice::KICK, p });
    e.process(&mut l[..4800], &mut r[..4800]);
    assert_eq!(e.dropped, 1);
}

/// A page left open before Start: the controller ticks, and nothing takes
/// its signs of life out of the engine's queue while the sound is
/// suspended. They once filled the queue (8192) and pushed out the dials
/// the preset had set, and the band then played on the engine's built-in
/// settings. (From the review of 2026-12-28.)
#[test]
fn a_long_wait_before_start_keeps_the_presets_dials() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut cfg = Config::from_repo(&root, SR, -21600.0).with("feel_gap", 1.0);
    cfg.preset_name = Some("dub plate".into());
    let mut c = Controller::new(cfg);
    let (mut waited, mut fresh) = (Engine::new(SR as f32, 7), Engine::new(SR as f32, 7));
    let first = c.take_events();
    assert!(first.len() > 200, "the preset's dials are not in the first events: {}", first.len());
    for e in first {
        waited.push(e.clone());
        fresh.push(e);
    }
    // Half an hour of idle ticks, five a second, into the one that waited.
    for _ in 0..9000 {
        c.tick(0.0, U0, 0.0);
        c.msgs.clear();
        for e in c.take_events() {
            waited.push(e);
        }
    }
    c.begin(0.0, U0, 0.0);
    c.command("show\tstart");
    let (mut a, mut b) = (vec![0.0f32; 2 * 128], vec![0.0f32; 2 * 128]);
    let (mut loud, mut frame) = (0.0f32, 0.0);
    while frame < 4.0 * SR {
        c.tick(frame, U0 + (frame / SR), frame / SR);
        c.msgs.clear();
        for e in c.take_events() {
            waited.push(e.clone());
            fresh.push(e);
        }
        let (al, ar) = a.split_at_mut(128);
        waited.process(al, ar);
        let (bl, br) = b.split_at_mut(128);
        fresh.process(bl, br);
        assert!(a == b, "the engine that waited plays something else at {:.2} s", frame / SR);
        loud = a.iter().fold(loud, |m, x| m.max(x.abs()));
        frame += 128.0;
    }
    assert!(loud > 0.01, "nothing played");
}
