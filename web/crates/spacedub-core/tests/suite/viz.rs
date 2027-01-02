//! The visualizer's telemetry (VISUALIZER_SPEC.md, section 11; `viz.rs`),
//! held to what the section says: the score's fields, the order of its
//! gestures, the list a gesture is written from, that nothing of a name,
//! a label, a recording or a headline is in it, and the clock.

use spacedub_core::controller::Controller;
use spacedub_core::events::strip_names;
use spacedub_core::music::conductor::GType;
use std::rc::Rc;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const U0: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn controller(preset: &str, sets: &[(&str, f64)]) -> Controller {
    let mut cfg = crate::kept(&root(), SR, TZ);
    cfg.preset_name = Some(preset.to_string());
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, U0, 0.0);
    c.send_band();
    c.mono = 5.0;
    c
}

// ---- a reader of JSON, as much of one as the score needs ----------------

#[derive(Debug, Clone, PartialEq)]
enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}
impl J {
    fn get(&self, k: &str) -> Option<&J> {
        match self {
            J::Obj(o) => o.iter().find(|(n, _)| n == k).map(|(_, v)| v),
            _ => None,
        }
    }
    fn num(&self) -> f64 {
        match self {
            J::Num(x) => *x,
            other => panic!("not a number: {:?}", other),
        }
    }
    fn arr(&self) -> &[J] {
        match self {
            J::Arr(a) => a,
            other => panic!("not a list: {:?}", other),
        }
    }
    fn keys(&self) -> Vec<&str> {
        match self {
            J::Obj(o) => o.iter().map(|(k, _)| k.as_str()).collect(),
            other => panic!("not an object: {:?}", other),
        }
    }
    /// Every string anywhere in it, with the path to it.
    fn strings(&self, path: &str, out: &mut Vec<(String, String)>) {
        match self {
            J::Str(s) => out.push((path.to_string(), s.clone())),
            J::Arr(a) => a.iter().for_each(|v| v.strings(&format!("{}[]", path), out)),
            J::Obj(o) => o.iter().for_each(|(k, v)| v.strings(&format!("{}.{}", path, k), out)),
            _ => {}
        }
    }
}
struct P<'a> {
    s: &'a [u8],
    i: usize,
}
impl P<'_> {
    fn eat(&mut self, c: u8) {
        assert_eq!(self.s[self.i], c, "at {}", self.i);
        self.i += 1;
    }
    fn string(&mut self) -> String {
        self.eat(b'"');
        let a = self.i;
        while self.s[self.i] != b'"' {
            // (The score writes no name that needs an escape.)
            assert_ne!(self.s[self.i], b'\\', "an escape at {}", self.i);
            self.i += 1;
        }
        self.i += 1;
        String::from_utf8(self.s[a..self.i - 1].to_vec()).unwrap()
    }
    fn value(&mut self) -> J {
        match self.s[self.i] {
            b'{' => {
                self.i += 1;
                let mut o = Vec::new();
                while self.s[self.i] != b'}' {
                    let k = self.string();
                    self.eat(b':');
                    o.push((k, self.value()));
                    if self.s[self.i] == b',' {
                        self.i += 1;
                    }
                }
                self.i += 1;
                J::Obj(o)
            }
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                while self.s[self.i] != b']' {
                    a.push(self.value());
                    if self.s[self.i] == b',' {
                        self.i += 1;
                    }
                }
                self.i += 1;
                J::Arr(a)
            }
            b'"' => J::Str(self.string()),
            _ => {
                let a = self.i;
                while !matches!(self.s[self.i], b',' | b']' | b'}') {
                    self.i += 1;
                }
                match std::str::from_utf8(&self.s[a..self.i]).unwrap() {
                    "null" => J::Null,
                    "true" => J::Bool(true),
                    "false" => J::Bool(false),
                    n => J::Num(n.parse().unwrap_or_else(|_| panic!("not a number: {:?}", n))),
                }
            }
        }
    }
}
fn parse(text: &str) -> J {
    assert!(!text.contains('\n') && !text.contains(' '), "the score is one line without spaces");
    let mut p = P { s: text.as_bytes(), i: 0 };
    let v = p.value();
    assert_eq!(p.i, text.len(), "something after the score");
    v
}

