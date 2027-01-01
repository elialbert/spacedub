//! The sound engine: everything that makes or shapes sound, stepped in
//! control blocks of 64 samples. It is what scsynth was. Events arrive
//! stamped with a frame and are kept until then; inside `process` nothing
//! is allocated note by note (the spring's tank is made again each time
//! it comes to rest, and a calibration tone makes its noise once).
//!
//! The order of one block, as the node order in `engine/desk.scd`:
//!
//!   sources (the band, room tone, tape, outside voices) -> strip inputs
//!   source strips: HPF, fader, mute, sends   -> desk bus, send buses
//!   effects: echo, spring, chamber           -> their return strips' inputs
//!   return strips: sends go to the feedback buses, read one block late
//!   desk out: sweep HPF, bus drive           -> the master's mix
//!   master: the safety bus                   -> out

use super::band::{Band, Cx};
use super::desk::{Chamber, Chorus, Clip, Cloud, DeskOut, DevIn, DrumBus, Echo, Gate, MicPlay, News, Ring, Room, Rumble, Spring, Stereo, Strip, Tape, Tunnel, DRUM_STRIPS, ZERO};
use super::master::{Master, Meter, Tone};
use super::organic::Dials;
use super::ugens::{clipf, Lag, SUB};
use super::ugens::Ramp;
use super::creative::{Glitch, Listen, MicSynth, Resonator, SpecPan, VocodeInst, ORBIT};
use crate::events::{ctl, Event, NSTRIP, S_CHAMBER, S_ECHO, S_MIC, S_NEWS, S_ROOM, S_SPRING, S_TAPE};
use crate::prng::Xo;
use crate::safety;

const RING_SECONDS: usize = 30;
/// The strips the chorus is on (`x_chorus`): stab, skank, organ, melodica.
const CHORUSED: [usize; 4] = [6, 7, 8, 9];

/// A band note more than this late is not played.
const LATE_NOTE_S: f32 = 0.06;
pub struct Engine {
    pub sr: f32,
    pub ctl: Vec<f32>,
    pub frame: u64,
    queue: Vec<Event>,
    next_due: u64,
    /// Notes left out because they came too late (see `block`).
    pub dropped: u64,
    rng: Xo,
    band: Band,
    strips: Vec<Strip>,
    echo: Echo,
    spring: Spring,
    chamber: Chamber,
    cloud: Cloud,
    tunnels: [Tunnel; 2],
    ring_mod: Ring,
    rumble: Rumble,
    /// On the stab, the skank, the organ and the melodica.
    chorus: [Chorus; 4],
    /// The gated room, on the snare's strip.
    gate: Gate,
    /// The drum bus, over the four drum strips.
    drum_bus: DrumBus,
    room: Room,
    desk_out: DeskOut,
    master: Master,
    tape: Tape,
    mic: [MicPlay; 6],
    /// Which of those play to the vocoder only (`x_vocode_mute`).
    mic_voc: [bool; 6],
    news: [News; 3],
    pub mic_clips: Vec<Clip>,
    /// Where each recording is loudest (`mic_spots`), for the voice as an
    /// instrument.
    pub mic_spots: Vec<Vec<f32>>,
    /// The pitch of the recording at each of those places, in Hz (0 where it
    /// has none): the voice as an instrument is tuned by it.
    pub mic_f0: Vec<Vec<f32>>,
    spread_lag: Lag,
    // MORE_CREATIVE_SOUNDS.md: the desk's new machines (`dsp/creative.rs`).
    move_lag: Lag,
    orbit_t: f64,
    spec_pan: [SpecPan; 2],
    chop: Lag,
    chop_r: Ramp,
    resonator: Resonator,
    glitch: Glitch,
    listen: Listen,
    vocode: VocodeInst,
    mic_synth: [MicSynth; 6],
    /// (A generator of their own: they draw nothing from the band's noise.)
    crng: Xo,
    pub news_clips: Vec<Clip>,
    dev_in: DevIn,
    tones: [Tone; 2],
    in_bus: Vec<Stereo>,
    live: Vec<bool>,
    fb: [Stereo; 3],
    fb_live: [bool; 3],
    /// The last 30 seconds of the limiter's output, going round.
    ring: Vec<f32>,
    ring_pos: usize,
    meter_count: usize,
    pub meter: Meter,
    pub meter_ready: bool,
    /// Each strip's loudest sample into the desk since the meters were
    /// last given out (after its fader and mute), and those of the time
    /// before, which is what the page is shown. Nothing reads them back.
    level_pk: [f32; NSTRIP],
    pub levels: [f32; NSTRIP],
    born: u64,
}

