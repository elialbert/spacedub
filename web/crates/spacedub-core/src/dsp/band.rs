//! The band: the synthesized voices. A port of `engine/band.scd`, SynthDef
//! by SynthDef. Every note is one voice that writes to its strip's input.
//! Nothing here decides what to play.
//!
//! Voices live in fixed pools, made once: starting a note allocates
//! nothing. When a pool is full the oldest note gives way.

use super::ugens::*;
use crate::events::{np, voice, NoteArgs};
use crate::prng::Xo;
use super::organic::{Dials, Organic};

/// What a voice needs from the engine while it plays.
pub struct Cx<'a> {
    pub sr: f32,
    pub isr: f32,
    pub lowest: f32,
    pub rng: &'a mut Xo,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Hdr {
    pub(crate) on: bool,
    pub(crate) born: u64,
    /// Samples since the note began.
    pub(crate) k: u64,
    /// Samples of the first block to wait through.
    pub(crate) wait: usize,
    /// The note ends when `k` reaches this.
    pub(crate) end: u64,
}
impl Hdr {
    pub(crate) fn start(&mut self, born: u64, wait: usize, seconds: f32, sr: f32) {
        *self = Hdr { on: true, born, k: 0, wait, end: (seconds * sr) as u64 + 1 };
    }
}

/// `Pan2`: equal power.
#[inline]
pub(crate) fn pan2(pos: f32) -> (f32, f32) {
    let a = (clipf(pos, -1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (a.cos(), a.sin())
}

/// Crunch: hard clipping, a low sample rate and few bits, as an old
/// sampler has. The level is brought back down afterwards.
///
/// `warm` (`x_warm_crunch`; NEXT_GEN_SOUNDS.md, 1A) crossfades that, on the
/// tonal voices, to another kind of grit: the note driven into a soft
/// clip that leans to one side (a second harmonic, as tape and valves
/// give), its top rolled off, with no held samples and no steps. It is as
/// loud as the crunch is for a quiet note, and like the crunch it is not
/// there at all with Crunch at 0. At 0 this is the crunch it was, sample
/// for sample. The same sum is `warmFn` in `engine/band.scd`.
#[derive(Clone, Copy, Default)]
pub(crate) struct Crunch {
    phase: f64,
    held: f32,
    lp: Biquad,
    inc: f64,
    q: f32,
    pre: f32,
    post: f32,
    mix: f32,
    amt: f32,
    warm: f32,
    wg: f32,
    wk: f32,
    wpost: f32,
    wleak: LeakDc,
    wlp: Biquad,
}
impl Crunch {
    pub(crate) fn new(crunch: f32, low_rate: f32, sr: f32) -> Crunch {
        let crunch = clipf(crunch, 0.0, 1.0);
        let rate = linexp(crunch, 0.0, 1.0, 22000.0, low_rate);
        Crunch {
            phase: 1.0,
            held: 0.0,
            lp: Biquad::new(lpf((rate * 1.6).min(18000.0), sr)),
            inc: (rate / sr) as f64,
            q: linexp(crunch, 0.0, 1.0, 1.0 / 4096.0, 1.0 / 40.0),
            pre: 1.0 + crunch * 4.0,
            post: 1.0 / (1.0 + crunch * 1.2),
            mix: clipf(crunch * 4.0, 0.0, 1.0),
            amt: crunch,
            ..Crunch::default()
        }
    }
    /// The same crunch, `warm` of the way to the warm grit.
    pub(crate) fn warm(mut self, warm: f32, sr: f32) -> Crunch {
        self.warm = clipf(warm, 0.0, 1.0);
        if self.warm > 0.0 {
            let c = self.amt;
            self.wg = 1.0 + c * 2.8;
            self.wk = 0.22 * c;
            self.wpost = (1.0 + c * 4.0) / ((1.0 + c * 1.2) * self.wg);
            self.wleak = LeakDc::new(0.9995, sr);
            self.wlp = Biquad::new(lpf(linexp(c, 0.0, 1.0, 16000.0, 3800.0).min(sr * 0.45), sr));
        }
        self
    }
    #[inline]
    fn blend(&mut self, sig: f32, c: f32) -> f32 {
        let x = sig * self.wg;
        let s = self.wlp.next(self.wleak.next((x + self.wk * x * x).tanh())) * self.wpost;
        let s = sig + (s - sig) * self.mix;
        c + (s - c) * self.warm
    }
    #[inline]
    pub(crate) fn next(&mut self, sig: f32) -> f32 {
        if self.mix <= 0.0 {
            return sig;
        }
        let c = clipf(sig * self.pre, -1.0, 1.0);
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.held = c;
        }
        self.phase += self.inc;
        let c = (self.held / self.q + 0.5).floor() * self.q;
        let c = self.lp.next(c) * self.post;
        let c = sig + (c - sig) * self.mix;
        if self.warm > 0.0 {
            self.blend(sig, c)
        } else {
            c
        }
    }
    /// The same clock for a second channel: call after `next` on the first.
    #[inline]
    pub(crate) fn next_with(&mut self, sig: f32, tick: bool) -> f32 {
        if self.mix <= 0.0 {
            return sig;
        }
        let c = clipf(sig * self.pre, -1.0, 1.0);
        if tick {
            self.held = c;
        }
        let c = (self.held / self.q + 0.5).floor() * self.q;
        let c = self.lp.next(c) * self.post;
        let c = sig + (c - sig) * self.mix;
        if self.warm > 0.0 {
            self.blend(sig, c)
        } else {
            c
        }
    }
    #[inline]
    pub(crate) fn will_tick(&self) -> bool {
        self.phase >= 1.0
    }
}

/// The pitch of a bass note: a glide from the note before, and a tail that
/// bends the end of the note down. Stepped once a control block.
#[derive(Clone, Copy, Default)]
struct BassPitch {
    line: Line,
    bend: Env,
    tail: f32,
}
impl BassPitch {
    fn new(p: &NoteArgs, cx: &Cx) -> BassPitch {
        let kr = cx.sr / SUB as f32;
        let freq = arg(p[np::FREQ], 49.0).max(cx.lowest);
        let from = arg(p[np::FROM], 49.0).max(cx.lowest);
        let d = arg(p[np::DUR], 0.3).max(0.02);
        BassPitch {
            line: Line::exp(from, freq, arg(p[np::SLIDE], 0.03).max(0.001), kr),
            bend: Env::new(&[0.0, 0.0, 1.0], &[d * 0.55, d * 0.45 + 0.1], &[Curve::Num(2.0)]),
            tail: clipf(arg(p[np::TAIL], 0.0), 0.0, 1.0),
        }
    }
    fn next(&mut self, cx: &Cx) -> f32 {
        let kr = cx.sr / SUB as f32;
        (self.line.next() * (1.0 - self.tail * 0.06 * self.bend.next(kr))).max(cx.lowest)
    }
}

// ---- bass: the body -----------------------------------------------------

#[derive(Clone, Default)]
pub struct Bass {
    h: Hdr,
    pitch: BassPitch,
    f: f32,
    env: Env,
    s1: Sine,
    s2: Sine,
    s3: Sine,
    lp: Biquad,
    amp: f32,
    tone: f32,
    deep: f32,
    shape: f32,
    pres: f32,
    /// The 808 (`sdEight` in `engine/band.scd`): this voice with a kick's
    /// front. The pitch falls to the note from two octaves over it in 20
    /// ms, there is a click, over the body's level it has more that dies
    /// away (a kick's weight where a kick stood down for it, a tick
    /// where there was none), and it falls to three quarters by its end.
    eight: bool,
    front_amt: f32,
    front: Env,
    fall: Env,
    click: Env,
    click_hp: Biquad,
    click_lvl: f32,
}
impl Bass {
    fn start_eight(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        self.start(p, born, wait, cx);
        let dur = arg(p[np::DUR], 0.3).max(0.02);
        let deep = arg(p[np::DEEP], 0.0);
        let rel0 = arg(p[np::REL], -1.0);
        let rel = if rel0 < 0.0 { 0.08 + deep * 0.14 } else { rel0.max(0.01) };
        self.h.start(born, wait, 0.002 + dur + rel, cx.sr);
        self.env = Env::linen(0.002, dur, rel, 1.0, Curve::Sine);
        self.eight = true;
        // (`front`: 1 where a kick stood down for the note, the kick's
        // weight; 0 a light front. See `sdEight`.)
        let fr = clipf(arg(p[np::E_FRONT], 0.0), 0.0, 1.0);
        self.front_amt = 0.5 + fr;
        self.front = Env::new(&[1.0, 0.0], &[(0.08 + 0.18 * fr) * (1.0 + deep * 1.1 * fr)], &[Curve::Num(-5.0)]);
        self.fall = Env::new(&[1.0, 0.0], &[dur + 0.1], &[Curve::Num(-2.0)]);
        self.click = Env::perc(0.0005, 0.007, 1.0, -4.0);
        self.click_hp = Biquad::new(hpf(1800.0, cx.sr));
        self.click_lvl = 0.08 * (1.0 - deep * 0.6);
    }
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let dur = arg(p[np::DUR], 0.3).max(0.02);
        let deep = arg(p[np::DEEP], 0.0);
        let att = clipf(arg(p[np::ATTACK], 0.008), 0.003, 0.2);
        let rel0 = arg(p[np::REL], -1.0);
        let rel = if rel0 < 0.0 { 0.08 + deep * 0.14 } else { rel0.max(0.01) };
        self.h.start(born, wait, att + dur + rel, cx.sr);
        self.eight = false;
        self.pitch = BassPitch::new(p, cx);
        self.env = Env::linen(att, dur, rel, 1.0, Curve::Sine);
        self.s1 = Sine::new(0.0);
        self.s2 = Sine::new(0.6);
        self.s3 = Sine::new(1.3);
        self.lp = Biquad::new(lpf(260.0, cx.sr));
        self.amp = arg(p[np::AMP], 1.0);
        self.tone = arg(p[np::TONE], 0.3);
        self.deep = deep;
        self.shape = arg(p[np::SHAPE], 0.0);
        self.pres = clipf(arg(p[np::PRES], 0.0), 0.0, 1.0);
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let (tone, shape, deep) = (self.tone, self.shape, self.deep);
        let drive = 1.0 + tone + shape * 2.0;
        let norm = 1.0 / (1.0 + shape * 0.3);
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                self.f = self.pitch.next(cx);
            }
            let p = self.pres * explin(self.f, 60.0, 120.0, 1.0, 0.3);
            // (The 808's front: two octaves down to the note in 20 ms.)
            let t = self.h.k as f32 * cx.isr;
            let f = if self.eight && t < 0.02 { self.f * 4f32.powf(1.0 - t / 0.02) } else { self.f };
            let two = self.s2.next(f * 2.0, cx.isr);
            let mut sig = self.s1.next(f, cx.isr) * (1.0 - p * 0.35) + two * 0.15 * tone * (1.0 - deep * 0.7) + two * 0.9 * p + self.s3.next(f * 3.0, cx.isr) * 0.45 * p;
            sig = (sig * drive).tanh() * norm;
            sig = self.lp.next(sig) * 0.32;
            if self.eight {
                sig *= (1.0 + self.front_amt * self.front.next(cx.sr)) * (0.75 + 0.25 * self.fall.next(cx.sr));
                if !self.click.done {
                    sig += self.click_hp.next(cx.rng.bi()) * self.click.next(cx.sr) * self.click_lvl;
                }
            }
            let out = sig * self.env.next(cx.sr) * self.amp;
            l[i] += out;
            r[i] += out;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- growl: the bass's character, and the second bass --------------------

#[derive(Clone)]
pub struct Growl {
    h: Hdr,
    pitch: BassPitch,
    f: f32,
    env: Env,
    prog: Line,
    fall: Env,
    sine: Sine,
    two: Sine,
    beat: [Sine; 4],
    bell: [Sine; 4],
    bell_f: [LfNoise; 4],
    bell_a: [LfNoise; 4],
    bell_fv: [f32; 4],
    bell_av: [f32; 4],
    pluck: Pluck,
    pink: Pink,
    latch: f32,
    latch_phase: f64,
    latch_inc: f64,
    rlpf: Biquad,
    hp1: Biquad,
    hp2: Biquad,
    wob: Sine,
    trem: Sine,
    ring: [Sine; 2],
    ring_env: Env,
    ring_mult: f32,
    cutw: f32,
    pulse_v: f32,
    // arguments
    amp: f32,
    shape: f32,
    open: f32,
    res: f32,
    grit: f32,
    pulse: f32,
    pulse_hz: f32,
    pluck_amt: f32,
    string: f32,
    inharm: f32,
    tremor: f32,
    swell: f32,
    bloom: f32,
    ghost: f32,
    fund: f32,
    fold: f32,
}
impl Growl {
    fn new(sr: f32, rng: &mut Xo) -> Growl {
        Growl {
            h: Hdr::default(),
            pitch: BassPitch::default(),
            f: 49.0,
            env: Env::default(),
            prog: Line::default(),
            fall: Env::default(),
            sine: Sine::default(),
            two: Sine::default(),
            beat: [Sine::default(); 4],
            bell: [Sine::default(); 4],
            bell_f: [LfNoise::default(); 4],
            bell_a: [LfNoise::default(); 4],
            bell_fv: [1.0; 4],
            bell_av: [0.0; 4],
            pluck: Pluck::new(0.03, sr),
            pink: Pink::new(rng),
            latch: 0.0,
            latch_phase: 1.0,
            latch_inc: 0.0,
            rlpf: Biquad::default(),
            hp1: Biquad::default(),
            hp2: Biquad::default(),
            wob: Sine::default(),
            trem: Sine::default(),
            ring: [Sine::default(); 2],
            ring_env: Env::default(),
            ring_mult: 5.0,
            cutw: 0.0,
            pulse_v: 0.0,
            amp: 0.0,
            shape: 0.0,
            open: 0.0,
            res: 0.0,
            grit: 0.0,
            pulse: 0.0,
            pulse_hz: 6.0,
            pluck_amt: 0.0,
            string: 0.0,
            inharm: 0.0,
            tremor: 0.0,
            swell: 0.0,
            bloom: 0.0,
            ghost: 0.0,
            fund: 0.0,
            fold: 0.0,
        }
    }
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 0.3).max(0.05);
        self.ghost = arg(p[np::GHOST], 0.0);
        // The ghost's own envelope ends 2.25 s after the note.
        self.h.start(born, wait, hold + 0.7 + if self.ghost > 0.0 { 2.1 } else { 0.0 }, cx.sr);
        self.pitch = BassPitch::new(p, cx);
        self.env = Env::linen(clipf(arg(p[np::ATTACK], 0.008), 0.003, 0.2), hold, 0.12, 1.0, Curve::Sine);
        self.prog = Line::lin(0.0, 1.0, hold, cx.sr);
        self.fall = Env::perc(0.004, hold * 0.9 + 0.25, 1.0, -3.0);
        self.sine = Sine::new(0.0);
        self.two = Sine::new(0.4);
        for (i, s) in self.beat.iter_mut().enumerate() {
            *s = Sine::new(i as f32);
        }
        for i in 0..4 {
            self.bell[i] = Sine::new(0.0);
            self.bell_f[i] = LfNoise::new(cx.rng);
            self.bell_a[i] = LfNoise::new(cx.rng);
        }
        self.amp = arg(p[np::AMP], 1.0);
        self.shape = arg(p[np::SHAPE], 0.3);
        self.open = arg(p[np::OPEN], 0.4);
        self.res = arg(p[np::RES], 0.2);
        self.grit = arg(p[np::GRIT], 0.0);
        self.pulse = arg(p[np::PULSE], 0.0);
        self.pulse_hz = arg(p[np::PULSE_HZ], 6.0);
        self.pluck_amt = arg(p[np::PLUCK], 0.0);
        self.string = arg(p[np::STRING], 0.0);
        self.inharm = arg(p[np::INHARM], 0.0);
        self.tremor = arg(p[np::TREMOR], 0.0);
        self.swell = arg(p[np::SWELL], 0.0);
        self.bloom = arg(p[np::BLOOM], 0.0);
        self.fund = arg(p[np::FUND], 0.0);
        self.fold = clipf(arg(p[np::FOLD], 0.0), 0.0, 1.0);
        let f0 = arg(p[np::FROM], 49.0).max(cx.lowest);
        self.f = f0;
        self.pluck.trigger((1.0 / f0).min(0.03), 2.5, 0.55, cx.sr);
        self.latch_phase = 1.0;
        self.latch_inc = (linexp(clipf(self.grit, 0.0, 1.0), 0.0, 1.0, 16000.0, 1700.0) / cx.sr) as f64;
        self.rlpf = Biquad::default();
        let hp = hpf(95.0 - self.fund * 50.0, cx.sr);
        self.hp1 = Biquad::new(hp);
        self.hp2 = Biquad::new(hp);
        self.wob = Sine::new(cx.rng.range(0.0, std::f32::consts::TAU));
        self.trem = Sine::new(1.5 * std::f32::consts::PI);
        let ph = cx.rng.range(0.0, std::f32::consts::TAU);
        self.ring = [Sine::new(ph), Sine::new(ph)];
        self.ring_env = Env::new(&[0.0, 0.0, 1.0, 0.0], &[hold * 0.6, hold * 0.4 + 0.05, 2.2], &[Curve::Lin, Curve::Num(2.0), Curve::Num(-4.0)]);
        self.ring_mult = (cx.rng.range(5.0, 11.0) + 0.5).floor();
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let (shape, bloom, tremor, inharm, string, grit, pluck, res, fund, swell, pulse, ghost) =
            (self.shape, self.bloom, self.tremor, self.inharm, self.string, self.grit, self.pluck_amt, self.res, self.fund, self.swell, self.pulse, self.ghost);
        let grit_mix = clipf(grit * 2.0, 0.0, 1.0);
        let rq = clipf(1.0 - res * 0.65, 0.3, 1.0);
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                self.f = self.pitch.next(cx);
                if inharm > 0.0 {
                    for j in 0..4 {
                        self.bell_fv[j] = 1.0 + self.bell_f[j].step1(0.4, kr, cx.rng) * 0.006;
                        self.bell_av[j] = 0.175 + self.bell_a[j].step1(1.3, kr, cx.rng) * 0.125;
                    }
                }
                self.cutw = 1.0 + res * 0.45 * self.wob.next(0.23, 1.0 / kr);
                self.pulse_v = 1.0 - pulse * 0.45 * (0.5 + self.trem.next(self.pulse_hz, 1.0 / kr) * 0.5);
                if string > 0.0 {
                    self.pluck.delay = ((1.0 / self.f).min(0.03) * cx.sr).max(2.0);
                }
            }
            let f = self.f;
            let prog = self.prog.next();
            let fall = self.fall.next(cx.sr);
            let drive = 1.0 + shape * 8.0 + bloom * prog * 12.0;
            let sine = self.sine.next(f, cx.isr);
            let mut sig = (sine * drive).tanh() + (self.two.next(f * 2.0, cx.isr) * drive * 0.3).tanh() * 0.5;
            if tremor > 0.0 {
                let m = [3.0, 3.036, 4.0, 4.03];
                let a = [0.3, 0.3, 0.2, 0.2];
                let mut b = 0.0;
                for j in 0..4 {
                    b += self.beat[j].next(f * m[j], cx.isr) * a[j];
                }
                sig += b * tremor;
            }
            if inharm > 0.0 {
                let m = [2.76, 4.07, 5.43, 6.8];
                let mut b = 0.0;
                for j in 0..4 {
                    b += self.bell[j].next(f * m[j] * self.bell_fv[j], cx.isr) * self.bell_av[j];
                }
                sig += b * inharm;
            }
            if string > 0.0 {
                let n = self.pink.next(cx.rng);
                sig += self.pluck.next(n) * string * 0.8;
            }
            if grit_mix > 0.0 {
                if self.latch_phase >= 1.0 {
                    self.latch_phase -= 1.0;
                    self.latch = sig;
                }
                self.latch_phase += self.latch_inc;
                sig += (self.latch - sig) * grit_mix;
            }
            // The fold (`x_fold`): the wave bent back on itself, ahead of
            // the filter. All of it is above the high-pass below.
            // (At 0.45 of its level: folded, far more of the note is above
            // the high-pass, and it would be a dial for loudness.)
            if self.fold > 0.0 {
                sig += ((sig * (1.0 + self.fold * 4.5)).sin() * 0.45 - sig) * self.fold;
            }
            if self.h.k % SUB as u64 == 0 {
                let cut = 170.0 * 2f32.powf(self.open * 4.0) * (1.0 + pluck * 2.0 * fall) * self.cutw;
                // The resonance stays short of whistling.
                self.rlpf.target(rlpf(clipf(cut, 120.0, 6000.0), rq, cx.sr));
            }
            sig = self.rlpf.next(sig);
            sig += sine * fund;
            // No sub: that is the body's.
            sig = self.hp2.next(self.hp1.next(sig));
            sig = sig * self.env.next(cx.sr) * (1.0 - swell + swell * prog * prog) * (1.0 - pluck * 0.75 * (1.0 - fall)) * self.pulse_v;
            let body = (sig * 0.2).tanh();
            let (mut ol, mut or) = (body, body);
            if ghost > 0.0 {
                // The ghost: a faint tone some harmonics up that comes in
                // as the note ends and fades over two seconds.
                let gh = clipf(f * self.ring_mult, 300.0, 1400.0);
                let e = self.ring_env.next(cx.sr) * 0.03 * ghost;
                ol += self.ring[0].next(gh, cx.isr) * e;
                or += self.ring[1].next(gh * 1.007, cx.isr) * e;
            }
            l[i] += ol * self.amp;
            r[i] += or * self.amp;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- kick ---------------------------------------------------------------

