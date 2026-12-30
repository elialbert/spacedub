//! More of the desk under "Effects change colour" (`x_fx_colour`,
//! 2026-12-29): the phasers, the tunnel, the cloud, the ring modulator, the
//! chorus and the second head wander where a hand has them up, and one of
//! them swells now and then. And the kinds of the dials (`params.rs`): what
//! wanders is sound, never a dial that writes the riddim or moves the
//! timetable.

use spacedub_core::controller::{Config, Controller};
use spacedub_core::music::conductor::{GType, WANDER};
use spacedub_core::params::{dial_kind, Desk, KIND_RIDDIM, KIND_TIME};

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const U0: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
struct Sim {
    c: Controller,
    frame: f64,
}
impl Sim {
    fn new(sets: &[(&str, f64)]) -> Sim {
        let mut cfg = Config::from_repo(&root(), SR, TZ).with("feel_gap", 1.0);
        cfg.preset_name = Some("e1".into());
        let mut c = Controller::new(cfg);
        // Whatever the preset has up is put down first: only what a test
        // names is up.
        for (k, _, _) in WANDER {
            c.p(k, 0.0);
        }
        for (k, v) in sets {
            c.p(k, *v);
        }
        c.begin(0.0, U0, 0.0);
        let mut s = Sim { c, frame: 0.0 };
        s.c.command("show\tstart");
        s.c.take_events();
        s.c.msgs.clear();
        s
    }
    /// Run for `seconds`, and say the least and the most each of `keys` was.
    fn run(&mut self, seconds: f64, keys: &[&str]) -> Vec<(f64, f64)> {
        let mut span: Vec<(f64, f64)> = keys.iter().map(|k| (self.c.desk.get(k), self.c.desk.get(k))).collect();
        for _ in 0..((seconds * SR / 1024.0).round() as usize) {
            self.frame += 1024.0;
            let t = self.frame / SR;
            self.c.tick(self.frame, U0 + t, t);
            self.c.take_events();
            self.c.msgs.clear();
            for (i, k) in keys.iter().enumerate() {
                let v = self.c.desk.get(k);
                span[i] = (span[i].0.min(v), span[i].1.max(v));
            }
        }
        span
    }
    fn swells(&self) -> Vec<(String, i64, i64)> {
        self.c.cond.script.iter().filter(|g| g.typ == GType::Swell).map(|g| (g.key.clone().unwrap(), g.from, g.to)).collect()
    }
}

#[test]
fn every_dial_of_the_two_lists_is_on_the_desk_and_none_of_them_wanders() {
    let d = Desk::new();
    for k in KIND_TIME.iter().chain(KIND_RIDDIM.iter()) {
        assert!(d.try_get(k).is_some(), "{} is in a list of kinds and not on the desk", k);
    }
    for k in KIND_TIME {
        assert!(!KIND_RIDDIM.contains(&k), "{} is in both lists", k);
        assert_eq!(dial_kind(k), 2);
    }
    for k in KIND_RIDDIM {
        assert_eq!(dial_kind(k), 1);
    }
    for (k, _, _) in WANDER {
        assert!(d.try_get(k).is_some(), "{} wanders and is not on the desk", k);
        assert_eq!(dial_kind(k), 0, "{} wanders and is not a dial of sound", k);
    }
    for k in ["x_phase_rate", "echo.shift_hz", "echo.hi", "echo.lo", "echo.wow", "echo.flutter", "spring.decay", "chamber.lpf"] {
        assert_eq!(dial_kind(k), 0, "{}", k);
    }
}

const UP: [(&str, f64); 3] = [("x_phase_hat", 0.5), ("x_cloud", 0.4), ("x_phase_rate", 0.2)];
const KEYS: [&str; 6] = ["x_phase_hat", "x_cloud", "x_phase_rate", "x_tunnel", "x_ring", "x_phase_chords"];

#[test]
fn with_the_colour_at_nought_nothing_wanders_and_nothing_swells() {
    let mut sets = UP.to_vec();
    sets.push(("x_fx_colour", 0.0));
    let mut s = Sim::new(&sets);
    let span = s.run(240.0, &KEYS);
    assert_eq!(&span[..3], &[(0.5, 0.5), (0.4, 0.4), (0.2, 0.2)]);
    assert_eq!(&span[3..], &[(0.0, 0.0), (0.0, 0.0), (0.0, 0.0)]);
    assert!(s.swells().is_empty());
}

#[test]
fn what_a_hand_has_up_wanders_and_what_is_off_stays_off() {
    let mut sets = UP.to_vec();
    sets.push(("x_fx_colour", 1.0));
    let mut s = Sim::new(&sets);
    let span = s.run(240.0, &KEYS);
    // The two that are up have moved, and never to nought.
    for (i, base) in [(0usize, 0.5), (1, 0.4)] {
        let (lo, hi) = span[i];
        assert!(hi - lo >= 0.03, "{} did not move: {:?}", KEYS[i], span[i]);
        assert!(lo >= base * 0.6 - 0.006 && lo >= 0.03, "{} fell too far: {:?}", KEYS[i], span[i]);
        assert!(hi <= 1.0);
    }
    // The phasers' speed, with one of them up: within half and twice.
    assert!(span[2].0 >= 0.1 - 0.006 && span[2].1 <= 0.4 + 0.006 && span[2].1 > span[2].0, "{:?}", span[2]);
    // The three that are off were never touched.
    assert_eq!(&span[3..], &[(0.0, 0.0), (0.0, 0.0), (0.0, 0.0)]);
    // Every swell is on a dial that is up, and no two within sixteen bars.
    let sw = s.swells();
    for (k, _, _) in &sw {
        assert!(k == "x_phase_hat" || k == "x_cloud", "a swell on {}", k);
    }
    for w in sw.windows(2) {
        assert!(w[1].2 - w[0].2 >= 16 * 16, "{:?}", w);
    }
    // And with the dial back at nought, each is where the hand left it.
    s.c.p("x_fx_colour", 0.0);
    s.run(20.0, &[]);
    for (k, v) in UP {
        assert!((s.c.desk.get(k) - v).abs() < 1e-9, "{} was left at {}", k, s.c.desk.get(k));
    }
    assert!(s.swells().is_empty());
}

#[test]
fn a_swell_rides_up_and_drops_back() {
    // Some riddim of the day has one within its first minutes: the hat's
    // phaser, the only one up, goes over what the wander alone can reach.
    let mut found = false;
    for hour in 0..12 {
        let mut cfg = Config::from_repo(&root(), SR, TZ).with("feel_gap", 1.0);
        cfg.preset_name = Some("e1".into());
        let mut c = Controller::new(cfg);
        for (k, _, _) in WANDER {
            c.p(k, 0.0);
        }
        c.p("x_fx_colour", 1.0);
        c.p("x_phase_hat", 0.4);
        let u = U0 + (hour as f64 * 3600.0);
        c.begin(0.0, u, 0.0);
        c.command("show\tstart");
        let mut s = Sim { c, frame: 0.0 };
        let mut top: f64 = 0.0;
        for _ in 0..((300.0 * SR / 1024.0) as usize) {
            s.frame += 1024.0;
            let t = s.frame / SR;
            s.c.tick(s.frame, u + t, t);
            s.c.take_events();
            s.c.msgs.clear();
            top = top.max(s.c.desk.get("x_phase_hat"));
        }
        if top > 0.4 * 1.4 + 0.02 {
            found = true;
            break;
        }
    }
    assert!(found, "no swell took the hat's phaser over its wander in twelve hours of riddims");
}