/// The loudest sample a strip put on the desk's bus, for its meter.
fn added(was: &Stereo, now: &Stereo) -> f32 {
    let mut pk = 0.0f32;
    for ch in 0..2 {
        for i in 0..SUB {
            pk = pk.max((now[ch][i] - was[ch][i]).abs());
        }
    }
    pk
}

fn any(b: &Stereo) -> bool {
    b[0].iter().chain(b[1].iter()).any(|x| x.abs() > 1e-9)
}

impl Engine {
    pub fn new(sr: f32, seed: u64) -> Engine {
        let mut rng = Xo::new(seed);
        let band = Band::new(sr, &mut rng);
        let echo = Echo::new(sr, &mut rng);
        let room = Room::new(sr, &mut rng);
        Engine {
            sr,
            ctl: ctl::defaults(),
            frame: 0,
            queue: Vec::with_capacity(8192),
            next_due: u64::MAX,
            dropped: 0,
            band,
            strips: (0..NSTRIP).map(|_| Strip::new(sr)).collect(),
            echo,
            spring: Spring::new(sr),
            chamber: Chamber::new(sr),
            cloud: Cloud::new(sr),
            tunnels: [Tunnel::new(sr), Tunnel::new(sr)],
            ring_mod: Ring::new(sr),
            rumble: Rumble::new(sr),
            chorus: [Chorus::new(sr), Chorus::new(sr), Chorus::new(sr), Chorus::new(sr)],
            gate: Gate::new(sr),
            drum_bus: DrumBus::new(sr),
            room,
            desk_out: DeskOut::new(sr),
            master: Master::new(sr),
            tape: Tape::new(sr),
            mic: Default::default(),
            mic_voc: [false; 6],
            news: Default::default(),
            mic_clips: Vec::new(),
            mic_spots: Vec::new(),
            mic_f0: Vec::new(),
            spread_lag: Lag::new(0.1, sr / SUB as f32),
            move_lag: Lag::new(0.2, sr / SUB as f32),
            orbit_t: 0.0,
            spec_pan: [SpecPan::new(sr), SpecPan::new(sr)],
            chop: Lag::new(0.006, sr / SUB as f32),
            chop_r: Ramp::default(),
            resonator: Resonator::new(sr),
            glitch: Glitch::new(sr),
            listen: Listen::new(sr),
            vocode: VocodeInst::new(sr),
            mic_synth: Default::default(),
            crng: Xo::new(0x6d63_735f_6e65_77),
            news_clips: Vec::new(),
            dev_in: DevIn::default(),
            tones: Default::default(),
            in_bus: vec![ZERO; NSTRIP],
            live: vec![false; NSTRIP],
            fb: [ZERO; 3],
            fb_live: [false; 3],
            ring: vec![0.0; RING_SECONDS * sr as usize * 2],
            ring_pos: 0,
            meter_count: 0,
            meter: Meter::default(),
            meter_ready: false,
            level_pk: [0.0; NSTRIP],
            levels: [0.0; NSTRIP],
            rng,
            born: 0,
        }
    }

    /// Queue an event. One whose frame has passed happens at once.
    pub fn push(&mut self, ev: Event) {
        let f = ev.frame();
        // The controller's sign of life comes every tick, and while the
        // page's sound is suspended nothing takes it out of the queue: a
        // page left open half an hour before Start had filled the queue
        // with them, and they had pushed out the dials the preset set. One
        // waiting is as good as many.
        if let (Event::Beat { .. }, Some(last @ Event::Beat { .. })) = (&ev, self.queue.last_mut()) {
            *last = ev;
            if f < self.next_due {
                self.next_due = f;
            }
            return;
        }
        if self.queue.len() >= 8192 {
            // Flooded: something is wrong upstream. Drop the oldest.
            self.queue.remove(0);
        }
        if f < self.next_due {
            self.next_due = f;
        }
        self.queue.push(ev);
    }
    /// Queue events from their flat form (see `Event::encode`).
    pub fn push_encoded(&mut self, mut buf: &[f64]) {
        while let Some((ev, used)) = Event::decode(buf) {
            self.push(ev);
            buf = &buf[used..];
        }
    }

    /// The limiter's look-ahead: what comes out is this many samples old.
    pub fn latency(&self) -> usize {
        self.master.latency()
    }

