# Next-Gen Sounds — Creative Synthesis & Organic Voice Plan

Written 2026-12-30 for the builder agent. Deep-dive plan for elevating the
non-bass synthesized voices of `spacedub` — **without bringing in WAV
samples** — so they sound genuinely pleasing, tactile, unique, and alive
rather than mechanical or synthetic.

Read [`AGENTS.md`](AGENTS.md) and [`STATE.md`](STATE.md) first; every rule
there stands. All diagnoses below come from inspecting the synthesis code
in [`engine/band.scd`](engine/band.scd), [`engine/seq.scd`](engine/seq.scd),
[`engine/desk.scd`](engine/desk.scd), and
[`web/crates/spacedub-core/src/dsp/`](web/crates/spacedub-core/src/dsp/),
alongside Eli's listening notes in
[`docs/LISTENING.md`](docs/LISTENING.md). Remember: **we cannot hear the
output.** Every timbre hypothesis below is verified by spectrum, envelope,
stereo width, parity, and safety measurements first, and judged by Eli's
ears via offline A/B renders before broad rollout.

---

## 1. Diagnosis: Why the Non-Bass Voices Sound Mechanical or Cheesy

The bass engine and dub desk (tape echo, Faust spring, JPverb chamber,
phasers, tunnel comb, granular cloud, drum bus) are already remarkably rich.
The weak link is the **dry non-bass voices feeding that desk** — and
especially the melodica. Auditing every SynthDef in `engine/band.scd` and
`band.rs` reveals **five systemic root causes** shared across almost every
non-bass voice:

### 1.1 The Hidden `crunchFn` 5-Bit Fizz Trap (`engine/band.scd:48-55`)
Look closely at `crunchFn`:
```supercollider
c = Latch.ar(c, Impulse.ar(rate));
c = c.round(crunch.linexp(0, 1, 1 / 4096, 1 / 40));
...
sig + ((c - sig) * (crunch * 4).clip(0, 1));
```
Because of `(crunch * 4).clip(0, 1)`, any time a voice receives `crunch >=
0.25` — which happens whenever `feel_crunch >= 0.5` on `sdMelodica`,
`sdHorn`, `sdVox`, `sdAcid` (`crunch * 0.5`) and whenever `feel_crunch >=
0.25` on `sdStab`, `sdSkank`, `sdOrgan`, `sdPiano`, `sdSuper` — the dry
signal is **100% replaced** by hard-clipped, sample-rate-reduced, ~5-bit
staircase-quantized audio! On percussion transients that reads as crunchy
old-sampler grit; on **sustained melodic/harmonic voices** (especially
fading tails of melodica, horn, piano, organ, and chords), 5-bit staircase
quantization produces harsh, cheap, digital zipper/aliasing fizz.

### 1.2 Detuned Oscillator Stacks Pretending to Be Acoustic Instruments
- **`sdMelodica` (worst offender):** Two detuned `Pulse` waves + one
  detuned `Saw` (`* 1.003`, `* 0.997`) + white noise through two wide
  band-passes (`1100 Hz` Q=0.71, `2500 Hz` Q=1.25). A real melodica has
  **one** free reed per note — three detuned analog oscillators beating at
  ±0.3% immediately screams 1980s Casio / General MIDI accordion.
  `x_melodica_mellow` turned down the saw and darkened the low-pass, which
  helped volume and harshness, but as `docs/LISTENING.md` asks, *"less
  cheesy, or only duller?"*
- **`sdHorn`:** Two bare `Saw` waves (`1.0`, `1.006`) starting on the exact
  same sample through an `RLPF`. Classic GM SynthBrass — lacks the brass
  lip-buzz harmonic bloom (where upper partials rise *after* the
  fundamental) and two-player ensemble micro-timing.
- **`sdSigh` & `sdVox`:** Raw `Saw` (and `Pulse`) summed into **same-sign
  parallel `BPF`s**. In formant synthesis (Klatt), parallel band-pass
  filters with identical polarity cancel destructively between formants,
  making synthetic vowels hollow and buzzy; and a raw sawtooth has far too
  much sharp high-frequency energy compared to a human glottal pulse.
- **`sdPiano`:** 1-op 1:1 FM sine + a single `2.003×` octave sine + a
  `2400 Hz` white-noise tick, with identical decay on all 4 chord tones
  (`docs/LISTENING.md`: *"reggae piano or toy?"*).
- **`sdOrgan` & `x_pad`:** Five phase-locked `SinOsc` harmonics (`[1, 2, 3,
  4, 6]`) with zero Hammond attack percussion, zero rotary motion, and as
  `x_pad` simply fades those static sines in and out (`docs/LISTENING.md`:
  *"is the pad a pad, or an organ left on?"*).

### 1.3 Zero Per-Hit Round-Robin / Micro-Physics Variation
Almost every non-bass voice plays **identical waveforms on every hit**:
- `sdSnare` excites the exact same 4 fixed `Ringz` modes (`437, 911, 1733,
  2690 Hz`) every strike.
- `sdHat` starts all 6 square oscillators at phase `0` every hit, creating
  machine-gun repetition on 16ths.
- `sdClap` fires 3 bursts at rigid `0, 8, 16, 24 ms` intervals every time.
- `sdStab` and `sdSuper` start saws in fixed deterministic phase alignments
  with zero micro-strum or per-note analog tuning drift.
- `sdSkank` always strums bottom-to-top at a fixed `6 ms` per string.

### 1.4 Velocity (`amp`) Scales Volume Only — Never Timbre
In every non-bass SynthDef, `amp` is multiplied at the very end right
before `Out.ar`. In acoustics, hitting a snare/piano/kalimba harder or
blowing a reed/horn harder changes **spectral centroid, attack speed,
nonlinear saturation, and slight pitch bend**. Soft ghost notes should be
darker and looser; accents should bark and bloom.

### 1.5 Detached Note-by-Note Phrasing & Mono Point Radiation
- `motifOf` / `answerOf` (`seq.scd`) fire every melodica and horn note as
  an isolated trigger with fixed attack, identical scoop, and robotic
  `5.2 Hz` sine vibrato — no legato slurs between adjacent motif notes, no
  phrase-level breath arc, no pitch sag when breath runs out.
- Almost every non-bass voice is a pure mono signal dropped onto a static
  `Pan2` point (`-0.12`, `0.18`, `-0.25`) with zero physical body radiation
  or stereo modal spread prior to the dub sends.

### Voice-by-Voice Audit Summary

| Voice | Current Synthesis | Why It Sounds Mechanical / Cheesy | Creative Sample-Free Upgrade |
| --- | --- | --- | --- |
| `sdMelodica` | 2 `Pulse` + `Saw` detuned + 2 wide `BPF` | Casio accordion beating; static spectrum; no legato; 5-bit crunch fizz | **4 physical-model lead voices** (`x_lead_voice`): Dub Reed, Bamboo Flute, Modal Kalimba/Marimba, Dub Kora + **phrase legato/breath** (`x_lead_feel`) |
| `sdHorn` | 2 detuned `Saw` + `RLPF` + noise | GM SynthBrass; zero lip-buzz bloom; identical start time | **Risset FM lip-buzz brass** + bell formants + **2-player micro-timing ensemble** + slurred lip-fall |
| `sdSigh` | 2 `Saw` + `PinkNoise` + 3 `+BPF` | Buzzy saw-through-EQ; robotic 4.6/5.6 Hz sine vib; cancels between formants | **Glottal pulse** + **alternating-sign 5-formant Klatt bank** (`+F1-F2+F3-F4+F5`) + lung-exhale breath contour + 3-voice micro-choir |
| `sdVox` | `Saw` + `Pulse` + 3 `+BPF` | Harsh synth formant buzz; no consonant onset | **Glottal source** + alternating-sign Klatt formants + brief consonant puff (`h`/`ch`) + pitch-scaled bandwidths |
| `sdPiano` | 1:1 FM + `2.003×` sine + white tick | DX7/toy piano; identical decay across register; no body | **2-string unison trichord** + stretched partials + **two-stage decay** + **key-tracked decay** + felt hammer thump + wooden soundboard |
| `sdStab` | Phase-locked saws / static 7.01× tine | Digital sample-0 zap; seasick sine pitch wobble on Rhodes | **Rhodes**: asymmetric tine bark + felt thump + fleeting bell ping + suitcase stereo autopan. **Synth**: free phases + micro-strum + analog drift |
| `sdSkank` | Narrow `Pulse` / fixed-order `Pluck` | Always down-strums at 6 ms; bare delay line without guitar body | **Alternating up/down strum** + pick-position comb + **2-mode hollow guitar/clavinet body** + per-hit palm-mute damping variation |
| `sdOrgan` / `x_pad` | 5 static phase-locked sines | Organ has no B3 percussion or rotary; pad sounds like an organ left on | **Bubble**: B3 3rd-harmonic attack percussion + key-click thump + upper rotary shimmer. **Pad**: independent **harmonic-breathing spectral pad** |
| `sdSuper` | 28 saws at fixed phase delays | Static chorus pattern on every hit; sterile pad sustain | Per-hit randomized starting phases + subtle slow analog drift + warm pre-filter saturation |
| `sdSnare` | 4 fixed `Ringz` + sine + static `BPF` noise | Identical modes on every strike; static noise doesn't rattle like wires | **Strike-position modal weighting** + ±1.5% mode jitter + velocity pitch drop + **delayed 2-band snare-wire rattle envelope** |
| `sdHat` | 6 phase-0 squares + white noise | Machine-gun phase lock; sterile 808 square buzz on acoustic/ride settings | **Free-running random phases** + per-hit micro-jitter + **inharmonic FM bronze partials** + accent-coupled brightness & stick click |
| `sdClap` | Rigid 0/8/16/24 ms noise bursts | Robotic periodic flam ("trrr-p"); thin | **Randomized 4-hand scatter** (6–30 ms) + varied band centers/pans per hand + brief `650 Hz` palm-cup body |
| `sdPerc` | Sine + 3 fixed `Ringz` / 1 smooth noise puff | Shaker sounds like a single hiss puff; conga lacks wooden shell | **4-grain bead-slide shaker** + hollow wooden shell resonance (`245 Hz`) + strike-position & velocity pitch bend |
| `sdSiren` | `Pulse` + `0.3*Saw` + `LPF(2800)` | Sterile digital police whistle | **Analog dub siren box**: RC rate drift + pitch-tracking resonant `RLPF` + asymmetric preamp warmth |
| `sdDrone` | 3 sine triplets + static pitch pink noise | Static over 20 s hold | **Independent prime-period harmonic breathing** on partials 1–4 + subtle bowed-plate shimmer |
| `sdSweep` (crash) | Pure `HPF(WhiteNoise, 4500)` | White-noise hiss on drop impact, not a cymbal | **4 inharmonic FM bronze partials** layered into the drop crash |

