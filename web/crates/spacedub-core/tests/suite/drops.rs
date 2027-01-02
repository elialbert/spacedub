//! Builds and drops ("Builds and drops" in `spec.md`), measured. Nobody can
//! hear a test, so each of the six dials is held to a number: where the
//! breakdowns fall, what leaves and what stays, how the roll doubles, how
//! quiet the breath is, how the band lands. That they do nothing at 0 is
//! `parity.rs`'s job (every older fixture there was posted with them at
//! 0), and that the two engines play the same builds is its job too
//! (dumps 13 to 15, passages 13 to 15).

use spacedub_core::analysis::{band_rms, db, peak, rms};
use spacedub_core::controller::Controller;
use spacedub_core::events::{np, voice, NoteArgs, BAND, FX};
use spacedub_core::machine::Machine;
use spacedub_core::music::conductor::{life_end, GType, Gesture};

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const U0: f64 = 1798315200.0;
/// The Story dials (`tests/story.rs` is theirs): at rest here, so that each
/// build is measured as the build dials alone make it.
const STORY_DIALS: [&str; 8] = ["x_once", "x_switch", "x_drop_trip", "x_intro", "x_arc", "x_saved", "x_outro", "x_motif"];
const BUILD_DIALS: [&str; 6] = ["x_breakdown", "x_snare_build", "x_build_filter", "x_pitch_riser", "x_drop_gap", "x_drop_impact"];

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn controller(preset: &str, unix: f64, sets: &[(&str, f64)]) -> Controller {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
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
fn machine(preset: &str, sets: &[(&str, f64)]) -> Machine {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
    cfg.preset_name = Some(preset.into());
    let mut m = Machine::new(cfg, U0);
    for k in STORY_DIALS {
        m.p(k, 0.0);
    }
    for (k, v) in sets {
        m.p(k, *v);
    }
    m
}
fn mono(x: &(Vec<f32>, Vec<f32>)) -> Vec<f32> {
    x.0.iter().zip(x.1.iter()).map(|(a, b)| (a + b) * 0.5).collect()
}
/// A stretch of a capture, in seconds.
fn cut(x: &[f32], from: f64, to: f64) -> &[f32] {
    &x[((from * SR) as usize).min(x.len())..((to * SR) as usize).min(x.len())]
}
fn band(x: &[f32], lo: f64, hi: f64) -> f64 {
    db(band_rms(x, SR, &[(lo, hi)])[0])
}
/// The breakdowns of a script: (from, to, where the build begins).
fn breakdowns(sc: &[Gesture]) -> Vec<(i64, i64, i64)> {
    sc.iter().filter(|g| g.typ == GType::Breakdown).map(|g| (g.from, g.to, g.build_from.unwrap())).collect()
}

/// With the six dials at rest nothing of this exists: no breakdown and no
/// peak in any script of the day, and no step of the riddim in play is in
/// a build.
#[test]
fn at_rest_there_is_no_build() {
    for preset in ["e1", "pressure", "techno", "tech house"] {
        let zero: Vec<(&str, f64)> = BUILD_DIALS.iter().map(|k| (*k, 0.0)).collect();
        let mut c = controller(preset, U0, &zero);
        for e in c.day_list(U0).iter().take(40) {
            let sc = c.make_script(&e.riddim, e.start);
            assert!(sc.iter().all(|g| g.typ != GType::Breakdown && g.typ != GType::Peak), "{}: a breakdown with the dial at 0", preset);
        }
        c.perf(0, 1);
        let r = c.seq.riddim.clone().unwrap();
        for n in 0..(r.bars * 16) {
            assert!(!c.build_info(&r, n).active, "{}: step {} is in a build with every dial at 0", preset, n);
        }
    }
}

/// Where the breakdowns fall: the band is back on a sixteen-bar line, a
/// breakdown is 4 to 16 bars and never in the riddim's first eight, a peak
/// follows it, there is groove between two of them, and from four bars
/// before one to the end of its peak the script has no dub drop, strike,
/// sweep, runaway, brake, freeze, catch, smear or receding. From 40% up a
/// riddim of 64 bars or more has one at least.
#[test]
fn breakdowns_land_on_sixteen_bar_lines_and_have_the_script_to_themselves() {
    let mut count = 0;
    for preset in ["tech house", "deep house", "piano house", "club 128", "e1", "techno"] {
        for x in [0.1, 0.3, 0.4, 0.55, 0.8, 1.0] {
            for unix in [U0, U0 + 7.0 * 3600.0] {
                let c = controller(preset, unix, &[("x_breakdown", x)]);
                for e in c.day_list(unix).iter().take(60) {
                    let r = &e.riddim;
                    let sc = c.make_script(r, e.start);
                    let life = life_end(r);
                    let bds = breakdowns(&sc);
                    let at = format!("{} at {} (x_breakdown {}), seed {}", preset, unix, x, r.seed);
                    if x >= 0.4 && (r.bars - r.airlock) >= 64 {
                        assert!(!bds.is_empty(), "{}: no breakdown", at);
                    }
                    let min_groove = (((48.0 - (32.0 * x)) / 16.0 + 0.5).floor() as i64).max(1) * 256;
                    let mut last = 0;
                    for (from, to, build) in bds.iter().copied() {
                        count += 1;
                        let len = (to - from) / 16;
                        assert_eq!(to % 256, 0, "{}: a return at step {}", at, to);
                        assert!([4, 8, 12, 16].contains(&len) && from >= 128 && to + 256 <= life, "{}: a breakdown of {} bars from step {}", at, len, from);
                        assert!([64, 128].contains(&(to - build)) && build >= from, "{}: a build of {} steps", at, to - build);
                        // (The one a riddim is given when the odds gave it none
                        // goes where it goes.)
                        assert!(bds.len() == 1 || from - last >= min_groove, "{}: {} steps of groove before step {}", at, from - last, from);
                        last = to;
                        assert!(sc.iter().any(|g| g.typ == GType::Peak && g.from == to && g.to == to + 256), "{}: no peak after step {}", at, to);
                        for g in sc.iter() {
                            let theirs = matches!(g.typ, GType::Mute | GType::Strike | GType::Sweep | GType::Runaway | GType::Brake | GType::Freeze | GType::AuxCatch | GType::CatchCut | GType::Smear | GType::Recede);
                            assert!(!(theirs && g.from < to + 256 && g.to > from - 64), "{}: {} {} at {}-{} in the breakdown of {}-{}", at, g.typ.name(), g.name, g.from, g.to, from, to);
                        }
                    }
                }
            }
        }
    }
    println!("{} breakdowns looked at", count);
    assert!(count > 500);
}

/// Every note of some bars of the riddim at 14:00, as played.
fn notes(preset: &str, sets: &[(&str, f64)], bar: i64, bars: i64) -> (Vec<(u8, f64, NoteArgs)>, f64) {
    let mut c = controller(preset, U0, sets);
    let n = c.perf(bar, bars);
    (n, c.seq.step_dur * 16.0)
}
/// The first breakdown of the riddim at 14:00: (from, to, build), in bars.
fn first_breakdown(preset: &str, sets: &[(&str, f64)]) -> (i64, i64, i64) {
    let mut c = controller(preset, U0, sets);
    c.perf(0, 1);
    let r = c.seq.riddim.clone().unwrap();
    let b = breakdowns(&c.make_script(&r, c.seq.riddim_start))[0];
    (b.0 / 16, b.1 / 16, b.2 / 16)
}

/// The roll (`x_snare_build`): over an eight-bar build two bars each of
/// half notes, quarters and eighths, then sixteenths, with thirty-seconds
/// at the end from 45% of the dial up; each hit higher and louder than the
/// one before; and the written snare stands down while it plays.
#[test]
fn the_roll_doubles_and_climbs() {
    let sets = [("x_snare_build", 0.8), ("x_drop_gap", 0.0), ("x_ghosts", 0.0), ("x_stutter", 0.0), ("x_pocket", 0.0)];
    let (from, to, build) = first_breakdown("piano house", &[]);
    // (This riddim's second breakdown is the one with the eight-bar build.)
    let mut c = controller("piano house", U0, &sets);
    c.perf(0, 1);
    let r = c.seq.riddim.clone().unwrap();
    let all = breakdowns(&c.make_script(&r, c.seq.riddim_start));
    let (_, to8, build8) = all.iter().copied().find(|b| b.1 - b.2 == 128).unwrap_or((from * 16, to * 16, build * 16));
    let (to8, build8) = (to8 / 16, build8 / 16);
    let (n, bar_dur) = notes("piano house", &sets, build8, to8 - build8);
    let roll: Vec<&(u8, f64, NoteArgs)> = n.iter().filter(|x| x.0 == voice::SNARE).collect();
    assert!(roll.iter().all(|x| !x.2[np::PITCH].is_nan()), "a written snare hit under the roll");
    let per_bar: Vec<usize> = (0..(to8 - build8)).map(|b| roll.iter().filter(|x| ((x.1 + 0.001) / bar_dur).floor() as i64 == b).count()).collect();
    println!("the roll, hits a bar: {:?}", per_bar);
    if to8 - build8 == 8 {
        assert_eq!(&per_bar[..7], &[2, 2, 4, 4, 8, 8, 16]);
        assert!(per_bar[7] > 16, "no thirty-seconds at the end: {}", per_bar[7]);
    } else {
        assert_eq!(&per_bar[..3], &[4, 8, 16]);
        assert!(per_bar[3] > 16);
    }
    for w in roll.windows(2) {
        assert!(w[1].2[np::PITCH] >= w[0].2[np::PITCH] && w[1].1 >= w[0].1, "the roll's pitch fell");
    }
    let (first, last) = (roll.first().unwrap(), roll.last().unwrap());
    println!("the roll: pitch {:.2} to {:.2}, level {:.3} to {:.3}, noise decay {:.3} to {:.3}", first.2[np::PITCH], last.2[np::PITCH], first.2[np::AMP], last.2[np::AMP], first.2[np::DECAY], last.2[np::DECAY]);
    assert!(last.2[np::PITCH] > 1.5 && last.2[np::AMP] > first.2[np::AMP] * 2.5 && last.2[np::DECAY] < first.2[np::DECAY] * 0.5);
    // And the claps go with it, by as much as `x_clap` says.
    assert!(n.iter().filter(|x| x.0 == voice::CLAP && !x.2[np::PITCH].is_nan()).count() == roll.len());
    // Under 45% of the dial it ends in sixteenths.
    let (n, _) = notes("piano house", &[("x_snare_build", 0.3), ("x_drop_gap", 0.0)], to8 - 1, 1);
    assert_eq!(n.iter().filter(|x| x.0 == voice::SNARE && !x.2[np::PITCH].is_nan()).count(), 16);
}

/// Filter build (`x_build_filter`): through a breakdown the stab's cutoff
/// (and the piano's brightness) climbs from well under where it rests to
/// well over, and the sound of the chord strip gets brighter with it.
#[test]
fn the_chords_open_through_a_breakdown() {
    let (from, to, _) = first_breakdown("deep house", &[]);
    let quiet = [("x_build_filter", 1.0), ("x_drift", 0.0), ("x_drop_gap", 0.0)];
    let (n, bar_dur) = notes("deep house", &quiet, from, to - from);
    let cuts: Vec<f32> = n.iter().filter(|x| x.0 == voice::STAB).map(|x| x.2[np::CUTOFF]).collect();
    println!("the stab's cutoff through the breakdown: {:.0} to {:.0} Hz over {} chords", cuts[0], cuts[cuts.len() - 1], cuts.len());
    assert!(cuts.len() >= 6 && cuts.windows(2).all(|w| w[1] >= w[0]), "the cutoff does not climb: {:?}", cuts);
    assert!(cuts[0] < 1300.0 * 0.45 && cuts[cuts.len() - 1] > 1300.0 * 1.8);
    // At rest it is where it was.
    let (n, _) = notes("deep house", &[("x_build_filter", 0.0), ("x_drift", 0.0), ("x_drop_gap", 0.0)], from, to - from);
    assert!(n.iter().filter(|x| x.0 == voice::STAB).all(|x| (x.2[np::CUTOFF] - 1300.0).abs() < 0.01));
    // The chord strip alone, dry: its first two bars against its last two.
    let mut m = machine("deep house", &quiet);
    for s in BAND.iter().chain(FX.iter()) {
        m.p(&format!("{}.fader", s), if *s == "stab" { 0.0 } else { -60.0 });
    }
    m.c.goto_bar(from as f64);
    m.cmd("show\tstart");
    let x = mono(&m.capture((to - from) as f64 * bar_dur));
    let len = (to - from) as f64 * bar_dur;
    let tilt = |a: &[f32]| band(a, 1500.0, 8000.0) - band(a, 150.0, 700.0);
    let (a, b) = (tilt(cut(&x, 0.0, 2.0 * bar_dur)), tilt(cut(&x, len - 2.0 * bar_dur, len)));
    println!("the chord strip, 1.5 to 8 kHz against 150 to 700 Hz: {:.1} dB in the first two bars, {:.1} in the last two", a, b);
    assert!(b > a + 10.0);
}

/// A breakdown, a breath and a drop, in the sound of the whole mix (`tech
/// house`, the riddim at 14:00). The floor goes: the sub is 20 dB down in
/// the breakdown while the middle of the mix is still there. The breath
/// is quiet: its second half is 12 dB under the build before it, and that
/// is the dial's doing. And the band lands: the sub is back within 2 dB
/// of the groove before.
#[test]
fn the_floor_goes_the_breath_is_quiet_and_the_band_lands() {
    let (from, to, build) = first_breakdown("tech house", &[]);
    // (No sound alone in the breath: nothing for one to be.)
    let silent = [("x_drop_gap", 1.0), ("x_vox", 0.0), ("x_clap", 0.0), ("x_house_chords", 0.0), ("x_piano", 0.0), ("x_mc", 0.0), ("x_mic_more", 0.0)];
    let run = |sets: &[(&str, f64)]| -> (Vec<f32>, f64, i64) {
        let mut m = machine("tech house", sets);
        m.c.goto_bar((from - 4) as f64);
        m.cmd("show\tstart");
        let bar = 240.0 / m.c.seq.riddim.clone().unwrap().bpm;
        let x = mono(&m.capture((to - from + 8) as f64 * bar));
        let r = m.c.seq.riddim.clone().unwrap();
        let gap = m.c.build_info(&r, to * 16 - 1).gap_steps;
        (x, bar, gap)
    };
    let (x, bar, gap) = run(&silent);
    // (Everything sounds a twentieth of a second after its step.)
    let t = |b: i64| (b - (from - 4)) as f64 * bar + 0.05;
    let groove = cut(&x, t(from - 3), t(from));
    let broken = cut(&x, t(from) + 0.3, t(build));
    let (s0, s1) = (band(groove, 35.0, 100.0), band(broken, 35.0, 100.0));
    let (m0, m1) = (band(groove, 250.0, 4000.0), band(broken, 250.0, 4000.0));
    println!("35 to 100 Hz: {:.1} dB in the groove, {:.1} in the breakdown; 250 Hz to 4 kHz: {:.1} and {:.1}", s0, s1, m0, m1);
    assert!(s1 < s0 - 20.0, "the floor did not go");
    assert!(m1 > m0 - 25.0 && m1 > -60.0, "nothing is left in the breakdown");
    assert!(gap == 4 || gap == 8);
    let step = bar / 16.0;
    let build_bar = cut(&x, t(to - 1), t(to - 1) + (16 - gap) as f64 * step);
    let breath = cut(&x, t(to) - (gap as f64 * step * 0.5), t(to) - 0.012);
    println!("the breath ({} steps): the build before it {:.1} dB, its second half {:.1}", gap, db(rms(build_bar)), db(rms(breath)));
    assert!(db(rms(breath)) < db(rms(build_bar)) - 12.0, "the breath is not quiet");
    let landed = cut(&x, t(to), t(to + 3));
    let s2 = band(landed, 35.0, 100.0);
    println!("35 to 100 Hz in the three bars after the drop: {:.1} dB", s2);
    assert!((s2 - s0).abs() < 2.0, "the band did not land: {:.1} against {:.1}", s2, s0);
    // With the dial at 0 there is no breath there.
    let mut none = silent;
    none[0].1 = 0.0;
    let (y, _, gap0) = run(&none);
    assert_eq!(gap0, 0);
    let there = cut(&y, t(to) - (gap as f64 * step * 0.5), t(to) - 0.012);
    println!("the same stretch with the dial at 0: {:.1} dB", db(rms(there)));
    assert!(db(rms(there)) > db(rms(breath)) + 12.0);
}

/// The peak after a drop: for sixteen bars nobody sits out (the plan would
/// have benched the hat or the stab in some of them), and the drop itself
/// has its crash and its heavier kick.
#[test]
fn nobody_sits_out_the_peak() {
    for preset in ["tech house", "piano house", "deep house"] {
        let (_, to, _) = first_breakdown(preset, &[]);
        let (n, bar_dur) = notes(preset, &[], to, 16);
        for two in 0..8 {
            let inside = |x: &&(u8, f64, NoteArgs)| ((x.1 + 0.001) / (bar_dur * 2.0)).floor() as i64 == two;
            let hats = n.iter().filter(inside).filter(|x| x.0 == voice::HAT).count();
            let chords = n.iter().filter(inside).filter(|x| x.0 == voice::STAB || x.0 == voice::PIANO).count();
            assert!(hats > 0 && chords > 0, "{}: bars {}-{} of the peak have {} hats and {} chords", preset, two * 2, two * 2 + 2, hats, chords);
        }
        let kick = n.iter().find(|x| x.0 == voice::KICK && x.1 < 0.01).expect("a kick on the drop");
        let crash = n.iter().find(|x| x.0 == voice::SWEEP && x.1 < 0.01 && x.2[np::FALL] > 0.5).expect("a crash on the drop");
        assert!(kick.2[np::IMPACT] > 0.0 && kick.2[np::DECAY] > 0.26 && kick.2[np::K_SWEEP] > 3.5 && crash.2[np::IMPACT] > 0.0);
        // No other kick has it.
        assert!(n.iter().filter(|x| x.0 == voice::KICK && !x.2[np::IMPACT].is_nan()).count() == 1);
    }
}

/// The riser leads into the drop and stops at the breath, and the pitched
/// one climbs from the riddim's root.
#[test]
fn the_riser_leads_into_the_drop_and_stops_at_the_breath() {
    for preset in ["tech house", "piano house"] {
        let (_, to, build) = first_breakdown(preset, &[]);
        let mut c = controller(preset, U0, &[]);
        let n = c.perf(build, to - build);
        let r = c.seq.riddim.clone().unwrap();
        let gap = c.build_info(&r, to * 16 - 1).gap_steps;
        let rise: Vec<&(u8, f64, NoteArgs)> = n.iter().filter(|x| x.0 == voice::SWEEP).collect();
        assert_eq!(rise.len(), 1, "{}: {} sweeps in the build", preset, rise.len());
        let p = &rise[0].2;
        let want = (((to - build) * 16 - gap) as f64 * c.seq.step_dur) as f32;
        assert!(rise[0].1 < 0.01 && (p[np::DUR] - want).abs() < 0.001, "{}: a riser of {} s where {} s lead to the breath", preset, p[np::DUR], want);
        assert!(p[np::PITCH_MIX] > 0.0 && p[np::NOISE_MIX] > 0.0 && (220.0..440.0).contains(&p[np::ROOT_HZ]));
        assert_eq!(p[np::OCTAVES], if to - build >= 8 { 2.0 } else { 1.0 });
    }
    // The pitched layer alone, heard: it is there, it climbs, and it has
    // nothing under 200 Hz.
    let (_, to, build) = first_breakdown("tech house", &[]);
    let mut m = machine("tech house", &[("x_riser", 0.0), ("x_pitch_riser", 1.0), ("x_drop_gap", 0.0)]);
    for s in BAND.iter().chain(FX.iter()) {
        m.p(&format!("{}.fader", s), if *s == "sigh" { 0.0 } else { -60.0 });
    }
    // (From a bar before: the riser begins on the build's first step.)
    m.c.goto_bar((build - 1) as f64);
    m.cmd("show\tstart");
    let bar = 240.0 / m.c.seq.riddim.clone().unwrap().bpm;
    m.skip(bar);
    let x = mono(&m.capture((to - build) as f64 * bar));
    let len = (to - build) as f64 * bar;
    let (early, late) = (cut(&x, len * 0.25, len * 0.5), cut(&x, len * 0.75, len));
    println!("the pitched riser: {:.1} dB in its second quarter, {:.1} in its last; under 200 Hz {:.1}", db(rms(early)), db(rms(late)), band(late, 20.0, 200.0));
    assert!(db(rms(late)) > -50.0 && db(rms(late)) > db(rms(early)) + 6.0);
    assert!(band(late, 20.0, 200.0) < db(rms(late)) - 30.0);
    let tilt = |a: &[f32]| band(a, 600.0, 8000.0) - band(a, 200.0, 600.0);
    assert!(tilt(late) > tilt(early) + 6.0, "the riser does not climb");
}

/// The desk as a page would see it, ticked as the worklet ticks it.
struct Sim {
    c: Controller,
    frame: f64,
}
impl Sim {
    fn new(preset: &str, sets: &[(&str, f64)]) -> Sim {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
        cfg.preset_name = Some(preset.into());
        let mut c = Controller::new(cfg);
        for k in STORY_DIALS {
            c.p(k, 0.0);
        }
        for (k, v) in sets {
            c.p(k, *v);
        }
        c.begin(0.0, U0, 0.0);
        Sim { c, frame: 0.0 }
    }
    fn run(&mut self, seconds: f64) {
        for _ in 0..((seconds * SR / 1024.0).round() as usize) {
            self.tick();
        }
    }
    fn tick(&mut self) {
        self.frame += 1024.0;
        let t = self.frame / SR;
        self.c.tick(self.frame, U0 + t, t);
        self.c.take_events();
        self.c.msgs.clear();
    }
    fn cmd(&mut self, line: &str) {
        self.c.command(line);
        self.c.take_events();
        self.c.msgs.clear();
    }
    /// Tick until `f` is true, for `seconds` at most.
    fn until(&mut self, seconds: f64, f: impl Fn(&Controller) -> bool) -> bool {
        for _ in 0..((seconds * SR / 1024.0).round() as usize) {
            if f(&self.c) {
                return true;
            }
            self.tick();
        }
        f(&self.c)
    }
    fn rides_home(&self) -> bool {
        BAND.iter().chain(FX.iter()).all(|s| self.c.get(&format!("{}.ride", s)) == 0.0)
    }
}

/// "Build & drop now" on a preset with every build dial at rest (`e1`):
/// from the next bar line the floor is cut, the mix's high-pass climbs,
/// the returns are pulled down for the breath, and on the drop everything
/// is back where it was. Nothing is left behind after the peak.
#[test]
fn a_build_asked_for_by_hand_comes_and_goes() {
    // (Without the effects' colour, which moves the chamber's filter by itself.)
    let mut s = Sim::new("e1", &[("x_fx_colour", 0.0), ("x_versions", 0.0)]);
    let rest = (s.c.get("snare.send_chamber"), s.c.get("melodica.send_chamber"), s.c.get("chamber.lpf"));
    s.c.goto_bar(43.0);
    s.cmd("show\tstart");
    s.run(1.0);
    s.cmd("p\tbuild_now\t1");
    assert_eq!(s.c.cond.manual_builds.len(), 1);
    assert!(s.c.cond.manual_builds[0].demo);
    // (A second press while it is going is not a second build.)
    s.cmd("p\tbuild_now\t1");
    assert_eq!(s.c.cond.manual_builds.len(), 1);
    let bar = 240.0 / s.c.seq.riddim.clone().unwrap().bpm;
    assert!(s.until(bar * 1.2, |c| FLOOR.iter().all(|v| c.get(&format!("{}.mute", v)) == 1.0)), "the floor was not cut");
    assert!(s.until(bar * 4.0, |c| c.get("bus_sweep") > 300.0), "the high-pass did not climb");
    assert!(s.c.get("snare.send_chamber") > rest.0 || s.c.get("chamber.lpf") > rest.2);
    assert!(s.until(bar * 2.0, |c| c.get("echo.ride") < -20.0 && c.get("chamber.ride") < -20.0 && c.get("spring.ride") < -20.0), "the returns were not pulled down");
    // In the breath every voice is cut and the high-pass is let go.
    assert!(BAND.iter().all(|v| s.c.get(&format!("{}.mute", v)) == 1.0));
    assert!(s.until(0.3, |c| c.get("bus_sweep") == 20.0));
    assert!(s.until(bar, |c| c.get("echo.ride") == 0.0 && BAND.iter().all(|v| c.get(&format!("{}.mute", v)) == 0.0)), "the band did not come back");
    s.run(0.5);
    assert!(s.rides_home());
    // Through the eight bars of the peak nothing of the band is cut, whatever the script had there.
    for _ in 0..6 {
        s.run(bar);
        assert!(BAND.iter().all(|v| s.c.get(&format!("{}.mute", v)) == 0.0), "a voice was cut in the peak after a build asked for by hand");
    }
    assert_eq!((s.c.get("snare.send_chamber"), s.c.get("melodica.send_chamber"), s.c.get("chamber.lpf")), rest, "something borrowed for the build was not put back");
    assert_eq!(s.c.get("bus_sweep"), 20.0);
    s.run(bar * 3.0);
    assert!(s.c.cond.manual_builds.is_empty(), "the build was not forgotten after its peak");
}
const FLOOR: [&str; 4] = ["kick", "bass", "growl", "mid"];

/// The button's drop is on a four-bar line, wherever in the four it is
/// pressed: the floor goes at the next bar line, and the build is the
/// last four bars before the first such line that leaves it room.
#[test]
fn a_build_asked_for_by_hand_drops_on_a_four_bar_line() {
    for (at, from, to) in [(40.0, 41, 48), (41.0, 42, 48), (42.0, 43, 48), (43.0, 44, 48)] {
        let mut s = Sim::new("e1", &[]);
        s.c.goto_bar(at);
        s.cmd("show\tstart");
        s.run(1.0);
        s.cmd("p\tbuild_now\t1");
        let m = &s.c.cond.manual_builds[0];
        assert_eq!((m.from, m.to), (from * 16, to * 16), "pressed in bar {}", at);
        let r = s.c.seq.riddim.clone().unwrap();
        assert!(!s.c.build_info(&r, (to - 5) * 16).in_build && s.c.build_info(&r, (to - 4) * 16).in_build, "the build is not the last four bars");
    }
}

/// Stopped, switched off, reset or swapped for another preset in the
/// middle of a breath, the returns are not left pulled down, and no build
/// asked for by hand is left waiting.
#[test]
fn nothing_sticks_when_a_build_is_cut_short() {
    for how in ["band\tstop", "p\tcond_auto\t0", "desk_reset", "preset_load\te1", "preset_load\tdeep house", "show\tstop"] {
        let mut s = Sim::new("tech house", &[("x_drop_gap", 1.0), ("x_build_filter", 1.0)]);
        s.c.goto_bar(43.0);
        s.cmd("show\tstart");
        s.run(1.0);
        s.cmd("p\tbuild_now\t1");
        let bar = 240.0 / s.c.seq.riddim.clone().unwrap().bpm;
        assert!(s.until(bar * 6.0, |c| c.get("echo.ride") < -40.0), "{}: no breath came", how);
        s.cmd(how);
        s.run(3.0);
        assert!(s.rides_home(), "{}: a ride was left down", how);
        assert!(s.c.cond.manual_builds.is_empty() || how == "p\tcond_auto\t0", "{}: a build was left waiting", how);
        // (Where the band plays on, the script may be in a build of its own.)
        if how.ends_with("stop") {
            assert_eq!(s.c.get("bus_sweep"), 20.0, "{}: the high-pass was left up", how);
        }
        if how.starts_with("preset_load") {
            // And the desk is where a machine started on that preset has it.
            let name = how.split('\t').nth(1).unwrap();
            let mut d = Sim::new(name, &[]);
            d.cmd("show\tstart");
            d.run(1.0);
            for k in ["snare.send_chamber", "melodica.send_chamber", "echo.ride", "chamber.ride", "spring.ride"] {
                assert_eq!(s.c.get(k), d.c.get(k), "{}: {} was left where the build had it", how, k);
            }
        }
    }
}

/// One dial alone on a dub preset: the breath before a dub drop's return
/// (`x_drop_gap` on `e1`) adds no breakdown and moves no note outside the
/// breath; it only takes the notes of the breath away.
#[test]
fn the_breath_alone_leaves_a_dub_riddim_as_it_was() {
    let mut a = controller("e1", U0, &[]);
    let mut b = controller("e1", U0, &[("x_drop_gap", 0.5)]);
    a.perf(0, 1);
    let r = a.seq.riddim.clone().unwrap();
    let sa = a.make_script(&r, a.seq.riddim_start);
    let sb = b.make_script(&r, a.seq.riddim_start);
    assert_eq!(sa.len(), sb.len());
    let life = life_end(&r);
    // The drops a build may lead out of.
    let targets: Vec<&Gesture> = sa.iter().filter(|g| g.typ == GType::Mute && ["bassdrop", "bassroom", "drumsonly"].contains(&g.name.as_str()) && g.to - g.from >= 64 && g.to < life).collect();
    let bars = (r.bars - r.airlock) as i64;
    let (na, nb) = (a.perf(0, bars), b.perf(0, bars));
    let step = a.seq.step_dur;
    let in_breath = |t: f64| targets.iter().any(|g| t >= (g.to - 4) as f64 * step - 0.001 && t < g.to as f64 * step - 0.001);
    let kept: Vec<&(u8, f64, NoteArgs)> = na.iter().filter(|x| !in_breath(x.1)).collect();
    println!("e1 with a breath of a beat: {} drops have one, {} notes of {} fall in them", targets.len(), na.len() - kept.len(), na.len());
    if !targets.is_empty() {
        assert!(kept.len() < na.len());
    }
    assert_eq!(kept.len(), nb.len(), "a note moved outside the breath");
    for (x, y) in kept.iter().zip(nb.iter()) {
        assert!(x.0 == y.0 && (x.1 - y.1).abs() < 1e-9 && x.2.iter().zip(y.2.iter()).all(|(p, q)| p == q || (p.is_nan() && q.is_nan())), "a note changed outside the breath");
    }
}

/// Peak in dBFS of a stereo capture.
#[allow(dead_code)]
fn peak_db(x: &(Vec<f32>, Vec<f32>)) -> f64 {
    db(peak(&x.0).max(peak(&x.1)))
}

/// The outside voices and a breakdown. No recording or spoken line falls
/// in the last two bars before a drop; and with "Headlines wait for a
/// drop" on, where there was a spoken line within 24 bars of a breakdown,
/// one is spoken in its first bar.
#[test]
fn the_voices_keep_clear_of_the_build_and_a_headline_waits_for_the_breakdown() {
    let (mut bds, mut moved) = (0, 0);
    for preset in ["tech house", "piano house", "techno", "forest psy"] {
        for news in [0.0, 1.0] {
            let sets = [("x_news_drops", news), ("x_mc", 0.6), ("x_mic_more", 0.6)];
            let c = controller(preset, U0, &sets);
            for e in c.day_list(U0).iter().take(80) {
                let sc = c.make_script(&e.riddim, e.start);
                for (from, to, _) in breakdowns(&sc) {
                    bds += 1;
                    for g in sc.iter().filter(|g| g.typ == GType::Mic || g.typ == GType::News) {
                        assert!(!(g.from < to && g.to > to - 32), "{}: a voice at {}-{} in the last two bars before the drop at {}", preset, g.from, g.to, to);
                    }
                    let inside = sc.iter().filter(|g| g.typ == GType::News && g.in_break && g.from == from + 8).count();
                    assert!(inside <= 1 && (news > 0.5 || inside == 0));
                    moved += inside;
                }
            }
        }
    }
    println!("{} breakdowns, {} with a spoken line moved into their first bar", bds, moved);
    assert!(moved * 4 > bds);
}

/// The bass on the drop. Eli's mark of 2026-12-28 (`tech house`, seed
/// 1422092481, "thin"): the house roll plays between the kicks, so the
/// first bass note after the drop at bar 48 was a short one a sixteenth
/// late. With Drop impact up the drop has a bass note on its downbeat,
/// two and a half steps long, heavier than any other in the bar, and the
/// first beat of the drop has more in the sub for it.
#[test]
fn the_drop_has_a_bass_note_on_its_downbeat() {
    let unix = 1798480478.0;
    let bass = |sets: &[(&str, f64)]| -> (Vec<(u8, f64, NoteArgs)>, f64) {
        let mut c = controller("tech house", unix, sets);
        let n = c.perf(48, 1);
        assert_eq!(c.seq.riddim.clone().unwrap().seed, 1422092481.0);
        (n.into_iter().filter(|x| x.0 == voice::BASS).collect(), c.seq.step_dur)
    };
    let (was, step) = bass(&[("x_drop_impact", 0.0)]);
    let (now, _) = bass(&[]);
    println!("the first bass note of the drop: at {:.3} s for {:.3} s at {:.3} with Drop impact at 0; at {:.3} s for {:.3} s at {:.3} with it at 80%", was[0].1, was[0].2[np::DUR], was[0].2[np::AMP], now[0].1, now[0].2[np::DUR], now[0].2[np::AMP]);
    assert!(was[0].1 > step * 0.9, "the phrase has a note on the downbeat after all");
    assert!(now[0].1 < 0.001 && now[0].2[np::DUR] as f64 > step * 2.0);
    assert!(now.iter().skip(1).all(|x| x.1 > step * 2.9 && x.2[np::AMP] < now[0].2[np::AMP]));
    // And in the sound: the first beat of the drop, 35 to 100 Hz.
    let beat = |sets: &[(&str, f64)]| -> f64 {
        let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0).with("x_wander", 0.0).with("x_wander_move", 0.0).with("x_some_clap", 0.0).with("x_some_shaker", 0.0).with("x_some_clave", 0.0); // (What is in the presets since 2026-12-31 and differs from track to track is held still: these tests are of the dials they name.)
        cfg.preset_name = Some("tech house".into());
        let mut m = Machine::new(cfg, unix);
        for k in STORY_DIALS {
            m.p(k, 0.0);
        }
        for (k, v) in sets {
            m.p(k, *v);
        }
        m.p("kick.fader", -60.0);
        m.c.goto_bar(47.0);
        m.cmd("show\tstart");
        let bar = step * 16.0;
        m.skip(bar + 0.05);
        band(&mono(&m.capture(bar / 4.0)), 35.0, 100.0)
    };
    let (a, b) = (beat(&[("x_drop_impact", 0.0)]), beat(&[]));
    println!("35 to 100 Hz in the first beat of the drop, the kick's fader down: {:.1} dB without, {:.1} with", a, b);
    assert!(b > a + 3.0);
}

