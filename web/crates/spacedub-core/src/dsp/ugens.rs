//! The building blocks: the SuperCollider unit generators the engine uses,
//! each written to the formula of the original so that levels and filter
//! shapes carry over. Audio is `f32`; filter state and phases are `f64`,
//! which keeps a 35 Hz biquad steady at any sample rate.

use crate::prng::Xo;
use std::f64::consts::PI;

/// The control block: 64 samples, as in the SuperCollider server.
pub const SUB: usize = 64;
const LOG001: f64 = -6.907755278982137;
const LOG01: f64 = -2.302585092994046;

#[inline]
pub fn sanitize(x: f32) -> f32 {
    if x.is_finite() && x.abs() > 1e-30 {
        x
    } else {
        0.0
    }
}
#[inline]
pub fn clipf(x: f32, lo: f32, hi: f32) -> f32 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}
#[inline]
pub fn linexp(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    if x <= a {
        c
    } else if x >= b {
        d
    } else {
        (d / c).powf((x - a) / (b - a)) * c
    }
}
#[inline]
pub fn explin(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    if x <= a {
        c
    } else if x >= b {
        d
    } else {
        ((x / a).ln() / (b / a).ln()) * (d - c) + c
    }
}
pub fn dbamp(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}
/// `x.or(default)` for a note argument that was not given.
#[inline]
pub fn arg(x: f32, default: f32) -> f32 {
    if x.is_nan() {
        default
    } else {
        x
    }
}

// ---- oscillators --------------------------------------------------------

#[derive(Clone, Copy, Default)]
pub struct Sine {
    pub phase: f64,
}
impl Sine {
    pub fn new(phase0: f32) -> Sine {
        Sine { phase: phase0 as f64 / (2.0 * PI) }
    }
    #[inline]
    pub fn next(&mut self, freq: f32, isr: f32) -> f32 {
        let y = fast_sin(self.phase);
        self.phase += (freq * isr) as f64;
        self.phase -= self.phase.floor();
        y
    }
    /// With a phase offset in radians added (phase modulation).
    #[inline]
    pub fn next_pm(&mut self, freq: f32, pm: f32, isr: f32) -> f32 {
        let p = self.phase + (pm as f64 / (2.0 * PI));
        let y = fast_sin(p - p.floor());
        self.phase += (freq * isr) as f64;
        self.phase -= self.phase.floor();
        y
    }
}

/// sin(2 pi x) for x in 0..1, from a table with linear interpolation, as
/// SinOsc reads one.
#[inline]
pub fn fast_sin(x: f64) -> f32 {
    let t = table();
    let p = x * SIN_N as f64;
    let i = p as usize;
    let f = (p - i as f64) as f32;
    let a = t[i & (SIN_N - 1)];
    let b = t[(i + 1) & (SIN_N - 1)];
    a + (b - a) * f
}
const SIN_N: usize = 8192;
fn table() -> &'static [f32; SIN_N] {
    static T: std::sync::OnceLock<Box<[f32; SIN_N]>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut t = Box::new([0.0f32; SIN_N]);
        for (i, v) in t.iter_mut().enumerate() {
            *v = (i as f64 / SIN_N as f64 * 2.0 * PI).sin() as f32;
        }
        t
    })
}
/// Make the sine table now, not on the first note.
pub fn warm() {
    let _ = table();
}

#[inline]
fn poly_blep(t: f64, dt: f64) -> f64 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// Band-limited sawtooth. Like SuperCollider's `Saw` it peaks at about a
/// half, starts at the top and falls: its fundamental is a sine, not an
/// inverted one. That matters wherever a saw is mixed with another wave
/// at the same pitch (the stab's piano, the siren's square).
#[derive(Clone, Copy, Default)]
pub struct Saw {
    pub phase: f64,
}
impl Saw {
    #[inline]
    pub fn next(&mut self, freq: f32, isr: f32) -> f32 {
        let dt = ((freq * isr) as f64).clamp(1e-6, 0.49);
        let t = self.phase;
        let y = (1.0 - 2.0 * t) + poly_blep(t, dt);
        self.phase += dt;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        (y * 0.5) as f32
    }
}

/// Band-limited pulse of a given width; like `Pulse`, it swings a half
/// either way about no DC.
#[derive(Clone, Copy, Default)]
pub struct Pulse {
    pub phase: f64,
}
impl Pulse {
    #[inline]
    pub fn next(&mut self, freq: f32, width: f32, isr: f32) -> f32 {
        let dt = ((freq * isr) as f64).clamp(1e-6, 0.49);
        let w = (width as f64).clamp(0.01, 0.99);
        let t = self.phase;
        let mut y = if t < w { 1.0 } else { -1.0 };
        y += poly_blep(t, dt);
        let t2 = t - w + if t < w { 1.0 } else { 0.0 };
        y -= poly_blep(t2, dt);
        self.phase += dt;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        // Take the DC of the width off.
        ((y - (2.0 * w - 1.0)) * 0.5) as f32
    }
}