    fn apply(&mut self, ev: Event, wait: usize) {
        match ev {
            Event::Ctl { id, value, .. } => {
                if (id as usize) < self.ctl.len() && value.is_finite() {
                    self.ctl[id as usize] = value;
                }
            }
            Event::Note { voice, p, .. } => {
                self.band.mellow = clipf(self.ctl[ctl::ML_MELLOW], 0.0, 1.0);
                let dial = |i: usize| clipf(self.ctl[i], 0.0, 1.0);
                self.band.dials = Dials { warm: dial(ctl::NG_WARM), lead: dial(ctl::NG_LEAD), synth: dial(ctl::NG_LEAD_SYNTH), rough: dial(ctl::NG_LEAD_ROUGH), weird: dial(ctl::NG_LEAD_WEIRD), style: dial(ctl::NG_LEAD_STYLE), trim: self.ctl[ctl::BAND_TRIM] };
                let mut cx = Cx { sr: self.sr, isr: 1.0 / self.sr, lowest: safety::LOWEST_HZ as f32, rng: &mut self.rng };
                self.band.note(voice, &p, wait, &mut cx);
            }
            Event::Duck { .. } => {
                self.strips[0].duck();
                self.strips[1].duck();
                self.strips[2].duck();
                // And the space, where `x_space_duck` has given it a depth.
                for i in [S_ECHO, S_SPRING, S_CHAMBER, S_ROOM] {
                    if self.ctl[ctl::strip(i, ctl::S_DUCK_AMT)] > 0.0 {
                        self.strips[i].duck();
                    }
                }
                // (And the singing drums with it.)
                if self.ctl[ctl::strip(S_CHAMBER, ctl::S_DUCK_AMT)] > 0.0 && self.ctl[ctl::RS_MIX] > 0.0 {
                    self.resonator.duck();
                }
                // And the chords, where `x_pump` has.
                for i in crate::controller::PUMPED {
                    if self.ctl[ctl::strip(i, ctl::S_DUCK_AMT)] > 0.0 {
                        self.strips[i].duck();
                    }
                }
                if self.ctl[ctl::RM_MIX] > 0.0 {
                    self.rumble.duck();
                }
            }
            Event::Gate { .. } => {
                if self.ctl[ctl::GT_MIX] > 0.0 {
                    self.gate.open(&self.ctl);
                }
            }
            Event::Strike { .. } => self.spring.strike(&mut self.rng),
            Event::MicPlay { clip, start, dur, amp, rate, tone, pan, stretch, grain, drive, snap, gain, sweep, spot, tune, rev, droop, soft, .. } => {
                if let Some(c) = self.mic_clips.get(clip as usize) {
                    self.born += 1;
                    let i = self.mic.iter().position(|m| !m.on).unwrap_or((self.born % 6) as usize);
                    // (A note of the voice as an instrument starts where the
                    // recording is loud: `spot` picks which of those places.)
                    let which = self.mic_spots.get(clip as usize).filter(|sp| spot >= 0.0 && !sp.is_empty()).map(|sp| ((spot * sp.len() as f32) as usize).min(sp.len() - 1));
                    let start = which.map_or(start, |k| self.mic_spots[clip as usize][k]);
                    // (And is tuned: `tune` is the riddim's root, and the
                    // slice is played faster or slower, by half an octave at
                    // the most, so that its own pitch is a root.)
                    let f0 = which.map_or(0.0, |k| self.mic_f0[clip as usize][k]);
                    let rate = if tune > 0.0 && f0 > 0.0 {
                        let mut q = tune / f0;
                        while q > std::f32::consts::SQRT_2 {
                            q *= 0.5;
                        }
                        while q < std::f32::consts::FRAC_1_SQRT_2 {
                            q *= 2.0;
                        }
                        rate * q
                    } else {
                        rate
                    };
                    // (Backwards, `x_mic_collage`: from the slice's end.)
                    let start = if rev > 0.5 { start + dur * rate } else { start };
                    // (Where the voice as an instrument plays the vocoder,
                    // `x_vocode_src` to a third, and `x_vocode_mute` is up,
                    // its own sound goes to the vocoder only.)
                    self.mic_voc[i] = spot >= 0.0 && self.ctl[ctl::VC_MIX] > 1e-4 && self.ctl[ctl::VC_SRC] <= 0.33 && self.ctl[ctl::VC_MUTE] > 0.5;
                    self.mic[i].start(clip as usize, c, start, dur, amp, rate, tone, pan, wait, self.sr);
                    self.mic[i].stretch(stretch, grain, self.sr);
                    self.mic[i].played(drive, snap, gain, dur, sweep, self.sr);
                    self.mic[i].collage(rev, droop, soft, dur, self.sr);
                }
            }
            Event::NewsPlay { clip, start, dur, rate, freqs, breath, pulse, pulse_hz, pan, x, .. } => {
                if let Some(c) = self.news_clips.get(clip as usize) {
                    self.born += 1;
                    let i = self.news.iter().position(|m| !m.on).unwrap_or((self.born % 3) as usize);
                    self.news[i].start(clip as usize, c, start, dur, rate, freqs, breath, pulse, pulse_hz, pan, x, wait, self.sr);
                }
            }
            Event::MicSynth { clip, spot, freq, dur, amp, pan, gain, .. } => {
                if let Some(c) = self.mic_clips.get(clip as usize) {
                    self.born += 1;
                    let i = self.mic_synth.iter().position(|m| !m.on).unwrap_or((self.born % 6) as usize);
                    // (The first loud place from `spot` on that has a pitch;
                    // with none, the place itself, taken for 220 Hz.)
                    let spots = self.mic_spots.get(clip as usize).map(|v| v.as_slice()).unwrap_or(&[]);
                    let f0s = self.mic_f0.get(clip as usize).map(|v| v.as_slice()).unwrap_or(&[]);
                    let (start, f0) = if spots.is_empty() {
                        (spot * (c.data.len() as f32 / c.sr - 0.3).max(0.0), 220.0)
                    } else {
                        let k0 = ((spot * spots.len() as f32) as usize).min(spots.len() - 1);
                        let k = (0..spots.len()).map(|j| (k0 + j) % spots.len()).find(|j| f0s.get(*j).copied().unwrap_or(0.0) > 0.0).unwrap_or(k0);
                        let f = f0s.get(k).copied().unwrap_or(0.0);
                        (spots[k], if f > 0.0 { f } else { 220.0 })
                    };
                    self.mic_synth[i].start(clip as usize, c, start, f0, freq, dur, amp, pan, gain, wait, self.sr);
                }
            }
            Event::TapeSeek { pos, .. } => self.tape.seek(pos),
            Event::Tone { kind, a, b, level, bypass, dur } => {
                // The one before fades out under the new one.
                self.tones[0].stop();
                self.tones.swap(0, 1);
                self.tones[0].start(kind, a, b, level, bypass, dur, self.sr);
            }
            Event::ToneSet { key, value } => self.tones[0].set(key, value),
            Event::ToneStop => {
                self.tones[0].stop();
                self.tones[1].stop();
            }
            Event::DevIn { strip, freq, level } => self.dev_in.set((strip as usize).min(NSTRIP - 1), freq, level, self.sr),
            Event::Beat { .. } => self.master.beat(),
            Event::Panic => self.band.panic(),
        }
    }

}