const TOP: [&str; 20] = ["v", "s", "rev", "seed", "bpm", "bars", "airlock", "root", "mode", "skeleton", "swing", "hand", "chords", "chord_bars", "keys", "warp", "blocks", "pat", "drums", "builds"];
const GKEYS: [&str; 10] = ["t", "f", "e", "v", "bf", "fl", "d", "m", "k", "n"];
const BKEYS: [&str; 12] = ["f", "bf", "to", "pe", "gap", "fl", "main", "small", "manual", "intro", "half", "fake"];

/// The only words a score may hold: a gesture's type, a mode, a skeleton,
/// a strip, and the voice as an instrument.
fn words() -> Vec<&'static str> {
    let types = [
        GType::Arrive, GType::Mute, GType::Throw, GType::Strike, GType::Runaway, GType::Smear, GType::Sweep, GType::StripSweep, GType::Swell, GType::Recede, GType::Ghost, GType::Brake, GType::Freeze,
        GType::AuxCatch, GType::CatchCut, GType::Reveal, GType::Mic, GType::News, GType::Wash, GType::Airlock, GType::Breakdown, GType::Peak, GType::Ride, GType::Flip, GType::Hold, GType::MixOut, GType::MixIn,
    ];
    let mut w: Vec<&'static str> = types.iter().map(|t| t.name()).collect();
    w.extend(["aeolian", "dorian", "phrygian", "ionian", "mixolydian", "onedrop", "rockers", "steppers", "micinst"]);
    w.extend(strip_names());
    w
}

fn check(score: &J) {
    let keys = score.keys();
    assert_eq!(&keys[..20], &TOP[..], "the fields, in the section's order");
    assert_eq!(keys[20], "gestures");
    assert_eq!(keys.len(), 21);
    assert_eq!(score.get("v").unwrap().num(), 1.0);
    let s = score.get("s").unwrap().num();
    assert!(s >= 1.0 && s < 2147483648.0 && s.fract() == 0.0, "the session is a positive 31-bit integer: {}", s);
    assert!(score.get("rev").unwrap().num() >= 1.0);
    let bars = score.get("bars").unwrap().num();
    // The plan covers the riddim, block after block.
    let mut at = 0.0;
    let n_phrases = score.get("pat").unwrap().get("bass").unwrap().arr().len() as f64;
    for b in score.get("blocks").unwrap().arr() {
        let b = b.arr();
        assert_eq!(b.len(), 6);
        assert_eq!(b[0].num(), at);
        at += b[1].num();
        assert!(b[3].num() < n_phrases, "a block's phrase is one of the bass's");
        assert!(b[5].num() < 128.0);
    }
    assert!(at == 0.0 || at == bars, "the blocks end where the riddim does: {} of {}", at, bars);
    assert_eq!(score.get("pat").unwrap().keys(), ["bass", "kick", "snare", "hat", "stab", "skank", "organ"]);
    // The drums as played: a place for every bar, every place a bar of
    // three lists, no bar twice, and every hit inside its bar.
    let drums = score.get("drums").unwrap();
    assert_eq!(drums.keys(), ["at", "bars"]);
    let kinds = drums.get("bars").unwrap().arr();
    assert_eq!(drums.get("at").unwrap().arr().len() as f64, bars);
    assert!(drums.get("at").unwrap().arr().iter().all(|i| i.num().fract() == 0.0 && i.num() >= 0.0 && (i.num() as usize) < kinds.len()));
    for (i, k) in kinds.iter().enumerate() {
        assert!(!kinds[..i].contains(k), "a bar of drums is in the list twice");
        assert_eq!(k.arr().len(), 3);
        for (voice, width) in [(0, 2), (1, 3), (2, 3)] {
            for e in k.arr()[voice].arr() {
                assert_eq!(e.arr().len(), width);
                assert!(e.arr()[0].num() >= 0.0 && e.arr()[0].num() < 16.0 && e.arr()[1].num() > 0.0);
            }
        }
    }
    for b in score.get("builds").unwrap().arr() {
        assert_eq!(b.keys(), BKEYS);
        let n = |k: &str| b.get(k).unwrap().num();
        assert!(n("f") <= n("bf") && n("bf") <= n("to") - n("gap") && n("to") <= n("pe"), "a build out of order: {:?}", b);
        assert!([0.0, 2.0, 4.0, 8.0].contains(&n("gap")));
        assert!(n("fake") >= 0.0);
    }
    let gs = score.get("gestures").unwrap().arr();
    let mut last: Option<(f64, f64, String, String)> = None;
    for g in gs {
        let keys = g.keys();
        assert_eq!(&keys[..3], ["t", "f", "e"]);
        assert!(keys.iter().all(|k| GKEYS.contains(k)), "a gesture with a field off the list: {:?}", keys);
        let t = match g.get("t").unwrap() {
            J::Str(t) => t.clone(),
            other => panic!("{:?}", other),
        };
        assert_ne!(t, "set");
        if t == "mic" || t == "news" {
            assert_eq!(keys, ["t", "f", "e"], "a recording or a headline says where it is and no more");
        }
        let v = match g.get("v") {
            Some(J::Str(v)) => v.clone(),
            None => String::new(),
            other => panic!("{:?}", other),
        };
        let now = (g.get("f").unwrap().num(), g.get("e").unwrap().num(), t, v);
        if let Some(was) = &last {
            assert!(was.partial_cmp(&now) != Some(std::cmp::Ordering::Greater), "gestures out of order: {:?} before {:?}", was, now);
        }
        last = Some(now);
    }
    // No word that is not one of the engine's own (only the paths are
    // said: a word that got out is not printed again here).
    let allowed = words();
    let mut found = Vec::new();
    score.strings("score", &mut found);
    let bad: Vec<&String> = found.iter().filter(|(_, s)| !allowed.contains(&s.as_str())).map(|(p, _)| p).collect();
    assert!(bad.is_empty(), "words off the list at {:?}", bad);
}

