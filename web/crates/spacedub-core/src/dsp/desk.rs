//! The desk: channel strips, tape echo, spring, chamber, room tone, the
//! outside voices and the desk's output. A port of the SynthDefs in
//! `engine/desk.scd`. Nothing here is a safety limit: every signal leaves
//! through the master bus.

use super::faust;
use super::spring::SpringTank;
use super::ugens::*;
use crate::events::{ctl, NewsExtra};
use crate::prng::Xo;
use std::f64::consts::PI;

pub type Stereo = [[f32; SUB]; 2];
pub const ZERO: Stereo = [[0.0; SUB]; 2];

fn krate(sr: f32) -> f32 {
    sr / SUB as f32
}

// ---- the strip ----------------------------------------------------------

/// One channel strip: the duck, the low shelf, the sweepable high-pass,
/// the phaser, fader and mute, and three sends.
pub struct Strip {
    /// `x_listen_ripple`: the bass's level, which moves the phaser's
    /// notches up by as much as a third (the chords' strips; 0 elsewhere).
    pub rip: f32,
    duck: Env,
    duck_on: bool,
    shelf_lag: Lag,
    shelf: [Biquad; 2],
    hpf_lag: Lag,
    use_lag: Lag,
    hp1: [Biquad; 2],
    hp2: [Biquad; 2],
    use_r: Ramp,
    // phaser
    ph_lfo: [f64; 2],
    ph_k: [Ramp64; 2],
    ph_ap: [[Fos; 6]; 2],
    ph_f1: [Fos; 2],
    ph_f2: [Fos; 2],
    ph_s: [[Sos; 2]; 2],
    ph_co: [[Ramp64; 16]; 2],
    ph_fb_lag: Lag,
    ph_lag: Lag,
    ph_r: Ramp,
    ph_g: Ramp,
    post_lag: Lag,
    mute_lag: Lag,
    post_r: Ramp,
    pre_lag: Lag,
    pre_r: Ramp,
    ride_lag: Lag,
    ride_r: Ramp,
    send_lag: [Lag; 3],
    send_r: [Ramp; 3],
    /// Blocks left to run after the input has gone quiet.
    tail: u32,
    pub asleep: bool,
}

/// A value that moves in a straight line across a block, in `f64`.
#[derive(Clone, Copy, Default)]
struct Ramp64 {
    cur: f64,
    step: f64,
    init: bool,
}
impl Ramp64 {
    #[inline]
    fn target(&mut self, x: f64) {
        if !self.init {
            self.init = true;
            self.cur = x;
            self.step = 0.0;
        } else {
            self.step = (x - self.cur) / SUB as f64;
        }
    }
    #[inline]
    fn next(&mut self) -> f64 {
        self.cur += self.step;
        self.cur
    }
}

impl Strip {
    pub fn new(sr: f32) -> Strip {
        let kr = krate(sr);
        Strip {
            rip: 0.0,
            duck: Env::default(),
            duck_on: false,
            shelf_lag: Lag::new(0.1, kr),
            shelf: [Biquad::default(); 2],
            hpf_lag: Lag::new(0.08, kr),
            use_lag: Lag::new(0.05, kr),
            hp1: [Biquad::default(); 2],
            hp2: [Biquad::default(); 2],
            use_r: Ramp::default(),
            ph_lfo: [0.0, 0.25],
            ph_k: [Ramp64::default(); 2],
            ph_ap: [[Fos::default(); 6]; 2],
            ph_f1: [Fos::default(); 2],
            ph_f2: [Fos::default(); 2],
            ph_s: [[Sos::default(); 2]; 2],
            ph_co: [[Ramp64::default(); 16]; 2],
            ph_fb_lag: Lag::new(0.1, kr),
            ph_lag: Lag::new(0.1, kr),
            ph_r: Ramp::default(),
            ph_g: Ramp::default(),
            post_lag: Lag::new(0.03, kr),
            mute_lag: Lag::new(0.008, kr),
            post_r: Ramp::default(),
            pre_lag: Lag::new(0.03, kr),
            pre_r: Ramp::default(),
            ride_lag: Lag::new(0.06, kr),
            ride_r: Ramp::default(),
            send_lag: [Lag::new(0.02, kr); 3],
            send_r: [Ramp::default(); 3],
            tail: 0,
            asleep: true,
        }
    }

    /// How open the strip is (its mute and the conductor's ride, not its
    /// fader), as of the block before: for the machines that listen to
    /// what comes into it, which hear nothing of a strip that is cut or
    /// faded out.
    pub fn open(&self) -> f32 {
        (self.mute_lag.y * self.ride_lag.y) as f32
    }

    /// The kick has landed: down in 5 ms, held for 50, back over a fifth
    /// of a second.
    pub fn duck(&mut self) {
        self.duck = Env::new(&[0.0, 1.0, 1.0, 0.0], &[0.005, 0.05, 0.2], &[Curve::Lin, Curve::Lin, Curve::Sine]);
        self.duck_on = true;
    }

    fn clear(&mut self) {
        for c in 0..2 {
            self.shelf[c].clear();
            self.hp1[c].clear();
            self.hp2[c].clear();
            for a in self.ph_ap[c].iter_mut() {
                a.clear();
            }
            self.ph_f1[c].clear();
            self.ph_f2[c].clear();
            self.ph_s[c][0].clear();
            self.ph_s[c][1].clear();
        }
    }

    /// One block. `c` is this strip's controls. The dry signal is added
    /// to `desk`, the sends to `sends` (echo, spring, chamber). `live`
    /// says whether anything wrote to the input this block.
    pub fn process(&mut self, input: &Stereo, live: bool, c: &[f32], desk: &mut Stereo, sends: &mut [Stereo; 3], sr: f32) {
        // The controls move whether or not the strip is running.
        let shelf = self.shelf_lag.next(clipf(c[ctl::S_SHELF], 0.0, 6.0));
        let hpf_hz = self.hpf_lag.next(clipf(c[ctl::S_HPF], 20.0, 8000.0));
        let use_hpf = self.use_lag.next(if hpf_hz > 21.0 { 1.0 } else { 0.0 });
        let g = self.ph_fb_lag.next(clipf(c[ctl::S_PH_FB], 0.0, 0.7));
        let phaser = self.ph_lag.next(clipf(c[ctl::S_PHASER], 0.0, 1.0));
        let post = self.post_lag.next(clipf(c[ctl::S_FADER], 0.0, 4.0)) * self.mute_lag.next(1.0 - clipf(c[ctl::S_MUTE], 0.0, 1.0));
        let pre = self.pre_lag.next(clipf(c[ctl::S_PRE], 0.0, 1.0));
        let ride = self.ride_lag.next(clipf(c[ctl::S_RIDE], 0.0, 1.0));
        let mut snd = [0.0f32; 3];
        for (j, s) in snd.iter_mut().enumerate() {
            *s = self.send_lag[j].next(clipf(c[ctl::S_SEND + j] + clipf(c[ctl::S_THROW + j], 0.0, 1.0) * c[ctl::S_THROW_LVL], 0.0, 2.0));
        }
        let rate = clipf(c[ctl::S_PH_RATE], 0.02, 4.0);
        // The phaser's LFO turns whether or not anything is heard.
        let lfo0 = self.ph_lfo;
        for p in self.ph_lfo.iter_mut() {
            *p += (rate * SUB as f32 / sr) as f64;
            *p -= p.floor();
        }

        // Asleep until something arrives; awake until it has died away.
        if live {
            self.tail = (0.6 * krate(sr)) as u32 + 2;
            self.asleep = false;
        } else if self.asleep {
            // The duck's time runs on while the strip sleeps, as in the
            // SuperCollider engine: a kick that landed on a silent strip
            // used to dip the strip's next note, whenever that came.
            if self.duck_on {
                for _ in 0..SUB {
                    self.duck.next(sr);
                }
                if self.duck.done {
                    self.duck_on = false;
                }
            }
            self.use_r.snap(use_hpf);
            self.ph_r.snap(phaser);
            self.post_r.snap(post);
            self.pre_r.snap(pre);
            self.ride_r.snap(ride);
            for j in 0..3 {
                self.send_r[j].snap(snd[j]);
            }
            self.ph_g.snap(if g > 0.0005 { g } else { 0.0 });
            self.ph_k[0].init = false;
            self.ph_k[1].init = false;
            return;
        } else {
            self.tail = self.tail.saturating_sub(1);
            if self.tail == 0 {
                self.asleep = true;
                self.clear();
            }
        }

        self.use_r.target(use_hpf);
        self.ph_r.target(phaser);
        self.post_r.target(post);
        self.pre_r.target(pre);
        self.ride_r.target(ride);
        for j in 0..3 {
            self.send_r[j].target(snd[j]);
        }
        let duck_amt = clipf(c[ctl::S_DUCK_AMT], 0.0, 0.68);
        let shelf_on = shelf > 1e-4;
        if shelf_on {
            let co = blowshelf(80.0, 1.0, shelf, sr);
            self.shelf[0].target(co);
            self.shelf[1].target(co);
        }
        let hp_on = use_hpf > 1e-5 || self.use_r.cur > 1e-5;
        if hp_on {
            let a = bhipass(hpf_hz, 1.0 / 0.541, sr);
            let b = bhipass(hpf_hz, 1.0 / 1.307, sr);
            for ch in 0..2 {
                self.hp1[ch].target(a);
                self.hp2[ch].target(b);
            }
        }
        // The phaser: six all-pass stages swept by a slow LFO, a quarter
        // turn apart on the two sides, mixed half and half with the dry
        // signal. With feedback the closed loop is worked out, as in
        // desk.scd: the six stages, then a filter with the loop's poles.
        let ph_on = phaser > 1e-4 || self.ph_r.cur > 1e-4;
        let fb_on = g > 0.0005;
        if ph_on {
            let r = (g.max(0.000001) as f64).powf(1.0 / 6.0);
            for ch in 0..2 {
                let hz = linexp(fast_sin(self.ph_lfo[ch]), -1.0, 1.0, 350.0, 2600.0) * (1.0 + 0.35 * self.rip);
                let k = (PI * hz as f64 / sr as f64).tan();
                let k = (k - 1.0) / (k + 1.0);
                if !self.ph_k[ch].init {
                    // Start from where the sweep was a block ago.
                    let hz0 = linexp(fast_sin(lfo0[ch]), -1.0, 1.0, 350.0, 2600.0) * (1.0 + 0.35 * self.rip);
                    let k0 = (PI * hz0 as f64 / sr as f64).tan();
                    self.ph_k[ch].target((k0 - 1.0) / (k0 + 1.0));
                }
                self.ph_k[ch].target(k);
                if fb_on {
                    let kk = k;
                    let co = &mut self.ph_co[ch];
                    let d1 = 1.0 - (r * kk);
                    let d2 = 1.0 + (r * kk);
                    co[0].target(1.0 / d1);
                    co[1].target(kk / d1);
                    co[2].target((r - kk) / d1);
                    co[3].target(1.0 / d2);
                    co[4].target(kk / d2);
                    co[5].target(-(kk + r) / d2);
                    // The poles at a sixth and a third of a turn.
                    for (n, cc) in [0.5f64, -0.5].iter().enumerate() {
                        let a0 = 1.0 - (2.0 * r * kk * cc) + (r * r * kk * kk);
                        let a1 = 2.0 * ((kk * (1.0 + (r * r))) - (r * cc * (1.0 + (kk * kk))));
                        let a2 = (kk * kk) - (2.0 * r * kk * cc) + (r * r);
                        let b = 6 + n * 5;
                        co[b].target(1.0 / a0);
                        co[b + 1].target((2.0 * kk) / a0);
                        co[b + 2].target((kk * kk) / a0);
                        co[b + 3].target(-a1 / a0);
                        co[b + 4].target(-a2 / a0);
                    }
                } else {
                    for c in self.ph_co[ch].iter_mut() {
                        c.init = false;
                    }
                }
            }
        } else {
            self.ph_k[0].init = false;
            self.ph_k[1].init = false;
        }
        let gg = if fb_on { g } else { 0.0 };
        self.ph_g.target(gg);

        for i in 0..SUB {
            let duck = if self.duck_on {
                let d = self.duck.next(sr);
                if self.duck.done {
                    self.duck_on = false;
                }
                1.0 - d * duck_amt
            } else {
                1.0
            };
            let use_h = self.use_r.next();
            let ph = self.ph_r.next();
            let post_g = self.post_r.next();
            let pre_g = self.pre_r.next();
            let ride_g = self.ride_r.next();
            let s0 = self.send_r[0].next();
            let s1 = self.send_r[1].next();
            let s2 = self.send_r[2].next();
            let gfb = self.ph_g.next();
            for ch in 0..2 {
                let mut sig = input[ch][i] * duck;
                if shelf_on {
                    sig = self.shelf[ch].next(sig);
                }
                if hp_on {
                    let f = self.hp2[ch].next(self.hp1[ch].next(sig));
                    sig = (f * use_h) + (sig * (1.0 - use_h));
                }
                if ph_on {
                    let k = self.ph_k[ch].next();
                    let mut ap = sig as f64;
                    for a in self.ph_ap[ch].iter_mut() {
                        ap = a.next(ap, k, 1.0, -k);
                    }
                    if fb_on {
                        let co = &mut self.ph_co[ch];
                        let mut v = [0.0f64; 16];
                        for (x, c) in v.iter_mut().zip(co.iter_mut()) {
                            *x = c.next();
                        }
                        let mut res = self.ph_f1[ch].next(ap, v[0], v[1], v[2]);
                        res = self.ph_f2[ch].next(res, v[3], v[4], v[5]);
                        res = self.ph_s[ch][0].next(res, v[6], v[7], v[8], v[9], v[10]);
                        res = self.ph_s[ch][1].next(res, v[11], v[12], v[13], v[14], v[15]);
                        ap = res;
                    }
                    let wet = (sig + (ap as f32 * (1.0 + gfb))) * 0.7 * (1.0 - gfb).sqrt();
                    sig += (wet - sig) * ph;
                }
                let post = sig * post_g;
                // Sends follow the fader and the mute, unless "pre".
                let src = (sig * pre_g) + (post * (1.0 - pre_g));
                desk[ch][i] += post * ride_g;
                sends[0][ch][i] += src * s0;
                sends[1][ch][i] += src * s1;
                sends[2][ch][i] += src * s2;
            }
        }
    }
}

