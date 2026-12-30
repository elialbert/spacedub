//! The next-generation voices (NEXT_GEN_SOUNDS.md): newer instruments
//! that stand in for the band's own when a dial of the desk asks, each a
//! port of a SynthDef of `engine/band.scd` named there (`sdLeadReed` and
//! the rest). The band's own voices are in `band.rs` and are not touched:
//! with every dial at 0 nothing in this file runs.
//!
//! These voices draw their noise and their note-to-note differences from
//! a generator of their own (`Organic::rng`), so that turning one on
//! leaves the noise of every other voice as it was.

use super::band::{pan2, Crunch, Cx, Hdr};
use super::ugens::*;
use crate::events::{np, voice, NoteArgs};
use crate::prng::Xo;

/// The desk's dials the band reads as a note starts.
#[derive(Clone, Copy, Debug)]
pub struct Dials {
    /// `x_warm_crunch`.
    pub warm: f32,
    /// `x_lead_voice`: 0 the melodica; to a quarter the reed, to a half
    /// the flute, to three quarters the mallet, above that the kora.
    pub lead: f32,
    /// `x_organic_vox`, `x_organic_keys`, `x_organic_drums`.
    pub vox: f32,
    pub keys: f32,
    pub drums: f32,
    /// The band's trim as an amplitude (`band_trim`).
    pub trim: f32,
}
impl Default for Dials {
    fn default() -> Dials {
        Dials { warm: 0.0, lead: 0.0, vox: 0.0, keys: 0.0, drums: 0.0, trim: 0.398_107_17 }
    }
}
impl Dials {
    /// Which lead instrument: 0 the melodica, 1 to 4 the newer four.
    pub fn lead_kind(&self) -> usize {
        if self.lead <= 0.0 {
            0
        } else {
            ((self.lead * 4.0).ceil() as usize).clamp(1, 4)
        }
    }
    /// How hard a note is played: its level over the band's trim.
    pub fn vel(&self, p: &NoteArgs) -> f32 {
        clipf(arg(p[np::AMP], 1.0) / self.trim.max(0.01), 0.25, 1.3)
    }
}

/// The lead's levels, set by measurement against the melodica with Mellow
/// at 70%: the reed and the flute, which are held, as loud as it on
/// average; the mallet and the kora, which are struck and die away,
/// peaking 4 dB over it. The same numbers as band.scd's (`leadLevel`).
pub const LEAD_LEVEL: [f32; 4] = [0.209, 0.115, 0.204, 0.31];
/// And over A4 each is brought up, by so many times an octave (`leadUp`):
/// the melodica's three oscillators stay loud as they go up, and these,
/// which are nearer a plain tone, did not.
pub const LEAD_UP: [f32; 4] = [1.0, 0.55, 0.5, 0.45];
fn lead_level(kind: usize, a: &LeadIn) -> f32 {
    a.amp * (1.0 - 0.3 * a.m) * LEAD_LEVEL[kind] * clipf(a.freq / 440.0, 1.0, 2.5).powf(LEAD_UP[kind])
}

/// `Balance2` at a level of the square root of two: in the middle each
/// side is as it came.
#[inline]
fn bal2(pos: f32) -> (f32, f32) {
    if pos == 0.0 {
        (1.0, 1.0)
    } else {
        let (l, r) = pan2(pos);
        (l * std::f32::consts::SQRT_2, r * std::f32::consts::SQRT_2)
    }
}

macro_rules! step {
    ($s:ident) => {
        $s.h.k += 1;
        if $s.h.k >= $s.h.end {
            $s.h.on = false;
            break;
        }
    };
}

/// What every lead instrument is given.
#[derive(Clone, Copy, Default)]
struct LeadIn {
    freq: f32,
    from: f32,
    slide: f32,
    slur: f32,
    amp: f32,
    vel: f32,
    hold: f32,
    pan: f32,
    dark: f32,
    crunch: f32,
    m: f32,
    warm: f32,
}
impl LeadIn {
    fn new(p: &NoteArgs, mellow: f32, d: &Dials) -> LeadIn {
        let freq = arg(p[np::FREQ], 440.0);
        let from = arg(p[np::FROM], 0.0);
        LeadIn {
            freq,
            from: if from > 0.0 { from } else { freq },
            slide: arg(p[np::SLIDE], 0.001).max(0.001),
            slur: clipf(arg(p[np::LEAD_SLUR], 0.0), 0.0, 1.0),
            amp: arg(p[np::AMP], 1.0),
            vel: d.vel(p),
            hold: arg(p[np::DUR], 0.5).max(0.08),
            pan: arg(p[np::PAN], -0.12),
            dark: 1.0 - arg(p[np::DEEP], 0.0) * 0.45,
            crunch: arg(p[np::CRUNCH], 0.0) * 0.5,
            m: clipf(mellow, 0.0, 1.0),
            warm: d.warm,
        }
    }
}

// ---- the reed -----------------------------------------------------------

