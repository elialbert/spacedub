//! spacedub-cli: the machine without a browser. Dumps of the composition
//! for parity with the SuperCollider engine, and (later in this file)
//! offline renders, faster than real time.

use spacedub_core::controller::{Config, Controller};
use spacedub_core::machine::Machine;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct Args {
    pub cmd: String,
    pub flags: BTreeMap<String, Vec<String>>,
    pub rest: Vec<String>,
}

fn parse_args() -> Args {
    let mut it = std::env::args().skip(1);
    let cmd = it.next().unwrap_or_default();
    let mut flags: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut rest = Vec::new();
    let mut key: Option<String> = None;
    for a in it {
        if let Some(k) = a.strip_prefix("--") {
            if let Some(prev) = key.take() {
                flags.entry(prev).or_default().push("1".into());
            }
            key = Some(k.to_string());
        } else if let Some(k) = key.take() {
            flags.entry(k).or_default().push(a);
        } else {
            rest.push(a);
        }
    }
    if let Some(prev) = key.take() {
        flags.entry(prev).or_default().push("1".into());
    }
    Args { cmd, flags, rest }
}

impl Args {
    pub fn one(&self, k: &str) -> Option<&str> {
        self.flags.get(k).and_then(|v| v.last()).map(|s| s.as_str())
    }
    pub fn num(&self, k: &str, def: f64) -> f64 {
        self.one(k).and_then(|s| s.parse().ok()).unwrap_or(def)
    }
}

/// The repository's root: the folder that holds config/presets.
fn root(args: &Args) -> PathBuf {
    if let Some(r) = args.one("root") {
        return PathBuf::from(r);
    }
    let mut d = std::env::current_dir().unwrap();
    loop {
        if d.join("config/presets").is_dir() {
            return d;
        }
        if !d.pop() {
            eprintln!("cannot find config/presets: pass --root");
            std::process::exit(2);
        }
    }
}

/// A controller as the machine would start it, from the repo's config.
/// `--preset NAME` is the preset loaded, `--set key=value` moves a dial
/// (repeatable), `--tz SECONDS` is local time's offset from UTC.
pub fn controller(args: &Args, sr: f64) -> Controller {
    let mut cfg = Config::from_repo(&root(args), sr, args.num("tz", 0.0));
    let preset = args.one("preset").unwrap_or("e1");
    // A misspelt name used to render the saved tuning without a word, and
    // a comparison of two renders then proved nothing.
    if !cfg.presets.contains_key(preset) {
        eprintln!("no preset named {:?} in config/presets", preset);
        std::process::exit(2);
    }
    cfg.preset_name = Some(preset.to_string());
    cfg.seed = args.num("seed", 1.0) as u64;
    let mut c = Controller::new(cfg);
    if let Some(sets) = args.flags.get("set") {
        for s in sets {
            if let Some((k, v)) = s.split_once('=') {
                c.p(k, v.parse().unwrap_or(0.0));
            }
        }
    }
    c
}

fn dump(args: &Args) {
    let mut c = controller(args, 48000.0);
    let unix = args.num("unix", 0.0);
    c.begin(0.0, unix, 0.0);
    // As the engine does every half second: this deals the day.
    c.send_band();
    if let Some(st) = args.one("station") {
        // day,night or day,night,seconds for a turn shorter than a day.
        let mut it = st.splitn(3, ',');
        if let (Some(day), Some(night)) = (it.next(), it.next()) {
            c.station_set(true, day, night, it.next().and_then(|p| p.parse().ok()).unwrap_or(86400.0));
        }
    }
    // The dials have rested: a changed day is dealt again.
    c.mono = 5.0;
    if args.one("day").is_some() {
        let list = c.day_list(unix);
        println!("DAY {} riddims", list.len());
        for (i, e) in list.iter().enumerate() {
            let r = &e.riddim;
            println!(
                "DAY {} +{}min {} bpm {} bars {} seed {}",
                i,
                spacedub_core::prng::sc_float(spacedub_core::prng::round_to((e.start - list[0].start) / 60.0, 0.1)),
                spacedub_core::prng::sc_float(r.bpm),
                r.bars,
                r.name,
                r.seed as i64
            );
        }
    }
    let now = c.seq_now();
    for line in c.dump(now) {
        println!("{}", line);
    }
}