// ---- tape echo ----------------------------------------------------------

/// One head, mono. In the loop: the delay, a high-pass and a low-pass so
/// each repeat gets thinner and darker, a DC blocker, and saturation.
pub struct Echo {
    in_hp: Biquad,
    delay: Delay,
    loop_prev: [f32; SUB],
    g_lag: Lag,
    g_r: Ramp,
    t1: Lag,
    t2: Lag,
    r1: Lag,
    r2: Lag,
    wow1: LfNoise,
    wow_sin: Sine,
    flut: LfNoise,
    d_r: Ramp,
    d2_r: Ramp,
    hp: Biquad,
    lp: Biquad,
    dc: LeakDc,
    hp2: Biquad,
    lp2: Biquad,
    dc2: LeakDc,
    ap: [Allpass; 2],
    h2_lag: Lag,
    w_lag: Lag,
    h2_r: Ramp,
    w_r: Ramp,
    smear: f32,
    // The frequency shifter in the loop.
    sh_a: [Sos; 4],
    sh_b: [Sos; 4],
    sh_a1: f64,
    sh_phase: f64,
    sh_hz: Lag,
    sh_hz_r: Ramp,
    sh_on: Lag,
    sh_on_r: Ramp,
    sh_hp: Biquad,
    sh_live: bool,
    // Ping-pong (`echo.pingpong`): the second head, on the right, and the
    // loop through it. The tape's age (`x_tape_age`): the right side's
    // low-pass, and a snag.
    pp_lag: Lag,
    pp_r: Ramp,
    delay_r: Delay,
    loop_prev_r: [f32; SUB],
    dr_r: Ramp,
    hp_r: Biquad,
    lp_r: Biquad,
    dc_r: LeakDc,
    pp_live: bool,
    age_lag: Lag,
    age_lp: Biquad,
    snag_id: f32,
    snag: Env,
    // The first repeat on the other side (`echo.pingpong_cross`): how
    // loud each side of the send is.
    cross_l: Amplitude,
    cross_r: Amplitude,
    cross_live: bool,
    // The backwards ghost (`x_tape_ghost`): what the loop has played, and
    // how far into a ghost we are, in samples (under 0: none).
    ghost: Delay,
    /// Whether the ghost's tape was being kept in the last block.
    ghost_kept: bool,
    ghost_id: f32,
    ghost_at: f32,
    ghost_len: f32,
    ghost_lvl: Lag,
    ghost_r: Ramp,
    sr: f32,
}

/// Olli Niemitalo's pair of all-pass chains: their outputs are a quarter
/// turn apart from about a five-hundredth of the sample rate up. The first
/// chain is read one sample late.
const HILBERT_A: [f64; 4] = [0.6923878, 0.9360654322959, 0.9882295226860, 0.9987488452737];
const HILBERT_B: [f64; 4] = [0.4021921162426, 0.8561710882420, 0.9722909545651, 0.9952884791278];

impl Echo {
    pub fn new(sr: f32, rng: &mut Xo) -> Echo {
        let kr = krate(sr);
        Echo {
            in_hp: Biquad::default(),
            delay: Delay::new(2.7, sr),
            loop_prev: [0.0; SUB],
            g_lag: Lag::new(0.08, kr),
            g_r: Ramp::default(),
            t1: Lag::new(0.4, kr),
            t2: Lag::new(0.4, kr),
            r1: Lag::new(0.3, kr),
            r2: Lag::new(0.3, kr),
            wow1: LfNoise::new(rng),
            wow_sin: Sine::default(),
            flut: LfNoise::new(rng),
            d_r: Ramp::default(),
            d2_r: Ramp::default(),
            hp: Biquad::default(),
            lp: Biquad::default(),
            dc: LeakDc::new(0.999, sr),
            hp2: Biquad::default(),
            lp2: Biquad::default(),
            dc2: LeakDc::new(0.999, sr),
            ap: [Allpass::new(0.0113, 0.04, sr), Allpass::new(0.0171, 0.04, sr)],
            h2_lag: Lag::new(0.1, kr),
            w_lag: Lag::new(0.1, kr),
            h2_r: Ramp::default(),
            w_r: Ramp::default(),
            smear: -1.0,
            sh_a: [Sos::default(); 4],
            sh_b: [Sos::default(); 4],
            sh_a1: 0.0,
            sh_phase: 0.0,
            sh_hz: Lag::new(0.1, kr),
            sh_hz_r: Ramp::default(),
            sh_on: Lag::new(0.05, kr),
            sh_on_r: Ramp::default(),
            sh_hp: Biquad::default(),
            sh_live: false,
            pp_lag: Lag::new(0.1, kr),
            pp_r: Ramp::default(),
            delay_r: Delay::new(2.7, sr),
            loop_prev_r: [0.0; SUB],
            dr_r: Ramp::default(),
            hp_r: Biquad::default(),
            lp_r: Biquad::default(),
            dc_r: LeakDc::new(0.999, sr),
            pp_live: false,
            age_lag: Lag::new(0.1, kr),
            age_lp: Biquad::default(),
            snag_id: 0.0,
            snag: Env::default(),
            cross_l: Amplitude::new(0.005, 0.05, sr),
            cross_r: Amplitude::new(0.005, 0.05, sr),
            cross_live: false,
            ghost: Delay::new(4.3, sr),
            ghost_kept: false,
            ghost_id: 0.0,
            ghost_at: -1.0,
            ghost_len: 0.0,
            ghost_lvl: Lag::new(0.1, kr),
            ghost_r: Ramp::default(),
            sr,
        }
    }
    /// `chamber` is the chamber's send: the backwards ghost goes there.
    /// True when a ghost was put on it.
    pub fn process(&mut self, input: &Stereo, c: &[f32], out: &mut Stereo, chamber: &mut Stereo, rng: &mut Xo) -> bool {
        let sr = self.sr;
        let kr = krate(sr);
        let cdur = SUB as f32 / sr;
        self.in_hp.target(hpf(clipf(c[ctl::E_IN_HPF], 20.0, 2000.0), sr));
        let g = self.g_lag.next(clipf(c[ctl::E_FB], 0.0, 1.3).max(clipf(c[ctl::E_RUNAWAY], 0.0, 1.0) * clipf(c[ctl::E_RUN_FB], 0.0, 2.0)));
        self.g_r.target(g);
        let smear = clipf(c[ctl::E_SMEAR], 0.01, 3.0);
        if smear != self.smear {
            self.smear = smear;
            self.t1.set_time(smear, kr);
            self.t2.set_time(smear, kr);
        }
        // Moving the time bends the pitch of what is in the loop, as
        // moving a tape head does.
        let mut t = self.t2.next(self.t1.next(clipf(c[ctl::E_TIME], 0.03, 2.0)));
        // A snag of the tape (`x_tape_age`): the head falls behind over
        // 90 ms and catches up in 50, so the pitch dips and comes back.
        if c[ctl::TP_SNAG_ID] != self.snag_id {
            self.snag_id = c[ctl::TP_SNAG_ID];
            self.snag = Env::new(&[0.0, 1.0, 0.0], &[0.09, 0.05], &[Curve::Lin]);
        }
        if !self.snag.done {
            t += self.snag.next(kr) * clipf(c[ctl::TP_SNAG_AMT], 0.0, 0.05);
        }
        // Ping-pong (`echo.pingpong`): a second head that hears the first
        // and is on the right, and the loop closed through it. At 0 none
        // of it runs and the loop is the single head's, as it was.
        let pp = self.pp_lag.next(clipf(c[ctl::EC_PINGPONG], 0.0, 1.0));
        let ponging = pp > 1e-4 || self.pp_r.cur > 1e-4;
        if ponging {
            if !self.pp_live {
                self.pp_live = true;
                self.delay_r.clear();
                self.loop_prev_r = [0.0; SUB];
                self.hp_r = Biquad::default();
                self.lp_r = Biquad::default();
                self.dr_r = Ramp::default();
            }
            self.pp_r.target(pp);
        } else if self.pp_live {
            self.pp_live = false;
            self.pp_r.snap(0.0);
        }
        // The first repeat on the other side (`echo.pingpong_cross`, from
        // 0.3 of the ping-pong up and all of it at 0.6): what of the send
        // is on the left goes to the second head, the one on the right,
        // so a hit on the left is answered from the right first. How far
        // left the send is, is read from how loud its two sides are.
        let thr = clipf((pp - 0.3) / 0.3, 0.0, 1.0) * clipf(c[ctl::EC_CROSS], 0.0, 1.0);
        let crossing = ponging && thr > 1e-4;
        if crossing && !self.cross_live {
            self.cross_l.y = 0.0;
            self.cross_r.y = 0.0;
        }
        self.cross_live = crossing;
        // (The tape's age: the right side up to a fifth duller.)
        let old = self.age_lag.next(clipf(c[ctl::TP_AGE], 0.0, 1.0));
        if old > 1e-4 {
            self.age_lp.target(lpf(clipf(c[ctl::E_HI], 300.0, 12000.0) * 0.8, sr));
        }
        // The backwards ghost (`x_tape_ghost`, a part of the tape's age):
        // the last half bar the loop played, read backwards into the
        // chamber, 12 dB down at full. The sequencer starts one half a
        // bar before a throw into the echo.
        let ghost_lvl = self.ghost_lvl.next(0.25 * clipf(c[ctl::TP_AGE], 0.0, 1.0) * clipf(c[ctl::TP_GHOST], 0.0, 1.0));
        let keeping = ghost_lvl > 1e-5;
        // (Kept again after a time at rest: what is on it is from the
        // last time the dial was up, and a ghost in the first two
        // seconds read that back.)
        if keeping && !self.ghost_kept {
            self.ghost.clear();
        }
        self.ghost_kept = keeping;
        if c[ctl::TP_GHOST_ID] != self.ghost_id {
            self.ghost_id = c[ctl::TP_GHOST_ID];
            if keeping {
                self.ghost_at = 0.0;
                self.ghost_len = clipf(c[ctl::TP_GHOST_LEN], 0.1, 2.1) * sr;
                self.ghost_r.snap(0.0);
            }
        }
        let ghosting = self.ghost_at >= 0.0;
        if ghosting {
            // In over 30 ms and out over 30.
            let edge = 0.03 * sr;
            let mid = self.ghost_at + (SUB as f32 * 0.5);
            self.ghost_r.target(ghost_lvl * clipf(mid / edge, 0.0, 1.0).min(clipf((self.ghost_len - mid) / edge, 0.0, 1.0)));
        }
        let wow = c[ctl::E_WOW];
        let md = 1.0 + (self.wow1.step2(0.6, kr, rng) * 0.004 * wow) + (self.wow_sin.next(0.9, 1.0 / kr) * 0.0015 * wow) + (self.flut.step2(11.0, kr, rng) * 0.0008 * c[ctl::E_FLUTTER]);
        // The loop comes back one control block late: take that off.
        let d = clipf((t * md) - cdur, 0.005, 2.5);
        let ratio = self.r2.next(self.r1.next(clipf(c[ctl::E_RATIO2], 0.25, 2.0)));
        let d2 = clipf((t * ratio * md) - cdur, 0.005, 2.5);
        self.d_r.target(d * sr);
        self.d2_r.target(d2 * sr);
        let lo = hpf(clipf(c[ctl::E_LO], 20.0, 2000.0), sr);
        let hi = lpf(clipf(c[ctl::E_HI], 300.0, 12000.0), sr);
        if ponging {
            self.dr_r.target(clipf(t * md, 0.005, 2.5) * sr);
            self.hp_r.target(lo);
            self.lp_r.target(lpf(clipf(c[ctl::E_HI], 300.0, 12000.0) * 0.88, sr));
        }
        let mut loop_now_r = [0.0f32; SUB];
        self.hp.target(lo);
        self.lp.target(hi);
        let h2 = self.h2_lag.next(clipf(c[ctl::E_HEAD2], 0.0, 1.0));
        let head2 = h2 > 1e-4 || self.h2_r.cur > 1e-4;
        if head2 {
            self.hp2.target(lo);
            self.lp2.target(hi);
        }
        self.h2_r.target(h2);
        self.w_r.target(self.w_lag.next(clipf(c[ctl::E_WIDTH], 0.0, 1.0)));
        let drive = clipf(c[ctl::E_DRIVE], 1.0, 16.0);
        // The frequency shifter (`echo.shift_hz`): every repeat comes back
        // some Hertz higher or lower than the one before. Single sideband:
        // two all-pass chains a quarter turn apart, each times one of a
        // pair of oscillators a quarter turn apart. What is shifted is
        // high-passed at 140 Hz, so a shift down cannot walk the repeats
        // into the sub. At 0 none of it runs and the loop is as it was.
        let shift = clipf(c[ctl::E_SHIFT], -40.0, 40.0);
        let sh_hz = self.sh_hz.next(shift);
        let sh_on = self.sh_on.next(if shift.abs() > 0.05 { 1.0 } else { 0.0 });
        let shifting = sh_on > 0.0 || self.sh_on_r.cur > 0.0;
        if shifting {
            self.sh_hz_r.target(sh_hz);
            self.sh_on_r.target(sh_on);
            if !self.sh_live {
                self.sh_live = true;
                self.sh_hp = Biquad::new(hpf(140.0, sr));
            }
        } else if self.sh_live {
            self.sh_live = false;
            self.sh_a = [Sos::default(); 4];
            self.sh_b = [Sos::default(); 4];
            self.sh_a1 = 0.0;
            self.sh_hz_r.snap(sh_hz);
            self.sh_on_r.snap(0.0);
        }
        let mut loop_now = [0.0f32; SUB];
        for i in 0..SUB {
            // 12 dB of gain into the soft clip: the sends hit the machine
            // hard.
            let mut x = (self.in_hp.next((input[0][i] + input[1][i]) * 0.5) * 4.0).tanh();
            let g = self.g_r.next();
            let ppv = if ponging { self.pp_r.next() } else { 0.0 };
            let mut over = 0.0;
            if crossing {
                let (el, er) = (self.cross_l.next(input[0][i]), self.cross_r.next(input[1][i]));
                over = x * thr * clipf(1.6 * (el - er) / (el + er + 1e-5), 0.0, 1.0);
                x -= over;
            }
            if ponging {
                let lp = self.loop_prev[i];
                self.delay.write(x + (lp + (self.loop_prev_r[i] - lp) * ppv) * g);
            } else {
                self.delay.write(x + self.loop_prev[i] * g);
            }
            let ds = self.d_r.next();
            let mut y = self.delay.tap_c(ds);
            y = self.lp.next(self.hp.next(y));
            if shifting {
                let (mut ya, mut yb) = (y as f64, y as f64);
                for (s, a) in self.sh_a.iter_mut().zip(HILBERT_A) {
                    ya = s.next(ya, a * a, 0.0, -1.0, 0.0, a * a);
                }
                for (s, a) in self.sh_b.iter_mut().zip(HILBERT_B) {
                    yb = s.next(yb, a * a, 0.0, -1.0, 0.0, a * a);
                }
                let late = std::mem::replace(&mut self.sh_a1, ya);
                let p = self.sh_phase;
                self.sh_phase += (self.sh_hz_r.next() / sr) as f64;
                self.sh_phase -= self.sh_phase.floor();
                let q = p + 0.25;
                let sh = (late as f32 * fast_sin(q - q.floor())) + (yb as f32 * fast_sin(p));
                let sh = self.sh_hp.next(sh);
                y += (sh - y) * self.sh_on_r.next();
            }
            y = self.dc.next(y);
            y = (y * drive).tanh() / drive;
            loop_now[i] = y;
            let y = sanitize(y);
            // The loop is mono. Two short all-passes, different on each
            // side, spread the repeats.
            let w = self.w_r.next();
            let wl = self.ap[0].next(y);
            let wr = self.ap[1].next(y);
            let mut l = y + (wl - y) * w;
            let mut r = y + (wr - y) * w;
            let h = self.h2_r.next();
            let d2s = self.d2_r.next();
            // (The ping-pong takes the place of the first head's sound
            // only: the second head is heard over either.)
            let mut second = [0.0f32; 2];
            if head2 {
                // A second playback head on the same tape. It is heard
                // and not fed back.
                let mut y2 = self.delay.tap_c(d2s);
                y2 = self.lp2.next(self.hp2.next(y2));
                y2 = sanitize((self.dc2.next(y2) * drive).tanh() / drive);
                r *= 1.0 - h * 0.6;
                second = [0.25 * y2 * h, y2 * h];
            }
            if keeping || ghosting {
                self.ghost.write(y);
            }
            if ghosting {
                let gh = self.ghost.tap_c(2.0 * (self.ghost_at + i as f32)) * self.ghost_r.next();
                chamber[0][i] += gh;
                chamber[1][i] += gh;
            }
            if ponging {
                self.delay_r.write(loop_now[i] + over);
                let mut yr = self.delay_r.tap_c(self.dr_r.next());
                yr = self.lp_r.next(self.hp_r.next(yr));
                yr = sanitize((self.dc_r.next(yr) * drive).tanh() / drive);
                loop_now_r[i] = yr;
                l = l * (1.0 - ppv) + y * 1.4 * ppv;
                r = r * (1.0 - ppv) + yr * 1.4 * ppv;
            }
            l += second[0];
            r += second[1];
            if old > 1e-4 {
                r += (self.age_lp.next(r) - r) * old;
            }
            if !l.is_finite() {
                l = 0.0;
            }
            if !r.is_finite() {
                r = 0.0;
            }
            out[0][i] += l;
            out[1][i] += r;
        }
        self.loop_prev = loop_now;
        self.loop_prev_r = loop_now_r;
        if ghosting {
            self.ghost_at += SUB as f32;
            if self.ghost_at >= self.ghost_len {
                self.ghost_at = -1.0;
            }
        }
        ghosting
    }
}