#[derive(Clone, Default)]
pub struct Kick {
    h: Hdr,
    fenv: Env,
    env: Env,
    osc: Sine,
    hp: Biquad,
    click: Env,
    crunch: Crunch,
    amp: f32,
    drive: f32,
    click_lvl: f32,
    // The house kick's knock (`x_kick_punch`).
    punch: f32,
    knock: Sine,
    knock_f: Line,
    knock_env: Env,
    // The thump of the kick on a drop (`x_drop_impact`).
    impact: f32,
    thump: Sine,
    thump_f: Line,
    thump_env: Env,
    thump_hp: Biquad,
}
impl Kick {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let deep = arg(p[np::DEEP], 0.0);
        let crunch = arg(p[np::CRUNCH], 0.0);
        // `punch`: the pitch starts higher and gets down sooner, the drum
        // is shorter, the click louder, and there is a knock under it.
        let pn = clipf(arg(p[np::PUNCH], 0.0), 0.0, 1.0);
        // (`freq` is the break's: its kick is tuned by the break's pitch.
        // Whatever is asked, the drum settles no lower than it ever did.)
        let f = (arg(p[np::FREQ], 56.0) * (1.0 - deep * 0.24)).max(cx.lowest * 1.08);
        // (`decay` and `sweep` are the sequencer's for the kick on a drop:
        // longer, and falling from higher. The note it settles on is the
        // same.)
        let decay = arg(p[np::DECAY], 0.26) * (1.0 + deep * 1.1) * (1.0 - pn * 0.3);
        self.h.start(born, wait, 0.001 + decay, cx.sr);
        self.fenv = Env::new(&[f * arg(p[np::K_SWEEP], 3.5) * (1.0 + pn * 0.9), f * 1.4, f], &[0.016 * (1.0 - pn * 0.35), 0.07 * (1.0 - pn * 0.3)], &[Curve::Exp]);
        self.punch = pn;
        // `impact`: a tone that falls from 180 to 65 Hz in 90 ms, added
        // ahead of the clipper, so the drum's peak is what it always is.
        self.impact = clipf(arg(p[np::IMPACT], 0.0), 0.0, 1.0);
        if self.impact > 0.0 {
            self.thump = Sine::new(0.0);
            self.thump_f = Line::exp(180.0, 65.0, 0.09, cx.sr);
            self.thump_env = Env::perc(0.001, 0.09, 1.0, -4.0);
            self.thump_hp = Biquad::new(hpf(60.0, cx.sr));
        }
        if pn > 0.0 {
            self.knock = Sine::new(0.0);
            self.knock_f = Line::exp(330.0, 150.0, 0.03, cx.sr);
            self.knock_env = Env::perc(0.0005, 0.035, 1.0, -4.0);
        }
        self.env = Env::perc(0.001, decay, 1.0, -5.0);
        self.osc = Sine::new(0.5 * std::f32::consts::PI);
        self.hp = Biquad::new(hpf(1800.0, cx.sr));
        self.click = Env::perc(0.0005, 0.007, 1.0, -4.0);
        self.click_lvl = 0.4 * 0.4 * (1.0 - deep * 0.6) * (1.0 + pn * 2.5);
        self.drive = 1.4 + crunch * 5.0;
        self.crunch = Crunch::new(crunch * 0.6, 5000.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let f = self.fenv.next(cx.sr);
            let mut sig = self.osc.next(f, cx.isr) * self.env.next(cx.sr);
            if !self.click.done {
                sig += self.hp.next(cx.rng.bi()) * self.click.next(cx.sr) * self.click_lvl;
            }
            if self.punch > 0.0 && !self.knock_env.done {
                sig += self.knock.next(self.knock_f.next(), cx.isr) * self.knock_env.next(cx.sr) * 0.5 * self.punch;
            }
            if self.impact > 0.0 && !self.thump_env.done {
                sig += self.thump_hp.next(self.thump.next(self.thump_f.next(), cx.isr) * self.thump_env.next(cx.sr)) * 0.5 * self.impact;
            }
            sig = (sig * self.drive).tanh() * 0.5;
            sig = self.crunch.next(sig) * self.amp;
            l[i] += sig;
            r[i] += sig;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- snare / rim --------------------------------------------------------

/// Machine drums (`x_kit`), set by measurement so that each drum peaks
/// where the one it takes over from does: what the machine's snare is
/// multiplied by; and for the hat, how much louder its squares with the
/// noise over them are than the squares alone, and how much louder its
/// shaker noise (`organic`) is, which is what the machine's hat has to
/// make up when it leaves both out. The same numbers as band.scd's.
const MACHINE_SNARE: f32 = 0.84;
const MACHINE_HAT: [f32; 2] = [1.48, 6.13];
/// The square and the log drum (`x_bass_alt`), set by measurement so that
/// each peaks where the other three kinds do. The same numbers as band.scd's.
const SQUARE_LEVEL: f32 = 0.8;
const LOG_LEVEL: f32 = 0.6;
/// The wobble's answering voice, set so that it peaks where the open reese
/// does. The same number as band.scd's.
const WOBBLE_ANSWER: f32 = 0.24;
/// The articulated square's level over the plain one's, a stab's and a
/// held note's. The same numbers as band.scd's.
const ART_LEVEL: [f32; 3] = [1.0, 1.4, 1.1];
/// The wobble's score (`x_wobble`; MORE_BASS.md): three figures of two
/// bars, each with a second form for the last two bars of eight, the
/// turnaround. A gesture is (the sixteenth it starts on, of the two bars'
/// 32; how many it lasts; how far the filter opens; whether it is an
/// answer, which the FM voice may speak). The same table as band.scd's.
type Gesture = (f32, f32, f32, bool);
const T3: f32 = 4.0 / 3.0;
const WOBBLE: [&[Gesture]; 6] = [
    &[(0.0, 6.0, 1.0, false), (10.0, 2.0, 0.8, false), (12.0, 2.0, 0.9, false), (16.0, 4.0, 1.0, false), (20.0, 3.0, 0.9, false), (26.0, 2.0, 0.8, true), (28.0, 4.0, 1.0, true)],
    &[(0.0, 6.0, 1.0, false), (10.0, 2.0, 0.8, false), (12.0, 2.0, 0.9, false), (16.0, 4.0, 1.0, false), (20.0, 3.0, 0.9, false), (26.0, 2.0, 0.85, true), (28.0, T3, 0.9, true), (28.0 + T3, T3, 0.95, true), (28.0 + 2.0 * T3, T3, 1.0, true)],
    &[(0.0, 4.0, 1.0, false), (4.0, 3.0, 0.85, false), (10.0, 6.0, 1.0, false), (16.0, 2.0, 0.8, false), (18.0, 2.0, 0.9, false), (20.0, 3.0, 1.0, false), (26.0, 6.0, 1.0, true)],
    &[(0.0, 4.0, 1.0, false), (4.0, 3.0, 0.85, false), (10.0, 6.0, 1.0, false), (16.0, 2.0, 0.8, false), (18.0, 2.0, 0.9, false), (20.0, 3.0, 1.0, false), (26.0, 2.0, 0.9, true), (28.0, 2.0, 0.95, true), (30.0, 2.0, 1.0, true)],
    &[(0.0, 7.0, 1.0, false), (10.0, 2.0, 0.8, false), (12.0, 4.0, 1.0, false), (16.0, 7.0, 1.0, false), (26.0, 2.0, 0.85, true), (28.0, 2.0, 0.9, true), (30.0, 2.0, 0.8, true)],
    &[(0.0, 7.0, 1.0, false), (10.0, 2.0, 0.8, false), (12.0, 4.0, 1.0, false), (16.0, 4.0, 1.0, false), (20.0, 3.0, 0.9, false), (26.0, T3, 0.9, true), (26.0 + T3, T3, 0.9, true), (26.0 + 2.0 * T3, T3, 0.95, true), (30.0, 2.0, 1.0, true)],
];
/// How far the score has the reese's filter open at a sixteenth of the
/// eight bars, and how far the answering voice's: each gesture opens in
/// three tenths of its length and closes in seven.
pub fn wobble_at(fig: usize, at: f32, fm: bool) -> (f32, f32) {
    let row = fig.min(2) * 2 + usize::from((at / 32.0).floor().rem_euclid(4.0) >= 3.0);
    let pp = at.rem_euclid(32.0);
    let (mut reese, mut answer) = (0.0, 0.0);
    for &(st, len, depth, ans) in WOBBLE[row] {
        let x = (pp - st) / len;
        if (0.0..1.0).contains(&x) {
            let sm = clipf((x / 0.3).min((1.0 - x) / 0.7), 0.0, 1.0);
            let v = sm * sm * (3.0 - 2.0 * sm) * depth;
            if ans && fm {
                answer += v;
            } else {
                reese += v;
            }
        }
    }
    (clipf(reese, 0.0, 1.0), clipf(answer, 0.0, 1.0))
}

#[derive(Clone, Default)]
pub struct Snare {
    h: Hdr,
    hit: Env,
    rim: [Biquad; 4],
    body: Sine,
    body_f: Line,
    body_env: Env,
    bp: Biquad,
    noise_env: Env,
    crunch: Crunch,
    amp: f32,
    tone: f32,
    tune: f32,
    /// `machine` (`x_kit`): a drum machine's snare, two short tones that
    /// start at the top of their wave and a burst of high-passed noise.
    machine: f32,
    m_osc: [Sine; 2],
    m_env: [Env; 3],
    m_hp: Biquad,
}
impl Snare {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let deep = arg(p[np::DEEP], 0.0);
        // `pitch` (the build roll, `x_snare_build`) tunes the rim and the
        // body by that much, and the noise by its square root.
        let pt = clipf(arg(p[np::PITCH], 1.0), 0.5, 2.5);
        self.tune = (1.0 - deep * 0.3) * pt;
        // The longest part is a 0.4 s envelope, and 50 ms of silence.
        self.h.start(born, wait, 0.46, cx.sr);
        self.hit = Env::perc(0.0003, 0.004, 1.0, -4.0);
        let f = [437.0, 911.0, 1733.0, 2690.0];
        let d = [0.035, 0.028, 0.018, 0.01];
        for j in 0..4 {
            self.rim[j] = Biquad::new(ringz(f[j] * self.tune, d[j], cx.sr));
        }
        self.body = Sine::new(0.0);
        self.body_f = Line::exp(235.0, 178.0, 0.05, cx.sr);
        self.body_env = Env::perc(0.001, 0.09, 1.0, -4.0);
        self.bp = Biquad::new(bpf(3600.0 * (1.0 - deep * 0.45) * pt.sqrt(), 0.9, cx.sr));
        self.noise_env = Env::perc(0.001, arg(p[np::DECAY], 0.13) * (1.0 + deep * 0.6), 1.0, -5.0);
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.tone = arg(p[np::TONE], 0.0);
        self.machine = clipf(arg(p[np::MACHINE], 0.0), 0.0, 1.0);
        if self.machine > 0.0 {
            self.m_osc = [Sine::new(std::f32::consts::FRAC_PI_2); 2];
            self.m_env = [
                Env::perc(0.0003, 0.09, 1.0, -6.0),
                Env::perc(0.0003, 0.045, 1.0, -6.0),
                Env::perc(0.0003, arg(p[np::DECAY], 0.13) * (1.0 + deep * 0.6), 1.0, -6.0),
            ];
            self.m_hp = Biquad::new(hpf(2200.0 * (1.0 - deep * 0.45) * pt.sqrt(), cx.sr));
        }
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let a = [0.5, 0.35, 0.25, 0.12];
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let x = self.hit.next(cx.sr) * cx.rng.bi();
            let mut rim = 0.0;
            for j in 0..4 {
                rim += self.rim[j].next(x) * a[j];
            }
            rim *= 0.25;
            let mut sig = rim * (1.0 - self.tone * 0.6);
            if self.tone > 0.0 {
                let body = self.body.next(self.body_f.next() * self.tune, cx.isr) * self.body_env.next(cx.sr) * 0.5;
                let noise = self.bp.next(cx.rng.bi()) * self.noise_env.next(cx.sr) * 0.7;
                sig += (body + noise) * self.tone;
            }
            if self.machine > 0.0 {
                let m_tone = self.m_osc[0].next(238.0 * self.tune, cx.isr) * self.m_env[0].next(cx.sr) * 0.5
                    + self.m_osc[1].next(476.0 * self.tune, cx.isr) * self.m_env[1].next(cx.sr) * 0.3;
                let m_noise = self.m_hp.next(cx.rng.bi()) * self.m_env[2].next(cx.sr) * 0.5;
                let mach = (m_tone * (1.0 - self.tone * 0.5) + m_noise * (0.25 + 0.75 * self.tone)) * MACHINE_SNARE;
                // (By the roots: the two are different sounds, and in a
                // straight line the drum was 3 dB down half way.)
                sig = sig * (1.0 - self.machine).sqrt() + mach * self.machine.sqrt();
            }
            sig = self.crunch.next((sig * self.amp * 0.9).tanh());
            l[i] += sig;
            r[i] += sig;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- hat ----------------------------------------------------------------

#[derive(Clone, Default)]
pub struct Hat {
    h: Hdr,
    env: Env,
    sq: [Pulse; 6],
    bp: Biquad,
    hp: Biquad,
    nhp: Biquad,
    shake: Biquad,
    lp: Biquad,
    crunch: Crunch,
    ap: [Fos; 4],
    k: [f64; 4],
    amp: f32,
    organic: f32,
    phaser: f32,
    pan: (f32, f32),
    // The six squares' pitches: the hat's, or spread to a ride's (`ring`).
    f: [f32; 6],
    /// `machine` (`x_kit`): a drum machine's hat, shorter and all squares.
    machine: f32,
    /// The squares' last two sums (see `render`).
    sq1: f32,
    sq2: f32,
}
impl Hat {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let organic = arg(p[np::ORGANIC], 0.0);
        let machine = clipf(arg(p[np::MACHINE], 0.0), 0.0, 1.0);
        self.machine = machine;
        self.sq1 = 0.0;
        self.sq2 = 0.0;
        let decay = (arg(p[np::DECAY], 0.035) * (1.0 - 0.35 * machine)).max(0.001);
        let att = 0.0008 + organic * 0.004 * (1.0 - machine);
        self.h.start(born, wait, att + decay, cx.sr);
        self.env = Env::perc(att, decay, 1.0, -6.0);
        for s in self.sq.iter_mut() {
            *s = Pulse::default();
        }
        // `ring` (the break's ride): the squares spread apart, the band
        // opens downward and the note is as long as it is asked to be.
        // `tune` is the break's pitch. At 0 and 1 the hat is as it was.
        let ring = clipf(arg(p[np::RING], 0.0), 0.0, 1.0);
        let tune = clipf(arg(p[np::H_TUNE], 1.0), 0.25, 4.0);
        let spread = [0.0f32, 0.11, -0.06, 0.17, 0.29, -0.09];
        for (j, f) in [205.3f32, 304.4, 369.6, 522.7, 540.0, 800.0].iter().enumerate() {
            self.f[j] = f * 2.1 * tune * (1.0 + ring * spread[j]);
        }
        // (The squares follow the pitch; the band they are heard through
        // follows by its square root, or an octave up would be all above
        // hearing.)
        let ts = tune.sqrt();
        self.bp = Biquad::new(bpf((9200.0 * ts * (1.0 - 0.4 * ring)).min(cx.sr * 0.45), 0.7 + 0.5 * ring, cx.sr));
        self.hp = Biquad::new(hpf((6500.0 * ts * (1.0 - 0.45 * ring)).min(cx.sr * 0.45), cx.sr));
        self.nhp = Biquad::new(hpf(8000.0 * ts, cx.sr));
        self.shake = Biquad::new(bpf(5200.0, 0.6, cx.sr));
        self.lp = Biquad::new(lpf(linexp(arg(p[np::DEEP], 0.0), 0.0, 1.0, 16000.0, 3800.0), cx.sr));
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0), 5000.0, cx.sr);
        self.phaser = clipf(arg(p[np::PHASER], 0.0), 0.0, 1.0);
        let ph = arg(p[np::PH_HZ], 4000.0);
        for (j, m) in [0.6f32, 1.0, 1.7, 2.6].iter().enumerate() {
            let k = (std::f64::consts::PI * clipf(ph * m, 300.0, 18000.0).min(cx.sr * 0.49) as f64 / cx.sr as f64).tan();
            self.k[j] = (k - 1.0) / (k + 1.0);
            self.ap[j].clear();
        }
        // (The machine has no noise over its squares and none of the
        // shaker. What the hat's three parts add up to as it was, over what
        // they add up to with the machine's share of the two noises gone:
        // the hat is as loud all the way along the dial.)
        let oo = organic * (1.0 - machine);
        let na = (1.0 + (MACHINE_HAT[0].powi(2) - 1.0) * (1.0 - machine).powi(2)).sqrt();
        let mg = if machine > 0.0 {
            ((((1.0 - organic) * MACHINE_HAT[0]).powi(2) + (organic * MACHINE_HAT[1]).powi(2)) / (((1.0 - oo) * na).powi(2) + (oo * MACHINE_HAT[1]).powi(2))).sqrt()
        } else {
            1.0
        };
        self.amp = arg(p[np::AMP], 1.0) * mg;
        self.organic = oo;
        self.pan = pan2(arg(p[np::PAN], 0.25));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let f = self.f;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let mut sig;
            if self.organic < 1.0 {
                let mut sq = 0.0;
                for j in 0..6 {
                    sq += self.sq[j].next(f[j], 0.5, cx.isr);
                }
                // (This engine's squares lose their top to the way they are
                // band-limited: 0.8 dB at 8 kHz, 1.8 at 12, 3.3 at 16.
                // SuperCollider's do not. Under the hat's noise that is not
                // heard; the machine's hat is the squares alone, so by as
                // much as it is the machine's they are given it back.)
                if self.machine > 0.0 {
                    let a = 0.115 * self.machine;
                    let y = (1.0 + 2.0 * a) * self.sq1 - a * (sq + self.sq2);
                    self.sq2 = self.sq1;
                    self.sq1 = sq;
                    sq = y;
                }
                sig = self.hp.next(self.bp.next(sq / 6.0));
                if self.machine < 1.0 {
                    sig += self.nhp.next(cx.rng.bi()) * 0.12 * (1.0 - self.machine);
                }
            } else {
                sig = 0.0;
            }
            if self.organic > 0.0 {
                let shake = self.shake.next(cx.rng.bi()) * 0.35;
                sig += (shake - sig) * self.organic;
            }
            sig = self.lp.next(sig);
            sig = self.crunch.next(sig * self.env.next(cx.sr) * self.amp * 2.5);
            if self.phaser > 0.0 {
                let mut ap = sig as f64;
                for j in 0..4 {
                    ap = self.ap[j].next(ap, self.k[j], 1.0, -self.k[j]);
                }
                sig += (((sig + ap as f32) * 0.7) - sig) * self.phaser;
            }
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- chord stab ---------------------------------------------------------
// (Every oscillator starts at the top of its wave, as SuperCollider's do:
// the detuned saws of a stab begin together, and that is its attack.)

#[derive(Clone, Default)]
pub struct Stab {
    h: Hdr,
    env: Env,
    fenv: Env,
    saw_l: [Saw; 4],
    saw_r: [Saw; 4],
    saw_c: [Saw; 4],
    rl: Biquad,
    rr: Biquad,
    wob: Sine,
    wv: f32,
    car: [Sine; 4],
    modu: [Sine; 4],
    body: [Sine; 4],
    mod_env: Env,
    body_env: Env,
    tl: Biquad,
    tr: Biquad,
    hl: Biquad,
    hr: Biquad,
    cl: Crunch,
    cr: Crunch,
    freqs: [f32; 4],
    amp: f32,
    dark: f32,
    organic: f32,
    res: f32,
    // The metal chord (`x_chord_fm`).
    fm: f32,
    fm_ratio: f32,
    fm_car: [[Sine; 2]; 4],
    fm_mod: [Sine; 4],
    fm_idx: Env,
    fm_snap: Env,
    fm_bp: Biquad,
    fm_breath: Env,
    fm_hp: [Biquad; 2],
}

/// The metal chord's level against the saws', set by measurement so that
/// a stab peaks within 2 dB of where it did (the four colours are not
/// equally loud).
const STAB_FM: f32 = 0.2;
const SKANK_FM: f32 = 0.12;

impl Stab {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let organic = arg(p[np::ORGANIC], 0.0);
        let decay = arg(p[np::DECAY], 0.22).max(0.001);
        let cutoff = arg(p[np::CUTOFF], 1300.0);
        let crunch = arg(p[np::CRUNCH], 0.0);
        let def = [220.0, 261.6, 329.6, 392.0];
        for j in 0..4 {
            self.freqs[j] = arg(p[np::F0 + j], def[j]);
            self.saw_l[j] = Saw::default();
            self.saw_r[j] = Saw::default();
            self.saw_c[j] = Saw::default();
            self.car[j] = Sine::new(0.0);
            self.modu[j] = Sine::new(0.0);
            self.body[j] = Sine::new(0.0);
        }
        self.dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.55;
        self.h.start(born, wait, 0.004 + decay * (1.0 + organic), cx.sr);
        self.env = Env::perc(0.004, decay * (1.0 + organic), 1.0, -4.0);
        self.fenv = Env::new(&[cutoff * 3.5, cutoff, cutoff * 0.6], &[0.05, decay], &[Curve::Exp]);
        self.rl = Biquad::default();
        self.rr = Biquad::default();
        self.wob = Sine::new(cx.rng.range(0.0, std::f32::consts::TAU));
        self.wv = 1.0;
        self.mod_env = Env::perc(0.001, 0.05, 1.0, -4.0);
        self.body_env = Env::perc(0.001, 0.3, 1.0, -4.0);
        let t = lpf(clipf(2400.0 * self.dark, 200.0, 12000.0), cx.sr);
        self.tl = Biquad::new(t);
        self.tr = Biquad::new(t);
        let h = hpf(150.0, cx.sr);
        self.hl = Biquad::new(h);
        self.hr = Biquad::new(h);
        self.cl = Crunch::new(crunch, 3200.0, cx.sr);
        self.cr = Crunch::new(crunch, 3200.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.organic = organic;
        self.res = clipf(0.35, 0.1, 1.0);
        self.fm = clipf(arg(p[np::FM], 0.0), 0.0, 1.0);
        if self.fm > 0.0 {
            self.fm_ratio = arg(p[np::FM_RATIO], 2.0);
            self.fm_car = [[Sine::new(0.0); 2]; 4];
            self.fm_mod = [Sine::new(0.0); 4];
            self.fm_idx = Env::perc(0.001, 0.09, 1.0, -5.0);
            self.fm_snap = Env::perc(0.001, (decay * 0.7).max(0.06), 1.0, -5.0);
            self.fm_bp = Biquad::new(bpf(clipf(cutoff * 1.4, 200.0, 9000.0), 0.45, cx.sr));
            self.fm_breath = Env::perc(0.002, 0.055, 1.0, -4.0);
            // (A bending sine that is no harmonic of the note makes tones
            // under it: they are taken off here, and again with the rest.)
            self.fm_hp = [Biquad::new(hpf(150.0, cx.sr)); 2];
        }
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let detune = 0.006;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let fenv = self.fenv.next(cx.sr) * self.dark;
            if self.h.k % SUB as u64 == 0 {
                let c = rlpf(clipf(fenv, 100.0, 12000.0), self.res, cx.sr);
                self.rl.target(c);
                self.rr.target(c);
                self.wv = 1.0 + self.wob.next(0.7, 1.0 / kr) * 0.003;
            }
            let (mut sl, mut sr_) = (0.0, 0.0);
            if self.organic < 1.0 {
                let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
                for j in 0..4 {
                    let f = self.freqs[j];
                    a += self.saw_l[j].next(f * (1.0 - detune), cx.isr);
                    b += self.saw_r[j].next(f * (1.0 + detune), cx.isr);
                    c += self.saw_c[j].next(f, cx.isr);
                }
                sl = self.rl.next(a + c * 0.5) * 0.18;
                sr_ = self.rr.next(b + c * 0.5) * 0.18;
            }
            if self.organic > 0.0 {
                // An electric piano: a struck tine for each note, with a
                // slow wobble as if off tape.
                let me = self.mod_env.next(cx.sr) * 1.2;
                let be = self.body_env.next(cx.sr) * 0.35;
                let (mut tl, mut tr) = (0.0, 0.0);
                for j in 0..4 {
                    let f = self.freqs[j] * self.wv;
                    let pm = self.modu[j].next(f * 7.01, cx.isr) * me + self.body[j].next(f * 2.0, cx.isr) * be;
                    let s = self.car[j].next_pm(f, pm, cx.isr);
                    let (pl, pr) = pan2((j as f32 - 1.5) * 0.3);
                    tl += s * pl;
                    tr += s * pr;
                }
                let tl = self.tl.next(tl * 0.22);
                let tr = self.tr.next(tr * 0.22);
                sl += (tl - sl) * self.organic;
                sr_ += (tr - sr_) * self.organic;
            }
            if self.fm > 0.0 {
                // A struck metal chord: for each note a sine whose phase
                // another sine bends, hard at first and then not at all, a
                // pair a little apart on the two sides, and a puff of
                // noise on the front.
                let idx = self.fm * 3.2 * self.fm_idx.next(cx.sr);
                let (mut ml, mut mr) = (0.0, 0.0);
                for j in 0..4 {
                    let f = self.freqs[j];
                    let pm = self.fm_mod[j].next(f * self.fm_ratio, cx.isr) * idx;
                    ml += self.fm_car[j][0].next_pm(f * 0.996, pm, cx.isr);
                    mr += self.fm_car[j][1].next_pm(f * 1.004, pm, cx.isr);
                }
                let snap = self.fm_snap.next(cx.sr) * STAB_FM;
                let breath = self.fm_bp.next(cx.rng.bi()) * self.fm_breath.next(cx.sr) * 0.28;
                sl += ((self.fm_hp[0].next(ml) * snap + breath) - sl) * self.fm * 0.85;
                sr_ += ((self.fm_hp[1].next(mr) * snap + breath) - sr_) * self.fm * 0.85;
            }
            let e = self.env.next(cx.sr) * self.amp;
            let tick = self.cl.will_tick();
            l[i] += self.cl.next(self.hl.next(sl) * e);
            r[i] += self.cr.next_with(self.hr.next(sr_) * e, tick);
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- skank --------------------------------------------------------------

#[derive(Clone)]
pub struct Skank {
    h: Hdr,
    env: Env,
    pul: [Pulse; 4],
    tri: [Lfo; 4],
    pluck: [Pluck; 4],
    pink: [Pink; 4],
    hp: Biquad,
    lp: Biquad,
    crunch: Crunch,
    freqs: [f32; 4],
    amp: f32,
    organic: f32,
    pan: (f32, f32),
    fm: f32,
    fm_ratio: f32,
    fm_car: [Sine; 4],
    fm_mod: [Sine; 4],
    fm_idx: Env,
}
impl Skank {
    fn new(sr: f32, rng: &mut Xo) -> Skank {
        Skank {
            h: Hdr::default(),
            env: Env::default(),
            pul: [Pulse::default(); 4],
            tri: [Lfo::default(); 4],
            pluck: [Pluck::new(0.05, sr), Pluck::new(0.05, sr), Pluck::new(0.05, sr), Pluck::new(0.05, sr)],
            pink: [Pink::new(rng), Pink::new(rng), Pink::new(rng), Pink::new(rng)],
            hp: Biquad::default(),
            lp: Biquad::default(),
            crunch: Crunch::default(),
            freqs: [220.0; 4],
            amp: 0.0,
            organic: 0.0,
            pan: (0.7, 0.7),
            fm: 0.0,
            fm_ratio: 2.0,
            fm_car: [Sine::default(); 4],
            fm_mod: [Sine::default(); 4],
            fm_idx: Env::default(),
        }
    }
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let organic = arg(p[np::ORGANIC], 0.0);
        let decay = 0.06;
        let sus = 0.025 + organic * 0.04;
        let dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.5;
        self.h.start(born, wait, 0.002 + sus + decay, cx.sr);
        self.env = Env::linen(0.002, sus, decay, 1.0, Curve::Num(-4.0));
        let def = [220.0, 261.6, 329.6, 392.0];
        for j in 0..4 {
            self.freqs[j] = arg(p[np::F0 + j], def[j]);
            self.pul[j] = Pulse::default();
            self.tri[j] = Lfo::default();
            self.pluck[j].trigger(1.0 / self.freqs[j].max(21.0), 0.35, 0.45, cx.sr);
            // Strummed a few milliseconds apart.
            self.pluck[j].hold();
        }
        self.hp = Biquad::new(hpf(320.0, cx.sr));
        self.lp = Biquad::new(lpf(clipf(2600.0 * dark, 200.0, 12000.0), cx.sr));
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.organic = organic;
        self.pan = pan2(arg(p[np::PAN], -0.25));
        self.fm = clipf(arg(p[np::FM], 0.0), 0.0, 1.0);
        if self.fm > 0.0 {
            self.fm_ratio = arg(p[np::FM_RATIO], 2.0);
            self.fm_car = [Sine::new(0.0); 4];
            self.fm_mod = [Sine::new(0.0); 4];
            self.fm_idx = Env::perc(0.001, 0.04, 1.0, -5.0);
        }
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let mut sig = 0.0;
            if self.organic < 1.0 {
                for j in 0..4 {
                    let f = self.freqs[j];
                    sig += self.pul[j].next(f, 0.28, cx.isr) + Lfo::tri(self.tri[j].step(f * 2.0, cx.isr)) * 0.4;
                }
                sig *= 0.17;
            }
            if self.organic > 0.0 {
                let mut pl = 0.0;
                for j in 0..4 {
                    if self.h.k == (j as f32 * 0.006 * cx.sr) as u64 {
                        self.pluck[j].pluck();
                    }
                    let n = self.pink[j].next(cx.rng);
                    pl += self.pluck[j].next(n);
                }
                sig += (pl * 0.5 - sig) * self.organic;
            }
            if self.fm > 0.0 {
                // Two fifths of the way to the stab's metal chord.
                let idx = self.fm * 2.4 * self.fm_idx.next(cx.sr);
                let mut m = 0.0;
                for j in 0..4 {
                    let f = self.freqs[j];
                    let pm = self.fm_mod[j].next(f * self.fm_ratio, cx.isr) * idx;
                    m += self.fm_car[j].next_pm(f, pm, cx.isr);
                }
                sig += (m * SKANK_FM - sig) * self.fm * 0.4;
            }
            sig = self.lp.next(self.hp.next(sig));
            sig = self.crunch.next(sig * self.env.next(cx.sr) * self.amp);
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- organ bubble -------------------------------------------------------

#[derive(Clone, Default)]
pub struct Organ {
    h: Hdr,
    env: Env,
    osc: [[Sine; 5]; 3],
    click: Env,
    chp: Biquad,
    hp: Biquad,
    lp: Biquad,
    crunch: Crunch,
    freqs: [f32; 3],
    amp: f32,
    upper: f32,
    pan: (f32, f32),
}
impl Organ {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let dur = arg(p[np::DUR], 0.08).max(0.02);
        // (`attack` and `rel` are the pad's, `x_pad`: a slow front and a
        // long way out. As they rest the organ is the organ it was.)
        let attack = arg(p[np::ATTACK], 0.004).max(0.001);
        let rel = arg(p[np::REL], 0.035).max(0.005);
        self.h.start(born, wait, attack + dur + rel, cx.sr);
        self.env = Env::linen(attack, dur, rel, 1.0, Curve::Sine);
        let def = [220.0, 261.6, 329.6];
        for j in 0..3 {
            self.freqs[j] = arg(p[np::F0 + j], def[j]);
            self.osc[j] = [Sine::default(); 5];
        }
        self.click = Env::perc(0.0005, 0.004, 1.0, -4.0);
        self.chp = Biquad::new(hpf(2500.0, cx.sr));
        self.hp = Biquad::new(hpf(260.0, cx.sr));
        self.lp = Biquad::new(lpf(3200.0 * (1.0 - arg(p[np::DEEP], 0.0) * 0.5), cx.sr));
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.upper = 1.0 - arg(p[np::ORGANIC], 0.0) * 0.85;
        self.pan = pan2(arg(p[np::PAN], 0.3));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let m = [1.0, 2.0, 3.0, 4.0, 6.0];
        let a = [1.0, 0.55, 0.4 * self.upper, 0.2 * self.upper, 0.08 * self.upper];
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let mut sig = 0.0;
            for j in 0..3 {
                for k in 0..5 {
                    sig += self.osc[j][k].next(self.freqs[j] * m[k], cx.isr) * a[k];
                }
            }
            sig *= 0.07;
            if !self.click.done {
                sig += self.chp.next(cx.rng.bi()) * self.click.next(cx.sr) * 0.03;
            }
            sig = self.lp.next(self.hp.next(sig));
            sig = self.crunch.next(sig * self.env.next(cx.sr) * self.amp);
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- the visitors -------------------------------------------------------

/// Melodica: a reed. Two pulses and a saw a little apart, a breath of
/// noise, a scoop up into the note and a vibrato that arrives late.
///
/// `mellow` (`x_melodica_mellow`) takes the synthesizer out of it: the
/// scoop goes, the vibrato is a third of what it was, the first pulse is
/// nearer a square (hollow, where the narrow one buzzes) and quieter, the
/// saw is nearly gone, the band at 2.5 kHz that makes it honk is down, the
/// low-pass comes down to half, the front is slower and the way out
/// longer, and the whole voice is up to 4.4 dB quieter. At 0 it is the
/// melodica it was.
#[derive(Clone, Default)]
pub struct Melodica {
    h: Hdr,
    env: Env,
    vib: Sine,
    vib_hz: f32,
    vib_env: Env,
    scoop: Env,
    breath: Env,
    p1: Pulse,
    saw: Saw,
    p2: Pulse,
    nbp: Biquad,
    b1: Biquad,
    b2: Biquad,
    hp: Biquad,
    lp: Biquad,
    crunch: Crunch,
    freq: f32,
    amp: f32,
    pan: (f32, f32),
    mellow: f32,
}
impl Melodica {
    fn start(&mut self, p: &NoteArgs, m: f32, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 0.5).max(0.08);
        let (att, rel) = (0.035 + 0.045 * m, 0.14 + 0.2 * m);
        self.mellow = m;
        self.h.start(born, wait, att + hold + rel, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 0.8, 0.0], &[att, hold, rel], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-3.0)]);
        self.vib = Sine::new(0.0);
        self.vib_hz = 5.2 + cx.rng.range(-0.4, 0.4);
        self.vib_env = Env::new(&[0.0, 0.0, 1.0], &[0.18, 0.3], &[Curve::Lin]);
        self.scoop = Env::new(&[1.0, 0.0], &[0.07], &[Curve::Num(-3.0)]);
        self.breath = Env::new(&[0.6, 1.0, 0.9], &[0.05, hold], &[Curve::Lin]);
        self.p1 = Pulse::default();
        self.saw = Saw::default();
        self.p2 = Pulse::default();
        self.freq = arg(p[np::FREQ], 440.0);
        self.nbp = Biquad::new(bpf(clipf(self.freq * 3.0, 400.0, 9000.0), 0.6, cx.sr));
        self.b1 = Biquad::new(bpf(1100.0, 1.4, cx.sr));
        self.b2 = Biquad::new(bpf(2500.0, 0.8, cx.sr));
        self.hp = Biquad::new(hpf(250.0, cx.sr));
        self.lp = Biquad::new(lpf(4200.0 * (1.0 - arg(p[np::DEEP], 0.0) * 0.45) * (1.0 - 0.5 * m), cx.sr));
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0) * 0.5, 4500.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0) * (1.0 - 0.4 * m);
        self.pan = pan2(arg(p[np::PAN], -0.12));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let m = self.mellow;
            let vib = self.vib.next(self.vib_hz, cx.isr) * self.vib_env.next(cx.sr) * 0.006 * (1.0 - 0.67 * m);
            let f = self.freq * (1.0 - 0.4 * 0.03 * (1.0 - m) * self.scoop.next(cx.sr)) * (1.0 + vib);
            let breath = self.breath.next(cx.sr);
            let reed = self.p1.next(f, 0.32 + 0.12 * m + breath * 0.1 * (1.0 - m), cx.isr) * (0.6 - 0.2 * m)
                + self.saw.next(f * 1.003, cx.isr) * (0.3 - 0.25 * m)
                + self.p2.next(f * 0.997, 0.5, cx.isr) * 0.25;
            let mut sig = reed + self.nbp.next(cx.rng.bi()) * 0.06 * breath;
            // The box it sounds in.
            sig = self.b1.next(sig) + self.b2.next(sig) * (0.4 - 0.28 * m) + sig * 0.15;
            sig = self.lp.next(self.hp.next(sig));
            sig = self.crunch.next(sig * self.env.next(cx.sr) * self.amp * 0.7);
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Hand percussion: a tuned skin, a slap, or with `shake` a shaker.
#[derive(Clone, Default)]
pub struct Perc {
    h: Hdr,
    hit: Env,
    skin: Sine,
    bend: Env,
    skin_env: Env,
    modes: [Biquad; 3],
    pink: Option<Pink>,
    slap_hp: Biquad,
    slap_env: Env,
    sh_bp: Biquad,
    sh_env: Env,
    hp: Biquad,
    crunch: Crunch,
    f: f32,
    amp: f32,
    slap: f32,
    shake: f32,
    pan: (f32, f32),
    /// 0 the hand drum; 1 a ping, 2 a tap (the clicks and taps).
    mode: u8,
    m_osc: [Sine; 2],
    m_env: [Env; 2],
    m_f: [f32; 2],
    m_hp: [Biquad; 2],
    m_tick_hp: Biquad,
    m_tick: Env,
}
impl Perc {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let decay = arg(p[np::DECAY], 0.18).max(0.001);
        self.mode = clipf(arg(p[np::MODE], 0.0), 0.0, 2.0).round() as u8;
        if self.mode > 0 {
            // A tone that dies away by 60 dB in `decay`, as a filter rings
            // when it is flicked; the tap has a second mode and a tick of
            // noise.
            let mf = clipf(arg(p[np::FREQ], 190.0), 300.0, 9000.0);
            self.h.start(born, wait, decay + 0.05, cx.sr);
            self.m_f = [mf, (mf * 2.71).min(12000.0)];
            self.m_osc = [Sine::new(std::f32::consts::FRAC_PI_2); 2];
            self.m_env = [Env::perc(0.0, decay, 1.0, -6.908), Env::perc(0.0, decay * 0.6, 1.0, -6.908)];
            self.m_hp = [Biquad::new(hpf(300.0, cx.sr)); 2];
            self.m_tick_hp = Biquad::new(hpf(3000.0, cx.sr));
            self.m_tick = Env::perc(0.0003, 0.004, 1.0, -4.0);
            self.amp = arg(p[np::AMP], 1.0);
            self.pan = pan2(arg(p[np::PAN], 0.0));
            return;
        }
        self.f = arg(p[np::FREQ], 190.0) * (1.0 - arg(p[np::DEEP], 0.0) * 0.2);
        self.h.start(born, wait, decay + 0.35, cx.sr);
        self.hit = Env::perc(0.0005, 0.006, 1.0, -4.0);
        self.skin = Sine::new(0.0);
        self.bend = Env::perc(0.0, 0.03, 1.0, -4.0);
        self.skin_env = Env::perc(0.001, decay, 1.0, -5.0);
        let m = [1.59, 2.14, 2.65];
        let d = [0.5, 0.35, 0.25];
        for j in 0..3 {
            self.modes[j] = Biquad::new(ringz(self.f * m[j], decay * d[j], cx.sr));
        }
        if self.pink.is_none() {
            self.pink = Some(Pink::new(cx.rng));
        }
        self.slap_hp = Biquad::new(hpf(2200.0, cx.sr));
        self.slap_env = Env::perc(0.0005, 0.02, 1.0, -4.0);
        self.sh_bp = Biquad::new(bpf(6200.0, 0.5, cx.sr));
        self.sh_env = Env::perc(0.004, 0.05, 1.0, -4.0);
        self.hp = Biquad::new(hpf(140.0, cx.sr));
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0), 4000.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.slap = arg(p[np::SLAP], 0.2);
        self.shake = arg(p[np::SHAKE], 0.0);
        self.pan = pan2(arg(p[np::PAN], 0.0));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let a = [0.3, 0.2, 0.12];
        let dry = 1.0 - clipf(self.shake, 0.0, 1.0);
        if self.mode > 0 {
            for i in std::mem::take(&mut self.h.wait)..SUB {
                let mut sig = self.m_osc[0].next(self.m_f[0], cx.isr) * self.m_env[0].next(cx.sr);
                if self.mode == 2 {
                    let second = self.m_osc[1].next(self.m_f[1], cx.isr) * self.m_env[1].next(cx.sr);
                    sig = (sig + second * 0.5 + self.m_tick_hp.next(cx.rng.bi()) * self.m_tick.next(cx.sr) * 0.25) * 0.7;
                }
                // Nothing under 300 Hz, and no crunch.
                let sig = self.m_hp[0].next(sig);
                let sig = (self.m_hp[1].next(sig) * self.amp * 0.5).tanh();
                l[i] += sig * self.pan.0;
                r[i] += sig * self.pan.1;
                self.h.k += 1;
                if self.h.k >= self.h.end {
                    self.h.on = false;
                    break;
                }
            }
            return;
        }
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let mut sig = 0.0;
            if dry > 0.0 {
                let skin = self.skin.next(self.f * (1.0 + self.bend.next(cx.sr) * 0.35), cx.isr) * self.skin_env.next(cx.sr);
                let x = self.hit.next(cx.sr) * self.pink.as_mut().unwrap().next(cx.rng);
                let mut modes = 0.0;
                for j in 0..3 {
                    modes += self.modes[j].next(x) * a[j];
                }
                let sl = self.slap_hp.next(cx.rng.bi()) * self.slap_env.next(cx.sr) * self.slap;
                sig = (skin + modes * 0.2 + sl) * dry;
            }
            if self.shake > 0.0 {
                sig += self.sh_bp.next(cx.rng.bi()) * self.sh_env.next(cx.sr) * self.shake;
            }
            sig = self.hp.next(sig);
            sig = self.crunch.next((sig * self.amp * 0.5).tanh());
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Machine percussion (`x_machine_perc`), on the hand drums' strip: a drum
/// machine's cowbell (`kind` 0: two squares a fifth and a bit apart through
/// a band-pass), clave (1: one tone, gone in `decay`) and tom (2: a sine
/// that falls to its note in 60 ms, and a tick of noise). Nothing under
/// 180 Hz. See `sdMPerc` in band.scd.
#[derive(Clone, Default)]
pub struct MPerc {
    h: Hdr,
    kind: u8,
    f: f32,
    sq: [Pulse; 2],
    bp: Biquad,
    osc: Sine,
    env: [Env; 3],
    tick_hp: Biquad,
    hp: [Biquad; 2],
    crunch: Crunch,
    amp: f32,
    pan: (f32, f32),
}
impl MPerc {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let d = arg(p[np::DECAY], 0.2).max(0.005);
        self.kind = clipf(arg(p[np::KIND], 0.0).round(), 0.0, 2.0) as u8;
        self.f = arg(p[np::FREQ], 540.0);
        self.h.start(born, wait, d + 0.15, cx.sr);
        match self.kind {
            0 => {
                self.sq = [Pulse::default(); 2];
                self.bp = Biquad::new(bpf((self.f * 4.889).min(12000.0), 0.7, cx.sr));
                self.env = [Env::perc(0.0005, 0.018, 1.0, -4.0), Env::perc(0.0005, d, 1.0, -5.0), Env::default()];
            }
            1 => {
                self.osc = Sine::new(std::f32::consts::FRAC_PI_2);
                self.env = [Env::perc(0.0, d, 1.0, -6.908), Env::default(), Env::default()];
            }
            _ => {
                self.osc = Sine::new(0.0);
                self.env = [Env::perc(0.0, 0.06, 1.0, -4.0), Env::perc(0.001, d, 1.0, -4.0), Env::perc(0.0005, 0.01, 1.0, -4.0)];
                self.tick_hp = Biquad::new(hpf(2000.0, cx.sr));
            }
        }
        self.hp = [Biquad::new(hpf(180.0, cx.sr)); 2];
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0), 4000.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.pan = pan2(arg(p[np::PAN], 0.0));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let sig = match self.kind {
                0 => {
                    let sq = self.sq[0].next(self.f, 0.5, cx.isr) + self.sq[1].next(self.f * 1.4815, 0.5, cx.isr);
                    self.bp.next(sq) * (self.env[0].next(cx.sr) * 0.7 + self.env[1].next(cx.sr) * 0.5)
                }
                1 => self.osc.next(self.f, cx.isr) * self.env[0].next(cx.sr),
                _ => {
                    let f = self.f * (1.0 + self.env[0].next(cx.sr) * 0.6);
                    self.osc.next(f, cx.isr) * self.env[1].next(cx.sr) + self.tick_hp.next(cx.rng.bi()) * self.env[2].next(cx.sr) * 0.15
                }
            };
            let sig = self.hp[0].next(sig);
            let sig = self.hp[1].next(sig);
            let sig = self.crunch.next((sig * self.amp * 0.5).tanh());
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Sigh: a wordless voice. Two chord notes in saws with some air, through
/// three formants that move from "ah" to "oo" while the pitch sags.
#[derive(Clone, Default)]
pub struct Sigh {
    h: Hdr,
    env: Env,
    m: Line,
    mv: f32,
    saws: [[Saw; 2]; 2],
    vib: [Sine; 2],
    vibv: [f32; 2],
    pink: Option<[Pink; 2]>,
    f1: [Biquad; 2],
    f2: [Biquad; 2],
    f3: [Biquad; 2],
    hp: [Biquad; 2],
    lp: [Biquad; 2],
    freqs: [f32; 2],
    amp: f32,
}
impl Sigh {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 3.0).max(0.5);
        let kr = cx.sr / SUB as f32;
        self.h.start(born, wait, hold + 0.4, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 0.7, 0.0], &[hold * 0.35, hold * 0.35, hold * 0.3 + 0.4], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-2.0)]);
        self.m = Line::lin(0.0, 1.0, hold, kr);
        self.freqs = [arg(p[np::F0], 196.0), arg(p[np::F0 + 1], 293.7)];
        for j in 0..2 {
            self.saws[j] = [Saw::default(), Saw::default()];
            self.vib[j] = Sine::new(cx.rng.range(0.0, std::f32::consts::TAU));
            self.f1[j] = Biquad::default();
            self.f2[j] = Biquad::default();
            self.f3[j] = Biquad::new(bpf(2600.0, 0.08, cx.sr));
            self.hp[j] = Biquad::new(hpf(200.0, cx.sr));
            self.lp[j] = Biquad::new(lpf(3500.0 * (1.0 - arg(p[np::DEEP], 0.0) * 0.4), cx.sr));
        }
        if self.pink.is_none() {
            self.pink = Some([Pink::new(cx.rng), Pink::new(cx.rng)]);
        }
        self.amp = arg(p[np::AMP], 1.0);
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                self.mv = self.m.next();
                for j in 0..2 {
                    self.vibv[j] = 1.0 + self.vib[j].next(4.6 + j as f32, 1.0 / kr) * 0.004;
                    self.f1[j].target(bpf(linexp(self.mv, 0.0, 1.0, 750.0, 320.0), 0.12, cx.sr));
                    self.f2[j].target(bpf(linexp(self.mv, 0.0, 1.0, 1200.0, 800.0), 0.1, cx.sr));
                }
            }
            let fall = 1.0 - 0.02 * self.mv * self.mv;
            let e = self.env.next(cx.sr) * self.amp * 6.0;
            let pink = self.pink.as_mut().unwrap();
            let mut out = [0.0f32; 2];
            for (c, o) in out.iter_mut().enumerate() {
                let det = if c == 0 { 1.0 } else { 1.004 };
                let mut src = 0.0;
                for j in 0..2 {
                    src += self.saws[j][c].next(self.freqs[j] * fall * self.vibv[j] * det, cx.isr);
                }
                let x = src * 0.2 + pink[c].next(cx.rng) * 0.08;
                let mut sig = self.f1[c].next(x) + self.f2[c].next(x) * 0.6 + self.f3[c].next(x) * 0.15;
                sig = self.lp[c].next(self.hp[c].next(sig));
                *o = (sig * e).tanh();
            }
            l[i] += out[0];
            r[i] += out[1];
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Siren: a square wave whose pitch an LFO sweeps between two notes.
#[derive(Clone, Default)]
pub struct Siren {
    h: Hdr,
    env: Env,
    lfo: Lfo,
    sink: Line,
    f: Ramp,
    pul: Pulse,
    saw: Saw,
    lp: Biquad,
    amp: f32,
    lo: f32,
    hi: f32,
    rate: f32,
    shape: usize,
}
impl Siren {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 2.0).max(0.2);
        let kr = cx.sr / SUB as f32;
        self.h.start(born, wait, 0.01 + hold + 0.08, cx.sr);
        self.env = Env::linen(0.01, hold, 0.08, 1.0, Curve::Lin);
        self.lfo = Lfo::default();
        self.sink = Line::lin(1.0, 1.0 - clipf(arg(p[np::FALL], 0.0), 0.0, 1.0) * 0.5, hold, kr);
        self.f = Ramp::default();
        self.pul = Pulse::default();
        self.saw = Saw::default();
        self.lp = Biquad::new(lpf(2800.0, cx.sr));
        self.amp = arg(p[np::AMP], 1.0);
        self.lo = clipf(arg(p[np::LO], 520.0), 200.0, 3000.0);
        self.hi = clipf(arg(p[np::HI], 1150.0), 200.0, 4000.0);
        self.rate = arg(p[np::RATE], 4.0);
        self.shape = clipf(arg(p[np::SHAPE], 0.0), 0.0, 2.0) as usize;
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                let ph = self.lfo.step(self.rate, 1.0 / kr);
                let lfo = match self.shape {
                    0 => Lfo::tri(ph),
                    1 => Lfo::saw(ph),
                    _ => Lfo::pulse(ph, 0.5) * 2.0 - 1.0,
                };
                let f = linexp(lfo, -1.0, 1.0, self.lo, self.hi) * self.sink.next();
                // Two notes in turn step; the others glide.
                if self.shape == 2 {
                    self.f = Ramp::default();
                }
                self.f.target(f);
            }
            let f = self.f.next();
            let sig = self.lp.next(self.pul.next(f, 0.5, cx.isr) + self.saw.next(f, cx.isr) * 0.3) * 0.34;
            let out = sig * self.env.next(cx.sr) * self.amp;
            l[i] += out;
            r[i] += out;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Horn: the counter-line. Two saws a little apart through a low-pass