#[test]
fn the_score_is_what_section_11_says() {
    let mut outside = 0;
    for preset in ["e1", "techno"] {
        let mut c = controller(preset, &[]);
        let text = c.viz_score_at_clock();
        let score = parse(&text);
        check(&score);
        outside += score.get("gestures").unwrap().arr().iter().filter(|g| matches!(g.get("t"), Some(J::Str(t)) if t == "mic" || t == "news")).count();
        // The same again is the same line: nothing was drawn or moved.
        assert_eq!(text, c.viz_score_at_clock());
    }
    assert!(outside > 0, "neither preset's script has a recording or a headline: the test of them proves nothing");
}

#[test]
fn no_name_gets_out() {
    // Every name the score could leak is made a canary: the gestures'
    // names and dials, the plan's labels, the riddim's name.
    let mut c = controller("techno", &[]);
    let clean = c.viz_score_json().unwrap();
    let mut script = (*c.cond.script).clone();
    assert!(script.iter().any(|g| g.typ == GType::Mic || g.typ == GType::News));
    for g in script.iter_mut() {
        // (The fakeout is known by its name: it keeps it.)
        if g.name != "fakeout drop" {
            g.name = "CANARY name".into();
        }
        g.key = Some("CANARY.key".into());
    }
    c.cond.script = Rc::new(script);
    let mut r = (**c.seq.riddim.as_ref().unwrap()).clone();
    r.name = "CANARY riddim".into();
    for b in r.plan.iter_mut() {
        b.label = "CANARY label".into();
    }
    c.seq.riddim = Some(Rc::new(r));
    let text = c.viz_score_json().unwrap();
    assert!(!text.contains("CANARY"), "a name is in the score");
    check(&parse(&text));
    assert_eq!(parse(&text).get("gestures"), parse(&clean).get("gestures"));
}

/// The messages of one kind among those waiting, taken.
fn msgs(c: &mut Controller, t: &str) -> Vec<J> {
    let head = format!("{{\"t\":\"{}\",", t);
    c.take_msgs().iter().filter(|m| m.starts_with(&head)).map(|m| parse(m)).collect()
}