// ---- the tunnel ---------------------------------------------------------

/// A pair of damped feedback combs across an effect's return (`x_tunnel`),
/// one a side and a little apart: a flat wash comes back as if down a
/// concrete pipe. See `sdTunnel` in desk.scd. Only what is above 160 Hz
/// goes into it, and only its ringing is added to the return. The return
/// is split in two at 160 Hz and put together again, which changes no
/// level but turns its phase as the comb's input is turned, so that the
/// ringing lands on its pitches. The feedback is never over 0.77. At 0 it
/// does not run.
pub struct Tunnel {
    hp: [[Biquad; 2]; 2],
    lo: [[Biquad; 2]; 2],
    dl: [Delay; 2],
    lp: [f64; 2],
    dc: [LeakDc; 2],
    mix_lag: Lag,
    mix_r: Ramp,
    t_lag: [Lag; 2],
    t_r: [Ramp; 2],
    on: bool,
    sr: f32,
}
impl Tunnel {
    pub fn new(sr: f32) -> Tunnel {
        let kr = krate(sr);
        Tunnel {
            hp: [[Biquad::new(hpf(160.0, sr)); 2]; 2],
            lo: [[Biquad::new(lpf(160.0, sr)); 2]; 2],
            dl: [Delay::new(0.06, sr), Delay::new(0.06, sr)],
            lp: [0.0; 2],
            dc: [LeakDc::new(0.999, sr); 2],
            mix_lag: Lag::new(0.1, kr),
            mix_r: Ramp::default(),
            t_lag: [Lag::new(0.2, kr); 2],
            t_r: [Ramp::default(); 2],
            on: false,
            sr,
        }
    }
    pub fn process(&mut self, io: &mut Stereo, c: &[f32], rip: f32) {
        let sr = self.sr;
        let want = clipf(c[ctl::TN_MIX], 0.0, 1.0);
        let m = self.mix_lag.next(want);
        let t = clipf(c[ctl::TN_TUNE], 0.0, 1.0);
        // (`rip`, `x_listen_ripple`: the bass's level opens the loop's
        // low-pass as 15% more of the tuning dial would.)
        let lp_hz = 1800.0 + (1700.0 * (t + 0.15 * clipf(rip, 0.0, 1.0)));
        // The cavity: a fixed size, or tuned to the riddim's root.
        let fixed = 0.042 * (14.0f32 / 42.0).powf((t * 2.0).min(1.0));
        let hz = clipf(c[ctl::TN_ROOT], 30.0, 80.0) * if t > 0.75 { 8.0 } else { 4.0 };
        // (Two pipes of different sizes: a ninth apart in length.)
        let mut times = [fixed, fixed / 1.11];
        if t >= 0.5 {
            for (k, r) in [1.0, if t > 0.75 { 1.5 } else { 1.013 }].iter().enumerate() {
                let f = hz * r;
                times[k] = 1.0 / if f > 620.0 { f * 0.5 } else { f };
            }
        }
        let mut d = [0.0f32; 2];
        for k in 0..2 {
            // The low-pass in the loop is a little delay of its own.
            d[k] = clipf(self.t_lag[k].next(times[k]) - (1.0 / (2.0 * std::f32::consts::PI * lp_hz)), 2.0 / sr, 0.05) * sr;
        }
        if m <= 1e-4 && want <= 1e-4 {
            if self.on {
                self.on = false;
                for k in 0..2 {
                    self.hp[k][0].clear();
                    self.hp[k][1].clear();
                    self.lo[k][0].clear();
                    self.lo[k][1].clear();
                    self.dl[k].clear();
                    self.lp[k] = 0.0;
                    self.dc[k] = LeakDc::new(0.999, sr);
                }
            }
            self.mix_r.snap(0.0);
            self.t_r[0].snap(d[0]);
            self.t_r[1].snap(d[1]);
            return;
        }
        self.on = true;
        self.mix_r.target(m);
        self.t_r[0].target(d[0]);
        self.t_r[1].target(d[1]);
        let fb = (0.35 + (0.42 * m)).min(0.77);
        let k = (-2.0 * PI * lp_hz as f64 / sr as f64).exp();
        for i in 0..SUB {
            let mix = self.mix_r.next();
            for ch in 0..2 {
                let dry = io[ch][i];
                let x = self.hp[ch][0].next(dry);
                let x = self.hp[ch][1].next(x);
                let low = self.lo[ch][0].next(dry);
                let low = self.lo[ch][1].next(low);
                let v = self.dl[ch].tap_c(self.t_r[ch].next() - 1.0) as f64;
                self.lp[ch] = (1.0 - k) * v + k * self.lp[ch];
                if self.lp[ch].abs() < 1e-30 {
                    self.lp[ch] = 0.0;
                }
                let f = self.dc[ch].next(self.lp[ch] as f32).tanh();
                let y = x + f * fb;
                self.dl[ch].write(y);
                // The return in two halves (all of it as soon as the dial
                // is off nought: see `sdTunnel`), and the ringing alone, at a level that leaves
                // the return within 2 dB of what it was.
                io[ch][i] = dry + ((low + x) - dry) * ((mix - 1e-4) * 2000.0).clamp(0.0, 1.0) + sanitize(f * fb) * mix * 0.6;
            }
        }
    }
}

// ---- the ring modulator -------------------------------------------------

/// The ring modulator (`x_ring`, `x_ring_tune`): the echo's return above
/// 200 Hz multiplied by a sine, in place on the return's bus after the echo
/// and its tunnel. See `sdRingMod` in desk.scd. The sine is of a fixed pitch
/// (180 to 900 Hz) with the tune dial under a half, and three octaves over
/// the riddim's root from a half. At 100% the top of the return is all
/// multiplied. What comes out of the multiplying is high-passed at 160 Hz
/// four times over: the difference of the two pitches falls anywhere, into
/// the subwoofer too, and that filter is what keeps the effect from adding
/// anything under 160 Hz. It is not to be taken out. At 0 it does not run.
pub struct Ring {
    hp: [[Biquad; 2]; 2],
    lo: [[Biquad; 2]; 2],
    /// The four high-passes after the multiplying.
    out_hp: [[Biquad; 4]; 2],
    /// The sine, in turns.
    ph: f64,
    mix_lag: Lag,
    mix_r: Ramp,
    hz_lag: Lag,
    on: bool,
    sr: f32,
}
impl Ring {
    pub fn new(sr: f32) -> Ring {
        let kr = krate(sr);
        Ring {
            hp: [[Biquad::new(hpf(200.0, sr)); 2]; 2],
            lo: [[Biquad::new(lpf(200.0, sr)); 2]; 2],
            out_hp: [[Biquad::new(hpf(160.0, sr)); 4]; 2],
            ph: 0.0,
            mix_lag: Lag::new(0.1, kr),
            mix_r: Ramp::default(),
            hz_lag: Lag::new(0.2, kr),
            on: false,
            sr,
        }
    }
    pub fn process(&mut self, io: &mut Stereo, c: &[f32]) {
        let sr = self.sr;
        let want = clipf(c[ctl::RG_MIX], 0.0, 1.0);
        let m = self.mix_lag.next(want);
        let t = clipf(c[ctl::RG_TUNE], 0.0, 1.0);
        // The sine: of a fixed pitch, or tuned to the riddim's root.
        let hz = self.hz_lag.next(if t >= 0.5 { clipf(c[ctl::TN_ROOT], 30.0, 80.0) * 8.0 } else { 180.0 * 5.0f32.powf((t * 2.0).min(1.0)) });
        if m <= 1e-4 && want <= 1e-4 {
            if self.on {
                self.on = false;
                for ch in 0..2 {
                    for k in 0..2 {
                        self.hp[ch][k].clear();
                        self.lo[ch][k].clear();
                    }
                    for f in self.out_hp[ch].iter_mut() {
                        f.clear();
                    }
                }
                self.ph = 0.0;
            }
            self.mix_r.snap(0.0);
            return;
        }
        self.on = true;
        self.mix_r.target(m);
        let step = hz as f64 / sr as f64;
        for i in 0..SUB {
            let mix = self.mix_r.next();
            // (By the root of the dial, to a quarter of a turn: see `sdRingMod`.)
            let th = mix.max(0.0).sqrt() * std::f32::consts::FRAC_PI_2;
            let (dry_g, wet_g) = (th.cos() - 1.0, th.sin());
            let s = (2.0 * PI * self.ph).sin() as f32;
            self.ph += step;
            self.ph -= self.ph.floor();
            for ch in 0..2 {
                let dry = io[ch][i];
                let x = self.hp[ch][0].next(dry);
                let x = self.hp[ch][1].next(x);
                let low = self.lo[ch][0].next(dry);
                let low = self.lo[ch][1].next(low);
                // The difference tones kept out of the sub: see above.
                let mut wet = x * s;
                for f in self.out_hp[ch].iter_mut() {
                    wet = f.next(wet);
                }
                io[ch][i] = dry + ((low + x) - dry) * ((mix - 1e-4) * 2000.0).clamp(0.0, 1.0) + (x * dry_g) + (sanitize(wet) * wet_g);
            }
        }
    }
}

// ---- the kick rumble ----------------------------------------------------