/// A phase from 0 to 1 for the plain LFOs (`LFTri`, `LFSaw`, `LFPulse`).
#[derive(Clone, Copy, Default)]
pub struct Lfo {
    pub phase: f64,
}
impl Lfo {
    #[inline]
    pub fn step(&mut self, freq: f32, isr: f32) -> f64 {
        let p = self.phase;
        self.phase += (freq * isr) as f64;
        self.phase -= self.phase.floor();
        p
    }
    /// A triangle that starts at 0 and rises.
    #[inline]
    pub fn tri(p: f64) -> f32 {
        let x = p * 4.0;
        (if x < 1.0 {
            x
        } else if x < 3.0 {
            2.0 - x
        } else {
            x - 4.0
        }) as f32
    }
    /// A ramp that starts at 0 and rises to 1, then comes in from -1.
    #[inline]
    pub fn saw(p: f64) -> f32 {
        (if p < 0.5 { p * 2.0 } else { p * 2.0 - 2.0 }) as f32
    }
    #[inline]
    pub fn pulse(p: f64, width: f64) -> f32 {
        if p < width {
            1.0
        } else {
            0.0
        }
    }
}

// ---- noise --------------------------------------------------------------

/// Pink noise by the Voss-McCartney method, as `PinkNoise` makes it: the
/// same sixteen dice, the same range.
#[derive(Clone)]
pub struct Pink {
    dice: [u32; 16],
    total: u32,
    counter: u32,
}
impl Pink {
    pub fn new(rng: &mut Xo) -> Pink {
        let mut dice = [0u32; 16];
        let mut total = 0u32;
        for d in dice.iter_mut() {
            *d = rng.u32() >> 13;
            total = total.wrapping_add(*d);
        }
        Pink { dice, total, counter: 0 }
    }
    #[inline]
    pub fn next(&mut self, rng: &mut Xo) -> f32 {
        self.counter = self.counter.wrapping_add(1);
        let k = (self.counter.trailing_zeros() & 15) as usize;
        let new = rng.u32() >> 13;
        self.total = self.total.wrapping_add(new).wrapping_sub(self.dice[k]);
        self.dice[k] = new;
        let extra = rng.u32() >> 13;
        (self.total.wrapping_add(extra) as f32) * (1.0 / 4194304.0) - 1.0
    }
}

/// `LFNoise0`, `LFNoise1`, `LFNoise2`: a new random value `freq` times a
/// second, held, ramped to, or curved through. Stepped once per `n`
/// samples of the clock it is given.
#[derive(Clone, Copy, Default)]
pub struct LfNoise {
    level: f32,
    slope: f32,
    curve: f32,
    next: f32,
    mid: f32,
    counter: i32,
}
impl LfNoise {
    pub fn new(rng: &mut Xo) -> LfNoise {
        let v = rng.bi();
        LfNoise { level: v, slope: 0.0, curve: 0.0, next: v, mid: v, counter: 0 }
    }
    #[inline]
    pub fn step0(&mut self, freq: f32, rate: f32, rng: &mut Xo) -> f32 {
        if self.counter <= 0 {
            self.counter = ((rate / freq.max(0.001)) as i32).max(1);
            self.level = rng.bi();
        }
        self.counter -= 1;
        self.level
    }
    #[inline]
    pub fn step1(&mut self, freq: f32, rate: f32, rng: &mut Xo) -> f32 {
        if self.counter <= 0 {
            self.counter = ((rate / freq.max(0.001)) as i32).max(1);
            let next = rng.bi();
            self.slope = (next - self.level) / self.counter as f32;
        }
        self.counter -= 1;
        let out = self.level;
        self.level += self.slope;
        out
    }
    #[inline]
    pub fn step2(&mut self, freq: f32, rate: f32, rng: &mut Xo) -> f32 {
        if self.counter <= 0 {
            let value = self.next;
            self.next = rng.bi();
            self.level = self.mid;
            self.mid = (self.next + value) * 0.5;
            self.counter = ((rate / freq.max(0.001)) as i32).max(2);
            let len = self.counter as f32;
            self.curve = 2.0 * (self.mid - self.level - len * self.slope) / (len * len + len);
        }
        self.counter -= 1;
        let out = self.level;
        self.slope += self.curve;
        self.level += self.slope;
        out
    }
}

