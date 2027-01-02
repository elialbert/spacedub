//! spacedub-cli: the machine without a browser. Dumps of the composition
//! for parity with the SuperCollider engine, and (later in this file)
//! offline renders, faster than real time.

use spacedub_core::dsp::desk::Clip;
use spacedub_core::controller::{Config, Controller};
use spacedub_core::machine::Machine;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A line to the standard output. Into a pipe that has shut (`| head`)
/// it ends the run quietly, where `println!` panicked.
macro_rules! say {
    ($($a:tt)*) => {{
        use std::io::Write;
        if writeln!(std::io::stdout(), $($a)*).is_err() {
            std::process::exit(0);
        }
    }};
}

pub struct Args {
    pub cmd: String,
    pub flags: BTreeMap<String, Vec<String>>,
    pub rest: Vec<String>,
}

const FLAGS: [&str; 26] = ["bar", "bar-end", "track", "bars", "by", "count", "day", "mic", "no-conductor", "out", "preset", "ramp", "ramp-after", "root", "seconds", "seed", "set", "skip", "sr", "station", "tz", "unix", "visit", "visit-bars", "voice", "help"];

/// A `--set key=value`: the dial's name and the number, or the run ends
/// there. (A dial misspelt, or a value that was no number, was passed
/// over without a word: an A/B question of two clips that were one.)
fn set_of<'a>(s: &'a str, index: &std::collections::HashMap<String, usize>) -> (&'a str, f64) {
    let Some((k, v)) = s.split_once('=') else {
        eprintln!("--set takes key=value, not {:?}", s);
        std::process::exit(2);
    };
    if !index.contains_key(k) {
        eprintln!("--set {}: there is no dial called {:?} (spacedub-cli dials lists them)", s, k);
        std::process::exit(2);
    }
    match v.parse::<f64>() {
        Ok(x) if x.is_finite() => (k, x),
        _ => {
            eprintln!("--set {}: {:?} is not a number", s, v);
            std::process::exit(2);
        }
    }
}

fn parse_args() -> Args {
    let mut it = std::env::args().skip(1);
    let cmd = it.next().unwrap_or_default();
    let mut flags: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut rest = Vec::new();
    let mut key: Option<String> = None;
    for a in it {
        if let Some(k) = a.strip_prefix("--") {
            // (A flag this does not know, or `--seconds=1`, was taken in
            // silence and the render was of something else.)
            if !FLAGS.contains(&k) {
                eprintln!("no flag --{}{}. The flags: --{}", k, if k.contains('=') { " (a value is the next word, not after an =)" } else { "" }, FLAGS.join(" --"));
                std::process::exit(2);
            }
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
            let (k, v) = set_of(s, &c.desk.index);
            c.p(k, v);
        }
    }
    c
}

/// `--track K`: the moment the K-th track of the day of `--unix` begins,
/// with the dials as the arguments have them. A dial that moves the
/// timetable (the mix between tracks, the gap) moves every track's start,
/// so two renders at one `--unix` are not of the same track; two at one
/// `--track` are.
fn unix_of(args: &Args) -> f64 {
    let unix = args.num("unix", 1798315200.0);
    let Some(k) = args.one("track").and_then(|k| k.parse::<usize>().ok()) else { return unix };
    let mut c = controller(args, 48000.0);
    c.begin(0.0, unix, 0.0);
    c.send_band();
    c.mono = 5.0;
    let list = c.day_list(unix);
    list.get(k).unwrap_or_else(|| list.last().unwrap()).start + 0.001
}