/// Cavernous, sidechained dark techno kick rumble (`x_rumble`) in place on
/// the kick strip's input bus, ahead of its fader/mute/HPF. See `sdRumble`
/// in desk.scd. At 0 it does not run and leaves the bus untouched.
pub struct Rumble {
    in_hp: Biquad,
    in_lp: Biquad,
    ap1: Allpass,
    ap2: Allpass,
    dl: [Delay; 2],
    loop_prev: [[f32; SUB]; 2],
    lp_fb: [Biquad; 2],
    hp_fb: [Biquad; 2],
    dc: [LeakDc; 2],
    out_hp: [Biquad; 2],
    out_lp: [Biquad; 2],
    mix_lag: Lag,
    mix_r: Ramp,
    duck: Env,
    duck_on: bool,
    on: bool,
    sr: f32,
}
impl Rumble {
    pub fn new(sr: f32) -> Rumble {
        let kr = krate(sr);
        Rumble {
            in_hp: Biquad::new(hpf(55.0, sr)),
            in_lp: Biquad::new(lpf(420.0, sr)),
            ap1: Allpass::new(0.0137, 0.09, sr),
            ap2: Allpass::new(0.0231, 0.09, sr),
            dl: [Delay::new(0.12, sr), Delay::new(0.12, sr)],
            loop_prev: [[0.0; SUB]; 2],
            lp_fb: [Biquad::new(lpf(250.0, sr)); 2],
            hp_fb: [Biquad::new(hpf(52.0, sr)); 2],
            dc: [LeakDc::new(0.999, sr); 2],
            out_hp: [Biquad::new(hpf(52.0, sr)); 2],
            out_lp: [Biquad::new(lpf(250.0, sr)); 2],
            mix_lag: Lag::new(0.1, kr),
            mix_r: Ramp::default(),
            duck: Env::default(),
            duck_on: false,
            on: false,
            sr,
        }
    }
    pub fn duck(&mut self) {
        self.duck = Env::new(&[0.0, 1.0, 1.0, 0.0], &[0.004, 0.065, 0.17], &[Curve::Lin, Curve::Lin, Curve::Sine]);
        self.duck_on = true;
    }
    /// Returns true if the rumble wrote non-zero energy to `io`.
    pub fn process(&mut self, io: &mut Stereo, c: &[f32]) -> bool {
        let sr = self.sr;
        let kr = krate(sr);
        let cdur = SUB as f32 / sr;
        let want = clipf(c[ctl::RM_MIX], 0.0, 1.0);
        let m = self.mix_lag.next(want);
        if m <= 1e-4 && want <= 1e-4 {
            if self.on {
                self.on = false;
                self.in_hp.clear();
                self.in_lp.clear();
                self.ap1.clear();
                self.ap2.clear();
                for ch in 0..2 {
                    self.dl[ch].clear();
                    self.loop_prev[ch] = [0.0; SUB];
                    self.lp_fb[ch].clear();
                    self.hp_fb[ch].clear();
                    self.dc[ch] = LeakDc::new(0.999, sr);
                    self.out_hp[ch].clear();
                    self.out_lp[ch].clear();
                }
            }
            self.mix_r.snap(0.0);
            return false;
        }
        self.on = true;
        self.mix_r.target(m);
        let fb = (0.38 + 0.34 * m).min(0.72);
        let drive = 1.8 + 2.4 * m;
        let d_samp = [(0.0673 - cdur).max(2.0 / sr) * sr, (0.0897 - cdur).max(2.0 / sr) * sr];
        let duck_g = if self.duck_on {
            let v = self.duck.next(kr);
            if self.duck.done {
                self.duck_on = false;
            }
            1.0 - v * 0.92
        } else {
            1.0
        };
        let mut loop_now = [[0.0f32; SUB]; 2];
        let mut energy = 0.0f32;
        for i in 0..SUB {
            let mix = self.mix_r.next();
            let mono = (io[0][i] + io[1][i]) * 0.5;
            let x = self.in_lp.next(self.in_hp.next(mono));
            let diff = self.ap2.next(self.ap1.next(x));
            for ch in 0..2 {
                self.dl[ch].write(diff + self.loop_prev[ch][i] * fb);
                let mut d = self.dl[ch].tap_c(d_samp[ch]);
                d = self.lp_fb[ch].next(self.hp_fb[ch].next(d));
                d = (self.dc[ch].next(d) * drive).tanh() / drive;
                loop_now[ch][i] = d;
                let wet = self.out_lp[ch].next(self.out_hp[ch].next(sanitize(d))) * duck_g * mix * 0.9;
                io[ch][i] += wet;
                energy += wet.abs();
            }
        }
        self.loop_prev = loop_now;
        energy > 1e-8
    }
}

// ---- the chorus ---------------------------------------------------------

/// The chorus (`x_chorus`, `x_chorus_kind`): a chorus, an ensemble or a
/// flanger in place on a chord strip's input bus, ahead of the strip. See
/// `sdChorus` in desk.scd, which says what each kind is. Only what is above
/// 160 Hz goes through it, and noise comes out as loud as it went in. At 0
/// it does not run, and with nothing on the strip it rests once its lines
/// are empty.
pub struct Chorus {
    hp: [[Biquad; 2]; 2],
    lo: [[Biquad; 2]; 2],
    /// Once more on the way into the lines.
    feed_hp: [Biquad; 2],
    dl: [[Delay; 3]; 2],
    /// The sweeps, in turns: the chorus's two, the ensemble's slow and
    /// fast, the flanger's.
    ph: [f64; 5],
    mix_lag: Lag,
    feed_lag: Lag,
    is: [Lag; 3],
    mix_r: Ramp,
    feed_r: Ramp,
    g_r: Ramp,
    w0_r: Ramp,
    w12_r: Ramp,
    t_r: [[Ramp; 3]; 2],
    /// Blocks left to run after the strip has gone quiet.
    tail: u32,
    on: bool,
    sr: f32,
}
impl Chorus {
    pub fn new(sr: f32) -> Chorus {
        let kr = krate(sr);
        let line = || [Delay::new(0.02, sr), Delay::new(0.02, sr), Delay::new(0.02, sr)];
        Chorus {
            hp: [[Biquad::new(hpf(160.0, sr)); 2]; 2],
            lo: [[Biquad::new(lpf(160.0, sr)); 2]; 2],
            feed_hp: [Biquad::new(hpf(160.0, sr)); 2],
            dl: [line(), line()],
            ph: [0.0; 5],
            mix_lag: Lag::new(0.1, kr),
            feed_lag: Lag::new(0.02, kr),
            is: [Lag::new(0.2, kr); 3],
            mix_r: Ramp::default(),
            feed_r: Ramp::default(),
            g_r: Ramp::default(),
            w0_r: Ramp::default(),
            w12_r: Ramp::default(),
            t_r: [[Ramp::default(); 3]; 2],
            tail: 0,
            on: false,
            sr,
        }
    }
    fn clear(&mut self) {
        for ch in 0..2 {
            for k in 0..2 {
                self.hp[ch][k].clear();
                self.lo[ch][k].clear();
            }
            self.feed_hp[ch].clear();
            for d in self.dl[ch].iter_mut() {
                d.clear();
            }
        }
    }
    /// `live` says the strip has sound this block. Answers whether it has
    /// any after the chorus.
    pub fn process(&mut self, io: &mut Stereo, live: bool, c: &[f32]) -> bool {
        let sr = self.sr;
        let want = clipf(c[ctl::CH_MIX], 0.0, 1.0);
        let m = self.mix_lag.next(want);
        if m <= 1e-4 && want <= 1e-4 {
            if self.on {
                self.on = false;
                self.tail = 0;
                self.clear();
                self.feed_lag = Lag::new(0.02, krate(sr));
            }
            self.mix_r.snap(0.0);
            self.feed_r.snap(0.0);
            return live;
        }
        self.on = true;
        let feed = self.feed_lag.next(if want > 1e-4 { 1.0 } else { 0.0 });
        let k = (clipf(c[ctl::CH_KIND], 0.0, 1.0) * 3.0).floor().min(2.0) as usize;
        let mut is = [0.0f32; 3];
        for (j, v) in is.iter_mut().enumerate() {
            *v = self.is[j].next(if j == k { 1.0 } else { 0.0 });
        }
        let g = clipf(m * is[2] * 0.6, 0.0, 0.6);
        let r3 = 1.0 / 3.0f32.sqrt();
        let (w0, w12) = (1.0 + is[1] * (r3 - 1.0), is[1] * r3);
        // The delay times now, and the sweeps moved on a block.
        let tau = 2.0 * PI;
        let s = |turns: f64| (tau * turns).sin() as f32;
        let mut t = [[0.0f32; 3]; 2];
        for ch in 0..2 {
            let cf = ch as f64;
            let mut ens = [0.0f32; 3];
            for (i, e) in ens.iter_mut().enumerate() {
                let off = (i as f64 / 3.0) + (cf / 6.0);
                *e = 0.006 + s(self.ph[2] + off) * 0.0009 + s(self.ph[3] + off) * 0.00008;
            }
            let cho = 0.0095 + s(self.ph[ch]) * 0.0025;
            let fla = 0.001 * 5.0f32.powf((s(self.ph[4] + cf * 0.25) + 1.0) * 0.5);
            t[ch] = [((cho * is[0]) + (ens[0] * is[1]) + (fla * is[2])) * sr, ens[1] * sr, ens[2] * sr];
        }
        let bar = clipf(c[ctl::CH_BAR], 0.5, 8.0);
        let block = SUB as f64 / sr as f64;
        for (p, hz) in self.ph.iter_mut().zip([0.3, 0.5, 0.6, 6.0, 1.0 / (bar as f64 * 8.0)]) {
            *p += hz * block;
            *p -= p.floor();
        }
        // Awake while the strip sounds and until the lines have emptied.
        if live {
            self.tail = (0.25 * krate(sr)) as u32 + 2;
        } else if self.tail == 0 {
            self.mix_r.snap(m);
            self.feed_r.snap(feed);
            self.g_r.snap(g);
            self.w0_r.snap(w0);
            self.w12_r.snap(w12);
            for ch in 0..2 {
                for i in 0..3 {
                    self.t_r[ch][i].snap(t[ch][i]);
                }
            }
            return false;
        } else {
            self.tail -= 1;
            if self.tail == 0 {
                self.clear();
                return false;
            }
        }
        self.mix_r.target(m);
        self.feed_r.target(feed);
        self.g_r.target(g);
        self.w0_r.target(w0);
        self.w12_r.target(w12);
        for ch in 0..2 {
            for i in 0..3 {
                self.t_r[ch][i].target(t[ch][i]);
            }
        }
        for i in 0..SUB {
            let mix = self.mix_r.next();
            let feed = self.feed_r.next();
            let g = self.g_r.next();
            let (w0, w12) = (self.w0_r.next(), self.w12_r.next());
            // (By the root of the dial: see `sdChorus`.)
            let th = mix.max(0.0).sqrt() * std::f32::consts::FRAC_PI_4;
            let (dry_g, wet_g) = (th.cos() - 1.0, th.sin() * (1.0 - g * g).sqrt());
            for ch in 0..2 {
                let dry = io[ch][i];
                let x = self.hp[ch][0].next(dry);
                let x = self.hp[ch][1].next(x);
                let low = self.lo[ch][0].next(dry);
                let low = self.lo[ch][1].next(low);
                let f = self.feed_hp[ch].next(x) * feed;
                // The first line is a comb: what it plays goes round again.
                let a = self.dl[ch][0].tap_c(self.t_r[ch][0].next() - 1.0);
                // (No denormals going round the loop as it dies away.)
                let a = if a.abs() < 1e-20 { 0.0 } else { a };
                self.dl[ch][0].write(f + a * g);
                let b = self.dl[ch][1].tap_c(self.t_r[ch][1].next() - 1.0);
                self.dl[ch][1].write(f);
                let d = self.dl[ch][2].tap_c(self.t_r[ch][2].next() - 1.0);
                self.dl[ch][2].write(f);
                let wet = sanitize((a * w0) + ((b + d) * w12));
                io[ch][i] = dry + ((low + x) - dry) * ((mix - 1e-4) * 2000.0).clamp(0.0, 1.0) + (x * dry_g) + (wet * wet_g);
            }
        }
        true
    }
}

// ---- the gated room -----------------------------------------------------

/// The gated room's level at full (`x_gate`): set by measurement against
/// the snare. The same number as desk.scd's `gateLevel`.
const GATE_LEVEL: f32 = 3.0;
/// How far the dial reaches (2026-12-30, Eli: "way too strong. i sorta
/// like it at 1% ... scale our current 0-10% out to 100"): the whole
/// dial is what its first tenth was, for the level and for how long the
/// gate is open. The same number as desk.scd's `gateReach`.
const GATE_REACH: f32 = 0.1;
/// The four combs a side, in seconds.
const GATE_COMBS: [[f32; 4]; 2] = [[0.0297, 0.0371, 0.0411, 0.0437], [0.0313, 0.0353, 0.0397, 0.0461]];