// The dub hand on the builds (`x_dub_build`): the same builds as a dub
// engineer would play them. `dub plate` at 14:00 has a bass drop of eight
// bars that returns at bar 76.
const DUB: [(&str, f64); 4] = [("x_drop_gap", 0.5), ("x_drop_impact", 0.5), ("x_build_filter", 0.4), ("x_snare_build", 0.0)];
fn with_dub(d: f64) -> Vec<(&'static str, f64)> {
    let mut v = DUB.to_vec();
    v.push(("x_dub_build", d));
    v
}

/// At rest the desk in the breath is as the breath alone has it (and the
/// older passages of `parity.rs`, posted with the dial at 0, say the notes
/// are). At full the returns are left up
/// through the breath, the echo is not emptied, the last beat before it is
/// thrown into the echo, and there is no crash on the drop.
#[test]
fn the_dub_hand_keeps_the_echo_in_the_breath_and_takes_the_crash() {
    let (plain, _) = notes("dub plate", &with_dub(0.0), 72, 6);
    let (full, _) = notes("dub plate", &with_dub(1.0), 72, 6);
    let crashes = |n: &[(u8, f64, NoteArgs)]| n.iter().filter(|x| x.0 == voice::SWEEP && x.2[np::FALL] > 0.5).count();
    println!("dub plate, the return at bar 76: {} crash with the dub hand at 0, {} at full", crashes(&plain), crashes(&full));
    assert_eq!((crashes(&plain), crashes(&full)), (1, 0));
    let (half, _) = notes("dub plate", &with_dub(0.5), 72, 6);
    let amp = |n: &[(u8, f64, NoteArgs)]| n.iter().find(|x| x.0 == voice::SWEEP && x.2[np::FALL] > 0.5).map(|x| x.2[np::AMP]).unwrap();
    assert!((amp(&half) / amp(&plain) - 0.5).abs() < 0.01);

    for d in [0.0, 1.0] {
        let mut s = Sim::new("dub plate", &with_dub(d));
        s.c.goto_bar(75.0);
        s.cmd("show\tstart");
        let bar = 240.0 / s.c.seq.riddim.clone().unwrap().bpm;
        let (mut thrown, mut ride, mut fb_low, mut cut) = (false, 0.0f64, false, false);
        for _ in 0..((bar * 1.2 * SR / 1024.0) as usize) {
            s.tick();
            thrown = thrown || (s.c.get("snare.throw_echo") == 1.0 && s.c.get("stab.throw_echo") == 1.0 && s.c.get("skank.throw_echo") == 1.0);
            ride = ride.min(s.c.get("echo.ride")).min(s.c.get("spring.ride")).min(s.c.get("chamber.ride"));
            fb_low = fb_low || s.c.get("echo.fb") <= 0.15;
            cut = cut || BAND.iter().all(|v| s.c.get(&format!("{}.mute", v)) == 1.0);
        }
        println!("dub hand {}: band cut in the breath {}, returns pulled to {} dB, echo emptied {}, last beat thrown {}", d, cut, ride, fb_low, thrown);
        assert!(cut, "no breath");
        if d == 0.0 {
            assert!(ride <= -20.0 && fb_low && !thrown);
        } else {
            assert!(ride == 0.0 && !fb_low && thrown);
        }
        s.run(bar);
        assert!(s.rides_home());
        assert!(["snare", "stab", "skank"].iter().all(|v| s.c.get(&format!("{}.throw_echo", v)) == 0.0), "a throw was left open");
    }
}

