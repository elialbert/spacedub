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
    /// `x_lead_synth`: 0 for the lead above; then by sixths a saw lead, a
    /// square, an FM brass, and the three rough ones: a hard-synced saw,
    /// a folded sine, a ring-modulated square through a low sample rate.
    /// Over `lead` when up.
    pub synth: f32,
    /// `x_lead_rough`: a synth lead driven harder and made wider.
    pub rough: f32,
    /// `x_lead_weird`: over `synth` when up; by sixths the chaos horn,
    /// the bowed metal, the throat, the subharmonium, the eski zap and
    /// the swarm.
    pub weird: f32,
    /// `x_lead_style`: from an eighth up the rough three have no vibrato.
    pub style: f32,
    /// The band's trim as an amplitude (`band_trim`).
    pub trim: f32,
}
impl Default for Dials {
    fn default() -> Dials {
        Dials { warm: 0.0, lead: 0.0, synth: 0.0, rough: 0.0, weird: 0.0, style: 0.0, trim: 0.398_107_17 }
    }
}
impl Dials {
    /// Which lead instrument: 0 the melodica, 1 to 4 the newer four, 5 to
    /// 10 the synth leads.
    pub fn lead_kind(&self) -> usize {
        if self.weird > 0.0 {
            10 + ((self.weird * 6.0).ceil() as usize).clamp(1, 6)
        } else if self.synth > 0.0 {
            4 + ((self.synth * 6.0).ceil() as usize).clamp(1, 6)
        } else if self.lead <= 0.0 {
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
pub const LEAD_LEVEL: [f32; 16] = [0.209, 0.115, 0.204, 0.31, 0.3, 0.15, 0.135, 0.09, 0.12, 0.1, 0.1, 0.078, 0.2, 0.115, 0.1, 0.2];
/// And over A4 each is brought up, by so many times an octave (`leadUp`):
/// the melodica's three oscillators stay loud as they go up, and these,
/// which are nearer a plain tone, did not.
pub const LEAD_UP: [f32; 16] = [1.0, 0.55, 0.5, 0.45, 0.3, 0.55, 0.4, 0.75, 0.8, 0.6, 0.5, 0.5, 1.6, 0.5, 0.5, 0.5];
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

// ---- the newer keys (`x_organic_keys`) -------------------------------------

/// The newer keys' levels, set by measurement against the old ones: the
/// piano, the stab's saws, its tines, the skank's pulses, its strings,
/// the organ, the pad, the supersaw. The same numbers as band.scd's
/// (`keysLevel`).
pub const KEYS_LEVEL: [f32; 8] = [1.33, 1.2, 1.26, 0.75, 0.178, 0.9, 1.0, 0.8];
const TAU: f32 = std::f32::consts::TAU;

/// The piano (`sdPianoO`): two strings a note, two partials over them a
/// little sharp, a note that dies in two stages and sooner the higher it
/// is, the four notes not quite together, a felt hammer and a soundboard.
#[derive(Clone, Default)]
pub struct PianoO {
    pub(crate) h: Hdr,
    late: [u64; 4],
    bite: [Env; 4],
    env: [[Env; 2]; 4],
    car: [[Sine; 2]; 4],
    modu: [[Sine; 2]; 4],
    top: [[Sine; 2]; 4],
    top_env: [[Env; 2]; 4],
    freqs: [f32; 4],
    pink: Option<[Pink; 2]>,
    ham_bp: [Biquad; 2],
    ham: [Env; 2],
    board: [[Biquad; 2]; 2],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    depth: f32,
    vel: f32,
    amp: f32,
}
impl PianoO {
    pub(crate) fn start(&mut self, p: &NoteArgs, vel: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let dec = arg(p[np::DECAY], 0.4).max(0.08);
        let dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.45;
        let spread = cx.rng.range(0.0004, 0.002);
        let def = [220.0, 261.6, 329.6, 392.0];
        self.h.start(born, wait, 0.02 + dec * 1.6, cx.sr);
        for j in 0..4 {
            let f = arg(p[np::F0 + j], def[j]);
            let dj = dec * (261.6 / f.max(130.0)).powf(0.42);
            self.freqs[j] = f;
            self.late[j] = (j as f32 * spread * cx.sr) as u64;
            self.bite[j] = Env::perc(0.001, 0.07, 1.0, -4.0);
            self.env[j] = [Env::perc(0.002, dj * 0.35, 1.0, -4.0), Env::perc(0.004, dj * 1.15, 1.0, -2.5)];
            self.car[j] = [Sine::new(cx.rng.range(0.0, TAU)), Sine::new(cx.rng.range(0.0, TAU))];
            self.modu[j] = [Sine::new(0.0); 2];
            self.top[j] = [Sine::new(cx.rng.range(0.0, TAU)), Sine::new(cx.rng.range(0.0, TAU))];
            self.top_env[j] = [Env::perc(0.001, dj * 0.6, 1.0, -4.0), Env::perc(0.001, dj * 0.4, 1.0, -4.0)];
        }
        if self.pink.is_none() {
            self.pink = Some([Pink::new(cx.rng), Pink::new(cx.rng)]);
        }
        self.ham_bp = [Biquad::new(bpf(380.0, 0.5, cx.sr)), Biquad::new(bpf(1750.0, 0.6, cx.sr))];
        self.ham = [Env::perc(0.0005, 0.011, 1.0, -4.0), Env::perc(0.0004, 0.006, 1.0, -4.0)];
        self.board = [[Biquad::new(bpf(290.0, 0.6, cx.sr)), Biquad::new(bpf(860.0, 0.6, cx.sr))]; 2];
        self.hp = [[Biquad::new(hpf(180.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(clipf(9000.0 * dark, 1500.0, 12000.0), cx.sr)); 2];
        self.cr = [Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr).warm(d.warm, cx.sr); 2];
        self.depth = (1.2 + 2.2 * clipf(arg(p[np::BRIGHT], 0.5), 0.0, 1.0)) * vel * dark;
        self.vel = vel;
        self.amp = arg(p[np::AMP], 1.0) * KEYS_LEVEL[0];
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let pink = self.pink.as_mut().unwrap();
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let (mut sl, mut sr_) = (0.0, 0.0);
            for j in 0..4 {
                if self.h.k < self.late[j] {
                    continue;
                }
                let f = self.freqs[j];
                let idx = self.bite[j].next(cx.sr) * self.depth + 0.25;
                let env = self.env[j][0].next(cx.sr) * 0.55 + self.env[j][1].next(cx.sr) * 0.45;
                let mut x = 0.0;
                for (c, ratio) in [1.0, 1.0011 + 0.0005 * (j % 2) as f32].iter().enumerate() {
                    let fr = f * ratio;
                    x += self.car[j][c].next_pm(fr, self.modu[j][c].next(fr, cx.isr) * idx, cx.isr);
                }
                let top = self.top[j][0].next(f * 2.004, cx.isr) * 0.3 * self.top_env[j][0].next(cx.sr) + self.top[j][1].next(f * 3.012, cx.isr) * 0.12 * self.top_env[j][1].next(cx.sr);
                let x = x * 0.5 * env + top * self.vel;
                let (pl, pr) = pan2((j as f32 - 1.5) * 0.28);
                sl += x * pl;
                sr_ += x * pr;
            }
            let mut hammer = 0.0;
            if !self.ham[0].done {
                hammer = (self.ham_bp[0].next(pink[0].next(cx.rng)) * self.ham[0].next(cx.sr) * 0.32 + self.ham_bp[1].next(pink[1].next(cx.rng)) * self.ham[1].next(cx.sr) * 0.16) * self.vel;
            }
            let tick = self.cr[0].will_tick();
            let mut o = [sl * 0.16 + hammer, sr_ * 0.16 + hammer];
            for (c, x) in o.iter_mut().enumerate() {
                let y = *x + (self.board[c][0].next(*x) + self.board[c][1].next(*x)) * 0.25;
                let y = self.hp[c][0].next(y);
                let y = self.hp[c][1].next(y);
                let y = self.lp[c].next(y) * self.amp;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0];
            r[i] += o[1];
            step!(self);
        }
    }
}

/// The stab (`sdStabO`). As a synthesizer: saws that do not start
/// together, each note a few cents off, the notes a little apart, driven
/// ahead of the filter. As an electric piano: a pickup that clips to one
/// side, a thump, a ping, a tremolo from side to side. The metal chord is
/// the old stab's.
#[derive(Clone, Default)]
pub struct StabO {
    pub(crate) h: Hdr,
    env: Env,
    fenv: Env,
    saw: [[Saw; 3]; 4],
    late: [[u64; 3]; 4],
    fj: [f32; 4],
    rl: [Biquad; 2],
    wob: Sine,
    wv: f32,
    trem: Sine,
    tv: f32,
    car: [Sine; 4],
    modu: [Sine; 4],
    body: [Sine; 4],
    ping: [Sine; 4],
    mod_env: Env,
    body_env: Env,
    ping_env: Env,
    leak: [LeakDc; 2],
    pink: Option<Pink>,
    thump_bp: Biquad,
    thump: Env,
    tlp: [Biquad; 2],
    hp: [[Biquad; 2]; 2],
    cr: [Crunch; 2],
    freqs: [f32; 4],
    amp: f32,
    dark: f32,
    organic: f32,
    vel: f32,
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
impl StabO {
    pub(crate) fn start(&mut self, p: &NoteArgs, vel: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let organic = arg(p[np::ORGANIC], 0.0);
        let decay = arg(p[np::DECAY], 0.22).max(0.001);
        let cutoff = arg(p[np::CUTOFF], 1300.0);
        let crunch = arg(p[np::CRUNCH], 0.0);
        let spread = cx.rng.range(0.0005, 0.0015);
        let def = [220.0, 261.6, 329.6, 392.0];
        for j in 0..4 {
            self.freqs[j] = arg(p[np::F0 + j], def[j]);
            self.fj[j] = self.freqs[j] * (1.0 + cx.rng.range(-0.0025, 0.0025));
            for c in 0..3 {
                self.saw[j][c] = Saw::default();
                self.late[j][c] = ((j as f32 * spread + cx.rng.f() / self.fj[j]).min(0.02) * cx.sr) as u64;
            }
            self.car[j] = Sine::new(0.0);
            self.modu[j] = Sine::new(0.0);
            self.body[j] = Sine::new(0.0);
            self.ping[j] = Sine::new(0.0);
        }
        self.dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.55;
        self.h.start(born, wait, 0.03 + decay * (1.0 + organic), cx.sr);
        self.env = Env::perc(0.004, decay * (1.0 + organic), 1.0, -4.0);
        self.fenv = Env::new(&[cutoff * 3.5, cutoff, cutoff * 0.6], &[0.05, decay], &[Curve::Exp]);
        self.rl = [Biquad::default(); 2];
        self.wob = Sine::new(cx.rng.range(0.0, TAU));
        self.wv = 1.0;
        self.trem = Sine::new(0.0);
        self.tv = 0.0;
        self.mod_env = Env::perc(0.001, 0.05, 1.0, -4.0);
        self.body_env = Env::perc(0.001, 0.3, 1.0, -4.0);
        self.ping_env = Env::perc(0.0005, 0.018, 1.0, -4.0);
        self.leak = [LeakDc::new(0.9995, cx.sr); 2];
        if self.pink.is_none() {
            self.pink = Some(Pink::new(cx.rng));
        }
        self.thump_bp = Biquad::new(bpf(450.0, 0.5, cx.sr));
        self.thump = Env::perc(0.0005, 0.008, 1.0, -4.0);
        self.tlp = [Biquad::new(lpf(clipf(2400.0 * self.dark, 200.0, 12000.0), cx.sr)); 2];
        self.hp = [[Biquad::new(hpf(150.0, cx.sr)); 2]; 2];
        self.cr = [Crunch::new(crunch, 3200.0, cx.sr).warm(d.warm, cx.sr); 2];
        self.amp = arg(p[np::AMP], 1.0);
        self.organic = organic;
        self.vel = vel;
        self.fm = clipf(arg(p[np::FM], 0.0), 0.0, 1.0);
        if self.fm > 0.0 {
            self.fm_ratio = arg(p[np::FM_RATIO], 2.0);
            self.fm_car = [[Sine::new(0.0); 2]; 4];
            self.fm_mod = [Sine::new(0.0); 4];
            self.fm_idx = Env::perc(0.001, 0.09, 1.0, -5.0);
            self.fm_snap = Env::perc(0.001, (decay * 0.7).max(0.06), 1.0, -5.0);
            self.fm_bp = Biquad::new(bpf(clipf(cutoff * 1.4, 200.0, 9000.0), 0.45, cx.sr));
            self.fm_breath = Env::perc(0.002, 0.055, 1.0, -4.0);
            self.fm_hp = [Biquad::new(hpf(150.0, cx.sr)); 2];
        }
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let detune = 0.006;
        let g = 1.0 + 1.5 * self.vel;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let fenv = self.fenv.next(cx.sr) * self.dark;
            if self.h.k % SUB as u64 == 0 {
                let c = rlpf(clipf(fenv, 100.0, 12000.0), 0.35, cx.sr);
                self.rl[0].target(c);
                self.rl[1].target(c);
                self.wv = 1.0 + self.wob.next(0.7, 1.0 / kr) * 0.0012;
                self.tv = self.trem.next(2.8, 1.0 / kr) * 0.22;
            }
            let (mut sl, mut sr_) = (0.0, 0.0);
            if self.organic < 1.0 {
                let (mut a, mut b) = (0.0, 0.0);
                for j in 0..4 {
                    let f = self.fj[j];
                    let mut s3 = [0.0f32; 3];
                    for (c, ratio) in [1.0 - detune, 1.0 + detune, 1.0].iter().enumerate() {
                        if self.h.k >= self.late[j][c] {
                            s3[c] = self.saw[j][c].next(f * ratio, cx.isr);
                        }
                    }
                    a += s3[0] + s3[2] * 0.5;
                    b += s3[1] + s3[2] * 0.5;
                }
                sl = self.rl[0].next((a * 0.18 * 1.35).tanh() / 1.35) * KEYS_LEVEL[1];
                sr_ = self.rl[1].next((b * 0.18 * 1.35).tanh() / 1.35) * KEYS_LEVEL[1];
            }
            if self.organic > 0.0 {
                let me = self.mod_env.next(cx.sr) * 1.2;
                let be = self.body_env.next(cx.sr) * 0.35;
                let pe = self.ping_env.next(cx.sr) * 0.16 * self.vel;
                let (mut tl, mut tr) = (0.0, 0.0);
                for j in 0..4 {
                    let f = self.freqs[j] * self.wv;
                    let pm = self.modu[j].next(f * 7.01, cx.isr) * me + self.body[j].next(f * 2.0, cx.isr) * be;
                    let x = self.car[j].next_pm(f, pm, cx.isr) + self.ping[j].next((self.freqs[j] * 13.8).min(cx.sr * 0.4), cx.isr) * pe;
                    let (pl, pr) = pan2((j as f32 - 1.5) * 0.3);
                    tl += x * pl;
                    tr += x * pr;
                }
                let thump = if self.thump.done { 0.0 } else { self.thump_bp.next(self.pink.as_mut().unwrap().next(cx.rng)) * self.thump.next(cx.sr) * 0.06 * self.vel };
                let mut t = [tl * 0.22, tr * 0.22];
                for (c, x) in t.iter_mut().enumerate() {
                    let y = *x * g;
                    let y = self.leak[c].next((y + 0.24 * y * y).tanh()) / g + thump;
                    *x = self.tlp[c].next(y) * (1.0 + if c == 0 { self.tv } else { -self.tv }) * KEYS_LEVEL[2];
                }
                sl += (t[0] - sl) * self.organic;
                sr_ += (t[1] - sr_) * self.organic;
            }
            if self.fm > 0.0 {
                let idx = self.fm * 3.2 * self.fm_idx.next(cx.sr);
                let (mut ml, mut mr) = (0.0, 0.0);
                for j in 0..4 {
                    let f = self.freqs[j];
                    let pm = self.fm_mod[j].next(f * self.fm_ratio, cx.isr) * idx;
                    ml += self.fm_car[j][0].next_pm(f * 0.996, pm, cx.isr);
                    mr += self.fm_car[j][1].next_pm(f * 1.004, pm, cx.isr);
                }
                let snap = self.fm_snap.next(cx.sr) * 0.2;
                let breath = self.fm_bp.next(cx.rng.bi()) * self.fm_breath.next(cx.sr) * 0.28;
                sl += ((self.fm_hp[0].next(ml) * snap + breath) - sl) * self.fm * 0.85;
                sr_ += ((self.fm_hp[1].next(mr) * snap + breath) - sr_) * self.fm * 0.85;
            }
            let e = self.env.next(cx.sr) * self.amp;
            let tick = self.cr[0].will_tick();
            let mut o = [sl, sr_];
            for (c, x) in o.iter_mut().enumerate() {
                let y = self.hp[c][0].next(*x);
                let y = self.hp[c][1].next(y) * e;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0];
            r[i] += o[1];
            step!(self);
        }
    }
}

/// The skank (`sdSkankO`). As strings: strummed up or down at another
/// pace and damping every chop, plucked by a triangle and a little noise,
/// through a hollow body, the strings a little apart. As a synthesizer:
/// pulses that do not start together under a filter that snaps shut.
#[derive(Clone)]
pub struct SkankO {
    pub(crate) h: Hdr,
    env: Env,
    pul: [Pulse; 4],
    tri: [Lfo; 4],
    late: [u64; 4],
    snap: Line,
    slp: [Biquad; 2],
    pluck: [Pluck; 4],
    pink: [Pink; 4],
    exc_lp: [Biquad; 4],
    ph: [f64; 4],
    at: [u64; 4],
    pos: f32,
    body: [[Biquad; 3]; 2],
    g: [(f32, f32); 4],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    freqs: [f32; 4],
    amp: f32,
    organic: f32,
    vel: f32,
    pan: (f32, f32),
    fm: f32,
    fm_ratio: f32,
    fm_car: [Sine; 4],
    fm_mod: [Sine; 4],
    fm_idx: Env,
}
impl SkankO {
    pub(crate) fn new(sr: f32, rng: &mut Xo) -> SkankO {
        SkankO {
            h: Hdr::default(),
            env: Env::default(),
            pul: [Pulse::default(); 4],
            tri: [Lfo::default(); 4],
            late: [0; 4],
            snap: Line::default(),
            slp: [Biquad::default(); 2],
            pluck: [Pluck::new(0.05, sr), Pluck::new(0.05, sr), Pluck::new(0.05, sr), Pluck::new(0.05, sr)],
            pink: [Pink::new(rng), Pink::new(rng), Pink::new(rng), Pink::new(rng)],
            exc_lp: [Biquad::default(); 4],
            ph: [0.0; 4],
            at: [0; 4],
            pos: 0.2,
            body: [[Biquad::default(); 3]; 2],
            g: [(0.7, 0.7); 4],
            hp: [[Biquad::default(); 2]; 2],
            lp: [Biquad::default(); 2],
            cr: [Crunch::default(); 2],
            freqs: [220.0; 4],
            amp: 0.0,
            organic: 0.0,
            vel: 0.85,
            pan: (0.7, 0.7),
            fm: 0.0,
            fm_ratio: 2.0,
            fm_car: [Sine::default(); 4],
            fm_mod: [Sine::default(); 4],
            fm_idx: Env::default(),
        }
    }
    pub(crate) fn start(&mut self, p: &NoteArgs, vel: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let organic = arg(p[np::ORGANIC], 0.0);
        let decay = 0.06;
        let sus = 0.025 + organic * 0.04;
        let dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.5;
        let pan = arg(p[np::PAN], -0.25);
        self.h.start(born, wait, 0.03 + organic * 0.04 + decay, cx.sr);
        self.env = Env::linen(0.002, sus, decay, 1.0, Curve::Num(-4.0));
        let up = cx.rng.f() < 0.5;
        let gap = cx.rng.range(0.0035, 0.0085);
        let coef = cx.rng.range(0.36, 0.54);
        self.pos = cx.rng.range(0.12, 0.3);
        let def = [220.0, 261.6, 329.6, 392.0];
        for j in 0..4 {
            let f = arg(p[np::F0 + j], def[j]);
            self.freqs[j] = f;
            self.pul[j] = Pulse::default();
            self.tri[j] = Lfo::default();
            self.late[j] = ((cx.rng.f() / f).min(0.02) * cx.sr) as u64;
            self.pluck[j].trigger(1.0 / f.max(21.0), 0.35, coef, cx.sr);
            self.pluck[j].hold();
            self.exc_lp[j] = Biquad::new(lpf(5000.0, cx.sr));
            self.ph[j] = 0.0;
            self.at[j] = ((if up { 3 - j } else { j }) as f32 * gap * cx.sr) as u64;
            self.g[j] = pan2(clipf(pan + (j as f32 - 1.5) * 0.12, -1.0, 1.0));
        }
        self.snap = Line::exp(3800.0, 1600.0, 0.035, cx.sr / SUB as f32);
        self.slp = [Biquad::new(lpf(3800.0, cx.sr)); 2];
        self.body = [[Biquad::new(bpf(260.0, 0.5, cx.sr)), Biquad::new(bpf(580.0, 0.5, cx.sr)), Biquad::new(bpf(1800.0, 0.7, cx.sr))]; 2];
        self.hp = [[Biquad::new(hpf(300.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(clipf(2600.0 * dark, 200.0, 12000.0), cx.sr)); 2];
        self.cr = [Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr).warm(d.warm, cx.sr); 2];
        self.amp = arg(p[np::AMP], 1.0);
        self.organic = organic;
        self.vel = vel;
        self.pan = pan2(pan);
        self.fm = clipf(arg(p[np::FM], 0.0), 0.0, 1.0);
        if self.fm > 0.0 {
            self.fm_ratio = arg(p[np::FM_RATIO], 2.0);
            self.fm_car = [Sine::new(0.0); 4];
            self.fm_mod = [Sine::new(0.0); 4];
            self.fm_idx = Env::perc(0.001, 0.04, 1.0, -5.0);
        }
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let thumb = 0.1 + 0.3 * self.vel;
        let duty = self.pos as f64;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 && self.organic < 1.0 {
                let c = lpf(self.snap.next(), cx.sr);
                self.slp[0].target(c);
                self.slp[1].target(c);
            }
            let (mut sl, mut sr_) = (0.0, 0.0);
            if self.organic < 1.0 {
                for j in 0..4 {
                    if self.h.k >= self.late[j] {
                        let f = self.freqs[j];
                        let x = self.pul[j].next(f, 0.28, cx.isr) + Lfo::tri(self.tri[j].step(f * 2.0, cx.isr)) * 0.4;
                        sl += x * self.g[j].0;
                        sr_ += x * self.g[j].1;
                    }
                }
                sl = self.slp[0].next(sl * 0.17) * KEYS_LEVEL[3];
                sr_ = self.slp[1].next(sr_ * 0.17) * KEYS_LEVEL[3];
            }
            if self.organic > 0.0 {
                let (mut pl, mut pr) = (0.0, 0.0);
                for j in 0..4 {
                    if self.h.k == self.at[j] {
                        self.pluck[j].pluck();
                    }
                    let ph = self.ph[j];
                    let z = if ph < duty { ph * 2.0 / duty } else { (1.0 - ph) * 2.0 / (1.0 - duty) };
                    self.ph[j] = (ph + (self.freqs[j] * cx.isr) as f64).fract();
                    let x = (z - 1.0) as f32 * 0.5 + self.exc_lp[j].next(self.pink[j].next(cx.rng)) * thumb;
                    let s = self.pluck[j].next(x);
                    pl += s * self.g[j].0;
                    pr += s * self.g[j].1;
                }
                let mut t = [pl * 0.5, pr * 0.5];
                for (c, x) in t.iter_mut().enumerate() {
                    *x = (*x + self.body[c][0].next(*x) * 0.5 + self.body[c][1].next(*x) * 0.4 + self.body[c][2].next(*x) * 0.2) * KEYS_LEVEL[4];
                }
                sl += (t[0] - sl) * self.organic;
                sr_ += (t[1] - sr_) * self.organic;
            }
            if self.fm > 0.0 {
                let idx = self.fm * 2.4 * self.fm_idx.next(cx.sr);
                let mut m = 0.0;
                for j in 0..4 {
                    let f = self.freqs[j];
                    let pm = self.fm_mod[j].next(f * self.fm_ratio, cx.isr) * idx;
                    m += self.fm_car[j].next_pm(f, pm, cx.isr);
                }
                sl += (m * 0.12 * self.pan.0 - sl) * self.fm * 0.4;
                sr_ += (m * 0.12 * self.pan.1 - sr_) * self.fm * 0.4;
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

/// The organ, for the bubble (`sdOrganO`): the old drawbars from wheels
/// that turn where they happen to be, the third harmonic struck, a click
/// of two bands, and the upper drawbars through a rotating horn.
#[derive(Clone, Default)]
pub struct OrganO {
    pub(crate) h: Hdr,
    env: Env,
    osc: [[Sine; 5]; 3],
    third: [Sine; 3],
    perc: Env,
    rot: Sine,
    vibs: Sine,
    rv: f32,
    vv: f32,
    pink: Option<Pink>,
    click_bp: Biquad,
    click_hp: Biquad,
    click: Env,
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    freqs: [f32; 3],
    amp: f32,
    upper: f32,
    vel: f32,
    side: (f32, f32),
}
impl OrganO {
    pub(crate) fn start(&mut self, p: &NoteArgs, vel: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let dur = arg(p[np::DUR], 0.08).max(0.02);
        let attack = arg(p[np::ATTACK], 0.004).max(0.001);
        let rel = arg(p[np::REL], 0.035).max(0.005);
        self.h.start(born, wait, attack + dur + rel, cx.sr);
        self.env = Env::linen(attack, dur, rel, 1.0, Curve::Sine);
        let def = [220.0, 261.6, 329.6];
        for j in 0..3 {
            self.freqs[j] = arg(p[np::F0 + j], def[j]);
            for k in 0..5 {
                self.osc[j][k] = Sine::new(cx.rng.range(0.0, TAU));
            }
            self.third[j] = Sine::new(cx.rng.range(0.0, TAU));
        }
        self.perc = Env::perc(0.001, 0.035, 1.0, -5.0);
        self.rot = Sine::new(0.0);
        self.vibs = Sine::new(std::f32::consts::FRAC_PI_2);
        self.rv = 0.0;
        self.vv = 1.0;
        if self.pink.is_none() {
            self.pink = Some(Pink::new(cx.rng));
        }
        self.click_bp = Biquad::new(bpf(850.0, 0.6, cx.sr));
        self.click_hp = Biquad::new(hpf(2600.0, cx.sr));
        self.click = Env::perc(0.0005, 0.003, 1.0, -4.0);
        self.hp = [[Biquad::new(hpf(260.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(3200.0 * (1.0 - arg(p[np::DEEP], 0.0) * 0.5), cx.sr)); 2];
        self.cr = [Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr).warm(d.warm, cx.sr); 2];
        self.amp = arg(p[np::AMP], 1.0) * KEYS_LEVEL[5];
        self.upper = 1.0 - arg(p[np::ORGANIC], 0.0) * 0.85;
        self.vel = vel;
        self.side = bal2(arg(p[np::PAN], 0.3));
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let m = [1.0, 2.0, 3.0, 4.0, 6.0];
        let a = [1.0, 0.55, 0.4 * self.upper, 0.2 * self.upper, 0.08 * self.upper];
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                self.rv = self.rot.next(5.8, 1.0 / kr);
                self.vv = 1.0 + self.vibs.next(5.8, 1.0 / kr) * 0.0015;
            }
            let (mut low, mut high, mut third) = (0.0, 0.0, 0.0);
            for j in 0..3 {
                let f = self.freqs[j];
                for k in 0..2 {
                    low += self.osc[j][k].next(f * m[k], cx.isr) * a[k];
                }
                for k in 2..5 {
                    high += self.osc[j][k].next(f * m[k] * self.vv, cx.isr) * a[k];
                }
                third += self.third[j].next(f * 3.0, cx.isr);
            }
            let mut mid = low;
            if !self.perc.done {
                mid += third * self.perc.next(cx.sr) * 0.35 * self.vel;
            }
            if !self.click.done {
                mid += (self.click_bp.next(self.pink.as_mut().unwrap().next(cx.rng)) + self.click_hp.next(cx.rng.bi()) * 0.4) * self.click.next(cx.sr) * 0.5 * self.vel;
            }
            let e = self.env.next(cx.sr) * self.amp;
            let tick = self.cr[0].will_tick();
            let mut o = [mid + high * (1.0 + 0.3 * self.rv), mid + high * (1.0 - 0.3 * self.rv)];
            for (c, x) in o.iter_mut().enumerate() {
                let y = self.hp[c][0].next(*x * 0.07);
                let y = self.hp[c][1].next(y);
                let y = self.lp[c].next(y) * e;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * self.side.0;
            r[i] += o[1] * self.side.1;
            step!(self);
        }
    }
}

/// The pad (`sdPadO`), which the old organ plays held: five harmonics a
/// note that each swell and fade on a clock of their own, a pair of each
/// across the two sides, a bed of air, and a low-pass that opens and
/// closes with the note.
#[derive(Clone, Default)]
pub struct PadO {
    pub(crate) h: Hdr,
    env: Env,
    open: Env,
    osc: [[[Sine; 5]; 2]; 3],
    breathe: [[LfNoise; 5]; 3],
    bv: [[f32; 5]; 3],
    pink: Option<[[Pink; 2]; 3]>,
    air: [[Biquad; 2]; 3],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    freqs: [f32; 3],
    amp: f32,
    upper: f32,
    dark: f32,
    side: (f32, f32),
}
const PAD_HZ: [f32; 5] = [0.11, 0.15, 0.19, 0.23, 0.27];
const PAD_DEPTH: [f32; 5] = [0.25, 0.6, 0.8, 0.8, 0.8];
impl PadO {
    pub(crate) fn start(&mut self, p: &NoteArgs, _vel: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let dur = arg(p[np::DUR], 0.08).max(0.02);
        let attack = arg(p[np::ATTACK], 0.004).max(0.001);
        let rel = arg(p[np::REL], 0.035).max(0.005);
        self.h.start(born, wait, attack + dur + rel, cx.sr);
        self.env = Env::linen(attack, dur, rel, 1.0, Curve::Sine);
        self.open = Env::new(&[900.0, 2600.0, 2600.0, 1100.0], &[attack, dur, rel], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-2.0)]);
        if self.pink.is_none() {
            self.pink = Some(std::array::from_fn(|_| [Pink::new(cx.rng), Pink::new(cx.rng)]));
        }
        let def = [220.0, 261.6, 329.6];
        for j in 0..3 {
            self.freqs[j] = arg(p[np::F0 + j], def[j]);
            for k in 0..5 {
                for c in 0..2 {
                    self.osc[j][c][k] = Sine::new(cx.rng.range(0.0, TAU));
                }
                self.breathe[j][k] = LfNoise::new(cx.rng);
                self.bv[j][k] = 1.0;
            }
            self.air[j] = [Biquad::new(bpf(clipf(self.freqs[j] * 2.0, 300.0, 6000.0), 0.25, cx.sr)); 2];
        }
        self.dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.5;
        self.hp = [[Biquad::new(hpf(260.0, cx.sr)); 2]; 2];
        self.lp = [Biquad::new(lpf(900.0 * self.dark, cx.sr)); 2];
        self.cr = [Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr).warm(d.warm, cx.sr); 2];
        self.amp = arg(p[np::AMP], 1.0) * KEYS_LEVEL[6];
        self.upper = 1.0 - arg(p[np::ORGANIC], 0.0) * 0.6;
        self.side = bal2(arg(p[np::PAN], 0.3));
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let w = [1.0, 0.5, 0.34 * self.upper, 0.2 * self.upper, 0.12 * self.upper];
        let pink = self.pink.as_mut().unwrap();
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                for j in 0..3 {
                    for k in 0..5 {
                        self.bv[j][k] = 1.0 + self.breathe[j][k].step2(PAD_HZ[k], kr, cx.rng) * PAD_DEPTH[k];
                    }
                }
                let c = lpf(clipf(self.open.next(kr) * self.dark, 300.0, 8000.0), cx.sr);
                self.lp[0].target(c);
                self.lp[1].target(c);
            }
            let e = self.env.next(cx.sr) * self.amp;
            let tick = self.cr[0].will_tick();
            let mut o = [0.0f32; 2];
            for (c, x) in o.iter_mut().enumerate() {
                let mut sig = 0.0;
                for j in 0..3 {
                    let f = self.freqs[j] * if c == 0 { 0.9975 } else { 1.0025 };
                    for k in 0..5 {
                        sig += self.osc[j][c][k].next(f * (k + 1) as f32, cx.isr) * w[k] * self.bv[j][k];
                    }
                    sig += self.air[j][c].next(pink[j][c].next(cx.rng)) * 0.06;
                }
                let y = self.hp[c][0].next(sig * 0.07);
                let y = self.hp[c][1].next(y);
                let y = self.lp[c].next(y) * e;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * self.side.0;
            r[i] += o[1] * self.side.1;
            step!(self);
        }
    }
}

/// The supersaw (`sdSuperO`): the old one, each saw held back by another
/// part of its period every note, each note drifting a little while a pad
/// is held, and the sum driven ahead of the filter.
#[derive(Clone, Default)]
pub struct SuperO {
    pub(crate) h: Hdr,
    env: Env,
    fenv: Env,
    cut: Line,
    saw: [[Saw; 7]; 4],
    freq: [[f32; 7]; 4],
    late: [[u64; 7]; 4],
    sides: [(f32, f32); 7],
    drift: [LfNoise; 4],
    dv: [f32; 4],
    held: bool,
    rl: [Biquad; 2],
    hp: [[Biquad; 2]; 2],
    cr: [Crunch; 2],
    amp: f32,
    pluck: f32,
    dark: f32,
    pan: (f32, f32),
}
const SUPER_OFFS: [f32; 7] = [-1.0, -0.57, -0.18, 0.0, 0.18, 0.57, 1.0];
const SUPER_PANS: [f32; 7] = [-0.9, 0.6, -0.3, 0.0, 0.3, -0.6, 0.9];
const SUPER_LESS: [f32; 4] = [1.0, 0.86, 0.72, 0.93];
impl SuperO {
    pub(crate) fn start(&mut self, p: &NoteArgs, _vel: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let a = arg(p[np::S_ATTACK], 0.004).max(0.002);
        let hold = arg(p[np::DUR], 0.0).max(0.0);
        let r = arg(p[np::REL], 0.3).max(0.02);
        let detune = arg(p[np::DETUNE], 1.0);
        let def = [220.0, 261.6, 329.6, 392.0];
        for j in 0..4 {
            let f = arg(p[np::F0 + j], def[j]);
            self.drift[j] = LfNoise::new(cx.rng);
            self.dv[j] = 1.0;
            for k in 0..7 {
                let fk = f * (1.0 + SUPER_OFFS[k] * 0.0175 * detune * SUPER_LESS[j]);
                self.saw[j][k] = Saw::default();
                self.freq[j][k] = fk;
                self.late[j][k] = ((cx.rng.f() / fk).min(0.02) * cx.sr) as u64;
            }
        }
        for k in 0..7 {
            self.sides[k] = pan2(SUPER_PANS[k]);
        }
        self.held = hold > 0.5;
        self.dark = 1.0 - arg(p[np::DEEP], 0.0) * 0.5;
        self.h.start(born, wait, a + hold + r, cx.sr);
        self.env = Env::new(&[0.0, 1.0, 1.0, 0.0], &[a, hold, r], &[Curve::Sine, Curve::Lin, Curve::Num(-3.0)]);
        self.fenv = Env::perc(0.002, clipf(r * 0.5, 0.04, 0.4), 1.0, -4.0);
        self.cut = Line::exp(arg(p[np::CUTOFF], 2400.0).max(100.0), arg(p[np::CUT_TO], 2400.0).max(100.0), a + hold, cx.sr / SUB as f32);
        self.pluck = clipf(arg(p[np::S_PLUCK], 0.0), 0.0, 1.0);
        self.rl = [Biquad::default(); 2];
        self.hp = [[Biquad::new(hpf(180.0, cx.sr)); 2]; 2];
        self.cr = [Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr).warm(d.warm, cx.sr); 2];
        self.amp = arg(p[np::AMP], 1.0) * 0.1 * KEYS_LEVEL[7];
        self.pan = pan2(arg(p[np::PAN], 0.0));
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let fe = self.fenv.next(cx.sr);
            if self.h.k % SUB as u64 == 0 {
                let c = rlpf(clipf(self.cut.next() * (1.0 + self.pluck * 3.0 * fe) * self.dark, 150.0, 14000.0), 0.6, cx.sr);
                self.rl[0].target(c);
                self.rl[1].target(c);
                if self.held {
                    for j in 0..4 {
                        self.dv[j] = 1.0 + self.drift[j].step1(0.4, kr, cx.rng) * 0.0015;
                    }
                }
            }
            let (mut sl, mut sr_) = (0.0, 0.0);
            for j in 0..4 {
                for k in 0..7 {
                    if self.h.k >= self.late[j][k] {
                        let x = self.saw[j][k].next(self.freq[j][k] * self.dv[j], cx.isr);
                        sl += x * self.sides[k].0;
                        sr_ += x * self.sides[k].1;
                    }
                }
            }
            let e = self.env.next(cx.sr) * self.amp;
            let tick = self.cr[0].will_tick();
            let mut o = [sl, sr_];
            for (c, x) in o.iter_mut().enumerate() {
                let y = self.rl[c].next((*x * 0.13).tanh() / 0.13);
                let y = self.hp[c][0].next(y);
                let y = self.hp[c][1].next(y) * e;
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * self.pan.0;
            r[i] += o[1] * self.pan.1;
            step!(self);
        }
    }
}

// ---- the newer drums (`x_organic_drums`) -----------------------------------

/// The newer drums' levels, set by measurement against the old ones: the
/// snare, its wires, the hat, the clap, the hand drum, the shaker, the
/// crash. The same numbers as band.scd's (`drumLevel`).
pub const DRUM_LEVEL: [f32; 7] = [1.0, 1.0, 0.72, 1.0, 1.0, 1.41, 0.4];
const PI: f32 = std::f32::consts::PI;

/// The snare (`sdSnareO`): struck at another place every time, a body
/// that starts higher the harder it is hit, and wires that answer a
/// moment after the stick, a little wider than the drum.
#[derive(Clone, Default)]
pub struct SnareO {
    pub(crate) h: Hdr,
    hit: Env,
    rim: [Biquad; 4],
    rim_a: [f32; 4],
    body: Sine,
    body_f: Line,
    body_env: Env,
    wenv: Env,
    wbp: [Biquad; 2],
    whp: [Biquad; 2],
    buzz: Sine,
    buzz_env: Env,
    cr: [Crunch; 2],
    amp: f32,
    tone: f32,
    tune: f32,
}
impl SnareO {
    pub(crate) fn start(&mut self, p: &NoteArgs, vel: f32, _d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let deep = arg(p[np::DEEP], 0.0);
        let pt = clipf(arg(p[np::PITCH], 1.0), 0.5, 2.5);
        self.tune = (1.0 - deep * 0.3) * pt;
        let dk = (1.0 - deep * 0.45) * pt.sqrt();
        let hard = clipf((vel - 0.5) * 2.0, 0.0, 1.0);
        let pos = cx.rng.range(0.15, 0.45);
        let dec = arg(p[np::DECAY], 0.13) * (1.0 + deep * 0.6);
        self.h.start(born, wait, 0.46, cx.sr);
        self.hit = Env::perc(0.0003, 0.004, 1.0, -4.0);
        let f = [437.0, 911.0, 1733.0, 2690.0];
        let dd = [0.035, 0.028, 0.018, 0.01];
        let a = [0.5, 0.35, 0.25, 0.12];
        for j in 0..4 {
            self.rim[j] = Biquad::new(ringz(f[j] * self.tune * (1.0 + cx.rng.range(-0.015, 0.015)), dd[j], cx.sr));
            self.rim_a[j] = a[j] * (0.55 + 0.45 * ((j as f32 + 1.0) * PI * pos).sin().abs());
        }
        self.body = Sine::new(0.0);
        self.body_f = Line::exp(235.0 + 35.0 * hard, 178.0, 0.045, cx.sr);
        self.body_env = Env::perc(0.001, 0.09, 1.0, -4.0);
        // (Shortened on 2026-12-30, as in band.scd: as long as the old
        // snare's band of noise.)
        self.wenv = Env::new(&[0.0, 0.0, 1.0, 0.2, 0.0], &[0.0025, 0.004, dec * 0.25, dec * 0.6], &[Curve::Lin, Curve::Num(2.0), Curve::Num(-2.0), Curve::Num(-4.0)]);
        self.wbp = [Biquad::new(bpf(1900.0 * dk, 0.45, cx.sr)); 2];
        self.whp = [Biquad::new(hpf((5200.0 * dk).min(cx.sr * 0.45), cx.sr)); 2];
        self.buzz = Sine::new(0.0);
        self.buzz_env = Env::perc(0.0, 0.025, 1.0, -4.0);
        self.cr = [Crunch::new(arg(p[np::CRUNCH], 0.0), 3600.0, cx.sr); 2];
        self.amp = arg(p[np::AMP], 1.0) * DRUM_LEVEL[0];
        self.tone = arg(p[np::TONE], 0.0);
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let x = self.hit.next(cx.sr) * cx.rng.bi();
            let mut rim = 0.0;
            for j in 0..4 {
                rim += self.rim[j].next(x) * self.rim_a[j];
            }
            let rim = rim * 0.25 * (1.0 - self.tone * 0.6);
            let mut o = [rim, rim];
            if self.tone > 0.0 {
                let body = self.body.next(self.body_f.next() * self.tune, cx.isr) * self.body_env.next(cx.sr) * 0.5;
                let (n0, n1) = (cx.rng.bi(), cx.rng.bi() * 0.12);
                let buzz = 1.0 + self.buzz.next(180.0, cx.isr) * self.buzz_env.next(cx.sr) * 0.5;
                let we = self.wenv.next(cx.sr) * DRUM_LEVEL[1];
                for (c, y) in o.iter_mut().enumerate() {
                    let n = if c == 0 { n0 + n1 } else { n0 - n1 };
                    let wires = (self.wbp[c].next(n) * 1.2 + self.whp[c].next(n) * 0.35 * buzz) * we;
                    *y += (body + wires) * self.tone;
                }
            }
            let tick = self.cr[0].will_tick();
            l[i] += self.cr[0].next((o[0] * self.amp * 0.9).tanh());
            r[i] += self.cr[1].next_with((o[1] * self.amp * 0.9).tanh(), tick);
            step!(self);
        }
    }
}

/// The hat (`sdHatO`): the old one's squares, no longer starting
/// together, each hit a little longer or shorter and sharp or flat; three
/// pairs of sines under them for bronze; brighter the harder it is hit;
/// and on a ride the ping of its bell and the stick's tip.
#[derive(Clone, Default)]
pub struct HatO {
    pub(crate) h: Hdr,
    env: Env,
    sq: [Pulse; 6],
    f: [f32; 6],
    late: [u64; 6],
    car: [Sine; 3],
    modu: [Sine; 3],
    idx: Env,
    tn: f32,
    bp: Biquad,
    hp: Biquad,
    nhp: Biquad,
    shake: Biquad,
    lp: Biquad,
    bell: Sine,
    bell_f: f32,
    bell_env: Env,
    tip_bp: Biquad,
    tip: Env,
    ride: f32,
    crunch: Crunch,
    ap: [Fos; 4],
    k: [f64; 4],
    amp: f32,
    organic: f32,
    phaser: f32,
    pan: (f32, f32),
}
impl HatO {
    pub(crate) fn start(&mut self, p: &NoteArgs, vel: f32, _d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let organic = arg(p[np::ORGANIC], 0.0);
        let decay = (arg(p[np::DECAY], 0.035) * cx.rng.range(0.93, 1.07)).max(0.001);
        let att = 0.0008 + organic * 0.004;
        self.h.start(born, wait, att + decay, cx.sr);
        self.env = Env::perc(att, decay, 1.0, -6.0);
        let ring = clipf(arg(p[np::RING], 0.0), 0.0, 1.0);
        let tn = clipf(arg(p[np::H_TUNE], 1.0), 0.25, 4.0) * cx.rng.range(0.99, 1.01);
        let top = cx.sr * 0.45;
        let spread = [0.0f32, 0.11, -0.06, 0.17, 0.29, -0.09];
        for (j, f) in [205.3f32, 304.4, 369.6, 522.7, 540.0, 800.0].iter().enumerate() {
            self.f[j] = f * 2.1 * tn * (1.0 + ring * spread[j]);
            self.sq[j] = Pulse::default();
            self.late[j] = ((cx.rng.f() / self.f[j]).min(0.01) * cx.sr) as u64;
        }
        self.car = [Sine::new(0.0); 3];
        self.modu = [Sine::new(0.0); 3];
        self.idx = Env::perc(0.0, 0.02, 1.0, -4.0);
        self.tn = tn;
        let ts = tn.sqrt();
        self.bp = Biquad::new(bpf((9200.0 * ts * (1.0 - 0.4 * ring)).min(top), 0.7 + 0.5 * ring, cx.sr));
        self.hp = Biquad::new(hpf((6500.0 * ts * (1.0 - 0.45 * ring)).min(top), cx.sr));
        self.nhp = Biquad::new(hpf((8000.0 * ts).min(top), cx.sr));
        self.shake = Biquad::new(bpf(5200.0, 0.6, cx.sr));
        self.lp = Biquad::new(lpf((linexp(arg(p[np::DEEP], 0.0), 0.0, 1.0, 16000.0, 3800.0) * (0.7 + 0.45 * vel)).min(18000.0), cx.sr));
        self.ride = if ring > 0.3 { vel } else { 0.0 };
        self.bell = Sine::new(0.0);
        self.bell_f = (2950.0 * tn).min(top);
        self.bell_env = Env::perc(0.001, 0.09, 1.0, -4.0);
        self.tip_bp = Biquad::new(bpf(4200.0, 0.3, cx.sr));
        self.tip = Env::perc(0.0003, 0.003, 1.0, -4.0);
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0), 5000.0, cx.sr);
        self.phaser = clipf(arg(p[np::PHASER], 0.0), 0.0, 1.0);
        let ph = arg(p[np::PH_HZ], 4000.0);
        for (j, m) in [0.6f32, 1.0, 1.7, 2.6].iter().enumerate() {
            let k = (std::f64::consts::PI * clipf(ph * m, 300.0, 18000.0).min(cx.sr * 0.49) as f64 / cx.sr as f64).tan();
            self.k[j] = (k - 1.0) / (k + 1.0);
            self.ap[j].clear();
        }
        self.amp = arg(p[np::AMP], 1.0);
        self.organic = organic;
        self.pan = pan2(arg(p[np::PAN], 0.25));
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let c0 = [587.0, 1140.0, 2310.0];
        let m0 = [830.0, 1974.0, 3765.0];
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let mut sig = 0.0;
            if self.organic < 1.0 {
                let mut sq = 0.0;
                for j in 0..6 {
                    if self.h.k >= self.late[j] {
                        sq += self.sq[j].next(self.f[j], 0.5, cx.isr);
                    }
                }
                let idx = 0.9 + 1.9 * self.idx.next(cx.sr);
                let mut bronze = 0.0;
                for j in 0..3 {
                    let pm = self.modu[j].next(m0[j] * 2.0 * self.tn, cx.isr) * idx;
                    bronze += self.car[j].next_pm(c0[j] * 2.0 * self.tn, pm, cx.isr);
                }
                sig = self.hp.next(self.bp.next((sq / 6.0 + bronze / 3.0 * 0.25) * DRUM_LEVEL[2])) + self.nhp.next(cx.rng.bi()) * 0.12;
            }
            if self.organic > 0.0 {
                let shake = self.shake.next(cx.rng.bi()) * 0.35;
                sig += (shake - sig) * self.organic;
            }
            sig = self.lp.next(sig);
            if self.ride > 0.0 && !self.bell_env.done {
                sig += (self.bell.next(self.bell_f, cx.isr) * self.bell_env.next(cx.sr) * 0.012 + self.tip_bp.next(cx.rng.bi()) * self.tip.next(cx.sr) * 0.05) * self.ride;
            }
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
            step!(self);
        }
    }
}