/// `Dust2`: sparse ticks of either sign, `density` a second on average.
#[inline]
pub fn dust2(density: f32, isr: f32, rng: &mut Xo) -> f32 {
    let thresh = density * isr;
    let z = rng.f();
    if z < thresh {
        z * (2.0 / thresh) - 1.0
    } else {
        0.0
    }
}

// ---- filters ------------------------------------------------------------

/// A second-order section in the form SuperCollider's filters use:
/// `y0 = in + b1 y1 + b2 y2; out = a0 y0 + a1 y1 + a2 y2`. New coefficients
/// are reached over one control block, as there.
#[derive(Clone, Copy)]
pub struct Biquad {
    c: [f64; 5],
    d: [f64; 5],
    ramp: u32,
    y1: f64,
    y2: f64,
    set: bool,
}
impl Default for Biquad {
    fn default() -> Biquad {
        Biquad { c: [1.0, 0.0, 0.0, 0.0, 0.0], d: [0.0; 5], ramp: 0, y1: 0.0, y2: 0.0, set: false }
    }
}
pub type Coefs = [f64; 5];

pub fn lpf(freq: f32, sr: f32) -> Coefs {
    let f = (freq as f64).clamp(1.0, sr as f64 * 0.45);
    let c = 1.0 / (PI * f / sr as f64).tan();
    let c2 = c * c;
    let s2c = c * std::f64::consts::SQRT_2;
    let a0 = 1.0 / (1.0 + s2c + c2);
    [a0, 2.0 * a0, a0, -2.0 * (1.0 - c2) * a0, -(1.0 - s2c + c2) * a0]
}
pub fn hpf(freq: f32, sr: f32) -> Coefs {
    let f = (freq as f64).clamp(1.0, sr as f64 * 0.45);
    let c = (PI * f / sr as f64).tan();
    let c2 = c * c;
    let s2c = c * std::f64::consts::SQRT_2;
    let a0 = 1.0 / (1.0 + s2c + c2);
    [a0, -2.0 * a0, a0, 2.0 * (1.0 - c2) * a0, -(1.0 - s2c + c2) * a0]
}
/// `RLPF`: `rq` is the reciprocal of Q.
pub fn rlpf(freq: f32, rq: f32, sr: f32) -> Coefs {
    let f = (freq as f64).clamp(1.0, sr as f64 * 0.45);
    let qres = (rq as f64).max(0.001);
    let pfreq = 2.0 * PI * f / sr as f64;
    let d = (pfreq * qres * 0.5).tan();
    let c = (1.0 - d) / (1.0 + d);
    let b1 = (1.0 + c) * pfreq.cos();
    let b2 = -c;
    let a0 = (1.0 + c - b1) * 0.25;
    [a0, 2.0 * a0, a0, b1, b2]
}
/// `BPF`: `rq` is bandwidth over centre frequency.
pub fn bpf(freq: f32, rq: f32, sr: f32) -> Coefs {
    let f = (freq as f64).clamp(1.0, sr as f64 * 0.45);
    let pfreq = 2.0 * PI * f / sr as f64;
    let pbw = (rq as f64) * pfreq * 0.5;
    let c = 1.0 / pbw.tan();
    let d = 2.0 * pfreq.cos();
    let a0 = 1.0 / (1.0 + c);
    [a0, 0.0, -a0, c * d * a0, (1.0 - c) * a0]
}
/// `Ringz`: a resonator that rings for `decay` seconds to -60 dB.
pub fn ringz(freq: f32, decay: f32, sr: f32) -> Coefs {
    let f = (freq as f64).clamp(1.0, sr as f64 * 0.45);
    let r = if decay <= 0.0 { 0.0 } else { (LOG001 / (decay as f64 * sr as f64)).exp() };
    let two_r = 2.0 * r;
    let r2 = r * r;
    let cost = (two_r * (2.0 * PI * f / sr as f64).cos()) / (1.0 + r2);
    [0.5, 0.0, -0.5, two_r * cost, -r2]
}
/// `BHiPass`: the cookbook high-pass.
pub fn bhipass(freq: f32, rq: f32, sr: f32) -> Coefs {
    let f = (freq as f64).clamp(1.0, sr as f64 * 0.45);
    let w0 = 2.0 * PI * f / sr as f64;
    let (sn, cs) = w0.sin_cos();
    let alpha = sn * 0.5 * rq as f64;
    let b0rz = 1.0 / (1.0 + alpha);
    let a0 = (1.0 + cs) * 0.5 * b0rz;
    [a0, -(1.0 + cs) * b0rz, a0, cs * 2.0 * b0rz, (1.0 - alpha) * -b0rz]
}
/// `BLowShelf`: the cookbook low shelf, `db` of gain below `freq`.
pub fn blowshelf(freq: f32, rs: f32, db: f32, sr: f32) -> Coefs {
    let a = 10f64.powf(db as f64 / 40.0);
    let w0 = 2.0 * PI * (freq as f64) / sr as f64;
    let (sn, cs) = w0.sin_cos();
    let alpha = sn * 0.5 * ((a + 1.0 / a) * (rs as f64 - 1.0) + 2.0).sqrt();
    let i = (a + 1.0) * cs;
    let j = (a - 1.0) * cs;
    let k = 2.0 * a.sqrt() * alpha;
    let b0rz = 1.0 / ((a + 1.0) + j + k);
    [a * ((a + 1.0) - j + k) * b0rz, 2.0 * a * ((a - 1.0) - i) * b0rz, a * ((a + 1.0) - j - k) * b0rz, 2.0 * ((a - 1.0) + i) * b0rz, ((a + 1.0) + j - k) * -b0rz]
}