/// What it sounds like: with the dub hand at full the breath before the
/// return holds the echo of the last beat (well above the choked breath,
/// and still under the band), and the bass lands as heavily as before.
#[test]
fn the_dub_breath_holds_a_tail() {
    let mut out = Vec::new();
    for d in [0.0, 1.0] {
        let mut m = machine("dub plate", &with_dub(d));
        m.c.goto_bar(72.0);
        m.cmd("show\tstart");
        let bar = 240.0 / m.c.seq.riddim.clone().unwrap().bpm;
        let x = mono(&m.capture(bar * 5.5));
        let breath = db(rms(cut(&x, bar * 3.80, bar * 3.98)));
        let build = db(rms(cut(&x, bar * 2.0, bar * 3.7)));
        let land = band(cut(&x, bar * 4.0, bar * 5.0), 35.0, 100.0);
        println!("dub hand {}: the build {:.1} dB, the breath {:.1} dB, 35 to 100 Hz in the bar after the drop {:.1} dB, peak {:.2} dBFS", d, build, breath, land, db(peak(&x)));
        out.push((breath, land));
    }
    assert!(out[1].0 > out[0].0 + 10.0, "the tail does not hang in the breath");
    assert!((out[1].1 - out[0].1).abs() < 1.0, "the bass lands differently");
}