/// The clap (`sdClapO`): four pairs of hands, each landing a little after
/// the one before by another gap every time, each in a band and a place
/// of its own; a thump of cupped palms; and the old clap's room.
#[derive(Clone, Default)]
pub struct ClapO {
    pub(crate) h: Hdr,
    hand: [Env; 4],
    hbp: [Biquad; 4],
    tail: Env,
    room: [[Biquad; 2]; 2],
    pink: Option<Pink>,
    palm_bp: Biquad,
    palm: Env,
    hp: [Biquad; 2],
    cr: [Crunch; 2],
    amp: f32,
    side: (f32, f32),
}
const CLAP_HZ: [f32; 4] = [1050.0, 1320.0, 1580.0, 1220.0];
const CLAP_PAN: [f32; 4] = [-0.3, 0.25, -0.1, 0.35];
impl ClapO {
    pub(crate) fn start(&mut self, p: &NoteArgs, _vel: f32, _d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let dark = (1.0 - arg(p[np::DEEP], 0.0) * 0.3) * clipf(arg(p[np::PITCH], 1.0), 0.5, 2.5);
        let dec = arg(p[np::DECAY], 0.15).max(0.03);
        let crunch = arg(p[np::CRUNCH], 0.0);
        self.h.start(born, wait, 0.055 + dec, cx.sr);
        let t2 = cx.rng.range(0.006, 0.011);
        let t3 = t2 + cx.rng.range(0.006, 0.011);
        let t4 = t3 + cx.rng.range(0.005, 0.01);
        let at = [0.0, t2, t3, t4];
        let late = [Curve::Lin, Curve::Lin, Curve::Num(-4.0)];
        for k in 0..4 {
            self.hand[k] = if k == 0 { Env::perc(0.0005, 0.008, 1.0, -4.0) } else { Env::new(&[0.0, 0.0, 1.0, 0.0], &[at[k], 0.0005, 0.008], &late) };
            self.hbp[k] = Biquad::new(bpf(CLAP_HZ[k] * dark, 0.55, cx.sr));
        }
        self.tail = Env::new(&[0.0, 0.0, 1.0, 0.0], &[t4 + 0.003, 0.0005, dec], &[Curve::Lin, Curve::Lin, Curve::Num(-5.0)]);
        self.room = [[Biquad::new(bpf(1250.0 * dark, 0.55, cx.sr)), Biquad::new(bpf(2600.0 * dark, 0.9, cx.sr))]; 2];
        if self.pink.is_none() {
            self.pink = Some(Pink::new(cx.rng));
        }
        self.palm_bp = Biquad::new(bpf(680.0 * dark, 0.6, cx.sr));
        self.palm = Env::perc(0.001, 0.016, 1.0, -4.0);
        self.hp = [Biquad::new(hpf(400.0, cx.sr)); 2];
        self.cr = [Crunch::new(crunch, 4200.0, cx.sr); 2];
        self.amp = arg(p[np::AMP], 1.0) * DRUM_LEVEL[3];
        self.side = bal2(clipf(arg(p[np::PAN], 0.0), -1.0, 1.0));
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let (mut sl, mut sr_) = (0.0, 0.0);
            for k in 0..4 {
                let x = self.hbp[k].next(cx.rng.bi()) * self.hand[k].next(cx.sr) * 1.6 * std::f32::consts::SQRT_2;
                let (pl, pr) = pan2(CLAP_PAN[k]);
                sl += x * pl;
                sr_ += x * pr;
            }
            let tail = self.tail.next(cx.sr);
            let palm = if self.palm.done { 0.0 } else { self.palm_bp.next(self.pink.as_mut().unwrap().next(cx.rng)) * self.palm.next(cx.sr) * 0.28 };
            let tick = self.cr[0].will_tick();
            let mut o = [sl, sr_];
            for (c, x) in o.iter_mut().enumerate() {
                let n = cx.rng.bi();
                let y = *x + (self.room[c][0].next(n) * 1.6 + self.room[c][1].next(n) * 0.35) * tail + palm;
                let y = (self.hp[c].next(y) * self.amp * 0.9).tanh();
                *x = if c == 0 { self.cr[0].next(y) } else { self.cr[1].next_with(y, tick) };
            }
            l[i] += o[0] * self.side.0;
            r[i] += o[1] * self.side.1;
            step!(self);
        }
    }
}