/// The same configuration, for a machine that makes sound.
fn machine(args: &Args) -> Machine {
    let sr = args.num("sr", 48000.0);
    let c = controller(args, sr);
    // Take the controller's settings into a fresh machine: the desk as the
    // controller has it.
    let mut cfg = Config::new(sr, c.tz);
    cfg.desk_yaml = c.preset.clone();
    cfg.presets = c.presets.clone();
    cfg.preset_name = Some(c.preset_name.clone());
    cfg.last = c.last.clone();
    cfg.seed = args.num("seed", 1.0) as u64;
    let mut m = Machine::new(cfg, args.num("unix", 1798315200.0));
    if let Some(sets) = args.flags.get("set") {
        for s in sets {
            if let Some((k, v)) = s.split_once('=') {
                m.p(k, v.parse().unwrap_or(0.0));
            }
        }
    }
    m
}

fn report(name: &str, l: &[f32], r: &[f32], sr: f64) {
    use spacedub_core::analysis::*;
    let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
    let pk = peak(l).max(peak(r));
    let side: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a - b) * 0.5).collect();
    println!("{}: {:.1} s, peak {:.1} dBFS, rms L {:.1} R {:.1} dBFS, side {:.1} dB", name, l.len() as f64 / sr, db(pk), db(rms(l)), db(rms(r)), db(rms(&side)));
    let b = band_rms(&mono, sr, &BANDS);
    let names = ["35-70 Hz", "70-160 Hz", "160-1k Hz", "1-8 kHz", "8-20 kHz"];
    for (n, v) in names.iter().zip(b.iter()) {
        println!("  {:>10}  {:6.1} dB", n, db(*v));
    }
    // What is under the subsonic filter: there should be next to nothing.
    println!("  {:>10}  {:6.1} dB", "5-25 Hz", db(band_rms(&mono, sr, &[(5.0, 25.0)])[0]));
}

/// Render a stretch of the broadcast, faster than real time.
fn render(args: &Args) {
    let mut m = machine(args);
    let sr = m.sr();
    let seconds = args.num("seconds", 60.0);
    if let Some(b) = args.one("bar") {
        m.c.goto_bar(b.parse().unwrap_or(0.0));
    }
    if args.one("no-conductor").is_some() {
        m.p("cond_auto", 0.0);
        m.cmd("band\tplay");
    } else {
        m.cmd("show\tstart");
    }
    if let Some(v) = args.flags.get("visit") {
        // After a moment, so that the band is playing when it is asked.
        m.skip(0.5);
        for name in v {
            m.p(&format!("visit_{}", name), 1.0);
        }
    }
    let t0 = std::time::Instant::now();
    let (l, r) = m.capture(seconds);
    let took = t0.elapsed().as_secs_f64();
    if let Some(out) = args.one("out") {
        std::fs::write(out, spacedub_core::wav::encode(&l, &r, sr as u32)).expect("could not write the file");
    }
    report(args.one("out").unwrap_or("render"), &l, &r, sr);
    println!("  rendered in {:.2} s: {:.0} times real time", took, seconds / took);
}

/// The levels of a WAV file, by band: for comparing a render of this
/// engine with one of the SuperCollider engine.
fn bands(args: &Args) {
    for f in &args.rest {
        let bytes = std::fs::read(f).expect("could not read the file");
        let Some((ch, sr)) = spacedub_core::wav::decode(&bytes) else {
            eprintln!("{}: not a PCM WAV file", f);
            continue;
        };
        let skip = (args.num("skip", 0.0) * sr as f64) as usize;
        let l = &ch[0][skip.min(ch[0].len())..];
        let r = &ch[ch.len().min(2) - 1][skip.min(ch[0].len())..];
        report(f, l, r, sr as f64);
    }
}

