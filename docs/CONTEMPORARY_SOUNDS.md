# Contemporary Space Dub — Research & Builder Spec

Written 2026-12-27. Research survey of contemporary experimental dub and
"space dub" production techniques, paired with a builder-ready specification
for widening and deepening `spacedub` (both SuperCollider and Rust/WASM)
without cluttering the default sound, the phone UI, or the CPU budget.

**Built the same day**, all three batches and the five presets, in both
engines. What each control does as built, what was measured, and where the
build left this plan and why, is in [`spec.md`](../spec.md), section 6,
"Contemporary dub: the fourth batch". This file is the plan as it was
written, unchanged below.

**Core principle (Eli, 2026-12-27):** Every new capability rests at `0`
(off, zero CPU, bit-exact identical to today's music). **Presets** are the
selector: `e1` and the classic presets stay clean and focused, while new
contemporary presets selectively turn on 2–4 of these tools at a time to
inhabit distinct modern dub worlds.

---

## 1. Contemporary Space Dub Reference Map

What today's experimental dub and bass producers actually do in the studio,
what `spacedub` already covers, and the high-leverage techniques it does
not yet have.

| Lineage / Artists | Signature Sound & Technique | Already in `spacedub` | Missing (Spec Item) |
| --- | --- | --- | --- |
| **Basic Channel, Rhythm & Sound, Deepchord / Echospace, Yagya** | Short percussive **FM/glassy chords** with noise breath triggering massive **reverb→delay→reverb** washes; **minor-9th / sus** voicings; **sidechain-ducked reverb/delay fog**; minuscule **frequency shifting** inside the echo loop for infinite barber-pole drift. | Detuned saw & Rhodes stabs, echo + spring + chamber, `x_voicing`, `x_fx_colour`. | **A1** Echo frequency shifter, **A3** Space ducking, **B1** FM/glass + noise-breath chords, **C2** m9/sus extensions. |
| **King Midas Sound, The Bug, Ghost Dubs, Andy Stott** | **"Tunnel sound"** (dark resonant comb cavities wrapping voices/chords); **wavefolded/asymmetric mid-bass snarl** over clean sub; **console-redline preamp saturation** before FX; **breathing noise/room air** pumped by the kick; **bowed-metal dread drones** in silence. | 2-layer bass (`bass` + `growl`), `bus_drive`, `x_recede`, `x_sigh`, `room` tone. | **A2** Tunnel comb resonator, **A3** Space ducking (includes `room`), **B3** Wavefold bass snarl & console preamp grit, **B4** Bowed-metal drone visitor. |
| **Pole (Stefan Betke), Vladislav Delay, Monolake (Robert Henke)** | **Broken-filter rhythmic clicks & resonant filter-ping pops** placed *in the groove* (never static background hiss); **granular delay clouds** smearing transients into living pads; **frozen grain buffers** suspended over drops. | `room_crackle` (off—heard as a fault when continuous), `x_drift`, `x_phaser`. | **A4** Micro-granular cloud + **freeze** gesture, **B2** Rhythmic filter-ping & micro-percussion. |
| **Porter Ricks (*Biokinetics*), Biosphere, Huerco S** | **Aquatic/underwater resonant chambers**, pitch-smeared granular mist, cavernous pressure contrasts between razor-dry hits and blurred oceanic horizons. | Dark `chamber`, `x_brake`, `x_recede`, `x_versions`. | **A2** Tunnel comb, **A4** Granular cloud, **B4** Bowed-metal/harmonic drone. |
| **Shackleton, Mala (Digital Mystikz), Pinch** | **Polyrhythmic micro-percussion** (wood blocks, dry bells on 5/7-step cycles against 4/4); **flat-2nd / dark modal passing bass notes** even on one-chord grooves; **sub-step ghost rolls**. | `x_perc` (hand drums), `x_poly`, `x_phrygian` (currently silent on 1-chord riddims), `x_ghosts`. | **B2** Polymetric micro-percussion, **C1** 32nd-note dub stutters, **C2** Passing b2 bass notes. |
| **Adrian Sherwood (On-U Sound), African Head Charge, Demdike Stare, Seekersinternational** | **Live aux-feedback matrix** ("catch, grab, and hold" cross-sending echo↔spring↔chamber on the edge of self-oscillation, then snapping dry on the downbeat); **stutter rolls**; **cassette/console overload**; hauntological reversed fragments. | `echo.runaway`, `x_reverse`, `x_varispeed`, `x_brake`, `x_causal`. | **C3** Aux-feedback "catch & hold" gesture, **C1** Dub stutters, **B3** Console overload. |

---

## 2. Architectural Guardrails for the Builder Agent

Every item in this spec must obey all seven constraints:

1. **Dual-engine parity is mandatory.** Every feature is implemented in
   **both** SuperCollider (`engine/*.scd`) and Rust/WASM
   (`web/crates/spacedub-core/src/`). Add every new parameter to
   `web/crates/spacedub-core/src/params.rs` in the exact order SuperCollider
   adds it, and add any new engine control IDs to `events.rs`.
2. **Zero-at-default invariant.** At its default (`0`), every new control
   must produce **zero** change in notes, gestures, or audio. All 11
   existing parity fixtures (`cd web && cargo test --release`) and `e1.yaml`
   must continue to pass **unchanged** without touching a single fixture
   line. New generative choices must use their own dedicated PRNG salt
   (`seedMix.(seed, <fresh_prime>)`), drawing a fixed number of values
   regardless of the dial position (per `NEXT_STEPS.md`, "How to add a
   control").
3. **Subwoofer protection is sacred.**
   - Never touch `config/safety.yaml`, `safety.rs`, the 35 Hz 6th-order
     subsonic filter, the 100 Hz mono split, the −9 dBFS sub RMS ceiling,
     or the −1 dBFS peak limiter.
   - Every new effect (frequency shifter, tunnel comb, granular cloud),
     visitor (`drone`), and micro-percussion voice must be high-passed at
     **≥ 140–180 Hz** (`sdGrowl` wavefolding stays above its existing 95 Hz
     HPF).
   - Every feedback path (tunnel comb, granular feedback, aux-catch) must
     have hard-capped gain (`< 0.82` for resonators, `.tanh` soft-clipped
     inputs for matrix loops) and a `LeakDC(0.999)` blocker.
   - New presets must **never** raise `bass_shelf_db`, `bus_makeup`,
     `bass.fader`, `glue_makeup`, or `band_trim` above `e1`'s values.
   - Extend `scripts/check-safety.py` and `web/crates/spacedub-core/tests/safety.rs`
     to drive every new effect at `1.0` alongside the desk-driven-hard case.
4. **CPU budget & idle bypass.**
   - `scsynth` currently idles near 30% of one core; browser AudioWorklet
     uses ~8.6% of the audio thread.
   - In Rust/WASM, every new DSP module must **short-circuit / sleep** when
     its mix dial is `<= 1e-4` (matching `Strip::process`'s `ph_on` and
     `Spring::process`'s `quiet` pattern).
   - In SuperCollider, avoid putting heavy always-on UGens on all 24 strips:
     place new effects once on the **shared FX returns** (`sdEcho`,
     `sdChamber`, `sdDeskOut`, or a single `sdCloud` synth), NOT 24× per
     strip. Only `x_space_duck` touches strips, and it reuses the `t_duck`
     envelope already compiled into `sdStrip` (0% extra CPU!).
   - Target after all 3 batches: browser AudioWorklet `< 12%` average load
     in `node web/test/smoke.mjs 30` (and `< 15%` with all contemporary
     effects active), `scsynth` `< 36%` idle.
5. **No continuous crackle/hiss.** Remember Eli heard continuous static as
   a hardware fault (`STATE.md`). Any Pole/Vladislav Delay crackle or click
   feature (`x_micro`) must be **rhythmically placed on musical steps**,
   resonantly filtered, and silent when the band stops.
6. **Phone UI hygiene.** Both `panel/static/index.html` and
   `web/app/index.html` get a new section at the bottom of the **Lab** tab:
   **Contemporary dub**, wrapped in collapsible `<details>` groups
   (*Space & Echo*, *Timbre & Grit*, *Micro-rhythm & Form*) closed by
   default so the Lab tab doesn't become an endless wall of sliders on an
   iPhone.
7. **Measure without ears.** For every control built, verify via
   `spacedub-cli` (and/or the private dev SC engine) with:
   - `/sd/dev/dump` diff at default (`0` lines changed) vs. dial up
     (concrete gesture/note counts).
   - 45 s offline render spectral & stereo-width comparison (5-band + `<25 Hz`
     + L−R side energy) at `0` vs. `0.7` vs. `1.0`.
   - `cargo test --release`, `web/build-web.sh`, `smoke.mjs`, and silent
     `browser.mjs`.

---

## 3. Detailed Feature Specifications

Organized into **three independent, shippable batches** in recommended build
order. Each batch can be implemented, measured, committed, and pushed on its
own.

---

### Batch A — Contemporary Space & Feedback Alchemy (Desk-level, highest ROI)

Zero new band voices; transforms the spatial dimension of every existing
riddim and preset.

#### A1. Frequency Shifter in the Echo Feedback Loop (`echo.shift_hz`)
*Lineage: Echospace / Deepchord, Deadbeat, Rrose, Monolake.*

- **What it does:** Places a single-sideband (SSB) frequency shifter inside
  `sdEcho`'s feedback loop (after `LPF`/`HPF`, before `tanh` drive). Every
  echo repeat shifts by a fixed number of Hertz—producing subtle underwater
  barber-pole chorusing at `±1–4 Hz`, or spiraling metallic/inharmonic
  cascades at `±8–35 Hz`.
- **Parameters** (in `desk.scd` & `params.rs`, right after `echo.head2_ratio`):
  - `echo.shift_hz`: range `-40.0 .. 40.0`, default `0.0`, unit `Hz`, saved.
- **DSP (identical algorithm in SC and Rust so spectra match):**
  - Implement a **12-pole phase-differencing Hilbert transform** (two parallel
    chains of 6 first-order allpass filters with fixed Weaver/Olli Niemitalo
    coefficients; at 48 kHz:
    - Branch I (`a_i`): `[0.6923878, 0.9360654322959, 0.9882295226860, 0.9987488452737]` (4-stage pair) or standard 6+6 bilinear coefficients `[0.4021921162426, 0.8561710882420, 0.9722909545651, 0.9952884791278, 0.9992045403284, 0.9999220263487]` and `[0.6923878, ...]` — use standard 4+4 Niemitalo coefficients for 20 Hz–20 kHz within ±0.7° at 48 kHz:
      - Path A (`y_a`, delayed 1 sample relative to B): `a = [0.6923878, 0.9360654322959, 0.9882295226860, 0.9987488452737]`
      - Path B (`y_b`): `b = [0.4021921162426, 0.8561710882420, 0.9722909545651, 0.9952884791278]`
      - Each section is `y[n] = c * (x[n] - y[n-2]) + x[n-2]` (a 2-sample allpass `SOS`: `b0=c, b1=0, b2=1, a1=0, a2=-c`, where `c = a_k^2`—literally 4 `SOS` per branch!).
    - Quadrature oscillator `(cos(φ), sin(φ))` running at `shift_hz`.
    - Output: `y_shifted = y_a * cos(φ) - y_b * sin(φ)`.
    - **Bypass:** When `|shift_hz| < 0.05`, skip the Hilbert + oscillator
      entirely (`Select.ar` in SC, `if` branch in Rust) so `0.0` is
      bit-identical and zero-CPU in WASM.
  - Note: Also apply the same shift to `d2` (second head) OR leave `d2`
    tapping the shifted loop automatically (since `d2` reads `in + loop * g`,
    it automatically inherits the shifted feedback repeats without running a
    second Hilbert network!).
- **Conductor interaction:** When `x_fx_colour > 0` and `|base['echo.shift_hz']| >= 0.5`,
  slowly modulate `echo.shift_hz` by `±30%` with `noise(seed, 8, bar)`.
- **Measurement:** Feed a 440 Hz tone into `echo` with `echo.fb: 0.7`,
  `echo.shift_hz: 15.0`: FFT must show sideband peaks at `455, 470, 485 Hz`
  (and none at `0.0`).

---

#### A2. Resonant "Tunnel" Comb Filter on Space Returns (`x_tunnel`, `x_tunnel_tune`)
*Lineage: King Midas Sound ("Tunnel Sound"), Porter Ricks, Monolake, Burial.*

- **What it does:** Inserts a stereo pair of damped, resonant feedback comb
  filters across the **chamber** and **echo** returns (post-effect, before
  their return strips' faders), turning flat washes into physical concrete
  tunnels, underwater tubes, or in-key metallic cavities.
- **Parameters** (in `desk.scd` & `params.rs`):
  - `x_tunnel`: range `0.0 .. 1.0`, default `0.0` (wet mix), saved.
  - `x_tunnel_tune`: range `0.0 .. 1.0`, default `0.35`, saved.
    - `0.0 .. 0.5`: fixed physical cavity sizes (`42 ms` dark bunker down to
      `14 ms` tight metallic pipe).
    - `0.5 .. 1.0`: **key-tracked** to the playing riddim's root (at
      `0.5–0.75`: `2 octaves` above root, e.g. `147–220 Hz`; at `0.75–1.0`:
      `3 octaves` above root + fifth on the right channel!).
- **DSP:**
  - Stereo comb pair `(L, R)` with `1.013×` slight detune between L and R
    (or root L / fifth R in high key-tracked mode) for huge stereo tunnel
    width.
  - High-pass input at `160 Hz` (never touches the sub!).
  - Inside comb feedback loop: 1-pole LPF at `1800–3500 Hz` (damping high
    metallic ring into dark concrete) + `LeakDC(0.999)` + soft clip `.tanh`.
  - Feedback gain: `fb = (0.35 + 0.42 * x_tunnel).min(0.77)` — strictly
    bounded below `0.78`, so it rings richly and can NEVER self-oscillate
    uncontrollably.
  - Gain compensation: scale wet output by `sqrt(1 - fb)` so average RMS
    stays within ±2 dB of dry return.
  - **Bypass:** When `x_tunnel <= 1e-4`, completely bypassed (zero CPU in
    WASM).
- **Sequencer hook:** When `setRiddim` runs (in both `seq.scd` and
  `seq.rs`), pass `riddim[\root]`'s base frequency to the tunnel module via
  an internal non-saved engine control (`C_TUNNEL_ROOT_HZ`), so key-tracked
  tunnels automatically retune cleanly on riddim transitions.
- **Measurement:** Pink noise through `chamber` at `x_tunnel: 0` vs `0.8`:
  FFT shows distinct harmonic comb peaks spaced at `root * 4` Hz (or
  `1/delay_s`), `<160 Hz` unchanged within 0.5 dB, overall RMS within ±2 dB.

---

#### A3. Kick-Ducked "Breathing" Space (`x_space_duck`)
*Lineage: Andy Stott, Basic Channel, Rhythm & Sound, Pole, Burial.*

- **What it does:** Routes the kick's existing duck trigger (`ctx[\duck]`)
  to the **`echo`, `spring`, `chamber`, and `room`** return strips as well,
  with its own independent depth (`0` to `9 dB`). Every kick hit carves a
  clean pocket out of massive reverb tails, echo washes, and room air,
  making the whole ambient space breathe dynamically with the groove.
- **Parameters** (in `desk.scd` & `params.rs`, next to `duck_db`):
  - `x_space_duck`: range `0.0 .. 9.0`, default `0.0`, unit `dB`, saved.
- **DSP & Implementation (nearly zero CPU!):**
  - `sdStrip` (`Strip` in Rust) **already has** `t_duck` and `duckAmt` on
    every strip!
  - Note: `sdStrip` currently clamps `duckAmt.clip(0, 0.5)` (up to 6 dB).
    Raise that clamp to `0.68` (≈ 9.9 dB) ONLY when driven by `x_space_duck`
    (or raise `duckAmt.clip(0, 0.68)` globally since `duck_db`'s parameter
    range `0..6 dB` already caps `bass`/`growl` at `0.5`!).
  - When `x_space_duck` changes, set `duckAmt = 1 - (-v).dbamp` on strips
    `[\echo, \spring, \chamber, \room]`.
  - In `ctx[\duck]` (SC `desk.scd`) and `Event::Duck` (Rust `engine.rs`),
    fire `t_duck` on `[\bass, \growl, \echo, \spring, \chamber, \room]`
    (strips whose `duckAmt == 0` are untouched!).
  - **Tiny nuance (already in `seq.scd:401`):** Only trigger on primary
    kick hits (`e[1] >= 0.75`) when `kick.mute < 0.5`, AND trigger whenever
    `duck_db > 0 || x_space_duck > 0`!
- **Measurement:** Constant tone into `chamber` with `x_space_duck: 6.0`
  and kick playing: chamber output dips ~5.5 dB on each kick hit and
  recovers over 200 ms. At `0.0`, zero change.

---

#### A4. Micro-Granular Cloud & Freeze Gesture (`x_cloud`, `x_cloud_pitch`, `x_freeze`)
*Lineage: Vladislav Delay, Monolake (Granulator), Deepchord, Huerco S, Biosphere.*

- **What it does:** A lightweight 4-grain stereo granular delay processor
  sitting in parallel with `chamber` (listening to `chamber`'s send bus so
  **no new strip sends or UI rows** are needed! Anything sent or thrown to
  `chamber`—chords, melodica, sigh, snare, voice—also feeds the cloud when
  `x_cloud > 0`). Its output feeds into `chamber`'s return strip (or mixes
  cleanly post-chamber before `chamber.fader`, so `chamber.fader`, `chamber.hpf`,
  and `x_space_duck` automatically control it!).
  - **Continuous cloud (`x_cloud`):** Sprays overlapping Hann-windowed grains
    (`70–220 ms`) read from a 2.0-second stereo circular buffer, with stereo
    pan scatter, occasional reversed grains, and optional pitch mode
    (`x_cloud_pitch`: `0.0` = unison mist, `0.5` = mixed unison + octave up
    shimmer, `1.0` = octave up + fifth crystalline space cloud; negative/low
    mode could be `0.0..0.33` = half-speed dark octave-down fog HPF'd at
    180 Hz, `0.33..0.67` = unison smear, `0.67..1.0` = octave-up shimmer!).
  - **Conductor `freeze` gesture (`x_freeze`):** On drops (`subout`,
    `bassroom`, `chordsout`) of ≥ 4 bars, at odds `x_freeze * 0.65`, stops
    writing into the 2.0 s cloud buffer for the drop's duration so the 4
    grains keep recycling the last captured chord/snare/sigh as a shimmering,
    hovering drone pad until the band returns!
- **Parameters:**
  - `x_cloud`: range `0.0 .. 1.0`, default `0.0` (level/mix), saved.
  - `x_cloud_pitch`: range `0.0 .. 1.0`, default `0.5` (`0` = dark half-speed
    octave down, `0.5` = unison smear, `1.0` = octave-up shimmer), saved.
  - `x_freeze`: range `0.0 .. 1.0`, default `0.0` (conductor freeze gesture
    odds during drops; needs `x_cloud > 0` to be heard), saved.
  - `cloud_freeze_now`: range `0.0 .. 1.0`, momentary hold/toggle on Lab
    (not saved), so Eli can manually freeze whatever is in the air!
- **DSP:**
  - Buffer: 2.0 s mono (or stereo) ring buffer (96,000 samples @ 48 kHz =
    384 KB—tiny in WASM!).
  - Input HPF at `180 Hz`, soft-clipped `.tanh`.
  - 4 grain slots staggered at quarter-cycle phases (`0.0, 0.25, 0.5, 0.75`),
    each with:
    - Duration `0.08..0.24 s` (seeded/PRNG per grain trigger)
    - Read start offset `0.05..1.6 s` behind write head
    - Playback rate from `x_cloud_pitch`:
      - `< 0.35`: mix of `1.0` and `0.5` (octave down)
      - `0.35 .. 0.65`: `1.0` (with 30% chance `-1.0` reversed!)
      - `> 0.65`: mix of `1.0`, `2.0` (octave up), and `1.5` (fifth)
    - Hann window `0.5 * (1 - cos(2π * phase))` (constant-power sum across 4
      overlapping grains, zero clicks!)
    - Per-grain stereo pan `[-0.85 .. +0.85]`
  - Output HPF `180 Hz` + LPF `5500 Hz` so shimmer never gets piercing and
    octave-down grains never enter the sub.
  - In SC: `GrainBuf.ar(2, trig, dur, buf, rate, pos, 2, pan)` fed by
    `RecordBuf.ar(in, buf, run: 1 - freeze, loop: 1)` — **built-in SC UGens,
    ~15 lines of code!**
  - In Rust: ~90 lines of pure no-alloc struct `Cloud` inside `desk.rs` with
    the exact same 4-grain Hann-windowed ring buffer; returns immediately
    when `x_cloud <= 1e-4`!
- **Conductor (`conductor.scd` & `conductor.rs`):**
  - Dedicated PRNG `rFreeze = rngMake((sSeed * 43.0) + 3011)`.
  - Inside the post-drop loop (alongside `siren` and `brake`), draw 1 number
    per drop; if `z < xFreeze * 0.65` and `long` and `ret` and `d.name` in
    `[\subout, \bassroom, \chordsout]`, emit `(type: \freeze, name: 'cloud freeze', from: d.from, to: d.to)`.
  - In `desired`, set `out['cloud.freeze'] = 1` (non-saved engine control)
    during active `\freeze` gestures.
- **Measurement:** Render a chord stab with `x_cloud: 0.7` at `x_cloud_pitch`
  `= 0.1`, `0.5`, and `0.9`: verify extended stereo tail (`side` RMS up by
  ≥ 4 dB), `<180 Hz` clean, and `1k–8k` boosted at `0.9` vs `0.1`. Verify
  `DUMP gesture freeze` counts at `x_freeze: 0` (0) vs `0.8` (several).

---

### Batch B — Contemporary Synthesis, Grit & Visitors (Voice-level)

Adds the distinctive timbres of Basic Channel, Pole, Shackleton, Ghost Dubs,
and Porter Ricks while keeping every default bit-identical.

#### B1. Metallic FM & Noise-Breath Dub Chords (`x_chord_fm`)
*Lineage: Basic Channel, Rhythm & Sound, Deepchord, Deadbeat, Yagya.*

- **What it does:** Morphs `sdStab` (and lightly `sdSkank`) from classic
  sawtooth/tine chords toward **percussive 2-op FM glass/metallic chords**
  with a short **band-passed white-noise puff** on the attack (the iconic
  Basic Channel *"tshh-klang"* transient meant to explode inside echo +
  chamber).
- **Parameters** (`clock.scd`/`seq.scd` & `params.rs`):
  - `x_chord_fm`: range `0.0 .. 1.0`, default `0.0`, saved.
- **DSP (inside `sdStab` and `band.rs::Stab`):**
  - New synth arg `fm = 0`, `fmRatio = 2.0`.
  - For each of the 4 chord frequencies `f`:
    - Modulator index envelope: `idx = fm * 3.2 * Env.perc(0.001, 0.09, 1, -5)`.
    - Carrier: `SinOsc.ar(f, SinOsc.ar(f * fmRatio) * idx)` (detuned slightly
      L/R by `±0.004`).
    - Snappy amplitude envelope: blends `decay` shorter as `fm` rises so
      high `fm` gives tight percussive triggers for the effects.
  - **Noise breath layer:** `BPF.ar(WhiteNoise.ar, cutoff * 1.4, 0.45) * Env.perc(0.002, 0.055) * 0.28 * fm`.
  - Crossfade: `sig = sig + ((fmChord + breath - sig) * fm * 0.85)`.
  - `seq.scd` / `seq.rs` slowly drifts `fmRatio` between `[2.0, 3.0, 1.414, 2.76]`
    per 16-bar stretch (using `hash(seed, bar / 16, 113)`) so FM chords shift
    smoothly from woody organ-like (`2.0`) to glassy (`3.0`) to metallic
    clang (`1.414`, `2.76`)!
- **Measurement:** Compare `sdStab` alone at `x_chord_fm: 0` vs `1.0`:
  peak level within ±1.5 dB, higher `1k–8k` transient density, shorter decay
  centroid, zero `<150 Hz` bleed.

---

#### B2. Rhythmic Micro-Percussion & Broken-Filter Pings (`x_micro`)
*Lineage: Pole (broken Waldorf 4-Pole), Vladislav Delay, Shackleton, Pinch.*

- **What it does:** Adds a **polymetric micro-percussion layer** (5-step or
  7-step cycle against the 4/4 grid, changing every 16 bars) using two
  ultra-crisp, purely musical synthesized sounds routed to the existing
  `perc` strip (so it gets `perc.fader`, `perc.send_spring`, and
  `perc.send_chamber` for free, zero new strips!):
  1. **Resonant filter-ping click (Pole / Monolake):** A 0.5 ms impulse
     through a high-Q bandpass resonator (`Q ≈ 18`, decay `18–55 ms`) tuned
     to the riddim's minor/Phrygian pentatonic 3–4 octaves above the root
     (`800–4500 Hz`), with gentle asymmetric micro-timing and wide stereo
     pan. Sounds like a rhythmic, musical broken-filter pop—never continuous
     hiss!
  2. **Polymetric wood/metal tap (Shackleton):** A dry, hollow 2-mode
     woodblock / metallic rim tap (`[f, f * 2.71]`, decay `25–60 ms`) placed
     on a 5- or 7-sixteenth Euclidean/sparse cycle that phases against the
     bar line, panned opposite the ping.
- **Parameters** (`seq.scd` & `params.rs`):
  - `x_micro`: range `0.0 .. 1.0`, default `0.0`, saved.
- **DSP:** Add a `mode` arg (`0` = existing hand drum/shaker, `1` = filter-ping
  click, `2` = wood/metal tap) to `sdPerc` (and `band.rs::Perc`). Strictly
  high-passed at `300 Hz` for modes 1 & 2.
- **Sequencer (`playStep` in `seq.scd` & `seq.rs`):**
  - Only fires when `x_micro > 0` and not in airlock and not muted (`perc`
    strip is unmuted unless a drop cuts it—note: let `x_micro` keep playing
    during `chordsout` and `bassroom` for hypnotic Shackleton pockets, and
    mute with `voices` on wash/airlock!).
  - Uses its own deterministic `hash(seed, ...)` with fresh salt `149` so
    existing notes/gestures never move.
  - Period `P` = `5` or `7` steps (chosen per 16-bar section); density
    scales smoothly with `x_micro`.
- **Measurement:** At `x_micro: 0`, zero extra notes. At `x_micro: 0.7`,
  verify hits land strictly above `300 Hz`, peak level stays `12–16 dB`
  below snare, and stereo side energy increases measurably.

---

#### B3. Wavefolder Bass Snarl (`x_fold`) & Console Redline (`x_console`)
*Lineage: Ghost Dubs, The Bug, King Midas Sound, Andy Stott, Seekersinternational.*

- **What it does:** Two complementary saturation flavours that add raw
  physical grit without touching subwoofer headroom:
  1. **`x_fold` (0..1, default 0):** Inside `sdGrowl` (which is **already
     high-passed at 95 Hz** and separate from the clean `sdBass` body!),
     blends gentle sine wavefolding `sin(sig * (1 + fold * 4.5))` before the
     resonant filter. Unlike `tanh`, wavefolding creates shifting hollow,
     nasal, vocal mid-bass overtones that move dynamically as each note's
     amplitude decays—classic Ghost Dubs / Mala / The Bug texture while the
     sub fundamental stays pure!
  2. **`x_console` (0..1, default 0):** Inside `sdDeskOut` (just before
     `bus_drive`), applies an **asymmetric console-preamp stage** (adds
     subtle 2nd-harmonic warmth via `tanh(x + 0.18*c*x^2) - 0.18*c*dc` with
     `LeakDC(0.9995)`) + gentle midrange tilt (`+2.5 dB` bell around `650 Hz`,
     `-2 dB` shelf above `6 kHz` at `1.0`) — gain-compensated so peak & sub
     levels stay identical while the mix turns thick, murky, and cassette-like
     (Andy Stott / Seekersinternational).
- **Parameters:**
  - `x_fold`: `0.0 .. 1.0`, default `0.0`, saved (passed to `sdGrowl`).
  - `x_console`: `0.0 .. 1.0`, default `0.0`, saved (control on `sdDeskOut`).
- **Safety:** `x_fold` is strictly above 95 Hz; `x_console` is gain-matched
  within ±0.5 dB and sits *before* the master bus (subsonic HPF, sub RMS
  ceiling, brickwall limiter).
- **Measurement:** Check `sdGrowl` spectrum at `x_fold: 0` vs `0.8` (richer
  odd+even upper harmonics at 150–1200 Hz, `<95 Hz` unchanged). Check mix
  under `x_console: 1.0` (`<160 Hz` within ±0.5 dB, `400–1k` warmer, `>8k`
  softer).

---

#### B4. New Visitor Voice #14: Bowed-Metal / Glass Drone (`x_drone`)
*Lineage: Porter Ricks, King Midas Sound, Demdike Stare, Burial, Biosphere.*

- **What it does:** A 6th visitor (`drone`, Voice 14) that stays silent
  until a conductor reveal lets it surface during a drop (`subout`,
  `bassroom`, `chordsout`) or in Version 3 for **8 bars**—an eerie, slowly
  swelling horizon of 3 detuned bowed-glass / metallic harmonic oscillators
  + resonant band-passed air, tuned to the riddim's root, fifth, and
  minor-9th (or flat-2nd in Phrygian), fading in over 3 bars and dissolving
  into the chamber and granular cloud.
- **Parameters:**
  - Strip `drone` (Strip #14, after `horn`—remember to update `NSTRIP`,
    `BAND`, `strip_names`, `check-safety.py`!):
    - Defaults: `drone.fader: -14.0`, `drone.hpf: 180.0`, `drone.send_chamber: -6.0`,
      `drone.send_echo: -16.0`, `drone.send_spring: -60.0`.
  - `x_drone`: `0.0 .. 1.0`, default `0.0`, saved (conductor reveal odds).
  - `visit_drone`: `0.0 .. 1.0`, momentary "Drone now" button on Lab (not
    saved).
- **DSP (`sdDrone` in `band.scd` & `band.rs`):**
  - 3 stereo pairs of slowly beating harmonics: `[root*4, root*6, root*4 * ext]`
    where `ext` is `9/8` (minor 9th) or `16/15` (flat-2nd in Phrygian), each
    modulated by slow `LFNoise1(0.15)` (±0.4% bow-pressure pitch drift) +
    subtle `BPF(PinkNoise, f, 0.06)` bow rosin air.
  - Envelope: slow symmetric swell `attack = dur * 0.4`, `sustain = dur * 0.25`,
    `release = dur * 0.35 + 1.2 s`.
  - Strict HPF at `180 Hz`, LPF at `3200 * (1 - 0.45 * deep)`.
  - Target level: ~16–18 dB under dry band (same measurement yardstick as
    `sigh`).
- **Conductor:** Dedicated PRNG `rDrone = rngMake((sSeed * 47.0) + 3313)`
  (weighted toward Version 3 when `x_versions > 0`, and allowed during long
  drops). Never draws from existing PRNGs!
- **Parity note:** Adding strip `drone` adds 1 strip (and 10 strip params)
  to `desk.scd` and `params.rs`. Existing parity dumps (`sc_dump_0..10`) do
  not print strip lists, only `DAY` + `DUMP` lines—so with `x_drone = 0`,
  all 11 parity dumps remain 100% unchanged! Update `browser.mjs` strip
  count assertion (`25 -> 26`) in the same commit.

---

### Batch C — Generative Rhythm, Harmony & Live Desk Matrix (Zero DSP cost)

Pure composition and conductor upgrades—virtually zero CPU, dramatic
musical depth.

#### C1. Sub-Step Dub Stutters & Turnaround Rolls (`x_stutter`)
*Lineage: Seekersinternational, Sully, Mala, Shackleton, King Tubby.*

- **What it does:** Right before a bar-4/8 phrase turnaround or the end of
  a drop, occasionally triggers a **rapid 32nd-note (or dotted-16th) snare,
  rim, or perc stutter roll** (3 to 5 accelerating or decaying hits over the
  last 1–2 beats of the bar), optionally thrown into the echo so the roll
  smears across the downbeat!
- **Parameters** (`seq.scd` & `params.rs`):
  - `x_stutter`: `0.0 .. 1.0`, default `0.0`, saved.
- **Sequencer (`playStep` in `seq.scd` & `seq.rs`):**
  - On bar `bar % 4 == 3`, step `12` or `14` (not in airlock, not muted):
    draw from `hash(seed, bar, 163)`. If `< x_stutter * 0.45`, schedule
    3–4 extra `snare` (rim `tone: 0.15` or snare `tone: 0.8`) sub-hits at
    `td + k * (stepDur * 0.5)` with crescendoing velocity (`0.35 -> 0.85`).
- **Measurement:** At `x_stutter: 0`, zero extra notes. At `0.8`, count
  sub-step hits on turnaround bars and verify peak stays under limiter.

---

#### C2. Extended Dub Chords (`x_ext9`) & Phrygian Passing Bass (`x_b2_bass`)
*Lineage: Basic Channel / Deepchord (m9/sus2 chords), Mala / Ghost Dubs (dark b2 bass).*

- **What it does:**
  1. **`x_ext9` (0..1, default 0):** In `seq.scd` / `seq.rs`, when voicing
     `stab`, `skank`, or `organ`, at odds `x_ext9` per 4-bar stretch,
     substitutes one chord tone with the **9th (`+2` semitones, or `+1` in
     Phrygian)** or **11th (`+5` semitones)**—turning plain minor-7th stabs
     into lush, suspended Basic Channel / Deepchord / Yagya voicings without
     changing the bass or riddim seed!
  2. **`x_b2_bass` (0..1, default 0):** Solves the leftover item in
     `NEXT_STEPS.md` ("Phrygian is silent on one-chord riddims") *safely
     behind a dial*: on Phrygian riddims, at odds `x_b2_bass * 0.5` per
     2-bar phrase, shifts a late pickup note (never beat 1, never below
     `lowest` D1!) onto the **flat second (`root + 1`)** sliding down into
     the root on the next bar! Instant sinister Mala / Ghost Dubs / Scientist
     gravity even on a single-chord riddim.
- **Parameters:**
  - `x_ext9`: `0.0 .. 1.0`, default `0.0`, saved.
  - `x_b2_bass`: `0.0 .. 1.0`, default `0.0`, saved.
- **Parity note:** Both operate purely inside `playStep` (in `seq.scd` and
  `seq.rs`) using dedicated `hash()` salts (`173` and `179`), so `riddim.scd`
  and all 11 parity dumps are 100% untouched at `0`.

---

#### C3. Live Aux-Feedback "Catch & Hold" Gesture (`x_aux_catch`)
*Lineage: Adrian Sherwood (On-U Sound), King Midas Sound, Ghost Dubs.*

- **What it does:** A rare, dramatic conductor gesture that simulates a dub
  engineer grabbing the aux-feedback matrix on an analog console: over the
  last 2–4 bars before a drop return (or mid-version peak), ramps
  `spring.send_echo` up to `-10 dB` AND `echo.send_spring` up to `-14 dB`
  while nudging `echo.fb` to `0.88` (and gently nudging `echo.shift_hz` by
  `+6 Hz` if `echo.shift_hz == 0`), building a roaring, shimmering,
  self-sustaining metallic wash that **snaps dead clean** on the exact
  downbeat when the band returns!
- **Parameters** (`conductor.scd` & `params.rs`):
  - `x_aux_catch`: `0.0 .. 1.0`, default `0.0`, saved.
- **Conductor (`conductor.scd` & `conductor.rs`):**
  - Dedicated PRNG `rCatch = rngMake((sSeed * 53.0) + 3617)`, cooldown
    32 bars, mutually exclusive with `runaway`/`brake` on the same bar.
  - Emits `(type: \auxcatch, name: 'aux catch', from: ..., to: ...)`.
  - In `desired`, borrows `spring.send_echo` (via `lend`) and ramps it +
    `echo.send_spring` + `echo.fb` along `x.squared`, returning cleanly on
    `to`.
- **Safety:** Both `sdEcho` and `sdSpring` soft-clip their inputs with
  `.tanh` and sit before the safety bus. Verify in `safety.rs` and
  `check-safety.py` with `x_aux_catch: 1.0` that peaks stay strictly
  `<= -1.0 dBFS` and decay cleanly to silence on Stop.

---

## 4. Curated Preset Matrix — Using Presets for Selectivity

Once Batches A–C are built, **do not turn these on in `e1` or `plain`**.
Instead, ship **five new contemporary presets** (bringing the library to 20
presets, each cleanly focused on 2–4 new tools so Eli can audition each
aesthetic with one tap and flip with A/B):

| New Preset | Inspiration | New Dials Turned On | Kept Off / Clean |
| --- | --- | --- | --- |
| **`berlin chord`** | Basic Channel, Rhythm & Sound, Deepchord | `x_chord_fm: 0.72`, `x_ext9: 0.85`, `x_space_duck: 5.5`, `echo.shift_hz: 3.0`, `x_cloud: 0.35`, `x_cloud_pitch: 0.65`, `feel_slow: 0.48`, `feel_sparse: 0.55`, `feel_static: 0.75` | No melodica/horn/siren/hand drums, no fold/console grit, no stutters. Pure Berlin hypnotic chord space. |
| **`tunnel dread`** | King Midas Sound, Ghost Dubs, The Bug | `x_tunnel: 0.72`, `x_tunnel_tune: 0.65` (key-tracked), `x_fold: 0.65`, `x_console: 0.65`, `x_drone: 0.75`, `x_space_duck: 6.5`, `x_b2_bass: 0.7`, `x_phrygian: 0.85`, `x_aux_catch: 0.45`, `feel_slow: 0.72`, `feel_deep: 0.88` | No bright FM chords, no melodica/horn, no shimmer pitch cloud. Heavy dark claustrophobic architecture. |
| **`broken pole`** | Pole, Vladislav Delay, Monolake | `x_micro: 0.82`, `x_cloud: 0.68`, `x_cloud_pitch: 0.5` (unison + reverse smear), `x_freeze: 0.8`, `echo.shift_hz: -7.5`, `x_space_duck: 5.0`, `x_poly: 0.65`, `feel_sparse: 0.68`, `feel_crunch: 0.3` | No siren, no horn, no heavy console overdrive. Microscopic, crisp, fractured dub techno. |
| **`biokinetics`** | Porter Ricks, Biosphere, Huerco S | `x_tunnel: 0.6`, `x_tunnel_tune: 0.2` (deep aquatic cavity), `x_cloud: 0.75`, `x_cloud_pitch: 0.18` (dark half-speed fog), `x_freeze: 0.7`, `x_drone: 0.85`, `x_chord_fm: 0.45`, `x_ext9: 0.65`, `x_space_duck: 4.5`, `feel_slow: 0.78`, `chamber.time: 14.0` | No stutters, no sirens, no fast steppers. Vast underwater pressure dub. |
| **`on-u live`** | Adrian Sherwood, African Head Charge, Seekersinternational | `x_aux_catch: 0.75`, `x_stutter: 0.72`, `x_console: 0.75`, `x_micro: 0.55`, `echo.shift_hz: 16.0`, `x_fold: 0.45`, `x_perc: 0.8`, `x_siren: 0.65`, `x_brake: 0.7`, `x_reverse: 0.75`, `x_versions: 0.9` | Keeps `x_drone` low (`0.15`) and `x_cloud` moderate (`0.25`) so the live console chaos stays punchy and rhythmic. |

Existing presets (`e1`, `plain`, `bare`, `call and answer`, `deep night`,
`ghost room`, `melodic`, `odd time`, `phrygian`, `pressure`, `black ark`,
`dub plate`, `nyabinghi`, `space echo`, `zion orbit`) keep all new dials at
`0.0` until Eli has listened and asks to weave any of them in.

---

## 5. Builder Rollout Order & Acceptance Checklist

Implement in **three clean commits** (one per batch), verifying both engines
at every step:

### Commit 1 — Batch A (`echo.shift_hz`, `x_tunnel`, `x_tunnel_tune`, `x_space_duck`, `x_cloud`, `x_cloud_pitch`, `x_freeze`, `cloud_freeze_now`)
1. Add controls in `engine/desk.scd`, `engine/conductor.scd`, `engine/seq.scd`
   and in `web/crates/spacedub-core/src/{events,params,controller,dsp/desk,dsp/engine,music/conductor,music/seq}.rs`.
2. Add collapsible `<details>` section "Contemporary dub → Space & Echo" in
   both `panel/static/index.html` and `web/app/index.html`.
3. Verify:
   - Existing 11 parity dumps pass **unchanged** (`cd web && cargo test --release`).
   - Add SC↔Rust dump comparison for a test case with `x_freeze: 0.8`.
   - Extend `safety.rs` and `check-safety.py` to drive `echo.shift_hz`,
     `x_tunnel`, `x_cloud`, and `x_space_duck` hard; confirm all limits hold.
   - Measure `smoke.mjs 30` CPU (< 11% average with cloud off, < 14% with
     all Batch A on) and run `browser.mjs`.
   - Commit & push.

### Commit 2 — Batch B (`x_chord_fm`, `x_micro`, `x_fold`, `x_console`, `x_drone` + `visit_drone`)
1. Add voice extensions in `engine/band.scd`, `engine/seq.scd`,
   `engine/desk.scd`, `engine/conductor.scd` and matching Rust files
   (`band.rs`, `desk.rs`, `events.rs`, `params.rs`, `controller.rs`,
   `seq.rs`, `conductor.rs`).
2. Add "Timbre & Grit" and "Drone" controls inside the collapsible
   Contemporary dub section in both panels.
3. Update strip count assertions (`browser.mjs`, `check-safety.py`,
   `safety.rs`) for Strip #14 (`drone`).
4. Verify:
   - Existing 11 parity dumps pass **unchanged**.
   - Measure `sdDrone` level (~16–18 dB under dry band, `<180 Hz` clean)
     and `x_chord_fm` / `x_micro` / `x_fold` / `x_console` spectra.
   - Run `cargo test --release`, `web/build-web.sh`, `smoke.mjs 30`, and
     silent `browser.mjs`.
   - Commit & push.

### Commit 3 — Batch C (`x_stutter`, `x_ext9`, `x_b2_bass`, `x_aux_catch`) + 5 New Presets
1. Add generative/conductor features in both engines (each with its own
   dedicated PRNG salt).
2. Add "Micro-rhythm & Form" controls to the collapsible Contemporary dub
   section in both panels.
3. Write the 5 new presets (`berlin chord`, `tunnel dread`, `broken pole`,
   `biokinetics`, `on-u live`) in `config/presets/`, ensuring every
   sub-related dial stays `<= e1` and all 15 older presets have the new keys
   at `0.0` (`e1.yaml` untouched unless Eli asks!).
4. Render 45 s of each new preset via `spacedub-cli`, check peaks
   (`<= -1.0 dBFS`), `<25 Hz` floor, 5-band spectral balance, and stereo
   side width; cross-check all 5 new presets' SC vs. Rust dumps line-for-line;
   run full `cargo test --release`, `web/build-web.sh`, `smoke.mjs 30`, and
   `browser.mjs`.
5. Update `STATE.md` and `spec.md`, commit & push.
