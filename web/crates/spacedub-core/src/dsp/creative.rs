//! MORE_CREATIVE_SOUNDS.md: the desk's new machines. Each does nothing,
//! and costs nothing, with its dial at 0. The same sums as the SynthDefs
//! of the same names in `engine/desk.scd`.

use super::band::pan2;
use super::desk::{Clip, Stereo};
use super::ugens::*;
use crate::events::ctl;
use crate::prng::Xo;
use std::f32::consts::{FRAC_PI_4, SQRT_2, TAU};

/// Two filters one after the other.
#[inline]
fn two(b: &mut [Biquad], x: f32) -> f32 {
    let y = b[0].next(x);
    b[1].next(y)
}

/// Three bands of a return, each drifting across the speakers on its own
/// (`x_spectral_pan`, `sdSpecPan`): over 200 Hz, split at 650 Hz and
/// 2.2 kHz; 17, 11 and 7 seconds round, a third of a turn apart.
#[derive(Clone, Default)]
pub struct SpecPan {
    lag: Lag,
    sub: [[Biquad; 2]; 2],
    lo: [[Biquad; 2]; 2],
    hi: [[Biquad; 2]; 2],
    t: f64,
    live: bool,
}
impl SpecPan {
    pub fn new(sr: f32) -> SpecPan {
        SpecPan { lag: Lag::new(0.2, sr / SUB as f32), ..Default::default() }
    }
    pub fn process(&mut self, io: &mut Stereo, c: &[f32], sr: f32) {
        let m = self.lag.next(clipf(c[ctl::SP_SPECPAN], 0.0, 1.0));
        if m <= 1e-4 {
            self.live = false;
            return;
        }
        if !self.live {
            self.live = true;
            self.sub = [[Biquad::new(lpf(200.0, sr)); 2]; 2];
            self.lo = [[Biquad::new(lpf(650.0, sr)); 2]; 2];
            self.hi = [[Biquad::new(hpf(2200.0, sr)); 2]; 2];
        }
        const SECS: [f64; 3] = [17.0, 11.0, 7.0];
        const FAR: [f32; 3] = [0.55, 0.75, 0.9];
        let mut g = [[1.0f32; 2]; 3];
        for i in 0..3 {
            let s = ((self.t / SECS[i] + i as f64 / 3.0) * TAU as f64).sin() as f32;
            let at = (s * FAR[i] * m + 1.0) * FRAC_PI_4;
            g[i] = [SQRT_2 * at.cos(), SQRT_2 * at.sin()];
        }
        self.t += SUB as f64 / sr as f64;
        for ch in 0..2 {
            for k in 0..SUB {
                let x = io[ch][k];
                let sub = two(&mut self.sub[ch], x);
                let lo = two(&mut self.lo[ch], x);
                let hi = two(&mut self.hi[ch], x);
                io[ch][k] = sub + (lo - sub) * g[0][ch] + (x - lo - hi) * g[1][ch] + hi * g[2][ch];
            }
        }
    }
}