/// The gated room (`x_gate`): in place on the snare strip's input bus,
/// ahead of the strip. See `sdGate` in desk.scd: the two sides summed, two
/// all-pass diffusers, four combs a side that die away in 0.4 s, heard
/// only while the gate is open (120 to 250 ms by the dial, then shut in
/// 20 ms). Nothing under 200 Hz goes in or comes out. At 0 it does not
/// run.
pub struct Gate {
    in_hp: [Biquad; 2],
    ap: [Allpass; 2],
    combs: [[Delay; 4]; 2],
    n: [[usize; 4]; 2],
    g: [[f32; 4]; 2],
    out_hp: [[Biquad; 2]; 2],
    mix_lag: Lag,
    feed_lag: Lag,
    mix_r: Ramp,
    feed_r: Ramp,
    env: Env,
    /// Blocks left to run after the strip has gone quiet.
    tail: u32,
    on: bool,
    sr: f32,
}
impl Gate {
    pub fn new(sr: f32) -> Gate {
        let kr = krate(sr);
        let line = || [Delay::new(0.06, sr), Delay::new(0.06, sr), Delay::new(0.06, sr), Delay::new(0.06, sr)];
        let mut n = [[1usize; 4]; 2];
        let mut g = [[0.0f32; 4]; 2];
        for ch in 0..2 {
            for k in 0..4 {
                let t = GATE_COMBS[ch][k];
                n[ch][k] = ((t * sr) as usize).max(1);
                // (`CombN`: 60 dB down in 0.4 s.)
                g[ch][k] = (0.001f32.ln() * t / 0.4).exp();
            }
        }
        Gate {
            in_hp: [Biquad::new(hpf(200.0, sr)); 2],
            ap: [Allpass::new(0.0047, 0.05, sr), Allpass::new(0.0113, 0.05, sr)],
            combs: [line(), line()],
            n,
            g,
            out_hp: [[Biquad::new(hpf(200.0, sr)); 2]; 2],
            mix_lag: Lag::new(0.1, kr),
            feed_lag: Lag::new(0.02, kr),
            mix_r: Ramp::default(),
            feed_r: Ramp::default(),
            env: Env::default(),
            tail: 0,
            on: false,
            sr,
        }
    }
    /// The sequencer opens the gate on a backbeat. (From where it is: a
    /// gate that is open stays open.)
    pub fn open(&mut self, c: &[f32]) {
        let m = clipf(c[ctl::GT_MIX], 0.0, 1.0);
        let at = self.env.level();
        self.env = Env::new(&[0.0, 1.0, 1.0, 0.0], &[0.002, 0.12 + 0.13 * m * GATE_REACH, 0.02], &[Curve::Lin]).from_level(at);
    }
    fn clear(&mut self) {
        for ch in 0..2 {
            self.in_hp[ch].clear();
            self.ap[ch].clear();
            for k in 0..4 {
                self.combs[ch][k].clear();
            }
            for k in 0..2 {
                self.out_hp[ch][k].clear();
            }
        }
    }
    /// `live` says the strip has sound this block. Answers whether it has
    /// any after the room.
    pub fn process(&mut self, io: &mut Stereo, live: bool, c: &[f32]) -> bool {
        let sr = self.sr;
        let want = clipf(c[ctl::GT_MIX], 0.0, 1.0);
        let m = self.mix_lag.next(want);
        if m <= 1e-4 && want <= 1e-4 {
            if self.on {
                self.on = false;
                self.tail = 0;
                self.clear();
                self.env = Env::default();
                self.feed_lag = Lag::new(0.02, krate(sr));
            }
            self.mix_r.snap(0.0);
            self.feed_r.snap(0.0);
            return live;
        }
        self.on = true;
        let feed = self.feed_lag.next(if want > 1e-4 { 1.0 } else { 0.0 });
        // Awake while the strip sounds and until the room has died away.
        if live {
            self.tail = (0.6 * krate(sr)) as u32 + 2;
        } else if self.tail == 0 {
            self.mix_r.snap(m);
            self.feed_r.snap(feed);
            // (The gate's time runs on while the room sleeps.)
            for _ in 0..SUB {
                self.env.next(sr);
            }
            return false;
        } else {
            self.tail -= 1;
            if self.tail == 0 {
                self.clear();
                for _ in 0..SUB {
                    self.env.next(sr);
                }
                return false;
            }
        }
        self.mix_r.target(m);
        self.feed_r.target(feed);
        for i in 0..SUB {
            let mix = self.mix_r.next();
            let feed = self.feed_r.next();
            let env = self.env.next(sr);
            let mono = (io[0][i] + io[1][i]) * 0.5;
            let x = self.in_hp[0].next(mono);
            let x = self.in_hp[1].next(x) * feed;
            let diff = self.ap[0].next(x);
            let diff = self.ap[1].next(diff);
            let level = env * (mix.max(0.0) * GATE_REACH).sqrt() * GATE_LEVEL;
            for ch in 0..2 {
                let mut sum = 0.0;
                for k in 0..4 {
                    let v = self.combs[ch][k].tap(self.n[ch][k] - 1);
                    self.combs[ch][k].write(diff + v * self.g[ch][k]);
                    sum += v;
                }
                let wet = self.out_hp[ch][0].next(sanitize(sum * 0.25));
                let wet = self.out_hp[ch][1].next(wet);
                io[ch][i] += wet * level;
            }
        }
        true
    }
}

// ---- the cloud ----------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    pos: f64,
    rate: f64,
    k: u32,
    len: u32,
    pan: (f32, f32),
}

/// All the way up the cloud is 6 dB over the chamber for the same send
/// (1.4 would be level with it): at half way it is level.
const CLOUD_GAIN: f32 = 2.8;