/// `BPeakEQ`: the cookbook bell, `db` of gain at `freq`.
pub fn bpeakeq(freq: f32, rq: f32, db: f32, sr: f32) -> Coefs {
    let a = 10f64.powf(db as f64 / 40.0);
    let w0 = 2.0 * PI * (freq as f64) / sr as f64;
    let (sn, cs) = w0.sin_cos();
    let alpha = sn * 0.5 * rq as f64;
    let b0rz = 1.0 / (1.0 + (alpha / a));
    [(1.0 + (alpha * a)) * b0rz, -2.0 * cs * b0rz, (1.0 - (alpha * a)) * b0rz, 2.0 * cs * b0rz, -(1.0 - (alpha / a)) * b0rz]
}
/// `BHiShelf`: the cookbook high shelf, `db` of gain above `freq`.
pub fn bhishelf(freq: f32, rs: f32, db: f32, sr: f32) -> Coefs {
    let a = 10f64.powf(db as f64 / 40.0);
    let w0 = 2.0 * PI * (freq as f64) / sr as f64;
    let (sn, cs) = w0.sin_cos();
    let alpha = sn * 0.5 * ((a + 1.0 / a) * (rs as f64 - 1.0) + 2.0).sqrt();
    let i = (a + 1.0) * cs;
    let j = (a - 1.0) * cs;
    let k = 2.0 * a.sqrt() * alpha;
    let b0rz = 1.0 / ((a + 1.0) - j + k);
    [a * ((a + 1.0) + j + k) * b0rz, -2.0 * a * ((a - 1.0) + i) * b0rz, a * ((a + 1.0) + j - k) * b0rz, -2.0 * ((a - 1.0) - i) * b0rz, -((a + 1.0) - j - k) * b0rz]
}

