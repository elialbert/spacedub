//! Swapping presets while the band plays. Ten seconds after a swap the
//! desk must be where it would be had the machine started on that preset:
//! nothing the conductor was doing for the old riddim may be left behind.
//!
//! (Found on a phone, 2026-12-27: steps of the old riddim were already on
//! their way when the new one took over, and a conductor's move among them
//! landed after the new riddim's first. The conductor then believed a
//! control was at rest that a gesture had left open: the sweep, a freeze.)

use spacedub_core::controller::Controller;

const SR: f64 = 48000.0;
const U0: f64 = 1798315200.0;

struct Sim {
    c: Controller,
    frame: f64,
    at: f64,
}
impl Sim {
    fn new(preset: &str, at: f64) -> Sim {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut cfg = crate::kept(&root, SR, -21600.0).with("feel_gap", 1.0);
        cfg.preset_name = Some(preset.into());
        let mut c = Controller::new(cfg);
        c.begin(0.0, U0 + at, 0.0);
        Sim { c, frame: 0.0, at }
    }
    /// Ticks as the worklet sends them: every 1024 frames.
    fn run(&mut self, seconds: f64) {
        let n = (seconds * SR / 1024.0).round() as usize;
        for _ in 0..n {
            self.frame += 1024.0;
            let t = self.frame / SR;
            self.c.tick(self.frame, U0 + self.at + t, t);
            self.c.take_events();
            self.c.msgs.clear();
        }
    }
    fn cmd(&mut self, line: &str) {
        self.c.command(line);
        self.c.take_events();
        self.c.msgs.clear();
    }
}

fn names() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/presets");
    let mut v: Vec<String> = std::fs::read_dir(root).unwrap().filter_map(|e| e.ok()).filter_map(|e| e.file_name().to_str().and_then(|s| s.strip_suffix(".yaml")).map(String::from)).collect();
    // (Not "random": it is dealt by the page's button, kept out of the
    // repo, and the machine does not start with it: `Config::from_repo`.)
    v.retain(|n| n != "random");
    v.sort();
    v
}

#[test]
fn a_swap_leaves_the_desk_where_the_new_preset_has_it() {
    let names = names();
    // Every preset to and from four others, at moments all over the day.
    let pairs: Vec<(usize, usize)> = (0..names.len()).flat_map(|i| (0..names.len()).map(move |j| (i, j))).filter(|(i, j)| i != j && (i + 2 * j) % 7 == 0).collect();
    let swaps = pairs.len();
    let bad: Vec<String> = crate::par(&pairs, |&(i, j)| {
        let (a, b) = (&names[i], &names[j]);
        let mut bad: Vec<String> = vec![];
        {
            let at = ((i * 31 + j * 17) % 97) as f64 * 877.0;
            let pre = 2.0 + ((i * 7 + j * 3) % 60) as f64 * 0.1;
            let mut s = Sim::new(a, at);
            s.cmd("show\tstart");
            s.run(pre);
            s.cmd(&format!("preset_load\t{}", b));
            s.run(10.0);
            let mut d = Sim::new(b, at);
            d.cmd("show\tstart");
            // (In the same two runs as the other: one run of the sum can
            // round to a tick more or less, and a dial in the middle of a
            // sweep is then caught 21 ms apart.)
            d.run(pre);
            d.run(10.0);
            for (k, p) in s.c.desk.params.iter().enumerate() {
                let (x, y) = (s.c.desk.values[k], d.c.desk.values[k]);
                if (x - y).abs() > 1e-6 {
                    bad.push(format!("{} -> {} at {} after {:.1} s: {} is {} and should be {}", a, b, at, pre, p.key, x, y));
                }
            }
        }
        bad
    })
    .into_iter()
    .flatten()
    .collect();
    println!("{} swaps", swaps);
    for b in bad.iter().take(40) {
        println!("{}", b);
    }
    assert!(bad.is_empty(), "{} controls left behind", bad.len());
}