/// The singing drums (`x_resonator`, `sdResonator`): the hats, the snare
/// and the hand drums through four resonances tuned to the chord.
#[derive(Clone, Default)]
pub struct Resonator {
    lag: Lag,
    hp: [Biquad; 2],
    rz: [Biquad; 4],
    f: [Lag; 4],
    on: [Lag; 4],
    dc: [Option<LeakDc>; 2],
    out_hp: [[Biquad; 2]; 2],
    live: bool,
    duck: Env,
    duck_on: bool,
}
impl Resonator {
    /// The kick has landed (`x_space_duck`): as the returns dip.
    pub fn duck(&mut self) {
        self.duck = Env::new(&[0.0, 1.0, 1.0, 0.0], &[0.005, 0.05, 0.2], &[Curve::Lin, Curve::Lin, Curve::Sine]);
        self.duck_on = true;
    }
    pub fn new(sr: f32) -> Resonator {
        let kr = sr / SUB as f32;
        Resonator { lag: Lag::new(0.1, kr), f: [Lag::new(0.06, kr); 4], on: [Lag::new(0.05, kr); 4], ..Default::default() }
    }
    pub fn process(&mut self, hat: &Stereo, snare: &Stereo, perc: &Stereo, c: &[f32], out: &mut Stereo, sr: f32) {
        let m = self.lag.next(clipf(c[ctl::RS_MIX], 0.0, 1.0));
        if m <= 1e-4 {
            self.live = false;
            self.duck_on = false;
            return;
        }
        // (Control rate, as the SynthDef's envelope is.)
        let dip = if self.duck_on {
            let e = self.duck.next(sr / SUB as f32);
            self.duck_on = !self.duck.done;
            1.0 - e * clipf(c[ctl::strip(crate::events::S_CHAMBER, ctl::S_DUCK_AMT)], 0.0, 0.68)
        } else {
            1.0
        };
        if !self.live {
            self.live = true;
            self.hp = [Biquad::new(hpf(240.0, sr)); 2];
            self.rz = [Biquad::default(); 4];
            self.dc = [Some(LeakDc::new(0.9995, sr)), Some(LeakDc::new(0.9995, sr))];
            self.out_hp = [[Biquad::new(hpf(220.0, sr)); 2]; 2];
        }
        const POS: [f32; 4] = [-0.7, 0.5, -0.35, 0.75];
        let mut on = [0.0f32; 4];
        for i in 0..4 {
            let f = c[ctl::SQ_F0 + i];
            on[i] = self.on[i].next(if f > 50.0 { 1.0 } else { 0.0 });
            self.rz[i].target(ringz(self.f[i].next(clipf(f, 100.0, 4000.0)), 0.25, sr));
        }
        for k in 0..SUB {
            let x = (hat[0][k] + hat[1][k]) * 0.5 + (snare[0][k] + snare[1][k]) * 0.3 + (perc[0][k] + perc[1][k]) * 0.4;
            let x = two(&mut self.hp, x);
            let mut o = [0.0f32; 2];
            for i in 0..4 {
                let y = self.rz[i].next(x) * on[i];
                let (l, r) = pan2(POS[i]);
                o[0] += y * l;
                o[1] += y * r;
            }
            for ch in 0..2 {
                let y = self.dc[ch].as_mut().map_or(o[ch], |d| d.next(o[ch]));
                let y = two(&mut self.out_hp[ch], y);
                out[ch][k] += (y * 0.02).tanh() * 1.6 * m * dip;
            }
        }
    }
}

