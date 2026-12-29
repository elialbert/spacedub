//! spacedub in the browser: the two halves of `spacedub-core` behind a
//! plain C interface. One module, used twice:
//!
//! - in the `AudioWorklet`, an `Engine` (the `sd_engine_*` functions),
//!   which makes the sound;
//! - in a Web Worker, a `Controller` (the `sd_ctl_*` functions), which is
//!   the clock, the sequencer, the conductor and the desk's dials.
//!
//! There is no wasm-bindgen here, on purpose: an AudioWorklet's global
//! scope has no TextDecoder and no fetch, and generated glue expects both.
//! Numbers and pointers into this module's memory are all that cross.

use spacedub_core::controller::{Config, Controller};
use spacedub_core::dsp::desk::Clip;
use spacedub_core::dsp::engine::Engine;
use spacedub_core::params::parse_tuning;

const QUANTUM: usize = 128;
const EV_CAP: usize = 16384;

// ---- memory ---------------------------------------------------------------

/// Room for `n` bytes in this module's memory, for the page to write into.
#[no_mangle]
pub extern "C" fn sd_alloc(n: usize) -> *mut u8 {
    let mut v: Vec<u8> = Vec::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}
/// Give it back.
///
/// # Safety
/// `p` must have come from `sd_alloc(n)`.
#[no_mangle]
pub unsafe extern "C" fn sd_free(p: *mut u8, n: usize) {
    drop(Vec::from_raw_parts(p, 0, n.max(1)));
}

// ---- the engine (AudioWorklet) ----------------------------------------------

pub struct EngineBox {
    e: Engine,
    out_l: [f32; QUANTUM],
    out_r: [f32; QUANTUM],
    ev: Vec<f64>,
    meter: [f32; 6],
    clips: Vec<Clip>,
}

#[no_mangle]
pub extern "C" fn sd_engine_new(sr: f32, seed: f64) -> *mut EngineBox {
    Box::into_raw(Box::new(EngineBox { e: Engine::new(sr, seed as u64), out_l: [0.0; QUANTUM], out_r: [0.0; QUANTUM], ev: vec![0.0; EV_CAP], meter: [0.0; 6], clips: Vec::new() }))
}

/// # Safety
/// Every `b` below must be a pointer from `sd_engine_new`.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_out_l(b: *mut EngineBox) -> *const f32 {
    (*b).out_l.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn sd_engine_out_r(b: *mut EngineBox) -> *const f32 {
    (*b).out_r.as_ptr()
}
/// One Web Audio quantum (128 frames) into the two output buffers.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_process(b: *mut EngineBox) {
    let b = &mut *b;
    b.e.process(&mut b.out_l, &mut b.out_r);
}
#[no_mangle]
pub unsafe extern "C" fn sd_engine_frame(b: *mut EngineBox) -> f64 {
    (*b).e.frame as f64
}
/// Where the page writes events (see `Event::encode`), and how many
/// numbers fit.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_events(b: *mut EngineBox) -> *mut f64 {
    (*b).ev.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn sd_engine_events_cap() -> usize {
    EV_CAP
}
/// Queue the first `n` numbers written there.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_push(b: *mut EngineBox, n: usize) {
    let b = &mut *b;
    let n = n.min(EV_CAP);
    let (e, ev) = (&mut b.e, &b.ev);
    e.push_encoded(&ev[..n]);
}
/// Six numbers for the meters, when there are new ones (0 if not):
/// output peak, limiter peak, sub RMS, sub ceiling gain, gate, tone Hz.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_meter(b: *mut EngineBox) -> *const f32 {
    let b = &mut *b;
    if !b.e.meter_ready {
        return std::ptr::null();
    }
    b.e.meter_ready = false;
    let m = b.e.meter;
    b.meter = [m.spk_peak, m.phone_peak, m.sub_rms, m.rms_gain, m.gate, m.cal_freq];
    b.meter.as_ptr()
}
/// A peak for each strip, in the desk's order, as of the last meters:
/// read `sd_engine_levels_len` numbers when `sd_engine_meter` gave some.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_levels(b: *mut EngineBox) -> *const f32 {
    (*b).e.levels.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn sd_engine_levels_len(b: *mut EngineBox) -> usize {
    (*b).e.levels.len()
}
/// Recordings (`news` 0) or spoken lines (1): add each, then commit.
/// `p` is `len` mono samples from `sd_alloc(len * 4)`; it is read, not
/// kept.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_clip_add(b: *mut EngineBox, p: *const f32, len: usize, sr: f32) {
    let data = std::slice::from_raw_parts(p, len).to_vec();
    (*b).clips.push(Clip { data, sr });
}
#[no_mangle]
pub unsafe extern "C" fn sd_engine_clip_commit(b: *mut EngineBox, news: i32) {
    let b = &mut *b;
    let clips = std::mem::take(&mut b.clips);
    b.e.set_clips(news != 0, clips);
}
/// A tape file for one of the five tape strips: `len` interleaved stereo
/// samples.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_tape(b: *mut EngineBox, slot: usize, p: *const f32, len: usize, sr: f32) {
    let data = std::slice::from_raw_parts(p, len).to_vec();
    (*b).e.set_tape(slot, data, sr);
}
#[no_mangle]
pub unsafe extern "C" fn sd_engine_tape_clear(b: *mut EngineBox) {
    (*b).e.clear_tape();
}
/// The last 30 seconds: how many numbers (interleaved stereo), and a copy
/// of them, oldest first, into `p`.
#[no_mangle]
pub unsafe extern "C" fn sd_engine_ring_len(b: *mut EngineBox) -> usize {
    (*b).e.ring_len()
}
#[no_mangle]
pub unsafe extern "C" fn sd_engine_ring_copy(b: *mut EngineBox, p: *mut f32, len: usize) {
    (*b).e.ring_copy(std::slice::from_raw_parts_mut(p, len));
}