---

## 2. Architecture & Design Guardrails

### 2.1 The Control Surface: Six High-Leverage Dials (Zero at Rest)
Rather than scattering 25 micro-knobs across the board and phone UI, expose
**six clean, musician-facing dials**. Every single one rests at `0` (100%
bit-exact legacy behaviour, zero extra CPU in Rust/WASM):

| Dial | Param Name | Range | Default | UI Group (`index.html`) | Kind / Station | Where Read | Purpose |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Warm tonal grit** | `x_warm_crunch` | `0..1` | `0` | `dTone` (under `feel_crunch`) | Continuous (Sound) | Desk → `Band` | Replaces harsh 5-bit aliasing fizz on tonal voices with warm asymmetric tape/tube saturation + HF softness |
| **Lead voice** | `x_lead_voice` | `0..1` | `0` | `dVisit` (under `x_melodica_mellow`) | **Discrete picker** (`stSnap`) | Desk → `Band` | `0`: legacy melodica; `(0, 0.25]`: **Dub Reed**; `(0.25, 0.5]`: **Dub Flute**; `(0.5, 0.75]`: **Modal Mallet**; `(0.75, 1.0]`: **Dub Kora** |
| **Lead phrasing** | `x_lead_feel` | `0..1` | `0` | `dVisit` (under `x_lead_voice`) | Continuous (Riddim) | Sequencer (`seq.scd`/`seq.rs`) | Legato slurs, phrase breath arc, micro-rubato, and subtle ornaments on `melodica` & `horn` |
| **Living voices & horn** | `x_organic_vox` | `0..1` | `0` | `dVisit` (under `x_horn`) | Continuous (Sound) | Desk → `Band` | Upgrades `sdHorn`, `sdSigh`, `sdVox`, `sdSiren`, `sdDrone` |
| **Living keys & chords** | `x_organic_keys` | `0..1` | `0` | `dChords` (under `x_voicing`) | Continuous (Sound) | Desk → `Band` | Upgrades `sdPiano`, `sdStab`, `sdSkank`, `sdOrgan`/`x_pad`, `sdSuper` |
| **Living drums & perc** | `x_organic_drums` | `0..1` | `0` | `dDrums` (under `x_drum_snap`) | Continuous (Sound) | Desk → `Band` | Upgrades `sdSnare`, `sdHat`, `sdClap`, `sdPerc`, `sdSweep` crash |

**Why five of the six are desk-level sound dials (following `x_melodica_mellow`):**
- Just like `x_melodica_mellow` (`desk.scd:1058`, `band.scd:876`,
  `engine.rs:193`), passing `x_warm_crunch`, `x_lead_voice`, `x_organic_vox`,
  `x_organic_keys`, and `x_organic_drums` from desk state into voices at note
  start means **not a single existing dump or performance fixture
  (`sc_dump_0..66`, `sc_perf_0..93`) moves**, even when presets turn these
  dials on!
- Adding `ctl(...)` calls inside `dTone`, `dVisit`, `dChords`, and `dDrums`
  in both [`panel/static/index.html`](panel/static/index.html) and
  [`web/app/index.html`](web/app/index.html) automatically places them on the
  board (`panel/static/board.js`) with zero extra board layout code.
- Only `x_lead_voice` goes in `stSnap` (`desk.scd` and `controller.rs`) so a
  station crossfade snaps cleanly between lead instruments at 50% instead of
  stepping through intermediate instruments.
- Do **not** add these dials to `leanKeys` (`Between tracks`) yet — wait for
  Eli's ear first, matching how `x_drum_squash` and `x_melodica_mellow` were
  handled.

### 2.2 Dual-Engine DSP Constraints (Critical for Builder!)
1. **No `LocalIn`/`LocalOut` for pitched waveguides!** SuperCollider's
   control block is 64 samples (`ControlDur.ir = 1.333 ms` at 48 kHz =
   750 Hz ceiling). Every voice in Batches 1–4 is designed exclusively around
   primitives that have **zero block-size floor** and **already exist in both
   `scsynth` and `web/crates/spacedub-core/src/dsp/ugens.rs`**:
   - `SinOsc` + phase modulation (`Sine::next_pm`), `Saw`, `Pulse`, `LFTri`
   - `WhiteNoise`, `PinkNoise`, `LFNoise1`, `LFNoise2`
   - `LPF`, `HPF`, `RLPF`, `BPF`, `Ringz`, `FOS`, `SOS` (`Biquad`, `Fos`, `Sos`)
   - `Pluck` (internal 1-sample Karplus-Strong loop)
   - `CombC` / `DelayC` / `AllpassN` (internal 1-sample feedback / delay)
   - `EnvGen` / `Line` / `XLine`
2. **Never feed `Impulse.ar(0)` into `Ringz`!** Per `STATE.md`, `Ringz` fed
   a single-sample impulse came out 2× louder in `scsynth` than in Rust. For
   all modal synthesis (mallet/kalimba, snare rim, conga modes, crash
   partials), use **damped cosines** (`SinOsc.ar(f, 0.5pi) * EnvGen.ar(Env.perc(att, decay, 1, -6.908))`)
   or excite `Ringz`/`BPF` with an **enveloped noise burst** (`Env.perc(0.0003, 0.004) * PinkNoise/WhiteNoise`),
   which guarantees ±1 dB band-by-band parity between SC and Rust.
3. **Subwoofer protection is non-negotiable:**
   - Never touch `config/safety.yaml`, `safety.rs`, the 35 Hz 6th-order
     subsonic filter, the 100 Hz mono split, the −9 dBFS sub RMS ceiling, or
     the −1 dBFS peak limiter.
   - Every nonlinear stage (`tanh`, asymmetric `x + a*x^2`, wavefolding, FM
     with non-integer ratios) creates difference tones and DC offsets.
     **Always place `LeakDC(..., 0.9995)` and a 24 dB/oct HPF (two cascaded
     `HPF`s) AFTER nonlinear/FM stages** on every non-bass voice:
     - Lead voices (`melodica`): `HPF × 2 @ 220 Hz`
     - `horn`: `HPF × 2 @ 130 Hz`
     - `sigh` / `vox`: `HPF × 2 @ 200 / 250 Hz`
     - `piano` / `stab` / `super` / `organ` / `pad`: `HPF × 2 @ 150–260 Hz`
     - `skank`: `HPF × 2 @ 300 Hz`
     - `snare` / `hat` / `clap` / `perc` / `siren` / `drone` / `sweep`: keep
       existing HPFs (`140–400 Hz`), placed after all saturation/FM.
   - **Peak & RMS matching:** Every upgraded voice must match the existing
     voice's peak and RMS level within ±1.0 dB on its solo strip (measured via
     `spacedub-cli` and `scripts/dev-compare.py`), so turning on an organic
     dial never changes mix balance or pushes the limiter/sub harder.
4. **CPU & WASM voice-pool hygiene:**
   - Zero extra idle CPU (all logic lives inside short-lived note synths).
   - At `0`, Rust branches straight into the existing code path (0% overhead).
   - Keep `node web/test/smoke.mjs 30` average audio-thread load `< 15%` even
     with all 6 new dials active simultaneously.
   - Check `band::cut_short() == 0` in tests — bump `Band::melodica` pool
     from `4` to `6` and `Band::horn` from `4` to `6` to accommodate longer
     mallet/kora rings and legato tails.
5. **Deterministic parity vs. audio RNG:**
   - Per-hit acoustic micro-randomness (free oscillator phase, strike
     position, clap hand scatter, tiny ±4 cent tuning drift) uses `Rand(...)`
     in SC and `cx.rng` in Rust — matching existing `sdStab` (`wob`),
     `sdMelodica` (`vib`), `sdHorn` (`vib`), and `sdSigh` (`vib`). It never
     touches sequencer timing or event dumps.
   - Sequencer phrasing choices (`x_lead_feel`) MUST use a dedicated PRNG
     (`seedMix(seed, 3719)`) drawing a fixed number of values independent of
     existing PRNGs so `x_lead_feel = 0` leaves every existing dump/passage
     byte-for-byte identical.

---

## 3. Detailed Batch Specifications

Build in **four independent DSP batches + one preset/retrofit pass**. Each
batch can be tested, compared between SC and Rust, committed, and pushed on
its own.

---

### Batch 1 — Rescuing the Lead & Fixing Tonal Grit (`x_warm_crunch`, `x_lead_voice`, `x_lead_feel`)

Directly addresses Eli's #1 complaint (the melodica) and eliminates the
5-bit bitcrush-fizz trap across all tonal voices.

