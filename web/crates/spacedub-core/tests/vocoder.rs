//! The vocoder's later controls, measured (see "Outside sound: headlines"
//! in `spec.md`). Nobody can hear a test, so each is held to a number:
//! what it does when it is up, and that it does nothing when it is down.

use spacedub_core::analysis::{band_rms as bands_rms, db, peak, rms};

fn band_rms(x: &[f32], lo: f64, hi: f64, sr: f64) -> f64 {
    bands_rms(x, sr, &[(lo, hi)])[0]
}
use spacedub_core::controller::Config;
use spacedub_core::dsp::desk::{Clip, News, ZERO};
use spacedub_core::dsp::ugens::SUB;
use spacedub_core::events::{Event, NewsExtra};
use spacedub_core::machine::Machine;
use spacedub_core::prng::Xo;

const SR: f32 = 48000.0;

/// Three seconds of something shaped like speech: a buzz with two moving
/// formants in syllables, and a hiss between some of them. No recording
/// and no text.
fn speech() -> Clip {
    let n = (SR * 3.0) as usize;
    let mut rng = Xo::new(7);
    let data = (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let syl = (t * 4.5 * std::f32::consts::TAU).sin().max(0.0);
            let hiss = (-(t * 4.5 * std::f32::consts::TAU).sin()).max(0.0) * if (t * 4.5) as usize % 3 == 0 { 1.0 } else { 0.0 };
            let f0 = 125.0 + 25.0 * (t * 2.1).sin();
            let (f1, f2) = (500.0 + 250.0 * (t * 3.3).sin(), 1700.0 + 600.0 * (t * 1.7).cos());
            let mut s = 0.0;
            for h in 1..40 {
                let f = f0 * h as f32;
                let g = 1.0 / (1.0 + ((f - f1) / 120.0).powi(2)) + 0.6 / (1.0 + ((f - f2) / 180.0).powi(2));
                s += (t * f * std::f32::consts::TAU).sin() * g;
            }
            (s * 0.12 * syl + rng.bi() * 0.05 * hiss).clamp(-1.0, 1.0)
        })
        .collect();
    Clip { sr: SR, data }
}

/// One line through the vocoder alone: left and right, to a second past its end.
fn line(dur: f32, x: NewsExtra) -> (Vec<f32>, Vec<f32>) {
    let clips = vec![speech()];
    let mut v = News::new();
    let mut rng = Xo::new(11);
    v.start(0, &clips[0], 0.0, dur, 1.0, [110.0, 130.8, 164.8, 196.0], 0.3, 0.0, 4.0, 0.0, x, 0, SR);
    let (mut l, mut r) = (vec![], vec![]);
    for _ in 0..((dur + x.tail.max(0.0) + 1.0) * SR) as usize / SUB {
        let mut out = ZERO;
        if v.on {
            v.render(&clips, &mut out, SR, &mut rng);
        }
        l.extend_from_slice(&out[0]);
        r.extend_from_slice(&out[1]);
    }
    assert!(!v.on, "the line never ended");
    assert!(l.iter().chain(r.iter()).all(|s| s.is_finite() && s.abs() <= 1.3));
    (l, r)
}
fn at(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * SR) as usize..(to * SR) as usize]
}
fn centroid(x: &[f32]) -> f64 {
    // Where the weight of the spectrum is, from a few bands.
    let edges = [150.0, 300.0, 600.0, 1200.0, 2400.0, 4800.0, 9600.0];
    let (mut num, mut den) = (0.0, 0.0);
    for w in edges.windows(2) {
        let e = band_rms(x, w[0], w[1], SR as f64).powi(2);
        num += e * (w[0] * w[1]).sqrt();
        den += e;
    }
    num / den.max(1e-20)
}

