//! The master safety bus, and the calibration tones. A port of `sdMaster`
//! and the `sdCal*` SynthDefs in `engine/main.scd`.
//!
//! The chain: mono below 100 Hz, the subsonic filter, glue compression,
//! the sub-band RMS ceiling, the last section of the subsonic filter,
//! the limiter, the watchdog gate. The glue compressor is the only stage
//! that is not protective and the only one with controls. The limits are
//! constants from `safety.rs`: nothing at run time can change them.

use super::desk::Stereo;
use super::ugens::*;
use crate::events::ctl;
use crate::prng::Xo;
use crate::safety;

/// What the page's meters show, ten times a second.
#[derive(Clone, Copy, Default, Debug)]
pub struct Meter {
    pub spk_peak: f32,
    pub phone_peak: f32,
    pub sub_rms: f32,
    pub rms_gain: f32,
    pub gate: f32,
    pub cal_freq: f32,
}

pub struct Master {
    sr: f32,
    lo1: [Biquad; 2],
    lo2: [Biquad; 2],
    hi1: [Biquad; 2],
    hi2: [Biquad; 2],
    // Subsonic sections one and two, on the mono band and on each side.
    sub1: [Biquad; 3],
    sub2: [Biquad; 3],
    det_hp1: [Biquad; 2],
    det_hp2: [Biquad; 2],
    sc_lag: Lag,
    sc_r: Ramp,
    comp: Compander,
    mk_lag: Lag,
    mk_r: Ramp,
    mix_lag: Lag,
    mix_r: Ramp,
    slo1: [Biquad; 2],
    slo2: [Biquad; 2],
    shi1: [Biquad; 2],
    shi2: [Biquad; 2],
    pow_lag: Lag,
    gain_lag: Lag,
    sub3: [Biquad; 2],
    dc: [LeakDc; 2],
    lim: Limiter,
    // watchdog
    age: f32,
    beaten: bool,
    gate: Lag,
    gate_up: f64,
    gate_down: f64,
    gate_r: Ramp,
    bal: [Lag; 2],
    bal_r: [Ramp; 2],
    spk_amp: Amplitude,
    phone_amp: Amplitude,
    pub meter: Meter,
    rms_ceil: f32,
    cal_byp_cap: f32,
    sum: Stereo,
    det: [f32; SUB],
}

impl Master {
    pub fn new(sr: f32) -> Master {
        let kr = sr / SUB as f32;
        let sub = safety::SUBSONIC_HZ as f32;
        let b = |c| [Biquad::new(c); 2];
        Master {
            sr,
            lo1: b(lpf(100.0, sr)),
            lo2: b(lpf(100.0, sr)),
            hi1: b(hpf(100.0, sr)),
            hi2: b(hpf(100.0, sr)),
            // A 6th-order Butterworth high-pass in three sections. Section
            // Qs: 0.518, 1.932, and (last, after the RMS ceiling) 0.707.
            sub1: [Biquad::new(bhipass(sub, 1.0 / 0.5176, sr)); 3],
            sub2: [Biquad::new(bhipass(sub, 1.0 / 1.9319, sr)); 3],
            det_hp1: b(hpf(120.0, sr)),
            det_hp2: b(hpf(120.0, sr)),
            sc_lag: Lag::new(0.1, kr),
            sc_r: Ramp::default(),
            comp: Compander::new(0.03, 0.25, sr),
            mk_lag: Lag::new(0.1, kr),
            mk_r: Ramp::default(),
            mix_lag: Lag::new(0.1, kr),
            mix_r: Ramp::default(),
            slo1: b(lpf(160.0, sr)),
            slo2: b(lpf(160.0, sr)),
            shi1: b(hpf(160.0, sr)),
            shi2: b(hpf(160.0, sr)),
            pow_lag: Lag::new(0.4, sr),
            gain_lag: Lag::new(0.3, sr),
            sub3: b(hpf(sub, sr)),
            dc: [LeakDc::new(0.9995, sr); 2],
            lim: Limiter::new(dbamp(safety::LIM_DB as f32), 0.005, sr),
            age: f32::MAX,
            beaten: false,
            gate: Lag::default(),
            gate_up: Lag::coef(1.0, kr),
            gate_down: Lag::coef(0.25, kr),
            gate_r: Ramp::default(),
            bal: [Lag::new(0.1, kr); 2],
            bal_r: [Ramp::default(); 2],
            spk_amp: Amplitude::new(0.005, 0.3, sr),
            phone_amp: Amplitude::new(0.005, 0.3, sr),
            meter: Meter { rms_gain: 1.0, ..Default::default() },
            rms_ceil: dbamp(safety::SUB_RMS_CEILING_DB as f32),
            cal_byp_cap: dbamp(safety::CAL_BYPASS_CAP_DB as f32),
            sum: [[0.0; SUB]; 2],
            det: [0.0; SUB],
        }
    }

