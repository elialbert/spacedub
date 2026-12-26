# Spacedub Browser / WASM Port Plan & Technical Specification

> **Status:** Built on 2026-12-26, milestones 0 to 5 and what of 6 can be done without a phone. What was built, and where it departs from this plan, is in `spec.md` section 17, `web/README.md` and `STATE.md`. This file is kept as the plan it was. Departures worth knowing: no wasm-bindgen (a plain C interface); the spring tank is written by hand from the Faust source rather than generated (five times faster); headlines are spoken by meSpeak, not a WASM build of espeak-ng; the desk always has 25 strips; sclang's `round` is floor(x/q + 0.5), not half away from zero.
---

## 1. Executive Summary & Architectural Decision

### Core Strategy: Rust + Faust → Single WASM Module (`AudioWorklet`)
- **Do NOT attempt to compile `sclang` + `scsynth` + `sc3-plugins` to WASM.** `sclang` depends on Qt/POSIX/UDP/filesystem APIs and adds massive complexity for ~4,365 LOC of application logic and ~35 standard UGens.
- **Do NOT wire the desk out of native Web Audio API nodes.** Web Audio lacks `RLPF`, `Ringz`, `Pluck`, `Latch`, `Compander`, lookahead `Limiter`, custom-coefficient `FOS`/`SOS` phasers, and has a hard 128-sample feedback floor.
- **DO write one portable Rust workspace (`spacedub-core`)** containing:
  1. The deterministic composition & conductor stack (`riddim`, `clock`, `conductor`, `seq`, `desk` params/presets/station).
  2. The entire real-time DSP engine (all 14 band voices, 24 strips, tape echo, room tone, vocoder, master safety bus, ring buffer), embedding **Faust-generated Rust** (`faust -lang rust -rnlm`) for `SdSpring` and `JPverb`.
- **Two thin targets share 100% of `spacedub-core`:**
  1. `spacedub-wasm`: compiled to `wasm32-unknown-unknown` (with SIMD128), driving a Web `AudioWorkletProcessor` + Web Worker + static browser UI.
  2. `spacedub-cli`: native Rust binary for **instant faster-than-real-time offline rendering**, exact `/sd/dev/dump` parity diffing against SuperCollider, and automated safety/spectral regression tests (`cargo test`).

### What Stays Untouched vs. Shared vs. New
- **Untouched (live desktop system keeps running):** `engine/`, `panel/`, `scripts/`, systemd units.
- **Shared source of truth:** `dsp/SdSpring.dsp`, `config/presets/*.yaml`, `config/desk.yaml`, `config/safety.yaml`, `config/calibration.yaml`, `marks/`, `brief.md`, `spec.md`.
- **New:** `dsp/SdChamber.dsp` (thin Faust wrapper around `re.jpverb`), `web/` (Rust workspace + static frontend).

### Scope Differences vs. Linux Desktop Version
| Feature | Linux Desktop (`engine/` + `panel/`) | Browser WASM (`web/`) |
| --- | --- | --- |
| Audio output | PipeWire/JACK direct to ALSA sink (bypasses Easy Effects & `bassboost`) | Browser `AudioContext` (OS default output) |
| Phone listening | HTTP MP3 stream (3–12 s lag; works screen-locked on iOS) | Local real-time WASM synthesis (**0 s lag**; iOS screen-lock caveat — see §7) |
| PipeWire Yield & system volume | `pw-dump` / `wpctl` watcher in Python | Not possible in browser sandbox (removed from UI) |
| Remote control desktop from phone | Phone controls desktop engine over Tailscale | Each browser tab is its own local engine (same wall-clock broadcast, independent dials) |
| Presets / last dials / station | YAML/text files on disk (`config/presets/`, `state/`) | Built-in presets bundled at build time; edits & custom presets in `localStorage` + YAML import/export |
| Marks & 30 s clip | Written to `marks/marks.jsonl` + `renders/mark-*.wav` | Unrolled in WASM memory → downloadable `.wav` + `.json` (and optional `IndexedDB` history) |
| Tape-in | Local WAV files in `reference/tape/` (`demucs` split offline) | File picker / drag-and-drop (1 stereo file or 4 stem files via `decodeAudioData`) |
| Mic recordings (`mic`) | `MediaRecorder` → HTTP POST → server `ffmpeg` → `recordings/` | `getUserMedia` → local PCM decode + 120 Hz HPF + RMS normalize → `IndexedDB` (12 clips, 24 h TTL) |
| The Lean (`lean_*`) | Server fetches 2 URLs from `config/local.yaml` | Optional URLs in `localStorage`; browser `fetch()` (requires CORS headers on target host) |
| Headlines (`news`) | Local `library_cmd` CLI + `kokoro-onnx` CPU child process | Optional text/CORS-feed input + WASM `espeak-ng` (~2 MB) vocoder modulator (stretch: desktop-only `kokoro-js`) |
| Offline rendering | Real-time only (`scripts/render.py`) | **Faster than real time** via `spacedub-cli` (native) and `OfflineAudioContext` |

---

## 2. Repository Layout & Toolchain