/// that opens with the tongue and closes as the note is held.
#[derive(Clone, Default)]
pub struct Horn {
    h: Hdr,
    env: Env,
    vib: Sine,
    vib_hz: f32,
    vib_env: Env,
    drop: Env,
    up: Env,
    blow: Env,
    s1: Saw,
    s2: Saw,
    rlpf: Biquad,
    nbp: Biquad,
    hp1: Biquad,
    hp2: Biquad,
    lp: Biquad,
    crunch: Crunch,
    freq: f32,
    amp: f32,
    fall: f32,
    deep: f32,
    pan: (f32, f32),
}
impl Horn {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 0.5).max(0.08);
        self.h.start(born, wait, 0.045 + hold + 0.16, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 0.75, 0.0], &[0.045, hold, 0.16], &[Curve::Num(2.0), Curve::Num(-1.0), Curve::Num(-3.0)]);
        self.vib = Sine::new(0.0);
        self.vib_hz = 4.6 + cx.rng.range(-0.3, 0.3);
        self.vib_env = Env::new(&[0.0, 0.0, 1.0], &[0.25, 0.35], &[Curve::Lin]);
        self.drop = Env::new(&[0.0, 0.0, 1.0], &[hold * 0.6, hold * 0.4 + 0.16], &[Curve::Num(2.0)]);
        self.up = Env::new(&[1.0, 0.0], &[0.06], &[Curve::Num(-3.0)]);
        self.blow = Env::new(&[0.2, 1.0, 0.5], &[0.07, hold], &[Curve::Num(2.0), Curve::Num(-2.0)]);
        self.s1 = Saw::default();
        self.s2 = Saw::default();
        self.freq = arg(p[np::FREQ], 220.0);
        self.rlpf = Biquad::default();
        self.nbp = Biquad::new(bpf(clipf(self.freq * 4.0, 500.0, 6000.0), 0.8, cx.sr));
        let h = hpf(130.0, cx.sr);
        self.hp1 = Biquad::new(h);
        self.hp2 = Biquad::new(h);
        self.lp = Biquad::new(lpf(4800.0, cx.sr));
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0) * 0.5, 4500.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.fall = clipf(arg(p[np::FALL], 0.0), 0.0, 1.0);
        self.deep = arg(p[np::DEEP], 0.0);
        self.pan = pan2(arg(p[np::PAN], 0.18));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let vib = self.vib.next(self.vib_hz, cx.isr) * self.vib_env.next(cx.sr) * 0.005;
            let drop = 1.0 - self.fall * 0.11 * self.drop.next(cx.sr);
            // It comes up into the note from a little under.
            let f = self.freq * (1.0 - 0.02 * self.up.next(cx.sr)) * (1.0 + vib) * drop;
            let blow = self.blow.next(cx.sr);
            if self.h.k % SUB as u64 == 0 {
                self.rlpf.target(rlpf(clipf(f * (3.0 + 6.0 * blow) * (1.0 - self.deep * 0.4), 200.0, 6500.0), 0.65, cx.sr));
            }
            let saw = self.s1.next(f, cx.isr) * 0.55 + self.s2.next(f * 1.006, cx.isr) * 0.45;
            let mut sig = self.rlpf.next(saw);
            sig += self.nbp.next(cx.rng.bi()) * 0.06 * blow;
            sig = self.lp.next(self.hp2.next(self.hp1.next(sig)));
            sig = self.crunch.next(sig * self.env.next(cx.sr) * self.amp * 0.6);
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Makes the drone, through its strip, 16 to 18 dB under the dry band.
const DRONE_GAIN: f32 = 0.17;

