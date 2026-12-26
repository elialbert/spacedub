//! The spring tank of `dsp/SdSpring.dsp`, written out by hand.
//!
//! The Faust source is the specification, and the Rust that Faust makes
//! from it (`faust/sd_spring.rs`) is kept as the reference: a test holds
//! this file to it. This one exists because the tank is 900 all-pass
//! filters for every sample, and the generated code runs them one after
//! another, which is most of the engine's work. Here the same filters are
//! arranged so that a processor can run several at once:
//!
//! - the stretched all-passes of the low chirps (their memory is K samples
//!   old) take K samples at a time through each stage;
//! - the plain all-passes of the high chirps run for all three springs
//!   side by side, four stages to a step.
//!
//! Nothing about the sound is meant to differ. The loop gains and the
//! lengths are read once a control block, not once a sample.

use super::ugens::SUB;

const M_LOW: usize = 100;
const M_HIGH: usize = 200;
const LOW_MASK: usize = 16383;
const HIGH_MASK: usize = 8191;

// K, a, td for each spring, as in the tank.
const SPRINGS: [(usize, f32, f32); 3] = [(5, 0.62, 0.0560), (6, 0.66, 0.0667), (5, 0.70, 0.0413)];

#[derive(Clone, Copy, Default)]
struct Bq {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}
impl Bq {
    /// One section of a Butterworth low-pass at `f` (a fraction of the
    /// sample rate), by the bilinear transform.
    fn lowpass(f: f64, q: f64) -> Bq {
        let c = 1.0 / (std::f64::consts::PI * f).tan();
        let n = 1.0 / (c * c + c / q + 1.0);
        Bq { b0: n as f32, b1: (2.0 * n) as f32, b2: n as f32, a1: (2.0 * (1.0 - c * c) * n) as f32, a2: ((c * c - c / q + 1.0) * n) as f32, ..Default::default() }
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = if y.abs() < 1e-30 { 0.0 } else { y };
        y
    }
}

struct Low {
    k: usize,
    a: f32,
    c: f32,
    len: f32,
    /// Each stage's last K values, as a ring all stages turn together.
    st: Vec<[f32; 8]>,
    p: usize,
    lp: [Bq; 2],
    dl: Vec<f32>,
    w: usize,
}

pub struct SpringTank {
    sr: f32,
    low: [Low; 3],
    /// The plain all-passes: [stage][spring].
    hs: Vec<[f32; 4]>,
    hdl: [Vec<f32>; 3],
    hw: usize,
    hlen: [f32; 3],
    dc: [(f32, f32); 3],
    // The three controls, smoothed as `si.smoo` smooths them.
    decay: f32,
    bright: f32,
    wobble: f32,
    smooth: f32,
    // Slow random movement of the loop lengths.
    lcg: i32,
    nz: [[f32; 2]; 3],
    nc: [f32; 3],
}

impl SpringTank {
    pub fn new(sr: f32) -> SpringTank {
        let srf = sr.clamp(1.0, 192000.0);
        let low = |i: usize| {
            let (k, a, td) = SPRINGS[i];
            let fc = 0.95 / (2.0 * k as f64);
            Low {
                k,
                a,
                c: 1.0 - a * a,
                len: (td * srf - (M_LOW * k) as f32 * (1.0 - a) / (1.0 + a)).max(64.0),
                st: vec![[0.0; 8]; M_LOW],
                p: 0,
                // A 4th-order Butterworth, in two sections.
                lp: [Bq::lowpass(fc, 1.0 / 1.8477590650225735), Bq::lowpass(fc, 1.0 / 0.7653668647301796)],
                dl: vec![0.0; LOW_MASK + 1],
                w: 0,
            }
        };
        // The drift's filter: a 2nd-order Butterworth low-pass at 3 Hz.
        let t = (std::f64::consts::PI * 3.0 / srf as f64).tan();
        let c3 = 1.0 / t;
        let n = 1.0 / (c3 * c3 + std::f64::consts::SQRT_2 * c3 + 1.0);
        SpringTank {
            sr: srf,
            low: [low(0), low(1), low(2)],
            hs: vec![[0.0; 4]; M_HIGH],
            hdl: [vec![0.0; HIGH_MASK + 1], vec![0.0; HIGH_MASK + 1], vec![0.0; HIGH_MASK + 1]],
            hw: 0,
            hlen: [(SPRINGS[0].2 * srf / 2.3).max(64.0), (SPRINGS[1].2 * srf / 2.3).max(64.0), (SPRINGS[2].2 * srf / 2.3).max(64.0)],
            dc: [(0.0, 0.0); 3],
            decay: 0.0,
            bright: 0.0,
            wobble: 0.0,
            smooth: 1.0 - (1.0 - 44.1 / srf).powi(SUB as i32),
            lcg: 0,
            nz: [[0.0; 2]; 3],
            nc: [n as f32, (2.0 * (1.0 - c3 * c3) * n) as f32, ((c3 * c3 - std::f64::consts::SQRT_2 * c3 + 1.0) * n) as f32],
        }
    }