/// The glitch catch (`x_glitch_catch`, `sdGlitch`), across the desk's bus:
/// what is over 180 Hz is kept for two seconds, and on a catch the last
/// `len` seconds of it are played `reps` times in place of what is there.
pub struct Glitch {
    buf: [Vec<f32>; 2],
    wr: usize,
    hp: [[Biquad; 2]; 2],
    id: f32,
    on: bool,
    start: f64,
    el: usize,
    len: f64,
    reps: usize,
    mode: usize,
    lp: [Biquad; 2],
    live: bool,
    /// `x_glitch_spare`, over a twentieth of a second.
    sp: Lag,
}
impl Glitch {
    pub fn new(sr: f32) -> Glitch {
        let n = (sr * 2.0) as usize;
        Glitch { buf: [vec![0.0; n], vec![0.0; n]], wr: 0, hp: [[Biquad::default(); 2]; 2], id: 0.0, on: false, start: 0.0, el: 0, len: 0.0, reps: 1, mode: 0, lp: [Biquad::default(); 2], live: false, sp: Lag::new(0.05, sr / SUB as f32) }
    }
    fn read(&self, ch: usize, at: f64) -> f32 {
        let n = self.buf[ch].len() as f64;
        let p = at.rem_euclid(n);
        let i = p as usize;
        let f = (p - i as f64) as f32;
        let a = self.buf[ch][i];
        let b = self.buf[ch][(i + 1) % self.buf[ch].len()];
        a + (b - a) * f
    }
    /// (`ex`: what the kick's strip and the three bass strips put on the
    /// desk, which `x_glitch_spare` takes out of what is kept and of what
    /// is replaced, so that they play on through a catch.)
    pub fn process(&mut self, io: &mut Stereo, ex: &Stereo, wanted: bool, c: &[f32], sr: f32) {
        let sp = self.sp.next(clipf(c[ctl::GL_SPARE], 0.0, 1.0));
        if !wanted {
            if self.live {
                self.live = false;
                self.on = false;
                for b in self.buf.iter_mut() {
                    b.iter_mut().for_each(|x| *x = 0.0);
                }
            }
            self.id = c[ctl::GL_ID];
            return;
        }
        if !self.live {
            self.live = true;
            self.hp = [[Biquad::new(hpf(180.0, sr)); 2]; 2];
        }
        if c[ctl::GL_ID] != self.id {
            self.id = c[ctl::GL_ID];
            self.len = clipf(c[ctl::GL_LEN], 0.01, 0.6) as f64;
            self.reps = (c[ctl::GL_REPS].round() as usize).clamp(1, 16);
            self.mode = (c[ctl::GL_MODE].round() as usize).min(3);
            self.start = self.wr as f64 - self.len * sr as f64;
            self.el = 0;
            self.on = true;
            self.lp = [Biquad::new(lpf(5000.0, sr)); 2];
        }
        let n = self.buf[0].len();
        let ln = self.len * sr as f64;
        let total = (ln * self.reps as f64) as usize;
        let fade = (0.004 * sr) as usize;
        if self.on && self.mode == 1 {
            let k = ((self.el as f64 / ln).floor() as usize).min(self.reps - 1);
            let cut = clipf(5000.0 * (700.0f32 / 5000.0).powf(k as f32 / (self.reps.max(2) - 1) as f32), 500.0, 6000.0);
            self.lp[0].target(lpf(cut, sr));
            self.lp[1].target(lpf(cut, sr));
        }
        for i in 0..SUB {
            let hi = [two(&mut self.hp[0], io[0][i] - ex[0][i] * sp), two(&mut self.hp[1], io[1][i] - ex[1][i] * sp)];
            if self.on {
                let el = self.el as f64;
                let k = ((el / ln).floor() as usize).min(self.reps - 1);
                let ph = el - k as f64 * ln;
                let at = match self.mode {
                    0 => (ph * 2f64.powf(k as f64 / 6.0)) % ln,
                    2 if k % 2 == 1 => ln - ph,
                    _ => ph,
                };
                let mut lp = [self.read(0, self.start + at), self.read(1, self.start + at)];
                if self.mode == 1 {
                    let side = if k % 2 == 0 { [1.4, 0.0] } else { [0.0, 1.4] };
                    lp = [self.lp[0].next(lp[0] * side[0]), self.lp[1].next(lp[1] * side[1])];
                }
                let env = if self.el < fade {
                    self.el as f32 / fade as f32
                } else if self.el + fade >= total.max(2 * fade) {
                    (total.max(2 * fade) - self.el.min(total.max(2 * fade))) as f32 / fade as f32
                } else {
                    1.0
                };
                io[0][i] += (lp[0] - hi[0]) * env;
                io[1][i] += (lp[1] - hi[1]) * env;
                self.el += 1;
                if self.el >= total.max(2 * fade) {
                    self.on = false;
                }
            }
            self.buf[0][self.wr] = hi[0];
            self.buf[1][self.wr] = hi[1];
            self.wr = (self.wr + 1) % n;
        }
    }
}