/// Drone: the sixth visitor. Bowed glass: three pitches, each a pair of
/// tones a third of a percent apart on the two sides, with two faint upper
/// partials that are not quite harmonics, a slow unsteadiness as of a bow,
/// and a narrow band of noise at the pitch for the rosin. See `sdDrone`.
#[derive(Clone, Default)]
pub struct Drone {
    h: Hdr,
    env: Env,
    osc: [[[Sine; 3]; 2]; 3],
    drift: [[LfNoise; 2]; 3],
    dv: [[f32; 2]; 3],
    pink: Option<[[Pink; 2]; 3]>,
    air: [[Biquad; 2]; 3],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    freqs: [f32; 3],
    amp: f32,
}
impl Drone {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 20.0).max(1.0);
        self.h.start(born, wait, hold + 1.2, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 1.0, 0.0], &[hold * 0.4, hold * 0.25, hold * 0.35 + 1.2], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-2.0)]);
        let def = [147.0, 220.0, 165.0];
        if self.pink.is_none() {
            self.pink = Some(std::array::from_fn(|_| [Pink::new(cx.rng), Pink::new(cx.rng)]));
        }
        for j in 0..3 {
            self.freqs[j] = arg(p[np::F0 + j], def[j]);
            for c in 0..2 {
                self.osc[j][c] = [Sine::new(0.0); 3];
                self.drift[j][c] = LfNoise::new(cx.rng);
                self.dv[j][c] = 1.0;
                self.air[j][c] = Biquad::new(bpf(self.freqs[j], 0.06, cx.sr));
            }
        }
        let h = hpf(180.0, cx.sr);
        self.hp = [[Biquad::new(h); 2]; 2];
        self.lp = [Biquad::new(lpf(3200.0 * (1.0 - 0.45 * clipf(arg(p[np::DEEP], 0.0), 0.0, 1.0)), cx.sr)); 2];
        self.amp = arg(p[np::AMP], 1.0);
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let w = [1.0, 0.8, 0.6];
        let pink = self.pink.as_mut().unwrap();
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                for j in 0..3 {
                    for c in 0..2 {
                        self.dv[j][c] = 1.0 + self.drift[j][c].step1(0.15, kr, cx.rng) * 0.004;
                    }
                }
            }
            let e = self.env.next(cx.sr) * self.amp;
            let mut out = [0.0f32; 2];
            for (c, o) in out.iter_mut().enumerate() {
                let mut sig = 0.0;
                for j in 0..3 {
                    let f = self.freqs[j] * self.dv[j][c] * if c == 0 { 1.0 } else { 1.0035 };
                    let tone = self.osc[j][c][0].next(f, cx.isr) + self.osc[j][c][1].next(f * 2.003, cx.isr) * 0.25 + self.osc[j][c][2].next(f * 3.011, cx.isr) * 0.1;
                    sig += tone * w[j] + self.air[j][c].next(pink[j][c].next(cx.rng)) * 2.0;
                }
                let sig = self.hp[c][0].next(sig * DRONE_GAIN);
                let sig = self.hp[c][1].next(sig);
                *o = self.lp[c].next(sig) * e;
            }
            l[i] += out[0];
            r[i] += out[1];
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Acid / darkpsy squelch voice (`x_seq` on stab, `x_squelch` bursts on perc).
/// Mirrors `sdAcid` in `engine/band.scd`.
#[derive(Clone, Default)]
pub struct Acid {
    h: Hdr,
    env: Env,
    f_env: Env,
    ch_env: Env,
    sweep: Line,
    chirp: Sine,
    saw: Saw,
    pulse: Pulse,
    fm_car: Sine,
    fm_mod: Sine,
    rlpf: Biquad,
    bpf1: Biquad,
    bpf2: Biquad,
    hp1: Biquad,
    hp2: Biquad,
    lp: Biquad,
    crunch: Crunch,
    freq: f32,
    amp: f32,
    cutoff: f32,
    rq: f32,
    accent: f32,
    squelch: f32,
    fm_ratio: f32,
    chirp_hz: f32,
    vowel: f32,
    dark: f32,
    sw: f32,
    pan: (f32, f32),
}
impl Acid {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 0.14).max(0.03);
        let sq = clipf(arg(p[np::ACID_SQUELCH], 0.0), 0.0, 1.0);
        let deep = clipf(arg(p[np::DEEP], 0.0), 0.0, 1.0);
        let dark = 1.0 - deep * 0.45;
        let vowel = clipf(arg(p[np::ACID_VOWEL], 0.5), 0.0, 1.0);
        self.h.start(born, wait, hold + 0.06, cx.sr);
        self.env = Env::perc(0.003, hold + 0.05, 1.0, -4.0);
        self.f_env = Env::perc(0.002, (hold * 0.85).max(0.03), 1.0, -5.0);
        self.ch_env = Env::perc(0.002, (hold * 0.7).max(0.025), 1.0, -4.0);
        self.sweep = Line::lin(1.0 + sq * (vowel - 0.5) * 0.55, 1.0 - sq * (vowel - 0.5) * 0.35, hold, cx.sr / SUB as f32);
        self.chirp = Sine::new(0.0);
        self.saw = Saw::default();
        self.pulse = Pulse::default();
        self.fm_car = Sine::new(0.0);
        self.fm_mod = Sine::new(0.0);
        self.rlpf = Biquad::default();
        self.bpf1 = Biquad::default();
        self.bpf2 = Biquad::default();
        let hp = hpf(190.0, cx.sr);
        self.hp1 = Biquad::new(hp);
        self.hp2 = Biquad::new(hp);
        self.lp = Biquad::new(lpf(clipf(7500.0 * dark, 800.0, 12000.0), cx.sr));
        self.crunch = Crunch::new(clipf(arg(p[np::CRUNCH], 0.0), 0.0, 1.0) * 0.5, 4200.0, cx.sr);
        self.freq = arg(p[np::FREQ], 220.0);
        self.amp = arg(p[np::AMP], 1.0);
        self.cutoff = arg(p[np::CUTOFF], 900.0);
        self.rq = clipf(0.55 - clipf(arg(p[np::ACID_RES], 0.35), 0.0, 1.0) * 0.35, 0.18, 0.7);
        self.accent = clipf(arg(p[np::ACID_ACCENT], 0.4), 0.0, 1.0);
        self.squelch = sq;
        self.fm_ratio = clipf(arg(p[np::ACID_FM_RATIO], 2.76), 0.5, 8.0);
        self.chirp_hz = clipf(arg(p[np::ACID_CHIRP_HZ], 28.0), 8.0, 80.0);
        self.vowel = vowel;
        self.dark = dark;
        self.sw = 1.0 + sq * (vowel - 0.5) * 0.55;
        self.pan = pan2(arg(p[np::PAN], 0.0));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let sq = self.squelch;
        let drive = 1.2 + self.accent * 1.8 + sq * 1.4;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let e = self.env.next(cx.sr);
            let fe = self.f_env.next(cx.sr);
            let ce = self.ch_env.next(cx.sr);
            if self.h.k % SUB as u64 == 0 {
                self.sw = self.sweep.next();
                let cut = clipf(self.cutoff * (0.45 + fe * (1.2 + self.accent * 2.6)) * self.dark, 180.0, 9500.0);
                self.rlpf.target(rlpf(cut, self.rq, cx.sr));
                if sq > 0.0 {
                    let v0 = self.vowel;
                    let f1 = clipf(320.0 + 520.0 * v0 + fe * (380.0 - 700.0 * v0), 240.0, 1200.0);
                    let f2 = clipf(950.0 + 1350.0 * (1.0 - v0) + fe * (900.0 * (v0 - 0.5)), 650.0, 3200.0);
                    self.bpf1.target(bpf(f1, 0.14, cx.sr));
                    self.bpf2.target(bpf(f2, 0.12, cx.sr));
                }
            }
            let ch = if sq > 0.0 { 1.0 + self.chirp.next(self.chirp_hz, cx.isr) * sq * 0.18 * ce } else { 1.0 };
            let f = clipf(self.freq * self.sw * ch, 120.0, 6000.0);
            let saw = self.saw.next(f, cx.isr) * 0.65 + self.pulse.next(f * 1.004, 0.38, cx.isr) * 0.35;
            let src = if sq > 0.0 {
                let pm = self.fm_mod.next(f * self.fm_ratio, cx.isr) * (1.2 + sq * 3.6) * fe;
                let fm = self.fm_car.next_pm(f, pm, cx.isr);
                (saw * (1.0 - sq * 0.45) + fm * sq * 0.85) * drive
            } else {
                saw * drive
            };
            let drv = src.tanh();
            let acid = self.rlpf.next(drv);
            let mut sig = if sq > 0.0 {
                let form = self.bpf1.next(drv) * 1.6 + self.bpf2.next(drv) * 1.3;
                acid + (form - acid) * (sq * 0.75)
            } else {
                acid
            };
            sig = self.lp.next(self.hp2.next(self.hp1.next(sig)));
            sig = self.crunch.next((sig * e * self.amp * 0.28).tanh());
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- house --------------------------------------------------------------
// Five voices for house music, none with a strip of its own. Ports of
// `sdClap`, `sdHouseBass`, `sdPiano`, `sdVox` and `sdSweep` in
// `engine/band.scd`: what each is, is said there.