/// A granular delay beside the chamber (`x_cloud`). It hears what the
/// chamber is sent and comes back on the chamber's return. The last two
/// seconds are kept, and four grains at a time are read from them, 80 to
/// 240 ms each under a Hann window. See `sdCloud` in desk.scd. Frozen, it
/// stops listening and goes on turning over what it last heard. At 0 it
/// does not run.
pub struct Cloud {
    buf: Vec<f32>,
    w: usize,
    in_hp: Biquad,
    out_hp: [[Biquad; 2]; 2],
    out_lp: [Biquad; 2],
    lv_lag: Lag,
    lv_r: Ramp,
    grains: [Grain; 4],
    tick: u32,
    period: u32,
    /// Its own dice: the engine's are left as they were.
    rng: Xo,
    on: bool,
    /// `cloud.shift` was off zero at the last block.
    shifted: bool,
    sr: f32,
}
impl Cloud {
    pub fn new(sr: f32) -> Cloud {
        let kr = krate(sr);
        Cloud {
            buf: vec![0.0; (sr * 2.0) as usize],
            w: 0,
            in_hp: Biquad::new(hpf(180.0, sr)),
            out_hp: [[Biquad::new(hpf(180.0, sr)); 2]; 2],
            out_lp: [Biquad::new(lpf(5500.0, sr)); 2],
            lv_lag: Lag::new(0.2, kr),
            lv_r: Ramp::default(),
            grains: [Grain::default(); 4],
            tick: 0,
            period: (0.24 * sr) as u32,
            rng: Xo::new(0xC10D),
            on: false,
            shifted: false,
            sr,
        }
    }
    /// `input` is the chamber's send; the grains are added to `out`, the
    /// chamber's return.
    pub fn process(&mut self, input: &Stereo, c: &[f32], out: &mut Stereo) {
        let sr = self.sr;
        let want = clipf(c[ctl::CL_LEVEL], 0.0, 1.0);
        let lv = self.lv_lag.next(want);
        if lv <= 1e-4 && want <= 1e-4 {
            if self.on {
                self.on = false;
                self.buf.fill(0.0);
                self.grains = [Grain::default(); 4];
                self.in_hp.clear();
                for k in 0..2 {
                    self.out_hp[k][0].clear();
                    self.out_hp[k][1].clear();
                    self.out_lp[k].clear();
                }
            }
            self.lv_r.snap(0.0);
            return;
        }
        self.on = true;
        self.lv_r.target(lv);
        let frozen = c[ctl::CL_FREEZE] > 0.5;
        // (`cloud.shift`, the conductor's: every grain so many semitones
        // away, and when it is let go the cloud is emptied. At 0 every
        // grain's speed is what it was.)
        let shift = clipf(c[ctl::CL_SHIFT], -7.0, 7.0);
        let shift_mul: f32 = if shift == 0.0 { 1.0 } else { 2f32.powf(shift / 12.0) };
        if shift == 0.0 && self.shifted {
            self.buf.fill(0.0);
        }
        self.shifted = shift != 0.0;
        let p = clipf(c[ctl::CL_PITCH], 0.0, 1.0);
        let down = clipf((0.35 - p) / 0.35, 0.0, 1.0) * 0.7;
        let up = clipf((p - 0.65) / 0.35, 0.0, 1.0);
        let mid = (0.35..=0.65).contains(&p);
        let n = self.buf.len();
        for i in 0..SUB {
            let x = (self.in_hp.next((input[0][i] + input[1][i]) * 0.5) * 4.0).tanh();
            if !frozen {
                self.w += 1;
                if self.w >= n {
                    self.w = 0;
                }
                self.buf[self.w] = x;
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for (j, g) in self.grains.iter_mut().enumerate() {
                if (self.tick + (j as u32 * self.period / 4)) % self.period == 0 {
                    let dur = self.rng.range(0.08, 0.24);
                    let u = self.rng.f();
                    let mut off = self.rng.range(0.05, 1.6);
                    let pan = self.rng.range(-0.85, 0.85);
                    let rate: f32 = (if u < down {
                        0.5
                    } else if u < down + (up * 0.45) {
                        2.0
                    } else if u < down + (up * 0.7) {
                        1.5
                    } else if mid && u > 0.7 {
                        -1.0
                    } else {
                        1.0
                    }) * shift_mul;
                    // A grain never reads across the write head: forwards
                    // it starts far enough back, backwards not too far.
                    off = if rate < 0.0 { off.min(1.45) } else { off.max((dur * rate) + 0.03) };
                    let a = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
                    *g = Grain { on: true, pos: (self.w as f64 - (off * sr) as f64).rem_euclid(n as f64), rate: rate as f64, k: 0, len: ((dur * sr) as u32).max(8), pan: (a.cos(), a.sin()) };
                }
                if g.on {
                    let i0 = g.pos as usize % n;
                    let i1 = if i0 + 1 >= n { 0 } else { i0 + 1 };
                    let f = (g.pos - g.pos.floor()) as f32;
                    let s = self.buf[i0] + (self.buf[i1] - self.buf[i0]) * f;
                    let q = g.k as f64 / g.len as f64 + 0.25;
                    let win = 0.5 * (1.0 - fast_sin(q - q.floor()));
                    l += s * win * g.pan.0;
                    r += s * win * g.pan.1;
                    g.pos = (g.pos + g.rate).rem_euclid(n as f64);
                    g.k += 1;
                    if g.k >= g.len {
                        g.on = false;
                    }
                }
            }
            self.tick += 1;
            if self.tick >= self.period {
                self.tick = 0;
            }
            let gain = self.lv_r.next() * CLOUD_GAIN;
            for (ch, v) in [l, r].into_iter().enumerate() {
                let h = self.out_hp[ch][0].next(v);
                let h = self.out_hp[ch][1].next(h);
                out[ch][i] += sanitize(self.out_lp[ch].next(h) * gain);
            }
        }
    }
}

// ---- spring -------------------------------------------------------------

/// The tank is dsp/SdSpring.dsp (see spring.rs). Here: the send high-pass, the
/// drive into the tank, the strike, and the return tone.
pub struct Spring {
    in_hp: Biquad,
    strike: Env,
    striking: bool,
    noise_lp: Biquad,
    thump: Sine,
    thump_hz: f32,
    tank: SpringTank,
    lp: [Biquad; 2],
    sr: f32,
    buf: [f32; SUB],
    quiet: u32,
}
impl Spring {
    pub fn new(sr: f32) -> Spring {
        Spring {
            in_hp: Biquad::default(),
            strike: Env::default(),
            striking: false,
            noise_lp: Biquad::default(),
            thump: Sine::default(),
            thump_hz: 90.0,
            tank: SpringTank::new(sr),
            lp: [Biquad::default(); 2],
            sr,
            buf: [0.0; SUB],
            quiet: u32::MAX,
        }
    }
    /// What kicking the tank does: a thump and a rattle straight into the
    /// springs, past the send filter.
    pub fn strike(&mut self, rng: &mut Xo) {
        self.strike = Env::perc(0.0005, 0.045, 1.0, -6.0);
        self.striking = true;
        self.noise_lp = Biquad::new(lpf(rng.range(900.0, 2200.0), self.sr));
        self.thump_hz = rng.range(70.0, 110.0);
    }
    pub fn process(&mut self, input: &Stereo, live: bool, c: &[f32], out: &mut Stereo, rng: &mut Xo) {
        let sr = self.sr;
        // With nothing going in and the tank rung out, it rests.
        if live || self.striking {
            self.quiet = 0;
        } else if self.quiet < u32::MAX {
            self.quiet += 1;
        }
        let ring = (clipf(c[ctl::SP_DECAY], 0.3, 8.0) * 2.5 + 1.0) * krate(sr);
        if self.quiet as f32 > ring {
            if self.quiet != u32::MAX {
                self.tank.clear();
                self.quiet = u32::MAX;
            }
            return;
        }
        self.in_hp.target(hpf(clipf(c[ctl::SP_IN_HPF], 20.0, 2000.0), sr));
        let drive = clipf(c[ctl::SP_DRIVE], 1.0, 16.0);
        let lvl = c[ctl::SP_STRIKE_LVL] * 8.0;
        for i in 0..SUB {
            let x = self.in_hp.next((input[0][i] + input[1][i]) * 0.5);
            let mut s = 0.0;
            if self.striking {
                let e = self.strike.next(sr);
                s = e * (self.noise_lp.next(rng.bi()) + self.thump.next(self.thump_hz, 1.0 / sr) * 0.7) * lvl;
                if self.strike.done {
                    self.striking = false;
                }
            }
            self.buf[i] = ((x * drive * 4.0) + s).tanh();
        }
        let mut wet: Stereo = ZERO;
        self.tank.process(&self.buf, &mut wet, clipf(c[ctl::SP_DECAY], 0.3, 8.0), clipf(c[ctl::SP_BRIGHT], 0.0, 1.0), clipf(c[ctl::SP_WOBBLE], 0.0, 1.0));
        let co = lpf(clipf(c[ctl::SP_LPF], 500.0, 12000.0), sr);
        for ch in 0..2 {
            self.lp[ch].target(co);
            for i in 0..SUB {
                out[ch][i] += sanitize(self.lp[ch].next(wet[ch][i]));
            }
        }
    }
}

// ---- chamber ------------------------------------------------------------

/// Long and dark, for the far distance.
pub struct Chamber {
    in_hp: [Biquad; 2],
    pre: [Delay; 2],
    verb: faust::Chamber,
    lp: [Biquad; 2],
    sr: f32,
    quiet: u32,
}
impl Chamber {
    pub fn new(sr: f32) -> Chamber {
        Chamber { in_hp: [Biquad::default(); 2], pre: [Delay::new(0.26, sr), Delay::new(0.26, sr)], verb: faust::Chamber::new(sr), lp: [Biquad::default(); 2], sr, quiet: u32::MAX }
    }
    pub fn process(&mut self, input: &Stereo, live: bool, c: &[f32], out: &mut Stereo) {
        let sr = self.sr;
        let time = clipf(c[ctl::C_TIME], 0.3, 30.0);
        if live {
            self.quiet = 0;
        } else if self.quiet < u32::MAX {
            self.quiet += 1;
        }
        // It rings for a long time: rest only when the tail is well gone.
        if self.quiet as f32 > (time * 3.0 + 4.0) * krate(sr) {
            if self.quiet != u32::MAX {
                self.verb.clear();
                self.pre[0].clear();
                self.pre[1].clear();
                self.quiet = u32::MAX;
            }
            return;
        }
        let co = hpf(clipf(c[ctl::C_IN_HPF], 20.0, 2000.0), sr);
        let n = ((clipf(c[ctl::C_PREDELAY], 0.0, 0.25) * sr) as usize).max(1);
        let mut x: Stereo = ZERO;
        for ch in 0..2 {
            self.in_hp[ch].target(co);
            for i in 0..SUB {
                let v = (self.in_hp[ch].next(input[ch][i]) * 4.0).tanh();
                self.pre[ch].write(v);
                x[ch][i] = self.pre[ch].tap(n);
            }
        }
        let mut wet: Stereo = ZERO;
        self.verb.process(&x, &mut wet, time, clipf(c[ctl::C_DAMP], 0.0, 1.0), clipf(c[ctl::C_SIZE], 0.5, 5.0));
        let lco = lpf(clipf(c[ctl::C_LPF], 300.0, 12000.0), sr);
        for ch in 0..2 {
            self.lp[ch].target(lco);
            for i in 0..SUB {
                out[ch][i] += sanitize(self.lp[ch].next(wet[ch][i]));
            }
        }
    }
}

// ---- room tone ----------------------------------------------------------

/// Mains hum (50 Hz, as in Kingston), air and hiss. Quiet. It is there to
/// give the echo something to chew on when the band is muted.
pub struct Room {
    env: Lag,
    env_r: Ramp,
    hum: [Sine; 4],
    hum_lag: Lag,
    air_lag: Lag,
    hiss_lag: Lag,
    crk_lag: Lag,
    pink: [Pink; 2],
    air_hp: [Biquad; 2],
    air_lp: [Biquad; 2],
    air_mod: [LfNoise; 2],
    hiss_hp: [Biquad; 2],
    crk_w: [LfNoise; 2],
    crk_t: [LfNoise; 2],
    crk_hp: [Biquad; 2],
    crk_lp: [Biquad; 2],
    sr: f32,
}
impl Room {
    pub fn new(sr: f32, rng: &mut Xo) -> Room {
        let kr = krate(sr);
        Room {
            env: Lag::new(1.5, kr),
            env_r: Ramp::default(),
            hum: [Sine::new(0.0), Sine::new(0.7), Sine::new(1.9), Sine::new(0.3)],
            hum_lag: Lag::new(0.2, kr),
            air_lag: Lag::new(0.2, kr),
            hiss_lag: Lag::new(0.2, kr),
            crk_lag: Lag::new(0.2, kr),
            pink: [Pink::new(rng), Pink::new(rng)],
            air_hp: [Biquad::new(hpf(60.0, sr)); 2],
            air_lp: [Biquad::new(lpf(500.0, sr)); 2],
            air_mod: [LfNoise::new(rng), LfNoise::new(rng)],
            hiss_hp: [Biquad::new(hpf(2500.0, sr)); 2],
            crk_w: [LfNoise::new(rng), LfNoise::new(rng)],
            crk_t: [LfNoise::new(rng), LfNoise::new(rng)],
            crk_hp: [Biquad::new(hpf(500.0, sr)); 2],
            crk_lp: [Biquad::default(); 2],
            sr,
        }
    }
    /// Returns whether it made any sound.
    pub fn process(&mut self, c: &[f32], out: &mut Stereo, rng: &mut Xo) -> bool {
        let sr = self.sr;
        let kr = krate(sr);
        let isr = 1.0 / sr;
        let env = self.env.next(clipf(c[ctl::R_ON], 0.0, 1.0));
        self.env_r.target(env);
        let hum = self.hum_lag.next(c[ctl::R_HUM]);
        let air = self.air_lag.next(c[ctl::R_AIR]);
        let hiss = self.hiss_lag.next(c[ctl::R_HISS]);
        let crk = self.crk_lag.next(c[ctl::R_CRACKLE]);
        if env < 1e-6 && self.env_r.cur < 1e-6 {
            self.env_r.cur = env;
            return false;
        }
        let am = [1.0 + self.air_mod[0].step2(0.2, kr, rng) * 0.3, 1.0 + self.air_mod[1].step2(0.2, kr, rng) * 0.3];
        let crackle = crk > 1e-7;
        let mut cw = [0.0f32; 2];
        if crackle {
            for ch in 0..2 {
                cw[ch] = 0.6 + self.crk_w[ch].step0(11.0, kr, rng) * 0.4;
                let t = self.crk_t[ch].step0(5.0, kr, rng);
                self.crk_lp[ch].target(lpf(1800.0 * (7000.0f32 / 1800.0).powf((t + 1.0) * 0.5), sr));
            }
        }
        let m = [50.0, 100.0, 150.0, 250.0];
        let a = [1.0, 0.5, 0.35, 0.12];
        for i in 0..SUB {
            let e = self.env_r.next();
            let mut h = 0.0;
            for j in 0..4 {
                h += self.hum[j].next(m[j], isr) * a[j];
            }
            h *= hum;
            for ch in 0..2 {
                let p = self.pink[ch].next(rng);
                let mut v = h + self.air_lp[ch].next(self.air_hp[ch].next(p)) * am[ch] * air;
                v += self.hiss_hp[ch].next(rng.bi()) * hiss;
                if crackle {
                    // Sparse ticks, as from a worn record.
                    let d = dust2(7.0, isr, rng) * cw[ch];
                    v += self.crk_lp[ch].next(self.crk_hp[ch].next(d)) * crk;
                }
                out[ch][i] += v * e;
            }
        }
        true
    }
}

// ---- the drum bus -------------------------------------------------------

/// The strips on the drum bus: the kick, the snare (which has the clap),
/// the hat and the hand drums (which has the machine percussion).
pub const DRUM_STRIPS: [usize; 4] = [3, 4, 5, 10];
/// What a drum's loudest hits reach on the desk: the snare's are 0.3 to 0.6
/// over the presets, the kick's 0.23 to 0.55. The bus's figures are set
/// against it. The same number as desk.scd's `drumRef`.
pub const DRUM_REF: f32 = 0.5;
/// The compressor's threshold, 30 dB under that.
const DRUM_THRESH: f32 = DRUM_REF * 0.0316;
/// And the most the bus lets out with Squash up: 3.5 dB over it.
const DRUM_CEIL: f32 = DRUM_REF * 1.5;

/// The drum bus (`x_drum_squash`, `x_drum_drive`, `x_drum_snap`): what the
/// four drum strips put on the desk, through one drive and one compressor,
/// as the drums of a hip hop record are. See `sdDrumBus` in desk.scd.
///
///   drive    into a soft clip whose knee is at the loudest hits, up to
///            15.6 dB harder, and brought back down by six tenths of
///            that: at full the quiet is 6.2 dB up and a hit at the
///            reference 9.4 dB down, with a flat top. All of it from 20%
///            of the dial; under that it is mixed in.
///   squash   a compressor, the two sides moved together by the louder:
///            the threshold 30 dB under the loudest hits, the slope 1
///            less 0.75 of the dial (4 to 1 at full), out in 100 ms; then
///            everything up by 14 dB times the dial. So the tails, the
///            ghost notes and the hats come up and the hits are held
///            where they were.
///   snap     how long the compressor takes to close: 2 ms at 0, when the
///            front of each hit is flattened with the rest, to 30 ms at
///            full, when it gets through whole.
///   ceiling  after the makeup, a soft clip at 3.5 dB over the loudest
///            hits (all of it from 20% of Squash), so the fronts that get
///            through are clipped and no louder than that.
///
/// The strips are as they were (their sends too): the bus adds what it
/// makes less what went in. With both dials at 0 none of it runs.
pub struct DrumBus {
    sq_lag: Lag,
    dr_lag: Lag,
    on_lag: Lag,
    pre_r: Ramp,
    post_r: Ramp,
    bd_r: Ramp,
    mk_r: Ramp,
    bc_r: Ramp,
    on_r: Ramp,
    comp: Compander,
    snap: f32,
    live: bool,
    x: Stereo,
    sr: f32,
}
impl DrumBus {
    pub fn new(sr: f32) -> DrumBus {
        let kr = krate(sr);
        DrumBus {
            sq_lag: Lag::new(0.1, kr),
            dr_lag: Lag::new(0.1, kr),
            on_lag: Lag::new(0.05, kr),
            pre_r: Ramp::default(),
            post_r: Ramp::default(),
            bd_r: Ramp::default(),
            mk_r: Ramp::default(),
            bc_r: Ramp::default(),
            on_r: Ramp::default(),
            comp: Compander::new(0.011, 0.1, sr),
            snap: -1.0,
            live: false,
            x: ZERO,
            sr,
        }
    }
    /// Whether the bus will run this block: the engine keeps what the drum
    /// strips put on the desk only then.
    pub fn wanted(&self, c: &[f32]) -> bool {
        self.live || c[ctl::DB_SQUASH] > 1e-4 || c[ctl::DB_DRIVE] > 1e-4
    }
    /// `drums` is what the drum strips put on the desk this block, which
    /// is in `desk` already.
    pub fn process(&mut self, drums: &Stereo, desk: &mut Stereo, c: &[f32]) {
        let (sq, dr) = (clipf(c[ctl::DB_SQUASH], 0.0, 1.0), clipf(c[ctl::DB_DRIVE], 0.0, 1.0));
        let s = self.sq_lag.next(sq);
        let d = self.dr_lag.next(dr);
        let on = self.on_lag.next(if sq > 1e-4 || dr > 1e-4 { 1.0 } else { 0.0 });
        let g = 1.0 + 5.0 * d;
        let slope = 1.0 - 0.75 * s;
        let (pre, post, bd) = (g / DRUM_REF, DRUM_REF / g.powf(0.6), (d * 5.0).min(1.0));
        let (mk, bc) = (dbamp(14.0 * s), (s * 5.0).min(1.0));
        if on <= 0.0 && self.on_r.cur <= 0.0 {
            if self.live {
                self.live = false;
                self.comp = Compander::new(0.011, 0.1, self.sr);
                self.snap = -1.0;
            }
            for (r, v) in [(&mut self.pre_r, pre), (&mut self.post_r, post), (&mut self.bd_r, bd), (&mut self.mk_r, mk), (&mut self.bc_r, bc), (&mut self.on_r, 0.0)] {
                r.snap(v);
            }
            return;
        }
        self.live = true;
        let snap = clipf(c[ctl::DB_SNAP], 0.0, 1.0);
        if snap != self.snap {
            self.snap = snap;
            self.comp.set_times(0.002 + 0.028 * snap, 0.1, self.sr);
        }
        for (r, v) in [(&mut self.pre_r, pre), (&mut self.post_r, post), (&mut self.bd_r, bd), (&mut self.mk_r, mk), (&mut self.bc_r, bc), (&mut self.on_r, on)] {
            r.target(v);
        }
        for i in 0..SUB {
            let (pre, post, bd) = (self.pre_r.next(), self.post_r.next(), self.bd_r.next());
            let mut det = 0.0f32;
            for ch in 0..2 {
                let dry = drums[ch][i];
                let x = dry + ((dry * pre).tanh() * post - dry) * bd;
                self.x[ch][i] = x;
                det = det.max(x.abs());
            }
            self.comp.detect(det);
        }
        self.comp.block(DRUM_THRESH, 1.0, slope);
        for i in 0..SUB {
            let gain = self.comp.gain() * self.mk_r.next();
            let (bc, on) = (self.bc_r.next(), self.on_r.next());
            for ch in 0..2 {
                let mut wet = self.x[ch][i] * gain;
                wet += (DRUM_CEIL * (wet / DRUM_CEIL).tanh() - wet) * bc;
                desk[ch][i] += sanitize(wet - drums[ch][i]) * on;
            }
        }
    }
}

// ---- desk out -----------------------------------------------------------

/// A high-pass to sweep over the whole mix, then the shared saturation and
/// its makeup. The saturation never raises the level. `x_console` is a
/// preamp ahead of the saturation, pushed: a soft clip that is not the same
/// both ways, then more around 650 Hz and less above 6 kHz.
pub struct DeskOut {
    con_lag: Lag,
    con_on: Lag,
    con_r: Ramp,
    con_on_r: Ramp,
    con_dc: [LeakDc; 2],
    con_pk: [Biquad; 2],
    con_sh: [Biquad; 2],
    con_live: bool,
    f_lag: Lag,
    use_lag: Lag,
    use_r: Ramp,
    drive_lag: Lag,
    drive_r: Ramp,
    mk_lag: Lag,
    mk_r: Ramp,
    hp1: [Biquad; 2],
    hp2: [Biquad; 2],
    // The stereo story (`x_stereo_story`): the width's lag and the split.
    w_lag: Lag,
    w_r: Ramp,
    w_hp: [[Biquad; 2]; 2],
    w_live: bool,
    sr: f32,
}
impl DeskOut {
    pub fn new(sr: f32) -> DeskOut {
        let kr = krate(sr);
        DeskOut {
            con_lag: Lag::new(0.1, kr),
            con_on: Lag::new(0.05, kr),
            con_r: Ramp::default(),
            con_on_r: Ramp::default(),
            con_dc: [LeakDc::new(0.9995, sr); 2],
            con_pk: [Biquad::default(); 2],
            con_sh: [Biquad::default(); 2],
            con_live: false,
            f_lag: Lag::new(0.08, kr),
            use_lag: Lag::new(0.05, kr),
            use_r: Ramp::default(),
            drive_lag: Lag::new(0.1, kr),
            drive_r: Ramp::default(),
            mk_lag: Lag::new(0.1, kr),
            mk_r: Ramp::default(),
            hp1: [Biquad::default(); 2],
            hp2: [Biquad::default(); 2],
            w_lag: Lag::new(0.05, kr),
            w_r: Ramp::default(),
            w_hp: [[Biquad::default(); 2]; 2],
            w_live: false,
            sr,
        }
    }
    pub fn process(&mut self, io: &mut Stereo, c: &[f32]) {
        let sr = self.sr;
        // The stereo story (`x_stereo_story`): what differs between the two
        // sides over 220 Hz, by `width` times, which the sequencer moves.
        // At 1 none of it runs.
        let w = self.w_lag.next(clipf(c[ctl::SQ_WIDTH], 0.0, 2.0)) - 1.0;
        if w.abs() > 1e-4 || self.w_r.cur.abs() > 1e-4 {
            if !self.w_live {
                self.w_live = true;
                self.w_hp = [[Biquad::new(hpf(220.0, sr)); 2]; 2];
                self.w_r.snap(0.0);
            }
            self.w_r.target(w);
            for i in 0..SUB {
                let hl = self.w_hp[0][0].next(io[0][i]);
                let hl = self.w_hp[0][1].next(hl);
                let hr = self.w_hp[1][0].next(io[1][i]);
                let hr = self.w_hp[1][1].next(hr);
                let side = (hl - hr) * 0.5 * self.w_r.next();
                io[0][i] += side;
                io[1][i] -= side;
            }
        } else {
            self.w_live = false;
        }
        let f = self.f_lag.next(clipf(c[ctl::D_SWEEP], 20.0, 8000.0));
        let us = self.use_lag.next(if f > 21.0 { 1.0 } else { 0.0 });
        let hp_on = us > 1e-5 || self.use_r.cur > 1e-5;
        self.use_r.target(us);
        self.drive_r.target(self.drive_lag.next(clipf(c[ctl::D_DRIVE], 1.0, 16.0)));
        self.mk_r.target(self.mk_lag.next(clipf(c[ctl::D_MAKEUP], 1.0, 2.0)));
        if hp_on {
            let a = bhipass(f, 1.0 / 0.541, sr);
            let b = bhipass(f, 1.0 / 1.307, sr);
            for ch in 0..2 {
                self.hp1[ch].target(a);
                self.hp2[ch].target(b);
            }
        }
        // The console. At 0 none of it runs and the mix goes past it.
        let want = clipf(c[ctl::D_CONSOLE], 0.0, 1.0);
        let con = self.con_lag.next(want);
        let con_on = self.con_on.next(if want > 0.0005 { 1.0 } else { 0.0 });
        let console = con_on > 0.0 || self.con_on_r.cur > 0.0;
        if console {
            self.con_r.target(con);
            self.con_on_r.target(con_on);
            let pk = bpeakeq(650.0, 1.0, 2.5 * con, sr);
            let sh = bhishelf(6000.0, 1.0, -2.0 * con, sr);
            for ch in 0..2 {
                if !self.con_live {
                    self.con_dc[ch] = LeakDc::new(0.9995, sr);
                    self.con_pk[ch] = Biquad::new(pk);
                    self.con_sh[ch] = Biquad::new(sh);
                }
                self.con_pk[ch].target(pk);
                self.con_sh[ch].target(sh);
            }
            self.con_live = true;
        } else {
            self.con_live = false;
            self.con_r.snap(con);
            self.con_on_r.snap(0.0);
        }
        for i in 0..SUB {
            let u = self.use_r.next();
            let drive = self.drive_r.next();
            let mk = self.mk_r.next();
            let (cc, c_on) = if console { (self.con_r.next(), self.con_on_r.next()) } else { (0.0, 0.0) };
            for ch in 0..2 {
                let mut s = io[ch][i];
                if hp_on {
                    let x = self.hp2[ch].next(self.hp1[ch].next(s));
                    s = (x * u) + (s * (1.0 - u));
                }
                if console {
                    let pre = self.con_dc[ch].next((s + (0.18 * cc * s * s)).tanh());
                    let pre = self.con_sh[ch].next(self.con_pk[ch].next(pre));
                    s += (pre - s) * c_on;
                }
                s = (s * drive).tanh() / drive;
                io[ch][i] = sanitize(s * mk);
            }
        }
    }
}

// ---- outside sound ------------------------------------------------------

/// A buffer of mono sound the engine holds: a recording, or a spoken line.
#[derive(Clone, Default)]
pub struct Clip {
    pub data: Vec<f32>,
    pub sr: f32,
}

#[inline]
fn read_lin(d: &[f32], pos: f64) -> f32 {
    if pos < 0.0 || d.is_empty() {
        return 0.0;
    }
    let i = pos as usize;
    if i + 1 >= d.len() {
        return if i < d.len() { d[i] } else { 0.0 };
    }
    let f = (pos - i as f64) as f32;
    d[i] + (d[i + 1] - d[i]) * f
}

/// A slice of a microphone recording, high-passed and soft-clipped: it is
/// meant to be heard in the echo, not as a sample.
#[derive(Clone, Default)]
pub struct MicPlay {
    pub on: bool,
    wait: usize,
    clip: usize,
    pos: f64,
    inc: f64,
    amp: f32,
    t_pos: f32,
    t_neg: f32,
    g_l: f32,
    g_r: f32,
    env: Env,
    hp1: Biquad,
    hp2: Biquad,
    radio: Biquad,
    dark: Biquad,
    // The stretch (`x_mic_stretch`): where the slice began, how fast it is
    // gone through, a grain's length in samples, and where this one is.
    pos0: f64,
    speed: f64,
    grain: usize,
    gk: usize,
    gj: usize,
    // The voice as an instrument (`x_mic_inst`): how hard it is driven into
    // the soft clip, and what it is brought up by after it.
    pre: f32,
    post: f32,
    // Its phaser: four stages, and their coefficient (0 for none).
    ap: [Fos; 4],
    apc: f64,
    phased: bool,
    // The collage's (`x_mic_collage`): the samples played, from which of
    // them the pitch falls, and by what it is multiplied every sample.
    age: usize,
    droop_at: usize,
    droop_k: f64,
}
impl MicPlay {
    /// The collage's and the choir's: the slice backwards; its pitch
    /// falling by `droop` semitones over the last four tenths of the
    /// note, as a tape stopping; and an attack of 60 ms.
    pub fn collage(&mut self, rev: f32, droop: f32, soft: f32, dur: f32, sr: f32) {
        if rev > 0.5 {
            self.inc = -self.inc;
        }
        if droop > 0.0 {
            let n = (dur * 0.4 * sr).max(1.0) as f64;
            self.droop_at = (dur * 0.6 * sr) as usize;
            self.droop_k = 2f64.powf(-(clipf(droop, 0.0, 12.0) as f64) / 12.0).powf(1.0 / n);
        }
        if soft > 0.5 {
            let rel = clipf(dur * 0.25, 0.012, 0.06);
            self.env = Env::linen(0.06, (dur - 0.06 - rel).max(0.03), rel, 1.0, Curve::Sine);
        }
    }
    /// A note of the voice as an instrument: with `snap` it starts in 3 ms
    /// and ends as fast; `drive` pushes it into the soft clip and `gain`
    /// brings it up after. At 0, 0 and 1 the slice is as it was.
    /// `sweep`, 0 to 1, is a phaser of four stages with its notches from
    /// 300 Hz up three and a half octaves; under 0 there is none.
    pub fn played(&mut self, drive: f32, snap: f32, gain: f32, dur: f32, sweep: f32, sr: f32) {
        self.phased = sweep >= 0.0;
        if self.phased {
            let tn = (std::f64::consts::PI * 300.0 * 2f64.powf(clipf(sweep, 0.0, 1.0) as f64 * 3.5) / sr as f64).tan();
            self.apc = (tn - 1.0) / (tn + 1.0);
            self.ap = [Fos::default(); 4];
        }
        let d = clipf(drive, 0.0, 1.0);
        self.pre = 1.0 + (d * 14.0);
        self.post = gain / (1.0 + (d * 14.0)).powf(0.75);
        if snap > 0.5 {
            let (att, rel) = (0.003, clipf(dur * 0.25, 0.012, 0.06));
            self.env = Env::linen(att, (dur - att - rel).max(0.03), rel, 1.0, Curve::Sine);
        }
    }
    /// The old sampler's time stretch: the slice is played in grains at
    /// its own pitch, each begun only `speed` of a grain after the one
    /// before, so it goes by slower and some of every grain is heard
    /// twice. A grain fades in and out over 3 ms. With `speed` 0 the slice
    /// is played as it is.
    pub fn stretch(&mut self, speed: f32, grain: f32, sr: f32) {
        self.speed = if speed > 0.0 { clipf(speed, 0.25, 1.0) as f64 } else { 0.0 };
        self.grain = ((clipf(grain, 0.02, 0.2) * sr) as usize).max(64);
        self.pos0 = self.pos;
        self.gk = 0;
        self.gj = 0;
    }
    #[allow(clippy::too_many_arguments)]
    pub fn start(&mut self, clip: usize, c: &Clip, start: f32, dur: f32, amp: f32, rate: f32, tone: f32, pan: f32, wait: usize, sr: f32) {
        self.on = true;
        self.wait = wait;
        self.clip = clip;
        self.pos = (start * c.sr) as f64;
        self.inc = (rate * c.sr / sr) as f64;
        self.amp = amp;
        self.t_pos = clipf(tone, 0.0, 1.0);
        self.t_neg = clipf(-tone, 0.0, 1.0);
        self.g_l = clipf(1.0 - pan.max(0.0), 0.0, 1.0);
        self.g_r = clipf(1.0 + pan.min(0.0), 0.0, 1.0);
        let att = if dur < 0.6 { 0.015 } else { 0.03 };
        let rel = if dur < 0.6 { clipf(dur * 0.35, 0.03, 0.25) } else { 0.25 };
        self.env = Env::linen(att, (dur - att - rel).max(0.03), rel, 1.0, Curve::Sine);
        let h = hpf(140.0, sr);
        self.hp1 = Biquad::new(h);
        self.hp2 = Biquad::new(h);
        self.radio = Biquad::new(bpf(1150.0, 0.55, sr));
        self.dark = Biquad::new(lpf(850.0, sr));
        self.pre = 1.0;
        self.post = 1.0;
        self.phased = false;
        self.age = 0;
        self.droop_at = 0;
        self.droop_k = 1.0;
    }
    pub fn render(&mut self, clips: &[Clip], out: &mut Stereo, sr: f32) {
        let Some(c) = clips.get(self.clip) else {
            self.on = false;
            return;
        };
        let dry = (1.0 - self.t_pos - self.t_neg).max(0.0);
        let fade = (0.003 * sr) as usize;
        for i in std::mem::take(&mut self.wait)..SUB {
            let s = if self.speed > 0.0 {
                let at = self.pos0 + (self.inc * ((self.gj * self.grain) as f64 * self.speed + self.gk as f64));
                let win = (self.gk.min(self.grain - self.gk) as f32 / fade as f32).min(1.0);
                self.gk += 1;
                if self.gk >= self.grain {
                    self.gk = 0;
                    self.gj += 1;
                }
                read_lin(&c.data, at) * win
            } else {
                let s = read_lin(&c.data, self.pos);
                self.pos += self.inc;
                if self.droop_k != 1.0 {
                    if self.age >= self.droop_at {
                        self.inc *= self.droop_k;
                    }
                    self.age += 1;
                }
                s
            };
            let mut s = self.hp2.next(self.hp1.next(s));
            if self.t_pos > 0.0 || self.t_neg > 0.0 {
                let r = self.radio.next(s) * 2.2;
                let d = self.dark.next(s) * 1.15;
                s = (s * dry) + (r * self.t_pos) + (d * self.t_neg);
            }
            if self.phased {
                let mut y = s as f64;
                for f in self.ap.iter_mut() {
                    y = f.next(y, self.apc, 1.0, -self.apc);
                }
                s = (s + y as f32 * 0.6) * 0.7;
            }
            let v = (s * self.env.next(sr) * self.amp * 0.35 * self.pre).tanh() * self.post;
            out[0][i] += v * self.g_l;
            out[1][i] += v * self.g_r;
            if self.env.done {
                self.on = false;
                break;
            }
        }
    }
}

const BANDS: usize = 18;

/// A spoken line through a channel vocoder. The speech only opens and
/// closes eighteen bands of the carrier, which is the riddim's chord in
/// saws with a little noise for the consonants, so what comes out is the
/// chord talking. None of the speech itself reaches the output.
/// `NewsExtra` says what each of the later arguments does; where they
/// rest, the samples are the ones this made before it had them.
#[derive(Clone)]
pub struct News {
    pub on: bool,
    wait: usize,
    clip: usize,
    pos: f64,
    inc: f64,
    env: Env,
    mod_hp: Biquad,
    saws: [[Saw; 3]; 4],
    freqs: [f32; 4],
    ana: [Biquad; BANDS],
    syn: [Biquad; BANDS],
    amp: [Amplitude; BANDS],
    breath: f32,
    pulse: f32,
    pulse_osc: Sine,
    pulse_hz: f32,
    pv: Ramp,
    g_l: f32,
    g_r: f32,
    // The later arguments.
    plain: bool,
    voiced: f32,
    hold: f32,
    hold_inc: f64,
    hold_ph: f64,
    held: [f32; BANDS],
    held_lag: [Lag; BANDS],
    last: [f32; BANDS],
    t: usize,
    tail: bool,
    tail_at: usize,
    pre_at: usize,
    whole: usize,
    tail_mix: Lag,
    ens: f32,
    ens_buf: [f32; ENS_LEN],
    ens_w: usize,
    ens_lfo: [[Sine; 2]; 3],
    /// Samples left after the envelope, for the ensemble's delays.
    ring: usize,
}
const ENS_LEN: usize = 8192;
impl News {
    pub fn new() -> News {
        News {
            on: false,
            wait: 0,
            clip: 0,
            pos: 0.0,
            inc: 1.0,
            env: Env::default(),
            mod_hp: Biquad::default(),
            saws: [[Saw::default(); 3]; 4],
            freqs: [110.0; 4],
            ana: [Biquad::default(); BANDS],
            syn: [Biquad::default(); BANDS],
            amp: [Amplitude::default(); BANDS],
            breath: 0.3,
            pulse: 0.0,
            pulse_osc: Sine::default(),
            pulse_hz: 4.0,
            pv: Ramp::default(),
            g_l: 1.0,
            g_r: 1.0,
            plain: true,
            voiced: 1.0,
            hold: 0.0,
            hold_inc: 0.0,
            hold_ph: 1.0,
            held: [0.0; BANDS],
            held_lag: [Lag::default(); BANDS],
            last: [0.0; BANDS],
            t: 0,
            tail: false,
            tail_at: 0,
            pre_at: 0,
            whole: 0,
            tail_mix: Lag::default(),
            ens: 0.0,
            ens_buf: [0.0; ENS_LEN],
            ens_w: 0,
            ens_lfo: [[Sine::default(); 2]; 3],
            ring: 0,
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn start(&mut self, clip: usize, c: &Clip, start: f32, dur: f32, rate: f32, freqs: [f32; 4], breath: f32, pulse: f32, pulse_hz: f32, pan: f32, x: NewsExtra, wait: usize, sr: f32) {
        *self = News::new();
        self.on = true;
        self.wait = wait;
        self.clip = clip;
        self.pos = (start * c.sr) as f64;
        self.inc = (rate * c.sr / sr) as f64;
        let tail = if x.tail > 0.0 { x.tail } else { 0.0 };
        let whole = dur + tail;
        self.env = Env::linen(0.02, (whole - 0.1).max(0.05), 0.08, 1.0, Curve::Lin);
        self.mod_hp = Biquad::new(hpf(90.0, sr));
        self.freqs = freqs;
        let mouth = clipf(x.formant, 0.5, 1.6);
        let ratio = (7200.0f32 / 170.0).powf(1.0 / 17.0);
        let mut f = 170.0f32;
        for b in 0..BANDS {
            let co = bpf(f.min(sr * 0.45), 0.16, sr);
            self.ana[b] = Biquad::new(co);
            self.syn[b] = Biquad::new(if mouth == 1.0 { co } else { bpf((f * mouth).min(sr * 0.45), 0.16, sr) });
            self.amp[b] = Amplitude::new(x.att, x.rel, sr);
            self.held_lag[b] = Lag::new(0.006, sr);
            f *= ratio;
        }
        self.breath = clipf(breath, 0.0, 1.0);
        self.pulse = clipf(pulse, 0.0, 1.0);
        self.pulse_hz = clipf(pulse_hz, 0.5, 20.0);
        self.pulse_osc = Sine::new(0.5 * std::f32::consts::PI);
        self.g_l = clipf(1.0 - pan.max(0.0), 0.0, 1.0);
        self.g_r = clipf(1.0 + pan.min(0.0), 0.0, 1.0);
        self.voiced = clipf(x.voiced, 0.0, 1.0);
        self.hold = clipf(x.hold, 0.0, 1.0);
        self.hold_inc = (clipf(x.hold_hz, 0.5, 40.0) / sr) as f64;
        self.tail = tail > 0.0;
        let at = (dur - 0.2).max(0.05);
        self.tail_at = (at * sr) as usize;
        self.pre_at = ((at - 0.3).max(0.0) * sr) as usize;
        self.whole = (whole * sr) as usize;
        self.tail_mix = Lag::new(0.03, sr);
        self.ens = clipf(x.ens, 0.0, 1.0);
        let third = 2.0 * std::f32::consts::PI / 3.0;
        for (k, l) in self.ens_lfo.iter_mut().enumerate() {
            *l = [Sine::new(third * k as f32), Sine::new(third * k as f32 * 1.7)];
        }
        self.ring = if self.ens > 0.0 { (0.04 * sr) as usize } else { 0 };
        self.plain = self.hold == 0.0 && !self.tail && self.ens == 0.0 && self.voiced == 1.0;
    }
    /// The ensemble's line, `d` samples back, as `DelayC` reads.
    #[inline]
    fn ens_tap(&self, d: f32) -> f32 {
        let d = d.max(1.0);
        let i = d as usize;
        let f = d - i as f32;
        let at = |k: usize| self.ens_buf[self.ens_w.wrapping_sub(k) & (ENS_LEN - 1)];
        let (y0, y1, y2, y3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * f + c2) * f + c1) * f + y1
    }
    pub fn render(&mut self, clips: &[Clip], out: &mut Stereo, sr: f32, rng: &mut Xo) {
        let Some(c) = clips.get(self.clip) else {
            self.on = false;
            return;
        };
        let isr = 1.0 / sr;
        let kr = krate(sr);
        // `pulse` opens and closes the carrier in time.
        self.pv.target(1.0 - (self.pulse * 0.85 * (0.5 - (self.pulse_osc.next(self.pulse_hz, 1.0 / kr) * 0.5))));
        let m = [0.5, 1.004, 2.003];
        let a = [0.7, 1.0, 0.5];
        for i in std::mem::take(&mut self.wait)..SUB {
            let speech = self.mod_hp.next(read_lin(&c.data, self.pos));
            self.pos += self.inc;
            let mut car = 0.0;
            for (j, f) in self.freqs.iter().enumerate() {
                for k in 0..3 {
                    car += self.saws[j][k].next(f * m[k], isr) * a[k];
                }
            }
            if self.plain {
                // As first built, sample for sample.
                car = (car * 0.1 + rng.bi() * self.breath * 0.2) * self.pv.next();
                let mut sig = 0.0;
                for b in 0..BANDS {
                    let e = self.amp[b].next(self.ana[b].next(speech));
                    sig += self.syn[b].next(car) * e;
                }
                let v = (sig * self.env.next(sr) * 24.0).tanh();
                out[0][i] += v * self.g_l;
                out[1][i] += v * self.g_r;
                if self.env.done {
                    self.on = false;
                    break;
                }
                continue;
            }
            car = (car * 0.1 * self.voiced + rng.bi() * (self.breath * 0.2 + (1.0 - self.voiced) * WHISPER)) * self.pv.next();
            // The clock of the held vowels, and where the held tail begins.
            let in_tail = self.tail && self.t >= self.tail_at;
            self.hold_ph += self.hold_inc;
            let tick = self.hold_ph >= 1.0;
            if tick {
                self.hold_ph -= 1.0;
            }
            let pre = self.t == self.pre_at;
            let tm = self.tail_mix.next(if in_tail { 1.0 } else { 0.0 });
            let mut sig = 0.0;
            for b in 0..BANDS {
                let e = self.amp[b].next(self.ana[b].next(speech));
                self.held[b] = if tick && !in_tail { e } else { self.held[b].max(e) };
                let h = self.held_lag[b].next(self.held[b]);
                let quiet = if in_tail { 0.0 } else { e };
                self.last[b] = if pre { quiet } else { self.last[b].max(quiet) };
                let g = ((e + (((h * 0.5) - e) * self.hold)) * (1.0 - tm)) + (self.last[b] * 0.5 * tm);
                sig += self.syn[b].next(car) * g;
            }
            let fade = if in_tail {
                1.0 - 0.7 * clipf((self.t - self.tail_at) as f32 / ((self.whole.saturating_sub(self.tail_at)) as f32).max(0.05 * sr), 0.0, 1.0)
            } else {
                1.0
            };
            self.t += 1;
            let v = if self.env.done { 0.0 } else { (sig * self.env.next(sr) * fade * 24.0).tanh() };
            if self.ens > 0.0 {
                self.ens_w = (self.ens_w + 1) & (ENS_LEN - 1);
                self.ens_buf[self.ens_w] = v;
                let mut w = [0.0f32; 3];
                for (k, l) in self.ens_lfo.iter_mut().enumerate() {
                    let d = 0.012 + l[0].next(0.63, isr) * 0.0032 + l[1].next(5.9, isr) * 0.0006;
                    w[k] = d;
                }
                let w = [self.ens_tap(w[0] * sr), self.ens_tap(w[1] * sr), self.ens_tap(w[2] * sr)];
                let dry = v * (1.0 - self.ens * 0.4);
                out[0][i] += (dry + (w[0] + w[1] * 0.5) * self.ens * 0.6) * self.g_l;
                out[1][i] += (dry + (w[2] + w[1] * 0.5) * self.ens * 0.6) * self.g_r;
            } else {
                out[0][i] += v * self.g_l;
                out[1][i] += v * self.g_r;
            }
            if self.env.done {
                if self.ring == 0 {
                    self.on = false;
                    break;
                }
                self.ring -= 1;
            }
        }
    }
}
impl Default for News {
    fn default() -> Self {
        News::new()
    }
}

/// The noise of a whispered line (`voiced` 0), set so that it is as loud
/// as the chord saying the same line.
const WHISPER: f32 = 0.16;

// ---- tape in ------------------------------------------------------------

/// One stereo file, or four stems kept in step. Stopping and starting
/// ramps the speed, as a tape machine does.
pub struct Tape {
    /// Interleaved stereo, one per strip: tape, tdrums, tbass, tvocals,
    /// tother. Empty where there is none.
    pub bufs: [Vec<f32>; 5],
    pub buf_sr: f32,
    pos: f64,
    rate: Lag,
    rate_r: Ramp,
    trim: Lag,
    trim_r: Ramp,
    sr: f32,
}
impl Tape {
    pub fn new(sr: f32) -> Tape {
        let kr = krate(sr);
        Tape { bufs: Default::default(), buf_sr: sr, pos: 0.0, rate: Lag::new(0.2, kr), rate_r: Ramp::default(), trim: Lag::new(0.1, kr), trim_r: Ramp::default(), sr }
    }
    pub fn seek(&mut self, seconds: f32) {
        self.pos = (seconds * self.buf_sr) as f64;
    }
    pub fn frames(&self) -> usize {
        self.bufs.iter().map(|b| b.len() / 2).filter(|n| *n > 0).min().unwrap_or(0)
    }
    /// Writes each file to its strip's input; `live` is set for those.
    pub fn process(&mut self, c: &[f32], out: &mut [Stereo], live: &mut [bool]) {
        let rate = self.rate.next(clipf(c[ctl::T_RUN], 0.0, 1.0));
        let trim = self.trim.next(clipf(c[ctl::T_TRIM], 0.0, 1.0));
        let n = self.frames();
        if n == 0 || (rate < 1e-5 && self.rate_r.cur < 1e-5) {
            self.rate_r.cur = rate;
            self.trim_r.cur = trim;
            return;
        }
        self.rate_r.target(rate);
        self.trim_r.target(trim);
        let step = (self.buf_sr / self.sr) as f64;
        for i in 0..SUB {
            let r = self.rate_r.next();
            let g = r * self.trim_r.next();
            let p = self.pos;
            let i0 = p as usize % n;
            let i1 = (i0 + 1) % n;
            let f = (p - p.floor()) as f32;
            for (s, b) in self.bufs.iter().enumerate() {
                if b.is_empty() {
                    continue;
                }
                for ch in 0..2 {
                    let a = b[i0 * 2 + ch];
                    let v = a + (b[i1 * 2 + ch] - a) * f;
                    out[s][ch][i] += v * g;
                }
            }
            self.pos += step * r as f64;
            if self.pos >= n as f64 {
                self.pos -= n as f64;
            }
        }
        for (s, b) in self.bufs.iter().enumerate() {
            if !b.is_empty() {
                live[s] = true;
            }
        }
    }
    pub fn position(&self) -> f32 {
        (self.pos / self.buf_sr as f64) as f32
    }
}

/// Tests only: a sine straight into a strip's input.
#[derive(Clone, Copy, Default)]
pub struct DevIn {
    pub strip: usize,
    pub freq: f32,
    pub level: f32,
    osc: Sine,
    env: Lag,
}
impl DevIn {
    pub fn set(&mut self, strip: usize, freq: f32, level: f32, sr: f32) {
        self.strip = strip;
        self.freq = freq;
        self.level = level;
        self.env.set_time(0.05, sr);
    }
    pub fn on(&self) -> bool {
        self.level > 0.0 || self.env.y > 1e-7
    }
    pub fn render(&mut self, out: &mut Stereo, sr: f32) {
        for i in 0..SUB {
            let v = self.osc.next(self.freq, 1.0 / sr) * self.env.next(self.level);
            out[0][i] += v;
            out[1][i] += v;
        }
    }
}