/// From half way the sub's own return (`subout`, which leaves the kick and
/// the bass's character in) is a target too, and below that it is not.
/// `on-u live` at 14:00 has the sub out from bar 52 to bar 61.
#[test]
fn the_dub_hand_gives_the_subs_return_a_build() {
    for (d, want) in [(0.0, false), (0.4, false), (0.5, true), (1.0, true)] {
        let mut c = controller("on-u live", U0, &[("x_dub_build", d)]);
        c.perf(0, 1);
        let r = c.seq.riddim.clone().unwrap();
        let sc = c.make_script(&r, c.seq.riddim_start);
        let sub = sc.iter().find(|g| g.typ == GType::Mute && g.name == "subout" && g.to == 976).expect("the riddim's sub drop has moved");
        let bi = c.build_info(&r, sub.to - 2);
        assert_eq!(bi.active && bi.in_gap, want, "dub hand {}", d);
        assert_eq!(c.build_info(&r, sub.to).drop_now, want);
    }
    // And the roll into it stays on its pitch by as much as the dial says.
    let top = |d: f64| {
        let (n, _) = notes("on-u live", &[("x_dub_build", d), ("x_snare_build", 0.8)], 57, 4);
        n.iter().filter(|x| x.0 == voice::SNARE).map(|x| x.2[np::PITCH]).fold(0.0f32, f32::max)
    };
    println!("the roll's highest hit: {:.2} with the dub hand at 0.5, {:.2} at full", top(0.5), top(1.0));
    assert!(top(0.5) > 1.15 && top(1.0) <= 1.0);
}