/// The pitch of a recording in the 80 ms from `start`, in Hz, or 0 where it
/// has none: every fourth sample (the mean of four), the lag from 1/500 s
/// to 1/90 s at which it is most like itself, taken only where that is
/// half or more of its level. See `spotsOf` in desk.scd.
pub fn mic_f0(c: &Clip, start: f32) -> f32 {
    let i0 = (start * c.sr) as usize;
    let n = ((0.08 * c.sr) as usize).min(c.data.len().saturating_sub(i0)) / 4;
    let srd = c.sr as f64 / 4.0;
    let (lmin, lmax) = ((srd / 500.0) as usize, (srd / 90.0) as usize);
    if n < lmax + 100 || lmin < 2 {
        return 0.0;
    }
    let mut y: Vec<f64> = (0..n).map(|k| c.data[i0 + k * 4..i0 + k * 4 + 4].iter().map(|x| *x as f64).sum::<f64>() * 0.25).collect();
    let mean = y.iter().sum::<f64>() / n as f64;
    y.iter_mut().for_each(|x| *x -= mean);
    let m = n - lmax - 1;
    let r = |l: usize| -> f64 { (0..m).map(|i| y[i] * y[i + l]).sum() };
    let r0 = r(0);
    // (Written so that a recording with a sample that is no number stops
    // here: it went on with no lag found and read before the first one.)
    if !(r0 > 1e-9) {
        return 0.0;
    }
    let (mut best, mut at) = (f64::MIN, 0usize);
    for l in lmin..=lmax {
        let v = r(l);
        if v > best {
            best = v;
            at = l;
        }
    }
    if !(best / r0 >= 0.5) || at == 0 {
        return 0.0;
    }
    let (a, b, d) = (r(at - 1), best, r(at + 1));
    let den = a - (2.0 * b) + d;
    let lag = at as f64 + if den.abs() > 1e-12 { 0.5 * (a - d) / den } else { 0.0 };
    (srd / lag) as f32
}

/// Where each strip goes at full spread (`x_spread`): the hat, the stab,
/// the skank, the organ, the lead, the hand drums, the sigh, the siren, the
/// horn and the drone. The bass, the kick and the snare stay in the middle.
/// The same places as desk.scd's.
const SPREAD: [(usize, f32); 10] = [(5, 0.8), (6, -0.7), (7, 0.7), (8, -0.4), (9, 0.5), (10, -0.9), (11, 0.6), (12, -0.8), (13, -0.6), (14, 0.4)];