#[test]
fn viz_get_answers_with_the_warp() {
    let mut c = controller("techno", &[("x_lift", 1.0), ("x_rit", 1.0)]);
    c.send_band();
    c.take_msgs();
    c.command("viz_get");
    let got = msgs(&mut c, "viz_score");
    assert_eq!(got.len(), 1);
    let score = got[0].get("score").unwrap();
    check(score);
    let warp = score.get("warp").unwrap().arr();
    assert!(warp.len() > 2, "the map of time has {} points", warp.len());
    for w in warp.windows(2) {
        let (a, b) = (w[0].arr(), w[1].arr());
        assert!(b[0].num() > a[0].num() && b[1].num() > a[1].num(), "the map goes back: {:?} then {:?}", a, b);
    }
    assert_eq!(warp[0].arr()[0].num(), 0.0);
    assert_eq!(warp.last().unwrap().arr()[0].num(), score.get("bars").unwrap().num() * 16.0);
    // And at rest there is no map.
    let mut c = controller("techno", &[("x_lift", 0.0), ("x_rit", 0.0)]);
    c.command("viz_get");
    assert_eq!(msgs(&mut c, "viz_score")[0].get("score").unwrap().get("warp").unwrap().arr().len(), 0);
}

#[test]
fn the_clock_ticks_and_the_revision_counts() {
    let mut c = controller("techno", &[]);
    c.take_msgs();
    // Nothing is made of the score until it is asked for; the clock goes
    // about four times a second.
    let mut clocks = Vec::new();
    let mut frame = 0.0;
    let mut tick = |c: &mut Controller, n: usize, out: &mut Vec<J>| {
        for _ in 0..n {
            frame += 960.0;
            c.tick(frame, U0 + (frame / SR), 5.0 + (frame / SR));
            assert!(!c.msgs.iter().any(|m| m.contains("viz_score")));
            out.extend(msgs(c, "viz_clock"));
        }
    };
    tick(&mut c, 100, &mut clocks);
    assert!((7..=10).contains(&clocks.len()), "{} clocks in two seconds", clocks.len());
    let n = |m: &J, k: &str| m.get(k).unwrap().num();
    assert!(clocks.iter().all(|m| n(m, "playing") == 0.0 && n(m, "s") == n(&clocks[0], "s")));
    let rev0 = n(clocks.last().unwrap(), "rev");
    // Start: a clock at once, and from there `rel` goes with the frames.
    c.command("show\tstart");
    let started = msgs(&mut c, "viz_clock");
    assert_eq!(started.len(), 1);
    assert_eq!(n(&started[0], "playing"), 1.0);
    let mut run = Vec::new();
    tick(&mut c, 100, &mut run);
    for w in run.windows(2) {
        let (dr, df) = (n(&w[1], "rel") - n(&w[0], "rel"), (n(&w[1], "frame") - n(&w[0], "frame")) / SR);
        assert!((dr - df).abs() < 0.001, "rel moved {} over {} s of frames", dr, df);
    }
    // A move of a dial the builds are resolved from is a revision, and a
    // clock says so at once; so is a skip to the next riddim, whose clock
    // starts again near nought.
    let rev1 = n(run.last().unwrap(), "rev");
    assert!(rev1 >= rev0);
    c.command("p\tx_drop_gap\t0.9");
    c.send_band();
    tick(&mut c, 1, &mut run);
    let rev2 = n(run.last().unwrap(), "rev");
    assert!(rev2 > rev1, "the revision stayed at {}", rev1);
    let before = n(run.last().unwrap(), "rel");
    c.command("band\tskip");
    let mut after = Vec::new();
    tick(&mut c, 2, &mut after);
    assert!(!after.is_empty(), "no clock at the skip");
    let m = after.last().unwrap();
    assert!(n(m, "rev") > rev2);
    assert!(n(m, "rel") < before && n(m, "rel").abs() < 2.0, "rel after the skip is {}", n(m, "rel"));
    // The score asked for now is the clock's.
    c.command("viz_get");
    let got = c.take_msgs();
    let score = got.iter().find(|m| m.starts_with("{\"t\":\"viz_score\"")).map(|m| parse(m)).unwrap();
    let score = score.get("score").unwrap();
    check(score);
    tick(&mut c, 30, &mut after);
    let m = after.last().unwrap();
    assert_eq!((n(score, "s"), n(score, "rev")), (n(m, "s"), n(m, "rev")));
}