impl Biquad {
    pub fn new(c: Coefs) -> Biquad {
        Biquad { c, d: [0.0; 5], ramp: 0, y1: 0.0, y2: 0.0, set: true }
    }
    /// Move to new coefficients over the next control block. The first
    /// time, they are taken at once.
    #[inline]
    pub fn target(&mut self, c: Coefs) {
        if !self.set {
            self.c = c;
            self.set = true;
            self.ramp = 0;
            return;
        }
        if c == self.c && self.ramp == 0 {
            return;
        }
        for i in 0..5 {
            self.d[i] = (c[i] - self.c[i]) / SUB as f64;
        }
        self.ramp = SUB as u32;
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        if self.ramp > 0 {
            for i in 0..5 {
                self.c[i] += self.d[i];
            }
            self.ramp -= 1;
        }
        let y0 = x as f64 + self.c[3] * self.y1 + self.c[4] * self.y2;
        let out = self.c[0] * y0 + self.c[1] * self.y1 + self.c[2] * self.y2;
        self.y2 = self.y1;
        self.y1 = if y0.abs() < 1e-30 { 0.0 } else { y0 };
        out as f32
    }
    pub fn clear(&mut self) {
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

/// `FOS`: `y = a0 x + a1 x1 + b1 y1`.
#[derive(Clone, Copy, Default)]
pub struct Fos {
    x1: f64,
    y1: f64,
}
impl Fos {
    #[inline]
    pub fn next(&mut self, x: f64, a0: f64, a1: f64, b1: f64) -> f64 {
        let y = a0 * x + a1 * self.x1 + b1 * self.y1;
        self.x1 = x;
        self.y1 = if y.abs() < 1e-30 { 0.0 } else { y };
        y
    }
    pub fn clear(&mut self) {
        *self = Fos::default();
    }
}

/// `SOS`: `y = a0 x + a1 x1 + a2 x2 + b1 y1 + b2 y2` (feedback is added).
#[derive(Clone, Copy, Default)]
pub struct Sos {
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}
impl Sos {
    #[inline]
    pub fn next(&mut self, x: f64, a0: f64, a1: f64, a2: f64, b1: f64, b2: f64) -> f64 {
        let y = a0 * x + a1 * self.x1 + a2 * self.x2 + b1 * self.y1 + b2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = if y.abs() < 1e-30 { 0.0 } else { y };
        y
    }
    pub fn clear(&mut self) {
        *self = Sos::default();
    }
}

/// `LeakDC`. The coefficient is given for 48 kHz and moved to the rate in
/// use, so the corner stays where it was.
#[derive(Clone, Copy, Default)]
pub struct LeakDc {
    x1: f64,
    y1: f64,
    b1: f64,
}
impl LeakDc {
    pub fn new(coef: f64, sr: f32) -> LeakDc {
        LeakDc { x1: 0.0, y1: 0.0, b1: coef.powf(48000.0 / sr as f64) }
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let y = x as f64 - self.x1 + self.b1 * self.y1;
        self.x1 = x as f64;
        self.y1 = if y.abs() < 1e-30 { 0.0 } else { y };
        y as f32
    }
}

/// `Lag`: a one-pole smoother that covers 60 dB of the way in `time`
/// seconds. `rate` is how often it is stepped (the audio rate, or the
/// control rate).
#[derive(Clone, Copy, Default)]
pub struct Lag {
    pub y: f64,
    b1: f64,
    init: bool,
}
impl Lag {
    pub fn new(time: f32, rate: f32) -> Lag {
        Lag { y: 0.0, b1: Lag::coef(time, rate), init: false }
    }
    pub fn coef(time: f32, rate: f32) -> f64 {
        if time <= 0.0 {
            0.0
        } else {
            (LOG001 / (time as f64 * rate as f64)).exp()
        }
    }
    pub fn set_time(&mut self, time: f32, rate: f32) {
        self.b1 = Lag::coef(time, rate);
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        if !self.init {
            self.init = true;
            self.y = x as f64;
        } else {
            self.y = x as f64 + self.b1 * (self.y - x as f64);
            if (self.y - x as f64).abs() < 1e-12 {
                self.y = x as f64;
            }
        }
        self.y as f32
    }
    /// `LagUD`: one time going up, another coming down.
    #[inline]
    pub fn next_ud(&mut self, x: f32, up: f64, down: f64) -> f32 {
        if !self.init {
            self.init = true;
            self.y = x as f64;
        } else {
            let b = if x as f64 > self.y { up } else { down };
            self.y = x as f64 + b * (self.y - x as f64);
        }
        self.y as f32
    }
}

/// A control value that moves in a straight line across each control
/// block, as a control-rate signal does when the audio rate reads it.
#[derive(Clone, Copy, Default)]
pub struct Ramp {
    pub cur: f32,
    step: f32,
    init: bool,
}
impl Ramp {
    #[inline]
    pub fn target(&mut self, x: f32) {
        if !self.init {
            self.init = true;
            self.cur = x;
            self.step = 0.0;
        } else {
            self.step = (x - self.cur) / SUB as f32;
        }
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.cur += self.step;
        self.cur
    }
    /// Be there at once.
    pub fn snap(&mut self, x: f32) {
        self.cur = x;
        self.step = 0.0;
        self.init = true;
    }
}

// ---- delays -------------------------------------------------------------

#[derive(Clone)]
pub struct Delay {
    buf: Vec<f32>,
    mask: usize,
    w: usize,
}
impl Delay {
    /// Room for `max_seconds`.
    pub fn new(max_seconds: f32, sr: f32) -> Delay {
        let n = ((max_seconds * sr) as usize + 8).next_power_of_two();
        Delay { buf: vec![0.0; n], mask: n - 1, w: 0 }
    }
    #[inline]
    pub fn write(&mut self, x: f32) {
        self.w = (self.w + 1) & self.mask;
        self.buf[self.w] = x;
    }
    /// The sample written `d` samples ago (0 is the one just written).
    #[inline]
    pub fn tap(&self, d: usize) -> f32 {
        self.buf[(self.w.wrapping_sub(d)) & self.mask]
    }
    /// With cubic interpolation, as `DelayC` reads.
    #[inline]
    pub fn tap_c(&self, d: f32) -> f32 {
        let d = d.max(1.0);
        let i = d as usize;
        let f = d - i as f32;
        let y0 = self.tap(i.wrapping_sub(1));
        let y1 = self.tap(i);
        let y2 = self.tap(i + 1);
        let y3 = self.tap(i + 2);
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * f + c2) * f + c1) * f + c0
    }
    pub fn clear(&mut self) {
        self.buf.iter_mut().for_each(|x| *x = 0.0);
    }
}