    pub fn clear(&mut self) {
        let sr = self.sr;
        let (d, b, w) = (self.decay, self.bright, self.wobble);
        *self = SpringTank::new(sr);
        self.decay = d;
        self.bright = b;
        self.wobble = w;
    }

    /// One block: mono in, stereo out.
    pub fn process(&mut self, input: &[f32; SUB], out: &mut [[f32; SUB]; 2], decay: f32, bright: f32, wobble: f32) {
        self.decay += (decay - self.decay) * self.smooth;
        self.bright += (bright - self.bright) * self.smooth;
        self.wobble += (wobble - self.wobble) * self.smooth;
        // Loop gain for a loop of td seconds to decay 60 dB in `decay`
        // seconds. Negative, as in a real spring, and never above 0.96.
        let mut g = [0.0f32; 3];
        for (s, gs) in g.iter_mut().enumerate() {
            *gs = if self.decay > 1e-6 { 10f32.powf(-3.0 * SPRINGS[s].2 / self.decay).min(0.96) } else { 0.0 };
        }
        // The drift: three noises through the slow filter, in samples.
        let mut drift = [[0.0f32; SUB]; 3];
        let scale = 600.0 * self.wobble;
        for i in 0..SUB {
            // The same three draws a sample, in the same order.
            let t0 = 1103515245i32.wrapping_mul(self.lcg.wrapping_add(12345));
            let t1 = 1103515245i32.wrapping_mul(t0.wrapping_add(12345));
            self.lcg = 1103515245i32.wrapping_mul(t1.wrapping_add(12345));
            let noise = [t0, t1, self.lcg];
            for s in 0..3 {
                let z = &mut self.nz[s];
                let w = 4.656613e-10 * noise[s] as f32 - self.nc[1] * z[0] - self.nc[2] * z[1];
                drift[s][i] = (w + 2.0 * z[0] + z[1]) * self.nc[0] * scale;
                z[1] = z[0];
                z[0] = w;
            }
        }

        // ---- low chirps: one spring at a time, K samples to a step ------
        let mut ylow = [[0.0f32; SUB]; 3];
        for s in 0..3 {
            let lo = &mut self.low[s];
            let mut x = [0.0f32; SUB];
            // What comes round the loop is at least 64 samples old, so the
            // whole block's feedback is already known.
            for i in 0..SUB {
                let d = (lo.len + drift[s][i]).max(SUB as f32 + 1.0);
                let di = (d as usize).min(8193);
                let f = d - d.floor();
                let at = lo.w + i;
                let a = lo.dl[(at.wrapping_sub(di + 1)) & LOW_MASK];
                let b = lo.dl[(at.wrapping_sub(di + 2)) & LOW_MASK];
                x[i] = input[i] - g[s] * (a * (1.0 - f) + b * f);
            }
            let (k, a, c) = (lo.k, lo.a, lo.c);
            let mut pos = 0;
            while pos < SUB {
                let m = k.min(SUB - pos);
                let mut idx = [0usize; 8];
                for (i, v) in idx.iter_mut().enumerate().take(m) {
                    *v = (lo.p + i) % k;
                }
                let xs = &mut x[pos..pos + m];
                for st in lo.st.iter_mut() {
                    for i in 0..m {
                        let d = st[idx[i]];
                        let xi = xs[i];
                        st[idx[i]] = xi - a * d;
                        xs[i] = a * xi + c * d;
                    }
                }
                lo.p = (lo.p + m) % k;
                pos += m;
            }
            for i in 0..SUB {
                let y = lo.lp[0].next(x[i]);
                let y = lo.lp[1].next(y);
                lo.dl[(lo.w + i) & LOW_MASK] = y;
                ylow[s][i] = y;
            }
            lo.w = (lo.w + SUB) & LOW_MASK;
        }

        // ---- high chirps: the three springs side by side ----------------
        const A: f32 = -0.6;
        const C: f32 = 1.0 - A * A;
        const A2: f32 = A * A;
        const A3: f32 = A * A * A;
        const A4: f32 = A * A * A * A;
        let gh = [0.95 * g[0], 0.95 * g[1], 0.95 * g[2], 0.0];
        let mut yhigh = [[0.0f32; SUB]; 3];
        for i in 0..SUB {
            let mut x = [0.0f32; 4];
            for s in 0..3 {
                let d = (self.hlen[s] + drift[s][i] * 0.4).max(SUB as f32 + 1.0);
                let di = (d as usize).min(4097);
                let f = d - d.floor();
                let at = self.hw + i;
                let a = self.hdl[s][(at.wrapping_sub(di + 1)) & HIGH_MASK];
                let b = self.hdl[s][(at.wrapping_sub(di + 2)) & HIGH_MASK];
                x[s] = input[i] - gh[s] * (a * (1.0 - f) + b * f);
            }
            for grp in self.hs.chunks_exact_mut(4) {
                let (s0, s1, s2, s3) = (grp[0], grp[1], grp[2], grp[3]);
                let mut n = [[0.0f32; 4]; 4];
                let mut xo = [0.0f32; 4];
                for l in 0..4 {
                    // y = a x + (1 - a^2) s for each stage; the four are
                    // worked out from the group's input at once.
                    let p0 = C * s0[l];
                    let p1 = A * p0 + C * s1[l];
                    let p2 = A * p1 + C * s2[l];
                    let p3 = A * p2 + C * s3[l];
                    let x0 = x[l];
                    let x1 = A * x0 + p0;
                    let x2 = A2 * x0 + p1;
                    let x3 = A3 * x0 + p2;
                    xo[l] = A4 * x0 + p3;
                    n[0][l] = x0 - A * s0[l];
                    n[1][l] = x1 - A * s1[l];
                    n[2][l] = x2 - A * s2[l];
                    n[3][l] = x3 - A * s3[l];
                }
                grp.copy_from_slice(&n);
                x = xo;
            }
            for s in 0..3 {
                self.hdl[s][(self.hw + i) & HIGH_MASK] = x[s];
                yhigh[s][i] = x[s];
            }
        }
        self.hw = (self.hw + SUB) & HIGH_MASK;

        // ---- each spring's two parts, the DC blocker, and the spread ----
        let lvl = self.bright * 0.25;
        for i in 0..SUB {
            let mut o = [0.0f32; 3];
            for s in 0..3 {
                let x = ylow[s][i] + yhigh[s][i] * lvl;
                let (x1, y1) = self.dc[s];
                let y = x - x1 + 0.995 * y1;
                self.dc[s] = (x, if y.abs() < 1e-30 { 0.0 } else { y });
                o[s] = y;
            }
            out[0][i] = o[0] * 0.8 + o[1] * 0.2 + o[2] * 0.5;
            out[1][i] = o[0] * 0.2 + o[1] * 0.8 + o[2] * 0.5;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::faust;

    /// The hand-written tank against the one Faust generates, with the
    /// wobble off so that both stand still: the same impulse response.
    #[test]
    fn matches_the_generated_tank() {
        for sr in [48000.0f32, 44100.0] {
            let mut a = SpringTank::new(sr);
            let mut b = faust::Spring::new(sr);
            let zero = [0.0f32; SUB];
            let mut oa = [[0.0f32; SUB]; 2];
            let mut ob = [[0.0f32; SUB]; 2];
            // Let the smoothed controls settle.
            for _ in 0..(2.0 * sr / SUB as f32) as usize {
                a.process(&zero, &mut oa, 2.5, 0.3, 0.0);
                b.process(&zero, &mut ob, 2.5, 0.3, 0.0);
            }
            let mut imp = zero;
            imp[0] = 1.0;
            let (mut err, mut pow) = (0.0f64, 0.0f64);
            for k in 0..(1.5 * sr / SUB as f32) as usize {
                let x = if k == 0 { &imp } else { &zero };
                a.process(x, &mut oa, 2.5, 0.3, 0.0);
                b.process(x, &mut ob, 2.5, 0.3, 0.0);
                for ch in 0..2 {
                    for i in 0..SUB {
                        err += ((oa[ch][i] - ob[ch][i]) as f64).powi(2);
                        pow += (ob[ch][i] as f64).powi(2);
                    }
                }
            }
            assert!(pow > 1e-4, "the reference tank is silent at {} Hz", sr);
            let rel = 10.0 * (err / pow).log10();
            assert!(rel < -60.0, "at {} Hz the two tanks differ by {:.1} dB", sr, rel);
        }
    }
}