/// The rewind (`x_rewind`; "Jungle and drum and bass" in spec.md): over
/// the last bar of a build the echo's time stretches to 2.6 times, it
/// stays there through the breath with the returns left up, and on the
/// drop it is let go. At 0 a build does none of it.
#[test]
fn the_rewind_brakes_the_tape_into_the_drop() {
    let mut most = [0.0f64; 2];
    for (i, rw) in [0.0, 1.0].into_iter().enumerate() {
        let mut s = Sim::new("e1", &[("x_fx_colour", 0.0), ("x_versions", 0.0), ("x_rewind", rw), ("x_brake", 0.0)]);
        s.c.goto_bar(43.0);
        s.cmd("show\tstart");
        s.run(1.0);
        s.cmd("p\tbuild_now\t1");
        let bar = 240.0 / s.c.seq.riddim.clone().unwrap().bpm;
        let echo = bar / 16.0 * 3.0;
        // Through the build and the breath, to the drop.
        let (mut top, mut ride_at_top, mut said) = (0.0f64, 0.0f64, false);
        for _ in 0..((bar * 5.2 * SR / 1024.0) as usize) {
            s.tick();
            let x = s.c.get("echo.time") / echo;
            if x > top {
                top = x;
                ride_at_top = s.c.get("echo.ride");
            }
            said = said || s.c.cond.last_active.iter().any(|a| a == "rewind");
        }
        most[i] = top;
        if rw > 0.0 {
            println!("Rewind at 100% on a build asked for by hand: the echo's time reaches {:.2} times its own, with the echo's return at {:.1} dB; \"Now playing\" said rewind: {}", top, ride_at_top, said);
            assert!(top > 2.4 && top < 2.7, "the tape braked to {:.2} times", top);
            assert!(ride_at_top > -1.0, "the echo was pulled down under the rewind");
            assert!(said);
            // On the drop it is let go, and nothing is left behind.
            assert!(s.until(bar * 2.0, |c| (c.get("echo.time") / echo - 1.0).abs() < 0.05), "the tape did not catch up");
            s.run(bar * 9.0);
            assert!(s.rides_home());
            assert!(s.c.get("snare.throw_echo") == 0.0 && s.c.get("stab.throw_echo") == 0.0);
        } else {
            assert!(!said);
        }
    }
    println!("(without it the echo's time got no further than {:.2} times)", most[0]);
    assert!(most[0] < 1.6);
}