/// A score's map of time is its own riddim's: empty, or to the riddim's
/// last step and as long in seconds as the riddim is at its tempo.
fn warp_fits(score: &J) -> Result<(), String> {
    let warp = score.get("warp").unwrap().arr();
    if warp.is_empty() {
        return Ok(());
    }
    let (bars, bpm) = (score.get("bars").unwrap().num(), score.get("bpm").unwrap().num());
    let last = warp.last().unwrap().arr();
    let want = bars * 16.0 * 15.0 / bpm;
    if last[0].num() != bars * 16.0 || ((last[1].num() - want) / want).abs() > 0.03 {
        return Err(format!("a map to step {} in {} s on a riddim of {} bars at {} ({} s)", last[0].num(), last[1].num(), bars, bpm, want));
    }
    Ok(())
}

#[test]
fn a_score_after_a_change_of_preset_is_all_one_riddims() {
    // Playing, another preset with another tempo and the dials of time
    // up; the score asked for at every tick from there. (A score was once
    // the new riddim's with the old one's map, and no revision followed.)
    for (from, to, lead) in [("e1", "techno", 37), ("techno", "e1", 50), ("e1", "techno", 3), ("dub plate", "techno", 64)] {
        let mut c = controller(from, &[("x_lift", 1.0), ("x_rit", 1.0)]);
        let mut frame = 0.0;
        let mut go = |c: &mut Controller| {
            frame += 960.0;
            c.tick(frame, U0 + (frame / SR), 5.0 + (frame / SR));
        };
        c.command("show\tstart");
        for _ in 0..lead {
            go(&mut c);
        }
        c.take_msgs();
        c.command(&format!("preset_load\t{}", to));
        c.command("p\tx_lift\t1");
        c.command("p\tx_rit\t1");
        let mut clock: Option<(f64, f64)> = None;
        let mut last: Option<J> = None;
        let mut said: std::collections::HashMap<u64, String> = std::collections::HashMap::new();
        for i in 0..150 {
            c.command("viz_get");
            go(&mut c);
            c.command("viz_get");
            for m in c.take_msgs() {
                if m.starts_with("{\"t\":\"viz_clock\"") {
                    let m = parse(&m);
                    clock = Some((m.get("s").unwrap().num(), m.get("rev").unwrap().num()));
                } else if m.starts_with("{\"t\":\"viz_score\"") {
                    let m = parse(&m);
                    let score = m.get("score").unwrap().clone();
                    let id = (score.get("s").unwrap().num(), score.get("rev").unwrap().num());
                    // (A page keeps the score whose revision is the clock's.)
                    // (And a revision is one score: whichever answer a page
                    // kept, it is the same.)
                    let text = m.get("score").map(|x| format!("{:?}", x)).unwrap();
                    if let Some(was) = said.insert(id.1 as u64, text.clone()) {
                        assert!(was == text, "{} to {}, tick {}: two scores are revision {}", from, to, i, id.1);
                    }
                    if clock.map_or(true, |k| k == id) {
                        if let Err(e) = warp_fits(&score) {
                            panic!("{} to {}, tick {}, revision {}: {}", from, to, i, id.1, e);
                        }
                    }
                    last = Some(score);
                }
            }
        }
        let last = last.unwrap();
        check(&last);
        warp_fits(&last).unwrap();
        assert_eq!(clock.unwrap(), (last.get("s").unwrap().num(), last.get("rev").unwrap().num()), "the last clock is another revision's than the last score");
        assert!(!last.get("warp").unwrap().arr().is_empty(), "{} to {}: the dials of time are up and the score has no map", from, to);
        assert!(!last.get("gestures").unwrap().arr().is_empty(), "{} to {}: the score has no script", from, to);
    }
}