/// The reed (`sdLeadReed`): one free reed in a box. A sine whose phase
/// its own pitch bends, the harder the more breath there is, through a
/// soft clip that leans to one side; a valve's click, air at the reed,
/// and three resonances of the box a little apart on the two sides.
#[derive(Clone, Default)]
pub struct Reed {
    pub(crate) h: Hdr,
    a: LeadIn,
    press: Env,
    glide: Line,
    vib: Sine,
    vib_hz: f32,
    vib_env: Env,
    settle: Env,
    sag: Env,
    trem: LfNoise,
    car: Sine,
    m1: Sine,
    m2: Sine,
    leak: LeakDc,
    pink: Option<[Pink; 2]>,
    click_bp: Biquad,
    click: Env,
    air_bp: Biquad,
    box_: [Biquad; 4],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    fnow: f32,
    tnow: f32,
    side: (f32, f32),
}
impl Reed {
    pub(crate) fn start(&mut self, p: &NoteArgs, mellow: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let a = LeadIn::new(p, mellow, d);
        let kr = cx.sr / SUB as f32;
        let att = if a.slur > 0.5 { 0.012 } else { 0.025 + 0.035 * a.m };
        let rel = 0.16 + 0.14 * a.m;
        self.h.start(born, wait, att + a.hold + rel, cx.sr);
        self.press = Env::new(&[0.0, 1.0, 0.85, 0.0], &[att, a.hold, rel], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-3.0)]);
        self.glide = Line::exp(a.from, a.freq, a.slide, kr);
        self.vib = Sine::new(0.0);
        self.vib_hz = 4.4 + cx.rng.range(-0.4, 0.4);
        self.vib_env = Env::new(&[0.0, 0.0, 1.0], &[0.28, 0.3], &[Curve::Lin]);
        self.settle = Env::new(&[1.0, 0.0], &[0.035], &[Curve::Num(-3.0)]);
        self.sag = Env::new(&[0.0, 0.0, 1.0], &[att + a.hold, rel], &[Curve::Num(2.0)]);
        self.trem = LfNoise::new(cx.rng);
        self.car = Sine::new(0.0);
        self.m1 = Sine::new(0.0);
        self.m2 = Sine::new(0.0);
        self.leak = LeakDc::new(0.9995, cx.sr);
        if self.pink.is_none() {
            self.pink = Some([Pink::new(cx.rng), Pink::new(cx.rng)]);
        }
        self.click_bp = Biquad::new(bpf(1800.0, 0.4, cx.sr));
        self.click = Env::perc(0.001, 0.009, 1.0, -4.0);
        self.air_bp = Biquad::new(bpf(clipf(a.freq * 2.5, 500.0, 4500.0), 0.35, cx.sr));
        self.box_ = [Biquad::new(bpf(580.0, 0.45, cx.sr)), Biquad::new(bpf(1280.0, 0.55, cx.sr)), Biquad::new(bpf(2350.0, 0.65, cx.sr)), Biquad::new(lpf(900.0, cx.sr))];
        self.hp = [[Biquad::new(hpf(220.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(3200.0 * a.dark * (1.0 - 0.35 * a.m), cx.sr)); 2];
        self.cr = [Crunch::new(a.crunch, 4500.0, cx.sr).warm(a.warm, cx.sr); 2];
        self.fnow = a.from;
        self.tnow = 0.0;
        self.side = bal2(a.pan);
        self.a = a;
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let a = self.a;
        let idx0 = 0.35 + 1.15 * a.vel * (1.0 - 0.45 * a.m);
        let lvl = lead_level(0, &a);
        let pink = self.pink.as_mut().unwrap();
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                let vib = self.vib.next(self.vib_hz, 1.0 / kr) * self.vib_env.next(kr) * 0.0028 * (1.0 - 0.5 * a.m);
                let settle = 1.0 - 0.008 * (1.0 - a.slur) * self.settle.next(kr);
                let sag = 1.0 - 0.006 * self.sag.next(kr);
                self.fnow = self.glide.next() * settle * sag * (1.0 + vib);
                self.tnow = self.trem.step2(3.8, kr, cx.rng) * 0.04;
            }
            let f = self.fnow;
            let pr = self.press.next(cx.sr);
            let pm = (pr * (1.0 + self.tnow)).max(0.0);
            let idx = idx0 * pm.powf(1.4);
            let bend = self.m1.next(f, cx.isr) * idx + self.m2.next(f * 2.0, cx.isr) * idx * 0.22;
            let reed = self.car.next_pm(f, bend, cx.isr);
            let reed = self.leak.next((reed * (1.0 + 1.4 * pm) + 0.28 * pm * reed * reed).tanh());
            let click = if self.click.done { 0.0 } else { self.click_bp.next(pink[0].next(cx.rng)) * self.click.next(cx.sr) * 0.18 * (1.0 - a.slur) };
            let air = self.air_bp.next(pink[1].next(cx.rng)) * 0.09 * pm * pm.sqrt();
            let sig = (reed + air) * pm + click;
            // The box it sounds in, a little wider than a point.
            let b1 = self.box_[0].next(sig) * 0.55;
            let b2 = self.box_[1].next(sig) * 0.45;
            let b3 = self.box_[2].next(sig) * (0.22 * (1.0 - 0.55 * a.m));
            let mid = b1 + b2 + b3 + self.box_[3].next(sig) * 0.35;
            let side = (b2 - b1 - b3) * 0.12;
            let mut o = [mid + side, mid - side];
            let tick = self.cr[0].will_tick();
            for (c, x) in o.iter_mut().enumerate() {
                let y = self.hp[c][0].next(*x);
                let y = self.hp[c][1].next(y);
                let y = self.lp[c].next(y) * lvl;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * self.side.0;
            r[i] += o[1] * self.side.1;
            step!(self);
        }
    }
}

// ---- the flute ----------------------------------------------------------