### Directory Layout
```text
spacedub/
├── dsp/
│   ├── SdSpring.dsp              # existing (shared with SC)
│   ├── SdSpring.sc               # existing (SC only)
│   └── SdChamber.dsp             # NEW: thin Faust wrapper around stdfaust.lib re.jpverb
├── config/                       # existing (shared presets, safety.yaml, calibration.yaml)
├── engine/                       # existing SC engine (frozen reference during port)
├── panel/                        # existing Python panel (frozen reference during port)
├── scripts/                      # existing Linux scripts
└── web/
    ├── Cargo.toml                # Rust workspace
    ├── build-faust.sh            # generates Rust from dsp/SdSpring.dsp & dsp/SdChamber.dsp
    ├── build-web.sh              # bundles presets JSON + builds wasm + copies to web/dist/
    ├── crates/
    │   ├── spacedub-core/        # pure Rust, no_std-friendly math/DSP/music engine
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       ├── prng.rs       # exact float64 Park-Miller PRNG + seedMix
    │   │       ├── params.rs     # full parameter table, ranges, defaults, presets, station
    │   │       ├── music/
    │   │       │   ├── mod.rs
    │   │       │   ├── riddim.rs # port of engine/riddim.scd
    │   │       │   ├── clock.rs  # port of engine/clock.scd
    │   │       │   ├── conductor.rs # port of engine/conductor.scd
    │   │       │   └── seq.rs    # port of engine/seq.scd
    │   │       └── dsp/
    │   │           ├── mod.rs
    │   │           ├── ugens.rs  # SC-equivalent DSP building blocks
    │   │           ├── faust/    # generated sd_spring.rs + sd_chamber.rs
    │   │           ├── band.rs   # port of engine/band.scd (14 voices + voice pool)
    │   │           ├── desk.rs   # port of engine/desk.scd (24 strips, echo, spring, chamber, room, tape, mic, news, deskOut)
    │   │           ├── master.rs # port of engine/main.scd (safety bus, cal tones, ring buffer, meters)
    │   │           └── engine.rs # unified DspEngine stepping in 64-sample sub-blocks
    │   ├── spacedub-wasm/        # wasm-bindgen bindings for AudioWorklet + Worker/Main
    │   │   └── src/lib.rs
    │   └── spacedub-cli/         # native CLI: dump, render, safety checks, spectral diff
    │       └── src/main.rs
    └── app/                      # static browser app (no heavy framework needed)
        ├── index.html            # adapted from panel/static/index.html
        ├── manifest.json         # copied/adapted from panel/static/
        ├── icons/                # icon-192.png, icon-512.png, apple-touch-icon.png
        ├── worklet.js            # AudioWorkletProcessor hosting spacedub-wasm DspEngine
        ├── controller.worker.js  # Web Worker running clock/riddim/conductor/seq + lookahead scheduler
        ├── bridge.js             # translates UI JSON protocol <-> Worker/Worklet/IndexedDB/localStorage
        ├── recorder.js           # in-browser mic capture, HPF, normalization, IndexedDB clip store
        ├── outside.js            # optional CORS lean fetcher + optional WASM espeak-ng TTS
        └── wav.js                # WAV encoder for 30s mark clip downloads
```

### Toolchain Prerequisites (Verified on Current Machine)
- **Already installed:** `faust 2.81.10` (`/usr/bin/faust`, supports `-lang rust -rnlm -rnt` and includes `re.jpverb` in `/usr/share/faust/reverbs.lib`), `node v26.12.1`, `npm 11.20.0`, `python3 3.14.4`, `uv 0.9.18`, `ffmpeg`, `g++`.
- **To install (no `sudo` required):**
  ```sh
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  rustup target add wasm32-unknown-unknown
  cargo install wasm-bindgen-cli   # or wasm-pack
  ```
- **`.gitignore` additions:** `web/target/`, `web/app/pkg/`, `web/dist/`.

---

## 3. Runtime Architecture & Threading Model

### Why `MessagePort` (Not `SharedArrayBuffer`)
- `SharedArrayBuffer` requires Cross-Origin Isolation headers (`COOP: same-origin`, `COEP: require-corp`), which breaks simple static hosting (e.g., GitHub Pages without a service-worker COOP/COEP shim) and complicates cross-origin fetches (the Lean).
- Standard `AudioWorkletNode.port` (`MessagePort`) works everywhere over HTTPS or `localhost`, with zero special HTTP headers.
- To preserve **sample-accurate timing** without `SharedArrayBuffer`, replicate SuperCollider's timestamped-bundle model:
  - The controller (Web Worker or main thread) runs a `30 ms` tick with `150 ms` lookahead, computing exact event times in **audio sample frames** (`target_sample = current_audio_frame + round(when_s * sample_rate)`).
  - Events (note-ons, `duck` triggers, `strike` triggers, scheduled conductor parameter changes, `mic`/`news` clip triggers) are batched into compact typed arrays / structured commands and posted to the `AudioWorklet` over `MessagePort`.
  - The `AudioWorklet` holds a small pre-allocated ring/priority queue of scheduled events and dispatches them at exact 64-sample sub-block boundaries (or exact sample offset for note starts / `duck` / `strike`).

### Thread Responsibilities
1. **Audio Thread (`worklet.js` + WASM `DspEngine`):**
   - **Strict real-time rule:** Zero heap allocations, zero locks, zero logging inside `process()`.
   - Web Audio invokes `process()` with 128-sample blocks (`2.67 ms` at 48 kHz).
   - `DspEngine::process_128()` runs **two internal 64-sample sub-blocks** (`SUB_BLOCK = 64`), matching SuperCollider's `ControlDur` (`64 / 48000 = 1.333 ms`). This preserves SC's exact control-rate smoothing cadence, `sdEcho` loop timing, and 1-block return-to-effect feedback (`fbBus`) without Web Audio's 128-sample delay floor.
   - Emits 10 Hz meter frames (`[spkPeak, phonePeak, subRms, rmsGain, gate, calFreq]`) and current audio sample counter back to the controller.
   - Owns the 30-second stereo ring buffer (~11.5 MB `Vec<f32>` pre-allocated once at init). On `Mark`, snapshots/copies the unrolled PCM bytes to the main thread for WAV encoding.
2. **Controller Worker (`controller.worker.js` + WASM `MusicController`):**
   - Owns `clock`, `riddim`, `conductor`, `seq`, parameter registry, presets, and `station` interpolation.
   - Heavy work (`clock::layout` generating ~60–90 riddims for the day when `feel_slow` moves) runs here off the audio thread AND off the UI thread — eliminating both audio dropouts and slider jank.
   - Syncs `wall_now` against `AudioContext.currentTime` at riddim boundaries (airlock), mirroring `seq.scd:415-425`.
3. **UI Main Thread (`index.html` + `bridge.js`):**
   - Manages `AudioContext` lifecycle, `localStorage` / `IndexedDB`, `getUserMedia` mic recording, file drag-and-drop (tape-in), WAV mark downloads, and DOM updates using the existing message schema.

---

## 4. Detailed Component Specifications

### 4.1 Critical `sclang` Porting Rules (Read Before Writing Any Code)

1. **NO operator precedence in SuperCollider.** `sclang` evaluates binary operators strictly left-to-right!
   - Example: `a + b * c` in `.scd` is `(a + b) * c`, NOT `a + (b * c)`.
   - Example in `conductor.scd:76`: `((hour - 3) * 2pi / 24).cos * 0.5 + 0.5` is `((((hour - 3) * 2pi) / 24).cos * 0.5) + 0.5`.
   - Always check every unparenthesized expression in `.scd` left-to-right before translating to Rust.