/// A dial of time moved under a riddim in play, and put back: half a
/// minute on, the desk must be where it is on a machine whose dial never
/// moved. (The map from a step to its time changes under the band; the
/// conductor's moves on their way were timed by the old map, and landing
/// after the next step's they left a throw open or a strip cut. `tick`
/// in `engine/seq.scd`, 2026-12-29.)
#[test]
fn a_dial_of_time_moved_and_put_back_leaves_nothing_behind() {
    let cases: Vec<(&str, i32, &str, f64)> = ["piano house", "dub plate", "liquid", "jungle dub"]
        .into_iter()
        .flat_map(|preset| (0..24).flat_map(move |i| [("x_lift", 1.0), ("x_lift", 0.0), ("x_rit", 1.0), ("cond_density", 0.35)].into_iter().map(move |(key, to)| (preset, i, key, to))))
        .collect();
    let runs = cases.len();
    let bad: Vec<String> = crate::par(&cases, |&(preset, i, key, to)| {
        let mut bad: Vec<String> = vec![];
        {
            let at = (i * 3571) as f64 + 40.0;
            let pre = 3.0 + (i % 11) as f64 * 0.37;
            {
                let mut s = Sim::new(preset, at);
                let k = s.c.desk.params.iter().position(|p| p.key == key).unwrap();
                s.cmd("show\tstart");
                s.run(pre);
                let was = s.c.desk.values[k];
                s.cmd(&format!("p\t{}\t{}", key, to));
                s.run(0.7);
                s.cmd(&format!("p\t{}\t{}", key, was));
                s.run(30.0);
                let mut d = Sim::new(preset, at);
                d.cmd("show\tstart");
                d.run(pre);
                d.run(0.7);
                d.run(30.0);
                for (k, p) in s.c.desk.params.iter().enumerate() {
                    let (x, y) = (s.c.desk.values[k], d.c.desk.values[k]);
                    if (x - y).abs() > 1e-6 {
                        bad.push(format!("{} at {} after {:.1} s, {} to {} and back: {} is {} and should be {}", preset, at, pre, key, to, p.key, x, y));
                    }
                }
            }
        }
        bad
    })
    .into_iter()
    .flatten()
    .collect();
    println!("{} runs", runs);
    for b in bad.iter().take(40) {
        println!("{}", b);
    }
    assert!(bad.is_empty(), "{} controls left behind", bad.len());
}

/// A preset loaded, and the machine started again later with the preset's
/// file changed (a push): it plays the file as it is now, with only what
/// the hand moved since the load over it. (Every dial of a loaded preset
/// used to be remembered as the hand's, and came back over the new file.)
#[test]
fn a_preset_changed_since_it_was_loaded_is_heard_at_the_next_start() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut c = Controller::new(crate::kept(&root, 48000.0, -21600.0));
    c.preset_load("techno");
    assert!(c.last.is_empty(), "a load left {} dials as the hand's", c.last.len());
    c.p("echo.wow", 0.31);
    assert_eq!(c.last.len(), 1);
    // The next start: the same preset's file with two dials changed.
    let mut cfg = crate::kept(&root, 48000.0, -21600.0);
    cfg.preset_name = Some("techno".into());
    cfg.last = c.last.clone();
    let t = cfg.presets.get_mut("techno").unwrap();
    t.insert("x_crash_bell".into(), 0.6);
    t.insert("echo.wow".into(), 0.9);
    let c2 = Controller::new(cfg);
    let at = |k: &str| c2.desk.values[c2.desk.index[k]];
    assert_eq!(at("x_crash_bell"), 0.6, "the changed file is not what plays");
    assert_eq!(at("echo.wow"), 0.31, "what the hand moved after the load is kept");
}

/// Stop in the second act of a plot twist, where the conductor has raised
/// the chopped space and the ping-pong, both of them dials that lean from
/// track to track: each is back where the preset has it. (The lean let go
/// first and the conductor then gave back the track's own place, which
/// was the hand's from then on and drifted further at every Stop.)
#[test]
fn stop_in_a_plot_twist_leaves_the_borrowed_dials_at_the_presets() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut cfg = crate::kept(&root, 48000.0, -21600.0);
    cfg.preset_name = Some("techno".into());
    let mut c = Controller::new(cfg);
    let u0 = 1798322400.0;
    c.begin(0.0, u0, 0.0);
    let mut frame = 0.0;
    let mut run = |c: &mut Controller, seconds: f64| {
        for _ in 0..(seconds * 48000.0 / 1024.0) as usize {
            frame += 1024.0;
            c.tick(frame, u0 + frame / 48000.0, frame / 48000.0);
            c.take_events();
            c.msgs.clear();
        }
    };
    let keys = ["x_space_chop", "echo.pingpong", "x_resonator"];
    let at = |c: &Controller, k: &str| c.desk.values[c.desk.id(k)];
    let rest: Vec<f64> = keys.iter().map(|k| at(&c, k)).collect();
    for _ in 0..2 {
        c.command("show\tstart");
        run(&mut c, 1.0);
        c.goto_bar(60.0);
        run(&mut c, 6.0);
        c.command("show\tstop");
        run(&mut c, 2.0);
        for (k, r) in keys.iter().zip(&rest) {
            assert!((at(&c, k) - r).abs() < 1e-6, "{} is {} after Stop, and the preset has {}", k, at(&c, k), r);
        }
    }
}