/// The flute (`sdLeadFlute`): a bamboo pipe. A plain tone with an octave
/// that comes in as it is blown harder, a puff of air on the front, and
/// breath at the note's own pitch, some of it rung by a short comb the
/// pipe's length.
#[derive(Clone)]
pub struct Flute {
    pub(crate) h: Hdr,
    a: LeadIn,
    press: Env,
    breath: Env,
    glide: Line,
    vib: Sine,
    vib_hz: f32,
    vib_env: Env,
    flat: Env,
    drift: LfNoise,
    osc: [Sine; 3],
    pink: [Pink; 2],
    chiff_bp: [Biquad; 2],
    chiff: Env,
    air_bp: [Biquad; 2],
    comb: [Delay; 2],
    comb_d: f32,
    comb_fb: f32,
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    fnow: f32,
    side: (f32, f32),
}
impl Flute {
    pub(crate) fn new(sr: f32, rng: &mut Xo) -> Flute {
        Flute {
            h: Hdr::default(),
            a: LeadIn::default(),
            press: Env::default(),
            breath: Env::default(),
            glide: Line::default(),
            vib: Sine::default(),
            vib_hz: 4.8,
            vib_env: Env::default(),
            flat: Env::default(),
            drift: LfNoise::default(),
            osc: [Sine::default(); 3],
            pink: [Pink::new(rng), Pink::new(rng)],
            chiff_bp: [Biquad::default(); 2],
            chiff: Env::default(),
            air_bp: [Biquad::default(); 2],
            comb: [Delay::new(0.012, sr), Delay::new(0.012, sr)],
            comb_d: 2.0,
            comb_fb: 0.0,
            hp: [[Biquad::default(); 2]; 2],
            lp: [Biquad::default(); 2],
            cr: [Crunch::default(); 2],
            fnow: 440.0,
            side: (1.0, 1.0),
        }
    }
    pub(crate) fn start(&mut self, p: &NoteArgs, mellow: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let a = LeadIn::new(p, mellow, d);
        let kr = cx.sr / SUB as f32;
        let att = if a.slur > 0.5 { 0.012 } else { 0.03 + 0.03 * a.m };
        let rel = 0.12 + 0.1 * a.m;
        self.h.start(born, wait, att + a.hold + rel + 0.06, cx.sr);
        let shape = [Curve::Num(2.0), Curve::Lin, Curve::Num(-3.0)];
        self.press = Env::new(&[0.0, 1.0, 0.9, 0.0], &[att, a.hold, rel], &shape);
        self.breath = Env::new(&[0.0, 1.0, 0.9, 0.0], &[att, a.hold, rel + 0.06], &shape);
        self.glide = Line::exp(a.from, a.freq, a.slide, kr);
        self.vib = Sine::new(0.0);
        self.vib_hz = 4.8 + cx.rng.range(-0.4, 0.4);
        self.vib_env = Env::new(&[0.0, 0.0, 1.0], &[0.3, 0.3], &[Curve::Lin]);
        self.flat = Env::new(&[1.0, 0.0], &[0.055], &[Curve::Num(-3.0)]);
        self.drift = LfNoise::new(cx.rng);
        self.osc = [Sine::new(0.0), Sine::new(0.3), Sine::new(0.7)];
        self.chiff_bp = [Biquad::new(bpf(clipf(a.freq * 2.0, 600.0, 6500.0), 0.22, cx.sr)); 2];
        self.chiff = Env::perc(0.004, 0.045, 1.0, -3.0);
        self.air_bp = [Biquad::new(bpf(clipf(a.freq * 1.02, 350.0, 5000.0), 0.14, cx.sr)); 2];
        let dt = clipf(1.0 / a.freq, 0.0002, 0.01);
        self.comb[0].clear();
        self.comb[1].clear();
        self.comb_d = (dt * cx.sr).max(2.0);
        self.comb_fb = (-6.907_755 * dt / 0.018).exp();
        self.hp = [[Biquad::new(hpf(220.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(5200.0 * a.dark * (1.0 - 0.4 * a.m), cx.sr)); 2];
        self.cr = [Crunch::new(a.crunch, 4500.0, cx.sr).warm(a.warm, cx.sr); 2];
        self.fnow = a.from;
        self.side = bal2(a.pan);
        self.a = a;
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let a = self.a;
        let lvl = lead_level(1, &a);
        let chiff_lvl = 0.45 * a.vel * (1.0 - a.slur * 0.7);
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                let vib = self.vib.next(self.vib_hz, 1.0 / kr) * self.vib_env.next(kr) * 0.003 * (1.0 - 0.5 * a.m);
                // It starts a little flat, the more the harder it is blown.
                let flat = 1.0 - 0.0104 * (1.0 - a.slur) * a.vel.min(1.0) * self.flat.next(kr);
                self.fnow = self.glide.next() * flat * (1.0 + self.drift.step2(2.8, kr, cx.rng) * 0.003) * (1.0 + vib);
            }
            let f = self.fnow;
            let pr = self.press.next(cx.sr);
            let br = self.breath.next(cx.sr);
            let ov2 = clipf(pr * a.vel - 0.35, 0.0, 1.0) * 0.42 * (1.0 - 0.4 * a.m);
            let bore = self.osc[0].next(f, cx.isr) + self.osc[1].next(f * 2.0, cx.isr) * ov2 + self.osc[2].next(f * 3.0, cx.isr) * 0.08 * pr * pr;
            let bore = (bore * 1.15).tanh() * pr;
            let ch = if self.chiff.done { 0.0 } else { self.chiff.next(cx.sr) * chiff_lvl };
            let tick = self.cr[0].will_tick();
            let mut o = [0.0f32; 2];
            for (c, x) in o.iter_mut().enumerate() {
                let n = self.pink[c].next(cx.rng);
                let air = self.chiff_bp[c].next(n) * ch + self.air_bp[c].next(n) * 0.22 * br;
                // The pipe rings the air at its own pitch.
                let ring = self.comb[c].tap_c(self.comb_d - 1.0);
                self.comb[c].write(air * 0.18 + ring * self.comb_fb);
                let y = bore + air + ring;
                let y = self.hp[c][0].next(y);
                let y = self.hp[c][1].next(y);
                let y = self.lp[c].next(y) * lvl;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * self.side.0;
            r[i] += o[1] * self.side.1;
            step!(self);
        }
    }
}

// ---- the mallet ---------------------------------------------------------

/// The mallet (`sdLeadMallet`): a struck bar, between a kalimba's tine
/// (Mellow at 0) and a rosewood bar (at 1). Five modes, each a cosine
/// under an envelope that is 60 dB down at its end, weighted by where on
/// the bar this note was struck; a thump of the mallet; the upper modes a
/// little to either side.
#[derive(Clone, Default)]
pub struct Mallet {
    pub(crate) h: Hdr,
    a: LeadIn,
    osc: [Sine; 5],
    env: [Env; 5],
    f: [f32; 5],
    g: [(f32, f32); 5],
    bend: Env,
    pink: Option<Pink>,
    thump_bp: Biquad,
    thump: Env,
    click: Sine,
    click_env: Env,
    body: [Biquad; 2],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    side: (f32, f32),
}
const MALLET_TINE: [f32; 5] = [1.0, 2.92, 6.25, 10.8, 15.9];
const MALLET_BAR: [f32; 5] = [1.0, 3.98, 9.25, 14.8, 21.0];
const MALLET_DEC: [f32; 5] = [1.0, 0.34, 0.15, 0.07, 0.035];
const MALLET_AMP: [f32; 5] = [1.0, 0.5, 0.3, 0.2, 0.12];
const MALLET_PAN: [f32; 5] = [0.0, -0.25, 0.25, -0.25, 0.25];
impl Mallet {
    pub(crate) fn start(&mut self, p: &NoteArgs, mellow: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let a = LeadIn::new(p, mellow, d);
        let pos = cx.rng.range(0.18, 0.44);
        let base = clipf(a.hold * 1.6 + 0.35, 0.35, 2.2) * (261.6 / a.freq.max(180.0)).powf(0.35);
        self.h.start(born, wait, 0.001 + base, cx.sr);
        // A slurred note is struck more softly; nothing glides.
        let bright = (0.5 + 0.5 * a.vel) * (1.0 - 0.5 * a.slur);
        for k in 0..5 {
            let ratio = MALLET_TINE[k] + (MALLET_BAR[k] - MALLET_TINE[k]) * a.m;
            let fk = a.freq * ratio;
            // A mode near the top of what the rate can carry fades out.
            let top = clipf((0.45 * cx.sr - fk) / (0.1 * cx.sr), 0.0, 1.0);
            let w = ((k as f32 + 1.0) * std::f32::consts::PI * pos).sin().abs() * MALLET_AMP[k] * if k == 0 { 1.0 } else { bright } * top;
            let (pl, pr) = pan2(clipf(a.pan + MALLET_PAN[k], -1.0, 1.0));
            self.f[k] = fk;
            self.g[k] = (w * pl, w * pr);
            self.osc[k] = Sine::new(std::f32::consts::FRAC_PI_2);
            self.env[k] = Env::perc(0.001, base * MALLET_DEC[k], 1.0, -6.908);
        }
        self.bend = Env::perc(0.0, 0.015, 1.0, -4.0);
        if self.pink.is_none() {
            self.pink = Some(Pink::new(cx.rng));
        }
        self.thump_bp = Biquad::new(bpf(clipf(a.freq * 3.2 * (0.6 + 0.5 * a.vel), 600.0, 6000.0), 0.4, cx.sr));
        self.thump = Env::perc(0.0005, 0.006, 1.0, -4.0);
        self.click = Sine::new(std::f32::consts::FRAC_PI_2);
        self.click_env = Env::perc(0.0003, 0.007, 1.0, -4.0);
        self.body = [Biquad::new(bpf(a.freq, 0.45, cx.sr)); 2];
        self.hp = [[Biquad::new(hpf(220.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf((6000.0 * a.dark * (1.0 - 0.4 * a.m)).min(cx.sr * 0.45), cx.sr)); 2];
        self.cr = [Crunch::new(a.crunch, 4500.0, cx.sr).warm(a.warm, cx.sr); 2];
        self.side = (std::f32::consts::SQRT_2, std::f32::consts::SQRT_2);
        self.a = a;
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let a = self.a;
        let lvl = lead_level(2, &a);
        let soft = 1.0 - 0.6 * a.slur;
        let (cl, cr_) = pan2(a.pan);
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let bend = 1.0 + 0.006 * a.vel * self.bend.next(cx.sr);
            let (mut sl, mut sr_) = (0.0, 0.0);
            for k in 0..5 {
                let x = self.osc[k].next(self.f[k] * bend, cx.isr) * self.env[k].next(cx.sr);
                sl += x * self.g[k].0;
                sr_ += x * self.g[k].1;
            }
            if !self.click_env.done {
                let mut hit = self.click.next(a.freq * 1.45, cx.isr) * self.click_env.next(cx.sr) * 0.14;
                if !self.thump.done {
                    hit += self.thump_bp.next(self.pink.as_mut().unwrap().next(cx.rng)) * self.thump.next(cx.sr) * 0.28;
                }
                sl += hit * soft * cl;
                sr_ += hit * soft * cr_;
            }
            let tick = self.cr[0].will_tick();
            let mut o = [sl, sr_];
            for (c, x) in o.iter_mut().enumerate() {
                let y = *x + self.body[c].next(*x) * 0.25;
                let y = self.hp[c][0].next(y);
                let y = self.hp[c][1].next(y);
                let y = self.lp[c].next(y) * lvl;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * self.side.0;
            r[i] += o[1] * self.side.1;
            step!(self);
        }
    }
}

// ---- the kora -----------------------------------------------------------

/// The kora (`sdLeadKora`): two plucked strings a hair apart, one to
/// either side, and two resonances of a gourd. What plucks a string is
/// its shape as the thumb lets go, a triangle with its corner a part of
/// the way along, and a little noise for the thumb.
#[derive(Clone)]
pub struct Kora {
    pub(crate) h: Hdr,
    a: LeadIn,
    env: Env,
    pink: [Pink; 2],
    exc_lp: [Biquad; 2],
    tri: [f64; 2],
    tri_f: [f32; 2],
    pos: f32,
    string: [Pluck; 2],
    body: [[Biquad; 2]; 2],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    g: [(f32, f32); 2],
}
impl Kora {
    pub(crate) fn new(sr: f32, rng: &mut Xo) -> Kora {
        Kora {
            h: Hdr::default(),
            a: LeadIn::default(),
            env: Env::default(),
            pink: [Pink::new(rng), Pink::new(rng)],
            exc_lp: [Biquad::default(); 2],
            tri: [0.0; 2],
            tri_f: [440.0; 2],
            pos: 0.2,
            string: [Pluck::new(0.03, sr), Pluck::new(0.03, sr)],
            body: [[Biquad::default(); 2]; 2],
            hp: [[Biquad::default(); 2]; 2],
            lp: [Biquad::default(); 2],
            cr: [Crunch::default(); 2],
            g: [(0.7, 0.7); 2],
        }
    }
    pub(crate) fn start(&mut self, p: &NoteArgs, mellow: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let a = LeadIn::new(p, mellow, d);
        let pos = cx.rng.range(0.14, 0.32);
        let hold = a.hold.min(1.9);
        self.h.start(born, wait, 0.001 + hold + 0.45, cx.sr);
        self.env = Env::linen(0.001, hold, 0.45, 1.0, Curve::Num(-3.0));
        let ring = clipf(a.hold * 2.0 + 0.8, 0.8, 3.0);
        let coef = 0.25 + 0.2 * a.m;
        self.pos = pos;
        for c in 0..2 {
            let f = a.freq * if c == 0 { 1.0 } else { 1.0018 };
            self.exc_lp[c] = Biquad::new(lpf(5000.0, cx.sr));
            self.tri[c] = 0.0;
            self.tri_f[c] = f;
            self.string[c].trigger((1.0 / f).min(0.03), ring, coef, cx.sr);
            self.body[c] = [Biquad::new(bpf(290.0, 0.45, cx.sr)), Biquad::new(bpf(740.0, 0.5, cx.sr))];
            self.g[c] = pan2(clipf(a.pan + if c == 0 { -0.14 } else { 0.14 }, -1.0, 1.0));
        }
        self.hp = [[Biquad::new(hpf(220.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(6500.0 * a.dark * (1.0 - 0.35 * a.m), cx.sr)); 2];
        self.cr = [Crunch::new(a.crunch, 4500.0, cx.sr).warm(a.warm, cx.sr); 2];
        self.a = a;
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let a = self.a;
        let lvl = lead_level(3, &a);
        // A slurred note is plucked more softly; nothing glides.
        let soft = 1.0 - 0.4 * a.slur;
        let thumb = 0.1 + 0.3 * a.vel;
        let duty = self.pos as f64;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let e = self.env.next(cx.sr) * lvl;
            let (mut sl, mut sr_) = (0.0, 0.0);
            for c in 0..2 {
                // (`VarSaw`: from -1 up to 1 at `duty` of the way, and back.)
                let ph = self.tri[c];
                let z = if ph < duty { ph * 2.0 / duty } else { (1.0 - ph) * 2.0 / (1.0 - duty) };
                self.tri[c] = (ph + (self.tri_f[c] * cx.isr) as f64).fract();
                let x = ((z - 1.0) as f32 * 0.5 + self.exc_lp[c].next(self.pink[c].next(cx.rng)) * thumb) * soft;
                let s = self.string[c].next(x);
                let s = self.body[c][0].next(s) * 0.35 + self.body[c][1].next(s) * 0.25 + s * 0.65;
                sl += s * self.g[c].0;
                sr_ += s * self.g[c].1;
            }
            let tick = self.cr[0].will_tick();
            let mut o = [sl, sr_];
            for (c, x) in o.iter_mut().enumerate() {
                let y = self.hp[c][0].next(*x);
                let y = self.hp[c][1].next(y);
                let y = self.lp[c].next(y) * e;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * std::f32::consts::SQRT_2;
            r[i] += o[1] * std::f32::consts::SQRT_2;
            step!(self);
        }
    }
}

// ---- the newer visitors (`x_organic_vox`) ---------------------------------

/// The newer visitors' levels, set by measurement against the old ones:
/// the horn, the sigh, the chop, the siren, the drone. The same numbers
/// as band.scd's (`voxLevel`).
pub const VOX_LEVEL: [f32; 5] = [0.123, 4.2, 1.45, 0.2, 1.0];

/// The horn (`sdHornO`): two players, each a sine whose phase its own
/// pitch bends by an amount that comes up after the note has begun; a
/// bell, some air, and the second player a few milliseconds behind.
#[derive(Clone)]
pub struct HornO {
    pub(crate) h: Hdr,
    env: Env,
    lip: Env,
    vib: Sine,
    vib_hz: f32,
    vib_env: Env,
    drop: Env,
    up: Env,
    glide: Line,
    drift: LfNoise,
    car: [Sine; 2],
    m1: [Sine; 2],
    m2: [Sine; 2],
    bell: [[Biquad; 3]; 2],
    air: [Biquad; 2],
    pink: [Pink; 2],
    behind: Delay,
    late: usize,
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    g: [(f32, f32); 2],
    amp: f32,
    vel: f32,
    deep: f32,
    fall: f32,
    slur: f32,
    f: [f32; 2],
    lip_now: f32,
}
impl HornO {
    pub(crate) fn new(sr: f32, rng: &mut Xo) -> HornO {
        HornO {
            h: Hdr::default(),
            env: Env::default(),
            lip: Env::default(),
            vib: Sine::default(),
            vib_hz: 4.6,
            vib_env: Env::default(),
            drop: Env::default(),
            up: Env::default(),
            glide: Line::default(),
            drift: LfNoise::default(),
            car: [Sine::default(); 2],
            m1: [Sine::default(); 2],
            m2: [Sine::default(); 2],
            bell: [[Biquad::default(); 3]; 2],
            air: [Biquad::default(); 2],
            pink: [Pink::new(rng), Pink::new(rng)],
            behind: Delay::new(0.02, sr),
            late: 1,
            hp: [[Biquad::default(); 2]; 2],
            lp: [Biquad::default(); 2],
            cr: [Crunch::default(); 2],
            g: [(0.7, 0.7); 2],
            amp: 0.0,
            vel: 0.85,
            deep: 0.0,
            fall: 0.0,
            slur: 0.0,
            f: [220.0; 2],
            lip_now: 0.15,
        }
    }
    pub(crate) fn start(&mut self, p: &NoteArgs, vel: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 0.5).max(0.08);
        let kr = cx.sr / SUB as f32;
        let freq = arg(p[np::FREQ], 220.0);
        let from = arg(p[np::FROM], 0.0);
        self.slur = clipf(arg(p[np::LEAD_SLUR], 0.0), 0.0, 1.0);
        self.h.start(born, wait, 0.045 + hold + 0.16, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 0.75, 0.0], &[if self.slur > 0.5 { 0.015 } else { 0.045 }, hold, 0.16], &[Curve::Num(2.0), Curve::Num(-1.0), Curve::Num(-3.0)]);
        self.lip = Env::new(&[0.15, 1.0, 0.72, 0.2], &[0.075, hold * 0.6, hold * 0.4 + 0.14], &[Curve::Num(2.0), Curve::Num(-1.0), Curve::Num(-2.0)]);
        self.vib = Sine::new(0.0);
        self.vib_hz = 4.6 + cx.rng.range(-0.3, 0.3);
        self.vib_env = Env::new(&[0.0, 0.0, 1.0], &[0.25, 0.35], &[Curve::Lin]);
        self.drop = Env::new(&[0.0, 0.0, 1.0], &[hold * 0.6, hold * 0.4 + 0.16], &[Curve::Num(2.0)]);
        self.up = Env::new(&[1.0, 0.0], &[0.06], &[Curve::Num(-3.0)]);
        self.glide = Line::exp(if from > 0.0 { from } else { freq }, freq, arg(p[np::SLIDE], 0.001).max(0.001), kr);
        self.late = ((cx.rng.range(0.009, 0.016) * cx.sr) as usize).max(1);
        self.drift = LfNoise::new(cx.rng);
        self.behind.clear();
        let pan = arg(p[np::PAN], 0.18);
        for c in 0..2 {
            self.car[c] = Sine::new(0.0);
            self.m1[c] = Sine::new(0.0);
            self.m2[c] = Sine::new(0.0);
            self.bell[c] = [Biquad::new(bpf(clipf(freq * 2.8, 550.0, 1800.0), 0.7, cx.sr)), Biquad::new(bpf(1450.0, 0.6, cx.sr)), Biquad::new(lpf(1100.0, cx.sr))];
            self.air[c] = Biquad::new(bpf(clipf(freq * 3.5, 600.0, 4200.0), 0.5, cx.sr));
            self.g[c] = pan2(clipf(pan + if c == 0 { -0.14 } else { 0.14 }, -1.0, 1.0));
        }
        self.hp = [[Biquad::new(hpf(130.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(4800.0, cx.sr)); 2];
        self.cr = [Crunch::new(arg(p[np::CRUNCH], 0.0) * 0.5, 4500.0, cx.sr).warm(d.warm, cx.sr); 2];
        self.amp = arg(p[np::AMP], 1.0) * VOX_LEVEL[0];
        self.vel = vel;
        self.deep = arg(p[np::DEEP], 0.0);
        self.fall = clipf(arg(p[np::FALL], 0.0), 0.0, 1.0);
        self.f = [freq; 2];
        self.lip_now = 0.15;
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                let vib = self.vib.next(self.vib_hz, 1.0 / kr) * self.vib_env.next(kr) * 0.005;
                let drop = 1.0 - self.fall * 0.11 * self.drop.next(kr);
                let f = self.glide.next() * (1.0 - 0.02 * (1.0 - self.slur) * self.up.next(kr)) * (1.0 + vib) * drop;
                self.f = [f, f * (1.0 + self.drift.step2(1.9, kr, cx.rng) * 0.004)];
                self.lip_now = self.lip.next(kr);
            }
            let lip = self.lip_now;
            let idx0 = (0.3 + 3.3 * lip * self.vel) * (1.0 - 0.35 * self.deep);
            let (mut sl, mut sr_) = (0.0, 0.0);
            for c in 0..2 {
                let (f, idx) = (self.f[c], idx0 * if c == 0 { 1.0 } else { 0.85 });
                let bend = self.m1[c].next(f, cx.isr) * idx + self.m2[c].next(f * 2.0, cx.isr) * idx * 0.18;
                let brass = self.car[c].next_pm(f, bend, cx.isr);
                let mut bell = self.bell[c][0].next(brass) * 0.55 + self.bell[c][1].next(brass) * 0.25 + self.bell[c][2].next(brass) * 0.45 + brass * 0.2 + self.air[c].next(self.pink[c].next(cx.rng)) * 0.05 * lip;
                if c == 1 {
                    // The second player, a few milliseconds behind.
                    self.behind.write(bell);
                    bell = self.behind.tap(self.late);
                }
                sl += bell * self.g[c].0;
                sr_ += bell * self.g[c].1;
            }
            let e = self.env.next(cx.sr) * self.amp;
            let tick = self.cr[0].will_tick();
            let mut o = [sl, sr_];
            for (c, x) in o.iter_mut().enumerate() {
                let y = self.hp[c][0].next(*x);
                let y = self.hp[c][1].next(y);
                let y = self.lp[c].next(y) * e;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * std::f32::consts::SQRT_2;
            r[i] += o[1] * std::f32::consts::SQRT_2;
            step!(self);
        }
    }
}

/// The sigh (`sdSighO`): a small choir. Each of the two notes is three
/// voices across the two sides, each drifting on its own; the voice is a
/// saw with its top taken off; five formants from "ah" to "oo", the
/// second turned over; and breath that grows as it runs out.
#[derive(Clone, Default)]
pub struct SighO {
    pub(crate) h: Hdr,
    env: Env,
    m: Line,
    mv: f32,
    saw: [Saw; 6],
    throat: [Biquad; 6],
    drift: [LfNoise; 6],
    rough: [LfNoise; 6],
    fv: [f32; 6],
    pink: Option<[Pink; 2]>,
    form: [[Biquad; 5]; 2],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    freqs: [f32; 2],
    amp: f32,
}
const SIGH_PAN: [f32; 3] = [-0.6, 0.0, 0.6];
impl SighO {
    pub(crate) fn start(&mut self, p: &NoteArgs, _vel: f32, _d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 3.0).max(0.5);
        let kr = cx.sr / SUB as f32;
        self.h.start(born, wait, hold + 0.4, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 0.7, 0.0], &[hold * 0.35, hold * 0.35, hold * 0.3 + 0.4], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-2.0)]);
        self.m = Line::lin(0.0, 1.0, hold, kr);
        self.mv = 0.0;
        self.freqs = [arg(p[np::F0], 196.0), arg(p[np::F0 + 1], 293.7)];
        for n in 0..6 {
            self.saw[n] = Saw::default();
            self.throat[n] = Biquad::new(lpf(clipf(self.freqs[n / 3] * 4.5, 500.0, 2200.0), cx.sr));
            self.drift[n] = LfNoise::new(cx.rng);
            self.rough[n] = LfNoise::new(cx.rng);
            self.fv[n] = self.freqs[n / 3];
        }
        if self.pink.is_none() {
            self.pink = Some([Pink::new(cx.rng), Pink::new(cx.rng)]);
        }
        for c in 0..2 {
            self.form[c] = [Biquad::default(), Biquad::default(), Biquad::default(), Biquad::new(bpf(3350.0, 0.08, cx.sr)), Biquad::new(bpf(4200.0, 0.1, cx.sr))];
        }
        self.hp = [[Biquad::new(hpf(200.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(4500.0 * (1.0 - arg(p[np::DEEP], 0.0) * 0.4), cx.sr)); 2];
        self.amp = arg(p[np::AMP], 1.0) * VOX_LEVEL[1];
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let gain = [1.0, -0.68, 0.24, 0.1, 0.05];
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                self.mv = self.m.next();
                let fall = 1.0 - 0.02 * self.mv * self.mv;
                for n in 0..6 {
                    self.fv[n] = self.freqs[n / 3] * fall * (1.0 + self.drift[n].step2(0.8 + 0.12 * n as f32, kr, cx.rng) * 0.003) * (1.0 + self.rough[n].step1(28.0, kr, cx.rng) * 0.0025);
                }
                let f1 = bpf(linexp(self.mv, 0.0, 1.0, 730.0, 310.0), 0.11, cx.sr);
                let f2 = bpf(linexp(self.mv, 0.0, 1.0, 1180.0, 780.0), 0.1, cx.sr);
                let f3 = bpf(linexp(self.mv, 0.0, 1.0, 2550.0, 2250.0), 0.09, cx.sr);
                for c in 0..2 {
                    self.form[c][0].target(f1);
                    self.form[c][1].target(f2);
                    self.form[c][2].target(f3);
                }
            }
            let (mut sl, mut sr_) = (0.0, 0.0);
            for n in 0..6 {
                let x = self.throat[n].next(self.saw[n].next(self.fv[n], cx.isr));
                let (pl, pr) = pan2(SIGH_PAN[n % 3]);
                sl += x * pl;
                sr_ += x * pr;
            }
            let air = 0.05 + 0.14 * self.mv * self.mv;
            let e = self.env.next(cx.sr) * self.amp;
            let pink = self.pink.as_mut().unwrap();
            let mut o = [sl * 0.2, sr_ * 0.2];
            for (c, x) in o.iter_mut().enumerate() {
                let v = *x + pink[c].next(cx.rng) * air;
                let mut y = 0.0;
                for (k, g) in gain.iter().enumerate() {
                    y += self.form[c][k].next(v) * g;
                }
                let y = self.hp[c][0].next(y);
                let y = self.hp[c][1].next(y);
                *x = (self.lp[c].next(y) * e).tanh();
            }
            l[i] += o[0];
            r[i] += o[1];
            step!(self);
        }
    }
}

