# Spacedub Visualizer — Predictive WebGL Choreography Spec

Written 2027-01-01. Status: **a proof of concept is built** (branch `visualizer`): the telemetry of both engines, the director, the optics, the button and the layer, and world 02. Section 11 says what was built; `STATE.md` says what was not.

> **2027-01-02: there is one world, the Optical Desk**
> ([`VISUALIZER_OPTICAL_DESK_V3_SPEC.md`](VISUALIZER_OPTICAL_DESK_V3_SPEC.md);
> Eli: "the one"). Every other world was removed that day, with what only
> they used: see [section 15](#15-one-world-2027-01-02). Sections 2.1 to
> 3 (the contract and the director), 5.2, 6, 10 and 11 to 13.1 still say
> how it works. Sections 4, 7, 8, 13.2 and what section 12 says of the
> Wells describe worlds that are not in the repository any more, and are
> kept as the record of what was tried.

> **Before building, read [the implementation review](#10-pre-build-review).**
> It flags where the proposed contract differs from the engines, and gives
> a small experiment to run before committing to all ten worlds.

---

## 1. The Thesis: Reacting to the Engine, Not the Audio

Almost every music visualizer ever built is blindfolded. It sits at the very end of the audio chain, runs an FFT on the last 20 milliseconds of stereo PCM, and twitches bars or bloom intensity *after* the kick has already landed. Because it can never know what is about to happen, it can only flinch.

`spacedub` has a superpower that almost no music player on Earth has: **both engines compute the entire track before the first bar plays.**

At the instant a riddim starts (or you join the broadcast mid-track), both the SuperCollider engine (`engine/`) and the browser Rust/WASM engine (`web/crates/spacedub-core/src/`) already hold:

1. **The full `Riddim`**: exact BPM, root, mode (`aeolian`, `dorian`, `phrygian`, `ionian`, `mixolydian`), skeleton (`onedrop`, `rockers`, `steppers`), swing, chord progression, every 8-bar `Plan` block (chapter, active/dropped voices, dynamics), every bass phrase, switch-up phrase, and drum/chord pattern.
2. **The full `Conductor` script**: every single scheduled `Gesture` from bar 0 to the final bar — every `breakdown` (with its exact `build_from` bar and `flavor`), every `peak` (drop impact), every `throw`, `ghost` throw, `strike`, `runaway`, `smear`, `sweep`, `stripsweep`, `swell`, `recede`, `brake`, `freeze`, `auxcatch`, `catchcut`, `ride`, `flip`, `hold`, every visitor `reveal` (`melodica`, `horn`, `perc`, `sigh`, `siren`, `drone`, `voice`), every `mic` and `news` event, the ending `wash`, and the inter-track `airlock`.
3. **The tempo `warp` map** (`x_rit` slowing into the wash, `x_lift` accelerating out of drops) and **key modulation map** (`x_key`).
4. **The live desk & performance state**: all ~280 parameters, the loaded genre/preset, **The Station**'s day/night crossfade (`mix`), **Between tracks** / **Wander** shifts, and 26 per-strip meters.

This visualizer treats that future knowledge as a **film director's camera script and lighting cue sheet**.

### Creative North Star

- **Purely felt, cinematic choreography — zero text, zero timeline bars, zero countdown numbers.** The viewer never sees a label reading `"DROP IN 4 BARS"`. Instead, they *feel* the world know what is coming: 8 bars before a breakdown, peripheral structures begin peeling back into fog; as `build_from` approaches `peak`, the camera compresses into a slow Vertigo dolly-zoom while light gathers toward a focal singularity; on a pre-drop breath (`x_drop_gap`), the entire scene locks into vacuum stillness for two beats; on the display frame nearest the audible return, gravity snaps and the world opens wide.
- **Architectural, physical, high-tech — never Winamp clichés.** No neon rainbow equalizer bars, no cheesy kaleidoscope screensavers, no seizure-inducing full-screen white strobes. Think *Neuromancer*'s Zion orbital colony, brutalist sound-system sculpture, optical physics, ferrofluid, cymatics, non-Euclidean light tunnels, and analog oscilloscope warmth.
- **One visualization engine, two music engines.** SuperCollider (`panel/`) and Rust/WASM (`web/`) emit the **exact same compact score payload** into a single shared browser-side **Three.js + custom GLSL** engine (`panel/static/viz.js` + `panel/static/viz/`).
- **10 bespoke visual worlds (one per `GENRES` group) + 67 per-preset signatures.** Every genre group has its own distinct 3D architecture, custom shader pipeline, and camera grammar; every individual preset tunes that world's palette, atmosphere, optics, and motion profile.
- **No active rendering when closed. Preserve audio behavior.** When the visualizer is off, no WebGL context exists, no animation loop runs, and no audio/PRNG/DSP code is touched. Every existing test, safety limit, and parity fixture stays bit-exact.

---

## 2. System Architecture & Dual-Engine Bridge

Both frontends already share `panel/static/dials.js` and `panel/static/board.js` (served directly by `panel/server.py`, and copied verbatim into `web/dist/` by `web/build-web.sh`). The visualizer follows the exact same one-source-of-truth pattern.

```
┌──────────────────────────────┐        ┌───────────────────────────────────┐
│   SuperCollider Engine       │        │   Browser WASM Engine             │
│   engine/seq.scd             │        │   spacedub-core/src/controller.rs │
│   engine/conductor.scd       │        │   music/seq.rs + conductor.rs     │
└──────────────┬───────────────┘        └─────────────────┬─────────────────┘
               │ Chunked OSC on 127.0.0.1                 │ Worker postMessage
               │ (/sd/viz/start|part|end)                 │ ({t: 'viz_score'})
               ▼                                          ▼
┌──────────────────────────────┐        ┌───────────────────────────────────┐
│   panel/server.py            │        │   web/app/bridge.js               │
│   Caches latest viz_score    │        │   Caches latest viz_score         │
│   WS: {"t":"viz_epoch",e}    │        │   Anchors to AudioContext clock   │
│   GET /api/viz-score         │        │   Emits via SD.on('viz_score')    │
└──────────────┬───────────────┘        └─────────────────┬─────────────────┘
               │                                          │
               └────────────────────┬─────────────────────┘
                                    ▼
                 ┌─────────────────────────────────────┐
                 │  VizBridge (panel/static/viz.js)    │
                 │  Normalizes clock, stream lag,      │
                 │  score, desk dials, meters, preset  │
                 └──────────────────┬──────────────────┘
                                    ▼
                 ┌─────────────────────────────────────┐
                 │  VizDirector (viz/director.js)      │
                 │  Sub-frame warped playhead          │
                 │  Rolling horizon [-2, +16 bars]     │
                 │  Outputs unified FrameState         │
                 └──────────────────┬──────────────────┘
                                    ▼
                 ┌─────────────────────────────────────┐
                 │  VizEngine + VizPost (Three.js)     │
                 │  Single WebGL2 canvas + Kawase      │
                 │  bloom / optical composite +        │
                 │  adaptive mobile quality governor   │
                 └──────────────────┬──────────────────┘
                                    ▼
                 ┌─────────────────────────────────────┐
                 │  10 Bespoke Genre Worlds            │
                 │  viz/worlds/01_... to 10_...        │
                 │  + 67 Per-Preset Signatures         │
                 │  + Station Day↔Night Morphing       │
                 └─────────────────────────────────────┘
```

### 2.1 The Canonical `viz_score` Contract

Whenever a riddim begins, regenerates in place (e.g. `feel_sparse` or `feel_bass` changes), or its conductor script rebuilds (e.g. `build_now` or a Story dial moves), the active engine emits a single JSON document: `viz_score`.

A typical 3–6 minute riddim (120–200 bars) serializes to **4–12 KB** — tiny, fast, and strictly free of private data (no headline text, no recording filenames, no local paths).

```jsonc
{
  "v": 1,                        // Schema version
  "epoch": 42,                   // Monotonic integer incremented on every emit
  "seed": 1847293104,            // Riddim seed (deterministic world micro-variations)
  "start_unix": 1798818720.412,  // Exact Unix epoch seconds of step 0
  "now_unix": 1798818752.108,    // Engine's wall clock at emit time (for clock-skew sync)
  "bpm": 124.0,                  // Base riddim BPM
  "bars": 160,                   // Total bars including wash & airlock
  "airlock": 4,                  // Trailing airlock bars
  "root": 40,                    // MIDI root note (e.g. 40 = E2)
  "mode": "phrygian",            // aeolian | dorian | phrygian | ionian | mixolydian | nil
  "skeleton": "steppers",        // onedrop | rockers | steppers
  "swing": 0.08,                 // Swing amount (0..1)
  "bass_style": 6,               // Active bass style index (0..20)
  "hand": false,                 // True if hand-written riddim

  // Harmonic progression
  "chords": [[0, 3, 7, 10], [5, 8, 12, 15]], // Semitone intervals relative to root
  "chord_bars": [0, 0, 0, 1],    // Index into chords per bar (cycles)
  "keys": [[0, 0], [96, 5]],     // [bar, semitoneOffset] key changes from x_key

  // Piecewise tempo warp (empty when neither x_rit nor x_lift is active)
  // Ordered knots [step, secondsFromStart], including both endpoints
  "warp": [],

  // 8-bar structural plan blocks: [startBar, lenBars, chapter, bassIdx, dyn, offMask]
  // offMask bitfield: 1=bass, 2=kick, 4=snare, 8=hat, 16=stab, 32=skank, 64=organ
  "blocks": [
    [0, 8, 0, 0, 0.72, 16],
    [8, 8, 0, 0, 0.85, 0]
  ],

  // Compact pattern lookahead (1-4 bar loops, steps 0..15 per bar)
  // Each bar is an array of compact tuples:
  //   bass:  [step, semi, durSteps, vel, slide(0|1)]
  //   kick:  [step, vel]
  //   snare: [step, vel, tone]
  //   hat:   [step, vel, decay]
  //   stab / skank / organ: [step, vel, durSteps]
  "pat": {
    "bass": [[[0, 0, 3, 0.9, 0], [6, 7, 2, 0.75, 1]], ...], // indexed by block bassIdx
    "kick": [[[0, 1.0], [4, 0.9], [8, 1.0], [12, 0.9]]],
    "snare": [[[4, 0.85, 0.5], [12, 0.92, 0.6]]],
    "hat": [[[2, 0.6, 0.2], [6, 0.55, 0.2]]],
    "stab": [[[0, 0.8, 2]]],
    "skank": [[[2, 0.7, 1], [6, 0.7, 1]]],
    "organ": [[[1, 0.5, 1], [5, 0.45, 1]]]
  },

  // Complete Conductor script (every gesture of this riddim, sorted by `f`)
  // Compact keys to keep payload tiny:
  //   t:  gesture type name (matches GType::name — e.g. "breakdown", "peak", "throw",
  //       "ghost", "strike", "runaway", "smear", "sweep", "stripsweep", "swell",
  //       "recede", "brake", "freeze", "auxcatch", "catchcut", "reveal", "mic",
  //       "news", "wash", "airlock", "ride", "flip", "hold", "arrive", "mute")
  //   f:  from step (16th-note index from bar 0)
  //   e:  to step (exclusive)
  //   bf: build_from step (breakdown only)
  //   fl: flavor (0..2, breakdown only) or mode (flip/ride/hold)
  //   v:  voice / visitor / target id ("melodica", "horn", "perc", "sigh", "siren",
  //       "drone", "voice", "snare", "kick", "stab", "hat", "echo", ...)
  //   d:  depth / bend / amount (optional float)
  "gestures": [
    {"t": "arrive",    "f": 0,    "e": 128},
    {"t": "throw",     "f": 180,  "e": 184, "v": "snare"},
    {"t": "reveal",    "f": 256,  "e": 384, "v": "melodica"},
    {"t": "breakdown", "f": 512,  "e": 640, "bf": 576, "fl": 1},
    {"t": "brake",     "f": 624,  "e": 640, "d": 2.4},
    {"t": "peak",      "f": 640,  "e": 896, "d": 1.0},
    {"t": "wash",      "f": 2304, "e": 2496},
    {"t": "airlock",   "f": 2496, "e": 2560}
  ]
}
```

**Privacy rule (enforced at serialization):** `mic` and `news` gestures emit **only** `{"t": "mic", "f": ..., "e": ...}` and `{"t": "news", "f": ..., "e": ...}`. Never include recording IDs, timestamps, filenames, or headline text.

### 2.2 Backend Emitter 1: SuperCollider + `panel/server.py`

1. **In `engine/seq.scd` & `engine/conductor.scd`**:
   - Add a read-only `ctx[\sendVizScore]` builder triggered whenever:
     - `sendRiddim` fires for a new `seed`/`feel`/`bars`, OR
     - `conductor.scd` rebuilds `script` (also watch the separate `manualBuilds` list).
   - To bound individual message size, `sclang` splits the JSON string into **3,072-byte UTF-8 chunks** and sends over localhost `127.0.0.1`:
     - `/sd/viz/start`, `epoch` (int), `totalChunks` (int)
     - `/sd/viz/part`, `epoch` (int), `index` (int), `chunkString` (string)
     - `/sd/viz/end`, `epoch` (int)
   - Use the configured `panel_osc_port` for each instance (live panel receives on 57142, engine receives on 57141). Keep assembly in memory.
   - **Important `sclang` gotcha**: put every `var` before the first statement of its block, and put any new helper inside its own `{ ... }.value` closure in `seq.scd` (never bloating `desk.scd`'s boot selector table).
2. **In `panel/server.py`**:
   - Reassemble `/sd/viz/start|part|end` into an in-memory `viz_score: dict` and `viz_epoch: int`.
   - Add `GET /api/viz-score` (protected by existing `same_origin` middleware) returning `web.json_response(viz_score)`.
   - Include `"viz_epoch": viz_epoch` in `snapshot()` and broadcast `{"t": "viz_epoch", "epoch": viz_epoch}` over `/ws` whenever a new score completes.
   - **Why lazy HTTP instead of pushing 10 KB over `/ws`?** Phones sitting on the Board with the visualizer closed pay literally 24 bytes per track (`{"t":"viz_epoch","epoch":42}`). Only an open visualizer calls `fetch('/api/viz-score')` when `epoch` changes!
   - Add static routes in `panel/server.py` for `viz.js`, `/viz/{path:.+}`, and `/vendor/three.module.min.js` (safe path containment inside `STATIC`, `Cache-Control: no-cache` for app JS, `max-age=86400` for vendored `three.module.min.js`).

### 2.3 Backend Emitter 2: Rust/WASM + `web/app/bridge.js`

1. **In `web/crates/spacedub-core/src/controller.rs`**:
   - Add `emit_viz_score(&mut self)` calling a pure serializer `viz_score_json(&riddim, riddim_start, now_unix, &script, &warp, &key_changes, epoch)` whenever the resolved score changes, including accepted manual builds.
   - Emit as `{"t":"viz_score","score":{...}}` through the existing worker message queue (`self.out`).
   - Also expose `viz_score_json` to `spacedub-cli` (e.g., `spacedub-cli viz-score --preset ... --unix ...`) so parity tests can compare SuperCollider's and Rust's emitted scores directly!
2. **In `web/app/bridge.js`**:
   - Handle `case 'viz_score': st.vizScore = m.score; fire('viz_score', m.score); break;`
   - Expose `SD.vizClock()` returning `{ audioNow: ctx.currentTime, outputLatency: (ctx.outputLatency || ctx.baseLatency || 0), wallNow: Date.now() / 1000 }` so the visualizer locks tightly to the `AudioContext` clock!
   - No `AnalyserNode` is required for the core visuals (score-driven!), and `meter` messages already arrive at 10 Hz with all 26 strip levels + sub RMS + limiter GR.

### 2.4 Audio-to-Visual Synchronization Across All Listening Modes

**Draft clock model.** Use the corrected anchors and delayed score selection in §10.2 before testing these modes.

`VizBridge` computes a single continuous `effectiveUnixSec` every `requestAnimationFrame`:

| Mode | Clock Source | Latency Offset | Sync Accuracy |
| --- | --- | --- | --- |
| **Browser WASM (`window.SD`)** | Engine frame paired with track time (§10.2) | Output timestamp or fallback latency estimate | Measure against output |
| **Panel — Speakers / Both** | `performance.now() / 1000` anchored to a fresh sequencer sample via RTT midpoint | `0.0 s` | Measure against engine |
| **Panel — Phone Only (MP3 stream)** | Same anchored clock | `-(lagMs / 1000)` from `panel/static/index.html`'s existing stream `lag` estimator, slewed smoothly at max `0.4 s/s` so visuals never jump | Estimated only |
| **Panel — Kitchen Only / Silence** | Same anchored clock | `0.0 s` (live engine phase) | Live broadcast |

When the engine is **stopped** (`band.playing == 0`), `VizDirector` does not freeze into a dead screenshot — it transitions smoothly into **Standby Breath** (`standby = 1.0`), where the active world drifts slowly at 0.15× speed with gentle fog respiration and room-tone micro-shimmer until Start is pressed.

---

## 3. `VizDirector`: The Predictive Choreography Brain

File: `panel/static/viz/director.js`

`VizDirector` is the pure-JS mathematical engine shared by all 10 worlds. Every animation frame (`dt` clamped to `<= 0.05 s`), it takes `(vizScore, effectiveUnixSec, st.desk, st.cond, st.band, meterV, st.station)` and updates a **pre-allocated, zero-allocation `FrameState` object** passed into the active world's `update(fs, dt)`.

### 3.1 Playhead & Warp Math

```js
const relSec = Math.max(0, effectiveUnixSec - score.start_unix);
```
- If `score.warp.length === 0`: `stepF = relSec / (60 / score.bpm / 4)`.
- If `score.warp.length > 0`: binary search by seconds and interpolate between adjacent knots as in `step_at` (§10.2).
- Derived musical clocks:
  - `barF = stepF / 16`
  - `stepPhase = stepF % 1`, `beatPhase = (stepF / 4) % 1`, `barPhase = barF % 1`
  - `phrase4Phase = (barF / 4) % 1`, `phrase8Phase = (barF / 8) % 1`
  - `trackProgress = clamp(barF / Math.max(1, score.bars - score.airlock), 0, 1)`
  - `thirdF = clamp(trackProgress * 2, 0, 2)` (smoothly traverses `0 = TIGHT → 1 = DUBBY → 2 = DEEP`, weighted by `desk.x_versions`)

### 3.2 The Future Forecast Engine (Purely Felt Anticipation)

Every frame, `VizDirector` scans the sorted `score.gestures` over the rolling window `[stepF - 32, stepF + 256]` (2 bars past to 16 bars future) and synthesizes continuous physical forces:

| Signal | Lookahead Window | Curve / Physics | How Worlds Choreograph It (No Text!) |
| --- | --- | --- | --- |
| `future.breakdownApproach` | `8 bars` before `breakdown.f` | `smoothstep(0, 1, 1 - (f - stepF) / 128)` | Camera slowly pulls back; outer layers thin; lighting cools and narrows |
| `future.inBreakdown` | `[breakdown.f, breakdown.bf]` | Smooth 1-bar attack, sustained plateau, carries `breakdownFlavor` (0/1/2) | Floor mass drops away; cavernous vertical depth opens; suspended weightlessness |
| `future.buildTension` | `[breakdown.bf, breakdown.e]` | `pow(clamp((stepF - bf) / (e - bf), 0, 1), 2.1)` | **Dolly-zoom FOV compression**, converging lines, rising pitch-altitude, coiling geometry, intensifying rim light |
| `future.preDropBreath` | Resolved `gap_steps` before the return (0, 2, 4 or 8) | Rapid vacuum clamp `0→1` over 2 steps, hard release at `peak.f` | **Vacuum stillness**: turbulence freezes, peripheral bloom dims 60%, camera motion holds its breath |
| `future.dropImpact` | Fires at `peak.f` (`stepF >= peak.f`) | Ballistic impulse `exp(-(stepF - peak.f) * 0.22) * dropWeight` | **Detonation**: FOV snaps wide, radial shockwave / chromatic aberration pulse, full-spectrum palette bloom, architectural expansion |
| `future.dropMode` | At `peak` / `flip` / `hold` | Enum: `'normal' | 'half' | 'fakeout' | 'flip'` | `half` (`x_half_drop`): crushing 0.5× slow-motion heavy gravity; `fakeout`: false flash that collapses into hollow dark reverb; `flip`: sudden axis inversion / 90° camera roll |
| `future.washDissolve` | `16 bars` before `wash.f` through `wash.e` | Smooth ramp `0→0.4` pre-wash, `0.4→1.0` inside `wash` | Solid edges sublimate into particulate mist; geometry drifts apart and dissolves into infinite tail |
| `future.airlockVoid` | `[airlock.f, airlock.e]` | Bell curve peaking at 1.0 mid-airlock, fading as bar 0 of next riddim approaches | Deep cosmic silence; near-dark floating horizon; last 2 bars quietly seed the next riddim's hue from the distant vanishing point |
| `future.harmonicHue` | `2 bars` before each `keys` change | Maps `(root + keySemi) * 7 % 12` (circle of fifths) to a subtle ±28° hue shift around the preset's base palette + mode shift (Phrygian darker/crimson-cool, Dorian slate-amber, Major brighter/gold), crossfaded over the 2 bars leading into the modulation | The world's lighting temperature subtly turns *before* the chord change lands, locking into full clarity on the downbeat |
| `future.visitors[name]` | `2 bars` before `reveal.f` to `1 bar` after `reveal.e` | Attack over 32 pre-entry steps (`0→0.35` approaching from afar, `0.35→1.0` on stage), graceful 16-step exit | Each visitor (`melodica`, `horn`, `perc`, `sigh`, `siren`, `drone`, `voice`) manifests as a signature diegetic light-form entering the world's space |

### 3.3 Real-Time Gesture & Desk FX Physics (`fs.fx`)

All scheduled gestures **plus** live manual hand overrides (`desk['*.throw_*']`, `desk['echo.runaway']`, `desk['cloud.freeze']`, `desk['bus_sweep']`, etc.) merge into one normalized FX vector:

- `fx.echoThrow` (`0..1`, stereo `fx.echoPan ∈ [-1, 1]` oscillating when `echo.pingpong > 0`): bright trailing echo ripples arcing across stereo depth.
- `fx.ghostThrow` (`0..1`): **inverted negative-space flash** (darkens foreground, lights only wet background aura — matching how a ghost throw cuts the dry hit and leaves only the echo!).
- `fx.springStrike` (`0..1`, high-frequency damped oscillation `sin(t * 42) * exp(-t * 3.5)`): physical metallic tremor shuddering across geometry.
- `fx.runaway` (`0..1`): rising feedback bloom, recursive tunnel echo-trails, edge heat distortion.
- `fx.tapeBrake` (`0..1`, exact quadratic curve over `[brake.f, brake.e]`): **literal time-stretch and downward perspective droop** (`camera.fov` stretches, motion velocity drops to `0.08×`, vertical UV sag in `VizPost`), snapping elastically back to 1.0 on `brake.e`!
- `fx.cloudFreeze` (`0..1`): **time-crystallization** — particle velocities & surface wave time freeze near 0 while the camera smoothly orbits around the frozen sculpture and frost-specular sheen rises!
- `fx.sweep` (`0..1`, from `bus_sweep` + `stripsweep`): vertical elevation lift + low-end mass transparency (as the high-pass strips out the sub, heavy floor geometry lifts off the ground and turns airy).
- `fx.recede` (`0..1`): depth fog thickens and camera retreats into cavernous scale.
- `fx.spaceChop` (`0..1`): rhythmic gate pulse locked to the space chopper's rhythmic grid (`x_space_chop`), carving crisp dark negative-space slices into volumetric light.
- `fx.glitchCatch` (`0..1`): brief horizontal scan-slice / geometric facet stutter during `auxcatch` / `catchcut`.
- `fx.micPresence` & `fx.newsPresence` (`0..1`): warm ghostly refraction ripples (human voice) and subtle resonant interference rings (vocoded chord) — strictly abstract, never text!

### 3.4 Lookahead Note Kinematics (`fs.notes`)

Because `score.pat` contains the active block's patterns, `VizDirector` peeks **2 steps ahead** of `stepF`:

- `notes.kickImpact` (`0..1` sharp decay) & **`notes.kickAnticipate`** (`0..1` subtle 0.5-step crouch *right before* each kick so heavy geometry visibly inhales before stomping!).
- `notes.snareCrack` (`0..1` crisp transient) & `notes.hatShimmer` (`0..1`).
- `notes.bassPitch` (`0..1` normalized pitch), `notes.bassHold` (`0..1` sustained sub envelope), and **`notes.bassSlideLean` (`-1..+1`)**: peeks at the *upcoming* bass note when `slide == 1`, banking/tilting primary sculptures toward the next pitch 120 ms before the slide begins!
- `notes.chordBloom` (`0..1` from `stab`, `skank`, `organ` hits + chord interval tension).

### 3.5 Secondary Physical Telemetry (`fs.live` & `fs.dna`)

- `live.subRms` (`meter[2]`), `live.peak` (`meter[0]`), `live.limiterGr` (gain reduction derived from `meter[3]` — drives subtle edge-vignette pressure compression when the bus hits the limiter!), `live.density`, `live.wetness`, `live.tension`, and normalized per-strip meters (`live.strip.bass`, `live.strip.echo`, `live.strip.spring`, `live.strip.chamber`, `live.strip.mic`, `live.strip.news`, etc.).
- These **never drive primary structure** — they provide subtle physical breathing so live manual fader rides or hand-held throws on the Board are immediately reflected in the scene.
- `dna`: live dial-derived material DNA (`crunch`, `deep`, `synth`, `sparse`, `metal`, `acid`, `reese`, `chop`, `cloud`, `tunnel`, `ring`, `wanderDrift`), allowing every world to subtly reshape itself whenever you turn Tone/Space knobs or Wander shifts dials between tracks.

---

## 4. The 10 Bespoke Visual Worlds & 67 Per-Preset Signatures

Each of the **10 `GENRES` groups** in `panel/static/index.html` / `web/app/index.html` owns a dedicated ES module in `panel/static/viz/worlds/`. Every world implements the exact same lifecycle interface:

```js
export default {
  id: 'zion_orbital',
  name: 'Zion Orbital',
  genre: 'Deep dub and dub techno',
  init(ctx) {},      // ctx = { scene, camera, renderer, tier, rng, signature }
  applySignature(sig) {}, // Smoothly updates palette/fog/optics when preset or Station changes
  update(fs, dt) {}, // Zero-allocation per-frame choreography from FrameState
  resize(w, h) {},
  dispose() {},      // Disposes every Geometry, Material, Texture created by this world
};
```

### Universal Aesthetic Guardrails Across All 10 Worlds

1. **Dark-room luminance discipline**: Mean background luminance stays deep (`#030507`–`#0e0a09`). Color lives in light shafts, rim speculars, volumetric fog scattering, and emissive filaments — never flat bright screens that blind you in a dark room.
2. **Zero epileptic strobing**: No full-frame polarity flips or >3 Hz high-contrast flashes. Drop impacts use **spatial expansion, FOV snaps, warm bloom swells, and shockwave rings** rather than white-screen strobes.
3. **Motion grammar respects tempo**: A 45 BPM `deep night` riddim moves with geological patience; a 172 BPM `ragga jungle` riddim slices with razor parallax; a `tape brake` literally drags the entire world's velocity down to a syrupy crawl.
4. **No repeated primitives**: Every world uses a genuinely different geometric/shader backbone so flipping across genres feels like stepping through ten distinct art installations.

---

### World 01 — **THE TAPE CATHEDRAL**
*Genre: **Roots dub** (14 presets)* · `viz/worlds/01_tape_cathedral.js`

- **Concept**: Inside an impossibly vast, darkroom-lit Kingston-meets-orbital tape vault. Suspended overhead: colossal physical **brass spring-coil catenaries** (parametric helix meshes) that visibly shiver when `fx.springStrike` hits. Across the dark floor: concentric **dub-plate lathe grooves** etched in warm phosphor light that spin at the exact warped riddim tempo (`bpmLive`), while floating **magnetic tape ribbons** (custom vertex-shader spline strips carrying glowing oscilloscope modulation from `notes.bassPitch` and `fx.echoThrow`) weave between twin rotating reels receding into warm analog fog.
- **Shaders & Geometry**:
  - 1× custom GLSL lathe-disc floor plane (concentric vinyl micro-grooves + radial sub-bass displacement + specular dust sheen).
  - 3× suspended helical spring meshes (`TubeGeometry` with custom damped-wave vertex displacement driven by `fx.springStrike` and `live.strip.spring`).
  - 24–48× instanced magnetic tape ribbons with phase-shifted feedback echo trails.
  - 2× monumental slow-spinning slotted tape reels looming in deep fog background (their angular velocity physically halts and sags on `fx.tapeBrake`!).
- **Future Choreography**:
  - *Pre-breakdown*: lathe grooves dim from the outer rim inward; tape ribbons slacken and drift upward.
  - *Build → Peak*: reels accelerate smoothly, spring coils glow molten amber from center outward, camera dollies low over the lathe; on `preDropBreath` the reels freeze dead still for two beats; on `Peak` a concentric golden lathe shockwave erupts outward and all three springs ring simultaneously.
  - *Visitors*: `melodica` weaves a warm emerald-amber luminous ribbon through the center aisle; `horn` lights twin brass monolith sconces along the vault walls; `perc` drops rhythmic phosphor rings onto the lathe.
  - *Wash / Airlock*: tape ribbons unspool into weightless golden embers; reels coast to a halt in velvet dark.

**Per-Preset Signatures (14):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `dub plate` | Deep obsidian / warm amber `#e89b3c` / Dub emerald `#38b87c` | Classic balanced lathe, crisp gold groove highlights |
| `black ark` | Soot brown `#0b0705` / burnt ochre `#d96b27` / smoke red `#a8382b` | Heavy analog grain (`crunch` boost), thick sulfur fog, erratic tape flutter |
| `nyabinghi` | Earth umber `#0a0806` / ritual gold `#e6b347` / deep crimson `#9e2a2b` | Slower ceremonial orbit, larger concentric drum-ring ripples on floor |
| `on-u live` | Cold charcoal `#07090b` / halogen white `#dfe8e2` / tungsten `#f09a36` | High-contrast stage spotlight cones, sharper spring shimmer |
| `mc session` | Velvet black / warm mic brass `#d4a359` / emerald `#46c08a` | Center vocal light-column breathes strongly on `fx.newsPresence` / `micPresence` |
| `call and answer` | Deep teal-black / twin amber `#e8a23c` & cyan `#4fd1c5` | Stereo split reels: left amber (hook), right cyan (horn answer) visibly converse |
| `melodic` | Midnight indigo `#060812` / honey gold `#f2c15a` / seafoam `#5cd6b2` | Taller, sweeping ribbon arcs following melodic contour |
| `phrygian` | Volcanic plum `#0c050a` / desert saffron `#e07b39` / blood ruby `#c43347` | Dramatic low-angle shadows, sharp chromatic tension tint |
| `odd time` | Slate black / copper `#d87a4a` / chartreuse `#b9d86a` | Asymmetric triple-reel geometry hinting at 3-bar / 5-beat polyrhythm |
| `plain` | Neutral dark `#080a09` / clean phosphor `#c8d6cc` / pale mint `#6bc29a` | Minimal, austere, studio-monitor clarity, low bloom |
| `bare` | Pitch black `#040505` / bone ivory `#bfb8a8` / dim amber `#8c6d46` | Ultra-sparse: single lathe disc + one lone ribbon, vast negative space |
| `lovers rock` | Warm burgundy-black `#0f060a` / rose gold `#e88ca5` / warm peach `#f2b880` | Soft velvet bloom, slow romantic camera sway, silken ribbons |
| `steppers` | Iron black `#060809` / marching gold `#f0a63a` / steel blue `#5aa9f5` | Forward-driving rhythmic groove pulses locked to four-on-the-floor |
| `digital dub` | Dark slate `#05090b` / crisp cyan `#3ad6d0` / lime phosphor `#7ae868` | Clean geometric precision on tape ribbons, quantized oscilloscope stepped edges |

---

### World 02 — **ZION ORBITAL** *(Reference World — Built First)*
*Genre: **Deep dub and dub techno** (9 presets)* · `viz/worlds/02_zion_orbital.js`

- **Concept**: Gibson's *Neuromancer* rendered as pure architectural cinema. The camera glides endlessly down the axis of a colossal, fog-drowned **brutalist orbital megastructure**: towering cyclopean matte-slate monoliths and suspended orbital trusses extending to infinity, sliced by volumetric **sodium-vapor and cold cyan light shafts** pouring through kilometer-high architectural slits. The entire station breathes with sub-bass pressure — monoliths subtly heave and part along tectonic seams, while distant beacon arrays pulse across the void.
- **Shaders & Geometry**:
  - `InstancedMesh` (160 desktop / 72 mobile) of beveled brutalist monoliths & ribbed orbital rings with custom PBR-lite GLSL shader (height fog, wet-slate roughness, vertical light-slit rim lighting, tectonic sub-bass micro-displacement).
  - 12–24× custom volumetric light-shaft planes (depth-faded additive ray-cones that sweep slowly with `x_phase_chords` / `x_drift` and slice rhythmically with `fx.spaceChop`).
  - Distant orbital dust field (`Points`, 1200 desktop / 400 mobile) that halts dead in 3D space during `fx.cloudFreeze` while the camera continues gliding past frozen motes!
- **Future Choreography**:
  - *Three thirds (`TIGHT → DUBBY → DEEP`)*: the corridor gradually widens from tight industrial bulkhead (TIGHT) into cathedral-scale cavernous chasm (DUBBY) into bottomless fog-submerged abyss (DEEP).
  - *Pre-breakdown*: monoliths slide laterally outward, opening a vast empty chasm ahead.
  - *Build → Peak*: volumetric shafts rotate inward to intersect at a single blinding vanishing point; camera FOV tightens from 58° down to 34°; on `preDropBreath`, all shaft rotation halts and fog darkens; on `Peak`, FOV snaps to 72° as a horizontal plane of light blasts down the entire corridor!
  - *Echo throws*: luminous light-pulses race away down the architectural corridor in receding perspective echoes (and bounce left↔right walls when `echo.pingpong` is active).
  - *Airlock*: the megastructure ends abruptly at a dark orbital bulkhead door; camera floats in pure starless void; on bar 0 of the next riddim, the next structural bay ignites ahead.

**Per-Preset Signatures (9):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `deep night` | Abyssal navy `#03050a` / cold sodium `#4d7ea8` / ice cyan `#6ce5f0` | Deepest fog, slowest geological glide, immense scale |
| `ghost room` | Phantom charcoal `#07080a` / pale bone `#b7c4cc` / ghostly teal `#559e99` | Translucent hollowed monoliths, high `recede` cavern depth |
| `space echo` | Deep void `#040609` / tape amber `#e89c3e` / phosphor cyan `#49c6c0` | Long repeating light-arch reflections racing down the shaft |
| `zion orbit` | Orbital ink `#040708` / Rastafari-noir emerald `#34b878` / warm sodium `#e39a34` | Curved cylindrical hull ribs rotating gently around the flight axis |
| `tunnel dread` | Pitch soot `#030305` / iron rust `#b84a32` / cold tungsten `#8fa3b0` | Tight, claustrophobic resonant tunnel rings pulsing with `x_tunnel` pitch |
| `pressure` | Heavy slate `#050507` / molten orange `#e85d2a` / steel `#7b8894` | Heaviest tectonic floor heave, high limiter-crush vignette tension |
| `berlin chord` | Concrete night `#060709` / overcast silver `#c2ccd4` / icy blue `#4f8fd6` | Minimal Bauhaus monoliths; razor-clean chord-stab light flashes across concrete |
| `broken pole` | Arctic dark `#04070c` / polar blue `#3d9be9` / cracked white `#dcebf7` | Tilted, fractured monolith arrays leaning at off-axis angles |
| `biokinetics` | Deep petrol `#040908` / clinical mint `#46c08a` / muted ochre `#b89c52` | Ultra-clean, hypnotic geometric symmetry, surgical Basic Channel restraint |

---

### World 03 — **ABYSSAL BIOLUME**
*Genre: **Downtempo and ambient** (5 presets)* · `viz/worlds/03_abyssal_biolume.js`

- **Concept**: Deep-ocean twilight zone — a living, refractive **fluid caustic field** and translucent undulating **abyssal membrane** floating above slow-drifting bioluminescent filaments. Zero hard industrial angles: everything is optical, buoyant, and unhurried. Designed so `ambient dub` (which is beatless!) looks breathtaking without a single kick drum.
- **Shaders & Geometry**:
  - Full-horizon custom GLSL **multilayer simplex/curl-noise undulating membrane** (vertex-displaced translucent mesh with Fresnel iridescence, subsurface glow, and animated underwater caustic projection).
  - 3D **bioluminescent spore/filament cloud** (`Points` + curved `LineSegments` driven by curl-noise flow field in a lightweight vertex shader).
  - Soft overhead **water-surface caustic canopy** casting shifting light webs downward.
- **Future Choreography**:
  - *Beatless & slow pacing*: moves by chord progression, harmonic density, and `cond.wetness` / `cond.tension` rather than frantic beats.
  - *Key change anticipation*: bioluminescent tint ripples like an ink cloud spreading across water starting 2 bars before the modulation.
  - *Build → Peak*: current pulls spores inward into a luminous vortex bloom; on `Peak` (or chord swell) the vortex unfurls into a glowing jellyfish-like canopy expansion.
  - *Visitors*: `sigh` blooms as an ethereal ribbon veil drifting across the current; `drone` deepens the abyssal floor glow; `mic` sends warm concentric water-surface rings overhead.
  - *Cloud freeze*: spores suspend motionless like stars in glass while caustics continue shimmering softly across them.

**Per-Preset Signatures (5):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `trip hop` | Midnight plum `#08050d` / smoky lavender `#9d7cd8` / warm amber `#e09850` | Slower viscous ink-fluid surface, dusty warm film grain |
| `hip hop` | Dusk indigo `#07080f` / warm gold `#e6a94e` / teal `#42b8a8` | Heavier buoyant surface bob locked to boom-bap pocket |
| `chill hip hop` | Warm twilight `#09080c` / peach dusk `#e89c74` / sage `#6ec49c` | Softest bloom, low contrast, warm sunset caustics |
| `psydub` | Deep teal-indigo `#030a0d` / biolume cyan `#2ee8d8` / violet `#b366ff` | High iridescent Fresnel shift, curling psychedelic plankton trails |
| `ambient dub` | Trench black `#020508` / abyssal sapphire `#2a6fb8` / pale aqua `#7ce8e0` | Ultra-slow drift, zero beat jerk, maximum meditative expanse |

---

### World 04 — **CHROMATIC PAVILION**
*Genre: **House and garage** (9 presets)* · `viz/worlds/04_chromatic_pavilion.js`

- **Concept**: A sleek, sunlit-at-midnight **modernist architectural pavilion** of mirror-black obsidian water floors, slender luminous vertical light-columns, and floating translucent dichroic glass louvers that pivot and catch light in syncopated groove patterns. Warm, glamorous, kinetic, deeply musical — like a James Turrell × Mies van der Rohe space breathing with a 124 BPM pocket.
- **Shaders & Geometry**:
  - Mirror-black reflective floor plane (custom planar reflection approximation / Fresnel light-bar reflection shader — cheap on mobile, looks razor-sharp!).
  - `InstancedMesh` (96 desktop / 48 mobile) of slender kinetic light-columns & pivoting dichroic glass baffles arranged in a radial colonnade that opens, waves, and sweeps in lockstep with `notes.kickImpact`, `notes.hatShimmer`, and `notes.chordBloom`.
  - Floating horizontal horizon light-bands that glide along the roof canopy on skank/piano chord hits.
- **Future Choreography**:
  - *Groove grammar*: on four-on-the-floor (`club 128`, `tech house`), a kinetic wave ripples cleanly down the colonnade on every quarter beat; on shuffled UKG (`ukg bounce`, `amapiano`), alternating baffles pivot in crisp syncopated skip patterns!
  - *Build → Peak*: dichroic glass louvers tilt in unison toward the camera, stacking golden/cobalt reflections into a rising wall of light; camera sweeps smoothly upward; on `preDropBreath` all louvers snap edge-on (instant dark silhouette!); on `Peak` they fan open 90° in a radiant chromatic cascade!
  - *Wash / Airlock*: pavilion lights dim column by column from far to near until only a single warm horizon reflection shimmers on the black water.

**Per-Preset Signatures (9):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `deep house` | Velvet navy `#060710` / warm dusk amber `#e8964c` / deep rose `#c95b7a` | Slow orbiting camera, plush warm golden-hour reflections |
| `piano house` | Midnight sapphire `#050814` / ivory gold `#f5d27a` / sky cyan `#5ec8f2` | Bright cascading vertical light-chords dancing across columns on `stab`/`piano` |
| `tech house` | Carbon black `#060708` / electric lime `#8ae84c` / crisp white `#e6f0ea` | Tight mechanical precision, sharp geometric baffle rotations |
| `club 128` | Deep obsidian `#05060a` / cobalt `#3d7eff` / magenta `#e84ca8` | Bold stadium-scale light beams, strongest drop fan-out |
| `ukg bounce` | Urban midnight `#07060d` / neon mint `#46e8a0` / violet `#9a66ff` | Bouncy syncopated 2-step louver skip choreography |
| `minimal` | Architectural grey-black `#08090a` / pure tungsten `#dad6cc` / pale ice `#8ab4c9` | Sparse columns, restrained micro-rotations, gallery purity |
| `jazz techno` | Espresso ink `#0a0706` / brass gold `#dba24a` / smoky teal `#489e96` | Asymmetric angled louvers, warm smoky haze, organic sway |
| `dub disco` | Velvet indigo `#090512` / mirror silver `#e6e2f0` / warm coral `#f06e5a` | Prism-refracted specular glints, sweeping ceiling arc lights |
| `amapiano` | Terracotta night `#0c0705` / sunset ochre `#eb9234` / deep emerald `#3db87a` | Deep log-drum floor ripple rings radiating across the mirror water |

---

### World 05 — **FERROFLUID MONOLITH**
*Genre: **Techno** (5 presets)* · `viz/worlds/05_ferrofluid_monolith.js`

- **Concept**: Pure industrial darkroom sculpture. At center stage hovers a dense, glistening **black ferrofluid / liquid-obsidian core** suspended inside a stark brutalist concrete-and-laser-plane chamber. Under magnetic tension (`notes.bassPitch`, `dna.acid`, `future.buildTension`), razor-sharp magnetic spikes erupt across the liquid metal surface while thin, surgical **laser light-planes** slice the surrounding black fog.
- **Shaders & Geometry**:
  - High-subdivision icosahedron core (`detail = 5` desktop / `4` mobile) with custom GLSL **magnetic-spike + curl-ridge vertex displacement**, analytical perturbed normals, environment-less studio softbox specular reflection + iridescent oil-slick rim Fresnel.
  - 6–10× thin translucent **laser scan planes** (custom GLSL beam shader with dust-scattering noise) rotating around the core and locking into rigid orthogonal grids on drops.
  - Stark gridded industrial floor receding into ink-black fog with kick-driven shock-rings.
- **Future Choreography**:
  - *Bass & Acid*: ferrofluid spikes track `notes.bassSlideLean` (the spikes literally lean toward the next note before the slide!) and ripple with liquid mercury sheen when `dna.acid` / `x_squelch` is high.
  - *Build → Peak*: the ferrofluid core contracts tightly and lifts vertically as laser planes converge into a razor-tight cage around it; on `preDropBreath` the spikes freeze like volcanic glass; on `Peak` the core explodes outward into maximum magnetic spike amplitude as laser planes slam horizontal!
  - *Half-drop / Flip*: core drops violently toward the floor in heavy slow-motion gravity; laser planes rotate 90° vertical.
  - *Space Chop*: laser planes cleanly shutter on/off in razor-sharp rhythmic bursts.

**Per-Preset Signatures (5):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `techno` | Pure black `#030304` / cold mercury `#cfd8de` / industrial red `#e03a32` | Classic Berghain-noir austerity: chrome core + crimson laser horizon |
| `dark rumble` | Abyssal soot `#020203` / obsidian `#5e6670` / furnace ember `#c44420` | Massive low-hovering heavy core, deep sub-rumble floor tremors |
| `acid warehouse` | Dark petrol `#040706` / acid chartreuse `#b8f230` / chrome `#d8e6dc` | Liquid-mercury specular spikes rippling rapidly with acid resonance |
| `melodic techno` | Deep midnight `#04060e` / electric ice `#52b2ff` / warm amber `#f09a4a` | Sculptural crystalline facets + sweeping cathedral laser arcs |
| `electro` | Ink indigo `#050510` / robotic cyan `#30e8e0` / crisp white `#e8f4f8` | Sharp geometric octahedral snapping + crisp syncopated laser grids |

---

### World 06 — **HYPERBOLIC MYCELIUM**
*Genre: **Psytrance** (2 presets)* · `viz/worlds/06_hyperbolic_mycelium.js`

- **Concept**: A seamless, hypnotic **fullscreen GLSL raymarched SDF manifold** — flying endlessly inward through an organic-meets-mathematical **hyperbolic sacred-geometry / bioluminescent mycelial tunnel** that folds, twists, and blooms in non-Euclidean space. Pure shader sorcery, framed with a subtle layer of foreground 3D bioluminescent particles for true stereo parallax.
- **Shaders & Geometry**:
  - Full-screen quad running a custom **analytical SDF raymarcher** (48–64 steps desktop / 28–36 steps mobile, adaptive via quality governor!) combining domain-repeated Kleinian/gyroid folds, spiral tunnel twist, cosine spectral palette dispersion, and ambient occlusion.
  - Light 3D foreground particle layer (`Points`, 300 desktop / 120 mobile) streaming past the lens to amplify depth and velocity.
- **Future Choreography**:
  - *Continuous flight*: forward raymarch velocity locks directly to `bpmLive` and `notes.kickImpact` (rolling 16th-note forward propulsion!).
  - *Phasers & Drift*: `x_phase_chords` / `x_phase_echo` smoothly rotate the gyroid symmetry fold angle and spectral dispersion phase.
  - *Build → Peak*: tunnel radius narrows while twist angle accelerates and manifold detail sharpens; on `preDropBreath`, forward travel halts in suspended zero-G; on `Peak`, the tunnel bursts open into an infinite cathedral-scale fractal cavern!
  - *Tape Brake*: forward Z-velocity visibly decelerates to near-zero while the tunnel geometry stretches longitudinally before slingshotting forward.

**Per-Preset Signatures (2):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `darkpsy` | Void black `#030206` / ultraviolet `#8f38ff` / venomous cyan `#28e8c8` | Sharp crystalline Kleinian folds, relentless high-velocity inward pull, dark twilight palette |
| `forest psy` | Moss abyss `#030805` / biolume spore-green `#4ce87a` / fungal amber `#e89c30` | Organic twisted gyroid root-canopy, glowing mycelial tendrils, warm mossy fog |

---

### World 07 — **KINETIC WIREFRAME CITY**
*Genre: **Jungle and drum & bass** (7 presets)* · `viz/worlds/07_kinetic_wireframe_city.js`

- **Concept**: High-velocity midnight aerial flight over an infinite **brutalist architectural wireframe & smoked-glass megacity**. Crisp architectural tower silhouettes, slicing highway light-streaks that accelerate on breakbeat rolls, sweeping radar horizon arcs, and razor-sharp parallax motion. Built for speed, syncopated break-slices, and dramatic time-warping rewinds.
- **Shaders & Geometry**:
  - `InstancedMesh` (240 desktop / 100 mobile) of procedurally proportioned brutalist towers on a scrolling toroidal grid (zero allocations — instances wrap cleanly behind the camera!) with custom GLSL edge-wireframe + window-slit lighting + atmospheric horizon fog.
  - 60–120× high-speed instanced **breakbeat light-streaks** streaming along aerial lanes, firing sharp bursts on every sliced snare/ghost-tap (`notes.snareCrack`, `notes.hatShimmer`).
  - Overhead sweeping **orbital radar arc** tracing the track's 8-bar phrase cycle.
- **Future Choreography**:
  - *Breakbeat slices & Flips*: rapid camera lateral bank on break fills; during `Flip` (half-time or double-time drums), flight altitude dramatically swoops down between towers or pulls high above the skyline!
  - *Build → Peak*: flight speed ramps smoothly while the camera climbs steeply above the skyline; on `preDropBreath`, city lights black out row by row in a single breath; on `Peak`, the camera dives straight into the canyon at full speed as the entire skyline ignites!
  - *Tape Brake / Rewind (`x_rewind`)*: **literal visual rewind** — the flight velocity reverses momentarily, light-streaks streak backward past the camera, then slams forward on the downbeat!
  - *Visitors*: `pad` / `sigh` paints luminous aurora ribbons across the upper night sky; `melodica` / `rave` flashes distant rooftop beacon towers.

**Per-Preset Signatures (7):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `jungle dub` | Night asphalt `#040706` / sodium amber `#f09a36` / Dub emerald `#3cd48a` | Low gritty canyon flight, warm fog, analog dust streaks |
| `ragga jungle` | Deep night `#070506` / fiery gold `#f5b832` / crimson `#e0443c` | Fastest canyon flight, bold kinetic streaks, high-energy rooftop strobes |
| `atmo dnb` | Stratosphere indigo `#040814` / ice cyan `#5ce0f5` / soft silver `#c8dce8` | High-altitude glide *above* the clouds & spire tops, serene luminous horizon |
| `liquid` | Twilight violet `#070614` / warm rose `#f07aa8` / liquid gold `#f5c468` | Silky wide-arc banking turns, glowing mist lakes between towers |
| `techstep` | Cold gunmetal `#040507` / surgical green `#48e878` / steel `#8fa0a8` | Sharp clinical wireframe precision, stark high-contrast shadows |
| `halftime` | Heavy slate `#050508` / molten copper `#d86838` / cold white `#d6dfe6` | Colossal slow-looming monolith skyscrapers, massive half-speed heavy glide |
| `footwork` | Pitch black `#030408` / hyper electric blue `#3a8cff` / neon coral `#ff5277` | Snappy syncopated lateral lane-shifts and razor-sharp rhythmic grid slices |

---

### World 08 — **GRAVITY WELL**
*Genre: **Dubstep and grime** (6 presets)* · `viz/worlds/08_gravity_well.js`

- **Concept**: Pure acoustic mass and gravitational lensing. At the heart of a stark darkroom void sits a dense **event-horizon black sphere** surrounded by a razor-thin luminous **accretion ring** and a **cymatic iron-sand spatial lattice** that visibly warps, shears, and wobbles under sub-bass LFO pressure (`dna.reese`, `notes.bassPitch`). Space itself bends around the bass.
- **Shaders & Geometry**:
  - Central **gravitational lensing halo** (custom GLSL Fresnel-distorted accretion disc + Einstein ring shader that physically wobbles and ripples in sync with bass wobble / reese modulation).
  - Surrounding **cymatic distortion grid** (`InstancedMesh` or vertex-displaced geodesic wire lattice) whose vertices are pulled radially inward by the gravity well and sheared sideways on `notes.bassSlideLean`!
  - Crisp **high-voltage grime arc filaments** (`LineSegments`, electric ice-blue/violet) that crackle sharply between orbital nodes on `snareCrack`, `grime` hooks, and `x_resonator` stabs.
- **Future Choreography**:
  - *140 BPM tension & release*: the essence of deep dubstep is *weight and space*. During quiet passages, the gravity well floats in eerie black stillness with only a hairline accretion glow.
  - *Build → Peak*: the cymatic grid stretches taut toward the black core as the event horizon swells; on `preDropBreath`, the accretion ring collapses to a pinpoint of dark vacuum; on `Peak`, a crushing **gravitational lensing shockwave** ripples outward across the entire lattice, distorting space like a dropped anvil!
  - *Wobble & Reese*: when `feel_bass == 16` (Wobble) or `x_reese_move > 0`, the accretion ring visibly undulates in rhythmic phase-locked lensing waves!

**Per-Preset Signatures (6):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `dubstep` | Void obsidian `#030306` / deep violet `#7b4ce8` / cold white `#dde6f0` | Classic cavernous sub-weight, clean gravitational shockwaves |
| `deep 140` | Pitch slate `#030506` / muted teal `#389e9c` / dim silver `#9ab0b5` | Ultra-minimalist, vast black emptiness, slow heavy tidal pull |
| `grime` | Concrete ink `#040508` / frost ice `#7ae8ff` / raw steel `#c8d4dc` | Razor-sharp electrical grime arcs, crisp jagged cymatic facets |
| `dubstep wobble` | Abyssal purple `#05020a` / neon violet `#a84cff` / acid green `#66f052` | Intense rhythmic accretion-ring lensing undulation |
| `grime hook` | Dark indigo `#05060e` / arctic cyan `#4cd8ff` / electric amber `#f0a63a` | Twin orbiting lightning-arc nodes answering each melodic hook |
| `deep 140 space` | Deep cosmos `#020408` / nebula indigo `#4c6ee8` / ghostly aqua `#6ee8d8` | Expanded starfield-lattice depth, cavernous long-tail echo rings |

---

### World 09 — **SOLAR SOUND SYSTEM**
*Genre: **Dancehall** (2 presets)* · `viz/worlds/09_solar_sound_system.js`

- **Concept**: Monumental **architectural sound-system bass-bin & folded-horn monoliths** standing silhouetted on a vast volcanic obsidian plain beneath a smoldering **tropical dusk / ultraviolet heat-haze horizon**. Concentric acoustic pressure-rings radiate visibly from the speaker mouths across the heated air, shimmering with refractive heat-mirage distortion.
- **Shaders & Geometry**:
  - Sculptural central **folded-horn & woofer-array tower** built from clean geometric bevels and glowing acoustic waveguide slits (subtle physical cone/slit excursion driven by `notes.kickImpact` and `live.subRms`).
  - Expanding **3D acoustic pressure-rings** (instanced torus/ring meshes with heat-haze radial fade) launched on every dembow kick/snare accent.
  - Custom GLSL **volcanic dusk sky dome** with shimmering heat-mirage horizon band and low-angle golden-to-ultraviolet gradient.
- **Future Choreography**:
  - *Dembow pocket*: alternating left/right horn-stack light waves lock into the unmistakable 3+3+2 dancehall bounce.
  - *Build → Peak*: dusk horizon deepens toward bruised ultraviolet while the speaker waveguides heat to incandescent gold; on `preDropBreath`, heat-haze stills; on `Peak`, a colossal golden pressure-dome radiates across the entire plain!
  - *Siren & Mic*: `siren` sweeps a searchlight beacon across the dusk sky; `mic` / `news` lights the center horn mouth with warm volcanic glow.

**Per-Preset Signatures (2):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `dark dancehall` | Volcanic black `#080405` / ember crimson `#d83c2c` / ultraviolet `#7a3ce8` | Brooding nocturnal heat, shadowy monolith silhouette, heavy red pressure rings |
| `dancehall` | Warm dusk `#0d0605` / solar gold `#f5a630` / tropical magenta `#e8487a` | Radiant terracotta-gold sunset horizon, vibrant kinetic dembow waves |

---

### World 10 — **THE ANECHOIC LAB**
*Genre: **Playgrounds** (8 presets)* · `viz/worlds/10_anechoic_lab.js`

- **Concept**: A surreal, high-tech **experimental audiovisual physics chamber** where `MORE_CREATIVE_SOUNDS.md`'s wildest sonic experiments become visible 3D sculptures. At center stage floats a **morphing parametric harmonic attractor / impossible crystal prism** surrounded by a spherical **3D interference field** (Lissajous orbits, spectral-panning orbital beacons, glitch-sliced volumetric shards). It is deliberately the weirdest, most reactive, most chameleon-like world in the suite.
- **Shaders & Geometry**:
  - Dynamic **3D harmonic Lissajous / supershape sculpture** (custom vertex-shader deformed geodesic sphere + glowing parametric harmonic curve ribbons whose knot ratios `(p, q)` shift with the riddim's chord intervals and `x_exotic_scale`!).
  - 64–128× instanced **spectral-panning prism shards** orbiting on stereo axes (`x_spectral_pan`, `x_spread`) that physically fracture and stutter-slice on `fx.glitchCatch`.
  - Clean minimalist anechoic chamber wireframe cage fading softly into dark void at the perimeter.
- **Future Choreography**:
  - *Cross-modulation made visible*: `fx.spaceChop` carves rhythmic dark wedges through the prism cloud; `fx.glitchCatch` freezes and repeats a geometric slice mid-orbit; `fx.cloudFreeze` locks all shards into a crystalline halo; `notes.chordBloom` morphs the central supershape's harmonic symmetry order!
  - *Build → Peak*: shards lock into tight concentric orbital shells spinning up around the central prism; on `preDropBreath`, the whole chamber snaps into stark black-and-white wireframe; on `Peak`, the shells shatter outward into full iridescent dispersion!

**Per-Preset Signatures (8):**

| Preset | Palette (Bg / Primary / Accent) | Signature Twist |
| --- | --- | --- |
| `eski grime v2` | Arctic dark `#03060a` / glacial cyan `#52f0ff` / ice white `#e8f8ff` | Razor-sharp crystalline shards, stark icy sparkle, snappy zero-decay edges |
| `zion choir` | Deep cathedral `#06040c` / choral gold `#f0c45a` / ethereal violet `#a878ff` | Luminous vocal-formant halo rings orbiting a glowing harmonic choir core |
| `iron tunnel` | Forge soot `#060505` / hammered steel `#b8c0c8` / resonant rust `#e06230` | Metallic ring-resonator concentric pipes ringing with `x_tunnel` pitch |
| `acid throat` | Dark venom `#040805` / acid lime `#a8f532` / magenta `#e848a0` | Undulating liquid-formant supershape twisting rapidly with acid & vocoder |
| `berlin ghost` | Mist charcoal `#060709` / spectral pale `#cfd8dc` / cold blue `#5898d4` | Translucent phantom double-exposure prism, long ghosted trails |
| `gnawa sub` | Desert obsidian `#090604` / Moroccan saffron `#eb9a30` / indigo `#3c5ce8` | Hypnotic circular trance-orbit rings, deep grounded earth-gravity bounce |
| `glitch box` | Terminal black `#030506` / phosphor green `#46f088` / fault red `#f04858` | Maximum prism shard slicing, crisp stutter-frame offsets on `fx.glitchCatch` |
| `alien drift` | Cosmic ink `#03050d` / iridescent teal `#32e8d0` / ultraviolet `#b852ff` | Non-integer chaotic attractor knot slowly morphing in zero gravity |

---

### Handling `e1`, `random`, Custom Presets, and **The Station**

- **`e1` ("the starting tuning")**: Defaults to **World 02 — Zion Orbital** with the signature `zion orbit` palette (faithful to the original *Neuromancer* dub machine identity).
- **`random` & User-Saved Presets (not in `GENRES`)**: `viz/presets.js` includes a deterministic **Dial-to-World Classifier** that inspects the live desk dials (`feel_slow`, `x_four_floor`, `x_break`, `x_squelch`, `x_beatless`, `x_dancehall`, `x_glitch_catch`, `x_wobble` / `feel_bass`, `x_tunnel`) to automatically select the most fitting of the 10 worlds AND synthesizes a tasteful dark-room palette directly from the preset's `feel_deep`, `feel_synth`, `feel_crunch`, and `seed`!
- **The Station (`st.station.on`)**:
  - When Day and Night presets share the same visual world, `applySignature` smoothly interpolates their two palettes, fog densities, and exposure continuously by `station.mix ∈ [0, 1]`.
  - When Day and Night presets belong to *different* visual worlds, the world switches cleanly at `station.mix` crossing `0.5`, **deferred until the next track's `airlock`** (or immediate smooth crossfade if toggled manually) so the visual universe never cuts abruptly mid-groove!

---

## 5. Three.js Engine, Custom Optical Post-Processing & Mobile Performance

### 5.1 Vendoring Strategy (Zero Bundler, Zero CDN, Offline-First PWA)

`spacedub` runs on a private tailnet (`panel/`) and as an offline-capable PWA (`web/`). It must **never** load Three.js from a public CDN.

To keep the build dead-simple and avoid ES import-map headaches on iOS Safari:

1. **Vendor the paired modules** `three.module.min.js` and `three.core.min.js` from `three@0.172.0` together under `panel/static/vendor/`. See the [r172 build configuration](https://raw.githubusercontent.com/mrdoob/three.js/r172/utils/build/rollup.config.js). All file lists and routes below need both.
   - Provide `scripts/fetch-three.sh` (idempotent, pulls `three@0.172.0` via `npm pack` exactly like `meSpeak` in `web/build-web.sh`, extracts both files and the MIT license). Check the package integrity and make the files available to the standalone panel too.
   - Re-export Three from `viz/three.js` via `'../vendor/three.module.min.js'`. Worlds import `'../three.js'` using standard relative ES module paths — **zero bundler, zero `importmap`, works in every modern desktop and iOS browser.**
2. **Do NOT vendor `examples/jsm/postprocessing/`**. Instead, write a dedicated, ~180-line **`panel/static/viz/post.js` (`VizPost`)** directly on `THREE.WebGLRenderTarget`:
   - **Pass 1**: Scene renders into a `HalfFloatType` (with `UnsignedByteType` fallback if `EXT_color_buffer_half_float` is absent) primary FBO.
   - **Pass 2–3**: **Dual-filter Kawase Bloom** at half-res → quarter-res → half-res (three fullscreen blits, benchmark on device).
   - **Pass 4 (Optical Composite)**: Combines scene + bloom with:
     - **ACES Filmic Tone Mapping** (prevents neon clipping, keeps darks lush)
     - **Drop-Impact Radial Chromatic Aberration** (`0` at rest; spikes subtly to `0.004` on `future.dropImpact` and `fx.springStrike`)
     - **Tape-Brake Optical Sag** (`fx.tapeBrake` subtly stretches vertical UV curvature & warms vignetting)
     - **Limiter-Crush Vignette** (gentle darkened framing driven by `live.limiterGr` + `future.preDropBreath`)
     - **Analog Film Grain** (subtle high-frequency dither that eliminates dark-room 8-bit gradient banding on OLED phones, scaled slightly by `dna.crunch`)

### 5.2 Adaptive Mobile Quality Governor

iOS Safari/Chrome GPUs throttle hard if pushed blindly at 3× DPR. `VizEngine` (`panel/static/viz/engine.js`) runs an automatic 3-tier governor:

| Tier | Initial Device Heuristic | Max DPR | Post-FX Bloom Scale | Raymarch Steps (World 06) | Instance Budget |
| --- | --- | --- | --- | --- | --- |
| **`HIGH`** | Desktop GPU (`!isMobile && innerWidth >= 1024`) | `Math.min(dpr, 2.0)` | `0.5×` | `56` | `100%` |
| **`MED`** | Modern mobile / laptop (`isMobile`) | `Math.min(dpr, 1.5)` | `0.35×` | `36` | `55%` |
| **`LOW`** | Fallback if rolling 60-frame EMA > `24 ms` (mobile) or > `20 ms` (desktop) | `1.0` | `0.25×` (1-pass bloom) | `24` | `35%` |

- **Hysteresis**: Drops one tier if rolling average frame time exceeds budget for 3 consecutive seconds; probe one tier up after 10 seconds of stable presentation at target cadence.
- **Zero-Allocation Render Loop**: Every world pre-allocates its `THREE.Matrix4`, `THREE.Vector3`, `THREE.Quaternion`, `THREE.Color`, and typed arrays in `init()`. No `new` inside `update()` or `render()`.
- **Clean Context Teardown**: When the user exits the visualizer back to the Board, `VizEngine` cancels `requestAnimationFrame`, disposes the active world's geometries/materials/textures, disposes `VizPost` render targets, calls `renderer.dispose()` + `gl.getExtension('WEBGL_lose_context')?.loseContext()`, and removes the `<canvas>`. Pause the loop while hidden.
- **World Switching Crossfade**: Switching presets across genres or picking a manual world runs a **1.2 s optical eclipse** (`VizPost` exposure dips smoothly to black over 0.45 s → old world disposes → new world initializes on the black frame → blooms back in over 0.75 s). Measure the black interval on a cold shader compile.

### 5.3 Graceful WebGL Fallback

If WebGL2 context creation fails (e.g., headless Chrome with `--disable-gpu`, restricted browser, or lost GPU context), `VizEngine` catches the failure cleanly, logs a single non-error `console.info`, renders a minimalist dark 2D canvas fallback pulse, and never throws an uncaught exception (critical so `web/test/browser.mjs` stays green under `--disable-gpu`!).

---

## 6. UI & UX Specification (Desktop + Mobile + `?panel`)

### 6.1 The Top-of-Page Switcher Button

Eli's requirement: *"ui-wise the panel should have a button at the very top to switch to visualizer. it should work on desktop and mobile."*

Every surface gets the button right at the very top:

1. **Desktop Board (`panel/static/board.js`)**:
   - Placed at the very top of `.bd-brand` (the top-left plate of `.bd-top`): a sleek, backlit-style header row holding `SPACEDUB` on the left and a compact **`VIZ`** hardware pill button (`#bdVizOpen`) on the right (styled to match `.bd-back` / `.bd-eng.can` with a subtle phosphor emerald accent border on hover).
   - Keyboard shortcut: **`V`** toggles visualizer mode from anywhere on the board (when not typing in Find/inputs), documented in `HELP` (`?`).
2. **Mobile Board (`.phone .bd-brand`, `order: -2` at the very top of the phone viewport)**:
   - `.phone .bd-brand` is already a compact horizontal header bar (`SPACEDUB` · engine status · output selector).
   - The **`VIZ`** pill sits right beside `SPACEDUB` in that very top row (`min-height: 34px; padding: 6px 11px; flex: none`), keeping the header single-row at 390 px width and leaving the `300 px` phone LCD completely untouched.
3. **Classic `?panel` View (`panel/static/index.html` & `web/app/index.html`)**:
   - `<header>` already contains `<h1>SPACEDUB</h1>`, status pills, and `<span id="bdOpen">BOARD</span>` (added by `board.js`).
   - `viz.js` injects a matching `<button id="vizOpen">VIZ</button>` pill right into `<header>` next to `BOARD` so classic panel users have the exact same top button.
4. **Direct URL / Deep Link**:
   - Opening `/?viz` or `/#viz` (or `/board?viz`) enters visualizer mode automatically once the page boots — ideal for leaving a tablet, TV, or spare monitor running as a dedicated ambient Zion display.

### 6.2 Inside Visualizer Mode (Pure Canvas, Zero Clutter)

Honoring Eli's direction (**purely felt choreography, zero text, zero timeline cues, ultra-clean chrome**):

- **Full-Viewport Edge-to-Edge Layer**: `#vizRoot` (`position: fixed; inset: 0; z-index: 50; background: #030505; touch-action: none;`) covers the entire viewport cleanly, respecting iOS notches (`env(safe-area-inset-top)` on the ghost bar only; the WebGL canvas bleeds edge-to-edge behind the notch and home indicator!).
- **During Viewing**: **100% pure canvas.** Zero overlays, zero track title, zero bar counters, zero meters, zero buttons visible.
- **Ghost Top Bar (Auto-Hiding Chrome)**:
  - Wakes smoothly (`opacity: 0 → 1`, `220ms`) on mouse movement (desktop) or a single tap anywhere on the canvas (mobile).
  - Auto-hides completely (`opacity: 0; pointer-events: none`) after **2.5 seconds** of stillness (or immediately on a second tap on mobile).
  - Contains **only** four ultra-minimal translucent glass pills at the very top:
    1. **`BOARD`** (top-left) — exits visualizer immediately and returns to the Board/Panel (`Esc` or `V` on keyboard).
    2. **World Selector `<select>`** — defaults to **`Auto`** (automatically follows the loaded preset's genre world + signature) or lets you pin any of the 10 visual worlds (`Tape Cathedral`, `Zion Orbital`, `Abyssal Biolume`, `Chromatic Pavilion`, `Ferrofluid Monolith`, `Hyperbolic Mycelium`, `Kinetic Wireframe City`, `Gravity Well`, `Solar Sound System`, `Anechoic Lab`). Saved in `localStorage` (`sd_viz_world`, defaulting to `'auto'`).
    3. **Play / Stop dot** — subtle icon-only toggle (`▶` / `■`) so if you entered `VIZ` while stopped you can start the broadcast without leaving the canvas.
    4. **Fullscreen icon** (`⛶`, hidden on browsers without Fullscreen API such as iOS Safari).
- **Silent Screen Wake Lock**:
  - When visualizer mode opens, quietly calls `navigator.wakeLock?.request('screen')` (wrapped in `try/catch`), re-acquires on `visibilitychange` while open, and releases immediately on exit. Zero UI chrome needed; keeps phones/tablets/monitors awake during long listening sessions.
- **Audio & Board Continuity**:
  - Opening or closing the visualizer **never interrupts audio**, never resets dials, and never drops the WebSocket or AudioWorklet. Leave `SD.resume()` to the existing explicit playback controls.

---

## 7. File Map & Touchpoints

### New Files

```
scripts/fetch-three.sh                      # Fetches pinned three@0.172.0 ES modules
panel/static/vendor/three.module.min.js     # Vendored Three.js (zero CDN, zero bundler)
panel/static/viz.js                         # Bootstraps top VIZ button, overlay, Ghost Bar, VizBridge
panel/static/viz/engine.js                  # WebGL2 lifecycle, adaptive quality governor, world switcher
panel/static/viz/post.js                    # Custom dual-filter Kawase bloom + optical FX composite
panel/static/viz/director.js                # Predictive playhead, warp math, rolling horizon FrameState
panel/static/viz/presets.js                 # 10 worlds registry, 67 preset signatures, dial classifier, Station lerp
panel/static/viz/worlds/01_tape_cathedral.js
panel/static/viz/worlds/02_zion_orbital.js
panel/static/viz/worlds/03_abyssal_biolume.js
panel/static/viz/worlds/04_chromatic_pavilion.js
panel/static/viz/worlds/05_ferrofluid_monolith.js
panel/static/viz/worlds/06_hyperbolic_mycelium.js
panel/static/viz/worlds/07_kinetic_wireframe_city.js
panel/static/viz/worlds/08_gravity_well.js
panel/static/viz/worlds/09_solar_sound_system.js
panel/static/viz/worlds/10_anechoic_lab.js
```

### Minimal Edits to Existing Files

| File | Change |
| --- | --- |
| `engine/seq.scd` + `engine/conductor.scd` | Read-only `ctx[\sendVizScore]` emitting chunked `/sd/viz/start|part|end` OSC on new riddim / script rebuild |
| `panel/server.py` | Reassemble `/sd/viz/*` chunks into `viz_score`, broadcast `viz_epoch`, add `GET /api/viz-score`, serve `viz.js`, `/viz/*`, `/vendor/three.module.min.js` |
| `web/crates/spacedub-core/src/controller.rs` (+ `music/seq.rs`, `music/conductor.rs`) | Pure `viz_score_json` serializer emitting `{t:'viz_score', score}` on riddim/script change + CLI `viz-score` subcommand for parity test |
| `web/app/bridge.js` | Store `st.vizScore`, fire `'viz_score'` event, expose `SD.vizClock()` |
| `panel/static/board.js` | Add top-bar `VIZ` button in `.bd-brand` (desktop + mobile `.phone`), wire `V` hotkey, expose clean open/close hook `window.spacedubViz` |
| `panel/static/index.html` & `web/app/index.html` | Include `<script type="module" src="viz.js"></script>` (after `board.js`); panel page exposes stream `lag` getter `window.spacedubLag` for phone-stream visual sync |
| `web/build-web.sh` | Call `scripts/fetch-three.sh` if needed; copy `viz.js`, `viz/`, and `vendor/three.module.min.js` into `web/dist/` |
| `web/app/sw.js` | Add `viz.js`, `vendor/three.module.min.js`, and all `viz/*.js` + `viz/worlds/*.js` files to `FILES` cache list for offline PWA |
| `web/test/browser.mjs` | Add visualizer UI, lifecycle, world-switch, and zero-underrun smoke checks |

---

## 8. Staged Implementation Plan

Build and verify in five clean, self-contained milestones:

### Milestone 1 — Dual-Engine `viz_score` Telemetry & Parity
- Implement `viz_score` emission in `engine/seq.scd` + `engine/conductor.scd` (chunked OSC) and `panel/server.py` (`/api/viz-score` + `viz_epoch`).
- Implement identical `viz_score` emission in `web/crates/spacedub-core/src/controller.rs` + `web/app/bridge.js` (`SD.vizClock()`).
- Add a fast parity test checking that for a fixed seed + Unix time (on `e1` and `techno`), SuperCollider's `/api/viz-score` and Rust's `spacedub-cli viz-score` agree on `bpm`, `bars`, `root`, `mode`, `blocks`, `keys`, and every gesture's `(t, f, e, bf, fl, v)`.
- Verify `scripts/test.sh` passes with zero audio/fixture drift.

### Milestone 2 — `VizDirector`, Core Three.js Engine, `VizPost`, UI Switcher & Reference World (`Zion Orbital`)
- Add `scripts/fetch-three.sh` and vendor `three.module.min.js`.
- Build `viz/director.js` (warped playhead, rolling horizon forecast curves, lookahead note kinematics, dial DNA, standby breath).
- Build `viz/post.js` (dual-filter Kawase bloom + ACES + drop aberration + tape-brake sag + grain) and `viz/engine.js` (adaptive quality governor, eclipse crossfade, clean teardown, graceful WebGL fallback).
- Build `viz.js` and wire the top `VIZ` button in `board.js` (desktop + mobile) and `?panel` `<header>`, Ghost Bar, Wake Lock, and `?viz` deep link.
- Build **World 02: Zion Orbital** completely as the golden reference proving every future-sight cue (8-bar breakdown pull-back, build dolly-zoom, pre-drop breath stillness, drop detonation, half-drop gravity, tape-brake sag, cloud-freeze suspension, visitor arrivals, wash dissolve, airlock void).

### Milestone 3 — Worlds 01, 03, 04, 05 + Their Preset Signatures
- Implement **01 Tape Cathedral** (14 presets), **03 Abyssal Biolume** (5 presets), **04 Chromatic Pavilion** (9 presets), and **05 Ferrofluid Monolith** (5 presets).
- Verify smooth preset-to-preset palette transitions within a world and clean eclipse transitions across worlds.

### Milestone 4 — Worlds 06–10 + All Remaining Signatures + Station Morphing
- Implement **06 Hyperbolic Mycelium** (2 presets), **07 Kinetic Wireframe City** (7 presets), **08 Gravity Well** (6 presets), **09 Solar Sound System** (2 presets), and **10 The Anechoic Lab** (8 presets).
- Implement `viz/presets.js` dial-to-world classifier for `random` / custom presets and smooth **Station** day↔night interpolation (with airlock-aligned cross-world switching).

### Milestone 5 — Mobile Optimization, Offline PWA & Full Verification
- Wire `web/build-web.sh` and `web/app/sw.js` so every visualizer file works 100% offline from a phone home screen.
- Profile on desktop and emulated mobile (`390×844`, `dpr: 2`); verify adaptive governor drops smoothly under load and GPU memory returns to baseline after exit.
- Extend `web/test/browser.mjs` and verify both engines end-to-end.

---

## 9. Verification & Acceptance Criteria

Every check runs **without playing audio through speakers** (`--disable-audio-output --mute-audio` for browser tests; `SPACEDUB_INSTANCE=dev` for SuperCollider):

1. **Zero Audio & Safety Regression**:
   - `scripts/test.sh` passes completely (all safety limits, parity dumps, passages untouched).
   - Optional extended check when investigating drift — `scripts/post-fixtures.py --dry all` on a fresh dev engine.
2. **Score Parity & Privacy**:
   - `viz_score` parity test confirms SC and Rust emit matching `blocks`, `keys`, `warp`, and `gestures`.
   - Automated check asserts no `viz_score` payload ever contains headline strings or recording filenames.
3. **Browser Engine End-to-End (`web/build-web.sh && node web/test/browser.mjs`)**:
   - Top `VIZ` button is rendered and visible in the top bar on **desktop (`1600×900`)**, **mobile (`390×844`)**, and **`?panel`**.
   - Clicking `VIZ` opens `#vizRoot`, initializes cleanly (or enters graceful fallback under `--disable-gpu`) with **zero console errors** and **zero audio underruns** (`renderCapacity.underrunRatio === 0`).
   - Switching presets (e.g. `e1` → `techno` → `ambient dub` → `jungle dub`) automatically selects the matching genre world (`zion_orbital` → `ferrofluid_monolith` → `abyssal_biolume` → `kinetic_wireframe_city`) and updates signatures cleanly.
   - Manual world override via the Ghost Bar selector works and persists; returning to `Auto` re-locks to the active preset.
   - Pressing `BOARD` or `Esc` closes `#vizRoot`, releases the WebGL context, stops the RAF loop, and leaves the Board completely responsive.
   - Offline reload test confirms `viz.js`, `vendor/three.module.min.js`, and all 10 worlds load from the Service Worker cache with the network down.
4. **SuperCollider Dev Panel Verification**:
   - Start `scripts/dev-engine.sh start` + `SPACEDUB_INSTANCE=dev uv run python panel/server.py`.
   - Confirm `GET http://127.0.0.1:8470/api/viz-score` returns valid JSON matching the playing riddim, updates its `epoch` on `Skip` and an accepted `Build & Drop`, and drives the exact same `viz.js` engine in headless Chrome (`--disable-audio-output --mute-audio`) with zero errors.
   - Confirm Phone-Only stream mode applies the smooth `lag` offset without visual stutter.
5. **Visual Proof (`SHOTS=` Capture)**:
   - Capture desktop (`1920×1080`) and mobile (`390×844`) screenshots of the top bar (`VIZ` button placement) and sample frames across worlds (via software WebGL / SwiftShader if headless) so Eli can inspect layout and composition before turning it on in the room.

---

## 10. Pre-build review

These are design recommendations against the 2027-01-01 checkout. The biggest
risk is a beautifully timed, completely convincing prediction of a hit the
band never plays. Keep the long view for staging the scene. Give the last
fraction of a second to the performance.

### 10.1 Try one shot before freezing the protocol

Before milestone 1, use a small hand-authored fixture, a scrub control in a
test harness and a grey model of Zion. One corridor, one slit of warm light,
one distant landmark. Keep the landmark in frame in portrait and landscape.
See how much of the idea survives with bloom, particles and meters off.

| Moment | What to try | What would make me change it |
| --- | --- | --- |
| Eight bars out | Light disappears from distant side passages first. Keep the camera steady. | Every passage telegraphs the same countdown. At 60 BPM this move lasts 32 seconds. |
| Build | Bring the walls inward while keeping the far doorway the same size. | It reads as a zoom. For a dolly zoom keep distance to the doorway times tan(vertical FOV / 2) constant. |
| Breath | Arrest the nearest moving edge. Let one tiny reflection carry the tail. | The screen looks like playback stalled, or the pause appears when the engine drew no gap. |
| Return | Reveal the space **behind** the doorway. Let the eye find it before the camera moves again. | A brightness jump does all the work. Try a fixed exposure and FOV first. |
| Fakeout | Open a crack, hold the space in reserve, spend the big reveal on the actual return. | The nominal downbeat gets the same payoff as a full drop. |
| No build | Let distance traveled and changes of harmony carry a whole passage. | A quiet track looks like standby, or the director invents a climax. |

Compare the same short **moving** sequence with and without anticipation.
Keep the seed, camera route and return identical. Can you feel something
coming without knowing exactly when? Does the second drop still have
somewhere to go? Screenshots alone cannot answer either question. Give the
main return the widest view. Smaller builds can move only the lighting.
When several cues coincide, let one own the camera, one the architecture,
and leave the rest local to a surface. Try airlock above return, return
above build, build above drift. Never add ten independent FOV impulses.

### 10.2 Establish the audible playhead first (§§2–3)

**A cached score tells us what happens. Its age tells us nothing about
where the listener is.** Open the page 90 seconds into a track and anchoring
to the cached emit time can put the picture 90 seconds behind. Keep a
reusable score separate from a fresh transport sample. Suggested fields
are source session, track instance, revision, playing, track-relative
seconds at the sample, and the source clock reading for that sample.
Record when a revision takes effect. A seed can repeat. A revision can
change without a new track. Compare revisions only within one session.

- **SC.** Sample `wallNow.() - riddimStart` in `engine/seq.scd`. Skip
  changes `offset` and Broadcast clears it. Subtracting the browser's
  Unix time from a track timestamp loses that distinction. Request a
  fresh sample on open, reconnect and transport changes. Pair requests
  and replies by ID, estimate the local midpoint from a low RTT exchange,
  then advance on monotonic time. Include the engine round trip in that
  exchange. A panel timestamp alone cannot see a sequencer jump.
- **WASM.** Pair `seq_now() - riddim_start` with the corresponding engine
  frame and sample rate. See `Controller::logical`, `controller.worker.js`
  and `worklet.js`. Establish the engine frame's origin in AudioContext
  time when processing begins. The context can predate the engine.
  Project to the output frame at display time, using an output timestamp
  where available. Apply a latency estimate only on the fallback path.
  Avoid charging latency twice or treating the worker's scheduling lead
  as elapsed playback. Refresh after resync, suspension and resume.
- **Phone.** The panel's `lag` starts at 6000 ms and can reach 30000 ms.
  It estimates buffering. It cannot identify the MP3 sample reaching the
  listener. Initialize from the best estimate immediately, then smooth
  small corrections. Keep a bounded history covering the delay, including
  score revisions, transport changes, world and palette. If B starts at
  time 100 and lag is 6 s, at 103 we should still see A, at 106 B.
  A page joining at 103 needs history from the panel or a neutral hold
  until B. Delay meters too or omit them. Keep the Stop control live.
  Choose one listening target in Both mode and document it.
- **Discontinuities.** Snap on Skip, Broadcast, new session or a large
  seek. Recompute active cues without firing missed ones. Clamp `dt`
  only for decorative motion. Never integrate the musical clock from
  capped frame deltas. A future start must stay pending, since clamping
  negative time to zero can repeatedly fire the first kick.

**Use the engines' actual warp.** See `warpFor`, `stepAt` and `timeOf`
in [seq.scd](engine/seq.scd) and their [Rust counterparts](web/crates/spacedub-core/src/music/seq.rs).
The slowdown is sampled step by step. Between knots the duration per step
is constant. For knots (a, u) and (b, v), steps and seconds respectively,

```js
const secondsPerStep = (v - u) / (b - a);
const stepF = a + (relSec - u) / secondsPerStep;
const bpmLive = 15 / secondsPerStep;
```

Require increasing steps and seconds. At a knot take the following
interval. Use base duration outside the map as the engines do. Compare
both directions at each knot, just either side, halfway between, and at
the compensated end of the airlock. Include lift and slowdown together.
Keep seconds relative and high precision. Never send Unix seconds as
an OSC float32 or a shader float.

### 10.3 Export decisions the engines already made

| Proposed inference | What the code actually gives us | Suggested contract |
| --- | --- | --- |
| Build Now edits the script | [SC](engine/conductor.scd) keeps `manualBuilds` and [Rust](web/crates/spacedub-core/src/music/conductor.rs) keeps `manual_builds`. A request can be refused near the wash or another manual build. | Publish an accepted build with its resolved start, build start, return, gap and peak end. Update on removal too. A refused press produces no phantom cue. |
| Every peak has the same breath | `build_info` resolves 0, 2, 4 or 8 steps, including small builds and demo defaults. An intro can build too. | Export the effective interval. Test a manual build with all build dials at rest. Avoid calling mutating `build_step` to look into the future. |
| A dial or gesture type identifies the drop | Half-time is chosen per passage. A fakeout can be a ride over several strips. A peak can last 256 steps. | Export separate half-time, cut interval and return cues. Leave the grid running at normal speed. Give each return one impulse regardless of peak duration. |
| Loop patterns predict individual hits | [play_step_in](web/crates/spacedub-core/src/music/seq.rs) applies swing, shuffle, lag, break speed, omissions and beatless passages. Live mutes can still intervene. | Treat patterns as a forecast. If precise accents matter, mirror selected already-scheduled note times and strengths into a small optional queue. Never run the sequencer twice. |
| Airlock carries the next palette | The current score contains no next preset. Station moves at the boundary. | Fade to neutral when the next identity is unknown. Switch on the new track if there is no airlock. Avoid generating tomorrow's schedule just for a tint. |

Start with timing, blocks and resolved structural cues. Defer `pat` until
one shot needs it. The 120 ms slide lead can exceed the delivered lookahead
after transport and display delays. Shorten or omit a late anticipation.
Keep the impact on time. Distinguish scheduled hits from audible energy
after the desk. Test a muted kick and a beatless track before making kick
motion a world-wide rule.

**Interval queries matter.** A breakdown from step 0 to 128 is still
active at 96 although its start falls outside the two-bar history. Query
intervals overlapping the window, including release tails. Use half-open
intervals and guard zero-length ramps. Evaluate impulses by age. Scrubbing
to step 96, joining there and playing through it should produce the same
structural frame. Derive scenery from seed plus stable object index so
a quality change doesn't reshuffle the corridor.

### 10.4 Keep telemetry cheap and recoverable

- Decide what “closed” costs. The proposed always-on serializer, cache
  and PWA precache all have costs. For idle engines, request a snapshot
  on first open, share it among panel viewers and expire interest after
  the last viewer leaves. A short renewable lease handles vanished tabs.
  Keep serialization off the audio callback. Coalesce edits and measure
  worst-case controller time and bytes before promising 4–12 KB.
- Publish only coherent snapshots after the riddim, script and warp agree.
  In-place edits leave already scheduled steps in flight. Keep their
  effective boundary. A warp-only change also needs a revision.
- For OSC, key assemblies by session and revision. Bound part count,
  total bytes, concurrent assemblies and lifetime. Accept reordered and
  duplicate parts, validate before swapping, and retry a missing snapshot
  with backoff. Test panel restart mid-track, engine restart at epoch 1,
  a lost middle part and a late old HTTP response. Keep the last valid
  score only while it matches the playing track. Use `no-store` on live
  responses. Give “no score yet” an explicit response.
- Build from an allowlist of numbers, booleans and known enums. Restrict
  mic and news to type and bounds even in nested data. Never serialize
  arbitrary gesture names, desk snapshots, marks or custom labels.
  Use synthetic canaries in privacy tests and report only field paths.
  The worker splits messages on newlines, so send one compact JSON line.
- Follow [board.js](panel/static/board.js) for meter semantics.
  Element 3 is linear gain. Unity means **zero** reduction. Convert with
  `max(0, -20 * log10(max(gain, epsilon)))`. Resolve strip peaks by
  `6 + index` in `st.strips`, guarding missing indices. Decay stale data.
  Give the director a small explicit adapter on each page. Board-local
  `meterV` is private to its closure.

### 10.5 Make a small phone a first milestone

- Run Zion on the low tier before starting world 01. Cap **total drawing
  pixels** as well as DPR. One 3840×2160 RGBA16F color target alone is
  about 63 MiB before depth and bloom. Try a no-bloom path and fewer
  overlapping transparent shafts first. Test the actual target for
  completeness. Keep lighting and bloom linear, tone map and convert
  to display color once. Measure speedups on hardware.
- A healthy 60 Hz display presents about every 16.7 ms. A fixed
  12 ms promotion rule can strand it on LOW forever. Compare missed
  frames against the chosen cadence, reset samples on visibility changes,
  and probe a higher tier after sustained headroom. Test 30, 60 and
  120 Hz traces. Resize without rebuilding the scene.
- Lazy-import renderer code on open. Guard asynchronous imports and
  wake-lock acquisition with an open generation so a late result after
  close is disposed. Pause when hidden, rebuild on context loss, fully
  dispose on exit. Use a fresh canvas for 2D fallback. Exercise rapid
  open/close, rotation and stale world imports. Check for growing resource
  counts over repeated cycles instead of demanding instant zero VRAM.
- Keep navigation silent. Only explicit playback controls should start
  or resume audio. Suppress underlying Board shortcuts, restore focus
  and scroll on exit, name icon buttons, reveal controls on keyboard
  focus and keep them visible while focused. Test at 320 px with the
  longest world name and a visible output selector. Offer reduced motion
  with a fixed camera and no rolls, flashes or abrupt zooms. Limit the
  combined effect of overlapping cues in the final composite.
- The 67 rows match both genre lists. Keep a set equality and duplicate
  check. `e1` is an alias here. Latch custom classification on load so
  turning a knob cannot repeatedly rebuild worlds. Keep manual pinning
  above Station and Auto. Use actual dial names from [dials.tsv](config/dials.tsv)
  and normalize by kind. `feel_bass` selects a style and `bus_sweep` is in Hz.

### 10.6 What would earn the next nine worlds?

1. **Fast deterministic checks.** Replay the same synthetic transport
   at several frame rates, including a dropped frame across the return.
   Compare cue times and active intervals. For engine parity use the
   same clock, settings and seed, exclude session metadata, compare
   discrete fields exactly and document tolerances for seconds. Include
   one case known to exercise each feature. Two empty warp arrays prove
   little. Keep the full fixture repost outside the routine test budget.
2. **Two browser paths.** Force fallback explicitly in one test. In a
   separate muted WebGL run assert the intended renderer is active,
   shaders link and frames change at chosen times. Measure audio load
   across opening, compiling and switching via the optional update event
   in [browser.mjs](web/test/browser.mjs). Report unavailable metrics as
   unmeasured. Check both modules and lazy worlds offline. Preserve the
   speech asset substitution in [build-web.sh](web/build-web.sh), which
   matches the literal end of the service worker file list.
3. **One continuous viewing test.** Include an ordinary groove, a false
   return, a real return, wash and the next track. Try a late join in
   the middle. Record timing error against scheduled events separately
   from uncertainty at the speakers or phone. A muted capture can verify
   the former. Leave perceived sync and long-session comfort to Eli.

---

## 11. The contract as built (the proof of concept, 2027-01-01)

This is what the first build does, and it wins over §2 where they differ.
It follows §10: a reusable score with no wall-clock time in it, a separate
transport sample, resolved builds, an allowlist, and nothing serialized
while no visualizer is open.

### 11.1 Two messages

**The clock (`viz_clock`)**, small and always on, about twice a second and
at once on Start, Stop, Skip, Broadcast and a new riddim:

```jsonc
{ "t": "viz_clock",
  "s": 912873,      // session: a random positive 31-bit integer drawn when the engine boots
  "rev": 7,         // the score's revision within this session, from 1; see 11.3
  "playing": 1,     // the band is running
  "rel": 93.412,    // seconds into the riddim (the sequencer's now minus the riddim's start),
                    // as HEARD at the engine's output when the message was made: any
                    // scheduling lead the engine gives its notes is taken off. May be negative.
  "frame": 4482048  // browser engine only: the engine frame `rel` is true at
}
```

**The score (`viz_score`)**, made only when asked for (`viz_get`):

```jsonc
{ "v": 1, "s": 912873, "rev": 7,
  "seed": 1847293104, "bpm": 124.0, "bars": 160, "airlock": 4,
  "root": 40, "mode": "phrygian", "skeleton": "steppers", "swing": 0.08, "hand": false,
  "chords": [[0,3,7,10],[5,8,12,15]], "chord_bars": [0,0,0,1],
  "keys": [[1536, 5]],            // [step, semitones from the riddim's own key from that step on]
  "warp": [[0,0.0],[640,78.1]],   // the engine's own map, [step, seconds]; [] when there is none.
                                  // Outside it, and with [], a step is 15/bpm seconds.
  "blocks": [[0,8,0,0,0.72,16]],  // [startBar, lenBars, chapter, bassPhrase, dyn, offMask]
                                  // offMask: 1 bass, 2 kick, 4 snare, 8 hat, 16 stab, 32 skank, 64 organ
  "pat": {                        // a forecast, not a promise (§10.3): the riddim's loops
    "bass": [ [ [[0,0,3,0.9,0]] ] ],   // every bass phrase (blocks index it): bars of [step, semi, dur, vel, slide]
    "kick": [[[0,1.0]]], "snare": [[[4,0.85,0.5]]], "hat": [[[2,0.6,0.2]]],
    "stab": [[[0,0.8,2]]], "skank": [[[2,0.7,1]]], "organ": [[[1,0.5,1]]]
  },
  "drums": {                      // the kick, the snare and the hats AS PLAYED (below)
    "at": [0,0,0,1],              // for every bar of the riddim, its place in `bars`
    "bars": [                     // the bars that differ, in the order they first come:
      [ [[0,1.0]],                //   the kick: [step, level]
        [[4,0.85,0.5]],           //   the snare: [step, level, tone]
        [[2,0.6,0.2]] ] ]         //   the hats: [step, level, length in seconds]
  },
  "builds": [                     // every target the conductor resolved, scripted or asked for by hand
    { "f": 512, "bf": 576, "to": 640, "pe": 896,   // breakdown from, build from, the return, the peak's end
      "gap": 4,                   // the breath: 0, 2, 4 or 8 steps before `to`, as the engine plays it
      "fl": 1, "main": true, "small": false, "manual": false, "intro": false,
      "half": false,              // the peak is one that drew half-time
      "fake": 0 }                 // steps the band stays out AFTER `to` (a fakeout); the real return is to+fake
  ],
  "gestures": [                   // the script, sorted by f, then e, then t, then v
    { "t": "throw", "f": 180, "e": 184, "v": "snare" },
    { "t": "breakdown", "f": 512, "e": 640, "bf": 576, "fl": 1 },
    { "t": "brake", "f": 624, "e": 640, "d": 2.4 }
  ]
}
```

(Since the mix between tracks, 2027-01-01, a script may have a `mixout`
over its last bars and a `mixin` over its first: the next track coming
in under this one, and this one over the last. Both engines write them
as any other gesture, with `v` where one voice has the tease. The
director reads them since 2027-01-02: `future.mixOut` (how far through
the way out), `future.mixIn` (how much of the way in is to come),
`future.tease` and `future.teaseVoice` (the last four bars of a way
out that has a voice, by the engines' `tease_from`). The kind of mix
is not in the score. A track that is mixed out of has no wash and no
airlock, and the Desk draws it so.)

(The meters, on the panel: after the six numbers and the strips'
levels, eight bands of the whole sound from 90 Hz to 9 kHz
(`engine/main.scd`, `sdBands`: a synth that only listens to the
limiter's output). The director reads them where there is no analyser
(`audio.b8`, `audio.b8Live`). The browser version's meters have no
bands: its page has an analyser, which gives the same eight sixty
times a second.)

Gestures carry `t` (the type's name), `f`, `e`, and only these others:
`v` a strip's or a visitor's name out of the engine's own fixed list (one
voice only; a gesture with several has none); `bf` and `fl` on a
breakdown; `d` the bend of a brake and the depth of a recede; `m` the
mode of a flip or a hold as an integer; `k` 1 on a ride that is a
fakeout; `n` the number of voices a mute takes. `set` gestures are left
out. **`mic` and `news` have `t`, `f`, `e` and nothing else.** No name,
label, text, path or dial value goes in: the serializer writes from this
list, never from a gesture's fields at large. Numbers are rounded to
three places (seconds in `warp` to six).

**`drums` is the drums as played, and `pat`'s kick, snare and hat are the
drums as written** (2027-01-02; Eli, of the ring the kick draws:
"sometimes when the kick stops i still see the ring and vice versa").
The sequencer does not play the written drums as they are written, and a
page that shows a drum reads `drums`: a step may be a half (a break at
double time) or a third. It is the sequencer's own arithmetic on the
dials as they stand, read and never played (`drums_at` in `seq.rs`,
`drumsAt` in `engine/seq.scd`), and it carries:

- **the kick of this third of the track** (`x_kick_ver`);
- **the break in place of the written drums** (`x_break` and its dials:
  the table, double time, the chop, the squash, the switch-up's next
  table, how the builds cut it, the second set's clap on the snare's
  line, and the boom bap's kick on the bass's notes);
- **no drums in a beatless line** (`x_beatless`) **or in the airlock**;
- **the hits a half-time peak keeps** (`x_half_drop`), and the break's
  change of pace in one.

What it does not carry is said elsewhere in the score, as before: a
drum the plan has out of a block (`blocks`, the mask), a build's cut,
its roll and the breath before the return (`builds`), the conductor's
mutes (`gestures`). And these are in neither, being small or another
voice's: the ghost notes, the pocket's pickup and breath, the rolls
into the echo, the driving hats and the hats of a triplet bar, an 808
that has a kick's place, the break's swing, its toms and its crash, the
boom bap's kick under a bass on the echo's rhythm. A page that is given
no `drums`, or one without a place for every bar, reads `pat`.

`web/crates/spacedub-core/tests/suite/viz.rs` holds the score's kicks to
the kicks the sequencer sends, bar by bar over eight whole tracks;
`scripts/check-viz-score.py` holds the two engines' `drums` to each
other; `web/test/viz-time.mjs` holds the director to reading them.

### 11.2 How it travels

- **Browser engine.** The page sends the command `viz_get`; the
  controller answers `{"t":"viz_score","score":{...}}` on one line. The
  clock goes out with the other messages. `SD.on('viz_clock')`,
  `SD.on('viz_score')`, `SD.vizGet()`, and `SD.vizNow()`, which answers
  `{rel, playing, rev, s}` for what is at the output now (the engine
  frame mapped to the AudioContext's output time), or null.
- **SuperCollider.** The engine sends `/sd/viz/clock s rev playing rel`
  to the panel. The panel passes it on the socket as `viz_clock`. On
  `GET /api/viz-score` the panel answers its copy where the copy's
  `s` and `rev` are the clock's, and otherwise asks the engine
  (`/sd/viz/get`), which sends `/sd/viz/start s rev parts`,
  `/sd/viz/part s rev index text` (3000 bytes a part at most) and
  `/sd/viz/end s rev`. The answer is `{"score": {...}}` or
  `{"score": null}`, `no-store`.
- `spacedub-cli viz-score` prints the browser engine's score for a
  preset and a moment, for comparing the two.

### 11.3 When the revision goes up

Whenever what a score would say has changed: another riddim or another
start of one, a riddim written again, the conductor's script made again,
a build asked for by hand taken or forgotten, the warp made again, or a
dial moved that a build, a key or the drums as played are read from. The
engine keeps a cheap key of those and compares it where it reports the
band. Making the score is not part of that.

## 12. Art direction and time, as revised (2027-01-01)

Section 4 asks for hairlines, wire and jagged arcs. Eli's word since, on
his own screens, is against them and also against too much softness, and
[`CRITIQUE.md`](CRITIQUE.md) says how to have both. Where this section and
section 4 or 5 differ, this one wins. Section 11 (the score and the clock)
is untouched.

### 12.1 Three decisions, made apart

- **How hard an edge is.** No thin lines and no hard angles. A form ends
  in a ramp: a fold is a bell, an outline fades before it ends.
- **How much detail there is.** A soft form may have fine things in it.
  Detail is drawn at the pixels of the screen, from the surface's own
  continuous coordinates, and what is too small to resolve fades into its
  average (mip levels, never a pattern left to crawl). Screen grain is
  not detail.
- **How sharp it is in motion.** What an attack does is a function of its
  age, worked out every frame of the display. Nothing that carries the
  rhythm waits for a buffer's next step.

What the lines and wire of section 4 did (depth to measure speed against,
a moment made exact, a world's identity) is kept by other means: a near
layer, a shape per voice, a silhouette per preset.

### 12.2 Three kinds of time

1. **Attacks use heard time.** The director lists the onsets of the last
   seconds (`fs.events`) with the second each is heard at. A picture
   reads an attack by its age; what it lays down is the integral of its
   tail over the frame. A seek replays nothing. Mutes and a strip gone
   quiet are in the strength.
2. **Motion uses elapsed time.** A kept buffer is stepped at a fixed rate
   with at most three steps a frame, and the view is carried forward by
   the part of a step left over. Anything that drifts or fades from frame
   to frame does so by the time that passed.
3. **Structure uses the score's position.** The return, its size and the
   seconds since it come from the plan and the engine's map of time,
   whether or not a frame was drawn on the way.

### 12.3 Each voice a verb

A world gives each voice one action that shows at once, without colour,
and says what is left afterwards. The first world built this way is the
tide (`08c_gravity_tide.js`; the table is at its top). No whole-picture
pump on a kick.

### 12.4 Kept as it was

The glitch catch's cut (rows of the picture jumping sideways) stays: Eli,
2027-01-01, "this actually looked great".

## 13. Frame rate first, and Flow (2027-01-01, night)

Eli: "we could make everything else simpler but we absolutely can't
sacrifice 60fps". Where this section and an earlier one differ, this one
wins. What to build toward is
[`VISUALIZER_CREATIVE_DIRECTION.md`](VISUALIZER_CREATIVE_DIRECTION.md).

### 13.1 The rule

- A world's cost does not go by what is on the screen: no ray is stepped
  until it hits, no outline is searched for.
- A `direct` world is drawn into a part of its buffer. The engine changes
  the part (never the buffer) when the GPU's clock or late frames say so:
  down at once, up slowly, to half of each side before a tier is dropped.
- A display that asks for more than sixty and cannot be kept is drawn
  every second frame.
- Nothing is made, resized or compiled on a return.

### 13.2 Flow

One field and nine scenes (`viz/worlds/11_flow.js`,
`viz/worlds/flow_scenes.js`), and every preset's world (Auto).

- **The field**: strata of five tones in OKLab, from one of sixteen
  moods. The genre leans the choice (three in four), the track's seed
  makes it, SHIFT deals another.
- **A scene** is a `warp` of the field and a `form` laid on it, both
  nothing at `form` 0, so every scene is the same picture there and one
  is changed for another with no cut and no frame on which two are
  drawn. Its shader is compiled before it is wanted, off the frame.
- **The scenes**: Orbital Lens (the Gravity Well), Horizon Mirage (and
  the Chromatic Pavilion's sun, water and columns), Caustic Canopy,
  Fluid Bloom, Aurora Veils, Refractive Glass, the nave (the Tape
  Cathedral), the doorway (Zion Orbital), the Ferrofluid.
- **The journey**: `form` follows the music (a build gathers, the return
  throws open, breakdown and wash let go); another scene is dealt at a
  breakdown, a wash, a new track or a phrase dealt as field, never on
  the phrase a return opened. The genre's scenes are three times as
  likely. PIN holds.
- **The near fold**: a foreground swell the kick runs along, the bass
  lifts and the snare parts, for the scenes that have one.
- Each voice's verb is in the files' first lines. Every pose is followed
  by the time that passed; every attack is read by its age. Whatever
  differs between scenes is scaled by `form`.

## 14. The Optical Desk (2027-01-01, night)

A second way to make the picture, beside Flow and chosen by no preset:
[`VISUALIZER_OPTICAL_DESK_SPEC.md`](VISUALIZER_OPTICAL_DESK_SPEC.md) is
its brief, `viz/worlds/12_optical_desk.js` the build, and `STATE.md`
says where the build departs from the brief. Section 13.1's rule holds.

- **A plate for each track**, painted once from the score in two draws
  (colour, and a field of current, nearness and seam), and again only
  when the track itself changes (`seed`, `root`, `mode`, `skeleton`, the
  number of chords), never for a revision.
- **A wet return** (canvas.js, sixty steps a second) for what has time
  in it: blooms, repeats, visitors' ink.
- **A desk**: one transformation for each channel and bus, scaled by
  its strip where there are meters.
- The engine hands a world the score (`getScore` in `init`), and a CHORD
  event says its instrument (`sub`: 0 stab, 1 skank, 2 organ).

## 15. One world (2027-01-02)

The Optical Desk is every preset's world and the only one. What went:

- **The worlds**: Tape Cathedral, Zion Orbital, Chromatic Pavilion,
  Ferrofluid Monolith, the three Gravity Wells (solid, painted, the
  tide), Flow and its nine scenes, and the harness's test card
  (`viz/worlds/00` to `11`, `flow_scenes.js`). The six that were never
  built (03, 06, 07, 09, 10) have no entry to stand in for them any more.
- **What only they used.** In `engine.js`: the scene of solid things and
  its camera, the multisampled target, the pixels a world of solid
  things was drawn at, the past a canvas without a rate was rolled
  through, the looks taking turns by themselves, and everything that
  asked whether a world was `painted`, `direct` or `steady` (the Desk is
  all three, and the engine says so by having one path). In `post.js`:
  the scene's pass, the fourth soft copy and the rule against steepness
  that was read off it (the Desk's softness is in its own shapes, and
  the `soft` dial is its own). In `canvas.js`: several views over one
  canvas, and a canvas that goes round.
- **Kept from Flow**: its sixteen moods and the moods each genre leans
  to (`viz/moods.js`), which the Desk's plates are painted in.
- **A preset's signature** (`viz/presets.js`) still names the world it
  had, and that name is its genre now: it leans the plate's moods and
  nothing else. `classify` gives a genre to a preset in no list.
- **The page** (`viz.js`) asks for the Desk whatever the preset.
- **The bar has what is needed and no more** (the same day; it
  replaces what section 6.2 lists): BOARD (the way back), SHIFT (another
  mood and another painting), LAB (the tuning drawer), play, and full
  screen where the browser has it. Gone from it: the world selector and
  the look selector, the sparkles, the three dials (soft, motion,
  detail) and PIN. The three dials rest where Eli had them, soft at 0
  and motion and detail at 1.3 of 1.5, and a browser that moved them
  while they were on the bar keeps what it had (`sd_viz_soft2`,
  `sd_viz_motion`, `sd_viz_detail`). No look is laid on, nothing floats
  over the picture and the composition is not pinned; the dev page
  (`viz/dev.html`) can still ask for each (`look=`, `spark=`, `pin=1`,
  `soft=`, `motion=`, `detail=`). A frame's milliseconds are on the bar
  with `/?vizstats`.
- **The way in is easy to find** (the same day; it replaces what
  section 6.1 says of the button): on the board, a bar of the picture's
  own colours under the name, VISUALIZER, the one thing there that is
  not the board's grey; on a phone and on the classic page, a pill of
  the same colours, VIZ. V opens and shuts it, and `/?viz` opens it
  with the page. The page does not open on it by itself: the machine
  is still what a visitor meets first.
- **The tests**: `web/test/viz-harness.mjs` is the Desk's section and no
  other (`ONLY=desk` is gone); `web/test/viz.mjs` holds the real page to
  the one world.

### On a phone the picture is the home page (2027-01-02, his word)

"The mobile view should open first page load on visualizer. not board.
the lab and shift button should never show in mobile." In `viz.js`, for
both pages; a phone's view is the board's own rule (a window under 900
wide, or upright).

- **The page opens on the visualizer** there, at every load. BOARD in
  its bar is the way to everything else, and VIZ on the board the way
  back. `/board` still opens on the board. A wide window opens as it did.
- **No SHIFT, no LAB and no drawer** in a phone's view, also where the
  window is turned or narrowed while the layer is up (`#vizRoot.phone`),
  and `/?vizlab` opens nothing there.
- **The first visit asks for a sound**, in the browser version only
  (on the panel a choice would start the house's speakers): the ten
  genres of the preset list, and no presets. A genre chosen turns the
  station on between two of its presets drawn by chance, with a turn
  every twenty minutes (`station`, period 1200), and presses the page's
  Start from that same touch. It is asked once for a browser
  (`sd_first_genre` in its storage); after that the presets and the
  station are the board's. The question stays up until it is answered:
  there is no way past it but a genre.
- `web/test/viz.mjs` holds all of it in a real browser with no sound.