/// Clap (`x_clap`), on the snare's strip: three short bursts of
/// band-passed noise 8 ms apart with slight stereo spread and a stereo tail.
#[derive(Clone, Default)]
pub struct Clap {
    h: Hdr,
    bursts: [Env; 3],
    tail: Env,
    bp1l: Biquad,
    bp1r: Biquad,
    bp2l: Biquad,
    bp2r: Biquad,
    hpl: Biquad,
    hpr: Biquad,
    cl: Crunch,
    cr: Crunch,
    amp: f32,
    pan: (f32, f32),
}
impl Clap {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        // (`pitch`, the build roll's, moves both bands by that much.)
        let dark = (1.0 - arg(p[np::DEEP], 0.0) * 0.3) * clipf(arg(p[np::PITCH], 1.0), 0.5, 2.5);
        let d = arg(p[np::DECAY], 0.15).max(0.03);
        let crunch = arg(p[np::CRUNCH], 0.0);
        self.h.start(born, wait, 0.045 + d, cx.sr);
        let late = [Curve::Lin, Curve::Lin, Curve::Num(-4.0)];
        self.bursts = [
            Env::perc(0.0005, 0.008, 1.0, -4.0),
            Env::new(&[0.0, 0.0, 1.0, 0.0], &[0.008, 0.0005, 0.008], &late),
            Env::new(&[0.0, 0.0, 1.0, 0.0], &[0.016, 0.0005, 0.008], &late),
        ];
        self.tail = Env::new(&[0.0, 0.0, 1.0, 0.0], &[0.024, 0.0005, d], &[Curve::Lin, Curve::Lin, Curve::Num(-5.0)]);
        let b1 = bpf(1250.0 * dark, 0.55, cx.sr);
        let b2 = bpf(2600.0 * dark, 0.9, cx.sr);
        let hp = hpf(400.0, cx.sr);
        self.bp1l = Biquad::new(b1);
        self.bp1r = Biquad::new(b1);
        self.bp2l = Biquad::new(b2);
        self.bp2r = Biquad::new(b2);
        self.hpl = Biquad::new(hp);
        self.hpr = Biquad::new(hp);
        self.cl = Crunch::new(crunch, 4200.0, cx.sr);
        self.cr = Crunch::new(crunch, 4200.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        // (`Balance2`, equal power, at a level of the square root of two:
        // in the middle each side is as it came.)
        let pan = clipf(arg(p[np::PAN], 0.0), -1.0, 1.0);
        self.pan = if pan == 0.0 { (0.5f32.sqrt(), 0.5f32.sqrt()) } else { pan2(pan) };
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let nl = cx.rng.bi();
            let nr = cx.rng.bi();
            let b1 = self.bursts[0].next(cx.sr);
            let b2 = self.bursts[1].next(cx.sr);
            let b3 = self.bursts[2].next(cx.sr);
            let tail = self.tail.next(cx.sr);
            let sl = self.hpl.next(self.bp1l.next(nl) * (b1 * 1.15 + b2 * 0.85 + b3 + tail) * 1.6 + self.bp2l.next(nl) * tail * 0.35);
            let sr_ = self.hpr.next(self.bp1r.next(nr) * (b1 * 0.85 + b2 * 1.15 + b3 + tail) * 1.6 + self.bp2r.next(nr) * tail * 0.35);
            let tick = self.cl.will_tick();
            let sl = self.cl.next((sl * self.amp * 0.9).tanh());
            let sr_ = self.cr.next_with((sr_ * self.amp * 0.9).tanh(), tick);
            l[i] += sl * self.pan.0 * std::f32::consts::SQRT_2;
            r[i] += sr_ * self.pan.1 * std::f32::consts::SQRT_2;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// House bass (`x_bass_layer`), on the second bass's strip: an M1-style
/// percussive organ, a tech-house pluck or a stereo-widened reese over the
/// bass's body, following glide and tail, with no sub of its own.
#[derive(Clone, Default)]
pub struct HouseBass {
    h: Hdr,
    env: Env,
    fall: Env,
    perc3: Env,
    line: Line,
    bend: Env,
    tail: f32,
    fnow: f32,
    sines: [Sine; 4],
    click_bp: Biquad,
    click: Env,
    saws: [Saw; 3],
    pulse: Pulse,
    rl_l: Biquad,
    rl_r: Biquad,
    hp1l: Biquad,
    hp1r: Biquad,
    hp2l: Biquad,
    hp2r: Biquad,
    cl: Crunch,
    cr: Crunch,
    amp: f32,
    dark: f32,
    kind: u8,
    // The reese's movement (`x_reese_move`).
    mv: f32,
    shape: u8,
    rate: f32,
    hold: f32,
    gain: f32,
    // The square and the log drum (`x_bass_alt`).
    sq_fall: Env,
    log_f: Env,
    log_env: Env,
    knock: Env,
    knock_bp: Biquad,
    tick: Env,
    // The wobble's score (`x_wobble`) and its answering voice.
    fig: usize,
    pos: f32,
    fm: bool,
    ride_f: f32,
    ride_f_lag: f32,
    ans: [Sine; 4],
    ans_hp: Biquad,
    // The square articulated (`x_square_art`): 0 as it was, 1 a stab, 2
    // a held note.
    art: u8,
    sq_cut: Env,
}
impl HouseBass {
    /// Where the reese's low-pass is now. At rest it follows the note, as
    /// it did. Moving, it rides from 180 Hz up by as much as three and a
    /// half octaves, over the note: opening, closing, one swell, or a
    /// wobble in time.
    fn reese_cut(&mut self, sr: f32) -> f32 {
        self.gain = 1.0;
        self.ride_f = 0.0;
        if self.mv > 0.0 && self.shape >= 4 {
            // (The score: `rate` is sixteenths a second. Shut, the reese
            // drops to three tenths; open, it comes down by 1 dB.)
            let t = self.h.k as f32 / sr;
            let (rr, rf) = wobble_at(self.fig, self.pos + t * self.rate, self.fm);
            self.ride_f = rf;
            self.gain = (0.3 + 0.7 * rr.sqrt()) * (1.0 - 0.1 * rr);
            190.0 * 2f32.powf((2.6 + self.mv) * rr)
        } else if self.mv > 0.0 {
            let t = self.h.k as f32 / sr;
            let ph = (t / self.hold).min(1.0);
            let m = match self.shape {
                0 => ph,
                1 => 1.0 - ph,
                2 => (ph * std::f32::consts::PI).sin(),
                _ => 0.5 - 0.5 * (std::f32::consts::TAU * self.rate * t).cos(),
            };
            // (An open filter is a louder reese: it comes down as it
            // opens, by 5 dB wide open, and peaks near where it did.)
            self.gain = 1.0 - 0.45 * self.mv * m;
            180.0 * 2f32.powf(3.5 * self.mv * m)
        } else {
            clipf(self.fnow * 4.5 * self.dark, 180.0, 1600.0)
        }
    }
    /// The reese's resonance: more under the score.
    fn reese_rq(&self) -> f32 {
        if self.shape >= 4 && self.mv > 0.0 {
            0.5 - 0.2 * self.mv
        } else {
            0.6 - 0.25 * self.mv
        }
    }
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 0.2).max(0.04);
        let attack = clipf(arg(p[np::ATTACK], 0.004), 0.002, 0.05);
        let lo_f = cx.lowest * 2.0;
        let freq = arg(p[np::FREQ], 98.0).max(lo_f);
        let from = arg(p[np::FROM], freq).max(lo_f);
        let kr = cx.sr / SUB as f32;
        self.line = Line::exp(from, freq, arg(p[np::SLIDE], 0.03).max(0.001), kr);
        self.bend = Env::new(&[0.0, 0.0, 1.0], &[hold * 0.55, hold * 0.45 + 0.1], &[Curve::Num(2.0)]);
        self.tail = clipf(arg(p[np::TAIL], 0.0), 0.0, 1.0);
        self.fnow = from;
        self.dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.4;
        self.kind = clipf(arg(p[np::KIND], 0.0).round(), 0.0, 4.0) as u8;
        // (The square articulated starts in 3 ms and ends in 25.)
        self.art = clipf(arg(p[np::SQ_ART], 0.0).round(), 0.0, 2.0) as u8;
        let (attack, release) = if self.art > 0 { (0.003, 0.025) } else { (attack, 0.05) };
        self.h.start(born, wait, attack + hold + release, cx.sr);
        self.env = Env::linen(attack, hold, release, 1.0, Curve::Sine);
        // (It starts at its top: a filter that is opened in a jump rings.)
        self.fall = Env::new(&[1.0, 0.0], &[(hold * 0.9).max(0.06)], &[Curve::Num(-4.0)]);
        self.perc3 = Env::new(&[1.0, 0.0], &[clipf(hold * 0.6, 0.035, 0.14)], &[Curve::Num(-5.0)]);
        self.sines = [Sine::new(0.0), Sine::new(0.5), Sine::new(1.1), Sine::new(0.0)];
        self.click_bp = Biquad::new(bpf(1800.0, 0.8, cx.sr));
        self.click = Env::perc(0.0005, 0.008, 1.0, -4.0);
        self.saws = [Saw::default(); 3];
        self.pulse = Pulse::default();
        // (The square falls in 50 ms to its held level; the log drum falls
        // a fourth to its note in 40 ms and dies away, with a knock.)
        if self.kind == 3 {
            self.sq_fall = Env::new(&[1.0, 0.0], &[if self.art == 1 { 0.035 } else { 0.05 }], &[Curve::Num(-4.0)]);
            self.sq_cut = Env::new(&[1.0, 0.0], &[0.03], &[Curve::Num(-4.0)]);
        }
        if self.kind == 4 {
            self.sines = [Sine::new(0.0), Sine::new(0.4), Sine::new(0.0), Sine::new(0.0)];
            self.log_f = Env::new(&[1.0, 0.0], &[0.04], &[Curve::Num(-3.0)]);
            self.log_env = Env::new(&[1.0, 0.0], &[clipf(hold + 0.12, 0.12, 0.45)], &[Curve::Num(-4.0)]);
            self.knock = Env::perc(0.0005, 0.012, 1.0, -4.0);
            self.knock_bp = Biquad::new(bpf(1100.0, 0.5, cx.sr));
            self.tick = Env::perc(0.0005, 0.03, 1.0, -4.0);
        }
        self.rl_l = Biquad::default();
        self.rl_r = Biquad::default();
        self.mv = clipf(arg(p[np::R_MOVE], 0.0), 0.0, 1.0);
        self.shape = clipf(arg(p[np::R_SHAPE], 0.0).round(), 0.0, 4.0) as u8;
        self.rate = arg(p[np::R_RATE], 2.0);
        self.fig = clipf(arg(p[np::R_FIG], 0.0).round(), 0.0, 2.0) as usize;
        self.pos = arg(p[np::R_POS], 0.0);
        self.fm = arg(p[np::R_FM], 0.0) > 0.5;
        self.ride_f = 0.0;
        self.ride_f_lag = 0.0;
        self.ans = [Sine::new(0.0); 4];
        self.ans_hp = Biquad::new(hpf(220.0, cx.sr));
        self.hold = hold;
        self.gain = 1.0;
        if self.kind == 2 {
            let c = rlpf(self.reese_cut(cx.sr), self.reese_rq(), cx.sr);
            self.rl_l = Biquad::new(c);
            self.rl_r = Biquad::new(c);
        }
        let hp = hpf(85.0, cx.sr);
        self.hp1l = Biquad::new(hp);
        self.hp1r = Biquad::new(hp);
        self.hp2l = Biquad::new(hp);
        self.hp2r = Biquad::new(hp);
        // (The square articulated takes less of the crunch.)
        let crunch = arg(p[np::CRUNCH], 0.0) * if self.art > 0 { 0.15 } else { 0.5 };
        self.cl = Crunch::new(crunch, 4000.0, cx.sr);
        self.cr = Crunch::new(crunch, 4000.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let lo_f = cx.lowest * 2.0;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                self.fnow = (self.line.next() * (1.0 - self.tail * 0.06 * self.bend.next(kr))).max(lo_f);
                if self.kind == 2 && self.h.k > 0 {
                    let c = rlpf(self.reese_cut(cx.sr), self.reese_rq(), cx.sr);
                    self.rl_l.target(c);
                    self.rl_r.target(c);
                }
            }
            let f = self.fnow;
            let fall = self.fall.next(cx.sr);
            let (sl, sr_) = match self.kind {
                0 => {
                    let p3 = self.perc3.next(cx.sr);
                    let mut o = self.sines[0].next(f, cx.isr) * 0.85
                        + self.sines[1].next(f * 2.0, cx.isr) * 0.22
                        + self.sines[2].next(f * 3.0, cx.isr) * 0.72 * (0.25 + 0.75 * p3)
                        + self.sines[3].next(f * 4.0, cx.isr) * 0.1;
                    o *= 0.65 + 0.35 * fall;
                    if !self.click.done {
                        o += self.click_bp.next(cx.rng.bi()) * self.click.next(cx.sr) * 0.55;
                    }
                    let v = o * 0.5;
                    (v, v)
                }
                1 => {
                    if self.h.k % SUB as u64 == 0 {
                        let c = rlpf(clipf(f * (1.5 + 9.0 * fall) * self.dark, 120.0, 5000.0), 0.4, cx.sr);
                        if self.h.k == 0 {
                            self.rl_l = Biquad::new(c);
                        } else {
                            self.rl_l.target(c);
                        }
                    }
                    let src = self.saws[0].next(f, cx.isr) * 0.7 + self.pulse.next(f, 0.45, cx.isr) * 0.4;
                    let v = self.rl_l.next(src) * (0.35 + 0.65 * fall) * 0.9;
                    (v, v)
                }
                3 => {
                    if self.h.k % SUB as u64 == 0 {
                        // (Articulated, the filter closes from sixteen
                        // times the note to five in 30 ms.)
                        let cut = if self.art > 0 { clipf(f * (5.0 + 11.0 * self.sq_cut.next(kr)) * self.dark, 400.0, 7000.0) } else { clipf(f * 14.0 * self.dark, 400.0, 6000.0) };
                        let c = rlpf(cut, 0.7, cx.sr);
                        if self.h.k == 0 {
                            self.rl_l = Biquad::new(c);
                        } else {
                            self.rl_l.target(c);
                        }
                    }
                    let floor = [0.45, 0.22, 0.5][self.art as usize];
                    let v = self.rl_l.next(self.pulse.next(f, 0.5, cx.isr)) * (floor + (1.0 - floor) * self.sq_fall.next(cx.sr)) * SQUARE_LEVEL * ART_LEVEL[self.art as usize];
                    (v, v)
                }
                4 => {
                    let lf = f * (1.0 + 0.3348 * self.log_f.next(cx.sr));
                    let mut v = ((self.sines[0].next(lf, cx.isr) + self.sines[1].next(lf * 2.0, cx.isr) * 0.55) * 1.6).tanh() * self.log_env.next(cx.sr);
                    if !self.knock.done {
                        v += self.knock_bp.next(cx.rng.bi()) * self.knock.next(cx.sr) * 0.6;
                    }
                    if !self.tick.done {
                        v += self.sines[2].next(lf * 3.01, cx.isr) * self.tick.next(cx.sr) * 0.25;
                    }
                    let v = v * LOG_LEVEL;
                    (v, v)
                }
                _ => {
                    let s_lo = self.saws[0].next(f * 0.989, cx.isr);
                    let s_mid = self.saws[1].next(f, cx.isr);
                    let s_hi = self.saws[2].next(f * 1.011, cx.isr);
                    let mut vl = self.rl_l.next(s_lo * 0.7 + s_mid * 0.5 + s_hi * 0.2) * 0.68 * self.gain;
                    let mut vr = self.rl_r.next(s_hi * 0.7 + s_mid * 0.5 + s_lo * 0.2) * 0.68 * self.gain;
                    // (The score's answering voice: the note's octave bent
                    // by the note and its twelfth by the octave, driven,
                    // and high-passed at 220 Hz after the drive.)
                    if self.shape >= 4 && self.fm && self.mv > 0.0 {
                        let rf = self.ride_f;
                        self.ride_f_lag += (rf - self.ride_f_lag) * (1.0 - (0.001f32.ln() / (0.004 * cx.sr)).exp()); // (60 dB in 4 ms, as `Lag.kr` counts it)
                        let idx = 1.0 + 5.0 * rf;
                        let m1 = self.ans[0].next(f, cx.isr) * idx;
                        let m2 = self.ans[1].next(f * 2.0, cx.isr) * idx * 0.6;
                        let a = self.ans[2].next_pm(f * 2.0, m1, cx.isr) + self.ans[3].next_pm(f * 3.0, m2, cx.isr) * 0.5;
                        let a = self.ans_hp.next((a * (1.5 + 2.0 * rf)).tanh()) * self.ride_f_lag * WOBBLE_ANSWER;
                        vl += a;
                        vr += a;
                    }
                    (vl, vr)
                }
            };
            // (Turned over: two high-passes at 85 Hz put the layer's lowest
            // octave half a turn ahead of the body's own harmonics there,
            // and the sum was less than the body alone. BUGS.md, 51.)
            let g = self.env.next(cx.sr) * self.amp * -0.5;
            let sl = self.hp2l.next(self.hp1l.next(sl));
            let sr_ = self.hp2r.next(self.hp1r.next(sr_));
            let tick = self.cl.will_tick();
            l[i] += self.cl.next((sl * g).tanh());
            r[i] += self.cr.next_with((sr_ * g).tanh(), tick);
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Piano (`x_piano`), on the stab's strip: for each of four notes a sine
/// bent by another at the same pitch, hard at the hammer, with an octave
/// string over it and the hammer's knock.
#[derive(Clone, Default)]
pub struct Piano {
    h: Hdr,
    env: Env,
    idx: Env,
    car: [Sine; 4],
    modu: [Sine; 4],
    car2: [Sine; 4],
    mod2: [Sine; 4],
    hammer_bp: Biquad,
    hammer: Env,
    hl: Biquad,
    hr: Biquad,
    ll: Biquad,
    lr: Biquad,
    cl: Crunch,
    cr: Crunch,
    freqs: [f32; 4],
    amp: f32,
    depth: f32,
}
impl Piano {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let d = arg(p[np::DECAY], 0.4).max(0.08);
        let dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.45;
        let crunch = arg(p[np::CRUNCH], 0.0);
        let def = [220.0, 261.6, 329.6, 392.0];
        for j in 0..4 {
            self.freqs[j] = arg(p[np::F0 + j], def[j]);
        }
        self.car = [Sine::new(0.0); 4];
        self.modu = [Sine::new(0.0); 4];
        self.car2 = [Sine::new(0.0); 4];
        self.mod2 = [Sine::new(0.0); 4];
        self.h.start(born, wait, 0.002 + d, cx.sr);
        self.env = Env::perc(0.002, d, 1.0, -4.0);
        self.idx = Env::perc(0.001, (d * 0.6).max(0.05), 1.0, -5.0);
        self.depth = (1.6 + 2.2 * clipf(arg(p[np::BRIGHT], 0.5), 0.0, 1.0)) * dark;
        self.hammer_bp = Biquad::new(bpf(2400.0, 0.7, cx.sr));
        self.hammer = Env::perc(0.0005, 0.012, 1.0, -4.0);
        let h = hpf(180.0, cx.sr);
        self.hl = Biquad::new(h);
        self.hr = Biquad::new(h);
        let lp = lpf(clipf(9000.0 * dark, 1500.0, 12000.0), cx.sr);
        self.ll = Biquad::new(lp);
        self.lr = Biquad::new(lp);
        self.cl = Crunch::new(crunch, 3600.0, cx.sr);
        self.cr = Crunch::new(crunch, 3600.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let idx = self.idx.next(cx.sr) * self.depth;
            let (mut sl, mut sr_) = (0.0, 0.0);
            for j in 0..4 {
                let f = self.freqs[j];
                let a = self.car[j].next_pm(f, self.modu[j].next(f, cx.isr) * idx, cx.isr);
                let b = self.car2[j].next_pm(f * 2.003, self.mod2[j].next(f * 2.0, cx.isr) * idx * 0.5, cx.isr) * 0.35;
                let (pl, pr) = pan2((j as f32 - 1.5) * 0.28);
                sl += (a + b) * pl;
                sr_ += (a + b) * pr;
            }
            let hammer = if self.hammer.done { 0.0 } else { self.hammer_bp.next(cx.rng.bi()) * self.hammer.next(cx.sr) * 0.25 };
            let e = self.env.next(cx.sr) * self.amp;
            let tick = self.cl.will_tick();
            l[i] += self.cl.next(self.ll.next(self.hl.next(sl * 0.16 + hammer)) * e);
            r[i] += self.cr.next_with(self.lr.next(self.hr.next(sr_ * 0.16 + hammer)) * e, tick);
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Supersaw (`x_super`), on the stab's strip for stabs and the
/// arpeggio's plucks and on the organ's for the pad: seven saws a note,
/// four notes, spread up to 30 cents either side and across the two
/// sides. A port of `sdSuper` in `engine/band.scd`: what each argument
/// is, is said there. Each saw starts late by a part of its own period,
/// as there, so that the 28 do not begin as one.
#[derive(Clone, Default)]
pub struct Super {
    h: Hdr,
    env: Env,
    fenv: Env,
    cut: Line,
    saw: [[Saw; 7]; 4],
    freq: [[f32; 7]; 4],
    late: [[u64; 7]; 4],
    sides: [(f32, f32); 7],
    rl: Biquad,
    rr: Biquad,
    hp: [[Biquad; 2]; 2],
    cl: Crunch,
    cr: Crunch,
    amp: f32,
    pluck: f32,
    dark: f32,
    cut_now: f32,
    pan: (f32, f32),
}
/// The supersaw's level, set by measurement against the stab it takes
/// over from (`superLevel` in `engine/seq.scd` is the sequencer's part).
const SUPER_GAIN: f32 = 0.1;
const SUPER_OFFS: [f32; 7] = [-1.0, -0.57, -0.18, 0.0, 0.18, 0.57, 1.0];
const SUPER_PANS: [f32; 7] = [-0.9, 0.6, -0.3, 0.0, 0.3, -0.6, 0.9];
const SUPER_PHASES: [f32; 7] = [0.0, 0.43, 0.87, 0.21, 0.64, 0.09, 0.52];
const SUPER_LESS: [f32; 4] = [1.0, 0.86, 0.72, 0.93];
impl Super {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let a = arg(p[np::S_ATTACK], 0.004).max(0.002);
        let hold = arg(p[np::DUR], 0.0).max(0.0);
        let r = arg(p[np::REL], 0.3).max(0.02);
        let detune = arg(p[np::DETUNE], 1.0);
        let def = [220.0, 261.6, 329.6, 392.0];
        for j in 0..4 {
            let f = arg(p[np::F0 + j], def[j]);
            for k in 0..7 {
                let fk = f * (1.0 + SUPER_OFFS[k] * 0.0175 * detune * SUPER_LESS[j]);
                self.saw[j][k] = Saw::default();
                self.freq[j][k] = fk;
                // (`DelayN`: a whole number of samples.)
                self.late[j][k] = ((((SUPER_PHASES[k] + j as f32 * 0.17) % 1.0) / fk).min(0.02) * cx.sr) as u64;
            }
        }
        for k in 0..7 {
            self.sides[k] = pan2(SUPER_PANS[k]);
        }
        self.dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.5;
        self.h.start(born, wait, a + hold + r, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 1.0, 0.0], &[a, hold, r], &[Curve::Sine, Curve::Lin, Curve::Num(-3.0)]);
        self.fenv = Env::perc(0.002, clipf(r * 0.5, 0.04, 0.4), 1.0, -4.0);
        let c0 = arg(p[np::CUTOFF], 2400.0).max(100.0);
        self.cut = Line::exp(c0, arg(p[np::CUT_TO], 2400.0).max(100.0), a + hold, cx.sr / SUB as f32);
        self.cut_now = c0;
        self.pluck = clipf(arg(p[np::S_PLUCK], 0.0), 0.0, 1.0);
        self.rl = Biquad::default();
        self.rr = Biquad::default();
        self.hp = [[Biquad::new(hpf(180.0, cx.sr)); 2]; 2];
        let crunch = arg(p[np::CRUNCH], 0.0);
        self.cl = Crunch::new(crunch, 3600.0, cx.sr);
        self.cr = Crunch::new(crunch, 3600.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.pan = pan2(arg(p[np::PAN], 0.0));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let fe = self.fenv.next(cx.sr);
            if self.h.k % SUB as u64 == 0 {
                self.cut_now = self.cut.next();
                let c = rlpf(clipf(self.cut_now * (1.0 + self.pluck * 3.0 * fe) * self.dark, 150.0, 14000.0), 0.6, cx.sr);
                self.rl.target(c);
                self.rr.target(c);
            }
            let (mut sl, mut sr_) = (0.0, 0.0);
            for j in 0..4 {
                for k in 0..7 {
                    if self.h.k >= self.late[j][k] {
                        let x = self.saw[j][k].next(self.freq[j][k], cx.isr);
                        let (gl, gr) = self.sides[k];
                        sl += x * gl;
                        sr_ += x * gr;
                    }
                }
            }
            let e = self.env.next(cx.sr) * self.amp * SUPER_GAIN;
            let sl = self.hp[0][0].next(self.rl.next(sl));
            let sl = self.hp[0][1].next(sl);
            let sr_ = self.hp[1][0].next(self.rr.next(sr_));
            let sr_ = self.hp[1][1].next(sr_);
            let tick = self.cl.will_tick();
            l[i] += self.cl.next(sl * e) * self.pan.0;
            r[i] += self.cr.next_with(sr_ * e, tick) * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Vocal chop (`x_vox`), on the melodica's strip: a saw and a pulse with
/// a little air through three formants with a gentle F2 diphthong glide.
#[derive(Clone, Default)]
pub struct Vox {
    h: Hdr,
    env: Env,
    scoop: Env,
    glide: Line,
    saw: Saw,
    pulse: Pulse,
    b: [Biquad; 3],
    f2_base: f32,
    hp: Biquad,
    lp: Biquad,
    crunch: Crunch,
    freq: f32,
    amp: f32,
    scoop_amt: f32,
    fnow: f32,
    pan: (f32, f32),
}
impl Vox {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 0.15).max(0.04);
        let v = clipf(arg(p[np::VOWEL], 0.0).round(), 0.0, 2.0) as usize;
        let kr = cx.sr / SUB as f32;
        self.h.start(born, wait, 0.006 + hold + 0.05, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 0.85, 0.0], &[0.006, hold, 0.05], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-3.0)]);
        self.scoop = Env::new(&[1.0, 0.0], &[0.05], &[Curve::Num(-3.0)]);
        self.glide = Line::lin(0.94, 1.06, hold, kr);
        self.f2_base = [1150.0, 1900.0, 820.0][v];
        self.saw = Saw::default();
        self.pulse = Pulse::default();
        self.b = [
            Biquad::new(bpf([800.0, 420.0, 460.0][v], 0.16, cx.sr)),
            Biquad::new(bpf(self.f2_base * 0.94, 0.14, cx.sr)),
            Biquad::new(bpf([2900.0, 2600.0, 2830.0][v], 0.12, cx.sr)),
        ];
        self.hp = Biquad::new(hpf(250.0, cx.sr));
        self.lp = Biquad::new(lpf(5000.0 * (1.0 - arg(p[np::DEEP], 0.0) * 0.4), cx.sr));
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0) * 0.5, 4500.0, cx.sr);
        self.freq = arg(p[np::FREQ], 260.0);
        self.amp = arg(p[np::AMP], 1.0);
        self.scoop_amt = arg(p[np::SCOOP], 0.3);
        self.fnow = self.freq;
        self.pan = pan2(arg(p[np::PAN], 0.0));
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                self.fnow = self.freq * (1.0 - self.scoop_amt * 0.12 * self.scoop.next(kr));
                let gl = self.glide.next();
                if self.h.k > 0 {
                    self.b[1].target(bpf(self.f2_base * gl, 0.14, cx.sr));
                }
            }
            let f = self.fnow;
            let src = self.saw.next(f, cx.isr) * 0.6 + self.pulse.next(f * 1.005, 0.3, cx.isr) * 0.4 + cx.rng.bi() * 0.05;
            let sig = self.b[0].next(src) + self.b[1].next(src) * 0.65 + self.b[2].next(src) * 0.28;
            let sig = self.lp.next(self.hp.next(sig));
            let sig = self.crunch.next((sig * self.env.next(cx.sr) * self.amp * 1.35).tanh() * 0.6);
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