/// The vocal chop (`sdVoxO`): the sigh's throat, a puff of air on the
/// front, and four formants, the second turned over.
#[derive(Clone, Default)]
pub struct VoxO {
    pub(crate) h: Hdr,
    env: Env,
    scoop: Env,
    glide: Line,
    rough: LfNoise,
    saw: Saw,
    throat: Biquad,
    pink: Option<[Pink; 2]>,
    form: [Biquad; 4],
    f2: f32,
    wide: f32,
    puff_bp: Biquad,
    puff: Env,
    hp: [Biquad; 2],
    lp: Biquad,
    crunch: Crunch,
    freq: f32,
    amp: f32,
    scoop_amt: f32,
    fnow: f32,
    pan: (f32, f32),
}
impl VoxO {
    pub(crate) fn start(&mut self, p: &NoteArgs, _vel: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 0.15).max(0.04);
        let v = clipf(arg(p[np::VOWEL], 0.0).round(), 0.0, 2.0) as usize;
        let kr = cx.sr / SUB as f32;
        self.freq = arg(p[np::FREQ], 260.0);
        self.wide = clipf(self.freq / 260.0, 1.0, 2.0).sqrt();
        self.h.start(born, wait, 0.008 + hold + 0.065, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 0.85, 0.0], &[0.008, hold, 0.065], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-3.0)]);
        self.scoop = Env::new(&[1.0, 0.0], &[0.05], &[Curve::Num(-3.0)]);
        self.glide = Line::lin(0.94, 1.06, hold, kr);
        self.rough = LfNoise::new(cx.rng);
        self.saw = Saw::default();
        self.throat = Biquad::new(lpf(clipf(self.freq * 4.5, 500.0, 2200.0), cx.sr));
        if self.pink.is_none() {
            self.pink = Some([Pink::new(cx.rng), Pink::new(cx.rng)]);
        }
        self.f2 = [1150.0, 1900.0, 820.0][v];
        self.form = [
            Biquad::new(bpf([800.0, 420.0, 460.0][v], 0.16 * self.wide, cx.sr)),
            Biquad::new(bpf(self.f2 * 0.94, 0.14 * self.wide, cx.sr)),
            Biquad::new(bpf([2900.0, 2600.0, 2830.0][v], 0.12 * self.wide, cx.sr)),
            Biquad::new(bpf(3400.0, 0.1 * self.wide, cx.sr)),
        ];
        self.puff_bp = Biquad::new(bpf(2400.0, 0.4, cx.sr));
        self.puff = Env::perc(0.001, 0.008, 1.0, -4.0);
        self.hp = [Biquad::new(hpf(250.0, cx.sr)); 2];
        self.lp = Biquad::new(lpf(5000.0 * (1.0 - arg(p[np::DEEP], 0.0) * 0.4), cx.sr));
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0) * 0.5, 4500.0, cx.sr).warm(d.warm, cx.sr);
        self.amp = arg(p[np::AMP], 1.0) * VOX_LEVEL[2];
        self.scoop_amt = arg(p[np::SCOOP], 0.3);
        self.fnow = self.freq;
        self.pan = pan2(arg(p[np::PAN], 0.0));
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let gain = [1.0, -0.65, 0.28, 0.14];
        let pink = self.pink.as_mut().unwrap();
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                self.fnow = self.freq * (1.0 - self.scoop_amt * 0.12 * self.scoop.next(kr)) * (1.0 + self.rough.step1(28.0, kr, cx.rng) * 0.0025);
                let gl = self.glide.next();
                if self.h.k > 0 {
                    self.form[1].target(bpf(self.f2 * gl, 0.14 * self.wide, cx.sr));
                }
            }
            let src = self.throat.next(self.saw.next(self.fnow, cx.isr)) + pink[0].next(cx.rng) * 0.03;
            let mut sig = 0.0;
            for (k, g) in gain.iter().enumerate() {
                sig += self.form[k].next(src) * g;
            }
            if !self.puff.done {
                sig += self.puff_bp.next(pink[1].next(cx.rng)) * self.puff.next(cx.sr) * 0.18;
            }
            let sig = self.hp[0].next(sig);
            let sig = self.lp.next(self.hp[1].next(sig));
            let sig = self.crunch.next((sig * self.env.next(cx.sr) * self.amp).tanh() * 0.6);
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            step!(self);
        }
    }
}