/// Effects that listen (`x_fx_listen`, `sdListenA` and `sdListenB`).
#[derive(Clone, Default)]
pub struct Listen {
    lag: Lag,
    hp: [Biquad; 2],
    sn: Amplitude,
    bs: Amplitude,
    was_hit: bool,
    flare_id: f32,
    flare: Env,
    osc: Sine,
    wet_hp: [[Biquad; 4]; 2],
    shelf: [Biquad; 2],
    live: bool,
    m: f32,
    /// `x_listen_ripple`: the bass's level, for the tunnels and the chords'
    /// phaser a block later.
    pub ripple: f32,
}
impl Listen {
    pub fn new(sr: f32) -> Listen {
        Listen { lag: Lag::new(0.1, sr / SUB as f32), ..Default::default() }
    }
    /// Ahead of the effects: the kick and the snare into the spring's send.
    pub fn feed(&mut self, kick: &Stereo, snare: &Stereo, c: &[f32], spring: &mut Stereo, sr: f32) {
        self.m = self.lag.next(clipf(c[ctl::FX_LISTEN], 0.0, 1.0));
        if self.m <= 1e-4 {
            self.live = false;
            self.ripple = 0.0;
            self.flare_id = c[ctl::FX_FLARE_ID];
            return;
        }
        if !self.live {
            self.live = true;
            self.flare_id = c[ctl::FX_FLARE_ID];
            self.hp = [Biquad::new(hpf(150.0, sr)); 2];
            let kr = sr / SUB as f32;
            self.sn = Amplitude::new(0.001, 0.05, kr);
            self.bs = Amplitude::new(0.015, 0.18, kr);
            self.flare = Env::new(&[0.0, 0.0], &[0.001], &[Curve::Lin]);
            self.wet_hp = [[Biquad::new(hpf(160.0, sr)); 4]; 2];
            self.shelf = [Biquad::default(); 2];
            self.was_hit = false;
        }
        for ch in 0..2 {
            for k in 0..SUB {
                spring[ch][k] += self.hp[ch].next(kick[ch][k] + snare[ch][k]) * 0.08 * self.m;
            }
        }
    }
    /// After them: the flare on the echo's return, the lift on the chamber's.
    pub fn react(&mut self, snare: &Stereo, bass: &Stereo, c: &[f32], echo: &mut Stereo, chamber: &mut Stereo, sr: f32) {
        if !self.live {
            return;
        }
        let kr = sr / SUB as f32;
        // (Control rate: the first sample of the block, as `Amplitude.kr`.)
        let hit = self.sn.next((snare[0][0] + snare[1][0]) * 0.5) > 0.06;
        // (`x_listen_throws`: on the conductor's throws into the echo and
        // not on the snare, held for the echo's time so that the first
        // repeat of what was thrown is the one that turns to metal.)
        let throws = c[ctl::FX_THROWS] > 0.5;
        if hit && !self.was_hit && !throws {
            self.flare = Env::new(&[0.0, 1.0, 0.0], &[0.02, 0.31], &[Curve::Lin, Curve::Num(-3.0)]);
        }
        if c[ctl::FX_FLARE_ID] != self.flare_id {
            self.flare_id = c[ctl::FX_FLARE_ID];
            self.flare = Env::new(&[0.0, 1.0, 1.0, 0.0], &[0.02, clipf(c[ctl::E_TIME], 0.03, 2.0), 0.31], &[Curve::Lin, Curve::Lin, Curve::Num(-3.0)]);
        }
        self.was_hit = hit;
        let f0 = if self.flare.done { 0.0 } else { self.flare.next(kr) * self.m };
        let low = self.bs.next((bass[0][0] + bass[1][0]) * 0.5);
        let sh = bhishelf(3500.0, 1.0, clipf(low * 14.0, 0.0, 1.0) * 4.0 * self.m, sr);
        self.ripple = clipf(low * 14.0, 0.0, 1.0) * self.m * clipf(c[ctl::FX_RIPPLE], 0.0, 1.0);
        for k in 0..SUB {
            let s = self.osc.next(420.0, 1.0 / sr) * 1.4;
            for ch in 0..2 {
                let e = echo[ch][k];
                // (Four high-passes, 48 dB an octave, as the ring
                // modulator has: the difference tones are in the sub's band.)
                let wet = self.wet_hp[ch].iter_mut().fold(e * s, |x, b| b.next(x));
                echo[ch][k] = e + (wet - e) * f0;
            }
        }
        for ch in 0..2 {
            self.shelf[ch].target(sh);
            for k in 0..SUB {
                chamber[ch][k] = self.shelf[ch].next(chamber[ch][k]);
            }
        }
    }
}

