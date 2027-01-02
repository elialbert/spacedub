//! "Totally random": every dial dealt afresh into the preset "random".
//! What is held here: a deal is a preset like any other, the dials that
//! make a mix a mix stay where the saved tuning has them, no two deals are
//! the same, and whatever is dealt, the limits hold.

use spacedub_core::analysis::{db, peak, rms};
use spacedub_core::machine::Machine;
use spacedub_core::safety::*;

fn repo(seed: u64) -> Machine {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut cfg = crate::kept(&root, 48000.0, -21600.0).with("feel_gap", 1.0);
    cfg.preset_name = Some("e1".into());
    cfg.seed = seed;
    Machine::new(cfg, 1798315200.0)
}

#[test]
fn a_deal_is_a_preset_and_keeps_the_mix() {
    let mut m = repo(3);
    assert!(!m.c.presets.contains_key("random"), "the repo holds no deal");
    m.cmd("preset_random");
    assert_eq!((m.c.preset_name.as_str(), m.c.preset_dirty), ("random", false));
    let first = m.c.presets["random"].clone();
    let home = m.c.desk_yaml.clone();
    let (mut kept, mut thrown, mut shut) = (0, 0, 0);
    for p in m.c.desk.params.iter().filter(|p| p.save) {
        let v = first[&p.key];
        assert!(v >= p.lo - 1e-9 && v <= p.hi + 1e-9, "{} is {}", p.key, v);
        let base = home.get(&p.key).copied().unwrap_or(p.def).clamp(p.lo, p.hi);
        let stays = ["band_trim", "tape_trim", "cond_auto", "band_hand", "mic_on", "news_on", "lean_on", "glue_on", "glue_thresh", "bass.hpf", "kick.hpf", "news.fader", "mic.fader", "room.fader", "tdrums.fader", "echo.send_echo"];
        if stays.contains(&p.key.as_str()) {
            assert!((v - base).abs() < 2e-4, "{} moved from {} to {}", p.key, base, v);
            kept += 1;
        } else if (v - base).abs() > 2e-4 {
            thrown += 1;
        }
        if p.key.ends_with(".fader") {
            assert!(v >= base - 6.001 && v <= base + 4.001, "{} is {} from {}", p.key, v, base);
        }
        if p.key.starts_with("x_") && v == 0.0 {
            shut += 1;
        }
    }
    println!("first deal: {thrown} dials moved, {kept} checked as kept, {shut} experiments shut");
    assert!(kept == 16 && thrown > 120 && shut > 15);
    // Pressed again: another deal in the same preset, and it is loaded.
    m.cmd("preset_random");
    let second = m.c.presets["random"].clone();
    let differ = first.iter().filter(|(k, v)| (second[*k] - **v).abs() > 1e-6).count();
    println!("second deal: {differ} dials differ from the first");
    assert!(differ > 100 && m.c.preset_name == "random" && !m.c.preset_dirty);
    assert!((m.c.desk.get("feel_deep") - second["feel_deep"]).abs() < 1e-6);
    // A dial moved by hand makes it a preset with changes, as any other.
    m.p("feel_deep", if second["feel_deep"] > 0.5 { 0.1 } else { 0.9 });
    assert!(m.c.preset_dirty);
}

#[test]
#[ignore = "extended"]
fn whatever_is_dealt_the_limits_hold() {
    let seeds: Vec<u64> = (1..=8).collect();
    let peaks = crate::par(&seeds, |&seed| {
        let mut m = repo(seed);
        m.cmd("preset_random");
        m.cmd("show\tstart");
        m.pump();
        m.skip(12.0);
        let (l, r) = m.capture(18.0);
        assert!(l.iter().chain(r.iter()).all(|x| x.is_finite()), "deal {seed}");
        let (pl, pr) = m.e.phone_tail(l.len());
        let pk = db(peak(&l).max(peak(&r)));
        let ph = db(peak(&pl).max(peak(&pr)));
        let level = db(rms(&pl).max(rms(&pr)));
        println!("deal {seed:2}: out peak {pk:6.2} dBFS, phone peak {ph:6.2}, phone rms {level:6.1}, tempo {:.0}", m.c.desk.get("tape_bpm"));
        assert!(level > -60.0, "deal {seed} is silent");
        (pk, ph)
    });
    let worst = peaks.iter().fold((f64::MIN, f64::MIN), |w, p| (w.0.max(p.0), w.1.max(p.1)));
    println!("worst: out {:.2} dBFS, phone {:.2}", worst.0, worst.1);
    assert!(worst.0 <= LIM_DB + 0.05 && worst.1 <= LIM_DB + 0.05);
}
