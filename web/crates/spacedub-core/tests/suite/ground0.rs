//! New ground, batch 0 (`docs/NEW_GROUND_PLAN.md`): three presets made of
//! dials that were already there. No engine code changed, so there is no
//! "at 0, nothing" to prove; what is held here is that each preset plays
//! what its header says, that none leans harder on the sub than the preset
//! it was made from, and that every preset file is on both pages' lists.
//! Their notes against SuperCollider's are in `parity.rs` (`sc_perf_41` to
//! `43`, `sc_dump_32` to `34`) and their limits in `safety.rs`.

use spacedub_core::controller::Controller;
use spacedub_core::events::{np, voice, NoteArgs};
use spacedub_core::params::parse_tuning;

const SR: f64 = 48000.0;
const TZ: f64 = -21600.0;
const UNIX: f64 = 1798315200.0;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
/// The notes of a passage, as the sequencer plays them, the length of a
/// sixteenth and the riddim's tempo.
fn perf(preset: &str, sets: &[(&str, f64)], bar: i64, bars: i64) -> (Vec<(u8, f64, NoteArgs)>, f64, f64) {
    let mut cfg = crate::kept(&root(), SR, TZ).with("feel_gap", 1.0);
    cfg.preset_name = Some(preset.into());
    let mut c = Controller::new(cfg);
    for (k, v) in sets {
        c.p(k, *v);
    }
    c.begin(0.0, UNIX, 0.0);
    c.send_band();
    c.mono = 5.0;
    let notes = c.perf(bar, bars);
    let bpm = c.seq.riddim.clone().unwrap().bpm;
    (notes, c.seq.step_dur, bpm)
}
fn count(list: &[(u8, f64, NoteArgs)], v: u8) -> usize {
    list.iter().filter(|n| n.0 == v).count()
}
/// The steps of the bar (0 to 15) a voice's notes fall on, each once.
fn steps_of(list: &[(u8, f64, NoteArgs)], step: f64, pick: impl Fn(&(u8, f64, NoteArgs)) -> bool) -> Vec<i64> {
    let mut s: Vec<i64> = list.iter().filter(|n| pick(n)).map(|n| ((n.1 / step) + 0.25).floor() as i64 % 16).collect();
    s.sort();
    s.dedup();
    s
}
/// The steps the snare's loud hits fall on: those within a fifth of the
/// loudest, which leaves out the ghosts, the fills and the rolls.
fn backbeat(list: &[(u8, f64, NoteArgs)], step: f64) -> Vec<i64> {
    let top = list.iter().filter(|n| n.0 == voice::SNARE).map(|n| n.2[np::AMP]).fold(0.0, f32::max);
    steps_of(list, step, |n| n.0 == voice::SNARE && n.2[np::AMP] >= top * 0.8)
}
fn tuning(name: &str) -> spacedub_core::params::Tuning {
    parse_tuning(&std::fs::read_to_string(root().join(format!("web/crates/spacedub-core/tests/fixtures/presets/{}.yaml", name))).unwrap())
}

/// The presets of the plan and what each was made from. Later batches
/// add to this list in their own files; this one is batch 0's.
const MADE_FROM: &[(&str, &str)] = &[("trip hop", "ghost room"), ("deep 140", "pressure"), ("minimal", "tech house")];

#[test]
fn no_new_preset_leans_harder_on_the_sub_than_its_parent() {
    for (new, parent) in MADE_FROM {
        let (a, b) = (tuning(new), tuning(parent));
        for k in ["bass_shelf_db", "bus_makeup", "bass.fader", "glue_makeup", "band_trim"] {
            assert!(a[k] <= b[k], "{}: {} is {} and {}'s is {}", new, k, a[k], parent, b[k]);
        }
    }
}

/// A preset that is in neither page's `GENRES` shows under "Yours", as if
/// Eli had saved it. Every file but the starting tuning and the deal's
/// scratch file is in both lists, and the two lists are the same.
#[test]
fn every_preset_is_on_both_pages_lists() {
    let listed = |page: &str| -> Vec<String> {
        let text = std::fs::read_to_string(root().join(page)).unwrap();
        let from = text.find("const GENRES = [").expect("no GENRES in the page");
        let body = &text[from..from + text[from..].find("];").unwrap()];
        // Every quoted name after a heading's own: `['Heading', ['a', 'b']]`.
        let mut out = Vec::new();
        for line in body.lines().skip(1) {
            let names: Vec<&str> = line.split('\'').skip(1).step_by(2).collect();
            out.extend(names.iter().skip(1).map(|s| s.to_string()));
        }
        out
    };
    let (panel, web) = (listed("panel/static/index.html"), listed("web/app/index.html"));
    assert_eq!(panel, web, "the two pages list different presets");
    let mut files: Vec<String> = std::fs::read_dir(root().join("web/crates/spacedub-core/tests/fixtures/presets")).unwrap()
        .map(|e| e.unwrap().path().file_stem().unwrap().to_string_lossy().to_string())
        .filter(|n| n != "e1" && n != "random")
        .collect();
    files.sort();
    for f in &files {
        assert!(panel.contains(f), "the preset \"{}\" is in no genre on the pages", f);
    }
    for n in &panel {
        assert!(files.contains(n), "the pages list \"{}\", which is not a file", n);
    }
    println!("{} presets, each in a genre on both pages", files.len());
}