/// The hand drum (`sdPercO`): the old skin, bent further the harder it is
/// hit and struck at another place every time, in a wooden shell. And the
/// shaker: four grains a few milliseconds apart, as beads fall.
#[derive(Clone, Default)]
pub struct PercO {
    pub(crate) h: Hdr,
    hit: Env,
    skin: Sine,
    bend: Env,
    bend_amt: f32,
    skin_env: Env,
    modes: [Biquad; 3],
    mode_a: [f32; 3],
    pink: Option<Pink>,
    shell_bp: Biquad,
    shell: Sine,
    shell_env: Env,
    slap_hp: Biquad,
    slap_env: Env,
    grain: [Env; 4],
    gbp: [Biquad; 4],
    hp: [Biquad; 2],
    crunch: Crunch,
    f: f32,
    amp: f32,
    slap: f32,
    shake: f32,
    pan: (f32, f32),
}
impl PercO {
    pub(crate) fn start(&mut self, p: &NoteArgs, vel: f32, _d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let decay = arg(p[np::DECAY], 0.18).max(0.001);
        let deep = arg(p[np::DEEP], 0.0);
        let hard = clipf((vel - 0.5) * 2.0, 0.0, 1.0);
        let pos = cx.rng.range(0.15, 0.45);
        self.f = arg(p[np::FREQ], 190.0) * (1.0 - deep * 0.2);
        self.h.start(born, wait, decay + 0.35, cx.sr);
        self.hit = Env::perc(0.0005, 0.006, 1.0, -4.0);
        self.skin = Sine::new(0.0);
        self.bend = Env::perc(0.0, 0.03, 1.0, -4.0);
        self.bend_amt = 0.25 + 0.27 * hard;
        self.skin_env = Env::perc(0.001, decay, 1.0, -5.0);
        let m = [1.59, 2.14, 2.65];
        let dd = [0.5, 0.35, 0.25];
        let a = [0.3, 0.2, 0.12];
        for j in 0..3 {
            self.modes[j] = Biquad::new(ringz(self.f * m[j], decay * dd[j], cx.sr));
            self.mode_a[j] = a[j] * (0.55 + 0.45 * ((j as f32 + 1.0) * PI * pos).sin().abs());
        }
        if self.pink.is_none() {
            self.pink = Some(Pink::new(cx.rng));
        }
        self.shell_bp = Biquad::new(bpf(245.0 * (1.0 - deep * 0.2), 0.18, cx.sr));
        self.shell = Sine::new(std::f32::consts::FRAC_PI_2);
        self.shell_env = Env::perc(0.001, decay * 0.5, 1.0, -6.908);
        self.slap_hp = Biquad::new(hpf(2200.0, cx.sr));
        self.slap_env = Env::perc(0.0005, 0.02, 1.0, -4.0);
        let at = [0.0, 0.007, 0.015, 0.024];
        let hz = [4800.0, 6200.0, 7400.0, 5600.0];
        for k in 0..4 {
            let t = at[k] + if k == 0 { 0.0 } else { cx.rng.range(-0.002, 0.002) };
            self.grain[k] = Env::new(&[0.0, 0.0, 1.0, 0.0], &[t, 0.003, cx.rng.range(0.018, 0.026)], &[Curve::Lin, Curve::Lin, Curve::Num(-4.0)]);
            self.gbp[k] = Biquad::new(bpf(hz[k], 0.5, cx.sr));
        }
        self.hp = [Biquad::new(hpf(140.0, cx.sr)); 2];
        self.crunch = Crunch::new(arg(p[np::CRUNCH], 0.0), 4000.0, cx.sr);
        self.amp = arg(p[np::AMP], 1.0);
        self.slap = arg(p[np::SLAP], 0.2);
        self.shake = arg(p[np::SHAKE], 0.0);
        self.pan = pan2(arg(p[np::PAN], 0.0));
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let dry = 1.0 - clipf(self.shake, 0.0, 1.0);
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let mut sig = 0.0;
            if dry > 0.0 {
                let skin = self.skin.next(self.f * (1.0 + self.bend.next(cx.sr) * self.bend_amt), cx.isr) * self.skin_env.next(cx.sr);
                let x = self.hit.next(cx.sr) * self.pink.as_mut().unwrap().next(cx.rng);
                let mut modes = 0.0;
                for j in 0..3 {
                    modes += self.modes[j].next(x) * self.mode_a[j];
                }
                let shell = self.shell_bp.next(x) * 1.5 + self.shell.next(self.f * 1.18, cx.isr) * self.shell_env.next(cx.sr) * 0.12;
                let sl = self.slap_hp.next(cx.rng.bi()) * self.slap_env.next(cx.sr) * self.slap;
                sig = (skin + modes * 0.2 + shell + sl) * dry * DRUM_LEVEL[4];
            }
            if self.shake > 0.0 {
                let mut sh = 0.0;
                for k in 0..4 {
                    sh += self.gbp[k].next(cx.rng.bi()) * self.grain[k].next(cx.sr);
                }
                sig += sh * 0.55 * self.shake * DRUM_LEVEL[5];
            }
            let sig = self.hp[0].next(sig);
            let sig = self.hp[1].next(sig);
            let sig = self.crunch.next((sig * self.amp * 0.5).tanh());
            l[i] += sig * self.pan.0;
            r[i] += sig * self.pan.1;
            step!(self);
        }
    }
}