// ---- the controller (Web Worker) --------------------------------------------

pub struct CtlBox {
    c: Controller,
    ev: Vec<f64>,
    msgs: String,
}

unsafe fn text<'a>(p: *const u8, len: usize) -> &'a str {
    std::str::from_utf8(std::slice::from_raw_parts(p, len)).unwrap_or("")
}

/// The configuration is text. Lines of `key<TAB>value`, then sections
/// that start with a line `@name` (or `@preset<TAB>name<TAB>custom`) and
/// hold a tuning as YAML until the next `@`:
///
/// ```text
/// sr      48000
/// tz      -21600
/// seed    12345
/// preset_name     e1
/// station 1       e1      deep night      86400
/// @desk_yaml
/// bass.fader: 1.71
/// @last
/// @preset e1      0
/// ```
fn parse_config(src: &str) -> Config {
    let mut cfg = Config::new(48000.0, 0.0);
    let mut section: Option<(String, String, bool)> = None;
    let mut body = String::new();
    fn close(cfg: &mut Config, section: &Option<(String, String, bool)>, body: &str) {
        if let Some((kind, name, custom)) = section {
            let t = parse_tuning(body);
            match kind.as_str() {
                "desk_yaml" => cfg.desk_yaml = t,
                "last" => cfg.last = t,
                "preset" => {
                    if !name.is_empty() {
                        if *custom {
                            cfg.custom.push(name.clone());
                        }
                        cfg.presets.insert(name.clone(), t);
                    }
                }
                _ => {}
            }
        }
    }
    for line in src.lines() {
        if let Some(head) = line.strip_prefix('@') {
            close(&mut cfg, &section, &body);
            body.clear();
            let mut it = head.split('\t');
            let kind = it.next().unwrap_or("").to_string();
            let name = it.next().unwrap_or("").to_string();
            let custom = it.next() == Some("1");
            section = Some((kind, name, custom));
        } else if section.is_some() {
            body.push_str(line);
            body.push('\n');
        } else {
            let a: Vec<&str> = line.split('\t').collect();
            let num = |i: usize| a.get(i).and_then(|s| s.parse::<f64>().ok());
            match a[0] {
                "sr" => cfg.sr = num(1).unwrap_or(48000.0),
                "tz" => cfg.tz = num(1).unwrap_or(0.0),
                "seed" => cfg.seed = num(1).unwrap_or(1.0) as u64,
                "preset_name" => cfg.preset_name = a.get(1).map(|s| s.to_string()),
                "station" => {
                    if a.len() >= 4 {
                        cfg.station = Some((a[1] == "1", a[2].to_string(), a[3].to_string(), num(4).unwrap_or(86400.0)));
                    }
                }
                _ => {}
            }
        }
    }
    close(&mut cfg, &section, &body);
    cfg
}

/// # Safety
/// `p` points at `len` bytes of UTF-8.
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_new(p: *const u8, len: usize) -> *mut CtlBox {
    let cfg = parse_config(text(p, len));
    Box::into_raw(Box::new(CtlBox { c: Controller::new(cfg), ev: Vec::new(), msgs: String::new() }))
}
/// # Safety
/// Every `b` below must be a pointer from `sd_ctl_new`.
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_begin(b: *mut CtlBox, frame: f64, wall: f64, mono: f64) {
    (*b).c.begin(frame, wall, mono);
}
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_tick(b: *mut CtlBox, frame: f64, wall: f64, mono: f64) {
    (*b).c.tick(frame, wall, mono);
}
/// The audio stopped and started again: set the clock by the wall clock.
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_resync(b: *mut CtlBox, frame: f64, wall: f64, mono: f64) {
    (*b).c.resync(frame, wall, mono);
}
/// One command from the page: a name and its arguments, tab-separated.
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_command(b: *mut CtlBox, p: *const u8, len: usize) {
    (*b).c.command(text(p, len));
}
/// Take what is queued for the engine: returns how many numbers, to be
/// read at `sd_ctl_events_ptr`.
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_events(b: *mut CtlBox) -> usize {
    let b = &mut *b;
    b.ev.clear();
    for e in b.c.take_events() {
        e.encode(&mut b.ev);
    }
    b.ev.len()
}
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_events_ptr(b: *mut CtlBox) -> *const f64 {
    (*b).ev.as_ptr()
}
/// Take what is queued for the page: JSON messages, one to a line.
/// Returns the length in bytes, to be read at `sd_ctl_msgs_ptr`.
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_msgs(b: *mut CtlBox) -> usize {
    let b = &mut *b;
    b.msgs = b.c.take_msgs().join("\n");
    b.msgs.len()
}
#[no_mangle]
pub unsafe extern "C" fn sd_ctl_msgs_ptr(b: *mut CtlBox) -> *const u8 {
    (*b).msgs.as_ptr()
}