/// The vocoder as an instrument (`x_vocode_inst`, `x_vocode_src`,
/// `sdVocodeInst`), on the vocoder's strip: the riddim's chord, rough,
/// heard through eighteen bands that the voice, the drums or a stepped
/// vowel open and close.
#[derive(Clone)]
pub struct VocodeInst {
    lag: Lag,
    hold: Lag,
    ana: [Biquad; 18],
    syn: [Biquad; 18],
    amp: [Amplitude; 18],
    mod_hp: Biquad,
    mph: [f64; 4],
    sph: [f64; 4],
    fold: [Sine; 4],
    on: [Lag; 4],
    buzz: Saw,
    vf: [Lag; 3],
    vb: [Biquad; 3],
    step_id: f32,
    gate: Env,
    dc: LeakDc,
    hp: [Biquad; 2],
    lp: Biquad,
    live: bool,
    which: usize,
}
const VOWELS: [[f32; 4]; 3] = [[300.0, 730.0, 270.0, 570.0], [870.0, 1090.0, 2290.0, 840.0], [2240.0, 2440.0, 3010.0, 2410.0]];
impl VocodeInst {
    pub fn new(sr: f32) -> VocodeInst {
        let kr = sr / SUB as f32;
        VocodeInst {
            lag: Lag::new(0.1, kr),
            hold: Lag::new(0.03, kr),
            ana: [Biquad::default(); 18],
            syn: [Biquad::default(); 18],
            amp: [Amplitude::default(); 18],
            mod_hp: Biquad::default(),
            mph: [0.0; 4],
            sph: [0.0; 4],
            fold: [Sine::default(); 4],
            on: [Lag::new(0.05, kr); 4],
            buzz: Saw::default(),
            vf: [Lag::new(0.03, kr); 3],
            vb: [Biquad::default(); 3],
            step_id: 0.0,
            gate: Env::default(),
            dc: LeakDc::new(0.9995, sr),
            hp: [Biquad::default(); 2],
            lp: Biquad::default(),
            live: false,
            which: 9,
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn process(&mut self, mic: &Stereo, hat: &Stereo, snare: &Stereo, perc: &Stereo, c: &[f32], out: &mut Stereo, sr: f32, rng: &mut Xo) -> bool {
        let m = self.lag.next(clipf(c[ctl::VC_MIX], 0.0, 1.0));
        if m <= 1e-4 {
            self.live = false;
            self.step_id = c[ctl::VC_STEP_ID];
            return false;
        }
        let isr = 1.0 / sr;
        // (It waits while a relay's other voice has its turn.)
        let hold = 1.0 - self.hold.next(clipf(c[ctl::VC_HOLD], 0.0, 1.0));
        if !self.live {
            self.live = true;
            let ratio = (7200.0f32 / 170.0).powf(1.0 / 17.0);
            for b in 0..18 {
                let f = 170.0 * ratio.powi(b as i32);
                self.ana[b] = Biquad::new(bpf(f, 0.16, sr));
                self.syn[b] = Biquad::new(bpf(f * 0.8, 0.16, sr));
                self.amp[b] = Amplitude::new(0.005, 0.06, sr);
            }
            self.dc = LeakDc::new(0.9995, sr);
            self.hp = [Biquad::new(hpf(180.0, sr)); 2];
            self.lp = Biquad::new(lpf(4500.0, sr));
            self.gate = Env::new(&[0.0, 0.0], &[0.001], &[Curve::Lin]);
            self.which = 9;
        }
        let src = c[ctl::VC_SRC];
        let which = (src > 0.33) as usize + (src > 0.67) as usize;
        if which != self.which {
            self.which = which;
            self.mod_hp = Biquad::new(hpf(if which == 0 { 170.0 } else { 200.0 }, sr));
        }
        if c[ctl::VC_STEP_ID] != self.step_id {
            self.step_id = c[ctl::VC_STEP_ID];
            self.gate = Env::new(&[0.0, 1.0, 0.0], &[0.005, clipf(c[ctl::VC_STEPDUR], 0.03, 1.0) * 1.5], &[Curve::Lin, Curve::Num(-3.0)]);
        }
        let v = (c[ctl::VC_VOWEL].round() as usize).min(3);
        if which == 2 {
            for j in 0..3 {
                self.vb[j].target(bpf(self.vf[j].next(VOWELS[j][v]), 0.1, sr));
            }
        }
        let mut f = [0.0f32; 4];
        let mut on = [0.0f32; 4];
        for i in 0..4 {
            let x = c[ctl::SQ_F0 + i];
            on[i] = self.on[i].next(if x > 50.0 { 1.0 } else { 0.0 });
            f[i] = clipf(x, 100.0, 4000.0);
        }
        for k in 0..SUB {
            let md = match which {
                0 => self.mod_hp.next((mic[0][k] + mic[1][k]) * 0.25),
                1 => self.mod_hp.next((hat[0][k] + hat[1][k]) * 0.5 + (snare[0][k] + snare[1][k]) * 0.3 + (perc[0][k] + perc[1][k]) * 0.4) * 3.0,
                _ => {
                    let bz = self.buzz.next(110.0, isr) + rng.bi() * 0.1;
                    let g = if self.gate.done { 0.0 } else { self.gate.next(sr) };
                    (self.vb[0].next(bz) + self.vb[1].next(bz) * 0.7 + self.vb[2].next(bz) * 0.5) * g
                }
            };
            let mut car = 0.0f32;
            for i in 0..4 {
                let (fm, fs) = ((f[i] * isr) as f64, (f[i] * 1.5 * isr) as f64);
                let sy = (2.0 * self.sph[i] - 1.0) as f32;
                self.sph[i] += fs;
                self.sph[i] -= self.sph[i].floor();
                self.mph[i] += fm;
                if self.mph[i] >= 1.0 {
                    self.mph[i] -= 1.0;
                    self.sph[i] = self.mph[i] * 1.5;
                    self.sph[i] -= self.sph[i].floor();
                }
                let x = self.fold[i].next(f[i] * 1.003, isr) * 3.0;
                let fd = ((x - 1.0).rem_euclid(4.0) - 2.0).abs() - 1.0;
                car += (sy * 0.5 + fd * 0.4) * on[i];
            }
            car *= 0.3;
            let mut s = 0.0f32;
            for b in 0..18 {
                s += self.syn[b].next(car) * self.amp[b].next(self.ana[b].next(md));
            }
            let s = self.lp.next(two(&mut self.hp, self.dc.next(s)));
            let s = (s * 24.0).tanh() * 0.5 * m * hold;
            out[0][k] += s;
            out[1][k] += s;
        }
        true
    }
}

/// One note of the voice as a synth (`x_mic_synth`, `sdMicSynth`): a place
/// of a recording where the voice has a pitch, read in grains of about
/// 40 ms, two at a time under a Hann window, at the speed that makes its
/// pitch the note's.
#[derive(Clone, Default)]
pub struct MicSynth {
    pub on: bool,
    wait: usize,
    clip: usize,
    start: f64,
    inc: f64,
    glen: usize,
    k: usize,
    end: usize,
    dur: f32,
    gpos: [f64; 2],
    gk: [usize; 2],
    env: Env,
    amp: f32,
    g_l: f32,
    g_r: f32,
    dc: Option<LeakDc>,
    hp: [Biquad; 3],
    rl: Biquad,
}
impl MicSynth {
    #[allow(clippy::too_many_arguments)]
    pub fn start(&mut self, clip: usize, c: &Clip, start: f32, f0: f32, freq: f32, dur: f32, amp: f32, pan: f32, gain: f32, wait: usize, sr: f32) {
        let f0 = f0.max(40.0);
        let rate = clipf(freq / f0, 0.25, 4.0);
        let glen_s = (0.04 * f0).round().max(1.0) / f0;
        let dur = dur.max(0.05);
        *self = MicSynth {
            on: true,
            wait,
            clip,
            start: start as f64,
            inc: (rate * c.sr / sr) as f64,
            glen: ((glen_s / rate * sr) as usize).max(16),
            k: 0,
            end: ((0.02 + dur + 0.12) * sr) as usize,
            dur,
            gpos: [0.0; 2],
            gk: [usize::MAX; 2],
            env: Env::linen(0.02, dur, 0.12, 1.0, Curve::Sine),
            amp: amp * 0.065 * gain,
            g_l: clipf(1.0 - pan.max(0.0), 0.0, 1.0),
            g_r: clipf(1.0 + pan.min(0.0), 0.0, 1.0),
            dc: Some(LeakDc::new(0.9995, sr)),
            hp: [Biquad::new(hpf(220.0, sr)); 3],
            rl: Biquad::new(rlpf(clipf(900.0 + 3600.0 * clipf(amp, 0.0, 1.0), 500.0, 6000.0), 0.6, sr)),
        };
    }
    pub fn render(&mut self, clips: &[Clip], out: &mut Stereo, sr: f32, rng: &mut Xo) {
        let Some(c) = clips.get(self.clip) else {
            self.on = false;
            return;
        };
        let half = self.glen / 2;
        for i in std::mem::take(&mut self.wait)..SUB {
            // A grain begins every half a grain: where from moves on
            // through the note, and back and forth, and is a little off.
            for g in 0..2 {
                if (self.k + g * half) % self.glen == 0 && (g == 0 || self.k >= half) {
                    let t = self.k as f32 / sr;
                    let tri = Lfo::tri((t as f64 * 1.3).fract());
                    let at = self.start + 0.03 + (0.05 * (t / self.dur).min(1.0)) as f64 + (tri * 0.06) as f64 + (rng.bi() * 0.003) as f64;
                    self.gpos[g] = at.max(0.0) * c.sr as f64;
                    self.gk[g] = 0;
                }
            }
            let mut s = 0.0f32;
            for g in 0..2 {
                if self.gk[g] < self.glen {
                    let w = 0.5 - 0.5 * (TAU * self.gk[g] as f32 / self.glen as f32).cos();
                    let p = self.gpos[g];
                    let j = p as usize;
                    if j + 1 < c.data.len() {
                        let f = (p - j as f64) as f32;
                        s += (c.data[j] + (c.data[j + 1] - c.data[j]) * f) * w;
                    }
                    self.gpos[g] += self.inc;
                    self.gk[g] += 1;
                }
            }
            let s = self.dc.as_mut().map_or(s, |d| d.next(s));
            let s = two(&mut self.hp, s);
            // (Hard into the soft clip, so that a quiet recording is as
            // loud as a loud one.)
            let d = s * 10.0;
            let s = (d + (0.1 * d * d).min(0.5)).tanh();
            let s = self.hp[2].next(self.rl.next(s)) * self.env.next(sr) * self.amp;
            out[0][i] += s * self.g_l;
            out[1][i] += s * self.g_r;
            self.k += 1;
            if self.k >= self.end {
                self.on = false;
                break;
            }
        }
    }
}

/// Where each strip drifts (`x_stereo_move`): the hat, the hand drums,
/// the sigh, the stab and the drone; how far at full, and how many
/// seconds round. The same as desk.scd's.
pub const ORBIT: [(usize, f32, f64); 5] = [(5, 0.3, 13.0), (10, 0.3, 17.0), (11, 0.4, 23.0), (6, 0.3, 29.0), (14, 0.7, 37.0)];
