//! Swapping presets while the band plays. Ten seconds after a swap the
//! desk must be where it would be had the machine started on that preset:
//! nothing the conductor was doing for the old riddim may be left behind.
//!
//! (Found on a phone, 2026-12-27: steps of the old riddim were already on
//! their way when the new one took over, and a conductor's move among them
//! landed after the new riddim's first. The conductor then believed a
//! control was at rest that a gesture had left open: the sweep, a freeze.)

use spacedub_core::controller::{Config, Controller};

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
        let mut cfg = Config::from_repo(&root, SR, -21600.0).with("feel_gap", 1.0);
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
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../config/presets");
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
    let mut bad: Vec<String> = vec![];
    let mut swaps = 0;
    for (i, a) in names.iter().enumerate() {
        for (j, b) in names.iter().enumerate() {
            // Every preset to and from four others, at moments all over the day.
            if i == j || (i + 2 * j) % 7 != 0 {
                continue;
            }
            swaps += 1;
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
    }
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
    let mut bad: Vec<String> = vec![];
    let mut runs = 0;
    for preset in ["piano house", "dub plate", "liquid", "jungle dub"] {
        for i in 0..24 {
            let at = (i * 3571) as f64 + 40.0;
            let pre = 3.0 + (i % 11) as f64 * 0.37;
            for (key, to) in [("x_lift", 1.0), ("x_lift", 0.0), ("x_rit", 1.0), ("cond_density", 0.35)] {
                runs += 1;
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
    }
    println!("{} runs", runs);
    for b in bad.iter().take(40) {
        println!("{}", b);
    }
    assert!(bad.is_empty(), "{} controls left behind", bad.len());
}