/// The whole mix's high-pass lets go before the one it was leading to
/// (Eli's mark of 2026-12-29, "thin": the bass came back and sounded off
/// the beat). The desk's filter takes 80 ms to come down, and let go on
/// the step it took the front off that beat's kick and bass: the first
/// sixteenth was 8 dB under the same sixteenth a bar later. Here: `dark
/// dancehall`, a sweep into the return at bar 96
/// (bar 84 until the drops were put on the phrase, 2027-01-01).
#[test]
fn the_sweep_lets_go_before_the_one() {
    // (The preset's own Gap between tracks: the riddim was found with it.)
    // (And Wander held still: the bass's presence is one of its dials
    // since 2026-12-31, and this compares one bar's bass with the next.)
    let mut cfg = crate::kept(&root(), SR, TZ).with("x_wander", 0.0).with("x_wander_move", 0.0);
    cfg.preset_name = Some("dark dancehall".into());
    let mut m = Machine::new(cfg, 1798551841.0);
    let r = m.c.seq.riddim.clone().unwrap();
    let sc = m.c.make_script(&r, m.c.seq.riddim_start);
    assert!(sc.iter().any(|g| g.typ == GType::Sweep && g.to == 96 * 16 && g.to - g.from >= 32), "the riddim's sweep has moved");
    let (bar, step) = (240.0 / r.bpm, 15.0 / r.bpm);
    m.c.goto_bar(93.0);
    m.cmd("show\tstart");
    // (Under 110 Hz by a filter: a sixteenth is too short for `band`.)
    let mut lp = [spacedub_core::dsp::ugens::Biquad::new(spacedub_core::dsp::ugens::lpf(110.0, SR as f32)); 2];
    let x: Vec<f32> = mono(&m.capture(6.0 * bar)).iter().map(|v| { let a = lp[0].next(*v); lp[1].next(a) }).collect();
    let low = |from: f64, len: f64| db(rms(cut(&x, from, from + len)));
    let (ret, next, before) = (low(3.0 * bar, step), low(4.0 * bar, step), low(3.0 * bar - step, step));
    println!("under 110 Hz: the sixteenth before the return {:.1} dB, the return's first sixteenth {:.1}, the same a bar later {:.1}", before, ret, next);
    assert!(ret > next - 1.5, "the one after a sweep is {:.1} dB under the next bar's", next - ret);
    // And the sweep is still a sweep: the bottom is out until then.
    assert!(before < next - 12.0, "the sweep let go a step early: {:.1} against {:.1}", before, next);
}