#[test]
fn each_colour_is_heard_and_none_is_much_louder() {
    let d = NewsExtra::default();
    let plain = line(3.0, d).0;
    let level = |x: &[f32]| db(rms(at(x, 0.2, 2.8)));
    let p = level(&plain);
    println!("plain              {:6.1} dB rms, peak {:5.1}, centroid {:5.0} Hz", p, db(peak(&plain)), centroid(&plain));
    let say = |name: &str, x: NewsExtra| -> Vec<f32> {
        let y = line(3.0, x).0;
        println!("{:18} {:6.1} dB rms, peak {:5.1}, centroid {:5.0} Hz", name, level(&y), db(peak(&y)), centroid(&y));
        assert!((level(&y) - p).abs() < 6.0, "{name}: {:.1} dB against {:.1}", level(&y), p);
        y
    };
    // A bigger mouth is lower, a smaller one higher.
    let big = say("formant 0.72", NewsExtra { formant: 0.72, ..d });
    let small = say("formant 1.38", NewsExtra { formant: 1.38, ..d });
    assert!(centroid(&big) < centroid(&plain) * 0.9 && centroid(&small) > centroid(&plain) * 1.1);
    // Slow bands fill the gaps between syllables, fast ones empty them.
    let slow = say("slow bands", NewsExtra { att: 0.012, rel: 0.35, ..d });
    let fast = say("fast bands", NewsExtra { att: 0.001, rel: 0.008, ..d });
    let crest = |x: &[f32]| {
        let w: Vec<f64> = at(x, 0.2, 2.8).chunks(480).map(rms).collect();
        let (lo, hi) = w.iter().fold((f64::MAX, 0.0f64), |(a, b), v| (a.min(*v), b.max(*v)));
        db(hi) - db(lo.max(1e-6))
    };
    println!("loudest 10 ms over quietest: plain {:.1} dB, slow {:.1}, fast {:.1}", crest(&plain), crest(&slow), crest(&fast));
    assert!(crest(&slow) < crest(&plain) - 6.0 && crest(&fast) >= crest(&plain));
    // A whisper has no note in it: the chord's 110 Hz octave band goes.
    let whisper = say("whisper", NewsExtra { voiced: 0.0, ..d });
    let low = |x: &[f32]| db(band_rms(at(x, 0.2, 2.8), 150.0, 500.0, SR as f64)) - db(rms(at(x, 0.2, 2.8)));
    println!("150-500 Hz against the whole: plain {:.1} dB, whisper {:.1}", low(&plain), low(&whisper));
    // Held vowels: the gaps are filled until the next tick.
    let held = say("held, 4 Hz", NewsExtra { hold: 1.0, hold_hz: 4.0, ..d });
    assert!(crest(&held) < crest(&plain) - 3.0, "held {:.1} plain {:.1}", crest(&held), crest(&plain));
    say("ensemble", NewsExtra { ens: 1.0, ..d });
}

#[test]
fn the_held_tail_sings_on_and_the_ensemble_is_wide() {
    let d = NewsExtra::default();
    let (plain, pr) = line(2.0, d);
    assert_eq!(plain, pr, "a plain line is the same on both sides");
    assert!(peak(at(&plain, 2.01, 3.0)) == 0.0, "a plain line ends at its length");
    let tail = line(2.0, NewsExtra { tail: 0.8, ..d }).0;
    let body = db(rms(at(&tail, 0.2, 1.8)));
    println!("tail: body {:.1} dB, first half {:.1}, second half {:.1}", body, db(rms(at(&tail, 1.9, 2.3))), db(rms(at(&tail, 2.3, 2.7))));
    assert!(db(rms(at(&tail, 1.9, 2.3))) > body - 9.0, "the tail holds a vowel");
    assert!(db(rms(at(&tail, 2.3, 2.7))) > body - 15.0 && db(rms(at(&tail, 2.3, 2.7))) < db(rms(at(&tail, 1.9, 2.3))), "and falls away");
    assert!(peak(at(&tail, 2.85, 3.5)) == 0.0);
    let (l, r) = line(2.0, NewsExtra { ens: 1.0, ..d });
    let side: Vec<f32> = l.iter().zip(r.iter()).map(|(a, b)| (a - b) * 0.5).collect();
    println!("ensemble: side {:.1} dB under the left", db(rms(&l)) - db(rms(&side)));
    assert!(db(rms(&side)) > db(rms(&l)) - 15.0);
}

/// The lines the controller would start, for many draws.
fn lines(set: &[(&str, f64)]) -> Vec<Event> {
    let mut m = Machine::new(Config::new(SR as f64, 0.0), 1798315200.0);
    for (k, v) in set {
        m.p(k, *v);
    }
    m.c.news_clips = vec![3.0; 8];
    m.c.news_alt = vec![2.5; 8];
    m.c.take_events();
    for k in 0..400 {
        let (a, b) = ((k as f64 * 0.6180339) % 1.0, (k as f64 * 0.7548777) % 1.0);
        m.c.news_play(a, &[110.0, 130.8, 164.8, 196.0], 0.05, b, None);
    }
    m.c.take_events().into_iter().filter(|e| matches!(e, Event::NewsPlay { .. })).collect()
}