#### 1A. Warm Analog/Tape Grit for Tonal Voices (`x_warm_crunch`)
*Desk param `x_warm_crunch` (`0..1`, default `0`, `ctl::WARM_CRUNCH`, UI: `dTone`).*

- **Problem:** `crunchFn` replaces 100% of sustained tonal signals with
  5-bit `Latch` sample-and-hold aliasing once `crunch >= 0.25`.
- **Solution:** Add a companion helper `warmCrunchFn(sig, crunch, warm, lowRate)`
  used by tonal voices (`sdMelodica`, `sdHorn`, `sdPiano`, `sdOrgan`,
  `sdStab`, `sdSkank`, `sdVox`, `sdSuper`). Drums (`sdKick`, `sdSnare`,
  `sdHat`, `sdPerc`, `sdClap`, `sdMPerc`) keep `crunchFn` untouched so drum
  MPC grit stays punchy!
  - At `warm == 0`: calls `crunchFn(sig, crunch, lowRate)` identically (bit-exact).
  - As `warm` rises (`0..1`), crossfade the crunch processing from bitcrush
    to **warm asymmetric tape/tube saturation**:
    1. Asymmetric soft clip:
       `g = 1 + (crunch * 2.8)`
       `sat = LeakDC.ar(((sig * g) + (0.22 * crunch * (sig * g).squared)).tanh, 0.9995) / (1 + (crunch * 0.9))`
       (Adds warm 2nd harmonic + gentle 3rd harmonic compression without any
       quantization staircase fizz on decaying tails.)
    2. Tape HF softness: 1-pole / 2-pole LPF at `crunch.linexp(0, 1, 14000, 3800)` Hz.
    3. Blend: `out = crunchFn(sig, crunch * (1 - warm), lowRate)` mixed
       smoothly into `sat` by `warm` (at `warm == 1`, skip `Latch` and
       `round` completely — zero aliasing, cheaper CPU!).
- **Measurement:** Render a held `sdMelodica` and `sdPiano` note with
  `feel_crunch = 0.5` at `x_warm_crunch = 0` vs `1.0`. Verify the noise
  floor above 6 kHz on the decaying tail drops by ≥ 10 dB while 2nd/3rd
  harmonic warmth stays rich and RMS stays within ±0.8 dB.

#### 1B. Four Sample-Free Physical-Model Lead Voices (`x_lead_voice`)
*Desk param `x_lead_voice` (`0..1`, default `0`, `ctl::LEAD_VOICE`, `stSnap`, UI: `dVisit`).*
*Passed to `sdMelodica` as `kind` (0 = legacy, 1 = Dub Reed, 2 = Dub Flute, 3 = Modal Mallet, 4 = Dub Kora) alongside `mellow` (`x_melodica_mellow`) and `warm` (`x_warm_crunch`).*
*Mapping: `0` → 0 (legacy); `(0, 0.25]` → 1; `(0.25, 0.5]` → 2; `(0.5, 0.75]` → 3; `(0.75, 1.0]` → 4.*

All four new voices share:
- **Velocity-to-timbre coupling:** derive `vel = (amp / 0.4).clip(0.25, 1.3)`
  (accounting for `band_trim` at `-8 dB` ≈ `0.4`, or pass `vel` explicitly
  from `seq.scd` in `0.5..1.0`!). Better: pass `\vel, e[3]` from `seq.scd`
  (reusing `np::SHAPE` or defaulting to `0.85` when absent so `amp` stays
  pure gain!). Let's standardize `\vel` (default `0.85`) so `band_trim`
  changes never alter timbre!
- **Pitch / Legato support:** accept `from` (default `freq`), `slide`
  (default `0.001`), and `slur` (`0` = articulated attack, `1` = slurred
  legato — skips key/tongue transient and glides from `from` over `slide`).
- **Mellow compatibility:** `x_melodica_mellow` (`m` in `0..1`) gracefully
  darkens, softens attack, and trims level by up to ~3.5 dB on all four
  models (though each already sounds warm and balanced at `m = 0`!).
- **Strict safety HPF:** `HPF.ar(HPF.ar(sig, 220), 220)` after all nonlinear
  and FM stages.
- **Level calibration:** Match RMS and peak of `sdMelodica` at `mellow = 0.7`
  within ±1.0 dB (~14–18 dB under dry band with its sends).

##### Voice 1 (`kind = 1`): **Dub Reed (Rebuilt Melodica / Harmonium)**
Replaces the 3-oscillator Casio stack with a **single pressure-driven free
reed** inside a wooden/plastic acoustic box:
1. **Breath pressure envelope `P(t)`:**
   - Slow organic attack `0.025 + 0.035 * m` (or `0.012` if slurred), gently
     swelling hold, soft release `0.16 + 0.14 * m`.
   - Modulated by **organic diaphragm tremor** (`LFNoise2.kr(3.8) * 0.04` +
     gentle delayed vibrato `SinOsc.kr(4.4 + Rand(-0.4, 0.4)) * 0.0028 * (1 - 0.5*m)`
     arriving after `0.28 s` — half the old depth, never cheesy).
   - **Breath-coupled pitch drift:** Pitch settles softly into the note
     (only when `slur == 0`, tiny `-0.008` settle in `35 ms`, NOT the old
     cheesy `-3%` scoop!) and **sags by `-6` to `-11` cents** over the
     release as air pressure drops (`1 - 0.006 * relProg`).
2. **Single asymmetric free-reed core (zero detuned-saw chorus!):**
   - Breath-coupled phase modulation:
     `idx = (0.35 + 1.15 * vel * (1 - 0.45 * m)) * (P ** 1.4)`
     `reed = SinOsc.ar(f, SinOsc.ar(f) * idx + (SinOsc.ar(f * 2) * idx * 0.22))`
   - Asymmetric reed-slot waveshaper (free reeds close asymmetrically across
     the brass plate, producing warm even+odd harmonics):
     `reed = LeakDC.ar(((reed * (1 + 1.4 * P)) + (0.28 * P * reed.squared)).tanh, 0.9995)`
   - Because `P` drives both `idx` and the asymmetric shaper, **soft notes
     and note tails naturally dissolve into a pure, velvety hollow tone**,
     while accented middle-of-phrase notes bloom with woody reed grit!
3. **Key-valve & breath-reed air:**
   - Subtle valve click on non-slurred starts: `BPF.ar(PinkNoise.ar, 1800, 0.4) * Env.perc(0.001, 0.009) * 0.18 * (1 - slur)`.
   - Continuous reed-slot air: `BPF.ar(PinkNoise.ar, (f * 2.5).clip(500, 4500), 0.35) * 0.09 * (P ** 1.5)` — note PinkNoise instead of harsh WhiteNoise!
4. **Acoustic soundbox radiation (stereo body, not flat nasal honk):**
   - Three narrow box formants with stereo slight offset so the reed sits in
     air:
     - Body cavity `BPF(sig, 580, 0.45) * 0.55`
     - Reed chamber `BPF(sig, 1280, 0.55) * 0.45`
     - Upper wood air `BPF(sig, 2350, 0.65) * (0.22 * (1 - 0.55 * m))`
     - Plus subtle dry fundamental warmth (`LPF(sig, 900) * 0.35`) and tiny
       stereo body spread (`L` gets `+0.08` of `1280 Hz`, `R` gets `+0.08`
       of `580 + 2350 Hz` before final `Balance2(..., pan)`).
   - Output `LPF` at `3200 * (1 - deep * 0.45) * (1 - 0.35 * m)`.