/// Sweep (`x_riser`), on the sigh's strip: noise through a resonant band-pass
/// that climbs as it gets louder, or with `fall` sinks from a crash.
///
/// The pitched riser (`x_pitch_riser`) is a second layer, `pitch_mix` of it
/// against `noise_mix` of the noise: two saws a little apart and a sine an
/// octave over them, climbing `octaves` octaves from `root`, with a vibrato
/// that speeds up, through a low-pass that opens. And `impact`
/// (`x_drop_impact`, with `fall`) puts a splash of cymbal on the front of
/// the crash. With those three at rest it is the sweep it was, sample for
/// sample. (`engine/band.scd` has the figures.)
#[derive(Clone, Default)]
pub struct Sweep {
    h: Hdr,
    env: Env,
    prog: Line,
    bl: Biquad,
    br: Biquad,
    hl: Biquad,
    hr: Biquad,
    amp: f32,
    lo: f32,
    hi: f32,
    down: bool,
    lvl: f32,
    noise_mix: f32,
    // The pitched layer.
    pitch_mix: f32,
    root: f32,
    octaves: f32,
    vib: Sine,
    saw_l: Saw,
    saw_r: Saw,
    top: Sine,
    lp_l: Biquad,
    lp_r: Biquad,
    hp: [Biquad; 4],
    f_now: f32,
    det: f32,
    // The splash.
    impact: f32,
    splash: Env,
    sl: Biquad,
    sr: Biquad,
}
impl Sweep {
    fn start(&mut self, p: &NoteArgs, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 4.0).max(0.2);
        self.h.start(born, wait, 0.005 + hold + 0.03, cx.sr);
        self.env = Env::linen(0.005, hold, 0.03, 1.0, Curve::Lin);
        self.prog = Line::lin(0.0, 1.0, hold, cx.sr / SUB as f32);
        self.lo = arg(p[np::LO], 500.0);
        self.hi = arg(p[np::HI], 9000.0);
        self.down = arg(p[np::FALL], 0.0) > 0.5;
        self.bl = Biquad::default();
        self.br = Biquad::default();
        let h = hpf(250.0, cx.sr);
        self.hl = Biquad::new(h);
        self.hr = Biquad::new(h);
        self.amp = arg(p[np::AMP], 1.0);
        self.lvl = 0.0;
        self.noise_mix = arg(p[np::NOISE_MIX], 1.0);
        self.pitch_mix = arg(p[np::PITCH_MIX], 0.0);
        if self.pitch_mix > 0.001 {
            self.root = clipf(arg(p[np::ROOT_HZ], 220.0), 120.0, 880.0);
            self.octaves = clipf(arg(p[np::OCTAVES], 1.0), 0.5, 2.0);
            self.vib = Sine::new(0.0);
            self.saw_l = Saw::default();
            self.saw_r = Saw::default();
            self.top = Sine::new(0.0);
            self.lp_l = Biquad::default();
            self.lp_r = Biquad::default();
            self.hp = [Biquad::new(hpf(240.0, cx.sr)); 4];
            self.f_now = self.root;
            self.det = 0.006;
        }
        self.impact = if self.down { clipf(arg(p[np::IMPACT], 0.0), 0.0, 1.0) } else { 0.0 };
        if self.impact > 0.0 {
            self.splash = Env::perc(0.001, 0.35, 1.0, -4.0);
            let h = hpf(4500.0, cx.sr);
            self.sl = Biquad::new(h);
            self.sr = Biquad::new(h);
        }
    }
    fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let tonal = self.pitch_mix > 0.001;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                let x = self.prog.next();
                let (a, b) = if self.down { (self.hi, self.lo) } else { (self.lo, self.hi) };
                let cut = clipf(a * (b / a).powf(x), 200.0, 12000.0);
                let c = bpf(cut, 0.38, cx.sr);
                if self.h.k == 0 {
                    self.bl = Biquad::new(c);
                    self.br = Biquad::new(c);
                } else {
                    self.bl.target(c);
                    self.br.target(c);
                }
                self.lvl = if self.down { (1.0 - x) * (1.0 - x) } else { x * x };
                if tonal {
                    let kisr = SUB as f32 * cx.isr;
                    self.f_now = self.root * 2f32.powf(self.octaves * x.powf(1.25)) * (1.0 + self.vib.next(2.0 + 8.0 * x, kisr) * 0.006 * x);
                    self.det = 0.006 + 0.008 * x;
                    let c = rlpf(clipf(self.f_now * (1.6 + 3.4 * x), 200.0, 9000.0), 0.45, cx.sr);
                    if self.h.k == 0 {
                        self.lp_l = Biquad::new(c);
                        self.lp_r = Biquad::new(c);
                    } else {
                        self.lp_l.target(c);
                        self.lp_r.target(c);
                    }
                }
            }
            let g = self.lvl * self.env.next(cx.sr) * self.amp * 0.6;
            if self.noise_mix > 0.0 {
                let gn = g * self.noise_mix;
                l[i] += self.hl.next(self.bl.next(cx.rng.bi())) * gn;
                r[i] += self.hr.next(self.br.next(cx.rng.bi())) * gn;
            }
            if tonal {
                let f = self.f_now;
                let top = self.top.next(f * 2.0, cx.isr) * 0.4;
                let tl = self.lp_l.next(self.saw_l.next(f * (1.0 - self.det), cx.isr) + top);
                let tr = self.lp_r.next(self.saw_r.next(f * (1.0 + self.det), cx.isr) + top);
                let gp = g * self.pitch_mix * 0.55;
                let tl = self.hp[0].next(tl);
                let tr = self.hp[2].next(tr);
                l[i] += self.hp[1].next(tl) * gp;
                r[i] += self.hp[3].next(tr) * gp;
            }
            if self.impact > 0.0 && !self.splash.done {
                let gs = self.splash.next(cx.sr) * self.impact * 0.5 * self.amp;
                l[i] += self.sl.next(cx.rng.bi()) * gs;
                r[i] += self.sr.next(cx.rng.bi()) * gs;
            }
            self.h.k += 1;
            if self.h.k >= self.h.end {
                self.h.on = false;
                break;
            }
        }
    }
}