fn dump(args: &Args) {
    let mut c = controller(args, 48000.0);
    let unix = unix_of(args);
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
        say!("DAY {} riddims", list.len());
        for (i, e) in list.iter().enumerate() {
            let r = &e.riddim;
            say!(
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
        say!("{}", line);
    }
}

/// The visualizer's score (VISUALIZER_SPEC.md, section 11) of the riddim
/// playing at `--unix`, as the browser engine would answer `viz_get`
/// with the band playing: one line of JSON. `--bar N` moves the clock to
/// that bar of the riddim first (the score is of the whole riddim, so it
/// says the same). `s` and `rev` are this run's own.
fn viz_score(args: &Args) {
    let mut c = controller(args, 48000.0);
    c.begin(0.0, args.num("unix", 0.0), 0.0);
    // As the engine does every half second: this deals the day.
    c.send_band();
    // The dials have rested: a changed day is dealt again.
    c.mono = 5.0;
    if let Some(bar) = args.one("bar").and_then(|b| b.parse::<f64>().ok()) {
        c.goto_bar(bar.max(0.0));
    }
    say!("{}", c.viz_score_at_clock());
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
    let mut m = Machine::new(cfg, unix_of(args));
    if let Some(sets) = args.flags.get("set") {
        for s in sets {
            let (k, v) = set_of(s, &m.c.desk.index);
            m.p(k, v);
        }
    }
    m
}

fn report(name: &str, l: &[f32], r: &[f32], sr: f64) {
    use spacedub_core::analysis::*;
    let mono: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a + b) * 0.5).collect();
    let pk = peak(l).max(peak(r));
    let side: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a - b) * 0.5).collect();
    say!("{}: {:.1} s, peak {:.1} dBFS, rms L {:.1} R {:.1} dBFS, side {:.1} dB", name, l.len() as f64 / sr, db(pk), db(rms(l)), db(rms(r)), db(rms(&side)));
    let b = band_rms(&mono, sr, &BANDS);
    let names = ["35-70 Hz", "70-160 Hz", "160-1k Hz", "1-8 kHz", "8-20 kHz"];
    for (n, v) in names.iter().zip(b.iter()) {
        say!("  {:>10}  {:6.1} dB", n, db(*v));
    }
    // What is under the subsonic filter: there should be next to nothing.
    say!("  {:>10}  {:6.1} dB", "5-25 Hz", db(band_rms(&mono, sr, &[(5.0, 25.0)])[0]));
}

/// Render a stretch of the broadcast, faster than real time.
/// A 16-bit PCM WAV file as one channel (the first).
fn read_wav16(path: &std::path::Path) -> Option<Clip> {
    let b = std::fs::read(path).ok()?;
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let (mut at, mut sr, mut ch, mut bits) = (12usize, 48000.0f32, 1usize, 16u16);
    while at + 8 <= b.len() {
        let size = u32::from_le_bytes([b[at + 4], b[at + 5], b[at + 6], b[at + 7]]) as usize;
        let body = at + 8;
        if &b[at..at + 4] == b"fmt " && body + 16 <= b.len() {
            ch = u16::from_le_bytes([b[body + 2], b[body + 3]]).max(1) as usize;
            sr = u32::from_le_bytes([b[body + 4], b[body + 5], b[body + 6], b[body + 7]]) as f32;
            bits = u16::from_le_bytes([b[body + 14], b[body + 15]]);
        } else if &b[at..at + 4] == b"data" {
            if bits != 16 {
                return None;
            }
            let end = (body + size).min(b.len());
            let data = b[body..end].chunks_exact(2 * ch).map(|f| i16::from_le_bytes([f[0], f[1]]) as f32 / 32768.0).collect();
            return Some(Clip { data, sr });
        }
        at = body + size + (size & 1);
    }
    None
}
fn render(args: &Args) {
    let mut m = machine(args);
    let sr = m.sr();
    let seconds = args.num("seconds", 60.0);
    // `--mic FOLDER`: the microphone recordings of that folder (16-bit
    // WAV, as the panel keeps them), in the order of their names, as the
    // engine has them when the panel has sent them. They are family
    // voices: a render made with them stays out of the repo.
    if let Some(dir) = args.one("mic") {
        let mut paths: Vec<_> = std::fs::read_dir(dir).map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "wav")).collect()).unwrap_or_default();
        paths.sort();
        let clips: Vec<Clip> = paths.iter().filter_map(|p| read_wav16(p)).collect();
        let lens: Vec<String> = clips.iter().map(|c| format!("{}", c.data.len() as f64 / c.sr as f64)).collect();
        m.e.set_clips(false, clips);
        m.cmd(&format!("clips\tmic\t{}", lens.join("\t")));
    }
    if let Some(b) = args.one("bar") {
        m.c.goto_bar(b.parse().unwrap_or(0.0));
    }
    // `--bar-end B`: B bars before the track's last bar line (its airlock
    // is after that line), for a clip of how one track leaves and the
    // next comes in.
    if let Some(b) = args.one("bar-end") {
        let pk = m.c.schedule(m.c.seq_now());
        m.c.goto_bar((pk.riddim.bars - pk.riddim.airlock) as f64 - b.parse().unwrap_or(0.0));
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
        // (`--visit-bars N`: it stays that many bars, and not its own four.)
        m.c.seq.visit_bars = args.num("visit-bars", 0.0) as i64;
        for name in v {
            m.p(&format!("visit_{}", name), 1.0);
        }
    }
    let place = |m: &mut Machine| {
        let now = m.c.seq_now();
        let pk = m.c.schedule(now);
        format!("{} ({} bpm), {:.1} s in of {:.1}", pk.riddim.name, pk.riddim.bpm, now - pk.start, pk.riddim.seconds())
    };
    let began = place(&mut m);
    let t0 = std::time::Instant::now();
    // `--ramp key=a:b` moves a dial while the render plays: at `a` until
    // `--ramp-after` seconds, then to `b` and back over what is left (so
    // that a clip of it loops). For hearing what a dial moving inside a
    // track would be, before anything in the engine moves one.
    let ramps: Vec<(String, f64, f64)> = args
        .flags
        .get("ramp")
        .map(|v| {
            v.iter()
                .filter_map(|s| {
                    let (k, ab) = s.split_once('=')?;
                    let (a, b) = ab.split_once(':')?;
                    Some((k.to_string(), a.parse().ok()?, b.parse().ok()?))
                })
                .collect()
        })
        .unwrap_or_default();
    let (l, r) = if ramps.is_empty() {
        m.capture(seconds)
    } else {
        let after = args.num("ramp-after", 0.0).min(seconds);
        let (mut l, mut r) = (Vec::new(), Vec::new());
        let step = 0.05;
        let mut t = 0.0;
        while t < seconds - 1e-9 {
            let ph = if t <= after { 0.0 } else { (t - after) / (seconds - after).max(step) };
            let tri = 1.0 - ((2.0 * ph) - 1.0).abs();
            for (k, a, b) in &ramps {
                m.p(k, a + ((b - a) * tri));
            }
            let (a, b) = m.capture(step.min(seconds - t));
            l.extend(a);
            r.extend(b);
            t += step;
        }
        (l, r)
    };
    let took = t0.elapsed().as_secs_f64();
    if let Some(out) = args.one("out") {
        std::fs::write(out, spacedub_core::wav::encode(&l, &r, sr as u32)).expect("could not write the file");
    }
    report(args.one("out").unwrap_or("render"), &l, &r, sr);
    say!("  from {}", began);
    say!("  to   {}", place(&mut m));
    say!("  rendered in {:.2} s: {:.0} times real time", took, seconds / took);
}