/// What one render has that another has not: the levels of B minus A,
/// sample by sample. Two renders of the same moment that differ in one
/// dial differ by what that dial added, which the levels of the whole mix
/// (nine tenths bass) hardly show.
fn diff(args: &Args) {
    let read = |f: &String| {
        let bytes = std::fs::read(f).expect("could not read the file");
        spacedub_core::wav::decode(&bytes).expect("not a PCM WAV file")
    };
    if args.rest.len() < 2 {
        eprintln!("diff needs two files");
        std::process::exit(2);
    }
    let (a, sr) = read(&args.rest[0]);
    let (b, _) = read(&args.rest[1]);
    let n = a[0].len().min(b[0].len());
    let sub = |x: &[f32], y: &[f32]| -> Vec<f32> { x[..n].iter().zip(y[..n].iter()).map(|(p, q)| q - p).collect() };
    let l = sub(&a[0], &b[0]);
    let r = sub(&a[a.len().min(2) - 1], &b[b.len().min(2) - 1]);
    println!("the first file: rms {:.1} dBFS", spacedub_core::analysis::db(spacedub_core::analysis::rms(&a[0][..n])));
    report("the second less the first", &l, &r, sr as f64);
}

/// What the day's scripts lose to the SuperCollider conductor's bug (see
/// `make_script`): for every riddim of the day at the given dials, the
/// script with the bug and without it.
fn lost(args: &Args) {
    use spacedub_core::music::conductor::GType;
    let mut c = controller(args, 48000.0);
    let unix = args.num("unix", 0.0);
    c.begin(0.0, unix, 0.0);
    let list = c.day_list(unix);
    let (mut hit, mut gestures, mut reveals, mut washes, mut all_reveals) = (0, 0, 0, 0, 0);
    for e in &list {
        c.cond.sc_array_quirk = true;
        let with = c.make_script(&e.riddim, e.start);
        c.cond.sc_array_quirk = false;
        let without = c.make_script(&e.riddim, e.start);
        let count = |s: &[spacedub_core::music::conductor::Gesture], t: GType| s.iter().filter(|g| g.typ == t).count();
        all_reveals += count(&without, GType::Reveal);
        if with.len() < without.len() {
            hit += 1;
            gestures += without.len() - with.len();
            reveals += count(&without, GType::Reveal) - count(&with, GType::Reveal);
            if count(&with, GType::Airlock) == 0 {
                washes += 1;
            }
        }
    }
    println!("{} riddims in the day; {} lose gestures ({} gestures in all).", list.len(), hit, gestures);
    println!("{} of the day's {} reveals are lost; {} riddims lose their wash-out or their airlock.", reveals, all_reveals, washes);
}

fn main() {
    let args = parse_args();
    match args.cmd.as_str() {
        "dump" => dump(&args),
        "render" => render(&args),
        "bands" => bands(&args),
        "diff" => diff(&args),
        "lost" => lost(&args),
        _ => {
            eprintln!("usage:");
            eprintln!("  spacedub-cli dump --unix T --tz OFFSET [--preset NAME] [--set key=value]... [--station day,night[,seconds]] [--day]");
            eprintln!("  spacedub-cli render --out OUT.wav --seconds N --unix T --tz OFFSET [--preset NAME] [--set key=value]...");
            eprintln!("                      [--bar B] [--visit melodica|perc|sigh|siren|horn|drone]... [--no-conductor] [--sr RATE]");
            eprintln!("  spacedub-cli bands FILE.wav... [--skip SECONDS]");
            eprintln!("  spacedub-cli diff A.wav B.wav");
            eprintln!("  spacedub-cli lost --unix T --tz OFFSET [--preset NAME] [--set key=value]...");
            std::process::exit(2);
        }
    }
}