/// The siren (`sdSirenO`): a box of parts. A sweep that is not quite
/// steady, with its corners rounded, through a resonant low-pass that
/// follows the pitch and a soft clip that leans to one side.
#[derive(Clone, Default)]
pub struct SirenO {
    pub(crate) h: Hdr,
    env: Env,
    lfo: Lfo,
    lag: Lag,
    wander: LfNoise,
    sink: Line,
    f: Ramp,
    trem: Ramp,
    pul: Pulse,
    saw: Saw,
    rlp: Biquad,
    leak: LeakDc,
    hp: [Biquad; 2],
    amp: f32,
    lo: f32,
    hi: f32,
    rate: f32,
    shape: usize,
}
impl SirenO {
    pub(crate) fn start(&mut self, p: &NoteArgs, _vel: f32, _d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let hold = arg(p[np::DUR], 2.0).max(0.2);
        let kr = cx.sr / SUB as f32;
        self.h.start(born, wait, 0.01 + hold + 0.08, cx.sr);
        self.env = Env::linen(0.01, hold, 0.08, 1.0, Curve::Lin);
        self.lfo = Lfo::default();
        self.lag = Lag::new(0.004, kr);
        self.wander = LfNoise::new(cx.rng);
        self.sink = Line::lin(1.0, 1.0 - clipf(arg(p[np::FALL], 0.0), 0.0, 1.0) * 0.5, hold, kr);
        self.f = Ramp::default();
        self.trem = Ramp::default();
        self.pul = Pulse::default();
        self.saw = Saw::default();
        self.rlp = Biquad::default();
        self.leak = LeakDc::new(0.9995, cx.sr);
        self.hp = [Biquad::new(hpf(150.0, cx.sr)); 2];
        self.amp = arg(p[np::AMP], 1.0) * VOX_LEVEL[3];
        self.lo = clipf(arg(p[np::LO], 520.0), 200.0, 3000.0);
        self.hi = clipf(arg(p[np::HI], 1150.0), 200.0, 4000.0);
        self.rate = arg(p[np::RATE], 4.0);
        self.shape = clipf(arg(p[np::SHAPE], 0.0), 0.0, 2.0) as usize;
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                let ph = self.lfo.step(self.rate * (1.0 + self.wander.step1(1.7, kr, cx.rng) * 0.035), 1.0 / kr);
                let lfo = self.lag.next(match self.shape {
                    0 => Lfo::tri(ph),
                    1 => Lfo::saw(ph),
                    _ => Lfo::pulse(ph, 0.5) * 2.0 - 1.0,
                });
                let f = linexp(lfo, -1.0, 1.0, self.lo, self.hi) * self.sink.next();
                self.f.target(f);
                self.trem.target(1.0 - 0.18 * (lfo * 0.5 + 0.5));
                let c = rlpf(clipf(f * 2.4, 300.0, 8000.0), 0.38, cx.sr);
                if self.h.k == 0 {
                    self.rlp = Biquad::new(c);
                } else {
                    self.rlp.target(c);
                }
            }
            let f = self.f.next();
            let sig = self.rlp.next(self.pul.next(f, 0.5, cx.isr) + self.saw.next(f, cx.isr) * 0.3);
            let sig = self.leak.next((sig * 2.2 + 0.2 * sig * sig).tanh());
            let sig = self.hp[0].next(sig);
            let out = self.hp[1].next(sig) * self.trem.next() * self.env.next(cx.sr) * self.amp;
            l[i] += out;
            r[i] += out;
            step!(self);
        }
    }
}