2. **Exact PRNG parity (`prng.rs`):**
   - `MODULUS: f64 = 2147483647.0`, `MULT: f64 = 48271.0`.
   - `new(seed: f64)`: `let mut st = (seed.abs() % (MODULUS - 1.0)) + 1.0; for _ in 0..3 { st = (st * MULT) % MODULUS; }`
   - `next() -> f64`: `st = (st * MULT) % MODULUS; st / MODULUS`
   - `seed_mix(a: f64, b: f64) -> f64`:
     ```rust
     let s = ((a * 16807.0) + (b * 69621.0) + 12345.0) % MODULUS;
     let hi = (s / 65536.0).floor(); // SC `div:` on float/int
     let lo = s % 65536.0;
     let mut rng = Rng::new(((hi + 1.0) * (lo + 7.0)) + s);
     (rng.next() * (MODULUS - 2.0)).floor() + 1.0
     ```
   - **Verify `%` and `div:` semantics:** In SC, `a % b` on positive floats matches Rust `%`; for negative inputs (if any ever occur), SC's `%` is Euclidean modulo (`rem_euclid`), and `div:` is floor division (`div_euclid`). Use Euclidean helpers wherever negative inputs are possible (e.g., `((t + tz) % 86400)`).
3. **Draw-order invariance:** Several generators intentionally draw dummy values (`rf.value; rf.value;` in `riddim.scd:180`, 5 draws from `rx` per chapter in `riddim.scd:383`, 6 draws from `rVisit` + 1 from `rHorn` per 4-bar phrase in `conductor.scd:280`, 5 draws from `rnd2` per phrase in `conductor.scd:337`). Preserve every single draw in exact order!
4. **Rounding & clipping:** SC `.round(step)` rounds half-away-from-zero (`(x / step).round() * step`). SC `midicps(m) = 440.0 * 2f64.powf((m - 69.0) / 12.0)`, `cpsmidi(f) = 69.0 + 12.0 * (f / 440.0).log2()`, `dbamp(db) = 10f64.powf(db / 20.0)`.

### 4.2 Composition & Control Modules (`spacedub-core::music`)

Port each file 1-to-1 with its current feature set (including all 1st, 2nd, and 3rd batch experiments currently on `main`):