/// Where a recording is loudest: up to six places, the loudest first,
/// 0.3 s apart or more and half a second or more before the end (the
/// level of each 50 ms). See `spotsOf` in desk.scd.
pub fn mic_spots(c: &Clip) -> Vec<f32> {
    let win = (0.05 * c.sr) as usize;
    if win == 0 {
        return Vec::new();
    }
    let n = c.data.len() / win;
    let rms: Vec<f64> = (0..n).map(|i| c.data[i * win..(i + 1) * win].iter().map(|x| (*x as f64) * (*x as f64)).sum()).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| rms[*b].partial_cmp(&rms[*a]).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(b)));
    let lim = (c.data.len() as f32 / c.sr) - 0.5;
    let mut out: Vec<f32> = Vec::new();
    for i in order {
        let tm = (i * win) as f32 / c.sr;
        if out.len() < 6 && tm <= lim && out.iter().all(|o| (o - tm).abs() >= 0.3) {
            out.push(tm);
        }
    }
    out.iter().map(|tm| (tm - 0.01).max(0.0)).collect()
}

impl Engine {
    /// Recordings or spoken lines: the whole list at once. Called between
    /// blocks, not inside one.
    pub fn set_clips(&mut self, news: bool, clips: Vec<Clip>) {
        if news {
            for n in self.news.iter_mut() {
                n.on = false;
            }
            self.news_clips = clips;
        } else {
            for m in self.mic.iter_mut() {
                m.on = false;
            }
            self.mic_spots = clips.iter().map(mic_spots).collect();
            self.mic_f0 = clips.iter().zip(self.mic_spots.iter()).map(|(c, sp)| sp.iter().map(|t| mic_f0(c, *t)).collect()).collect();
            self.mic_clips = clips;
        }
    }
    /// A tape file for one of the five tape strips: interleaved stereo.
    pub fn set_tape(&mut self, slot: usize, data: Vec<f32>, sr: f32) {
        if slot < 5 {
            self.tape.bufs[slot] = data;
            self.tape.buf_sr = sr;
            self.tape.seek(0.0);
        }
    }
    pub fn clear_tape(&mut self) {
        for b in self.tape.bufs.iter_mut() {
            *b = Vec::new();
        }
    }