##### Voice 2 (`kind = 2`): **Bamboo / Dub Flute (Shakuhachi)**
Unmistakably organic, intimate, and hypnotic in King Tubby echo & spring:
1. **Air-jet chiff exciter (only on articulated notes):**
   - `chiff = BPF.ar(PinkNoise.ar, (f * 2.0).clip(600, 6500), 0.22) * Env.perc(0.004, 0.045, 1, -3) * (0.45 * vel) * (1 - slur * 0.7)`
   - Plus wide breath turbulence `BPF.ar(PinkNoise.ar, (f * 1.02).clip(350, 5000), 0.14) * 0.22 * P` (pitch-locked breath noise is the #1 psychoacoustic cue for a real flute!).
2. **Breath-driven hollow bore tone:**
   - Pure fundamental + pressure-threshold 2nd harmonic overblow + subtle
     3rd harmonic (open cylindrical pipe):
     `ov2 = (P * vel - 0.35).clip(0, 1) * 0.42 * (1 - 0.4 * m)`
     `bore = SinOsc.ar(f) + (SinOsc.ar(f * 2, 0.3) * ov2) + (SinOsc.ar(f * 3, 0.7) * 0.08 * (P ** 2))`
   - Soft cubic saturation `bore = (bore * 1.15).tanh` so overblown accents
     bloom gently without harshness.
   - Subtle bamboo wall resonance: short `CombC` at `1 / f` with low feedback
     (`decay = 0.018 s`) fed 18% of `chiff + breath`, making the breath noise
     physically ring at the exact pitch of the pipe!
3. **Human breath pitch inflection:**
   - Starts slightly flat (`-18 cents`, settling in `55 ms`) on accented notes,
     subtle `LFNoise2.kr(2.8) * 0.003` organic embouchure drift, gentle
     release breathiness (as `bore` fades, breath noise lingers 60 ms longer).

##### Voice 3 (`kind = 3`): **Modal Mallet (Kalimba / Glass Marimba / Wooden Bar)**
Pure **damped-cosine modal synthesis** — zero `Ringz` impulse discrepancy,
tiny CPU, deeply hypnotic, zero cheese, and completely unique in the mix:
1. **Mallet strike exciter (felt/wood impact):**
   - Short filtered pink noise thump:
     `mallet = BPF.ar(PinkNoise.ar, (f * 3.2 * (0.6 + 0.5 * vel)).clip(600, 6000), 0.4) * Env.perc(0.0005, 0.006) * 0.28`
   - Plus wooden click body `SinOsc.ar(f * 1.45, 0.5pi) * Env.perc(0.0003, 0.007) * 0.14`.
2. **5-Mode Physical Bar / Kalimba Resonator (damped cosines):**
   - Mode frequency ratios interpolate cleanly with `mellow` (`m`):
     - `m = 0` (Glassy Kalimba / Vibraphone tine): `[1.0, 2.92, 6.25, 10.8, 15.9]`
     - `m = 1` (Warm Rosewood Marimba bar): `[1.0, 3.98, 9.25, 14.8, 21.0]`
     - (Linear blend of the ratio table by `m`!)
   - **Per-hit strike position (`pos = Rand(0.18, 0.44)`):** Mode `k` gain
     is weighted by `|sin((k + 1) * pi * pos)|` so **every single note has
     subtle, physically authentic overtone variation**!
   - Mode decay times fall sharply with mode index:
     `baseDec = (dur * 1.6 + 0.35).clip(0.35, 2.2)`
     `dec_k = baseDec * [1.0, 0.34, 0.15, 0.07, 0.035] * (261.6 / f.max(180)).pow(0.35)`
     (Key-tracked decay: high bars ring crisper/shorter, low bars ring warm
     and deep!)
   - Slight micro-pitch drop on attack (`1 + 0.006 * vel * Env.perc(0, 0.015)`)
     models real struck-bar nonlinearity.
   - **Stereo modal spread:** alternate odd/even upper modes slightly L/R
     (`±0.25`) around `pan`, creating a breathtaking 3D physical bar in space
     before it even hits the dub echo!
3. **Wooden resonator tube / gourd cavity:**
   - Warm low-mid focus around the fundamental (`LPF` + subtle `BPF(sig, f, 0.45) * 0.25`).

##### Voice 4 (`kind = 4`): **Dub Kora / Plucked Zither Harp**
Built on `Pluck` (already in both SC and Rust!) elevated with physical
string-and-gourd acoustics:
1. **Dual-string plucked excitation:**
   - Two `Pluck.ar` strings per note: primary at `f`, sympathetic companion
     at `f * 1.0018` (or `f * 2.0` at `-14 dB` for harp shimmer), excited by
     low-passed pink noise (velocity scales excitation brightness from
     `1800 Hz` soft thumb to `6500 Hz` crisp nail!).
   - **Pick-position comb notch:** subtract a `DelayC` copy at
     `(pos / f).clip(0.0002, 0.008)` (`pos = Rand(0.14, 0.32)`) from the
     excitation burst before `Pluck` — classic physical-modeling trick that
     immediately eliminates "generic Karplus-Strong buzz" and creates real
     plucked-string hollowness!
2. **Calabash / wooden gourd body:**
   - Parallel 2-mode body filter: `BPF(str, 290, 0.45) * 0.35 + BPF(str, 740, 0.5) * 0.25 + str * 0.65`.
   - Stereo spread between the primary string (`pan - 0.14`) and sympathetic
     string (`pan + 0.14`).
   - Clean release envelope (`hold + 0.45 s` tail, clamped to `2.4 s`).

#### 1C. Expressive Lead & Horn Phrasing (`x_lead_feel`)
*Sequencer param `x_lead_feel` (`0..1`, default `0`, UI: `dVisit`).*

Even a great wind/reed voice sounds robotic when `visit` (`seq.scd` &
`seq.rs`) plays every motif note as an isolated detached trigger with flat
amplitude. With `x_lead_feel > 0`:
- Dedicated PRNG per reveal: `rn = rngMake(seedMix(seed, (a * 999983).floor + 3719))`
  (never touches `motifOf` or `answerOf`'s PRNGs, so at `0` every note is
  identical!).
- **Phrase breath arc:** Scale note `i` of a `k`-note motif by a natural
  arch `[0.82 -> 1.05 -> 0.92 -> 0.72]` (blended by `x_lead_feel`), passed
  both into `amp` and `\vel`.
- **Connected legato slurs:** When note `i > 0` is within 5 semitones of
  note `i - 1` and gap `<= 4` sixteenths, at odds `0.65 * x_lead_feel`:
  - Pass `\from, prevHz`, `\slide, (0.045 + 0.04 * rn) * x_lead_feel`, and
    `\slur, 1` (reusing `np::FROM`, `np::SLIDE`, and `np::TONE` in Rust —
    zero change to `np::N = 29`!).
  - Slightly extend previous note's `dur` by `+0.35` steps so the two notes
    kiss cleanly.
- **Micro-rubato:** Subtle human push/pull `±(0.012 * x_lead_feel)` s per
  note (first note anchors on the beat, inner notes breathe slightly behind).
- **Grace-note ornament (rare, musical):** At odds `0.25 * x_lead_feel` on
  the accented middle note of a motif, fire a soft scale-step grace note
  `45–65 ms` ahead of the main note (gliding/slurring into it) — instant
  Augustus Pablo / roots dub phrasing!
- Applies to both `\melodica` and `\horn` reveals.

---

### Batch 2 — Living Horn, Voices & Dub Atmosphere (`x_organic_vox`)

*Desk param `x_organic_vox` (`0..1`, default `0`, `ctl::ORG_VOX`, UI: `dVisit`).*
Upgrades the other five atmospheric/visitor voices (`sdHorn`, `sdSigh`,
`sdVox`, `sdSiren`, `sdDrone`). At `0`, every voice is bit-exact legacy.

#### 2A. `sdHorn` → Warm Dub Brass & Two-Player Kingston Horn Section
- **Why legacy sounds synthetic:** Two phase-locked `Saw` waves through an
  `RLPF` have bright harmonics from sample 0 and beat rigidly.
- **Physical Brass Model (`org > 0`):**
  1. **Risset/Chowning 1:1 FM lip-buzz:**
     `lipEnv = Env([0.15, 1.0, 0.72, 0.2], [0.075, hold * 0.6, hold * 0.4 + 0.14], [2, -1, -2])`
     `idx = (0.3 + 2.4 * lipEnv * vel) * (1 - 0.35 * deep)`
     `brass = SinOsc.ar(f, SinOsc.ar(f) * idx + (SinOsc.ar(f * 2) * idx * 0.18))`
     Because `idx` opens *after* the attack onset, the fundamental speaks
     first and the brassy upper harmonics bloom 40–70 ms later — the exact
     psychoacoustic signature of a real trumpet/trombone/flugelhorn!
  2. **Brass bell radiation + optional cup-mute warmth:**
     `bell = BPF.ar(brass, (f * 2.8).clip(550, 1800), 0.7) * 0.55 + BPF.ar(brass, 1450, 0.6) * 0.25 + LPF.ar(brass, 1100) * 0.45`
     + warm embouchure air `BPF(PinkNoise, (f * 3.5).clip(600, 4200), 0.5) * 0.05 * lipEnv`.
  3. **Two-player micro-timing ensemble:**
     Player 2 starts `DelayN` **`9..16 ms` late** (randomized per note!)
     with its own slow `LFNoise2.kr(1.9) * 0.004` tuning drift and slightly
     darker `idx * 0.85`, panned slightly opposite Player 1 (`pan ± 0.14`).
     Suddenly it sounds like **two humans with horns in a Kingston studio**,
     not two detuned sawtooth oscillators!
  4. **HPF × 2 @ `130 Hz`** after all FM/bell processing; crossfade smoothly
     by `org` (or branch cleanly at `org == 0`).

#### 2B. `sdSigh` & `sdVox` → Glottal Pulse & Alternating-Sign 5-Formant Klatt Voices
- **The Klatt Formant Secret:** Parallel bandpass formants MUST alternate
  polarity (`+F1 - F2 + F3 - F4 + F5`) so adjacent skirts sum constructively
  instead of carving deep phase-cancellation notches!
- **Glottal Pulse Source (replaces harsh `Saw`):**
  Synthesize a soft, natural vocal-fold pulse via low-pass-shaped asymmetric
  harmonics or soft-clipped `LFSaw` through a `LPF` at `(f * 4.5).clip(500, 2200)`
  with subtle pitch-synchronous jitter (`LFNoise1.kr(28) * 0.0025`, giving
  authentic human vocal-cord micro-roughness!).
- **`sdSigh` upgrades (`org > 0`):**
  1. **3-voice micro-choir:** Each of the 2 chord tones splits into a warm
     left/center/right triad with independent slow `LFNoise2.kr(0.8..1.4)`
     pitch drift (±5 cents) — replacing the robotic `4.6 / 5.6 Hz` sine
     vibrato!
  2. **5 Klatt formants morphing "ah" → "uh" → "oo":**
     - `F1: 730 → 310 Hz` (rq `0.11`, `+1.0`)
     - `F2: 1180 → 780 Hz` (rq `0.10`, `-0.68`)
     - `F3: 2550 → 2250 Hz` (rq `0.09`, `+0.24`)
     - `F4: 3350 Hz` (rq `0.08`, `-0.10`, singer's air!)
     - `F5: 4200 Hz` (rq `0.10`, `+0.05`, breath halo!)
  3. **Lung-exhale breathiness contour:** Filtered `PinkNoise` aspiration
     grows slightly as the sigh nears its end (`0.05 + 0.14 * m.squared`),
     creating a breathtakingly intimate human exhale into the chamber!
- **`sdVox` upgrades (`org > 0`):**
  1. Glottal pulse exciter + alternating-sign `+F1 - F2 + F3 - F4` (adding
     `F4` at `3400 Hz` at `-0.14`).
  2. **Micro-consonant onset:** Brief `5–9 ms` aspirated puff (`BPF(PinkNoise, 2400, 0.4) * 0.18`)
     ahead of the vowel swell so chops sound like real sung syllables ("ha",
     "he", "ho") rather than gated buzzy oscillators.
  3. Pitch-scaled formant bandwidths (slightly wider `rq` on higher notes so
     high chops stay smooth and never whistle).
  4. Warm tape-splice envelope (`8 ms` attack, `65 ms` release) + `warmCrunchFn`.

#### 2C. `sdSiren` → Authentic Analog Dub Siren Box
- Legacy: `LPF(Pulse + 0.3 * Saw, 2800)` — sounds like a toy digital alarm.
- Upgrade (`org > 0`):
  1. **Unstable RC LFO:** Slow `LFNoise1.kr(1.7) * 0.035` nudging the LFO
     rate + slight non-linear rounding of square/ramp LFO edges (`Lag.kr(lfo, 0.004)`).
  2. **Resonant tracking bandpass/lowpass preamp:** `RLPF` tracking `f * 2.4`
     at `rq = 0.38` + asymmetric tube overdrive `LeakDC((sig * 2.2 + 0.2 * sig.squared).tanh, 0.9995)`
     — gives that juicy, slightly squelchy, warm NJ Dub Siren / Tubby
     hardware-box grit!
  3. Subtle LFO-coupled tremolo (`1 - 0.18 * (lfo * 0.5 + 0.5)`) so the siren
     pulses dynamically into the tape echo.

#### 2D. `sdDrone` → Evolving Bowed Metal / Glass Horizon
- Legacy: 3 pitches with fixed `[1.0, 0.25, 0.1]` partial weights over 20 s.
- Upgrade (`org > 0`):
  1. **Independent harmonic breathing:** Each partial (`2.003×`, `3.011×`)
     and a new subtle bowed-plate shimmer partial (`4.18×` at `0.04`) is
     modulated by its own prime-period `LFNoise2.kr(0.09..0.21)` envelope so
     overtones bloom and recede like real bowed glass/cymbal harmonics.
  2. **Bow-pressure rosin modulation:** `BPF(PinkNoise, f * 2.0, 0.08)`
     coupled inversely to pitch drift so bow scrapes subtly surface and
     dissolve in stereo.

---

### Batch 3 — Living Keys, Chords & Pads (`x_organic_keys`)

*Desk param `x_organic_keys` (`0..1`, default `0`, `ctl::ORG_KEYS`, UI: `dChords`).*
Upgrades `sdPiano`, `sdStab`, `sdSkank`, `sdOrgan` (both bubble and `x_pad`),
and `sdSuper`. At `0`, every voice is bit-exact legacy.

#### 3A. `sdPiano` → Acoustic Trichord & Soundboard Piano
Replaces the single-operator DX7/toy piano with lightweight physical piano
synthesis:
1. **Unison trichord detuning + stretched harmonics:**
   For each of the 4 chord tones `f_j`:
   - Two slightly detuned strings (`f_j` and `f_j * (1.0011 + 0.0005 * (j % 2))`)
     with randomized initial phase so chords bloom with warm acoustic
     chorus instead of sterile phase-locked FM!
   - Stretched 2nd & 3rd partials (`f * 2.004`, `f * 3.012`) using light
     velocity-coupled FM index (`idx` falling fast in `70 ms` for hammer
     bite, then settling into warm string sustain).
2. **Two-stage & key-tracked decay:**
   - Per-note decay scales naturally with pitch:
     `d_j = d * (261.6 / f_j.max(130)).pow(0.42)` — bassier chord notes
     bloom warmly while top notes sparkle and clear out!
   - Two-stage envelope: `0.55 * Env.perc(0.002, d_j * 0.35, 1, -4) + 0.45 * Env.perc(0.004, d_j * 1.15, 1, -2.5)`
     (the real piano "prompt sound" → "aftersound" curve!).
3. **Felt hammer thump + wooden soundboard:**
   - Replace the harsh `2400 Hz` white-noise tick with a warm dual-band felt
     hammer: `BPF(PinkNoise, 380, 0.5) * Env.perc(0.0005, 0.011) * 0.32 + BPF(PinkNoise, 1750, 0.6) * Env.perc(0.0004, 0.006) * 0.16`.
   - Pass summed stereo strings through subtle 2-band wooden soundboard
     colouring (`BPF 290 Hz` + `BPF 860 Hz` mixed at 25% over dry) +
     micro-strum (`0..6 ms` subtle human chord spread across the 4 fingers!).
   - Strict `HPF × 2 @ 180 Hz`, matched to legacy `sdPiano` RMS/peak.

#### 3B. `sdStab` → Suitcase Rhodes & Analog-Drifting Dub Chords
- **Organic side (`organic > 0`, Electric Piano):**
  1. **Velocity-coupled Rhodes bark:** Feed tine + body into asymmetric
     pickup saturation `LeakDC(((tine * g) + 0.24 * (tine * g).squared).tanh, 0.9995)`
     (soft hits stay bell-pure; loud hits bark like a real Fender Rhodes
     Mark I!).
  2. **Felt hammer + fleeting tine ping:** Short `BPF(PinkNoise, 450, 0.5)`
     felt thump (8 ms) + ultra-short `13.8×` metallic tine sparkle dying in
     `18 ms` (at `-16 dB`).
  3. **Stereo Suitcase Autopan Tremolo:** Replace the static `0.7 Hz` pitch
     wobble (which can sound out-of-tune) with gentle opposite-phase stereo
     tremolo (`1 + 0.22 * SinOsc.kr(2.8, [0, pi])`) + tiny warm tape drift
     (`0.0012` instead of `0.003`).
- **Synth side (`organic < 1`, Dub Chord Stab):**
  1. **Free-running randomized initial phases** on all 12 saws (eliminates
     the sharp digital "click/zap" on sample 0!).
  2. **Per-note analog tuning drift** (`±3–5 cents` random per note per hit,
     like a vintage Juno/Prophet voice card).
  3. **Micro-strum:** Subtle `1.5–4.5 ms` finger spread across the 4 notes
     (randomized order/tightness per hit).
  4. **Pre-filter saturation:** Gentle `(mix * 1.35).tanh` ahead of `RLPF`
     so resonant dub chords sound creamy and analog rather than brittle.

#### 3C. `sdSkank` → Upstroke/Downstroke Guitar & Clavinet Body
- **Alternating strum direction + velocity-varied speed:**
  Instead of always strumming `i = 0, 1, 2, 3` at `6.0 ms` each:
  - Alternate upstroke (`3, 2, 1, 0`) vs. downstroke (`0, 1, 2, 3`) per hit
    (alternating via a tiny toggle or `Rand(0, 1) < 0.5` — even better,
    step-aware in `seq` or per-hit randomized strum speed `3.5..8.5 ms`!).
  - Vary Karplus-Strong damping `coef` per hit (`0.36..0.54`) so consecutive
    skank chops naturally breathe between tight muted "chk" and slightly
    more open "chang"!
- **Pick-position comb & hollow guitar/clavinet body:**
  - Apply pick-position comb notch (`DelayC` subtraction) to the `PinkNoise`
    exciter before `Pluck` (instant electric-guitar/clavinet twang!).
  - Pass summed strings through a **2-mode hollow-body / combo-amp cabinet
    resonator** (`BPF 260 Hz` Q=2 + `BPF 580 Hz` Q=2 + subtle `1800 Hz`
    pickup presence) mixed cleanly over dry, with slight stereo width
    between strings (`±0.18` around `pan`).
- **Synth side (`organic < 1`):** Free-running pulse phases + subtle
  analog filter-snap envelope (`3800 → 1600 Hz` in `35 ms`) so even synth
  skanks feel percussive and alive.

#### 3D. `sdOrgan` & `x_pad` → Tonewheel B3 Rotary & Evolving Spectral Pad
`sdOrgan` serves **two completely different musical roles** — short organ
bubbles (`attack < 0.1 s`) and long held pads (`attack >= 0.2 s` from
`x_pad`)! Upgrading each specifically solves two big problems at once:
- **Short Organ Bubble (`attack < 0.15 s`):**
  1. **Hammond B3 3rd-harmonic attack percussion:** Extra `f * 3` sine burst
     with crisp `35 ms` exponential decay (`Env.perc(0.001, 0.035, 1, -5)`).
  2. **Woody key-click thump:** Dual-band click (`BPF 850 Hz` + `HPF 2600 Hz`,
     `3 ms`) with randomized phase per drawbar (real tonewheels free-run!).
  3. **Upper-drawbar rotary Leslie shimmer:** Gentle stereo AM + subtle
     phase vibrato (`5.8 Hz` or slow `0.85 Hz` chorale) on harmonics 3, 4, 6
     while fundamentals 1 & 2 stay grounded.
- **Long Held Pad (`attack >= 0.15 s`, i.e., `x_pad`):**
  Transforms `x_pad` from *"an organ left on"* into a **true evolving
  spectral ambient pad**:
  1. **Independent harmonic breathing:** 5 harmonics (`1, 2, 3, 4, 5` or
     `1, 1.5, 2, 3, 4` soft fifth halo) each modulated by its own slow
     prime-period `LFNoise2.kr(0.11..0.27)` amplitude curve — the chord's
     internal colour slowly shifts throughout every 4-bar hold!
  2. **Warm detuned chorus pair per note** (`±0.25%` stereo L/R) + soft
     filtered pink-noise air bed (`BPF(PinkNoise, f * 2, 0.25) * 0.06`).
  3. **Slow filter bloom:** Gentle `LPF` opening from `900 Hz` to `2600 Hz`
     over the attack and closing softly during release.

#### 3E. `sdSuper` → Analog Supersaw Warmth
- Replace deterministic `SUPER_PHASES` with per-hit randomized starting
  phase delays (`Rand(0, 1) / fk`) so repeated arpeggio plucks never sound
  like an identical wavetable loop.
- Add slow per-note analog detune drift (`LFNoise1.kr(0.4) * 0.0015`) on
  pad holds (`dur > 0.5 s`) and warm pre-filter soft saturation `(sig * 1.3).tanh`.

---

### Batch 4 — Tactile Drums & Percussion (`x_organic_drums`)

*Desk param `x_organic_drums` (`0..1`, default `0`, `ctl::ORG_DRUMS`, UI: `dDrums`).*
Upgrades `sdSnare`, `sdHat`, `sdClap`, `sdPerc`, and `sdSweep` (drop crash).
At `0`, every drum is bit-exact legacy. Note: `sdKick` is intentionally left
untouched (the bass/kick sub pocket is already dialed in and protected).

#### 4A. `sdSnare` → Strike-Position & Snare-Wire Physics
1. **Strike-position modal round-robin:**
   Draw `pos = Rand(0.15, 0.45)` per hit. Perturb the 4 rim/shell mode
   frequencies `[437, 911, 1733, 2690]` by `1 + Rand(-0.015, 0.015)` and
   weight them by `0.55 + 0.45 * sin((j + 1) * pi * pos).abs`. Every single
   rimshot and ghost tap sounds subtly unique — like a drummer's stick
   moving 1 cm across the head!
2. **Velocity-coupled drumhead pitch & attack:**
   Hard hits (`amp` / velocity high) bend the body sine down from a higher
   starting pitch (`235 -> 270 Hz` dropping to `175 Hz` in `40 ms`), while
   ghost notes stay rounder and darker.
3. **Delayed snare-wire rattle envelope:**
   On real snares, the metal wires under the bottom head engage **2–3 ms
   after** the top-head stick strike and rattle nonlinearly as they settle:
   - Wire envelope: `Env([0, 0, 1, 0.35, 0], [0.0025, 0.004, decay * 0.35, decay * 0.85], [0, 2, -2, -4])`.
   - Dual-band wire resonance: crisp wire body (`BPF 1900 Hz, rq 0.45`) +
     metallic wire sizzle (`HPF 5200 Hz`, softly amplitude-modulated by a
     subtle `180 Hz` damped buzz for the first `25 ms` — the unmistakable
     sound of steel snares buzzing against resonant Mylar!).
   - Slight stereo width on the wire sizzle (`L`/`R` independent noise
     streams at ±12% side energy) while keeping the stick/body dead center.

#### 4B. `sdHat` → Free-Phase Bronze Shimmer Hat & Ride
1. **Free-running phases & micro-jitter:**
   Randomize starting phase of all 6 metallic oscillators per hit + micro-
   jitter decay (`±7%`) and pitch (`±1%`). Immediately kills the mechanical
   16th-note machine-gun artifact!
2. **Inharmonic FM bronze shimmer (acoustic & ride):**
   When `machine < 1` and `organic < 1`, blend in **3 pairs of 2-op
   inharmonic FM bronze sines** (`[587, 830]`, `[1140, 1974]`, `[2310, 3765]`
   scaled by `tune`, FM index `2.8` decaying fast on attack -> `0.9` in
   tail). On rides (`ring > 0.3`), add a subtle **bronze bell ping**
   (`f_bell = 2950 * tune`, `Env.perc(0.001, 0.09)`) + wooden stick-tip
   click (`BPF(WhiteNoise, 4200, 0.3) * Env.perc(0.0003, 0.003)`).
   Result: rides actually shimmer like hammered B20 bronze instead of
   band-passed square waves!
3. **Velocity-coupled brightness:**
   Louder hits open the top LPF (`+35%` brighter on accents, darker on soft
   ghosts).

#### 4C. `sdClap` → Multi-Hand Micro-Scatter Clap
Legacy fires 3 identical-spectrum bursts at rigid `0, 8, 16, 24 ms`.
Upgrade (`org > 0`):
1. **Human 4-hand arrival scatter:** Per hit, draw staggered onset delays:
   `t1 = 0`, `t2 = Rand(0.006, 0.011)`, `t3 = t2 + Rand(0.006, 0.011)`,
   `t4 = t3 + Rand(0.005, 0.010)` (with tail starting at `t4 + 0.003`).
2. **Per-hand tonal & spatial identity:** Give bursts 1–4 slightly
   different bandpass centers (`1050, 1320, 1580, 1220 Hz` × `dark`) and
   subtle L/R balance offsets — sounds like real hands in a room!
3. **Palm-cup low-mid warmth:** Add a brief `680 Hz` bandpass thump
   (`Env.perc(0.001, 0.016) * 0.28`, strictly above the `400 Hz` HPF) so
   claps have fleshy weight instead of brittle hiss.

#### 4D. `sdPerc` → Multi-Grain Bead Shaker & Hollow-Shell Congas
1. **4-grain bead-slide shaker (`shake > 0`):**
   Replace the single `Env.perc(0.004, 0.05)` white-noise puff with **4
   overlapping micro-grains** spaced `0, 7, 15, 24 ms` apart (jittered ±2 ms
   per hit), each with its own short `18–26 ms` envelope and slightly
   rising/falling bandpass center (`4800, 6200, 7400, 5600 Hz`) — mimics
   actual seeds/beads cascading inside a shaker!
2. **Hollow wooden conga shell (`shake == 0`, `mode == 0`):**
   Add a resonant wooden shell mode (`BPF(PinkNoise * hit, 245 * (1 - deep * 0.2), 0.18)`
   + damped shell cosine at `f * 1.18` decaying faster than the skin),
   per-hit strike-position modal weighting on `[1.59, 2.14, 2.65]`, and
   velocity-coupled skin pitch bend (`0.25..0.52` pitch sweep scaling with
   `slap`/velocity). Strict `HPF @ 140 Hz`.

#### 4E. `sdSweep` (Drop-Impact Crash) → Bronze Cymbal Splash
When `fall > 0.5` and `impact > 0` (drop crashes and break crashes):
- Layer 4 inharmonic damped FM bronze partials (`[1420, 2180, 3490, 5320]`
  Hz, decaying over `0.45–0.85 s` with stereo spread) underneath the
  existing `HPF(WhiteNoise, 4500)` splash, band-limited above `600 Hz` and
  gain-matched so the crash blooms like real bronze rather than raw hiss!

---

## 4. Phase 2 Creative Frontier (Optional Later — Not in Batches 1–4)

`spacedub` already compiles Faust `.dsp` files to both SuperCollider
(`scripts/build-dsp.sh`) and Rust (`web/build-faust.sh`) for `SdSpring` and
`SdChamber`. Batches 1–4 deliberately avoid Faust so they ship quickly with
zero plugin-recompilation friction.

If Eli loves Batches 1–4 and wants to push physical modeling even further
later, Faust single-sample feedback unlocks two extraordinary additions:
1. **True Waveguide Bowed String / Dub Cello / Erhu (`SdBow.dsp`)** —
   stick-slip bow-hair friction table (`bowTable`) coupled to a fractional
   delay waveguide string + body filter. Unmatched emotional weight in a dub
   breakdown.
2. **True Nonlinear Jet-Delay Flute / Trumpet Bore (`SdPipe.dsp`)** —
   authentic overblowing, embouchure breath chaos, and acoustic multiphonics
   at arbitrary pitch up to Nyquist.

Do **not** build these until Eli has heard Batches 1–4 and asked for more.

---

## 5. Offline Listening Pass & Curated Preset Retrofit Strategy

### 5.1 Offline A/B Renders First (Follow `MORE_BASS.md` Discipline)
Before touching a wide set of presets, render **matched 45–60 second A/B
comparisons** into `renders/next-gen-sounds/` (gitignored — never commit
renders!) using `spacedub-cli render` at identical `--unix`, `--bar`,
`--seed`, and bass/master settings:

| Comparison Pair | Preset | What Isolates the Change |
| --- | --- | --- |
| `dub-plate-old.wav` vs `dub-plate-reed.wav` | `dub plate` | Legacy mellow melodica + horn + skank vs. `x_lead_voice: 0.2` (Dub Reed) + `x_lead_feel: 0.7` + `x_warm_crunch: 0.8` + `x_organic_vox: 0.8` + `x_organic_keys: 0.7` + `x_organic_drums: 0.7` |
| `steppers-old.wav` vs `steppers-flute.wav` | `steppers` | Legacy vs. `x_lead_voice: 0.45` (Dub Flute) + `x_lead_feel: 0.75` + `x_organic_drums: 0.8` |
| `zion-old.wav` vs `zion-mallet.wav` | `zion orbit` | Legacy vs. `x_lead_voice: 0.7` (Modal Mallet) + `x_organic_keys: 0.85` (Living Pad) + `x_organic_vox: 0.85` (Klatt Sigh + Evolving Drone) |
| `lovers-old.wav` vs `lovers-kora.wav` | `lovers rock` | Legacy vs. `x_lead_voice: 0.95` (Dub Kora) + `x_organic_keys: 0.85` (Suitcase Rhodes + Piano + Skank) + `x_organic_vox: 0.8` (Dub Horn) |
| `piano-house-old.wav` vs `piano-house-new.wav` | `piano house` | Legacy toy piano + rigid clap vs. `x_organic_keys: 0.9` + `x_organic_drums: 0.85` + `x_warm_crunch: 0.7` |
| `chill-hh-old.wav` vs `chill-hh-new.wav` | `chill hip hop` | Legacy vs. `x_warm_crunch: 0.9` + `x_organic_keys: 0.85` + `x_organic_drums: 0.8` |

### 5.2 Preset Retrofit Plan (Batch 5 — After All 4 Batches Pass Parity & Safety)
Respecting `AGENTS.md` and `STATE.md`:
- **NEVER touch `e1.yaml`** (Eli's untouched starting tuning).
- **Keep `plain.yaml` at `0`** for all new dials (the test suite's baseline).
- Use `scripts/set-preset.py` with clear header comments naming which dial at
  `0` restores the previous sound, and add a complete listening guide to
  [`docs/LISTENING.md`](docs/LISTENING.md).

Recommended preset-family mapping (preserving each genre's soul while
giving every genre a distinct, non-mechanical lead & organic signature):

| Preset Family | `x_lead_voice` | `x_lead_feel` | `x_warm_crunch` | `x_organic_vox` | `x_organic_keys` | `x_organic_drums` |
| --- | --- | --- | --- | --- | --- | --- |
| **Roots dub** (`dub plate`, `black ark`, `space echo`, `call and answer`, `melodic`, `phrygian`, `odd time`) | `0.2` (Dub Reed) | `0.7` | `0.75` | `0.8` | `0.75` | `0.75` |
| **Steppers & nyabinghi** (`steppers`, `nyabinghi`, `lovers rock`) | `0.45` (Dub Flute) on `steppers`/`nyabinghi`; `0.95` (Dub Kora) on `lovers rock` | `0.75` | `0.8` | `0.85` | `0.85` | `0.8` |
| **Deep / ambient / psy dub** (`zion orbit`, `ambient dub`, `ghost room`, `deep night`, `psydub`, `biokinetics`, `berlin chord`, `broken pole`) | `0.7` (Modal Mallet — Kalimba/Marimba) | `0.6` | `0.85` | `0.85` | `0.85` | `0.6` |
| **Downtempo & hip hop** (`chill hip hop`, `hip hop`, `trip hop`) | `0.45` (Dub Flute) on `chill hip hop`/`trip hop`; `0.7` (Modal Mallet) on `hip hop` | `0.7` | `0.85` | `0.7` | `0.85` | `0.8` |
| **House, garage & disco** (`piano house`, `deep house`, `dub disco`, `ukg bounce`, `amapiano`, `tech house`, `club 128`) | `0.7` (Modal Mallet) where visitor is up | `0.5` | `0.7` | `0.7` | `0.85` | `0.8` |
| **Jungle, DnB & jazz techno** (`jungle dub`, `ragga jungle`, `liquid`, `atmo dnb`, `jazz techno`) | `0.45` (Dub Flute) on `liquid`/`jazz techno`; `0.2` (Dub Reed) on `jungle dub`/`ragga jungle` | `0.65` | `0.65` | `0.75` | `0.8` | `0.7` |
| **Harsh / machine / industrial** (`digital dub`, `electro`, `grime`, `dubstep`, `acid warehouse`, `darkpsy`, `forest psy`, `techno`, `dark rumble`, `footwork`) | Keep `0.0` or `0.7` (Modal Mallet) | `0.4` | `0.35` (keep bite!) | `0.6` | `0.45` | `0.35` (keep machine snap!) |

*(Remember: `x_lead_feel > 0` moves notes on presets where `x_melodica > 0`
or `x_horn > 0`, so any `sc_perf_N` fixture for a retrofitted preset must be
re-posted from the dev SC engine via `scripts/dev-post.py`, while first
verifying the old fixture passes with `x_lead_feel=0`! Pure desk dials
`x_warm_crunch`, `x_lead_voice`, `x_organic_vox`, `x_organic_keys`,
`x_organic_drums` move ZERO fixtures!)*

---

## 6. Builder Rollout Order, File Map & Verification Checklist

### Files Touched per Batch
- **SuperCollider:** `engine/band.scd`, `engine/desk.scd`, `engine/seq.scd` (Batch 1C + Batch 3C/3D if needed)
- **Rust core:** `web/crates/spacedub-core/src/events.rs`, `params.rs`, `controller.rs`, `dsp/band.rs`, `dsp/engine.rs`, `music/seq.rs`
- **Both UIs:** `panel/static/index.html`, `web/app/index.html` (`panel/static/board.js` auto-discovers `ctl()` entries in `dTone`, `dVisit`, `dChords`, `dDrums`)
- **Tests:** `web/crates/spacedub-core/tests/next_gen_sounds.rs` (new test file covering all 4 batches), `tests/safety.rs`, `tests/parity.rs` (for `x_lead_feel` cases)
- **Docs:** `spec.md` (new section under §6 in the same commit as each batch), `docs/LISTENING.md` (new listening prompts & questions), `STATE.md` (overwrite "Now")

### Commit-by-Commit Plan
1. **Commit 1 — Batch 1 (`x_warm_crunch`, `x_lead_voice`, `x_lead_feel`):**
   - Implement `warmCrunchFn` in SC & Rust; wire to tonal voices.
   - Implement all 4 physical-model lead voices inside `sdMelodica` / `band.rs::Melodica`; bump `Band::melodica` & `Band::horn` pools to `6`.
   - Add `x_lead_feel` phrasing/legato/ornaments in `seq.scd` & `seq.rs` (dedicated PRNG salt `3719`).
   - Add `x_lead_voice` to `stSnap` in `desk.scd` & `controller.rs`.
   - Add UI controls in both `index.html` files.
   - Verify:
     - All existing fixtures pass unchanged with dials at `0`.
     - `scripts/dev-compare.py` solo-strip comparison on `melodica` for each of the 4 `x_lead_voice` modes: SC and Rust agree within **≤ 1.2 dB** in every band, `< 160 Hz` is **< −60 dBFS**, and each mode matches legacy `sdMelodica` (`mellow = 0.7`) within ±1.0 dB.
     - New parity fixture for `x_lead_feel = 0.8` on `dub plate` matched byte-for-byte between dev SC and Rust.
     - `cargo test --release`, `web/build-web.sh`, `node web/test/smoke.mjs 30`, silent `node web/test/browser.mjs`.
   - Update `spec.md` & `STATE.md`; commit & push.

2. **Commit 2 — Batch 2 (`x_organic_vox`):**
   - Upgrade `sdHorn`, `sdSigh`, `sdVox`, `sdSiren`, `sdDrone` in SC & Rust behind `x_organic_vox`.
   - Solo-strip SC vs. Rust comparison via `scripts/dev-compare.py` for all 5 voices (`≤ 1.5 dB` band parity, `< 130/180 Hz` strictly clean, peak/RMS matched within ±1.0 dB).
   - Run `cargo test --release`, `smoke.mjs 30`, silent `browser.mjs`.
   - Update `spec.md` & `STATE.md`; commit & push.

3. **Commit 3 — Batch 3 (`x_organic_keys`):**
   - Upgrade `sdPiano`, `sdStab`, `sdSkank`, `sdOrgan` (bubble + spectral `x_pad`), `sdSuper` in SC & Rust behind `x_organic_keys`.
   - Solo-strip SC vs. Rust comparison on `stab`, `skank`, `organ` (both bubble and `x_pad`), and `piano`. Verify `cut_short() == 0` under busy `piano house` + `melodic techno` arpeggio + pad.
   - Run `cargo test --release`, `smoke.mjs 30`, silent `browser.mjs`.
   - Update `spec.md` & `STATE.md`; commit & push.

4. **Commit 4 — Batch 4 (`x_organic_drums`):**
   - Upgrade `sdSnare`, `sdHat` (hat & ride), `sdClap`, `sdPerc` (congas & 4-grain shaker), `sdSweep` (drop crash) in SC & Rust behind `x_organic_drums`.
   - Solo-strip SC vs. Rust comparison on `snare`, `hat`, `perc`, `sigh` (crash).
   - Run `scripts/check-safety.py` on the dev SC engine (with all 6 new dials at `1.0` alongside loud presets) AND `tests/safety.rs` (44.1, 48, 96 kHz): verify `< 25 Hz` untouched, `< 160 Hz` at or under ceiling, peaks `<= -1.0 dBFS`, clean silence on Stop.
   - Check `node web/test/smoke.mjs 30 x_warm_crunch=1 x_lead_voice=0.7 x_lead_feel=1 x_organic_vox=1 x_organic_keys=1 x_organic_drums=1` stays `< 15%` audio-thread CPU.
   - Update `spec.md` & `STATE.md`; commit & push.

5. **Commit 5 — Offline A/B Renders, Preset Retrofit & Listening Guide:**
   - Generate the 6 A/B comparison pairs into `renders/next-gen-sounds/` (gitignored) for Eli's first offline listen.
   - Apply the measured preset retrofit (excluding `e1.yaml` and `plain.yaml`) via `scripts/set-preset.py`; re-post any affected `sc_perf_N` fixtures from the dev engine (only where `x_lead_feel > 0` moved notes on a preset with active visitors).
   - Add clear listening starting points and targeted ear questions to `docs/LISTENING.md`:
     1. Which of the 4 `x_lead_voice` models (Dub Reed, Dub Flute, Modal Mallet, Dub Kora) feels most alive and least cheesy, and which presets want which?
     2. Does `x_warm_crunch` clean up the buzzy tail fizz on chords/piano/melodica while keeping enough analog grit?
     3. Does `x_lead_feel` make the melodica & horn feel played by a human rather than triggered by a grid?
     4. Does `x_organic_vox` make the horn sound like a real horn section and the sigh/vox feel haunting instead of buzzy?
     5. On `piano house`, `lovers rock`, and `atmo dnb`, does `x_organic_keys` fix the "toy piano" and "organ left on" complaints?
     6. On `hip hop`, `steppers`, and `jungle dub`, does `x_organic_drums` kill the machine-gun hats and robotic claps without losing snap?
   - Run full `cargo test --release --no-fail-fast`, `web/build-web.sh`, silent `browser.mjs`.
   - Note in `STATE.md` that the live SC engine must be restarted before Eli saves any preset from it (otherwise a save drops the 6 new dials).
   - Commit & push.

---

## 7. Source review before build (2026-12-30)

This review covered the current code and test harnesses. The causes of the
reported sounds and the proposed level, spectrum and CPU targets still need
offline measurements. Eli's listening notes record the questions about the
melodica, piano and pad. They do not establish the DSP causes.

1. **Correct the crunch diagnosis and define the warm dial at zero Crunch.**
   The wet mix reaches 100% at internal `crunch = 0.25`, but the quantizer
   step there is about `1/1288`. It reaches `1/40` at internal `1.0`
   (about 6.3 bits over `[-1, 1]`). Melodica, horn, vox and acid receive
   half strength. `dub plate` and `steppers` save `feel_crunch: 0.4`, so
   their lead and horn are 80% wet at those saved settings. Quiet tails
   can still use very few steps. Treat crunch as one hypothesis alongside
   the uncrunched voice, and measure a held note and its tail separately.
   Give `x_warm_crunch` an explicit dry endpoint at `feel_crunch = 0`
   if its job is to change the *kind* of grit. The proposed expression
   still applies `tanh` and a 14 kHz low-pass there, and it reduces the
   legacy crunch twice during the blend. Saturation can also alias. Decide
   explicitly that the acid voices keep their existing grit, or include
   them in scope. See [`engine/band.scd`](engine/band.scd#L76).

2. **Use the legacy signals as the actual comparison.** The horn already
   opens its filter with a breath envelope and has a scoop, delayed
   vibrato and a final fall. The drone already has stereo pitch drift,
   and the stab, sigh, clap and sweep already have stereo sources. The
   clap has three short bursts followed by a separate tail at 24 ms.
   Snares and claps already use gain before `tanh`, and lead note levels
   already vary inside a phrase. The proposed changes add different
   motion and articulation. Measure them against these existing features.
   Treat alternating formant polarity as a voicing choice and check the
   summed response and vowel sweep. The signs alone cannot guarantee the
   intended response. See [`engine/band.scd`](engine/band.scd) and
   [`engine/seq.scd`](engine/seq.scd#L357).

3. **Branch outside the legacy SC graph.** An audio-rate `Select` or a
   crossfade inside one SynthDef still runs both inputs. Choose the legacy
   or upgraded SynthDef in `band.note` if zero at rest must preserve the
   old graph, lifetime and CPU cost. Freeze the settings for that note at
   the same dispatch point in both engines. In Rust, allocate delay and
   pluck storage before processing audio and keep new RNG draws out of the
   legacy path, including during pool construction. `cx.rng` is shared
   across voices, including bass and kick noise. Use an independent stream
   for added variation if comparisons need the other voices' noise to stay
   fixed. Check zero-setting audio within each engine alongside event parity.
   See [`engine/band.scd`](engine/band.scd#L869),
   [`dsp/engine.rs`](web/crates/spacedub-core/src/dsp/engine.rs#L185) and
   [`dsp/band.rs`](web/crates/spacedub-core/src/dsp/band.rs#L2775).

4. **Specify how phrasing reaches the instrument.** Batch 1 needs to say
   which slide and slur behavior the legacy melodica and horn use before
   Batch 2. Their current SynthDefs have no such inputs. For mallet and
   kora, define how breath phrasing affects struck and plucked attacks.
   A fresh note with a glide and reduced transient is a retriggered slur.
   Decide whether that is the intended result. Carry the motif's `e[3]`
   as velocity before `band_trim`. Chord and drum models that need velocity
   also need a defined pre-trim source. Give reused slots lead-specific
   aliases and teach `parity.rs` to read any new argument names such as
   `vel` and `slur`. Emit the new sequencer args only on the opt-in path if
   old fixture text must stay identical. Keep the final-lap omissions and
   horn fall, and choose the previous note from the notes actually played.
   Schedule grace notes early enough to make their deadline. A 45–65 ms
   pickup plus rubato can exceed the 50 ms lead time at a late tick. Test
   start, skip, reveal boundaries and `timeOf` under tempo changes.
   See [`engine/seq.scd`](engine/seq.scd#L444),
   [`music/seq.rs`](web/crates/spacedub-core/src/music/seq.rs#L764) and
   [`tests/parity.rs`](web/crates/spacedub-core/tests/parity.rs#L572).

5. **Spell out the control behavior and fixture scope.** Add `x_lead_feel`
   to both dial-kind lists (`kindRiddim` and `KIND_RIDDIM`). `stSnap` and
   `ST_SNAP` only govern station interpolation. `ctl()` creates a continuous
   slider and the board mirrors it as a knob. A five-choice picker needs
   named choices and board support in both views. Keep the preset value
   mapping consistent across both engines and the UI. Desk-only DSP dials
   can leave event fixtures unchanged when read after the trace point.
   Sequencer-side velocity, strum order or pad-role arguments can change
   `PERF` even when pitch and onset stay put. The Rust parity test compares
   timestamps and argument values with tolerances. Use the SC fixture text
   for byte-for-byte checks of old cases, then add a matching Rust passage
   that actually exercises each new phrasing argument.
   See [`engine/desk.scd`](engine/desk.scd#L1260),
   [`panel/static/index.html`](panel/static/index.html#L910) and
   [`tests/parity.rs`](web/crates/spacedub-core/tests/parity.rs#L672).

6. **Cover both routes for pads and shakers.** `x_pad` uses `sdOrgan` and
   can move its entire share to `sdSuper` (`superPad`) at `x_super = 1`.
   It can hold for one to four bars, and `sdOrgan` takes three chord
   tones. Test the organ bubble and both pad paths. Likewise,
   `x_shaker` plays `sdHat` with `organic = 1`. The `sdPerc` `shake > 0`
   upgrade reaches the visitor's shaker. If the main shaker should get
   beads too, explicitly wire and test that path. Define the hat's bronze
   blend against the existing `x_kit`, `organic` and ride controls, and
   keep the crash layer proportional to `impact`.
   See [`engine/seq.scd`](engine/seq.scd#L1732) and
   [`engine/seq.scd`](engine/seq.scd#L1846).

7. **Check the actual DSP primitives and register limits.** SC's band-limited
   `Saw` and `Pulse` have no initial-phase input. Use a phase-capable
   band-limited design or a delayed onset with the intended latency in both
   engines. The Rust UGens supply fractional `Delay` and `Pluck`, with no
   reusable `CombC` type in that module. Use the existing delay primitive
   for the flute's comb and size storage for the supported pitch range.
   Fade out high modes near Nyquist, especially the mallet's `21×` mode
   and the keys' upper partials. A low-pass after synthesis cannot remove
   an alias already folded into the passband. Damped cosines and noise
   excitation avoid the documented single-impulse `Ringz` discrepancy.
   The proposed dB tolerances still need to be measured.
   See [`dsp/ugens.rs`](web/crates/spacedub-core/src/dsp/ugens.rs#L625).

8. **Verify the new audio paths directly.** `dev-compare.py` captures a
   preset passage near bar 12 with the conductor off. Its strip is shared
   in several cases (`melodica`/vox, `stab`/piano/supersaw, `snare`/clap,
   `sigh`/sweep). Add deterministic voice triggers or select and verify
   passages containing the intended notes. Take matched onset, body and
   tail windows across several hits and report peak, RMS, stereo and low
   bands. Compare parity above a measurement floor and check leakage below
   it separately. The smoke script reports host WASM timing and does not
   assert 15% or prove a branch ran. Use verified busy passages, run each
   lead mode, check missed audio deadlines and measure `cut_short()` as
   the counter's change during each stress case. The stock safety scripts
   also need explicit new-voice coverage. Exercise the upgraded paths at
   44.1, 48 and 96 kHz in Rust, include sends and drum bus in full mixes,
   and check the existing low-band and limiter limits plus post-Stop decay
   on the private dev engine and offline. Keep the master protection settings.
   See [`scripts/dev-compare.py`](scripts/dev-compare.py),
   [`web/test/smoke.mjs`](web/test/smoke.mjs) and
   [`tests/safety.rs`](web/crates/spacedub-core/tests/safety.rs).

9. **Give Eli isolated A/Bs before the preset retrofit.** The listed
   multi-dial pairs compare complete treatments. Add single-dial pairs
   for diagnosis and match `--tz`, `--sr`, conductor state and Between
   tracks as well as the seed, bar and gain. Verify that each intended
   voice actually appears. Stock `zion orbit` has `x_pad` at zero, so use
   the same explicit pad override on both sides or use `atmo dnb` for that
   comparison. Stock `chill hip hop` has `x_melodica: 0`. Its `x_horn: 0.15`
   alone does not schedule an automatic answer. A flute there needs an
   audition that explicitly enables the visitor. Let the listening decision
   resolve the ordering conflict between the introduction and Commit 5.
   See [`config/presets`](config/presets) and
   [`music/conductor.rs`](web/crates/spacedub-core/src/music/conductor.rs#L862).

The optional Faust section also has a file-map correction. SC uses the
installed `SdSpring` plugin and calls `JPverb` for the chamber. The browser
build generates Rust for `SdSpring` and `SdChamber`. The existing SC install
script expects a matching `.sc` class file for every `.dsp`, and the repo
has one only for `SdSpring`. Phase 2 would need explicit build and install
wiring. See [`scripts/build-dsp.sh`](scripts/build-dsp.sh),
[`web/build-faust.sh`](web/build-faust.sh) and
[`engine/desk.scd`](engine/desk.scd#L371).