/// The drone (`sdDroneO`): the old one's three pitches, with each upper
/// partial (and a third, at 4.18 times the pitch) swelling and fading on
/// a slow clock of its own, and rosin that comes and goes.
#[derive(Clone, Default)]
pub struct DroneO {
    pub(crate) h: Hdr,
    env: Env,
    osc: [[[Sine; 4]; 2]; 3],
    drift: [[LfNoise; 2]; 3],
    dv: [[f32; 2]; 3],
    breathe: [[LfNoise; 3]; 3],
    bv: [[f32; 3]; 3],
    rosin: [LfNoise; 3],
    rv: [f32; 3],
    pink: Option<[[Pink; 2]; 3]>,
    air: [[Biquad; 2]; 3],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    freqs: [f32; 3],
    amp: f32,
}
impl DroneO {
    pub(crate) fn start(&mut self, p: &NoteArgs, _vel: f32, _d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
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
                self.osc[j][c] = [Sine::new(0.0); 4];
                self.drift[j][c] = LfNoise::new(cx.rng);
                self.dv[j][c] = 1.0;
                self.air[j][c] = Biquad::new(bpf(self.freqs[j], 0.06, cx.sr));
            }
            for k in 0..3 {
                self.breathe[j][k] = LfNoise::new(cx.rng);
                self.bv[j][k] = 1.0;
            }
            self.rosin[j] = LfNoise::new(cx.rng);
            self.rv[j] = 1.0;
        }
        let h = hpf(180.0, cx.sr);
        self.hp = [[Biquad::new(h); 2]; 2];
        self.lp = [Biquad::new(lpf(3200.0 * (1.0 - 0.45 * clipf(arg(p[np::DEEP], 0.0), 0.0, 1.0)), cx.sr)); 2];
        self.amp = arg(p[np::AMP], 1.0) * VOX_LEVEL[4];
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let w = [1.0, 0.8, 0.6];
        let pink = self.pink.as_mut().unwrap();
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                for j in 0..3 {
                    for c in 0..2 {
                        self.dv[j][c] = 1.0 + self.drift[j][c].step1(0.15, kr, cx.rng) * 0.004;
                    }
                    for (k, hz) in [0.09, 0.13, 0.21].iter().enumerate() {
                        self.bv[j][k] = 1.0 + self.breathe[j][k].step2(*hz, kr, cx.rng) * 0.8;
                    }
                    self.rv[j] = 1.0 + self.rosin[j].step2(0.17, kr, cx.rng) * 0.6;
                }
            }
            let e = self.env.next(cx.sr) * self.amp;
            let mut out = [0.0f32; 2];
            for (c, o) in out.iter_mut().enumerate() {
                let mut sig = 0.0;
                for j in 0..3 {
                    let f = self.freqs[j] * self.dv[j][c] * if c == 0 { 1.0 } else { 1.0035 };
                    let b = self.bv[j];
                    let tone = self.osc[j][c][0].next(f, cx.isr)
                        + self.osc[j][c][1].next(f * 2.003, cx.isr) * 0.25 * b[0]
                        + self.osc[j][c][2].next(f * 3.011, cx.isr) * 0.1 * b[1]
                        + self.osc[j][c][3].next(f * 4.18, cx.isr) * 0.04 * b[2];
                    sig += tone * w[j] + self.air[j][c].next(pink[j][c].next(cx.rng)) * 2.0 * self.rv[j];
                }
                let sig = self.hp[c][0].next(sig * 0.17);
                let sig = self.hp[c][1].next(sig);
                *o = self.lp[c].next(sig) * e;
            }
            l[i] += out[0];
            r[i] += out[1];
            step!(self);
        }
    }
}