    fn block(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        // Events due in this block. Controls move at its start; notes
        // start on their own sample.
        let end = self.frame + SUB as u64;
        if self.next_due < end {
            let mut i = 0;
            let mut next = u64::MAX;
            while i < self.queue.len() {
                let f = self.queue[i].frame();
                if f < end {
                    let ev = self.queue.remove(i);
                    let wait = f.saturating_sub(self.frame) as usize;
                    // A note that comes long after its moment is left out
                    // (the controller was held up, or its messages were):
                    // a run of them would all sound at once. Controls are
                    // always set, late or not.
                    let stale = (f + (self.sr * LATE_NOTE_S) as u64) < self.frame && matches!(ev, Event::Note { .. } | Event::Duck { .. } | Event::Gate { .. });
                    if stale {
                        self.dropped += 1;
                        continue;
                    }
                    self.apply(ev, wait.min(SUB - 1));
                } else {
                    if f < next {
                        next = f;
                    }
                    i += 1;
                }
            }
            self.next_due = next;
        }

        for b in self.in_bus.iter_mut() {
            *b = ZERO;
        }
        for l in self.live.iter_mut() {
            *l = false;
        }
        let sr = self.sr;

        // ---- sources ----------------------------------------------------
        {
            let mut cx = Cx { sr, isr: 1.0 / sr, lowest: safety::LOWEST_HZ as f32, rng: &mut self.rng };
            self.band.render(&mut self.in_bus[0..15], &mut self.live[0..15], &mut cx);
        }
        if self.room.process(&self.ctl, &mut self.in_bus[S_ROOM], &mut self.rng) {
            self.live[S_ROOM] = true;
        }
        self.tape.process(&self.ctl, &mut self.in_bus[S_TAPE..S_TAPE + 5], &mut self.live[S_TAPE..S_TAPE + 5]);
        let mut voc: Stereo = ZERO;
        for (m, to_voc) in self.mic.iter_mut().zip(self.mic_voc) {
            if m.on {
                if to_voc {
                    m.render(&self.mic_clips, &mut voc, sr);
                } else {
                    m.render(&self.mic_clips, &mut self.in_bus[S_MIC], sr);
                    self.live[S_MIC] = true;
                }
            }
        }
        // (What the new machines hear of a strip is by how open it is:
        // nothing of one that is cut or faded out. The bass, the kick, the
        // snare, the hat, the hand drums, the microphone.)
        let open = [0, 3, 4, 5, 10, S_MIC].map(|i| self.strips[i].open());
        let heard = |bus: &Stereo, g: f32| -> Stereo {
            let mut x = *bus;
            if g < 0.9999 {
                x.iter_mut().for_each(|ch| ch.iter_mut().for_each(|s| *s *= g));
            }
            x
        };
        for m in self.mic_synth.iter_mut() {
            if m.on {
                // (On the lead's strip: it is the lead.)
                m.render(&self.mic_clips, &mut self.in_bus[9], sr, &mut self.crng);
                self.live[9] = true;
            }
        }
        // The vocoder as an instrument, ahead of the strips, into the
        // vocoder's.
        if self.ctl[ctl::VC_MIX] > 0.0 {
            let (mut mic, hat, snare, perc) = (heard(&self.in_bus[S_MIC], open[5]), heard(&self.in_bus[5], open[3]), heard(&self.in_bus[4], open[2]), heard(&self.in_bus[10], open[4]));
            for ch in 0..2 {
                for k in 0..SUB {
                    mic[ch][k] += voc[ch][k];
                }
            }
            if self.vocode.process(&mic, &hat, &snare, &perc, &self.ctl, &mut self.in_bus[S_NEWS], sr, &mut self.crng) {
                self.live[S_NEWS] = true;
            }
        }
        for n in self.news.iter_mut() {
            if n.on {
                n.render(&self.news_clips, &mut self.in_bus[S_NEWS], sr, &mut self.rng);
                self.live[S_NEWS] = true;
            }
        }
        if self.dev_in.on() {
            let s = self.dev_in.strip;
            self.dev_in.render(&mut self.in_bus[s], sr);
            self.live[s] = true;
        }
        // A sample that is no number, from whatever made it, stops here:
        // one of them on a send left the echo, the spring and the chamber
        // silent for the rest of the session (their loops and their
        // filters keep it). The master would not let it out; this keeps
        // it from staying in.
        for (bus, live) in self.in_bus.iter_mut().zip(self.live.iter()) {
            if *live {
                for side in bus.iter_mut() {
                    for x in side.iter_mut() {
                        if !x.is_finite() {
                            *x = 0.0;
                        }
                    }
                }
            }
        }
        // Kick rumble in place ahead of the kick strip (index 3).
        if self.rumble.process(&mut self.in_bus[3], &self.ctl) {
            self.live[3] = true;
        }
        // The chorus in place ahead of the chord strips, in the same way.
        for (k, s) in CHORUSED.into_iter().enumerate() {
            self.live[s] = self.chorus[k].process(&mut self.in_bus[s], self.live[s], &self.ctl);
        }

        // The gated room in place ahead of the snare's strip.
        self.live[4] = self.gate.process(&mut self.in_bus[4], self.live[4], &self.ctl);

        // ---- source strips ----------------------------------------------
        let mut desk: Stereo = ZERO;
        let mut sends: [Stereo; 3] = [ZERO; 3];
        // (What the drum strips put on the desk is kept beside it while
        // the drum bus runs: the bus adds what it makes of that, less it.)
        let spread = self.spread_lag.next(clipf(self.ctl[ctl::SP_SPREAD], 0.0, 1.0));
        // (Movement, `x_stereo_move`: five strips drift round their places.)
        let moving = self.move_lag.next(clipf(self.ctl[ctl::SP_MOVE], 0.0, 1.0));
        self.orbit_t += SUB as f64 / sr as f64;
        // (What the new machines hear of the band, as it is before the
        // strips move it: the bass, the kick, the snare, the hat, the
        // hand drums.)
        let taps = [heard(&self.in_bus[0], open[0]), heard(&self.in_bus[3], open[1]), heard(&self.in_bus[4], open[2]), heard(&self.in_bus[5], open[3]), heard(&self.in_bus[10], open[4])];
        let bussed = self.drum_bus.wanted(&self.ctl);
        let mut drums: Stereo = ZERO;
        let mut ex: Stereo = ZERO;
        let spare = self.ctl[ctl::GL_ON] > 1e-4 && self.ctl[ctl::GL_SPARE] > 1e-4;
        for i in 0..S_ECHO {
            // The spread (`x_spread`): the strip to its own place between
            // the speakers, at equal power. At 0 nothing is touched.
            if spread > 1e-5 || moving > 1e-5 {
                let orbit = ORBIT.iter().find(|(k, _, _)| *k == i).map_or(0.0, |(_, far, secs)| far * moving * (self.orbit_t / secs * std::f64::consts::TAU).sin() as f32);
                let place = SPREAD.iter().find(|(k, _)| *k == i).map(|(_, off)| off * spread);
                if let Some(off) = place.map(|p| clipf(p + orbit, -1.0, 1.0)).or(if orbit != 0.0 { Some(orbit) } else { None }) {
                    let (off, spread) = (off, 1.0f32);
                    let at = ((off * spread) + 1.0) * std::f32::consts::FRAC_PI_4;
                    let (gl, gr) = (std::f32::consts::SQRT_2 * at.cos(), std::f32::consts::SQRT_2 * at.sin());
                    for k in 0..SUB {
                        self.in_bus[i][0][k] *= gl;
                        self.in_bus[i][1][k] *= gr;
                    }
                }
            }
            // (And the pad's sides breathe, `x_move_side`: what differs
            // between the two sides of the organ's strip, which the pad
            // plays on, is 0.6 to 1.4 times itself, once round in 19 s.)
            if i == 8 && moving > 1e-5 {
                let k = 0.4 * moving * clipf(self.ctl[ctl::SP_SIDE], 0.0, 1.0) * (self.orbit_t / 19.0 * std::f64::consts::TAU).sin() as f32;
                if k != 0.0 {
                    for n in 0..SUB {
                        let s = (self.in_bus[i][0][n] - self.in_bus[i][1][n]) * 0.5 * k;
                        self.in_bus[i][0][n] += s;
                        self.in_bus[i][1][n] -= s;
                    }
                }
            }
            let c = &self.ctl[ctl::strip(i, 0)..ctl::strip(i + 1, 0)];
            let was = desk;
            // (The bass's ripple on the chords' phaser: the stab, the skank
            // and the organ.)
            self.strips[i].rip = if (6..=8).contains(&i) { self.listen.ripple } else { 0.0 };
            self.strips[i].process(&self.in_bus[i], self.live[i], c, &mut desk, &mut sends, sr);
            self.level_pk[i] = self.level_pk[i].max(added(&was, &desk));
            // (What the three bass strips and the kick's put on the desk,
            // for the glitch catch to spare.)
            if i <= 3 && spare {
                for ch in 0..2 {
                    for k in 0..SUB {
                        ex[ch][k] += desk[ch][k] - was[ch][k];
                    }
                }
            }
            if bussed && DRUM_STRIPS.contains(&i) {
                for ch in 0..2 {
                    for k in 0..SUB {
                        drums[ch][k] += desk[ch][k] - was[ch][k];
                    }
                }
            }
        }
        if bussed {
            self.drum_bus.process(&drums, &mut desk, &self.ctl);
        }

        // ---- effects: each reads its send bus, and what the return
        // strips sent it a block ago -------------------------------------
        // Effects that listen (`x_fx_listen`): the kick and the snare
        // into the spring's send.
        self.listen.feed(&taps[1], &taps[2], &self.ctl, &mut sends[1], sr);
        let mut fx_in: [Stereo; 3] = sends;
        let mut fx_live = [false; 3];
        for j in 0..3 {
            if self.fb_live[j] {
                for ch in 0..2 {
                    for i in 0..SUB {
                        fx_in[j][ch][i] += self.fb[j][ch][i];
                    }
                }
            }
            fx_live[j] = any(&fx_in[j]);
        }
        {
            let (a, b) = fx_in.split_at_mut(2);
            if self.echo.process(&a[0], &self.ctl, &mut self.in_bus[S_ECHO], &mut b[0], &mut self.rng) {
                fx_live[2] = true;
            }
        }
        self.spring.process(&fx_in[1], fx_live[1], &self.ctl, &mut self.in_bus[S_SPRING], &mut self.rng);
        self.chamber.process(&fx_in[2], fx_live[2], &self.ctl, &mut self.in_bus[S_CHAMBER]);
        // The cloud hears everything sent to the chamber (both source sends
        // and return feedback such as echo.send_chamber) and comes back on
        // the chamber's return; the tunnel is across echo and chamber.
        self.cloud.process(&fx_in[2], &self.ctl, &mut self.in_bus[S_CHAMBER]);
        self.tunnels[0].process(&mut self.in_bus[S_ECHO], &self.ctl, self.listen.ripple);
        self.tunnels[1].process(&mut self.in_bus[S_CHAMBER], &self.ctl, self.listen.ripple);
        // The ring modulator after the echo's tunnel: it has its ringing too.
        self.ring_mod.process(&mut self.in_bus[S_ECHO], &self.ctl);
        // On the returns after it: the listening effects, the three bands,
        // the space chopper's gate (up in 6 ms, down in 18).
        {
            let (a, b) = self.in_bus.split_at_mut(S_CHAMBER);
            self.listen.react(&taps[2], &taps[0], &self.ctl, &mut a[S_ECHO], &mut b[0], sr);
        }
        self.spec_pan[0].process(&mut self.in_bus[S_ECHO], &self.ctl, sr);
        self.spec_pan[1].process(&mut self.in_bus[S_CHAMBER], &self.ctl, sr);
        {
            let kr = sr / SUB as f32;
            let g = self.chop.next_ud(clipf(self.ctl[ctl::SQ_CHOP], 0.0, 1.0), Lag::coef(0.006, kr), Lag::coef(0.018, kr));
            if g < 0.9999 || self.chop_r.cur < 0.9999 {
                self.chop_r.target(g);
                for k in 0..SUB {
                    let x = self.chop_r.next();
                    for s in [S_ECHO, S_CHAMBER] {
                        self.in_bus[s][0][k] *= x;
                        self.in_bus[s][1][k] *= x;
                    }
                }
            } else {
                self.chop_r.snap(1.0);
            }
        }

        // ---- return strips ----------------------------------------------
        let mut fb: [Stereo; 3] = [ZERO; 3];
        for i in S_ECHO..NSTRIP {
            let c = &self.ctl[ctl::strip(i, 0)..ctl::strip(i + 1, 0)];
            let live = any(&self.in_bus[i]);
            let was = desk;
            self.strips[i].process(&self.in_bus[i], live, c, &mut desk, &mut fb, sr);
            self.level_pk[i] = self.level_pk[i].max(added(&was, &desk));
        }
        for j in 0..3 {
            self.fb_live[j] = any(&fb[j]);
        }
        self.fb = fb;

        // ---- desk out, calibration tones, master ------------------------
        // The singing drums, straight to the desk; the glitch catch across it.
        self.resonator.process(&taps[3], &taps[2], &taps[4], &self.ctl, &mut desk, sr);
        self.glitch.process(&mut desk, &ex, self.ctl[ctl::GL_ON] > 1e-4, &self.ctl, sr);
        self.desk_out.process(&mut desk, &self.ctl);
        let mut cal: Stereo = ZERO;
        let mut cal_freq = 0.0;
        for t in self.tones.iter_mut() {
            if t.on {
                // A tone goes through the subsonic filter, or around it.
                t.render(if t.bypass { &mut cal } else { &mut desk }, sr, &mut self.rng);
                cal_freq = t.freq();
            }
        }
        let mut spk: Stereo = ZERO;
        let mut phone: Stereo = ZERO;
        self.master.process(&desk, &cal, &self.ctl, &mut spk, &mut phone);
        out_l[..SUB].copy_from_slice(&spk[0]);
        out_r[..SUB].copy_from_slice(&spk[1]);

        // The ring a Mark saves from.
        let n = self.ring.len();
        for i in 0..SUB {
            self.ring[self.ring_pos] = phone[0][i];
            self.ring[self.ring_pos + 1] = phone[1][i];
            self.ring_pos += 2;
            if self.ring_pos >= n {
                self.ring_pos = 0;
            }
        }
        self.meter_count += SUB;
        if self.meter_count >= (sr as usize) / 10 {
            self.meter_count = 0;
            self.meter = self.master.meter;
            self.meter.cal_freq = cal_freq;
            self.levels = self.level_pk;
            self.level_pk = [0.0; NSTRIP];
            self.meter_ready = true;
        }
        self.frame = end;
    }