#[test]
fn the_dials_deal_the_colours_and_at_zero_none() {
    let d = NewsExtra::default();
    for e in lines(&[("tape_bpm", 120.0)]) {
        let Event::NewsPlay { x, clip, freqs, .. } = e else { unreachable!() };
        assert_eq!(x, d);
        assert!(clip < 8 && freqs == [110.0, 130.8, 164.8, 196.0]);
    }
    let all = lines(&[("tape_bpm", 120.0), ("x_news_formant", 1.0), ("x_news_smear", 1.0), ("x_news_carrier", 1.0), ("x_news_freeze", 1.0), ("x_news_ensemble", 0.5), ("x_news_voices", 0.5)]);
    let n = all.len() as f64;
    let share = |f: &dyn Fn(&NewsExtra, u16, &[f32; 4]) -> bool| {
        all.iter().filter(|e| matches!(e, Event::NewsPlay { x, clip, freqs, .. } if f(x, *clip, freqs))).count() as f64 / n
    };
    let big = share(&|x, _, _| x.formant < 1.0);
    let small = share(&|x, _, _| x.formant > 1.0);
    let slow = share(&|x, _, _| x.rel > 0.03);
    let fast = share(&|x, _, _| x.rel < 0.03);
    let mono = share(&|_, _, f| f[2] == f[0] * 2.0);
    let whisper = share(&|x, _, _| x.voiced == 0.0);
    let held = share(&|x, _, _| x.hold == 1.0);
    let tail = share(&|x, _, _| x.tail > 0.0);
    let other = share(&|_, c, _| c >= 8);
    println!("of {n} lines: bigger mouth {big:.2}, smaller {small:.2}; slow bands {slow:.2}, fast {fast:.2}; one note {mono:.2}, whisper {whisper:.2}; held {held:.2}, tail {tail:.2}; other speaker {other:.2}");
    assert!((big + small - 1.0).abs() < 1e-9 && big > 0.35 && small > 0.35);
    assert!(slow > 0.45 && fast > 0.15 && slow + fast < 0.95);
    assert!(mono > 0.45 && whisper > 0.25 && (mono + whisper - 1.0).abs() < 1e-9);
    assert!(held > 0.55 && held < 0.85 && tail > 0.45 && tail < 0.75);
    assert!(other > 0.4 && other < 0.6);
    assert!(all.iter().all(|e| matches!(e, Event::NewsPlay { x, .. } if x.ens == 0.5 && (x.tail == 0.0 || x.tail == 0.5 || x.tail == 1.0))));
    // Without a second list of the same length, the first speaker says them all.
    let mut m = Machine::new(Config::new(SR as f64, 0.0), 1798315200.0);
    m.p("x_news_voices", 1.0);
    m.c.news_clips = vec![3.0; 8];
    m.c.news_alt = vec![3.0; 5];
    m.c.take_events();
    m.c.news_play(0.3, &[110.0], 0.05, 0.4, None);
    assert!(m.c.take_events().iter().all(|e| !matches!(e, Event::NewsPlay { clip, .. } if *clip >= 8)));
}

#[test]
fn an_event_keeps_its_colours_through_the_wire() {
    let x = NewsExtra { formant: 0.72, att: 0.012, rel: 0.2, voiced: 0.0, hold: 1.0, hold_hz: 8.0, tail: 0.5, ens: 0.4 };
    let ev = Event::NewsPlay { frame: 9, clip: 3, start: 0.1, dur: 2.0, rate: 1.0, freqs: [1.0, 2.0, 3.0, 4.0], breath: 0.3, pulse: 0.0, pulse_hz: 4.0, pan: 0.2, x };
    let mut buf = vec![];
    ev.encode(&mut buf);
    let Some((Event::NewsPlay { x: y, clip, .. }, n)) = Event::decode(&buf) else { panic!() };
    assert_eq!((y, clip, n), (x, 3, buf.len()));
}