/// The crash (`sdCrashO`): a layer under the old one's noise, four tones
/// of a cymbal, each bent by a sine that is no harmonic of it.
#[derive(Clone, Default)]
pub struct CrashO {
    pub(crate) h: Hdr,
    car: [Sine; 4],
    modu: [Sine; 4],
    env: [Env; 4],
    idx: Env,
    hp: [[Biquad; 2]; 2],
    amp: f32,
}
const CRASH_HZ: [f32; 4] = [1420.0, 2180.0, 3490.0, 5320.0];
const CRASH_DEC: [f32; 4] = [0.85, 0.7, 0.55, 0.45];
const CRASH_PAN: [f32; 4] = [-0.5, 0.4, -0.2, 0.6];
impl CrashO {
    pub(crate) fn start(&mut self, p: &NoteArgs, _vel: f32, _d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        self.h.start(born, wait, 0.91, cx.sr);
        for k in 0..4 {
            self.car[k] = Sine::new(0.0);
            self.modu[k] = Sine::new(0.0);
            self.env[k] = Env::perc(0.001, CRASH_DEC[k], 1.0, -4.0);
        }
        self.idx = Env::perc(0.0, 0.05, 1.0, -4.0);
        self.hp = [[Biquad::new(hpf(600.0, cx.sr)); 2]; 2];
        self.amp = arg(p[np::AMP], 1.0) * clipf(arg(p[np::IMPACT], 0.0), 0.0, 1.0) * DRUM_LEVEL[6];
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        for i in std::mem::take(&mut self.h.wait)..SUB {
            let idx = 0.9 + 1.9 * self.idx.next(cx.sr);
            let (mut sl, mut sr_) = (0.0, 0.0);
            for k in 0..4 {
                let f = CRASH_HZ[k];
                let x = self.car[k].next_pm(f, self.modu[k].next(f * 1.414, cx.isr) * idx, cx.isr) * self.env[k].next(cx.sr);
                let (pl, pr) = pan2(CRASH_PAN[k]);
                sl += x * pl;
                sr_ += x * pr;
            }
            let sl = self.hp[0][0].next(sl);
            let sr_ = self.hp[1][0].next(sr_);
            l[i] += self.hp[0][1].next(sl) * self.amp;
            r[i] += self.hp[1][1].next(sr_) * self.amp;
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

// ---- the synth leads ----------------------------------------------------

/// The synth leads (`x_lead_synth`; `sdLeadSaw`, `sdLeadSquare` and
/// `sdLeadFm` in band.scd), for the dance presets, where a reed or a
/// kora is the wrong instrument (Eli, 2026-12-31: "maybe some more 80s
/// synth"). Kind 0, two saws a little apart and a square an octave under,
/// through a resonant low-pass that opens with the note and closes part
/// of the way; kind 1, a hollow square whose width drifts, with a quiet
/// one an octave over; kind 2, two sines a little apart whose phase a
/// third bends, hard at the front and less after (a brass of the DX
/// kind), with a short bell on the attack.
#[derive(Clone, Default)]
pub struct SynthLead {
    pub(crate) h: Hdr,
    a: LeadIn,
    kind: usize,
    env: Env,
    glide: Line,
    vib: Sine,
    vib_hz: f32,
    vib_env: Env,
    fenv: Env,
    saw: [Saw; 2],
    pu: [Pulse; 2],
    lfo: Sine,
    car: [Sine; 2],
    md: Sine,
    bell: Sine,
    bell_env: Env,
    rl: [Biquad; 2],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    fnow: f32,
    wnow: f32,
    side: (f32, f32),
    // The rough three: the synced saws' two phases each, and the low
    // sample rate's clock and what it holds.
    mph: [f64; 2],
    sph: [f64; 2],
    lat_ph: f64,
    lat: f32,
    // Rougher and wider (`x_lead_rough`): by how much, and the delay
    // that makes two sides of one.
    rough: f32,
    still: f32,
    wide: Option<Delay>,
    rlat_ph: f64,
    rlat: [f32; 2],
}

/// `fold2(1)`: what is over 1 or under -1 is turned back.
#[inline]
fn fold1(x: f32) -> f32 {
    ((x - 1.0).rem_euclid(4.0) - 2.0).abs() - 1.0
}

impl SynthLead {
    pub(crate) fn start(&mut self, kind: usize, p: &NoteArgs, mellow: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let a = LeadIn::new(p, mellow, d);
        let kr = cx.sr / SUB as f32;
        let sl = a.slur > 0.5;
        let (att, rel, sus, vib_hz, vib_in) = match kind {
            0 => (if sl { 0.004 } else { 0.008 }, 0.14, 0.8, 5.2, 0.22),
            1 => (0.004, 0.07, 0.9, 5.6, 0.18),
            2 => (if sl { 0.006 } else { 0.012 }, 0.22, 0.75, 5.0, 0.25),
            3 => (0.006, 0.12, 0.85, 5.2, 0.22),
            4 => (0.01, 0.18, 0.8, 5.0, 0.25),
            _ => (0.004, 0.08, 0.9, 5.6, 0.18),
        };
        self.kind = kind;
        // (Under a lead style, `x_lead_style`, the rough three have no vibrato.)
        self.still = if kind >= 3 && d.style >= 0.125 { 0.0 } else { 1.0 };
        self.rough = clipf(d.rough, 0.0, 1.0);
        self.rlat_ph = 1.0;
        self.rlat = [0.0; 2];
        match self.wide.as_mut() {
            Some(w) => w.clear(),
            None if self.rough > 0.0 => self.wide = Some(Delay::new(0.02, cx.sr)),
            None => {}
        }
        self.h.start(born, wait, att + a.hold + rel, cx.sr);
        self.env = Env::new(&[0.0, 1.0, sus, 0.0], &[att, a.hold, rel], &[Curve::Num(2.0), Curve::Lin, Curve::Num(-3.0)]);
        self.glide = Line::exp(a.from, a.freq, a.slide, kr);
        self.vib = Sine::new(0.0);
        self.vib_hz = vib_hz + cx.rng.range(-0.3, 0.3);
        self.vib_env = Env::new(&[0.0, 0.0, 1.0], &[vib_in, 0.25], &[Curve::Lin]);
        // The filter's opening (the saw) or the bend's depth (the FM).
        self.fenv = match kind {
            0 => Env::new(&[0.3, 1.0, 0.5], &[att + 0.01, 0.3], &[Curve::Lin, Curve::Num(-3.0)]),
            // (The synced saw's own pitch, which falls.)
            3 => Env::new(&[1.0, 0.35], &[0.4], &[Curve::Num(-3.0)]),
            // (How far the sine is folded.)
            4 => Env::new(&[0.4, 1.0, 0.55], &[att + 0.02, 0.4], &[Curve::Lin, Curve::Num(-3.0)]),
            _ => Env::new(&[0.3, 1.0, 0.45], &[att + 0.02, 0.35], &[Curve::Lin, Curve::Num(-3.0)]),
        };
        self.mph = [0.0; 2];
        self.sph = [0.0; 2];
        self.lat_ph = 1.0;
        self.lat = 0.0;
        self.saw = [Saw::default(); 2];
        self.pu = [Pulse::default(); 2];
        self.lfo = Sine::new(0.0);
        self.car = [Sine::new(0.0); 2];
        self.md = Sine::new(0.0);
        self.bell = Sine::new(0.0);
        self.bell_env = if kind == 5 { Env::new(&[1.0, 0.0], &[0.08], &[Curve::Num(-4.0)]) } else { Env::perc(0.001, 0.12, 1.0, -4.0) };
        self.rl = if kind == 5 { [Biquad::new(hpf(220.0, cx.sr)); 2] } else { [Biquad::default(); 2] };
        self.hp = [[Biquad::new(hpf(220.0, cx.sr)); 2]; 2];
        let top = match kind {
            0 => 9000.0,
            1 => clipf(a.freq * 6.0, 1200.0, 6500.0) * a.dark * (1.0 - 0.4 * a.m),
            2 => 6000.0 * a.dark * (1.0 - 0.35 * a.m),
            3 => 7000.0 * a.dark * (1.0 - 0.4 * a.m),
            4 => 8000.0 * a.dark * (1.0 - 0.4 * a.m),
            _ => 7500.0 * a.dark * (1.0 - 0.4 * a.m),
        };
        self.lp = [Biquad::new(lpf(top.min(cx.sr * 0.45), cx.sr)); 2];
        self.cr = [Crunch::new(a.crunch, 4500.0, cx.sr).warm(a.warm, cx.sr); 2];
        self.fnow = a.from;
        self.wnow = 0.5;
        self.side = bal2(a.pan);
        self.a = a;
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let a = self.a;
        let v = a.vel.min(1.0);
        let lvl = lead_level(4 + self.kind, &a);
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                let depth = [0.004, 0.0035, 0.003, 0.004, 0.003, 0.0035][self.kind];
                let vib = self.vib.next(self.vib_hz, 1.0 / kr) * self.vib_env.next(kr) * depth * (1.0 - 0.5 * a.m) * self.still;
                self.fnow = self.glide.next() * (1.0 + vib);
                match self.kind {
                    0 => {
                        let cut = clipf((self.fnow * 1.5 + 5200.0 * v * (1.0 - 0.5 * a.m) * self.fenv.next(kr)) * a.dark, 300.0, 9000.0);
                        let c = rlpf(cut.min(cx.sr * 0.45), 0.5, cx.sr);
                        self.rl[0].target(c);
                        self.rl[1].target(c);
                    }
                    1 => self.wnow = 0.5 + self.lfo.next(0.9, 1.0 / kr) * 0.12,
                    // (The synced saw's own pitch, over the note's.)
                    3 => self.wnow = 1.5 + 3.5 * v * self.fenv.next(kr),
                    _ => {}
                }
            }
            let f = self.fnow;
            let e = self.env.next(cx.sr);
            let mut o = match self.kind {
                0 => {
                    let (s1, s2) = (self.saw[0].next(f * 0.996, cx.isr), self.saw[1].next(f * 1.004, cx.isr));
                    // (No octave under a note whose octave under is in the bass.)
                    let sub = self.pu[0].next(f * 0.5, 0.5, cx.isr) * 0.35 * clipf((a.freq - 440.0) / 220.0, 0.0, 1.0);
                    let (mid, side) = ((s1 + s2) * 0.5 + sub, (s1 - s2) * 0.25);
                    [self.rl[0].next(mid + side), self.rl[1].next(mid - side)]
                }
                1 => {
                    let x = self.pu[0].next(f, self.wnow, cx.isr) + self.pu[1].next(f * 2.004, 0.5, cx.isr) * 0.18 * v;
                    [x, x]
                }
                3 => {
                    // Two saws, each begun again by a clock at the note's
                    // pitch (`SyncSaw`), a little apart, driven.
                    let mut y = [0.0f32; 2];
                    for (c, det) in [1.0f32, 1.006].iter().enumerate() {
                        let (fm, fs) = ((f * det * cx.isr) as f64, (f * det * self.wnow * cx.isr) as f64);
                        y[c] = (2.0 * self.sph[c] - 1.0) as f32;
                        self.sph[c] += fs;
                        self.sph[c] -= self.sph[c].floor();
                        self.mph[c] += fm;
                        if self.mph[c] >= 1.0 {
                            self.mph[c] -= 1.0;
                            self.sph[c] = self.mph[c] * (fs / fm.max(1e-9));
                            self.sph[c] -= self.sph[c].floor();
                        }
                    }
                    let (mid, side) = ((y[0] + y[1]) * 0.5, (y[0] - y[1]) * 0.3);
                    let g = 1.5 + 2.5 * v;
                    [((mid + side) * g).tanh(), ((mid - side) * g).tanh()]
                }
                4 => {
                    // A sine and a little of its octave, folded back on
                    // itself, the further the harder the note; two a little
                    // apart, one to a side.
                    let amt = (1.5 + 6.0 * v * (1.0 - 0.5 * a.m)) * self.fenv.next(cx.sr);
                    let oct = self.md.next(f * 2.01, cx.isr) * 0.3;
                    let x0 = self.car[0].next(f, cx.isr) + oct;
                    let x1 = self.car[1].next(f * 1.004, cx.isr) + oct;
                    [(fold1(x0 * amt) * 1.5).tanh(), (fold1(x1 * amt) * 1.5).tanh()]
                }
                5 => {
                    // A square, and the square times a sine that is not in
                    // tune with it and starts higher, held at a low sample
                    // rate and driven.
                    let sq = self.pu[0].next(f, 0.5, cx.isr);
                    let pe = if self.bell_env.done { 0.0 } else { self.bell_env.next(cx.sr) };
                    let mix = sq * 0.5 + sq * self.md.next(f * 2.414 * (1.0 + 0.5 * pe), cx.isr) * 1.2;
                    self.lat_ph += (clipf(a.freq * 8.0, 3000.0, 9000.0) * cx.isr) as f64;
                    if self.lat_ph >= 1.0 {
                        self.lat_ph -= 1.0;
                        self.lat = mix;
                    }
                    // (What the low rate folds down into the bass is taken
                    // out again: two more high-passes than the others have.)
                    let x = self.rl[0].next((self.lat * 3.0).tanh());
                    let x = self.rl[1].next(x);
                    [x, x]
                }
                _ => {
                    let idx = (0.6 + 2.2 * v * (1.0 - 0.5 * a.m)) * self.fenv.next(cx.sr);
                    let bell = if self.bell_env.done { 0.0 } else { self.bell.next(f * 3.5, cx.isr) * 0.9 * v * self.bell_env.next(cx.sr) * (1.0 - a.slur) };
                    let bend = self.md.next(f, cx.isr) * idx + bell;
                    [self.car[0].next_pm(f * 0.9985, bend, cx.isr), self.car[1].next_pm(f * 1.0015, bend, cx.isr)]
                }
            };
            o[0] *= e;
            o[1] *= e;
            // Rougher and wider (`x_lead_rough`): each side driven up to
            // twenty-one times harder into a soft clip, bent to one side,
            // and up to seven tenths of it held at a low sample rate (9 kHz
            // down to 3); what differs between the sides brought up to five
            // times, and the middle 17 ms late added to one side and taken
            // from the other. See `roughFn` in band.scd.
            if self.rough > 0.0 {
                let r = self.rough;
                self.rlat_ph += ((9000.0 - 6000.0 * r) * cx.isr) as f64;
                let fire = self.rlat_ph >= 1.0;
                if fire {
                    self.rlat_ph -= 1.0;
                }
                let mut x = [0.0f32; 2];
                for c in 0..2 {
                    let a0 = (o[c] * (1.0 + 20.0 * r)).tanh();
                    let b = a0 + 0.6 * r * a0.abs();
                    if fire {
                        self.rlat[c] = b;
                    }
                    x[c] = (b * (1.0 - 0.7 * r) + self.rlat[c] * 0.7 * r) / (1.0 + 1.2 * r);
                }
                let (m, sd) = ((x[0] + x[1]) * 0.5, (x[0] - x[1]) * 0.5 * (1.0 + 4.0 * r));
                let w = match self.wide.as_mut() {
                    Some(dl) => {
                        dl.write(m);
                        dl.tap((0.017 * cx.sr) as usize) * 0.9 * r
                    }
                    None => 0.0,
                };
                // (About as loud rough as it was: by so many dB at full,
                // measured, one for each lead.)
                const ROUGH_LESS: [f32; 6] = [13.5, 1.0, 9.0, 4.0, 9.0, 0.0];
                let down = 10f32.powf(-ROUGH_LESS[self.kind] * r / 20.0);
                o = [(m + sd + w) * down, (m - sd - w) * down];
            }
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

// ---- the weird six ------------------------------------------------------

/// By so many dB at full is a weird lead brought down when it is rough
/// (the `less` of `roughFn` in band.scd).
const WEIRD_LESS: [f32; 6] = [8.5, -4.0, 9.0, 6.0, 6.0, 9.0];

/// The weird six (`x_lead_weird`; MORE_CREATIVE_SOUNDS.md, 2A), over the
/// synth leads when up: `sdLeadChaos`, `sdLeadBowed`, `sdLeadThroat`,
/// `sdLeadSubharm`, `sdLeadEski` and `sdLeadSwarm` in band.scd, the same
/// sums. None has the steady vibrato of the others. Kind 0, two sines
/// that bend their own phase by what they last put out, by an amount
/// that swells through the note; 1, noise and a clipped saw into four
/// narrow resonances that are not harmonics; 2, a folded synced saw
/// through two bands that move as a mouth does; 3, the note and two pure
/// intervals over it that step nine times a second; 4, a cold pluck
/// whose pitch dives, over in a tenth of a second; 5, five voices that
/// begin on one note and fan out.
#[derive(Clone, Default)]
pub struct WeirdLead {
    pub(crate) h: Hdr,
    a: LeadIn,
    kind: usize,
    env: Env,
    glide: Line,
    fenv: Env,
    genv: Env,
    cenv: Env,
    s: [Sine; 5],
    prev: [f32; 2],
    lf: [Lfo; 5],
    am: [Sine; 5],
    saw: Saw,
    pu: [Pulse; 2],
    mph: f64,
    sph: f64,
    pink: Option<Pink>,
    slip: Option<LfNoise>,
    bq: [Biquad; 6],
    dc: [Option<LeakDc>; 2],
    hp: [[Biquad; 2]; 2],
    lp: [Biquad; 2],
    cr: [Crunch; 2],
    slap: Option<Delay>,
    fnow: f32,
    f1: f32,
    f2: f32,
    amnow: [f32; 5],
    fan: f32,
    side: (f32, f32),
    rough: f32,
    wide: Option<Delay>,
    rlat_ph: f64,
    rlat: [f32; 2],
}
impl WeirdLead {
    pub(crate) fn start(&mut self, kind: usize, p: &NoteArgs, mellow: f32, d: &Dials, born: u64, wait: usize, cx: &mut Cx) {
        let a = LeadIn::new(p, mellow, d);
        let kr = cx.sr / SUB as f32;
        let v = a.vel.min(1.0);
        let hold = if kind == 4 { clipf(arg(p[np::DUR], 0.5), 0.04, 0.11) } else { a.hold };
        self.kind = kind;
        self.rough = clipf(d.rough, 0.0, 1.0);
        self.rlat_ph = 1.0;
        self.rlat = [0.0; 2];
        match self.wide.as_mut() {
            Some(w) => w.clear(),
            None if self.rough > 0.0 => self.wide = Some(Delay::new(0.02, cx.sr)),
            None => {}
        }
        let (att, rel, sus) = match kind {
            0 => (0.008, 0.16, 0.85),
            1 => (0.11 - 0.07 * v, 0.25, 0.9),
            2 => (0.005, 0.1, 0.85),
            3 => (0.01, 0.14, 0.85),
            4 => (0.002, 0.05, 0.5),
            _ => (0.03, 0.3, 0.85),
        };
        self.h.start(born, wait, att + hold + rel + if kind == 4 { 0.045 } else { 0.0 }, cx.sr);
        self.env = Env::new(&[0.0, 1.0, sus, 0.0], &[att, hold, rel], &[Curve::Num(2.0), if kind == 4 { Curve::Num(-2.0) } else { Curve::Lin }, Curve::Num(-3.0)]);
        self.glide = if kind == 4 { Line::exp(1.8, 1.0, 0.035, kr) } else { Line::exp(a.from, a.freq, a.slide, kr) };
        // The chaos horn's feedback, the throat's two bands, the zap's
        // bend and click, the swarm's fan.
        self.fenv = match kind {
            0 => Env::new(&[0.35, (1.35 + 0.55 * v) * (1.0 - 0.4 * a.m), 0.25], &[hold * 0.55, hold * 0.45 + 0.16], &[Curve::Num(1.0), Curve::Num(-1.0)]),
            2 => Env::new(&[320.0, 850.0, 420.0], &[hold * 0.45, hold * 0.55 + 0.1], &[Curve::Exp]),
            4 => Env::perc(0.0005, 0.045, 1.0, -4.0),
            _ => Env::new(&[0.0, 1.0], &[hold * 0.35], &[Curve::Sine]),
        };
        self.genv = Env::new(&[1900.0, 950.0, 2400.0], &[hold * 0.45, hold * 0.55 + 0.1], &[Curve::Exp]);
        self.cenv = Env::perc(0.0005, 0.006, 1.0, -4.0);
        self.s = [Sine::new(0.0); 5];
        self.prev = [0.0; 2];
        self.lf = [Lfo::default(); 5];
        self.am = [Sine::new(0.0); 5];
        self.saw = Saw::default();
        self.pu = [Pulse::default(); 2];
        self.mph = 0.0;
        self.sph = 0.0;
        if kind == 1 {
            self.pink = Some(Pink::new(cx.rng));
            self.slip = Some(LfNoise::new(cx.rng));
        }
        self.bq = [Biquad::default(); 6];
        match kind {
            1 => {
                self.bq[4] = Biquad::new(bpf((a.from * 2.5).min(9000.0), 0.6, cx.sr));
                for (i, k) in [1.0f32, 1.503, 2.756, 4.12].iter().enumerate() {
                    self.bq[i] = Biquad::new(bpf((a.from * k).min(10000.0), 0.025, cx.sr));
                }
            }
            2 => {
                let rq = 0.22 - 0.1 * v;
                self.bq[0] = Biquad::new(bpf(320.0, rq, cx.sr));
                self.bq[1] = Biquad::new(bpf(1900.0, rq, cx.sr));
            }
            4 => self.bq[0] = Biquad::new(bpf(3200.0, 0.4, cx.sr)),
            _ => {}
        }
        if kind == 4 {
            match self.slap.as_mut() {
                Some(s) => s.clear(),
                None => self.slap = Some(Delay::new(0.05, cx.sr)),
            }
        }
        self.dc = [Some(LeakDc::new(0.9995, cx.sr)), Some(LeakDc::new(0.9995, cx.sr))];
        self.hp = [[Biquad::new(hpf(220.0, cx.sr)); 2]; 2];
        let top = match kind {
            0 => 6500.0 * a.dark,
            1 => 7000.0 * a.dark * (1.0 - 0.4 * a.m),
            2 => 7000.0 * a.dark,
            3 => 9000.0,
            4 => 8500.0 * a.dark,
            _ => 7000.0 * a.dark * (1.0 - 0.4 * a.m),
        };
        self.lp = [Biquad::new(lpf(top.min(cx.sr * 0.45), cx.sr)); 2];
        self.cr = [Crunch::new(a.crunch, 4500.0, cx.sr).warm(a.warm, cx.sr); 2];
        self.fnow = if kind == 4 { a.freq * 1.8 } else { a.from };
        self.f1 = 1.0;
        self.f2 = 1.0;
        self.amnow = [0.0; 5];
        self.fan = 0.0;
        self.side = bal2(a.pan);
        self.a = a;
    }
    pub(crate) fn render(&mut self, l: &mut [f32], r: &mut [f32], cx: &mut Cx) {
        let kr = cx.sr / SUB as f32;
        let a = self.a;
        let v = a.vel.min(1.0);
        let lvl = lead_level(10 + self.kind, &a);
        const POS4: [f32; 4] = [-0.6, 0.4, -0.3, 0.7];
        const LV4: [f32; 4] = [1.0, 0.7, 0.5, 0.35];
        const POS5: [f32; 5] = [0.0, -0.75, 0.75, -0.4, 0.4];
        const AM5: [f32; 5] = [0.0, 3.1, 5.3, 8.7, 13.9];
        const LV5: [f32; 5] = [1.0, 0.8, 0.8, 0.6, 0.4];
        const FAN5: [f32; 5] = [1.0, 0.985, 1.019, 1.498, 2.012];
        const RAT: [f32; 4] = [1.5, 4.0 / 3.0, 1.25, 1.75];
        for i in std::mem::take(&mut self.h.wait)..SUB {
            if self.h.k % SUB as u64 == 0 {
                let g = self.glide.next();
                match self.kind {
                    1 => {
                        let slip = self.slip.as_mut().map(|n| n.step2(2.3, kr, cx.rng)).unwrap_or(0.0);
                        self.fnow = g * (1.0 + slip * 0.008);
                        self.bq[4].target(bpf((self.fnow * 2.5).min(9000.0), 0.6, cx.sr));
                        for (j, k) in [1.0f32, 1.503, 2.756, 4.12].iter().enumerate() {
                            self.bq[j].target(bpf((self.fnow * k).min(10000.0), 0.025, cx.sr));
                        }
                    }
                    2 => {
                        self.fnow = g;
                        let rq = 0.22 - 0.1 * v;
                        let f1 = self.fenv.next(kr);
                        let f2 = self.genv.next(kr) * (1.0 + self.am[0].next(30.0, 1.0 / kr) * 0.18);
                        self.bq[0].target(bpf(f1, rq, cx.sr));
                        self.bq[1].target(bpf(f2, rq, cx.sr));
                    }
                    3 => {
                        self.fnow = g;
                        let k = (self.h.k as f32 / cx.sr * 9.0).floor() as usize;
                        self.f1 = RAT[k % 4];
                        self.f2 = RAT[(k + 2) % 4];
                        let c = rlpf((clipf(g * 2.0 + 3800.0 * v * (1.0 - 0.5 * a.m), 400.0, 8000.0) * a.dark).min(cx.sr * 0.45), 0.6, cx.sr);
                        self.bq[0].target(c);
                        self.bq[1].target(c);
                    }
                    4 => self.fnow = a.freq * g,
                    5 => {
                        self.fnow = g;
                        self.fan = self.fenv.next(kr);
                        for j in 1..5 {
                            self.amnow[j] = 0.35 * (0.5 + 0.5 * self.am[j].next(AM5[j], 1.0 / kr));
                        }
                    }
                    _ => self.fnow = g,
                }
            }
            let f = self.fnow;
            let e = self.env.next(cx.sr);
            let mut o = match self.kind {
                0 => {
                    let fb = self.fenv.next(cx.sr);
                    let y0 = self.s[0].next_pm(f * 0.997, fb * self.prev[0], cx.isr);
                    let y1 = self.s[1].next_pm(f * 1.003, fb * self.prev[1], cx.isr);
                    self.prev = [y0, y1];
                    let car = self.s[2].next_pm(f * 1.5, y0 * 1.2, cx.isr) * 0.45;
                    [((y0 + car) * 1.4).tanh() * e, ((y1 + car) * 1.4).tanh() * e]
                }
                1 => {
                    let pk = self.pink.as_mut().map(|p| p.next(cx.rng)).unwrap_or(0.0);
                    let ex = (self.bq[4].next(pk) * 2.0 + clipf(self.saw.next(f, cx.isr) * 8.0, -1.0, 1.0) * 0.25 * (0.4 + 0.6 * v)) * e;
                    let mut o = [0.0f32; 2];
                    for j in 0..4 {
                        let y = self.bq[j].next(ex) * LV4[j] * 6.0;
                        let (pl, pr) = pan2(POS4[j]);
                        o[0] += y * pl;
                        o[1] += y * pr;
                    }
                    o
                }
                2 => {
                    let (fm, fs) = ((f * cx.isr) as f64, (f * 2.3 * cx.isr) as f64);
                    let sy = (2.0 * self.sph - 1.0) as f32;
                    self.sph += fs;
                    self.sph -= self.sph.floor();
                    self.mph += fm;
                    if self.mph >= 1.0 {
                        self.mph -= 1.0;
                        self.sph = self.mph * (fs / fm.max(1e-9));
                        self.sph -= self.sph.floor();
                    }
                    let amt = 1.2 + 3.5 * v * (1.0 - 0.5 * a.m);
                    let src = fold1((sy + self.pu[0].next(f, 0.5, cx.isr) * 0.6) * amt);
                    let (b1, b2) = (self.bq[0].next(src) * 2.2 * e, self.bq[1].next(src) * 1.6 * e);
                    [b1 + b2 * 0.38, b2 + b1 * 0.38]
                }
                3 => {
                    let sa = self.saw.next(f, cx.isr) * 0.6;
                    let b = self.pu[0].next(f * self.f1, 0.5, cx.isr) * 0.5;
                    let c = self.pu[1].next(f * self.f2, 0.35, cx.isr) * 0.4;
                    let g = 1.1 + 0.9 * v;
                    [self.bq[0].next(fold1((sa + b + c * 0.4) * g)) * e, self.bq[1].next(fold1((sa + c + b * 0.4) * g)) * e]
                }
                4 => {
                    let idx = 0.3 + 3.2 * v * (1.0 - 0.5 * a.m) * if self.fenv.done { 0.0 } else { self.fenv.next(cx.sr) };
                    let bend = self.s[1].next(f * 1.414, cx.isr) * idx + self.s[2].next(f * 2.828, cx.isr) * idx * 0.5;
                    let click = if self.cenv.done { 0.0 } else { self.bq[0].next(cx.rng.bi()) * 1.5 * self.cenv.next(cx.sr) };
                    let x = (self.s[0].next_pm(f, bend, cx.isr) + click) * e;
                    let late = match self.slap.as_mut() {
                        Some(dl) => {
                            dl.write(x);
                            dl.tap((0.038 * cx.sr) as usize)
                        }
                        None => 0.0,
                    };
                    [x, x * 0.8 + late * 0.4]
                }
                _ => {
                    let mut o = [0.0f32; 2];
                    for j in 0..5 {
                        let fp = f * (1.0 + (FAN5[j] - 1.0) * self.fan);
                        let y = (self.s[j].next(fp, cx.isr) + Lfo::tri(self.lf[j].step(fp, cx.isr)) * 0.3) * LV5[j] * (1.0 - self.amnow[j]);
                        let (pl, pr) = pan2(POS5[j]);
                        o[0] += y * pl;
                        o[1] += y * pr;
                    }
                    let g = 0.4 * (0.6 + 0.4 * v) * e;
                    [o[0] * g, o[1] * g]
                }
            };
            // (Rougher and wider: see `SynthLead`.)
            if self.rough > 0.0 {
                let r = self.rough;
                self.rlat_ph += ((9000.0 - 6000.0 * r) * cx.isr) as f64;
                let fire = self.rlat_ph >= 1.0;
                if fire {
                    self.rlat_ph -= 1.0;
                }
                let mut x = [0.0f32; 2];
                for c in 0..2 {
                    let a0 = (o[c] * (1.0 + 20.0 * r)).tanh();
                    let b = a0 + 0.6 * r * a0.abs();
                    if fire {
                        self.rlat[c] = b;
                    }
                    x[c] = (b * (1.0 - 0.7 * r) + self.rlat[c] * 0.7 * r) / (1.0 + 1.2 * r);
                }
                let (m, sd) = ((x[0] + x[1]) * 0.5, (x[0] - x[1]) * 0.5 * (1.0 + 4.0 * r));
                let w = match self.wide.as_mut() {
                    Some(dl) => {
                        dl.write(m);
                        dl.tap((0.017 * cx.sr) as usize) * 0.9 * r
                    }
                    None => 0.0,
                };
                let down = 10f32.powf(-WEIRD_LESS[self.kind] * r / 20.0);
                o = [(m + sd + w) * down, (m - sd - w) * down];
            }
            let tick = self.cr[0].will_tick();
            for (c, x) in o.iter_mut().enumerate() {
                let y = match self.dc[c].as_mut() {
                    Some(d) => d.next(*x),
                    None => *x,
                };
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

/// Every newer voice, and the generator they share.
pub struct Organic {
    pub rng: Xo,
    reed: Vec<Reed>,
    flute: Vec<Flute>,
    mallet: Vec<Mallet>,
    kora: Vec<Kora>,
    synth: Vec<SynthLead>,
    weird: Vec<WeirdLead>,
    horn: Vec<HornO>,
    sigh: Vec<SighO>,
    vox: Vec<VoxO>,
    siren: Vec<SirenO>,
    drone: Vec<DroneO>,
    piano: Vec<PianoO>,
    stab: Vec<StabO>,
    skank: Vec<SkankO>,
    organ: Vec<OrganO>,
    pad: Vec<PadO>,
    sup: Vec<SuperO>,
    sup_pad: Vec<SuperO>,
    snare: Vec<SnareO>,
    hat: Vec<HatO>,
    clap: Vec<ClapO>,
    perc: Vec<PercO>,
    crash: Vec<CrashO>,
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
            synth: vec![SynthLead::default(); 6],
            weird: vec![WeirdLead::default(); 6],
            horn: (0..6).map(|_| HornO::new(sr, &mut rng)).collect(),
            sigh: vec![SighO::default(); 3],
            vox: vec![VoxO::default(); 4],
            siren: vec![SirenO::default(); 2],
            drone: vec![DroneO::default(); 2],
            piano: vec![PianoO::default(); 6],
            stab: vec![StabO::default(); 6],
            skank: (0..4).map(|_| SkankO::new(sr, &mut rng)).collect(),
            organ: vec![OrganO::default(); 10],
            pad: vec![PadO::default(); 10],
            sup: vec![SuperO::default(); 12],
            sup_pad: vec![SuperO::default(); 6],
            snare: vec![SnareO::default(); 10],
            hat: vec![HatO::default(); 10],
            clap: vec![ClapO::default(); 8],
            perc: vec![PercO::default(); 8],
            crash: vec![CrashO::default(); 4],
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
            5..=10 => slot(&mut self.synth, |v| &v.h).start(kind - 5, p, mellow, d, born, wait, &mut cx),
            11..=16 => slot(&mut self.weird, |v| &v.h).start(kind - 11, p, mellow, d, born, wait, &mut cx),
            _ => slot(&mut self.kora, |v| &v.h).start(p, mellow, d, born, wait, &mut cx),
        }
    }
    /// How much of a note of the band is played here: all of a visitor's,
    /// a key's or a clap's.
    pub fn has(v: u8, p: &NoteArgs) -> f32 {
        match v {
            // (Less of these drums the more a drum is a machine's, and the
            // clicks and taps are the old hand drum's.)
            voice::SNARE | voice::HAT => 1.0 - clipf(arg(p[np::MACHINE], 0.0), 0.0, 1.0),
            voice::PERC if arg(p[np::MODE], 0.0) > 0.5 => 0.0,
            // (And less of the hands the more the clap is the machine's.)
            voice::CLAP => 1.0 - clipf(arg(p[np::MACHINE], 0.0), 0.0, 1.0),
            voice::PERC => 1.0,
            voice::HORN | voice::SIGH | voice::VOX | voice::SIREN | voice::DRONE => 1.0,
            voice::PIANO | voice::STAB | voice::SKANK | voice::ORGAN | voice::SUPER | voice::SUPER_PAD => 1.0,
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
            voice::PIANO => slot(&mut self.piano, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::STAB => slot(&mut self.stab, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::SKANK => slot(&mut self.skank, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            // (The organ held, `x_pad`, is the pad.)
            voice::ORGAN if arg(p[np::ATTACK], 0.004) >= 0.15 => slot(&mut self.pad, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::ORGAN => slot(&mut self.organ, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::SUPER => slot(&mut self.sup, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::SUPER_PAD => slot(&mut self.sup_pad, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::SNARE => slot(&mut self.snare, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::HAT => slot(&mut self.hat, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::CLAP => slot(&mut self.clap, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            voice::PERC => slot(&mut self.perc, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
            // (The crash: a layer under the old sweep.)
            voice::SWEEP => slot(&mut self.crash, |v| &v.h).start(p, vel, d, born, wait, &mut cx),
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
        run!(self.synth, 9);
        run!(self.weird, 9);
        run!(self.stab, 6);
        run!(self.piano, 6);
        run!(self.sup, 6);
        run!(self.skank, 7);
        run!(self.organ, 8);
        run!(self.pad, 8);
        run!(self.sup_pad, 8);
        run!(self.snare, 4);
        run!(self.clap, 4);
        run!(self.hat, 5);
        run!(self.perc, 10);
        run!(self.crash, 11);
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
        off!(self.reed, self.flute, self.mallet, self.kora, self.synth, self.weird, self.horn, self.sigh, self.vox, self.siren, self.drone, self.piano, self.stab, self.skank, self.organ, self.pad, self.sup, self.sup_pad, self.snare, self.hat, self.clap, self.perc, self.crash);
    }
}