/// `AllpassN`: a Schroeder all-pass with a fixed delay.
#[derive(Clone)]
pub struct Allpass {
    d: Delay,
    n: usize,
    g: f32,
}
impl Allpass {
    pub fn new(delay: f32, decay: f32, sr: f32) -> Allpass {
        let g = if decay == 0.0 { 0.0 } else { ((LOG001 as f32) * delay / decay.abs()).exp() * decay.signum() };
        Allpass { d: Delay::new(delay + 0.01, sr), n: ((delay * sr) as usize).max(1), g }
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let v = self.d.tap(self.n - 1);
        let w = x + self.g * v;
        self.d.write(w);
        v - self.g * w
    }
    pub fn clear(&mut self) {
        self.d.clear();
    }
}

/// `Pluck`: a Karplus-Strong string. A trigger lets one period of the
/// input (noise) into the delay line; the loop then rings through a
/// one-pole low-pass.
#[derive(Clone)]
pub struct Pluck {
    d: Delay,
    /// The string's length, in samples.
    pub delay: f32,
    feedback: f32,
    coef: f32,
    last: f32,
    input_left: i32,
}
impl Pluck {
    pub fn new(max_delay: f32, sr: f32) -> Pluck {
        Pluck { d: Delay::new(max_delay + 0.005, sr), delay: 1.0, feedback: 0.0, coef: 0.5, last: 0.0, input_left: 0 }
    }
    /// Start a note. `delay` and `decay` in seconds.
    pub fn trigger(&mut self, delay: f32, decay: f32, coef: f32, sr: f32) {
        self.d.clear();
        self.delay = (delay * sr).max(2.0);
        self.feedback = if decay == 0.0 { 0.0 } else { ((LOG001 as f32) * delay / decay.abs()).exp() * decay.signum() };
        self.coef = coef;
        self.last = 0.0;
        self.input_left = (delay * sr + 0.5) as i32;
    }
    /// Hold the trigger back by some samples (a strum).
    pub fn hold(&mut self) {
        self.input_left = 0;
    }
    pub fn pluck(&mut self) {
        self.input_left = (self.delay + 0.5) as i32;
    }
    #[inline]
    pub fn next(&mut self, noise: f32) -> f32 {
        let x = if self.input_left > 0 {
            self.input_left -= 1;
            noise
        } else {
            0.0
        };
        let v = self.d.tap_c(self.delay - 1.0);
        let one = (1.0 - self.coef.abs()) * v + self.coef * self.last;
        self.d.write(x + self.feedback * one);
        self.last = one;
        one
    }
}

// ---- envelopes ----------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Curve {
    Lin,
    Exp,
    Sine,
    /// A curvature: 0 is a line, negative bulges early.
    Num(f32),
}