// ---- the pools ----------------------------------------------------------

fn slot<T>(list: &mut [T], hdr: fn(&T) -> &Hdr) -> &mut T {
    let mut best = 0;
    let mut age = u64::MAX;
    let mut free = false;
    for (i, v) in list.iter().enumerate() {
        let h = hdr(v);
        if !h.on {
            best = i;
            free = true;
            break;
        }
        if h.born < age {
            age = h.born;
            best = i;
        }
    }
    if !free {
        super::band::note_cut_short();
    }
    &mut list[best]
}

/// Every newer voice, and the generator they share.
pub struct Organic {
    pub rng: Xo,
    reed: Vec<Reed>,
    flute: Vec<Flute>,
    mallet: Vec<Mallet>,
    kora: Vec<Kora>,
    horn: Vec<HornO>,
    sigh: Vec<SighO>,
    vox: Vec<VoxO>,
    siren: Vec<SirenO>,
    drone: Vec<DroneO>,
}
impl Organic {
    pub fn new(sr: f32) -> Organic {
        // (A generator of its own, seeded here and not from the engine's:
        // making these pools draws nothing from the band's noise.)
        let mut rng = Xo::new(0x6e65_7874_6765_6e);
        Organic {
            reed: vec![Reed::default(); 6],
            flute: (0..6).map(|_| Flute::new(sr, &mut rng)).collect(),
            // (Eight: a bar rings for up to two and a half seconds.)
            mallet: vec![Mallet::default(); 8],
            kora: (0..8).map(|_| Kora::new(sr, &mut rng)).collect(),
            horn: (0..6).map(|_| HornO::new(sr, &mut rng)).collect(),
            sigh: vec![SighO::default(); 3],
            vox: vec![VoxO::default(); 4],
            siren: vec![SirenO::default(); 2],
            drone: vec![DroneO::default(); 2],
            rng,
        }
    }
    /// A note of the lead, on instrument `kind` (1 to 4).
    #[allow(clippy::too_many_arguments)]
    pub fn lead(&mut self, kind: usize, p: &NoteArgs, mellow: f32, d: &Dials, born: u64, wait: usize, sr: f32, lowest: f32) {
        let mut cx = Cx { sr, isr: 1.0 / sr, lowest, rng: &mut self.rng };
        match kind {
            1 => slot(&mut self.reed, |v| &v.h).start(p, mellow, d, born, wait, &mut cx),
            2 => slot(&mut self.flute, |v| &v.h).start(p, mellow, d, born, wait, &mut cx),
            3 => slot(&mut self.mallet, |v| &v.h).start(p, mellow, d, born, wait, &mut cx),
            _ => slot(&mut self.kora, |v| &v.h).start(p, mellow, d, born, wait, &mut cx),
        }
    }
    /// Whether a voice of the band has a newer one, and the dial that asks
    /// for it.
    pub fn has(v: u8, d: &Dials) -> f32 {
        match v {
            voice::HORN | voice::SIGH | voice::VOX | voice::SIREN | voice::DRONE => d.vox,
            _ => 0.0,
        }
    }
    /// A note of a newer voice, played as hard as `vel`.
    #[allow(clippy::too_many_arguments)]
    pub fn note(&mut self, v: u8, p: &NoteArgs, vel: f32, d: &Dials, born: u64, wait: usize, sr: f32, lowest: f32) {
        let mut cx = Cx { sr, isr: 1.0 / sr, lowest, rng: &mut self.rng };
        match v {
            voice::HORN => slot(&mut self.horn, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::SIGH => slot(&mut self.sigh, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::VOX => slot(&mut self.vox, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::SIREN => slot(&mut self.siren, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::DRONE => slot(&mut self.drone, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            _ => {}
        }
    }
    pub fn render(&mut self, bus: &mut [[[f32; SUB]; 2]], live: &mut [bool], sr: f32, lowest: f32) {
        let mut cx = Cx { sr, isr: 1.0 / sr, lowest, rng: &mut self.rng };
        macro_rules! run {
            ($list:expr, $strip:expr) => {
                for v in $list.iter_mut() {
                    if v.h.on {
                        let (l, r) = bus[$strip].split_at_mut(1);
                        v.render(&mut l[0], &mut r[0], &mut cx);
                        live[$strip] = true;
                    }
                }
            };
        }
        run!(self.reed, 9);
        run!(self.flute, 9);
        run!(self.mallet, 9);
        run!(self.kora, 9);
        run!(self.vox, 9);
        run!(self.sigh, 11);
        run!(self.siren, 12);
        run!(self.horn, 13);
        run!(self.drone, 14);
    }
    pub fn panic(&mut self) {
        macro_rules! off {
            ($($l:expr),*) => { $(for v in $l.iter_mut() { v.h.on = false; })* };
        }
        off!(self.reed, self.flute, self.mallet, self.kora, self.horn, self.sigh, self.vox, self.siren, self.drone);
    }
}