/// The levels of a WAV file, by band: for comparing a render of this
/// engine with one of the SuperCollider engine.
fn bands(args: &Args) {
    for f in &args.rest {
        let Ok(bytes) = std::fs::read(f) else {
            eprintln!("{}: could not read the file", f);
            continue;
        };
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
        let Ok(bytes) = std::fs::read(f) else {
            eprintln!("{}: could not read the file", f);
            std::process::exit(2);
        };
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
    say!("the first file: rms {:.1} dBFS", spacedub_core::analysis::db(spacedub_core::analysis::rms(&a[0][..n])));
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
    say!("{} riddims in the day; {} lose gestures ({} gestures in all).", list.len(), hit, gestures);
    say!("{} of the day's {} reveals are lost; {} riddims lose their wash-out or their airlock.", reveals, all_reveals, washes);
}

/// One note at a time from the band's voices, to files: `name_rs.wav` in
/// `--out` for each line of the list, which is `scripts/dev-voices.scd`'s
/// (what a line is, is said there). The note starts 10 ms in, as there.
fn voices(args: &Args) {
    use spacedub_core::dsp::band::{Band, Cx};
    use spacedub_core::dsp::ugens::SUB;
    use spacedub_core::events::{arg_slot, note_args, voice_named};
    use spacedub_core::prng::Xo;
    let sr = args.num("sr", 48000.0) as f32;
    let out = PathBuf::from(args.one("out").unwrap_or("."));
    let list = std::fs::read_to_string(args.rest.first().expect("a list of cases")).expect("the list");
    for line in list.lines().filter(|l| l.contains('|') && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('|').map(|x| x.trim()).collect();
        // ("3x8": eight of the note, three seconds apart.)
        let (secs, times) = f[2].split_once('x').unwrap_or((f[2], "1"));
        let (name, vname, secs, times) = (f[0], f[1], secs.parse::<f32>().expect("seconds"), times.parse::<usize>().expect("how many"));
        let pairs = |s: &str| s.split_whitespace().filter_map(|x| x.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>();
        let mut rng = Xo::new(11);
        let mut band = Band::new(sr, &mut rng);
        for (k, v) in pairs(f.get(3).copied().unwrap_or("")) {
            let v: f32 = v.parse().expect("a dial's value");
            match k.as_str() {
                "warm" => band.dials.warm = v,
                "lead" => band.dials.lead = v,
                "synth" => band.dials.synth = v,
                "rough" => band.dials.rough = v,
                "weird" => band.dials.weird = v,
                "style" => band.dials.style = v,
                "mellow" => band.mellow = v,
                "trim" => band.dials.trim = 10f32.powf(v / 20.0),
                _ => panic!("no dial called {}", k),
            }
        }
        let mut p = note_args();
        for (k, v) in pairs(f.get(4).copied().unwrap_or("")) {
            let at = arg_slot(vname, &k).unwrap_or_else(|| panic!("{} has no argument {}", vname, k));
            for (j, x) in v.split('/').enumerate() {
                p[at + j] = x.parse().expect("an argument's value");
            }
        }
        let mut cx = Cx { sr, isr: 1.0 / sr, lowest: 36.7, rng: &mut rng };
        let lead = (0.01 * sr) as usize;
        let (mut l, mut r) = (vec![0.0f32; lead], vec![0.0f32; lead]);
        for _ in 0..times {
            band.note(voice_named(vname).unwrap_or_else(|| panic!("no voice called {}", vname)), &p, 0, &mut cx);
            for _ in 0..(secs * sr) as usize / SUB {
                let mut bus = [[[0.0f32; SUB]; 2]; 15];
                let mut live = [false; 15];
                band.render(&mut bus, &mut live, &mut cx);
                for i in 0..SUB {
                    l.push(bus.iter().map(|b| b[0][i]).sum());
                    r.push(bus.iter().map(|b| b[1][i]).sum());
                }
            }
        }
        std::fs::write(out.join(format!("{}_rs.wav", name)), spacedub_core::wav::encode(&l, &r, sr as u32)).expect("writing");
    }
}

/// A passage as the band would play it, without sound and without a test:
/// every note started over some bars of the riddim at `--unix`, or with
/// `--count` how many notes each voice starts, a few bars to the line.
/// That is the answer to "where does this voice play?".
fn perf(args: &Args) {
    use spacedub_core::events::{np, voice_name};
    use std::io::Write;
    let mut c = controller(args, 48000.0);
    c.begin(0.0, args.num("unix", 0.0), 0.0);
    c.send_band();
    // The dials have rested: a changed day is dealt again.
    c.mono = 5.0;
    let now = c.seq_now();
    let pick = c.schedule(now);
    let total = pick.riddim.bars as i64;
    let bar = (args.num("bar", 0.0) as i64).clamp(0, total - 1);
    let bars = (args.num("bars", (total - bar) as f64) as i64).clamp(1, total - bar);
    let only: Vec<&str> = args.flags.get("voice").map(|v| v.iter().map(|s| s.as_str()).collect()).unwrap_or_default();
    for v in &only {
        if spacedub_core::events::voice_named(v).is_none() {
            let all: Vec<&str> = (0..26u8).map(voice_name).collect();
            eprintln!("no voice called {:?}. The voices: {}", v, all.join(" "));
            std::process::exit(2);
        }
    }
    let wanted = |v: u8| only.is_empty() || only.contains(&voice_name(v));
    let mut out = std::io::stdout().lock();
    let head = format!("{}, {} bars at {} bpm: bars {} to {}", pick.riddim.name, total, pick.riddim.bpm, bar, bar + bars);
    if args.one("count").is_none() {
        let _ = writeln!(out, "# {}. Seconds from bar {}, voice, Hz, seconds long, level.", head, bar);
        for (v, when, p) in c.perf(bar, bars).into_iter().filter(|n| wanted(n.0)) {
            // A chord's notes are where another voice has other things.
            let hz = if p[np::FREQ].is_finite() {
                format!("{:.3}", p[np::FREQ])
            } else if !["stab", "skank", "organ", "piano", "super", "superPad", "sigh", "drone"].contains(&voice_name(v)) {
                "-".to_string()
            } else {
                let f: Vec<String> = (0..4).map(|j| p[np::F0 + j]).filter(|x| x.is_finite() && *x > 0.0).map(|x| format!("{:.1}", x)).collect();
                if f.is_empty() { "-".to_string() } else { f.join("/") }
            };
            let dur = if p[np::DUR].is_finite() { format!("{:.3}", p[np::DUR]) } else { "-".to_string() };
            if writeln!(out, "{:9.4} {:10} {:>9} {:>7} {:6.3}", when, voice_name(v), hz, dur, p[np::AMP]).is_err() {
                return;
            }
        }
        return;
    }
    // Counted a few bars at a time (each stretch is played from its own
    // first bar, so a note slid into from the bar before counts the same).
    let by = (args.num("by", 4.0) as i64).max(1);
    let mut rows: Vec<(i64, [usize; 26])> = Vec::new();
    let mut b = bar;
    while b < bar + bars {
        let mut n = [0usize; 26];
        for (v, _, _) in c.perf(b, by.min(bar + bars - b)) {
            n[v as usize] += 1;
        }
        rows.push((b, n));
        b += by;
    }
    let cols: Vec<u8> = (0..26u8).filter(|v| wanted(*v) && rows.iter().any(|r| r.1[*v as usize] > 0)).collect();
    let _ = writeln!(out, "# {}. Notes started, {} bars to the line.", head, by);
    let names: Vec<String> = cols.iter().map(|v| format!("{:>5}", voice_name(*v).chars().take(5).collect::<String>())).collect();
    let _ = writeln!(out, "  bar {}", names.join(" "));
    for (b, n) in rows {
        let cells: Vec<String> = cols.iter().map(|v| if n[*v as usize] == 0 { "    .".to_string() } else { format!("{:5}", n[*v as usize]) }).collect();
        if writeln!(out, "{:5} {}", b, cells.join(" ")).is_err() {
            return;
        }
    }
}

/// Every dial the engine has, one a line: name, range, resting value,
/// then `nosave`, `riddim` or `time`, and `snap` where they hold. The
/// SuperCollider engine posts the same lines for `/sd/dev/dials`.
fn dials() {
    use std::io::Write;
    let d = spacedub_core::params::Desk::new();
    let mut out = std::io::stdout().lock();
    for p in &d.params {
        let mut flags: Vec<&str> = Vec::new();
        if !p.save {
            flags.push("nosave");
        }
        match spacedub_core::params::dial_kind(&p.key) {
            1 => flags.push("riddim"),
            2 => flags.push("time"),
            _ => {}
        }
        if spacedub_core::params::dial(&p.key).is_some_and(|d| d.snap) {
            flags.push("snap");
        }
        let f = if flags.is_empty() { "-".to_string() } else { flags.join(",") };
        if writeln!(out, "{}\t{}\t{}\t{}\t{}", p.key, p.lo, p.hi, p.def, f).is_err() {
            return;
        }
    }
}

fn main() {
    let args = parse_args();
    match args.cmd.as_str() {
        "dials" => dials(),
        "perf" => perf(&args),
        "voices" => voices(&args),
        "dump" => dump(&args),
        "viz-score" => viz_score(&args),
        "render" => render(&args),
        "bands" => bands(&args),
        "diff" => diff(&args),
        "lost" => lost(&args),
        _ => {
            eprintln!("usage:");
            eprintln!("  spacedub-cli dump --unix T --tz OFFSET [--preset NAME] [--set key=value]... [--station day,night[,seconds]] [--day]");
            eprintln!("  spacedub-cli render --out OUT.wav --seconds N --unix T --tz OFFSET [--preset NAME] [--set key=value]...");
            eprintln!("                      [--bar B] [--visit melodica|perc|sigh|siren|horn|drone]... [--visit-bars N] [--no-conductor] [--sr RATE]");
            eprintln!("                      [--ramp key=A:B]... [--ramp-after SECONDS]");
            eprintln!("  spacedub-cli bands FILE.wav... [--skip SECONDS]");
            eprintln!("  spacedub-cli diff A.wav B.wav");
            eprintln!("  spacedub-cli voices CASES --out FOLDER [--sr RATE]");
            eprintln!("  spacedub-cli perf --unix T --tz OFFSET [--preset NAME] [--set key=value]... [--bar B] [--bars N] [--voice NAME]... [--count [--by BARS]]");
            eprintln!("  spacedub-cli viz-score --unix T --tz OFFSET [--preset NAME] [--set key=value]... [--bar B]");
            eprintln!("  spacedub-cli dials");
            eprintln!("  spacedub-cli lost --unix T --tz OFFSET [--preset NAME] [--set key=value]...");
            std::process::exit(2);
        }
    }
}