/// `EnvGen` over a list of segments, stepped as SuperCollider steps it.
#[derive(Clone, Copy)]
pub struct Env {
    levels: [f32; 5],
    times: [f32; 4],
    curves: [Curve; 4],
    n: usize,
    seg: usize,
    counter: i32,
    level: f64,
    grow: f64,
    a2: f64,
    b1: f64,
    y1: f64,
    y2: f64,
    shape: Curve,
    pub done: bool,
}
impl Default for Env {
    fn default() -> Env {
        Env { levels: [0.0; 5], times: [0.0; 4], curves: [Curve::Lin; 4], n: 0, seg: 0, counter: 0, level: 0.0, grow: 0.0, a2: 0.0, b1: 0.0, y1: 0.0, y2: 0.0, shape: Curve::Lin, done: true }
    }
}
impl Env {
    pub fn new(levels: &[f32], times: &[f32], curves: &[Curve]) -> Env {
        let mut e = Env::default();
        e.n = times.len().min(4);
        for (i, l) in levels.iter().take(5).enumerate() {
            e.levels[i] = *l;
        }
        for i in 0..e.n {
            e.times[i] = times[i];
            e.curves[i] = if curves.len() == 1 { curves[0] } else { curves[i] };
        }
        e.level = e.levels[0] as f64;
        e.done = false;
        e.seg = 0;
        e.counter = 0;
        e
    }
    /// `Env.perc(attack, release, level, curve)`.
    pub fn perc(att: f32, rel: f32, level: f32, curve: f32) -> Env {
        Env::new(&[0.0, level, 0.0], &[att, rel], &[Curve::Num(curve)])
    }
    /// `Env.linen(attack, sustain, release, level, curve)`.
    pub fn linen(att: f32, sus: f32, rel: f32, level: f32, curve: Curve) -> Env {
        Env::new(&[0.0, level, level, 0.0], &[att, sus, rel], &[curve])
    }
    fn begin(&mut self, sr: f32) {
        let end = self.levels[self.seg + 1] as f64;
        let dur = self.times[self.seg];
        let counter = ((dur * sr + 0.5) as i32).max(1);
        self.counter = counter;
        let c = counter as f64;
        self.shape = self.curves[self.seg];
        match self.shape {
            Curve::Lin => self.grow = (end - self.level) / c,
            Curve::Exp => {
                let l = if self.level == 0.0 { 1e-6 } else { self.level };
                self.level = l;
                self.grow = (end / l).powf(1.0 / c);
            }
            Curve::Sine => {
                let w = PI / c;
                self.a2 = (end + self.level) * 0.5;
                self.b1 = 2.0 * w.cos();
                self.y1 = (end - self.level) * 0.5;
                self.y2 = self.y1 * (PI * 0.5 - w).sin();
                self.level = self.a2 - self.y1;
            }
            Curve::Num(cv) => {
                if cv.abs() < 0.001 {
                    self.shape = Curve::Lin;
                    self.grow = (end - self.level) / c;
                } else {
                    let a1 = (end - self.level) / (1.0 - (cv as f64).exp());
                    self.a2 = self.level + a1;
                    self.b1 = a1;
                    self.grow = (cv as f64 / c).exp();
                }
            }
        }
    }
    #[inline]
    pub fn next(&mut self, sr: f32) -> f32 {
        if self.done {
            return self.level as f32;
        }
        if self.counter <= 0 {
            if self.seg >= self.n {
                self.done = true;
                return self.level as f32;
            }
            self.begin(sr);
        }
        let out = self.level;
        match self.shape {
            Curve::Lin => self.level += self.grow,
            Curve::Exp => self.level *= self.grow,
            Curve::Sine => {
                let y0 = self.b1 * self.y1 - self.y2;
                self.level = self.a2 - y0;
                self.y2 = self.y1;
                self.y1 = y0;
            }
            Curve::Num(_) => {
                self.b1 *= self.grow;
                self.level = self.a2 - self.b1;
            }
        }
        self.counter -= 1;
        if self.counter <= 0 {
            // Land on the segment's end exactly.
            self.level = self.levels[self.seg + 1] as f64;
            self.seg += 1;
            if self.seg >= self.n {
                self.done = true;
            }
        }
        out as f32
    }
    /// Where it is now.
    pub fn level(&self) -> f32 {
        self.level as f32
    }
    /// The same envelope begun from `level`, as a retriggered `EnvGen`
    /// goes on from where it was.
    pub fn from_level(mut self, level: f32) -> Env {
        self.level = level as f64;
        self
    }
    /// Start again from the top (a trigger).
    pub fn retrigger(&mut self) {
        self.seg = 0;
        self.counter = 0;
        self.done = false;
    }
}

/// `XLine` / `Line`.
#[derive(Clone, Copy, Default)]
pub struct Line {
    level: f64,
    grow: f64,
    end: f64,
    counter: i32,
    exp: bool,
}
impl Line {
    pub fn lin(start: f32, end: f32, dur: f32, rate: f32) -> Line {
        let c = ((dur * rate + 0.5) as i32).max(1);
        Line { level: start as f64, grow: (end - start) as f64 / c as f64, end: end as f64, counter: c, exp: false }
    }
    pub fn exp(start: f32, end: f32, dur: f32, rate: f32) -> Line {
        let c = ((dur * rate + 0.5) as i32).max(1);
        Line { level: start as f64, grow: (end as f64 / start as f64).powf(1.0 / c as f64), end: end as f64, counter: c, exp: true }
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        let out = self.level;
        if self.counter > 0 {
            self.counter -= 1;
            if self.counter == 0 {
                self.level = self.end;
            } else if self.exp {
                self.level *= self.grow;
            } else {
                self.level += self.grow;
            }
        }
        out as f32
    }
}

// ---- dynamics -----------------------------------------------------------