    /// Make sound. The buffers must be a whole number of control blocks
    /// (64 samples); a Web Audio quantum is two.
    pub fn process(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len().min(out_r.len()) / SUB;
        for k in 0..n {
            let (a, b) = (k * SUB, (k + 1) * SUB);
            self.block(&mut out_l[a..b], &mut out_r[a..b]);
        }
    }

    /// The last `n` frames of the limiter's own output: (left, right).
    pub fn phone_tail(&self, n: usize) -> (Vec<f32>, Vec<f32>) {
        let frames = self.ring.len() / 2;
        let n = n.min(frames);
        let mut l = Vec::with_capacity(n);
        let mut r = Vec::with_capacity(n);
        let end = self.ring_pos / 2;
        for k in 0..n {
            let i = (end + frames - n + k) % frames;
            l.push(self.ring[i * 2]);
            r.push(self.ring[i * 2 + 1]);
        }
        (l, r)
    }
    pub fn ring_len(&self) -> usize {
        self.ring.len()
    }
    /// The same, into memory the caller owns.
    pub fn ring_copy(&self, out: &mut [f32]) {
        let a = self.ring.len() - self.ring_pos;
        let n = out.len().min(self.ring.len());
        for (i, o) in out.iter_mut().take(n).enumerate() {
            *o = if i < a { self.ring[self.ring_pos + i] } else { self.ring[i - a] };
        }
    }
}