    /// A heartbeat from the controller.
    pub fn beat(&mut self) {
        self.age = 0.0;
        self.beaten = true;
    }

    /// The limiter holds the signal back this many samples.
    pub fn latency(&self) -> usize {
        self.lim.latency()
    }

    /// One block. `mix` is the desk's output; `cal` is the calibration
    /// tones that bypass the subsonic filter. `spk` gets the gated output,
    /// `phone` the limiter's own (what a Mark records).
    pub fn process(&mut self, mix: &Stereo, cal: &Stereo, c: &[f32], spk: &mut Stereo, phone: &mut Stereo) {
        let sc = self.sc_lag.next(clipf(c[ctl::M_GLUE_SC_HPF], 0.0, 1.0));
        self.sc_r.target(sc);
        self.mk_r.target(self.mk_lag.next(clipf(c[ctl::M_GLUE_MAKEUP], 1.0, 2.82)));
        self.mix_r.target(self.mix_lag.next(clipf(c[ctl::M_GLUE_ON], 0.0, 1.0)));

        // Mono below 100 Hz, and two sections of the subsonic filter on
        // both bands, so they stay in phase.
        for i in 0..SUB {
            let mut low = [0.0f32; 2];
            let mut high = [0.0f32; 2];
            for ch in 0..2 {
                let s = sanitize(mix[ch][i]);
                low[ch] = self.lo2[ch].next(self.lo1[ch].next(s));
                high[ch] = self.hi2[ch].next(self.hi1[ch].next(s));
            }
            let mono = self.sub2[2].next(self.sub1[2].next((low[0] + low[1]) * 0.5));
            let scm = self.sc_r.next();
            let mut d = 0.0f32;
            let mut dh = 0.0f32;
            for ch in 0..2 {
                let h = self.sub2[ch].next(self.sub1[ch].next(high[ch]));
                let s = h + mono;
                self.sum[ch][i] = s;
                d = d.max(s.abs());
                // The glue listens to the whole mix, or above 120 Hz only.
                dh = dh.max(self.det_hp2[ch].next(self.det_hp1[ch].next(s)).abs());
            }
            let det = (dh * scm) + (d * (1.0 - scm));
            self.det[i] = det;
            self.comp.detect(det);
        }
        // Glue compression, both channels moved together.
        self.comp.block(clipf(c[ctl::M_GLUE_THRESH], 0.03, 1.0), 1.0, clipf(c[ctl::M_GLUE_SLOPE], 0.16, 1.0));

        // The watchdog: closed until the first heartbeat, and closes again
        // when heartbeats stop.
        self.age += SUB as f32 / self.sr;
        let alive = if self.beaten && self.age < safety::WATCHDOG_S as f32 { 1.0 } else { 0.0 };
        let gate = self.gate.next_ud(alive, self.gate_up, self.gate_down);
        self.gate_r.target(gate);
        let bal = clipf(c[ctl::M_BAL], -1.0, 1.0);
        // The balance turns one channel down, never up.
        self.bal_r[0].target(self.bal[0].next(clipf(1.0 - bal, 0.0, 1.0)));
        self.bal_r[1].target(self.bal[1].next(clipf(1.0 + bal, 0.0, 1.0)));

        let mut last_rms = 0.0;
        let mut last_gain = 1.0;
        for i in 0..SUB {
            let g = self.comp.gain() * self.mk_r.next();
            let gm = self.mix_r.next();
            let mut lo = [0.0f32; 2];
            let mut hi = [0.0f32; 2];
            for ch in 0..2 {
                let s = self.sum[ch][i];
                let s = (s * g * gm) + (s * (1.0 - gm));
                // Sub-band RMS ceiling: its own split, higher than the
                // mono split, so sustained bass cannot leak around it.
                lo[ch] = self.slo2[ch].next(self.slo1[ch].next(s));
                hi[ch] = self.shi2[ch].next(self.shi1[ch].next(s));
            }
            // The mean of the two channels' power.
            let rms = self.pow_lag.next((lo[0] * lo[0] + lo[1] * lo[1]) * 0.5).max(0.0).sqrt();
            let rg = self.gain_lag.next((self.rms_ceil / rms.max(0.00001)).min(1.0));
            last_rms = rms;
            last_gain = rg;
            let mut safe = [0.0f32; 2];
            for ch in 0..2 {
                // Third section of the subsonic filter, placed last so
                // nothing after the ceiling can add subsonics, and the DC
                // blocker.
                let s = hi[ch] + lo[ch] * rg;
                safe[ch] = self.dc[ch].next(self.sub3[ch].next(s));
                // Calibration tones that bypass the filter enter here,
                // hard-capped. This is the only path around the filters.
                safe[ch] += clipf(sanitize(cal[ch][i]), -self.cal_byp_cap, self.cal_byp_cap);
            }
            let (l, r) = self.lim.next(safe[0], safe[1]);
            let lim = [sanitize(l), sanitize(r)];
            let gt = self.gate_r.next();
            let b = [self.bal_r[0].next(), self.bal_r[1].next()];
            let mut pk = 0.0f32;
            for ch in 0..2 {
                phone[ch][i] = lim[ch];
                let s = clipf(lim[ch] * gt * b[ch], -1.0, 1.0);
                spk[ch][i] = s;
                pk = pk.max(s.abs());
            }
            self.spk_amp.next(pk);
            self.phone_amp.next(lim[0].abs().max(lim[1].abs()));
        }
        self.meter.spk_peak = self.spk_amp.y;
        self.meter.phone_peak = self.phone_amp.y;
        self.meter.sub_rms = last_rms;
        self.meter.rms_gain = last_gain;
        self.meter.gate = gate;
    }
}