/// `Amplitude`: a peak follower.
#[derive(Clone, Copy, Default)]
pub struct Amplitude {
    pub y: f32,
    att: f32,
    rel: f32,
}
impl Amplitude {
    pub fn new(att: f32, rel: f32, sr: f32) -> Amplitude {
        let c = |t: f32| if t == 0.0 { 0.0 } else { ((LOG01 as f32) / (t * sr)).exp() };
        Amplitude { y: 0.0, att: c(att), rel: c(rel) }
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let v = x.abs();
        self.y = if v < self.y { v + (self.y - v) * self.rel } else { v + (self.y - v) * self.att };
        self.y
    }
}

/// `Compander`, as a downward compressor: a peak detector on the control
/// signal, and a gain that moves in a straight line over each block.
#[derive(Clone, Copy)]
pub struct Compander {
    det: Amplitude,
    pub gain: f32,
    step: f32,
}
impl Compander {
    pub fn new(clamp: f32, relax: f32, sr: f32) -> Compander {
        Compander { det: Amplitude::new(clamp, relax, sr), gain: 1.0, step: 0.0 }
    }
    /// Other times for the detector, from here on (what it holds stays).
    pub fn set_times(&mut self, clamp: f32, relax: f32, sr: f32) {
        let y = self.det.y;
        self.det = Amplitude::new(clamp, relax, sr);
        self.det.y = y;
    }
    /// Feed the detector one sample of the control signal.
    #[inline]
    pub fn detect(&mut self, c: f32) {
        self.det.next(c);
    }
    /// Once a block, after the detector has seen it: the gain to reach by
    /// the end of the next block.
    pub fn block(&mut self, thresh: f32, slope_below: f32, slope_above: f32) {
        let v = self.det.y;
        let next = if v < thresh {
            if slope_below == 1.0 {
                1.0
            } else {
                let g = (v / thresh).powf(slope_below - 1.0);
                if g.is_finite() {
                    g.min(1e6)
                } else {
                    1.0
                }
            }
        } else if slope_above == 1.0 {
            1.0
        } else {
            (v / thresh).powf(slope_above - 1.0)
        };
        self.step = (next - self.gain) / SUB as f32;
    }
    /// The gain for the next sample of the block.
    #[inline]
    pub fn gain(&mut self) -> f32 {
        let g = self.gain;
        self.gain += self.step;
        g
    }
}

/// A look-ahead limiter after SuperCollider's `Limiter`: the level moves
/// in a straight line over each window of `dur` seconds toward what the
/// loudest sample in sight needs.
///
/// It differs from the original in one way, on the safe side. There the
/// signal is held back one window, so the gain is still on its way down
/// while a sudden peak plays and a little of it gets through. Here the
/// signal is held back two windows: the gain has arrived before the peak
/// does, and nothing passes above the ceiling.
#[derive(Clone)]
pub struct Limiter {
    buf: Vec<f32>,
    n: usize,
    pos: usize,
    level: f32,
    target: f32,
    slope: f32,
    cur_max: f32,
    prev_max: f32,
    amp: f32,
}
impl Limiter {
    pub fn new(amp: f32, dur: f32, sr: f32) -> Limiter {
        let n = ((dur * sr).ceil() as usize).max(1);
        Limiter { buf: vec![0.0; n * 4], n, pos: 0, level: 1.0, target: 1.0, slope: 0.0, cur_max: 0.0, prev_max: 0.0, amp }
    }
    /// One stereo frame in, one out, two windows late.
    #[inline]
    pub fn next(&mut self, l: f32, r: f32) -> (f32, f32) {
        let w = self.pos * 2;
        let ol = self.buf[w];
        let or = self.buf[w + 1];
        self.buf[w] = l;
        self.buf[w + 1] = r;
        self.level += self.slope;
        let v = l.abs().max(r.abs());
        if v > self.cur_max {
            self.cur_max = v;
        }
        let out = (ol * self.level, or * self.level);
        self.pos += 1;
        if self.pos % self.n == 0 {
            if self.pos >= self.n * 2 {
                self.pos = 0;
            }
            // The window that plays next was read in one window ago, and
            // the one just read in plays after it. The gain is at what the
            // first needs already, and by the end of it must be at what
            // the second needs: so it heads for what the louder needs.
            let need = self.cur_max.max(self.prev_max);
            self.prev_max = self.cur_max;
            self.cur_max = 0.0;
            self.level = self.target;
            self.target = if need > self.amp { self.amp / need } else { 1.0 };
            self.slope = (self.target - self.level) / self.n as f32;
        }
        out
    }
    pub fn latency(&self) -> usize {
        self.n * 2
    }
}