#[test]
fn trip_hop_is_a_funk_break_at_sixteenths_near_88() {
    let (notes, step, bpm) = perf("trip hop", &[], 24, 16);
    assert!((bpm - 88.0).abs() <= 88.0 * 0.03 + 0.5, "trip hop at {} BPM", bpm);
    // Every kick, snare and hat is the break's (the written drums stand
    // down), and there is a break's worth of them.
    assert!(notes.iter().filter(|n| n.0 == voice::KICK).all(|n| !n.2[np::FREQ].is_nan()));
    assert!(notes.iter().filter(|n| n.0 == voice::SNARE).all(|n| !n.2[np::PITCH].is_nan()));
    let (k, s, h) = (count(&notes, voice::KICK), count(&notes, voice::SNARE), count(&notes, voice::HAT));
    // The backbeat is on two and four of the riddim's own bar: at double
    // time it would be on every beat.
    let loud = backbeat(&notes, step);
    let pad = notes.iter().filter(|n| n.0 == voice::ORGAN && n.2[np::DUR] as f64 > step * 8.0).count();
    println!("sixteen bars of trip hop at {} BPM: {} kicks, {} snares (the loud ones on steps {:?}), {} hats and rides, {} bass notes, {} held chords of the pad", bpm, k, s, loud, h, count(&notes, voice::BASS), pad);
    assert!(k >= 16 * 2 && k <= 16 * 4, "{} kicks in sixteen bars", k);
    assert!(loud.contains(&4) && loud.contains(&12), "no backbeat on two and four: {:?}", loud);
    assert!(pad >= 4, "the pad played {} held chords", pad);
    // The break's odd slots are swung: late by a share of a sixteenth.
    let late = notes.iter().filter(|n| n.0 == voice::HAT || n.0 == voice::SNARE).filter(|n| {
        let at = n.1 / step;
        (at - at.round()).abs() > 0.05
    }).count();
    assert!(late > 0, "nothing in the break is swung");
}

#[test]
fn deep_140_is_a_half_time_backbeat_under_a_bare_sub() {
    let (notes, step, bpm) = perf("deep 140", &[], 24, 16);
    assert!((bpm - 140.0).abs() <= 140.0 * 0.03 + 0.5, "deep 140 at {} BPM", bpm);
    let loud = backbeat(&notes, step);
    let (k, s, h, b) = (count(&notes, voice::KICK), count(&notes, voice::SNARE), count(&notes, voice::HAT), count(&notes, voice::BASS));
    let (parent, _, _) = perf("pressure", &[], 24, 16);
    println!(
        "sixteen bars of deep 140 at {} BPM: {} kicks, {} snares (the loud ones on step {:?}), {} hats, {} bass notes, {} of the layer; of pressure: {} kicks, {} snares, {} hats, {} bass notes",
        bpm, k, s, loud, h, b, count(&notes, voice::HOUSE_BASS), count(&parent, voice::KICK), count(&parent, voice::SNARE), count(&parent, voice::HAT), count(&parent, voice::BASS)
    );
    // The snare on three and nowhere else: half time.
    assert_eq!(loud, vec![8], "the backbeat is on steps {:?}", loud);
    // No layer over the bass, no fold in its character, and the body
    // nearer a sine than its parent's.
    assert_eq!(count(&notes, voice::HOUSE_BASS), 0);
    assert!(notes.iter().filter(|n| n.0 == voice::GROWL).all(|n| n.2[np::FOLD].is_nan() || n.2[np::FOLD] == 0.0));
    let pres = |l: &[(u8, f64, NoteArgs)]| l.iter().filter(|n| n.0 == voice::BASS).map(|n| n.2[np::PRES] as f64).fold(0.0, f64::max);
    assert!(pres(&notes) < pres(&parent), "bass presence {} against pressure's {}", pres(&notes), pres(&parent));
    // Space: the break's hats are on the beats only, with no ghost
    // snares between, and bar for bar there are fewer notes than its
    // parent plays (which is slower: second for second there are more).
    assert!(h <= 16 * 4 + 4, "{} hats in sixteen bars", h);
    assert!(notes.len() < parent.len(), "{} notes in sixteen bars against pressure's {}", notes.len(), parent.len());
}

#[test]
fn minimal_is_clicks_where_tech_house_had_shaker_and_congas() {
    let (notes, _, bpm) = perf("minimal", &[], 8, 16);
    let (parent, _, _) = perf("tech house", &[], 8, 16);
    println!(
        "sixteen bars of minimal at {} BPM: {} kicks, {} claps, {} hats, {} on the hand drums' strip, {} stabs, {} vocal chops, {} bass notes; of tech house: {} kicks, {} claps, {} hats, {} on the hand drums' strip, {} stabs, {} vocal chops, {} bass notes",
        bpm, count(&notes, voice::KICK), count(&notes, voice::CLAP), count(&notes, voice::HAT), count(&notes, voice::PERC), count(&notes, voice::STAB) + count(&notes, voice::PIANO), count(&notes, voice::VOX), count(&notes, voice::BASS),
        count(&parent, voice::KICK), count(&parent, voice::CLAP), count(&parent, voice::HAT), count(&parent, voice::PERC), count(&parent, voice::STAB) + count(&parent, voice::PIANO), count(&parent, voice::VOX), count(&parent, voice::BASS)
    );
    assert!((120.0..=131.0).contains(&bpm));
    // Four on the floor still.
    assert_eq!(count(&notes, voice::KICK), count(&parent, voice::KICK));
    assert_eq!(count(&notes, voice::VOX), 0);
    // Fewer hats and chords, and the clicks are most of what is on the
    // hand drums' strip.
    assert!(count(&notes, voice::HAT) * 2 < count(&parent, voice::HAT), "the hats are not sparser");
    assert!(count(&notes, voice::STAB) + count(&notes, voice::PIANO) <= count(&parent, voice::STAB) + count(&parent, voice::PIANO));
    assert!(count(&notes, voice::PERC) >= 64, "{} clicks and taps in sixteen bars", count(&notes, voice::PERC));
}