/// One calibration tone: a sine, a slow sweep or pink noise, behind hard
/// caps; or, for tests only, an uncapped sine.
#[derive(Clone)]
pub struct Tone {
    pub on: bool,
    kind: u8,
    gate: bool,
    env: f32,
    att: f32,
    rel: f32,
    osc: Sine,
    freq: f32,
    freq_lag: Lag,
    f0: f32,
    f1: f32,
    pos: f64,
    dur: f32,
    run: bool,
    level: f32,
    level_lag: Lag,
    pub bypass: bool,
    pink: Option<Pink>,
    cap: f32,
}
impl Default for Tone {
    fn default() -> Tone {
        Tone {
            on: false,
            kind: 0,
            gate: false,
            env: 0.0,
            att: 0.5,
            rel: 0.3,
            osc: Sine::default(),
            freq: 50.0,
            freq_lag: Lag::default(),
            f0: 50.0,
            f1: 50.0,
            pos: 0.0,
            dur: 90.0,
            run: true,
            level: 0.0,
            level_lag: Lag::default(),
            bypass: false,
            pink: None,
            cap: 0.0,
        }
    }
}
impl Tone {
    pub fn start(&mut self, kind: u8, a: f32, b: f32, level: f32, bypass: bool, dur: f32, sr: f32) {
        let kr = sr / SUB as f32;
        *self = Tone::default();
        self.on = true;
        self.kind = kind;
        self.gate = true;
        // The caps are compiled in. The development sine has none: the
        // controller only ever asks for it from the tests.
        self.cap = if kind == 3 { f32::MAX } else { dbamp(safety::CAL_CAP_DB as f32) };
        if kind == 3 {
            self.att = 0.2;
            self.rel = 0.2;
        }
        self.freq = clipf(a, 15.0, 2000.0);
        if kind == 3 {
            self.freq = a;
        }
        self.f0 = a;
        self.f1 = b;
        self.dur = dur;
        self.level = level;
        self.bypass = bypass;
        self.freq_lag = Lag::new(0.1, kr);
        self.level_lag = Lag::new(0.2, kr);
    }
    pub fn stop(&mut self) {
        self.gate = false;
    }
    pub fn set(&mut self, key: u8, value: f32) {
        match key {
            0 => self.freq = clipf(value, 15.0, 2000.0),
            1 => self.level = value,
            _ => self.run = value > 0.0,
        }
    }
    pub fn freq(&self) -> f32 {
        self.freq
    }
    pub fn render(&mut self, out: &mut Stereo, sr: f32, rng: &mut Xo) {
        let isr = 1.0 / sr;
        let level = if self.kind == 3 { self.level } else { self.level_lag.next(clipf(self.level, 0.0, self.cap)) };
        let f = match self.kind {
            1 => {
                // A slow sweep, which can be paused.
                if self.run {
                    self.pos = (self.pos + (SUB as f64 / sr as f64) / self.dur.max(5.0) as f64).min(1.0);
                }
                self.freq = clipf(self.f0 * (self.f1 / self.f0).powf(self.pos as f32), 15.0, 2000.0);
                self.freq
            }
            0 => self.freq_lag.next(self.freq),
            _ => self.freq,
        };
        if self.kind == 2 && self.pink.is_none() {
            self.pink = Some(Pink::new(rng));
        }
        for i in 0..SUB {
            if self.gate {
                self.env = (self.env + isr / self.att).min(1.0);
            } else {
                self.env -= isr / self.rel;
                if self.env <= 0.0 {
                    self.env = 0.0;
                    self.on = false;
                }
            }
            let s = match self.kind {
                2 => self.pink.as_mut().unwrap().next(rng),
                _ => self.osc.next(f, isr),
            };
            let v = clipf(s * level * self.env, -self.cap, self.cap);
            out[0][i] += v;
            out[1][i] += v;
            if !self.on {
                break;
            }
        }
    }
}