- **`riddim.rs`** (from [engine/riddim.scd](file:///home/eli/Projects/spacedub/engine/riddim.scd), 622 LOC):
  - `FeelParams { slow, sparse, static_, bass, restless, phrygian, offbeat, phrase4, poly }` with `FeelParams::default()` matching `ctx[\feelDefault]`.
  - `generate(seed, tint: Option<[f64; 2]>, feel, lowest_hz) -> Riddim`.
  - Include all 5 bass styles (`drone`, `answer`, `pulse`, `slide`, `walk`), `tune` melodic rewrite below `still = 0.7`, `offbeat` transform, `render` forms (`0`, `3`, `4`, `5`), 8-bar boredom planner (`pitch`, `place`, `dur`, `spectrum`, `dyn`, `density`), phrase `history` memory, 2-bass `duet`, and `hand()` riddim.
  - Note: Cache `hand()` instead of reallocating every tick (fixes BUGS #27).
- **`clock.rs`** (from [engine/clock.scd](file:///home/eli/Projects/spacedub/engine/clock.scd), 180 LOC):
  - `day_of(unix_s, tz_offset_s) = ((unix_s + tz_offset_s - 14400.0) / 86400.0).floor() as i64`.
  - `day_seed(day) = seed_mix(day as f64, 4242.0)`.
  - `layout(day, tz_offset_s, tint, feel, station_feel_fn)`: fills 4:00 → next 4:00, extending last riddim if `< 300 s` left.
  - Optimization: Support fast timetable layout (or cache per day + key) in the Worker; retain the `0.25 s` pending-key debounce so dragging `feel_slow` doesn't churn.
  - `tz_offset_s`: pass explicitly (from JS `-new Date().getTimezoneOffset() * 60` in browser, or CLI flag `--tz-offset` for deterministic parity tests against SC).
- **`conductor.rs`** (from [engine/conductor.scd](file:///home/eli/Projects/spacedub/engine/conductor.scd), 854 LOC):
  - `vars_at(riddim, start, bar, ...)` including `x_versions` (`vx = 1 + 1.5 * x_versions`).
  - `make_script(riddim, start, ...)` preserving exact seed streams:
    - `rnd`: `sSeed * 7 + 101`
    - `rnd2` (mic/news): `sSeed * 11 + 303`
    - `rnd3` (bass throw): `sSeed * 13 + 707`
    - `rKick`: `sSeed * 17 + 911`
    - `rSweep`: `sSeed * 19 + 1213`
    - `rRecede`: `sSeed * 23 + 1517`
    - `rCausal`: `sSeed * 29 + 1811`
    - `rVisit`: `sSeed * 31 + 2111`
    - `rBrake`: `sSeed * 37 + 2417`
    - `rHorn`: `sSeed * 41 + 2713`
  - All gesture types: `arrive`, `mute` (`bassdrop`, `subout`, `clearsub`, `drumsonly`, `bassroom`, `chordsout`, `drumsbass`), `throw`, `set` (`kick thinned`), `strike`, `runaway`, `smear`, `sweep`, `stripsweep`, `recede`, `ghost`, `brake`, `reveal` (`melodica`, `horn`, `sigh`, `perc`, `siren`), `mic`, `news`, `wash`, `airlock`.
  - Full `desired()`, `lend()`, `give_back()`, `restoring`, `overrides`, `epoch`, `cond_held`, `cond_base`, `cond_rebase`, `cond_holds`, `on_manual`, `on_reset`, `giveback`.
  - **Parity Dump:** Expose `format_dump(riddim, script, x_kick_ver)` matching [conductor.scd:812-842](file:///home/eli/Projects/spacedub/engine/conductor.scd#L812-L842) character-for-character.
- **`seq.rs`** (from [engine/seq.scd](file:///home/eli/Projects/spacedub/engine/seq.scd), 726 LOC):
  - 5 bass personalities matrix (`persons`), `person_weights` (`x_persona` power curve), `character()` blend + `crunch`/`deep` bias.
  - `drift()`, `hash()`, `motif_of()`, `answer_of()`, `kick_for()` (`x_kick_ver`), `visit()` (all 5 visitors + manual `visit_*` triggers), `voiced()` (`x_voicing`), `hand()` (`x_ghosts`), `x_octave`, `x_tail`, `x_mono_bass` (looking into next block), `x_phaser` (per-note hat phaser), `x_drift`, `duck` trigger on kick hits `>= 0.75` when `!kick.mute`.
  - Emits strongly-typed `AudioEvent` structs (`NoteOn { voice, sample_offset, params }`, `Duck { sample_offset }`, `Strike { sample_offset }`, `ParamSet { id, value, sample_offset }`, `MicPlay { ... }`, `NewsPlay { ... }`).
- **`params.rs`** (from [engine/desk.scd](file:///home/eli/Projects/spacedub/engine/desk.scd), `clock.scd`, `seq.scd`, `conductor.scd`):
  - Assign every parameter a compact `u16` `ParamId` enum/index AND its exact string key (e.g., `"echo.time"`, `"bass.fader"`, `"x_horn"`).
  - Store `(lo, hi, default, save: bool, momentary: bool)` for every parameter (~240 total across 24 strips + effects + bus + room + character + experiments + conductor + outside).
  - Exact `stripDefs` initial values:
    - `mic`: `fader -32, hpf 200, pre 1, send_echo -16, send_chamber -20`
    - `news`: `fader -12, hpf 180, send_echo -10, send_chamber -14`
    - `melodica`: `fader -9, hpf 250, send_echo -8, send_chamber -12`
    - `perc`: `fader -4, hpf 150, send_spring -14, send_chamber -18`
    - `sigh`: `fader -12, hpf 200, send_chamber -6, send_echo -14`
    - `siren`: `fader -16, hpf 300, send_echo -4, send_spring -14`
    - `horn`: `fader -8, hpf 140, send_echo -12, send_chamber -12`
    - Return strips (`echo`, `spring`, `chamber`): `fader` defaults `3, -2, 0` (range `-60..12`), `hpf` default `150`.
  - Implement **Presets** (`load`, `save`, `delete`, `dirty` check, `reset`) and **The Station** (`stSkip`, `stSnap`, `stFeel`, `stNightAt`, `stMix`, `stApply` on riddim boundary).

---

### 4.3 DSP Primitives (`spacedub-core::dsp::ugens`)

Implement these ~35 SuperCollider-equivalent building blocks cleanly in Rust. Keep `f64` state for low-frequency IIR filters and phase accumulators; `f32` for audio buffers and high-count delay lines.

| SC UGen | Implementation Spec | Precision |
| --- | --- | --- |
| `SinOsc` | Phase accumulator + `sin()` (or high-res wavetable) | `f64` phase |
| `Saw`, `Pulse` | **PolyBLEP** anti-aliased saw & variable-width pulse | `f64` phase |
| `LFTri`, `LFSaw`, `LFPulse` | Non-bandlimited piecewise linear/step oscillators (LFOs & `sdSkank` `LFTri`) | `f64` phase |
| `WhiteNoise`, `PinkNoise` | Fast xoshiro128++ audio PRNG + Paul Kellet 7-pole pink filter | `f32` |
| `LFNoise0` / `LFNoise1` / `LFNoise2` | Step / linear / quadratic (SC's exact midpoint-quadratic interpolation) at `freq` Hz | `f32` |
| `Dust2` | Bipolar random impulses with Poisson density `d / sr` per sample | `f32` |
| `Impulse` | Single-sample `1.0` at `freq` Hz (or one-shot at `freq == 0`) | `f64` phase |
| `LPF`, `HPF` | SC's 2-pole Butterworth (`c = 1/tan(pi*f/sr)` / `tan(pi*f/sr)`, `sqrt(2)` damping) | `f64` state |
| `BHiPass`, `BLowShelf` | Audio EQ Cookbook (RBJ) biquads; note SC's `rq = 1/Q` parameter! | `f64` state |
| `RLPF` | SC's resonant 2-pole LPF (`b0 = 1/(1 + rq*c + c^2)` or exact SC `RLPF_next` bilinear/resonant form) | `f64` state |
| `BPF` | SC's constant-skirt-gain 2-pole bandpass (`rq = 1/Q`, peak gain 1.0 at `freq`) | `f64` state |
| `Ringz` | SC's 2-pole all-pole resonator: `R = exp(-6.907755 / (decay * sr))`, `b1 = 2*R*cos(2*pi*f/sr)`, `b2 = -R^2`, `y[n] = 0.5*(x[n] - x[n-2]) + b1*y[n-1] + b2*y[n-2]` | `f64` state |
| `FOS`, `SOS` | Exact SC `y[n] = a0*x[n] + a1*x[n-1] + b1*y[n-1]` (and 2nd order `a0,a1,a2,b1,b2` — **note sign convention!** SC adds `+ b1*y[n-1] + b2*y[n-2]`) | `f64` state |
| `LeakDC` | `y[n] = x[n] - x[n-1] + coef * y[n-1]`. Scale `coef` for non-48kHz SR: `coef_sr = coef.powf(48000.0 / sr)` | `f64` state |
| `DelayN`, `DelayC` | Ring buffer; `DelayN` nearest/no-interp, `DelayC` 4-point cubic Hermite interpolation | `f32` buffer |
| `AllpassN` | Schroeder allpass: `g = 0.001f32.powf(delay / decay)` (signed), `y = -g*x + d`, `buf_in = x + g*d` | `f32` buffer |
| `Pluck` | Karplus-Strong delay line (`max_delay`), excited by trigger, 1-pole averaging LP `coef` in feedback loop, decay gain from `decay_time` | `f32` buffer |
| `Latch` | Sample-and-hold updated on trigger rising edge (`<= 0` → `> 0`) | `f32` |
| `Lag`, `Lag2`, `LagUD` | Exact SC 1-pole smoother: `b1 = exp(ln(0.001) / (time * sr))`, `y = x + b1*(y - x)`. `Lag2` = two cascaded `Lag`s. `LagUD` picks `b1_up` or `b1_down` by `x > y`. | `f64` state |
| `EnvGen`, `Line`, `XLine` | Multi-segment envelopes supporting `\lin`, `\exp`, `\sine`, numeric curve (`(1 - exp(c*t)) / (1 - exp(c))`), and gate/release (`Env.asr`) | `f64` |
| `Amplitude` | Peak envelope follower: `attack_coef = exp(ln(0.01) / (att * sr))`, `release_coef = exp(ln(0.01) / (rel * sr))` | `f32` |
| `Compander` | SC's downward compressor (`slopeBelow = 1`, `slopeAbove = 1/ratio`) driven by `Amplitude` detector (`clampTime = 0.03`, `relaxTime = 0.25`) | `f32` |
| `Limiter` | SC's lookahead brickwall limiter (`dur = 0.005` → `2 * dur` lookahead/ramp window, peak-tracking sliding max, smooth gain reduction to `limAmp = -1 dBFS`) | `f32` |
| `PlayBuf` | Linear/cubic interpolated buffer reader supporting positive & negative `rate` (reverse), `startPos`, `loop`, `t_seek` | `f64` pos |
| `Pan2` | Constant-power stereo pan (`cos`/`sin` over `[-1, 1]`) | `f32` |
| `Sanitize` | Replaces `NaN`, `±inf`, and subnormals (`|x| < 1e-30`) with `0.0` | `f32` |

> **Critical check on `FOS` / `SOS` sign convention in `sdStrip` phaser (`desk.scd:151-162`):**
> SuperCollider's `FOS.ar(in, a0, a1, b1)` computes `out[n] = a0*in[n] + a1*in[n-1] + b1*out[n-1]`, and `SOS.ar(in, a0, a1, a2, b1, b2)` computes `out[n] = a0*in[n] + a1*in[n-1] + a2*in[n-2] + b1*out[n-1] + b2*out[n-2]`. Notice `desk.scd` passes `a1.neg / a0` and `a2.neg / a0` for `b1, b2`. Matching SC's `+ b1*y1 + b2*y2` convention exactly ensures the analytical feedback phaser poles land in the exact right spots (and don't blow up!).

---

### 4.4 Faust Effects (`SdSpring` & `SdChamber`)

1. **`dsp/SdSpring.dsp`** (existing):
   - Compile to pure Rust without C `libm`:
     ```sh
     faust -lang rust -rnlm -rnt -cn SdSpring dsp/SdSpring.dsp -o web/crates/spacedub-core/src/dsp/faust/sd_spring.rs
     ```
   - Inspect generated Rust for any `std` vs `f32` math calls and verify clean compilation under `wasm32-unknown-unknown`.
   - Note delay buffer sizing: `de.fdelay(8192, ...)` holds up to 170 ms at 48 kHz (ample for `td = 0.0667 s` even at 96 kHz: `0.0667 * 96000 = 6403 < 8192`).
   - **Performance note:** `SdSpring` evaluates 3 springs × (100 stretched + 200 plain) = **900 allpasses/sample**. Compile WASM with `RUSTFLAGS="-C target-feature=+simd128"`. If mobile Safari profiling shows `SdSpring` exceeding ~25% of the 2.67 ms budget, replace the generated scalar `SdSpring` inner loop with a ~90-line hand-vectorized Rust `SdSpring` using `core::arch::wasm32::f32x4` to process all 3 springs in parallel (~3× speedup, bit-identical math).

2. **`dsp/SdChamber.dsp`** (new thin wrapper around `re.jpverb`):
   ```faust
   declare name "SdChamber";
   import("stdfaust.lib");

   t60  = hslider("[0]time", 5.0, 0.3, 30.0, 0.01);
   damp = hslider("[1]damp", 0.7, 0.0, 1.0, 0.01);
   size = hslider("[2]size", 3.0, 0.5, 5.0, 0.01);

   process = re.jpverb(t60, damp, size, 0.707, 0.12, 0.7, 1.0, 0.9, 0.5, 400.0, 2500.0);
   ```
   - Matches `JPverb.ar(in, time.clip(0.3, 30), damp.clip(0, 1), size.clip(0.5, 5), 0.707, 0.12, 0.7, 1, 0.9, 0.5, 400, 2500)` in [engine/desk.scd:259](file:///home/eli/Projects/spacedub/engine/desk.scd#L259) verbatim.
   - Compile with `faust -lang rust -rnlm -rnt -cn SdChamber dsp/SdChamber.dsp -o web/crates/spacedub-core/src/dsp/faust/sd_chamber.rs`.
   - Measure gain vs. SC's `JPverb` on a pink-noise impulse and verify wet gain matches within ±0.5 dB.

---

### 4.5 Band Voices, Desk Graph & Master Safety Bus

#### Voice Pool (`band.rs`)
Pre-allocate fixed voice slots (zero allocation in `process()`):
- `bass`: 4 slots, `growl`: 8 slots (long 2.25 s ghost tails!), `mid`: 4 slots, `kick`: 4 slots, `snare`: 6 slots, `hat`: 6 slots, `stab`: 4 slots, `skank`: 4 slots, `organ`: 4 slots, `melodica`: 4 slots, `perc`: 8 slots, `sigh`: 3 slots, `siren`: 2 slots, `horn`: 4 slots, `mic_play`: 3 slots, `news_play`: 2 slots.
- Voice stealing: if full, steal the oldest active slot.
- Each voice renders 64 samples and accumulates directly into its strip's stereo input bus (`in_bus[strip_idx]`).
- Exact port of `crunchFn` (`band.scd:33-40`): hard clip `(sig * (1 + crunch*4)).clamp(-1, 1)` → `Latch` at `linexp(0, 1, 22000, lowRate)` → bit-quantize `round(linexp(0, 1, 1/4096, 1/40))` → `LPF(min(rate*1.6, 18000)) / (1 + crunch*1.2)` → wet mix `min(crunch*4, 1)`.

#### Desk Graph (`desk.rs`) — Exact Node Execution Order per 64-Sample Sub-Block
1. **Zero buses:** `in_bus[0..24]`, `desk_bus`, `send_bus[0..3]`. (Preserve `fb_bus[0..3]` from the *previous* 64-sample sub-block, then zero `next_fb_bus[0..3]`!)
2. **Sources:**
   - Render all active voice slots → `in_bus[voice_strip]`.
   - Render `sdRoom` (50/100/150/250 Hz hum, 60–500 Hz pink air with 0.2 Hz `LFNoise2`, >2.5 kHz white hiss, `Dust2(7)` crackle) → `in_bus[room]`.
   - Render `sdTape` (if user loaded stereo mix or 4 stems) → `in_bus[tape_strips]`.
   - Render active `sdMicPlay` → `in_bus[mic]`; active `sdNews` (18-band `Array.geom(18, 170, (7200/170)^(1/17))` `BPF(q=1/0.16)` channel vocoder with saw chord + white noise carrier + `pulse` LFO) → `in_bus[news]`.
3. **Source Strips (`0..21`, everything except returns):**
   - **CPU optimization:** Track per-strip activity/tail energy; skip filter/phaser math when input is silent and filter state has decayed `< 1e-9`. Also bypass the 10-stage phaser block completely when smoothed `phaser < 1e-4`.
   - Chain: `duck` env (`bass`, `growl`) → `BLowShelf(80 Hz, Q=1, shelf)` (`bass`) → 24 dB/oct `BHiPass` (`Q = 0.541, 1.307`) with `hpf > 21` crossfade → 6-stage stereo allpass phaser + analytical `phFb` feedback filter → `fader * (1 - mute)` → `pre`/`post` split → `ride` into `desk_bus`, `(send + throw*throwLvl)` into `send_bus[0..3]`.
4. **Effects (`fxGroup`):**
   - `sdEcho`: reads `send_bus[0] + fb_bus[0]` → mono sum + `inHpf` + `(*4).tanh` → 1-subblock feedback loop (`DelayC` up to 2.6 s with `Lag2(time, smear)` + wow/flutter mod, `HPF(loHz)`, `LPF(hiHz)`, `LeakDC(0.999)`, `(d*drive).tanh / drive`) + 2nd playback head (`ratio2`, not fed back) → stereo `AllpassN` spreader (`11.3 ms`, `17.1 ms`) → `in_bus[echo]`.
   - `sdSpring`: reads `send_bus[1] + fb_bus[1]` → mono sum + `inHpf` + strike burst (`Env.perc(0.0005, 0.045)` × (filtered noise + 70–110 Hz sine)) → `tanh` → Faust `SdSpring` → `LPF(lpf)` → `in_bus[spring]`.
   - `sdChamber`: reads `send_bus[2] + fb_bus[2]` → `inHpf` + `(*4).tanh` → `DelayN(predelay)` → Faust `SdChamber` (`re.jpverb`) → `LPF(lpf)` → `in_bus[chamber]`.
5. **Return Strips (`echo`, `spring`, `chamber`):**
   - Identical `sdStrip` DSP writing dry to `desk_bus` and sends to `next_fb_bus[0..3]`.
   - Swap `fb_bus = next_fb_bus`.
6. **Desk Out (`sdDeskOut`):**
   - `desk_bus` → 24 dB/oct sweep `BHiPass` → `(sig * drive).tanh / drive` → `* makeup` → `mix_bus`.

#### Master Safety Bus (`master.rs`) — Exact Order from [engine/main.scd](file:///home/eli/Projects/spacedub/engine/main.scd)
Safety constants compiled in from `config/safety.yaml` (`subsonic_hz = 35.0`, `sub_rms_ceiling_db = -9.0`, `cal_cap_db = -10.0`, `cal_bypass_cap_db = -20.0`, `lim_amp = -1 dBFS`):
1. `Sanitize` `mix_bus`.
2. **Mono below 100 Hz:** 24 dB/oct Linkwitz-Riley (`LPF(LPF(sig, 100), 100)` summed to mono + `HPF(HPF(sig, 100), 100)`).
3. **Subsonic HPF (stages 1 & 2 of 6th-order Butterworth):** `BHiPass(35 Hz, rq = 1/0.5176)` → `BHiPass(35 Hz, rq = 1/1.9319)` on both `mono` and `high`, then `sum = high + mono`.
4. **Glue compressor:** `Compander` (`attack 0.03`, `release 0.25`) with optional 120 Hz LR4 sidechain HPF (`glue_sc_hpf`), `glue_makeup` (capped `<= 9 dB`), bypassed when a calibration tone is active.
5. **Sub-band RMS ceiling (`<= 160 Hz`):** LR4 split at 160 Hz; `rms = sqrt(Lag((L^2 + R^2) * 0.5, 0.4))`; `rms_gain = Lag(min(1, rms_ceil / max(rms, 1e-5)), 0.3)`; `sum = sub_hi + sub_lo * rms_gain`.
6. **Subsonic HPF (stage 3) + DC blocker:** `LeakDC(HPF(sum, 35 Hz), 0.9995)` (completes 6th-order Butterworth, `-2 dB` at D1, `-9 dB` at 30 Hz, `-29 dB` at 20 Hz).
7. **Calibration bypass injection:** `cal_bus` hard-clipped at `cal_bypass_cap_db` (`-20 dBFS`), summed into `safe`.
8. **Brickwall lookahead limiter:** `Limiter(safe + cal, -1 dBFS, 0.005 s)` → `Sanitize`.
9. **Output stage + Meters + Ring Buffer:**
   - Optional calibration balance (`[-1, 1]`, attenuation only) and browser output mute/gain ramp.
   - Write stereo output into 30-second ring buffer (`30 * sample_rate * 2` floats).
   - Compute 10 Hz meter snapshots (`peak`, `sub_rms`, `rms_gain`, `cal_freq`).

---

### 4.6 Frontend, Storage & Outside Inputs (`web/app/`)

1. **Reuse [panel/static/index.html](file:///home/eli/Projects/spacedub/panel/static/index.html) structure via `bridge.js`:**
   - Keep the 7-tab mobile-first layout, CSS, knob/slider scaling (`UNIT`, log scales), hold-button iOS fixes (`pointerId` + `touchAction: 'none'` + non-passive `touchstart`), and message format (`{t: 'state' | 'desk' | 'band' | 'cond' | 'tape' | 'preset' | 'station' | 'meter' | 'marked'}`).
   - **Remove** desktop-only elements: PipeWire Yield toggle & "other apps", `Speakers / Phone only / Both / Silence`, `system_volume`, `<audio id="audio">` MP3 stream reconnect logic, and the phone-lag spinner (`busy()` / `showWait` / `presetWait`).
   - **Add** browser-specific controls:
     - Clean **START / STOP** that resumes `AudioContext` on user gesture (satisfies browser autoplay policy) and starts band + conductor.
     - Optional **Output volume** slider (browser tab gain, default 100%, never boosting above 0 dBFS) + AudioContext sample-rate / audio-load status pill.
     - **Tape-in file picker** on Dub tab (load 1 stereo file or 4 stems: `drums`, `bass`, `vocals`, `other`).
     - **Preset Export / Import** (YAML/JSON) on Sound tab so good tunings can be committed back to `config/presets/`.
     - **Mark download** on Listen tab (triggers `mark-<id>.wav` + `mark-<id>.json` download, or lists saved marks in `IndexedDB`).
2. **Persistence (`localStorage` + `IndexedDB`):**
   - `localStorage`: `sd_desk_last` (debounced 1 s), `sd_preset_name`, `sd_custom_presets`, `sd_station`, `sd_ab`, `sd_calibration`, `sd_outside_urls`.
   - `IndexedDB` (`spacedub_db`):
     - `recordings` store: up to 12 entries `{ id, createdAt, sampleRate, pcm: Float32Array }`, pruned to 24 h TTL on boot and every 5 min.
     - `marks` store (optional): recent mark JSON records.
3. **In-Browser Microphone Recording (`recorder.js`):**
   - Request `getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: true } })`.
   - Capture up to 10 s (prefer direct PCM capture via a tiny `AudioWorklet` or `MediaRecorder` + `AudioContext.decodeAudioData` — note: `AudioWorklet` PCM capture avoids iOS Safari's quirky MP4/WebM `decodeAudioData` inconsistencies!).
   - Run 2nd-order 120 Hz HPF + RMS loudness normalization (target `-18 dBFS`, peak cap `-3 dBFS`, reject clips `< 0.5 s`), save to `IndexedDB`, and transfer the `Float32Array` to the DSP `AudioWorklet`.
   - After stopping the mic on iOS Safari, explicitly call `audioCtx.resume()` after 300 ms so playback recovers cleanly.
4. **Outside Inputs (`outside.js`):**
   - **The Lean:** If the user enters `lean_data_url` / `lean_home_url` in Outside tab settings, fetch hourly and latch daily state at 4:00 AM in `localStorage` (exact port of `work_out`, `colour_lean`, `series_place` from [panel/outside.py](file:///home/eli/Projects/spacedub/panel/outside.py)). On CORS or network failure, show a clear status note and fall back silently to clock-only mode.
   - **Headlines / Vocoder (`news`):**
     - Phase 1: Support manual/pasted lines or a CORS-enabled feed URL + **WASM `espeak-ng`** (~2 MB) synthesizing mono PCM directly into the 18-band vocoder (`sdNews`). Because `sdNews` only extracts 18-band amplitude envelopes to modulate chord saws, `espeak-ng` is lightweight, fast, and mobile-safe.
     - Phase 2 (optional stretch, desktop only): Opt-in `kokoro-js` (`onnxruntime-web`, ~86 MB quantized model cached in Cache API) behind an explicit user toggle, disabled by default on mobile to prevent iOS Safari OOM crashes.

---

## 5. Phased Milestones & Objective Verification Gates

Each milestone ends with an automated, ear-independent gate that a frontier agent can run and verify before proceeding.

### Milestone 0 — Workspace & Faust-to-Rust Pipeline
- **Build:**
  - Initialize Rust workspace under `web/` (`spacedub-core`, `spacedub-wasm`, `spacedub-cli`).
  - Create `dsp/SdChamber.dsp` wrapping `re.jpverb`.
  - Write `web/build-faust.sh` running `faust -lang rust -rnlm -rnt` on `SdSpring.dsp` and `SdChamber.dsp`.
  - Add build outputs to `.gitignore`.
- **Verification Gate:**
  - `cargo build --workspace` and `cargo build -p spacedub-wasm --target wasm32-unknown-unknown --release` succeed with 0 errors.
  - Smoke test instantiates `SdSpring` and `SdChamber`, feeds a 1-sample impulse for 2 seconds, confirms non-zero finite stereo decay tail (no NaNs/Infs).

### Milestone 1 — Composition Engine & Bit-for-Bit Parity (`music/`)
- **Build:**
  - Port `prng.rs`, `params.rs`, `riddim.rs`, `clock.rs`, `conductor.rs`, `seq.rs`.
  - Add `spacedub-cli dump --unix <ts> --tz <offset> --preset <yaml>` outputting the exact `DUMP ...` lines of `/sd/dev/dump`.
- **Verification Gate (Hard Parity):**
  - Spin up `SPACEDUB_INSTANCE=dev scripts/run-engine.sh` (unlinked from speakers) and dump 6 test cases:
    1. `e1` at `2026-12-26 14:00`
    2. `plain` at `2026-12-26 03:00` (nighttime + recut check)
    3. `phrygian` at `2026-12-26 20:00`
    4. `odd time` at `2026-12-26 10:00`
    5. `e1` with all 2nd- and 3rd-batch experiments (`x_melodica`, `x_perc`, `x_sigh`, `x_siren`, `x_horn`, `x_brake`, `x_versions`, `x_kick_ver`, `x_voicing`, `x_ghosts`, `x_octave`, `x_tail`) set to `0.5`
    6. Station mode (`e1` day / `deep night` night) across 3 timestamps
  - Diff SC `DUMP` lines against `spacedub-cli dump`: **must match line for line** (allowing at most 1 ULP float formatting differences if any).
  - Unit tests verifying: lowest bass note across 500 generated riddims is always `>= 36.7 Hz`; PRNG sequence matches SC; conductor `lend`/`giveBack`/`overrides`/`reset` state machine invariants hold.

### Milestone 2 — Desk, Effects & Master Safety Bus (`dsp/`)
- **Build:**
  - Implement `ugens.rs`, `desk.rs`, `master.rs`, `engine.rs` (64-sample internal sub-blocks).
  - Port every applicable check from [scripts/check-safety.py](file:///home/eli/Projects/spacedub/scripts/check-safety.py) into `cargo test --test safety` (offline deterministic runs):
    - Idle silence (`< -100 dBFS`)
    - Locked cal tone refused; cal cap (`-10 dBFS`) & bypass cap (`-20 dBFS`) enforced
    - 6th-order Butterworth 35 Hz HPF transfer function at 60 Hz, D1 (36.71 Hz), 30 Hz, 20 Hz (within ±0.7 dB of `hp_db(f)`)
    - 20 Hz bypass passes at `-20 dBFS`, capped when overdriven
    - Balance left/right attenuation + reset on lock
    - Sub-band RMS ceiling (`<= -9 dBFS` under 160 Hz at `0 dB` and `+12 dB` 60 Hz input)
    - Brickwall limiter (`<= -0.5 dBFS` peak at `+12 dB` 1 kHz input)
    - Desk driven maximally hard (`fader +12`, all sends `+6`, `echo.fb 1.25`, `runaway 1`, `glue_makeup +9`, `bus_makeup +6`, `bass_shelf_db +6`, all strip phasers + `x_phase_fb = 1`) at 400 Hz and 60 Hz (on `room` and `bass`): limiter and sub-RMS ceiling hold, and returns to `< -100 dBFS` after release/tail.
- **Verification Gate:**
  - `cargo test --release` runs the entire safety suite offline in `< 5 seconds` and passes 100%.
  - Impulse-response / swept-sine checks confirm `sdStrip` phaser feedback (`phFb = 0` vs `1.0`) matches SC's +8 dB peak / notch depth and stays strictly stable across all `x_phase_rate` values.

### Milestone 3 — All 14 Voices & Spectral Parity Against SuperCollider
- **Build:**
  - Port all 14 voices in `band.rs` + `sdMicPlay` + `sdNews` (18-band vocoder) + `sdTape`.
  - Add `spacedub-cli render --out OUT.wav --seconds 60 --unix <ts> --preset config/presets/e1.yaml`.
  - Benchmark offline render speed (target: `> 20×` real time natively, so 60 s renders in `< 3 s`).
- **Verification Gate (Spectral & Loudness Comparison):**
  - Render the exact same 60-second window on both SC dev engine (`scripts/render.py`) and `spacedub-cli render`, at `e1` and with visitors forced via `visit_*`.
  - Compare 5-band RMS spectra (`35–70 Hz`, `70–160 Hz`, `160–1000 Hz`, `1–8 kHz`, `8–20 kHz`), integrated LUFS, true/sample peak, and side-by-side spectrograms.
  - Tune any voice/UGen scaling discrepancies (most likely: `RLPF`, `Ringz`, `Pluck`, `JPverb` return level, `crunchFn` bitcrusher) until every band matches SC within **±2.0 dB** and spectrograms visually align on drops, throws, and washes.

### Milestone 4 — WASM `AudioWorklet` + Worker + Core Browser UI
- **Build:**
  - Implement `spacedub-wasm` exports (`DspEngineWasm` for AudioWorklet; `MusicControllerWasm` for Worker).
  - Implement `worklet.js`, `controller.worker.js`, `bridge.js`, `wav.js`, and adapt `index.html`.
  - Build script `web/build-web.sh` that compiles `config/presets/*.yaml` + `config/desk.yaml` + `config/safety.yaml` into a bundled JSON payload and outputs a self-contained static site in `web/dist/`.
- **Verification Gate:**
  - Serve `web/dist/` locally on `127.0.0.1` and run a headless Chrome test (Playwright or Chrome CLI):
    - Page loads with 0 console/runtime errors.
    - Clicking **START** boots `AudioWorklet`, updates "Now playing", and drives non-zero audio meters within 2 s.
    - Switching presets (`e1` ↔ `deep night`), toggling Station mode, firing `visit_melodica`, holding `Runaway`, and pressing **MARK** all succeed (and MARK produces a valid non-silent 30 s WAV).
    - Measure `AudioWorklet` CPU time per 128-sample quantum on desktop (`< 0.5 ms` avg, `< 1.0 ms` p99 out of `2.67 ms` budget).

### Milestone 5 — Persistence, Mic Recordings, Tape-In & Outside Inputs
- **Build:**
  - `localStorage` persistence for `desk-last`, custom presets, station, A/B, calibration, and YAML export/import.
  - `recorder.js` (in-browser mic capture, 120 Hz HPF, RMS normalization, `IndexedDB` 12-clip / 24 h store, play-now trigger).
  - Tape-in file picker (1 stereo file or 4 stem files → decoded PCM transferred to `AudioWorklet`).
  - `outside.js`: CORS-tolerant Lean fetcher (with 4:00 AM day latch) + optional WASM `espeak-ng` headlines vocoder.
- **Verification Gate:**
  - Headless Chrome with `--use-fake-device-for-media-stream --use-fake-ui-for-media-stream` records a test clip, verifies `IndexedDB` persistence across page reload, and triggers `mic_play` producing audible signal on the `mic` strip.
  - Network-offline test confirms clean boot & continuous playback with 0 uncaught errors.

### Milestone 6 — Mobile / iOS Safari Hardening & Listening Handoff
- **Build:**
  - Profile WASM CPU on a real phone (iOS Safari / Chrome on iOS). If audio glitches occur, enable/write the `f32x4` SIMD 3-spring `SdSpring` fast path and verify idle-strip skipping.
  - Handle iOS `AudioContext` `interrupted` state (after mic recording, notifications, or lock/unlock).
  - Optional: prototype `MediaStreamAudioDestinationNode` → `<audio>` loop for lock-screen audio on iOS and document real-device behavior honestly.
  - Provide a static hosting config (e.g., GitHub Pages workflow or local `tailscale serve` static route for testing on Eli's phone).
- **Verification Gate:**
  - **Eli listens** on headphones/phone and compares against the live SC engine (bass weight, spring drip, echo runaway, visitors, touch holds, iOS recovery).

---

## 6. Key Risks & Mitigations

1. **iOS Safari Lock-Screen Suspension (High product risk):**
   - *Risk:* iOS WebKit suspends `AudioWorklet` when the phone locks.
   - *Mitigation:* Test early in M4/M6 on Eli's actual iPhone; evaluate routing `AudioWorklet` → `MediaStreamAudioDestinationNode` → `<audio>` + Media Session API. Be explicit with Eli if iOS still suspends it — that is the primary reason to keep or replace the HTTP MP3 stream.
2. **Mobile CPU Load from `SdSpring` (900 allpasses/sample) + `JPverb` + 24 Strips (Medium risk):**
   - *Mitigation:* Always compile WASM with `+simd128`; skip idle strips and `phaser == 0` stages; if needed, replace generated scalar `SdSpring` with 4-lane `f32x4` SIMD processing all 3 springs concurrently (~3× faster).
3. **`sclang` Left-to-Right Operator Precedence Bugs (High porting risk):**
   - *Mitigation:* Never eyeball math parity. Rely on the M1 `/sd/dev/dump` exact diff gate across 6 presets/timestamps and all experiment dials.
4. **Filter Instability at 35 Hz or Non-48 kHz Sample Rates (Medium risk):**
   - *Mitigation:* Use `f64` for all biquad/Butterworth/`FOS`/`SOS`/`LeakDC` filter states; clamp filter frequencies strictly below `0.45 * sample_rate`; run `cargo test --test safety` at `44100`, `48000`, and `96000` Hz!
5. **Web `AudioWorklet` Bundling Quirks (Medium DX risk):**
   - *Risk:* `AudioWorkletGlobalScope` has no `fetch` in older/some contexts and needs careful WASM module loading.
   - *Mitigation:* Fetch and `WebAssembly.compileStreaming()` (or read `ArrayBuffer`) on the main thread, then transfer the compiled `WebAssembly.Module` (or raw `ArrayBuffer`) to `worklet.js` via `processorOptions` / `port.postMessage` (works reliably across Chrome, Firefox, and Safari/iOS).
6. **CORS on Lean JSON URLs & Local `library_cmd` (Low technical risk, UX change):**
   - *Mitigation:* Keep all outside inputs strictly optional and failure-silent (matching `spec.md` §16). Document the 1-line CORS header (`Access-Control-Allow-Origin`) needed if Eli wants the Lean active in the browser version.

---

## 7. Jettison Checklist (If Browser Version Replaces Desktop SC Later)

Once Eli confirms the browser version is preferred:
1. Disable/remove the 3 systemd user services (`spacedub-engine`, `spacedub-stream`, `spacedub-panel`) and `tailscale serve`.
2. `git rm -r engine/ panel/ scripts/ dsp/SdSpring.sc` (keeping `dsp/SdSpring.dsp`, `dsp/SdChamber.dsp`, `config/presets/`, `marks/`, `brief.md`, `spec.md`, `STATE.md`).
3. Move `web/` contents to root (or keep `web/` + GitHub Pages deploy workflow).
4. Update `README.md`, `spec.md`, `STATE.md`, and `AGENTS.md` in the same commit to reflect the pure-WASM architecture.