/// The score's drums are the drums as played: over whole tracks, bar by
/// bar, as many kicks as the sequencer sends (`perf`), where the score's
/// own words for a bar say the kick plays. (Ghost notes and the 808 in a
/// kick's place are not the score's: both dials are down here.)
#[test]
fn the_drums_of_the_score_are_the_drums_played() {
    use spacedub_core::events::voice;
    let (mut differ_from_written, mut bars_seen) = (0, 0);
    for preset in ["dub plate", "dubstep", "techno", "hip hop", "ragga jungle", "halftime", "grime", "ambient dub"] {
        let mut c = controller(preset, &[("x_ghosts", 0.0), ("x_808", 0.0), ("x_bass_alt", 0.0)]);
        let text = c.viz_score_at_clock();
        let score = parse(&text);
        let r = c.seq.riddim.clone().unwrap();
        let notes = c.perf(0, r.bars);
        // (`perf` leaves the riddim and its map of time in hand.)
        let t0 = c.time_of(0.0);
        let edge: Vec<f64> = (0..=r.bars).map(|b| c.time_of((b * 16) as f64) - t0).collect();
        let mut played = vec![0usize; r.bars as usize];
        // (And where in its bar each fell, in steps: a hit is on its step
        // or a little after it, by the swing and the lag.)
        let mut played_at: Vec<Vec<f64>> = vec![Vec::new(); r.bars as usize];
        for (v, when, _) in notes.iter() {
            if *v == voice::KICK {
                let b = edge.iter().rposition(|e| *e <= *when + 0.02).unwrap_or(0).min(r.bars as usize - 1);
                played[b] += 1;
                played_at[b].push(c.step_at(*when + t0) - (b as f64 * 16.0));
            }
        }
        let drums = score.get("drums").unwrap();
        let (at, kinds) = (drums.get("at").unwrap().arr(), drums.get("bars").unwrap().arr());
        assert_eq!(at.len(), r.bars as usize, "{}: a place for every bar", preset);
        let written = score.get("pat").unwrap().get("kick").unwrap().arr();
        let gaps: Vec<(f64, f64)> = score.get("builds").unwrap().arr().iter().map(|g| (g.get("to").unwrap().num() - g.get("gap").unwrap().num(), g.get("to").unwrap().num())).collect();
        let mut bad = Vec::new();
        let mut late: Vec<(usize, f64, f64)> = Vec::new();
        for b in 0..r.bars as usize {
            // (The breath before a drop is the builds', and the score has
            // it there: `gap` steps of nothing before `to`.)
            let hushed = |st: f64| gaps.iter().any(|(from, to)| (b as f64 * 16.0) + st >= *from && (b as f64 * 16.0) + st < *to);
            let steps: Vec<f64> = kinds[at[b].num() as usize].arr()[0].arr().iter().map(|e| e.arr()[0].num()).filter(|st| !hushed(*st)).collect();
            let kick = steps.len();
            let off = r.block_at(b as i64).is_some_and(|k| k.off.iter().any(|o| *o == "kick"));
            if !off && kick != played[b] {
                bad.push((b, kick, played[b]));
            }
            if !off && kick == played[b] {
                let mut heard = played_at[b].clone();
                heard.sort_by(|x, y| x.partial_cmp(y).unwrap());
                for (st, h) in steps.iter().zip(heard.iter()) {
                    if h - st < -0.05 || h - st > 0.45 {
                        late.push((b, *st, (*h * 100.0).round() / 100.0));
                    }
                }
            }
            if !off {
                bars_seen += 1;
                if !written.is_empty() && written[b % written.len()].arr().len() != played[b] {
                    differ_from_written += 1;
                }
            }
        }
        assert!(bad.is_empty(), "{}: (bar, the score's kicks, the kicks played) {:?}", preset, &bad[..bad.len().min(12)]);
        assert!(late.is_empty(), "{}: (bar, the score's step, where it was played) {:?}", preset, &late[..late.len().min(12)]);
    }
    // (And the test is of something: the kick as written is not the kick
    // played in a good share of these bars.)
    assert!(differ_from_written * 10 > bars_seen, "only {} of {} bars differ from the written kick", differ_from_written, bars_seen);
}