// ---- the pools ----------------------------------------------------------

thread_local! {
    /// How many notes have given way to a newer one because their pool was
    /// full, on this thread. SuperCollider has no pools, so each of these
    /// is a note the two engines play differently: the tests hold it at 0.
    static CUT_SHORT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
pub(crate) fn note_cut_short() {
    CUT_SHORT.with(|c| c.set(c.get() + 1));
}
/// Notes cut short by a full pool so far, on this thread.
pub fn cut_short() -> u64 {
    CUT_SHORT.with(|c| c.get())
}

macro_rules! pool {
    ($name:ident, $t:ty) => {
        fn $name(list: &mut [$t]) -> &mut $t {
            // A free slot, or the oldest note.
            let mut best = 0;
            let mut age = u64::MAX;
            let mut free = false;
            for (i, v) in list.iter().enumerate() {
                if !v.h.on {
                    best = i;
                    free = true;
                    break;
                }
                if v.h.born < age {
                    age = v.h.born;
                    best = i;
                }
            }
            if !free {
                CUT_SHORT.with(|c| c.set(c.get() + 1));
            }
            &mut list[best]
        }
    };
}
pool!(slot_bass, Bass);
pool!(slot_growl, Growl);
pool!(slot_kick, Kick);
pool!(slot_snare, Snare);
pool!(slot_hat, Hat);
pool!(slot_stab, Stab);
pool!(slot_skank, Skank);
pool!(slot_organ, Organ);
pool!(slot_melodica, Melodica);
pool!(slot_perc, Perc);
pool!(slot_sigh, Sigh);
pool!(slot_siren, Siren);
pool!(slot_horn, Horn);
pool!(slot_drone, Drone);
pool!(slot_acid, Acid);
pool!(slot_clap, Clap);
pool!(slot_house_bass, HouseBass);
pool!(slot_piano, Piano);
pool!(slot_vox, Vox);
pool!(slot_sweep, Sweep);
pool!(slot_super, Super);
pool!(slot_mperc, MPerc);

pub struct Band {
    /// `x_melodica_mellow`, set by the engine before a note starts.
    pub mellow: f32,
    /// The next-generation sounds' dials (NEXT_GEN_SOUNDS.md), set by the
    /// engine before a note starts, and the newer voices they ask for.
    pub dials: Dials,
    org: Organic,
    bass: Vec<Bass>,
    growl: Vec<Growl>,
    mid: Vec<Growl>,
    kick: Vec<Kick>,
    snare: Vec<Snare>,
    hat: Vec<Hat>,
    stab: Vec<Stab>,
    skank: Vec<Skank>,
    organ: Vec<Organ>,
    melodica: Vec<Melodica>,
    perc: Vec<Perc>,
    sigh: Vec<Sigh>,
    siren: Vec<Siren>,
    horn: Vec<Horn>,
    drone: Vec<Drone>,
    acid_stab: Vec<Acid>,
    acid_perc: Vec<Acid>,
    clap: Vec<Clap>,
    house_bass: Vec<HouseBass>,
    piano: Vec<Piano>,
    vox: Vec<Vox>,
    sweep: Vec<Sweep>,
    sup: Vec<Super>,
    sup_pad: Vec<Super>,
    mperc: Vec<MPerc>,
    eight: Vec<Bass>,
    born: u64,
}

impl Band {
    pub fn new(sr: f32, rng: &mut Xo) -> Band {
        warm();
        Band {
            mellow: 0.0,
            dials: Dials::default(),
            org: Organic::new(sr),
            bass: vec![Bass::default(); 4],
            growl: (0..8).map(|_| Growl::new(sr, rng)).collect(),
            mid: (0..4).map(|_| Growl::new(sr, rng)).collect(),
            kick: vec![Kick::default(); 4],
            // (Ten snares and eight claps: a build's roll ends in thirty-second
            // notes, and no hit of it may take another's place.)
            snare: vec![Snare::default(); 10],
            hat: vec![Hat::default(); 10],
            stab: vec![Stab::default(); 4],
            skank: (0..4).map(|_| Skank::new(sr, rng)).collect(),
            // (Ten organs: the pad holds four at a chord's change.)
            organ: vec![Organ::default(); 10],
            // (Six melodicas and six horns: with the phrasing up, `x_lead_feel`,
            // a note is held into the next and a grace note is one more.)
            melodica: vec![Melodica::default(); 6],
            perc: vec![Perc::default(); 8],
            sigh: vec![Sigh::default(); 3],
            siren: vec![Siren::default(); 2],
            horn: vec![Horn::default(); 6],
            drone: vec![Drone::default(); 2],
            acid_stab: vec![Acid::default(); 6],
            acid_perc: vec![Acid::default(); 6],
            clap: vec![Clap::default(); 8],
            house_bass: vec![HouseBass::default(); 4],
            piano: vec![Piano::default(); 6],
            vox: vec![Vox::default(); 4],
            sweep: vec![Sweep::default(); 4],
            // (Twelve: the arpeggio's plucks in sixteenths over the stabs
            // of a riff. Six pads: two held chords and the ends of two.)
            sup: vec![Super::default(); 12],
            sup_pad: vec![Super::default(); 6],
            mperc: vec![MPerc::default(); 8],
            eight: vec![Bass::default(); 4],
            born: 0,
        }
    }

    /// Start a note `wait` samples into the next block.
    pub fn note(&mut self, v: u8, p: &NoteArgs, wait: usize, cx: &mut Cx) {
        self.born += 1;
        let b = self.born;
        let d = self.dials;
        // The warm grit (`x_warm_crunch`) on the tonal voices: nothing with
        // the dial at 0.
        macro_rules! warm1 {
            ($v:ident) => {
                if d.warm > 0.0 {
                    $v.crunch = $v.crunch.warm(d.warm, cx.sr);
                }
            };
        }
        macro_rules! warm2 {
            ($v:ident) => {
                if d.warm > 0.0 {
                    $v.cl = $v.cl.warm(d.warm, cx.sr);
                    $v.cr = $v.cr.warm(d.warm, cx.sr);
                }
            };
        }
        // The lead on one of the four newer instruments (`x_lead_voice`).
        if v == voice::MELODICA && d.lead_kind() > 0 {
            self.org.lead(d.lead_kind(), p, self.mellow, &d, b, wait, cx.sr, cx.lowest);
            return;
        }
        // A newer voice (`x_organic_vox` and the rest): the dial is how much
        // of the note is its, at the root of the dial, with the old voice
        // under it at the root of what is left.
        let o = Organic::has(v, p, &d);
        let mut shared = *p;
        // (The crash is a layer under the old one, not in its place.)
        if v == voice::SWEEP && d.drums > 0.0 && arg(p[np::FALL], 0.0) > 0.5 && arg(p[np::IMPACT], 0.0) > 0.0 {
            shared[np::AMP] = arg(p[np::AMP], 1.0) * d.drums;
            self.org.note(v, &shared, d.vel(p), &d, b, wait, cx.sr, cx.lowest);
        }
        let p = if o > 0.0 {
            let amp = arg(p[np::AMP], 1.0);
            shared[np::AMP] = amp * o.sqrt();
            self.org.note(v, &shared, d.vel(p), &d, b, wait, cx.sr, cx.lowest);
            if o >= 1.0 {
                return;
            }
            shared[np::AMP] = amp * (1.0 - o).sqrt();
            &shared
        } else {
            p
        };
        match v {
            voice::BASS => slot_bass(&mut self.bass).start(p, b, wait, cx),
            voice::GROWL => slot_growl(&mut self.growl).start(p, b, wait, cx),
            voice::MID => slot_growl(&mut self.mid).start(p, b, wait, cx),
            voice::KICK => slot_kick(&mut self.kick).start(p, b, wait, cx),
            voice::SNARE => slot_snare(&mut self.snare).start(p, b, wait, cx),
            voice::HAT => slot_hat(&mut self.hat).start(p, b, wait, cx),
            voice::STAB => {
                let v = slot_stab(&mut self.stab);
                v.start(p, b, wait, cx);
                warm2!(v);
            }
            voice::SKANK => {
                let v = slot_skank(&mut self.skank);
                v.start(p, b, wait, cx);
                warm1!(v);
            }
            voice::ORGAN => {
                let v = slot_organ(&mut self.organ);
                v.start(p, b, wait, cx);
                warm1!(v);
            }
            voice::MELODICA => {
                let v = slot_melodica(&mut self.melodica);
                v.start(p, self.mellow, b, wait, cx);
                warm1!(v);
            }
            voice::PERC => slot_perc(&mut self.perc).start(p, b, wait, cx),
            voice::SIGH => slot_sigh(&mut self.sigh).start(p, b, wait, cx),
            voice::SIREN => slot_siren(&mut self.siren).start(p, b, wait, cx),
            voice::HORN => {
                let v = slot_horn(&mut self.horn);
                v.start(p, b, wait, cx);
                warm1!(v);
            }
            voice::DRONE => slot_drone(&mut self.drone).start(p, b, wait, cx),
            voice::ACID_STAB => slot_acid(&mut self.acid_stab).start(p, b, wait, cx),
            voice::ACID_PERC => slot_acid(&mut self.acid_perc).start(p, b, wait, cx),
            voice::CLAP => slot_clap(&mut self.clap).start(p, b, wait, cx),
            voice::HOUSE_BASS => slot_house_bass(&mut self.house_bass).start(p, b, wait, cx),
            voice::PIANO => {
                let v = slot_piano(&mut self.piano);
                v.start(p, b, wait, cx);
                warm2!(v);
            }
            voice::VOX => {
                let v = slot_vox(&mut self.vox);
                v.start(p, b, wait, cx);
                warm1!(v);
            }
            voice::SWEEP => slot_sweep(&mut self.sweep).start(p, b, wait, cx),
            voice::SUPER => {
                let v = slot_super(&mut self.sup);
                v.start(p, b, wait, cx);
                warm2!(v);
            }
            voice::SUPER_PAD => {
                let v = slot_super(&mut self.sup_pad);
                v.start(p, b, wait, cx);
                warm2!(v);
            }
            voice::MPERC => slot_mperc(&mut self.mperc).start(p, b, wait, cx),
            voice::EIGHT => slot_bass(&mut self.eight).start_eight(p, b, wait, cx),
            _ => {}
        }
    }

    /// Render one block of every sounding note into its strip's input.
    /// `bus` is [left, right] for each of the band's fifteen strips.
    pub fn render(&mut self, bus: &mut [[[f32; SUB]; 2]], live: &mut [bool], cx: &mut Cx) {
        macro_rules! run {
            ($list:expr, $strip:expr) => {
                for v in $list.iter_mut() {
                    if v.h.on {
                        let (l, r) = bus[$strip].split_at_mut(1);
                        v.render(&mut l[0], &mut r[0], cx);
                        live[$strip] = true;
                    }
                }
            };
        }
        run!(self.bass, 0);
        run!(self.eight, 0);
        run!(self.growl, 1);
        run!(self.mid, 2);
        run!(self.house_bass, 2);
        run!(self.kick, 3);
        run!(self.snare, 4);
        run!(self.clap, 4);
        run!(self.hat, 5);
        run!(self.stab, 6);
        run!(self.acid_stab, 6);
        run!(self.piano, 6);
        run!(self.sup, 6);
        run!(self.skank, 7);
        run!(self.organ, 8);
        run!(self.sup_pad, 8);
        run!(self.melodica, 9);
        run!(self.vox, 9);
        run!(self.perc, 10);
        run!(self.acid_perc, 10);
        run!(self.mperc, 10);
        run!(self.sigh, 11);
        run!(self.sweep, 11);
        run!(self.siren, 12);
        run!(self.horn, 13);
        run!(self.drone, 14);
        self.org.render(bus, live, cx.sr, cx.lowest);
    }

    /// Stop every note at once.
    pub fn panic(&mut self) {
        macro_rules! off {
            ($($l:expr),*) => { $(for v in $l.iter_mut() { v.h.on = false; })* };
        }
        off!(self.bass, self.growl, self.mid, self.kick, self.snare, self.hat, self.stab, self.skank, self.organ, self.melodica, self.perc, self.sigh, self.siren, self.horn, self.drone, self.acid_stab, self.acid_perc, self.clap, self.house_bass, self.piano, self.vox, self.sweep, self.sup, self.sup_pad, self.mperc, self.eight);
        self.org.panic();
    }
}
