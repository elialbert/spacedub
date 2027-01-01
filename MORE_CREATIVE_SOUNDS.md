# More Creative Sounds — Pushing the Envelope Spec

> **Bug to fix first (from `4b24b16`):** In `engine/seq.scd` lines 2299–2302
> (the `x_drop_gap` pre-drop cue switch), `++ clapKit` was accidentally placed
> inside `chordHz.(riddim[\chords][0], 55, 4 ++ clapKit)` on `cueKind == 3`
> instead of on the `note.(\clap, ...)` call on `cueKind == 2` above it. That
> throws `Message '++' not understood` (`Integer ++ Array`) in `sclang` on
> `cueKind == 3`, and leaves the SuperCollider pre-drop clap out of parity with
> Rust (`web/crates/spacedub-core/src/music/seq.rs:3260`). Move `++ clapKit`
> from line 2302 up to line 2299 before building anything below.

Written 2026-12-31 after auditing every commit of the day (`01a1fc1` through
`4b24b16`) alongside [`ab/THESES.md`](ab/THESES.md), [`STATE.md`](STATE.md),
[`spec.md`](spec.md), [`NEXT_GEN_SOUNDS.md`](NEXT_GEN_SOUNDS.md), and the
dual-engine synthesis code in `engine/` and `web/crates/spacedub-core/src/`.

This is a **playground-first, swing-for-the-fences specification**. The goal
is to break out of safe incremental tweaks and build genuinely surprising,
tactile, weird, hypnotic, and emotionally dramatic sound design across
synthesis, Eli's voice recordings, stereo space, desk cross-modulation, and
track storytelling. Everything lives behind zero-at-rest dials so we can
audition wild ideas through `/ab` and offline renders, keep the lightning in
a bottle, and ruthlessly shoot down anything that sounds cheesy or annoying.

---

## 1. Honest Diagnosis of Today's Commits (2026-12-31)

Today's 40 commits did real, useful work — settling A/B answers, killing the
techno click and ducked chamber tail, fixing the station parity bug, getting
Wander live across 57 presets, tuning Eli's mic slices by autocorrelation
(`43ccfa8`), adding Brazilian syncopated rhythms (`0abcb24`), and ditching
cheesy handclaps (`4b24b16`).

But looking at the *new sound ideas* built today (`a81620f` → `4b24b16`),
every single one stopped right at the doorstep of something exciting:

| What was built today | Commits | Why it stayed safe instead of pushing the envelope |
| --- | --- | --- |
| **Six synth leads + Rough lead** (`x_lead_synth`, `x_lead_rough`) | `a81620f`, `58eb7a2`, `cb0957e`, `4c07243` | Textbook Synthesis 101 (2-saw, PWM square, 2-op DX brass, `SyncSaw`, folded sine, ring-mod square) with a generic distortion/crush/Haas pedal (`roughFn`) bolted onto the end. Worse, **all six still play the exact same 2-bar minor-pentatonic `motifOf` melody with a `5.2 Hz` sine vibrato**. Eli's reaction said it all: *"don't like the others"*, *"meh still not it"*, *"keep going too. rougher. wider. more."* |
| **The voice as an instrument** (`x_mic_inst`, `x_mic_brazil`) | `cd38d46`, `27ae09c`, `58eb7a2`, `926f09b`, `43ccfa8`, `0abcb24` | Today's brightest creative spark — Eli lit up when his pitched voice locked into Brazilian rhythms. Yet it still picks **one single slice** for 32 bars straight and pitches it across 5 pentatonic steps through a static per-note phaser. No multi-syllable collages, no reverse suction, no ratchets, no granular vocal synthesis, no harmonies, and **Eli's explicit *"what if it was that vocoder as instrument idea"* was never actually built**. |
| **Spread** (`x_spread`) | `cb0957e`, `4b24b16` | Ten static `Pan2` constants (`hat +0.8, stab -0.7, ...`) frozen for the entire track. Stereo in dub, techno, and psychedelic bass isn't "park the hat on the right" — it's **motion, dry-left/wet-right throws, ping-pong echoes, spectral unraveling, and mono-to-wide drop contrast**. |
| **Sitting out** (`x_sit_out`) | `4c07243` | Reused `recede` at `-40 dB` on 6 voice combos, and the conductor's drop-clearing passes deleted most of them anyway (leaving ~3 gentle fades per track). Eli asked to *"extend and expand the story part of the codebase. do more with dropping in and out, bringing in this new voice instrument / other instruments, more with volume."* |
| **Now and then** (`x_some_clap`, `x_some_shaker`, `x_some_clave`) | `2aed71d`, `0abcb24`, `4b24b16` | Per-track coin flips for three vanilla percussion parts — safe variety, zero surprise. |
| **Wander (7 → 10 dials)** | `01a1fc1`, `0abcb24` | Great foundation, and Eli loved it ("emphatic yes"), but moving existing knobs around doesn't invent new sonic worlds. |

### The Untapped Superpowers Already Sitting in the Repo
`spacedub` already has rare raw ingredients most generative music engines
can only dream of:
1. **Real human voice recordings (`recordings/`) with dual-engine loud-spot
   detection (`clipSpots`) and autocorrelation pitch detection (`clipF0`)**.
2. **An 18-band channel vocoder (`sdNews` / `News`)** currently used *only*
   for spoken news headlines.
3. **A full dub mixing desk with cross-routable audio feedback (`fbBus`), a
   Faust physical spring (`SdSpring`), a granular freeze-and-shift cloud
   (`sdCloud`), a Hilbert frequency shifter (`echo.shift_hz`), a key-tracked
   comb tunnel (`sdTunnel`), and a ring modulator (`sdRingMod`)** — almost all
   wired as passive static washes instead of rhythmic, reactive, cross-modulated
   instruments.
4. **An `/ab` audition loop** built specifically to throw weird clips at Eli's
   ears and shoot down duds fast.

### Creative North Star (What Eli's Taste Keeps Pointing Toward)
- **Hypnotic, not repetitive:** driving pockets that subtly evolve and twist
  without losing the trance.
- **Physical, sculptural, weird — never plastic or cheesy:** raw feedback,
  real acoustics, mangled human voice, resonant metal, dub pressure. Zero
  cheesy GM vibrato, zero EDM cheese risers, zero realistic handclap spam.
- **Contrast creates weight:** dead-dry vs. cavernous, mono tunnel vision vs.
  wide explosion, solo spotlight vs. full band, clean sub vs. ugly tearing mids.
- **Out-there ideas welcome:** every feature below includes a **Wildness**
  rating and an honest **"How it could sound bad"** note so we know exactly
  what to listen for and cut if it misses.

---

## 2. Architectural & Safety Guardrails

Wild sound design only works here because the safety net is rock solid. Every
batch below obeys these non-negotiable rules:

1. **Subwoofer protection is sacred.**
   - Never touch `config/safety.yaml`, `safety.rs`, the 35 Hz 6th-order
     Butterworth subsonic filter, the 100 Hz mono split, the −9 dBFS sub RMS
     ceiling, the −1 dBFS peak limiter, or the D1 (36.7 Hz) lowest bass root.
   - Every nonlinear, FM, wavefolded, ring-modulated, frequency-shifted,
     resonated, or time-stretched upper voice/effect MUST end with
     `LeakDC(..., 0.9995)` and a **24 dB/oct HPF (two cascaded `HPF`s)** at
     **≥ 160–220 Hz** (300 Hz for high-band FX, 48 dB/oct after ring modulation).
   - Every new feedback loop (ping-pong echo, chord resonator, stutter buffer,
     bowed-metal combs) must have hard-capped gain (`< 0.85`, soft-clipped with
     `.tanh`) and deterministic decay to silence on Stop.
   - Peak and RMS levels of every new voice/FX are matched against existing
     strips before any A/B clip is rendered (`spacedub-cli` + `scripts/dev-compare.py`).
2. **Dual-engine parity (`engine/*.scd` + `web/crates/spacedub-core/src/`).**
   - Every algorithm below is built strictly from primitives present in BOTH
     engines (`SinOsc`, `SinOscFB` — 1-line single-sample phase feedback in
     Rust, `Saw`, `Pulse`, `SyncSaw`, `WhiteNoise`, `PinkNoise`, `LFNoise1/2`,
     `RLPF`, `BPF`, `LPF`, `HPF`, `SOS`, `FOS`, `CombC`, `DelayC`, `AllpassN`,
     `Amplitude`, `EnvGen`, `BufRd`/`BufWr`/`GrainBuf`).
   - **No `LocalIn`/`LocalOut` for pitched waveguides** (64-sample block floor)
     and **never feed `Impulse.ar(0)` into `Ringz`** (use enveloped noise
     bursts or damped cosines).
   - New dials follow `AGENTS.md`: one line in `config/dials.tsv`, `d.dial(...)`
     in `params.rs`, `deskAdd` in `.scd`, one line in `panel/static/dials.js`.
3. **Zero at rest & independent PRNGs.**
   - Every new dial rests at `0` (bit-exact identical audio, dumps, and
     passages at rest).
   - Every new generative choice draws from its own PRNG salt (`seedMix(seed,
     <fresh_prime>)`), never perturbing existing draws.
   - Every new desk-level DSP synth pauses itself (`PauseSelf.kr` in SC) and
     short-circuits (`if mix <= 1e-4 { return; }` in Rust) at `0` to keep
     browser AudioWorklet load `< 15%` in `web/test/smoke.mjs 30`.
4. **Privacy.**
   - Family mic recordings and headline texts stay strictly out of the repo,
     logs, and committed renders. Offline A/B clips using `--mic` live only in
     local `ab/clips/` (gitignored).

---

## 3. Batch 1 — The Voice Lab & Live Cross-Synthesis

> **Why first:** Today's highest-energy breakthroughs were Eli's pitched voice
> instrument (`x_mic_inst`) and his unbuilt request for *"that vocoder as
> instrument idea."* This batch turns human voice and cross-synthesis into
> `spacedub`'s unmistakable signature.

### 1A. Multi-Slice Vocal Collage & Micro-Mutations (`x_mic_collage`)
*Wildness: Medium-High · Lineage: Burial, Overmono, Four Tet, DJ Rashad, Lee Perry.*

**Problem today:** `x_mic_inst` locks onto **one** loud spot from **one**
recording for 32 bars and just plays a 5-note pentatonic scale on it.

**Design:**
- When `x_mic_collage > 0` (acting on top of `x_mic_inst`, or standalone if
  `x_mic_inst > 0`), the sequencer builds a **4-slot vocal kit** per 16-bar
  section from `clipSpots` across up to 2–3 recordings:
  - **Slot 0 (Anchor Vowel):** the strongest pitched spot (`clipF0 > 0`), tuned
    to the riddim's root/pentatonic as today.
  - **Slot 1 (Percussive Syllable / Consonant):** a short, bright, unpitched or
    steep-attack spot (`dur: 0.35–0.65 * stepDur`, `tone: +0.5`, snapped 2 ms
    attack/15 ms release) used as rhythmic vocal percussion on offbeat 16ths.
  - **Slot 2 (Reverse Suction):** a pitched or breathy spot played **backwards**
    (`rate < 0`, `dur: 2–3 * stepDur`), placed to end right on beat 2 or beat 4
    so the voice physically *sucks into* the snare hit!
  - **Slot 3 (Answer / Call Syllable):** a second pitched spot from another
    place/recording, transposed by a fifth or octave for bar 3–4 call-and-response.
- **Per-hit micro-mutations** (probability scaled by `x_mic_collage`, own PRNG
  salt `439`):
  - **Ratchet stutter** (15% of phrase-end hits): fires 3 or 4 micro-slices at
    1/32nd or 1/24th (triplet) spacing, rising in level and panning L → C → R.
  - **Tape-stop droop** (20% of held phrase-end notes): `rate` glides down
    exponentially by `-3` to `-7` semitones over the last 40% of the note
    (`XLine.kr` on `PlayBuf` rate in SC; exponential step ramp in Rust `MicPlay`).
  - **Spatial hop:** each slot gets its own stereo pocket (`-0.65, +0.55, -0.35,
    +0.75`), scaled by `x_spread`.
- **How it could sound bad:** Too many rapid unpitched consonants can sound
  like barking/chattering (what Eli disliked on q162). *Guardrail:* Slot 0
  (pitched anchor) always owns ≥ 55% of hits; consonant snaps stay `-4 dB`
  under anchor vowels; reverse suction happens at most once every 2 bars.

### 1B. Voice-to-Synth Granular Wavetable ("Vocal Grain Synth", `x_mic_synth`)
*Wildness: High · Lineage: Boards of Canada, Burial, Arca, Oneohtrix Point Never.*

**Concept:** Turn a 1-second phone memo of Eli's voice into a **living,
playable hybrid synthesizer** — neither a raw sample nor a plastic oscillator.

**DSP (`sdMicSynth` in `engine/desk.scd`, `MicSynth` in `dsp/desk.rs`):**
- Picks a pitched spot (`clipF0 > 0`) from `clips[\mic]`.
- Plays **two overlapping Hann-windowed micro-grains** (50% phase overlap,
  grain length `28–55 ms`, locked to an integer multiple of the slice's pitch
  period where possible to avoid phase cancellation) whose playback speed is
  tuned accurately to the requested note frequency via `noteHz / clipF0`.
- **Vowel Scan:** Over the duration of a held note, the grain read offset
  slowly scrubs forward and back (`±35–90 ms` across the syllable via a slow
  triangle/noise LFO), so a single sustained note **morphs organically from
  one mouth shape to another** (e.g., `"oo" → "ah" → breath`).
- **Two selectable voicings** driven by `x_mic_synth` depth:
  - `0 < x_mic_synth <= 0.5`: **Monophonic lead / haunted vocal horn** —
    asymmetric warm drive + resonant low-pass opening with velocity, fed into
    the mic strip's echo/chamber sends.
  - `x_mic_synth > 0.5`: **Ghostly 3-voice vocal pad/chord** — fires the
    riddim's triad/min7 chord (root, minor 3rd/5th, 7th, strictly `> 220 Hz`)
    as detuned, wide-panned vocal grain streams on pad/drop swells!
- **Safety:** `LeakDC(0.9995)` + 24 dB/oct HPF at `220 Hz`, soft-clipped,
  matched to `melodica`/`pad` strip RMS.
- **How it could sound bad:** Looping a bad slice with a breath or plosive
  creates rhythmic "buzz-buzz-buzz" machine-gunning. *Guardrail:* Only select
  spots with autocorrelation confidence `best / r0 >= 0.6` (already computed
  in `spotsOf` / `mic_f0`!), and jitter grain start by ±3 ms to smear loop
  seams into silky vocal mist.

### 1C. Live Cross-Vocoder Instrument (`x_vocode_inst`, `x_vocode_src`)
*Wildness: High · Lineage: Kraftwerk, Autechre, Monolake, Daft Punk, Shackleton, Burial.*

**Why:** Eli explicitly asked for *"that vocoder as instrument idea"* on
`grime` and other hard presets (`ab/THESES.md`, q141–q147, q205–q208), and
the 18-band vocoder filterbank (`170 Hz` to `7200 Hz`, geometric spacing) is
*already built and parity-matched* in both engines (`sdNews` / `News`)!

**DSP (`sdVocodeInst` in `engine/desk.scd`, `VocodeInst` in `dsp/desk.rs`,
routed to the `news` strip or a dedicated `voc` sub-path on `news`, paused at 0):**
- Reuses the exact 18-band `BPF` + `Amplitude` envelope-follower architecture
  (zero new DSP primitives!), with **three modulator sources** chosen by
  `x_vocode_src` (`snap`):
  1. **Voice-Plays-the-Beast (`0..0.33`, requires mic recordings):** Chopped
     rhythmic mic phrases (same syncopated/Brazilian grid as `x_mic_inst`,
     muted dry!) drive the 18 analysis bands, while the **carrier** is a nasty,
     harmonically saturated synth stack in the riddim's chord/lead note
     (detuned synced saw + folded sine + sub-octave above 180 Hz). The human
     voice's syllables, dynamics, and breaths literally *articulate* an ugly,
     heavy synthesizer!
  2. **Drum-Talk / Percussion-Excited Chords (`0.33..0.67`, works with ZERO
     mic recordings!):** Taps `inBus[\snare] + inBus[\hat] + inBus[\perc]`
     (HPF > 200 Hz) as the 18-band **modulator**, while the **carrier** is a
     dark, lush detuned chord or metallic FM drone in the riddim's key! Every
     rimshot, snare wire rattle, ghost note, and hi-hat tick forces the chord
     to speak with the exact micro-groove and brightness of the drummer. Pure
     hypnotic Berlin dub / IDM magic.
  3. **Formant-Freeze Stepper (`0.67..1.0`):** Captures two 18-band spectral
     snapshots (either from two mic vowel spots, or built-in acoustic vowel
     profiles `oo/ah/ee/aw` when no mic is loaded) and **rhythmically steps or
     glides** between them on 8th/16th syncopated figures over a rough synth
     carrier — turning a held chord or bass-octave drone into a chattering,
     alien talking synth.
- **Formant tilt & bandwidth:** Modulated gently by `x_fx_colour` and velocity
  (bigger mouth on dark beats, nasal/metallic on accents).
- **Safety:** Analysis & synthesis bands start at `170 Hz`, followed by
  `LeakDC(0.9995)` + 24 dB/oct HPF at `180 Hz` + `.tanh` ceiling. Zero CPU
  when `x_vocode_inst <= 1e-4`.
- **How it could sound bad:** Traditional vocoders can sound corny/robotic if
  they speak full sentences clearly or sit too bright/dry. *Guardrail:* Never
  let intelligible words through — use short rhythmic chops, heavy formant
  shift (`0.72–0.88` or `1.2–1.4`), dark LPF (`3.5–5 kHz`), and route hot into
  the echo/chamber.

### 1D. Ghost Choir Bloom (`x_mic_choir`)
*Wildness: Medium · Lineage: King Midas Sound, Burial, James Blake, dub gospel.*

- Whenever `x_mic_inst` or `x_mic_collage` plays an **accented sustained note**
  (`dur >= 1.5 * stepDur`) or the **closing note of a 4-bar phrase**, with
  probability `x_mic_choir`:
  - Spawn two quiet shadow voices (`-7 dB` and `-9 dB` under the lead slice):
    one tuned a **fifth up** (`+7 st`, panned `-0.75`, delayed `18 ms`, LPF
    `1.6 kHz`) and one an **octave down** or **minor third up** (`-12` or `+3`
    st, panned `+0.75`, delayed `29 ms`, LPF `1.2 kHz`), with `60 ms` soft
    attacks so they bloom *behind* the dry transient and wash straight into
    the chamber/cloud.
- Zero extra DSP modules — just 2 scheduled `sdMicPlay` / `MicPlay` calls!
- **How it could sound bad:** If it triggers on every hit, it turns muddy and
  new-age. *Guardrail:* Strictly limited to phrase endings / sustained accents,
  cooldown of 2 bars.

---

## 4. Batch 2 — Weird, Heavy, Ugly & Alien Synths (Plus Breaking the `motifOf` Cage)

> **Why:** Today's 6 synth leads were clean/standard waveshapes trapped inside
> the same 2-bar pentatonic `motifOf` tune with `5.2 Hz` vibrato. To get
> genuinely *"weirder... synth, driven, rough, heavy, ugly"* leads that fit
> `grime`, `techno`, `dark rumble`, `dubstep`, `footwork`, `halftime`, and
> `acid warehouse`, we need **both** wilder synthesis engines AND non-cheesy
> ways of playing them.

### 2A. Six Sculptural / Unruly New Synth Voices (`x_lead_weird`)
*Discrete picker (`snap`, 6 slots, `0 = off`), superseding `x_lead_voice` /
`x_lead_synth` when `> 0`. All share the `melodica` strip, strictly `HPF × 2
@ 220 Hz` + `LeakDC`, level-matched against `sdLeadSaw`, and work with
`x_lead_rough`.*

1. **Feedback-FM Chaos Horn (`sdLeadChaos`, slot 1: `0 < v <= 1/6`)**
   - *Sound:* Starts as a dark, woody FM tone, blooms mid-note into a tearing,
     snarling, chaotic metallic scream, then collapses back to a clean tone on
     release. Pure heavy industrial/grime/techno terror.
   - *DSP:* Stereo pair of self-modulating sine oscillators
     (`SinOscFB.ar(f * [0.997, 1.003], fb)` in SC; in Rust: `let y = fast_sin(phase + prev * fb / TWO_PI); prev = y;` — literally 2 lines!),
     with feedback index `fb` driven by a velocity-scaled swell envelope
     (`0.35 → 1.35 + 0.55 * vel → 0.25`) plus a second carrier phase-modulated
     by the chaotic oscillator at ratio `0.5` or `1.5` (clamped `> 220 Hz`).
   - *Safety:* Soft-clip after FM, `LeakDC`, `HPF × 2 @ 220 Hz`, `LPF @ 6.5 kHz`.

2. **Scraped / Bowed Industrial Metal (`sdLeadBowed`, slot 2: `1/6 < v <= 2/6`)**
   - *Sound:* A bowed steel I-beam, haunted subway rail, or alien cello
     scraping in key. Unbelievable in `dark rumble`, `tunnel dread`,
     `dubstep`, `halftime`, `forest psy`.
   - *DSP:* Friction exciter = `BPF(PinkNoise, f * 2.5, 0.6)` mixed with a
     hard-clipped slow-ramped `Saw(f)` whose pressure swells via a bowed
     envelope (`att: 40–110 ms`) + slow micro-pitch slip (`LFNoise2(2.3) * 0.008`).
     Exciter feeds **4 parallel high-Q damped modal resonators** (`BPF` with
     `rq = 0.015–0.035`, gain-compensated, tuned to `[1.0, 1.503, 2.756, 4.12]
     * f`, spread across stereo `[-0.6, +0.4, -0.3, +0.7]`). No `LocalIn`,
     no `Impulse -> Ringz` — rock-solid SC/Rust parity!

3. **Throat Acid / Formant Shredder (`sdLeadThroat`, slot 3: `2/6 < v <= 3/6`)**
   - *Sound:* A snarling, talking, gargling acid monster — like a 303 fused
     with a mechanical throat. Killer on `acid warehouse`, `darkpsy`,
     `forest psy`, `dubstep`, `electro`.
   - *DSP:* Source is a hard-synced wavefolded pulse (`SyncSaw` + `Pulse`
     folded via `.fold2(1)`). Instead of a single low-pass, split into **two
     parallel resonant `RLPF`/`BPF` formant paths** panned opposite (`-0.45`
     and `+0.45`):
     - Formant 1 sweeps `320 → 850 → 420 Hz` (or inverted on alternate notes).
     - Formant 2 sweeps `1900 → 950 → 2400 Hz` with **audio-rate-adjacent
       flutter** (`SinOsc.ar(18..42 Hz)` modulating cutoff ±18%) for a wet,
       gargling alien growl!
     - Velocity pushes fold depth AND formant Q simultaneously.

4. **Subharmonium / Undertone Divider (`sdLeadSubharm`, slot 4: `3/6 < v <= 4/6`)**
   - *Sound:* Thick, hypnotic, off-kilter sci-fi power intervals that shift
     harmonic color *inside* a single held note. Pure Zion orbital station /
     Detroit electro / Berlin dub techno.
   - *DSP:* Inspired by the Trautonium & Moog Subharmonicon: stack the note's
     fundamental `f` with two stepped **just-intonation subharmonic /
     undertone-derived oscillators** whose ratio steps rhythmically on every
     16th or 8th subdivision of the held note (cycling through `[3/4, 2/3,
     4/5, 5/6]` or octave-folded `[3/2, 4/3, 5/4, 7/4]`, always clamped
     `>= 220 Hz`), passed through a gentle wavefolder and warm resonant LPF.

5. **Eski / Circuit-Bent Glitch Zap (`sdLeadEski`, slot 5: `4/6 < v <= 5/6`)**
   - *Sound:* Razor-sharp, ice-cold, percussive metallic plucks & zaps built
     specifically for **`grime`, `footwork`, `halftime`, `electro`** (the exact
     presets that rejected every melodic lead!).
   - *DSP:* Zero vibrato! Ultra-fast 2 ms attack, exponential **35 ms pitch
     dive** from `f * 1.8` down to `f` (or upward whip on accents), driving a
     3-partial inharmonic FM/ring chime (`1.0 : 1.414 : 2.828`, index decaying
     in 45 ms) + a brief band-passed click transient, followed by a crisp
     short gate (`40–110 ms`) and an optional **1-tap pitched micro-slap**
     (`38 ms` delayed opposite side, `-8 dB`). Cuts through grime drums like
     a cold knife.

6. **Unison-to-Cluster Alien Swarm (`sdLeadSwarm`, slot 6: `5/6 < v <= 1.0`)**
   - *Sound:* Five voices start dead-unison on the attack and physically fan
     outward over the sustain into a shivering, weightless microtonal/tritone
     halo. Yin to the Chaos Horn's yang — haunting for `psydub`, `biokinetics`,
     `deep night`, `atmo dnb`, `deep 140`, `melodic techno`.
   - *DSP:* 5 stereo-spread `SinOsc` + soft `LFTri` partials whose pitch
     multipliers glide from `[1, 1, 1, 1, 1]` at `t = 0` to `[1, 0.985, 1.019,
     1.498, 2.012]` (or tritone cluster `[1, 0.99, 1.01, 1.414, 1.99]`) over
     `0.35 * dur`, with slow independent AM shimmer (`3–14 Hz`) on the outer
     partials.

### 2B. Breaking the `motifOf` Cage (`x_lead_style`)
*Wildness: High · Why this matters as much as the synths themselves.*

A vicious industrial synth playing a jaunty 2-bar minor-pentatonic reggae
melody with `5.2 Hz` vibrato will *always* sound weird in the wrong way.
Add a discrete sequencer control **`x_lead_style`** (`0..1`, `snap`, `riddim`,
default `0` = classic `motifOf` hook):

| Value | Style | What the sequencer actually writes | Best for |
| --- | --- | --- | --- |
| `0.0` | **Classic Hook** | Existing `motifOf` (2-bar falling pentatonic phrase). | Roots, `lovers rock`, `dub plate`, `ambient dub` |
| `0.25` | **Hypnotic Ostinato** | **1 or 2 notes only** (root, flat-2nd or fifth) hammered on a syncopated/polymetric cell (5-, 7-, or 16-step Afro-Brazilian/Eski figure), where **velocity, note length, and timbre (`vel`/`mellow`) mutate every hit** instead of the pitch rambling! Zero `5.2 Hz` vibrato. | `techno`, `dark rumble`, `grime`, `footwork`, `electro`, `acid warehouse` |
| `0.55` | **Long Fog Calls** | Only **1 or 2 long, slow notes per 4 bars** (`dur = 6–14` sixteenths) with dramatic **inter-note pitch glides** (`slide = 0.25–0.6 s`) and wide dynamic swells, leaving huge empty gaps for the echo/chamber to breathe. | `dubstep`, `deep 140`, `halftime`, `tunnel dread`, `biokinetics`, `deep night` |
| `0.85` | **Call-and-Response Sparks** | Ultra-sparse **short 16th-note staccato bursts** (2–4 quick notes answering beat 4 or jumping into the gaps *between* vocal chops and snare hits), panned opposite the snare/voice. | `tech house`, `ukg bounce`, `jungle dub`, `ragga jungle`, `dancehall`, `grime` |

- **Kill the default vibrato on aggressive synths:** `sdLeadChaos`,
  `sdLeadBowed`, `sdLeadThroat`, `sdLeadEski`, and `sdLeadSync`/`Fold`/`Ring`
  when `x_lead_style > 0` suppress the `5.2 Hz` sine vibrato and replace it
  with pitch-envelope scoops, slow thermal drift (`0.3 Hz`), or zero vibrato.
- **How it could sound bad:** Ostinatos can feel monotonous if the timbre
  doesn't move; fog calls can clash with chords if a glide lingers on a wrong
  interval. *Guardrail:* Ostinato automatically couples per-step accent pattern
  into `vel` (`0.35` to `1.25`) so Chaos/Throat/Eski morph dramatically per
  hit; fog calls only land on root, fifth, minor third, or flat-7th.

---

## 5. Batch 3 — Kinetic Stereo & Spatial Choreography

> **Why:** Today's `x_spread` parked 10 strips at static pan points. Real
> spatial excitement comes from **movement, call-and-response separation,
> frequency-split space, and mono-vs-wide contrast** — while keeping
> everything `< 100 Hz` welded dead-center mono for the 15" sub.

### 3A. True Cross-Coupled Ping-Pong Tape Echo (`echo.pingpong`)
*Wildness: Medium · Lineage: King Tubby, Scientist, Basic Channel, Burial, Dub Techno.*

- **Problem today:** `sdEcho` has a mono feedback loop diffused by two static
  short allpasses (`11.3 ms` / `17.1 ms`). Even with `echo.head2`, repeats
  don't physically bounce across the room.
- **DSP (inside `sdEcho` / `Echo`, bypassed cleanly at `0`):**
  - Add a second delay line inside the feedback loop (`dL`, `dR`), cross-fed:
    - Input `inL` feeds `dL`; `dL`'s filtered/saturated output feeds `dR`;
      `dR`'s output feeds `dL` (crossfade between mono loop and ping-pong loop
      by `echo.pingpong`).
    - **Asymmetric tape character:** `dR` runs at `1.0`× `time` (or
      `ratio2`-offset when `echo.head2 > 0`) with its LPF `12%` darker and
      tape wow 90° out of phase with `dL` — so every bounce across the speakers
      shifts tone slightly, like two mismatched analog tape heads!
  - **Opposite-side dry/wet throws:** When `echo.pingpong > 0.3` and a strip
    is panned by `x_spread` (e.g., stab at `-0.7`), route its echo send with
    inverted stereo bias so dry hits left and the *first* echo repeat answers
    from the right!
- **Safety:** Same `HPF(140)`, `LeakDC(0.999)`, `.tanh` saturation, and
  `fb` ceiling — runaway stability is unchanged.

### 3B. Kinetic Orbit & Hit-by-Hit Spatial Hop (`x_stereo_move`)
*Wildness: Medium-High · Lineage: Aphex Twin, Monolake, Shpongle, Shackleton.*

- **What it does:** Brings static `x_spread` to life on two timescales:
  1. **Strip-level slow orbits (`desk.scd` / `desk.rs`):** Smooth, unsynced
     prime-period pan drift on `hat`, `perc`, `sigh`, `drone`, and `stab`
     returns (e.g., hat gently wanders `+0.25 ↔ +0.85` over 7 bars; drone
     orbits `-0.7 ↔ +0.7` over 19 bars; pad's M/S side channel breathes
     `0.6× ↔ 1.4×` over 11 bars). Bass, kick, and snare stay locked dead-center.
  2. **Note-level spatial hop (`seq.scd` / `seq.rs`):** On `melodica`/weird
     leads, `arp`, `x_micro` clicks, and `x_mic_inst` vocal chops, successive
     hits step through a deterministic **3-point or 5-point stereo pattern**
     (e.g., `-0.75 → +0.65 → -0.25 → +0.85 → 0.0`), so rhythmic patterns
     physically dance around Eli's listening chair!
- **How it could sound bad:** Fast L/R panning on hats or leads causes ear
  fatigue on headphones ("seasick auto-pan"). *Guardrail:* Orbits stay slow
  (7–23 bars) and bounded; hit-by-hit hopping only moves *between* note
  onsets (never spinning inside a short note) and scales gently with `x_spread`.

### 3C. Stereo Collapse & Drop Explosion (`x_stereo_story`)
*Wildness: Medium (High Payoff!) · Lineage: Minimal Techno, Bass Music, Cinematic Dub.*

- **What it does:** Turns stereo width into a **macro tension-and-release
  instrument** inside `sdDeskOut` / `DeskOut` (strictly above `220 Hz` so the
  mono `<100 Hz` bass and sub are 100% untouched!):
  - Reads an internal conductor control `stereo_width` (resting at `1.0`).
  - During the last **4–8 bars of a build** (before a drop, scaled by
    `x_stereo_story`), `stereo_width` ramps smoothly down from `1.0` to `0.18`
    — collapsing the entire upper mix into pressurized, claustrophobic mono!
  - On **bar 1, beat 1 of the drop**, `stereo_width` snaps instantly to
    `1.35` (gentle mid-side boost on `>220 Hz`, energy-compensated so RMS/peak
    does not jump!) and slowly settles back to `1.0` over the next 8 bars.
  - Also narrows to `0.5` during sparse "skeleton pockets" and opens to `1.25`
    during vocal choir blooms and solo dub washes.
- **Why this is a sleeper hit:** Costs almost zero CPU (one 220 Hz split +
  M/S scalar on `DeskOut`), works on **every single preset**, and creates a
  massive physical sensation of the room opening up on drops without touching
  a single bass dB.

### 3D. Three-Band Spectral Panning on Space (`x_spectral_pan`)
*Wildness: High · Lineage: Porter Ricks, Biosphere, Vladislav Delay, Rival Consoles.*

- **DSP (`sdSpecPan` in-place on `inBus[\chamber]` and/or `inBus[\echo]`
  ahead of their strips, paused at 0):**
  - Splits the return signal (`> 200 Hz` only!) into **3 complementary bands**
    (two 2nd-order crossovers at `650 Hz` and `2200 Hz`):
    - **Low-Mid (`200–650 Hz`):** slowly orbits `±0.55` at period `17 s`.
    - **Mid (`650–2200 Hz`):** counter-orbits `±0.75` at `11 s` (120° phase
      offset).
    - **Air/Highs (`> 2200 Hz`):** counter-orbits `±0.9` at `7 s` (240° phase
      offset).
  - *Audible effect:* A single chord stab or snare reverb tail **literally
    unravels across the stereo field by frequency** — warm wooden resonance
    drifting left while glassy shimmer floats right! Completely hypnotic on
    headphones and speakers alike; sums cleanly back to mono with zero comb
    artifacts.

---

## 6. Batch 4 — Living Desk Alchemy & Cross-Modulation

> **Why:** Right now the band plays *into* the effects, and the effects just
> sit there decaying passively. Let's make the desk **chop, sing, listen,
> stutter, and chew tape** in tight lock with the groove.

### 4A. Rhythmic Space Chopper (`x_space_chop`, `x_space_chop_pat`)
*Wildness: Medium-High · Lineage: Basic Channel, Moderat, Andy Stott, Footwork, Psytrance.*

- **What it does:** A tempo-synced rhythmic amplitude gate sitting on the
  **chamber, cloud, and echo returns** (reusing the strips' fast gain envelope
  or a tiny shared modulator bus), slicing huge sustained washes into
  hypnotic, groove-locked patterns!
- **Patterns** (chosen per 16-bar block or via `x_space_chop_pat`):
  - *Syncopated Dub 16ths* (`[1,0,0,1, 0,0,1,0, 1,0,1,0, 0,1,0,0]`)
  - *Euclidean `E(5,16)` and `E(7,16)`* (rotates by 1 step every 8 bars!)
  - *Brazilian Clave / Partido Alto Gate* (matches `x_mic_brazil`!)
  - *Triplet Flutter* (6-per-bar pulsing wash for `dubstep`, `darkpsy`, `halftime`)
- **Smoothness:** `6 ms` attack / `18 ms` release envelope on the gate gain,
  blended between `1.0` (un-chopped) and the gated shape by `x_space_chop`
  (depth up to `-24 dB` in the off-steps, never clicks).
- **Conductor synergy:** Can turn on *only* during Act 2/3 or inside 8-bar
  stretches so the space shifts from oceanic smooth → chopped hypnotic →
  smooth again!
- **How it could sound bad:** Full-depth 16th trance-gating nonstop can sound
  like 2002 Euro-trance. *Guardrail:* Depth scales musically (at 40–60% it's
  a subtle breathing throb, not a hard on/off chop), uses syncopated/Euclidean
  patterns rather than straight 8th-note cheese, and never gates the dry band.

### 4B. Singing Chord Resonator on Noise & Drums (`x_resonator`)
*Wildness: High (Genuinely Magical!) · Lineage: Aphex Twin, Rival Consoles, Ghost Dubs, Pole, Ableton Resonator.*

- **Concept:** Feed the percussion & noise bus (`hat`, `snare`, `perc`,
  `room` — strictly `> 220 Hz`) into a **4-voice high-Q stereo modal
  resonator bank tuned dynamically to the *current riddim's chord tones***
  (`riddim[\chords]`, 2–3 octaves up, e.g. `260–1600 Hz`)!
- **DSP (`sdResonator` in `engine/desk.scd`, `Resonator` in `dsp/desk.rs`,
  routed into `inBus[\chamber]` or its own parallel mix into `deskBus`,
  paused at 0):**
  - Input: `(inBus[\hat] + inBus[\snare] * 0.6 + inBus[\perc] * 0.8)`
    high-passed at `240 Hz`.
  - Four parallel damped resonant filters (`BPF` with narrow `rq = 0.012` to
    `0.025`, or 4 `CombC`s with 1-pole loop damping at `2.8 kHz`, feedback
    strictly capped `<= 0.78`), pitched to `[chord[0], chord[1], chord[2],
    chord[3]]` (updated cleanly via lagged control `C_RES_F0..F3` on every
    chord change and key change!).
  - Spread across stereo (`[-0.7, +0.5, -0.35, +0.75]`), `LeakDC(0.9995)`,
    `HPF × 2 @ 220 Hz`, soft-clipped, level-matched so at `100%` it sits
    `~10 dB` under the dry drums.
- **Audible effect:** Every hi-hat tick, ghost rimshot, and break shuffle
  sings delicate, eerie, metallic/glassy chord harmonics that automatically
  follow every chord change! On `techno`, `berlin chord`, `minimal`, `ghost
  room`, `jungle dub`, and `ambient dub`, the drums themselves become an
  evolving harmonic instrument.
- **How it could sound bad:** Too high Q rings forever and turns muddy across
  chord changes. *Guardrail:* Cap Q / decay (`<= 280 ms` ring), lag frequency
  changes smoothly (`60 ms`), and let `x_space_duck` dip it on kicks.

### 4C. Beat-Synced Glitch Stutter Looper ("Dub Catch", `x_glitch_catch`)
*Wildness: Very High · Lineage: Squarepusher, Flying Lotus, On-U Sound, Footwork, Surgeon.*

- **Concept:** A conductor-triggered tempo-locked micro-looper sitting across
  the upper mix (`> 180 Hz` of `snare + hat + stab + mic + melodica`, never
  touching bass/kick!) that grabs a razor-tight beat slice and mangles it
  for 1–4 beats before snapping cleanly back to live audio on the downbeat.
- **DSP (`sdGlitch` in `engine/desk.scd`, `Glitch` in `dsp/desk.rs`, 2-second
  stereo ring buffer, paused/bypassed when idle):**
  - Continuously records the upper-band bus (`HPF × 2 @ 180 Hz`) when armed.
  - When the conductor triggers a **glitch catch** gesture (last 1–2 beats of
    an 8- or 16-bar phrase, or leading into a drop; own PRNG salt `5101`),
    it freezes the read window at length `slice = stepDur * [1, 2, 0.5, 0.667]`
    (16th, 8th, 32nd, or triplet!) and loops it for `2–6` repeats with one of
    **four deterministic spice modes**:
    1. **Pitch Escalator:** each repeat steps up `+2` or down `-2` semitones.
    2. **Ping-Pong Crush:** alternates hard Left / Right on each repeat while
       progressively closing a resonant low-pass filter (`5 kHz → 700 Hz`).
    3. **Reverse Stutter:** plays every odd repeat backwards!
    4. **Accelerating Ratchet:** slice length halves on the last beat (`1/8 →
       1/16 → 1/32`) straight into the downbeat drop!
  - Crossfades into and out of the loop over `4 ms` (zero clicks).
- **Safety:** Strictly `> 180 Hz` (bass & kick keep rolling or drop cleanly
  underneath), hard output ceiling matched to dry input.
- **How it could sound bad:** Overused, it feels like a glitchy VST plugin
  mashup (IDM cliché). *Guardrail:* Strictly rare (cooldown 12–24 bars, dial
  controls probability), short (1–3 beats max), and always resolves cleanly on
  a strong beat!

### 4D. Transient-Reactive FX & Tape Physics (`x_fx_listen`, `x_tape_age`)
*Wildness: Medium-High · Lineage: Lee Perry, Adrian Sherwood, Boards of Canada, Andy Stott.*

Two lightweight, ultra-musical desk upgrades that make the studio feel
physically alive:

1. **Transient-Reactive FX (`x_fx_listen`):**
   - **Ring-Mod Throw Flare** (explicitly noted as an open idea in `STATE.md`!):
     When the conductor fires a snare/stab echo throw, or when `inBus[\snare]`
     peaks above threshold, smoothly open `sdRingMod` (or `echo.shift_hz` to
     `±12 Hz`) for `180–450 ms` and close it back to `0`. One single snare
     repeat turns into clanging alien metal while the rest of the track stays
     clean and hypnotic!
   - **Sub-Driven Atmosphere Ripple:** Tap the smoothed amplitude envelope
     (`Amplitude.kr`, `att 15 ms, rel 180 ms`) of `inBus[\bass]` to gently
     nudge `x_tunnel_tune` brightness (`+0.15`) and `x_phase_chords` notch
     position — so every time the 15" sub speaks, the high-frequency mist
     above it visibly ripples in sync!
   - **Sympathetic Spring Shudder:** Loud kicks/snares subtly excite a tiny
     `-22 dB` micro-strike in `SdSpring` (only when `spring.fader > -50`),
     like bass vibration rattling a real metal reverb tank in the room.
2. **Tape Age & Reverse Pre-Swells (`x_tape_age`):**
   - Inside `sdEcho` / `Echo`: occasional brief **tape snags** (every ~12–24
     bars, a 140 ms pitch dip of `-1.5` to `-4` semitones + brief HF drop,
     deterministic from bar hash), subtle L/R azimuth HF mismatch, and a
     **reverse-echo ghost tap** (reading 1/2 bar of the echo buffer backwards
     at `-12 dB` into the chamber, creating haunting backwards swells right
     before throws!).

---

## 7. Batch 5 — Story 2.0: Dramatic Arrangement & Volume Choreography

> **Why:** Eli's #4 ask today was *"extend and expand the story part of the
> codebase. do more with dropping in and out, bringing in this new voice
> instrument / other instruments, more with volume."* Today only shipped
> `x_sit_out`, which got mostly pruned by drop-clearing passes. Let's make
> every 4-minute track feel like a real DJ / dub producer performing a live
> arc.

### 5A. Fixing Layer Surgery & Adding Solo Spotlights (`x_spotlight`)
*Wildness: Medium · High Impact on Every Genre.*

- **First, fix `x_sit_out` pruning:** Schedule layer drop-outs and spotlights
  in a pass *after* drops are placed (finding clean 8–16 bar windows between
  drops, or ending cleanly right at a drop boundary) instead of generating
  blindly and getting deleted.
- **Four Solo Spotlight modes (`x_spotlight`, 4 or 8 bars, 1–2 times/track,
  never in first 12 bars, own PRNG salt `5209`):**
  1. **Bass + Voice Duet:** Fades drums and chords down `-30 dB` (leaving
     echo tails!) so **only the sub-bass and Eli's chopped vocal instrument**
     play together in bare space — then slams the full kit back on the barline.
  2. **Drums + Weird Synth Solo:** Pulls chords and bass back (`-18` to `-30
     dB`) so the raw groove + weird synth ostinato lock head-to-head.
  3. **Skeleton Pocket:** Kick + hat + vocal/micro-clicks only (snare, chords,
     bass stepped out) — peak hypnotic Berghain tension.
  4. **Ghost Shadows Only (2–4 bars):** Drops the **entire dry band's `ride`
     to `-32 dB`** while leaving pre-fader sends/returns untouched! For two
     unforgettable bars you hear *only* the echoes, spring, chamber, and
     resonator shadows of the band playing in the dark, then the dry band
     crashes back in!

### 5B. Conversational Relays (`x_relay`)
*Wildness: Medium-High · Directly solves "boring repetitive techno" & "voice + synth integration".*

- Instead of independent random reveals for `micinst`, `melodica`/weird synth,
  and `horn`, `x_relay` scripts **structured 16-to-32-bar musical
  conversations** (1–2 per track, own PRNG salt `5303`):
  - **Bars 0–8 (Statement):** Voice instrument (`micinst`, panned `-0.35`)
    plays solo over the groove; lead/horn waits silently.
  - **Bars 8–16 (Answer):** Voice steps out; Weird Synth Lead or Horn (panned
    `+0.35`) enters to answer it.
  - **Bars 16–24 (Trading Twos):** They trade **2-bar call-and-response
    bars** — Voice on bars 16–17 & 20–21, Synth/Horn on bars 18–19 & 22–23 —
    literally debating across the stereo field!
  - **Bars 24–32 (Climax or Resolution):** Either both lock together for 4
    bars (Voice choir bloom + Synth sparks) before vanishing into a dub wash,
    or both drop out into a bass-only room.
- Works gracefully with **zero mic recordings** too: pairs **Synth Lead ↔
  Horn** or **Acid Sequence ↔ Weird Synth** or **Drum-Talk Vocoder ↔ Synth**!

### 5C. Continuous Volume Sculpting — "Creeping Swells" (`x_volume_story`)
*Wildness: Medium · Zero new synths — pure conductor `ride` choreography.*

- Uses the existing per-strip `ride` gain (never touching Eli's faders, resets
  cleanly on Stop) for **slow, cinematic volume arcs**:
  1. **The 16-Bar Creep-In:** Pick one active texture (`pad`, `drone`,
     `acid/stab`, `perc`, `micinst`, or `melodica`) and start it almost
     subliminally at `-18 dB` on bar `b`, ramping smoothly up to `0 dB` over
     12–16 bars (building massive subliminal intensity!), holding 4 bars at
     peak, then cutting cleanly to `-40 dB` on the phrase boundary.
  2. **Breathing Dominance Swap:** Over a 32-bar stretch, gently trade `+0 dB
     ↔ -7 dB` between two opposing groups (e.g., chords fade back `-7 dB`
     while hats + perc + vocal chops step forward, then swap back 16 bars
     later).
  3. **Pre-Drop Room Vacuum:** Over the 4 bars before the main drop, slowly
     pull `chamber.ride` and `echo.ride` down `-6 dB` while Stereo Collapse
     narrows the dry groove — then release both on the drop so the impact
     feels twice as huge!

### 5D. Structural Plot Twists (`x_plot_twist`)
*Wildness: High · Strictly ONCE per track so it always hits like a lightning bolt.*

When `x_plot_twist > 0` (dial = probability a track gets one twist, own PRNG
salt `5413`), the conductor picks **one** memorable narrative event for this
track (and prints it in "Now playing"):

1. **The Fakeout Drop:** At the main drop's downbeat (`bar = dropBar`),
   instead of landing immediately, insert **2 beats or 1 full bar of shocking
   near-silence** (everything muted except ONE hanging element: a single
   chopped vocal phrase, a spring tank strike, a weird synth whip, or a
   glitch catch) — then slam the full bass and drums in on beat 3 or bar 2!
2. **The Half-Time / Double-Time Pocket Flip:** For 8 bars after a secondary
   drop, temporarily flip the groove's felt speed:
   - On fast/driving genres (`techno`, `house`, `dnb`, `psy`): halve snare &
     hat density into a massive, swaggering **half-time dub stomp** for 8 bars
     before snapping back to full drive.
   - On slow dub/halftime (`dub plate`, `dubstep`, `deep 140`, `trip hop`):
     double hat/shaker/click subdivisions into a brief urgent double-time
     rush for 8 bars before relaxing back into the deep pocket.
3. **The 3-Act Timbral Metamorphosis:** Rather than moving one dial subtly
   into a drop (which Eli couldn't hear in q122), transform a **coordinated
   bundle of 3–4 dramatic dials across the track's 3 acts**:
   - *Act 1 (bars 0 → drop 1):* Clean, dry, focused (`x_lead_rough` low,
     `x_resonator` / `x_space_chop` low, `x_stereo_move` gentle).
   - *Act 2 (middle):* Effects & voice relay wake up (`echo.pingpong`,
     `x_space_chop`, `x_mic_collage` rising).
   - *Act 3 (post-main-drop):* Unleashed (`x_lead_rough`, `x_resonator`,
     `x_glitch_catch` pushed high for the final third), then stripped bare in
     the outro.
4. **The False Outro / Surprise Encore:** 16 bars before the wash, strip the
   band down to just sub + vocal chop + echo for 8 bars (feeling like the
   track is ending), then slam drums + weird synth back in for one final
   ferocious 8-bar victory lap before the real wash!

- **How it could sound bad:** A fakeout drop on a meditative ambient dub
  track could break the trance; a half-time flip on a 160 BPM break might
  clash with the break loop. *Guardrail:* Each twist checks preset suitability
  (ambient/beatless presets never get fakeouts; presets with active breaks
  use `x_break_double` toggle or filter-strip instead of misaligned snares).

---

## 8. Batch 6 — Hypnotic Anti-Repetition: Global Grooves, Evolving Cells, Strange Scales & The Wildcard Slot

> **Why:** Eli loved the Brazilian vocal rhythms on first listen (`q209–q211`)
> and summed up his core creative tension: *"i like driving techno that's
> hypnotic, but i get bored when it's too repetitive."* This batch makes the
> underlying rhythms and harmonies endlessly surprising without breaking the
> pocket.

### 6A. Global Polyrhythmic Groove Palettes (`x_world_rhythm`)
*Wildness: Medium-High · Lineage: Afro-Brazilian, West African Ewe/Yoruba, Moroccan Gnawa, UK Broken Beat (Bruk), Shackleton, Ricardo Villalobos.*

Expand today's `x_mic_brazil` into a rich **groove palette** shared across
`x_mic_inst`, `x_lead_style` (ostinato/sparks), `x_perc` (hand drums), and
`x_space_chop`:

- **`0.0`:** Classic / existing dub & club grids (unchanged).
- **`0.2` (Afro-Brazilian):** Bossa clave, tamborim, partido alto, baiao,
  agogo (generalizes today's `x_mic_brazil` hit!).
- **`0.4` (West African Bell Cycles):** Ewe gankogui & Yoruba 12-pulse bell
  patterns mapped onto 16-step and triplet pockets — hypnotic asymmetric
  push/pull against 4/4 kick.
- **`0.6` (Gnawa Trance Lope):** Heavy, loping triplet-weighted North African
  grooves (`0, 3, 5, 8, 11, 14` with accented off-beat skips) — pairs
  *insanely* well with 36–55 Hz dub sub and dark techno!
- **`0.8` (Broken Beat / Bruk):** Displaced West-London syncopation
  (shifted accents on steps `0, 3, 6, 10, 13, 15` and 3+3+3+3+4 groupings)
  for `ukg bounce`, `halftime`, `footwork`, `tech house`, `grime`.
- **`1.0` (Rotating Euclidean):** `E(5,16)`, `E(7,16)`, and `E(9,16)` patterns
  that **rotate their starting step by `+1` every 8 bars** — mathematically
  hypnotic, never repeating identically twice!

### 6B. Micro-Mutating Loops ("Evolving Cell", `x_mutate`)
*Wildness: Medium · Pure Musical Craft.*

- **Problem today:** Patterns either repeat verbatim for 16+ bars (boring) or
  get replaced wholesale at a 16-bar boundary (jarring).
- **Design:** On `x_mic_inst`, `x_seq` (acid line), `x_lead_style` ostinato,
  and `x_micro` clicks, keep one memorable 2-bar **home cell**, and every 4
  bars apply **1–2 small deterministic mutations** scaled by `x_mutate` (own
  PRNG salt `5507`):
  - Slide one step ±1 sixteenth (syncopation shift).
  - Flip one note's pitch to the flat-2nd, ninth, or octave.
  - Double one hit into a 32nd-note ghost/ratchet.
  - Drop one expected accent into a surprising rest.
  - On bar 12–15 of every 16-bar phrase, mutate slightly *further*, then snap
    back to the **home cell** on bar 16/0 so the ear feels both organic drift
    and satisfying homecoming!

### 6C. Psychedelic & Dark Harmonic Flavors (`x_exotic_scale`)
*Wildness: Medium-High · Lineage: Psy-Dub, Desert Techno, Cinematic Bass, Microtonal Drones.*

- Opt-in scale extensions applied to leads, vocal tunes, arps, and the
  Singing Resonator (while bass roots stay strictly `>= D1`):
  - `0.0`: Existing scales (natural minor, dorian, phrygian, ionian,
    mixolydian).
  - `0.33` (**Phrygian Dominant / Hijaz** `[0, 1, 4, 5, 7, 8, 10]`): minor
    2nd + major 3rd — magnetic, hypnotic, heavy desert-dub and dark techno!
  - `0.67` (**Double Harmonic / Hungarian Minor** `[0, 2, 3, 6, 7, 8, 11]`):
    two augmented seconds — eerie, cinematic, menacing on `dark rumble`,
    `dubstep`, `grime`, `tunnel dread`.
  - `1.0` (**Tension-Only Chromatic / Whole-Tone Builds + Microtonal Drift**):
    normal minor during the groove, switching to whole-tone/diminished climbs
    *only* during the 4 bars before a drop (resolving hard to the root on the
    drop!), plus subtle just-intonation micro-detuning on `drone`, `sigh`, and
    `sdLeadSwarm`.

### 6D. The Per-Track Wildcard Guest (`x_wildcard`)
*Wildness: High · The spiritual successor to `x_some_clap/shaker/clave`.*

- Instead of only toggling safe percussion per track, `x_wildcard` (`0..1`,
  probability a track gets a surprise guest, deterministic from track seed,
  salt `5623`) assigns **one bold, unexpected sonic twist** to the current
  track alone — and prints it clearly in **"Now playing"** (e.g.,
  `This track's twist: singing hats` or `This track's twist: vocal-synth
  relay`).
- The twist pool (filtered so it never picks a twist whose dial is already
  maxed on that preset, and respects ambient/beatless rules):
  1. *Singing hats* (`x_resonator` → `0.55`)
  2. *Ping-pong shifted echo* (`echo.pingpong` → `0.8`, `echo.shift_hz` → `±7 Hz`)
  3. *Glitch turnarounds* (`x_glitch_catch` → `0.55`)
  4. *Chopped space* (`x_space_chop` → `0.5`)
  5. *Voice-synth relay* (`x_relay` → `0.75` + a genre-matched `x_lead_weird`)
  6. *Drum-talk vocoder* (`x_vocode_inst` → `0.55`, `x_vocode_src` → `0.5`)
  7. *Spectral unraveling* (`x_spectral_pan` → `0.7`)
  8. *The fakeout drop* (`x_plot_twist` → `1.0`, fakeout mode)
  9. *Vocal grain pad* (`x_mic_synth` → `0.65`, when mic recordings exist)
  10. *Ring-mod throw flares* (`x_fx_listen` → `0.7`)
- **Why this works so well with Eli's listening style:** It keeps every preset
  clean and focused (never turning all 15 wild effects on at once into soup!),
  while guaranteeing that track 2 surprises you in a totally different way
  than track 1!

---

## 9. Master Dial & Control Surface Summary

Every new dial rests at `0`, is defined once in `config/dials.tsv`, wired in
both engines, and grouped cleanly in `panel/static/dials.js` (under a
collapsible **Creative Lab** / existing sections so the phone UI stays uncluttered):

| Batch | Dial (`config/dials.tsv`) | Range | Rest | Kind | UI Group | Wander / Station Notes |
| --- | --- | --- | --- | --- | --- | --- |
| 1A | `x_mic_collage` | `0..1` | `0` | `riddim` | Outside / Voice | Continuous; multi-slice kit + reverse + ratchets + droop |
| 1B | `x_mic_synth` | `0..1` | `0` | `-` | Outside / Voice | Continuous; 0–0.5 mono vocal synth, >0.5 3-voice vocal pad |
| 1C | `x_vocode_inst` | `0..1` | `0` | `-` | Outside / Voice | Continuous; live 18-band cross-vocoder level/presence |
| 1C | `x_vocode_src` | `0..1` | `0` | `snap` | Outside / Voice | Snap picker: voice→synth / drum-talk / formant stepper |
| 1D | `x_mic_choir` | `0..1` | `0` | `riddim` | Outside / Voice | Continuous; probability of phrase-end harmony blooms |
| 2A | `x_lead_weird` | `0..1` | `0` | `snap` | Visitors / Lead | Snap picker (6ths): Chaos, Bowed, Throat, Subharm, Eski, Swarm |
| 2B | `x_lead_style` | `0..1` | `0` | `riddim,snap` | Visitors / Lead | Snap picker: Hook, Ostinato, Fog Calls, Micro-Sparks |
| 3A | `echo.pingpong` | `0..1` | `0` | `-` | Desk / Echo | Continuous; cross-fed asymmetric stereo tape echo |
| 3B | `x_stereo_move` | `0..1` | `0` | `-` | Chords / Space | Continuous; slow orbits + per-hit stereo hopping |
| 3C | `x_stereo_story` | `0..1` | `0` | `-` | Story | Continuous; pre-drop mono collapse → drop wide snap |
| 3D | `x_spectral_pan` | `0..1` | `0` | `-` | Desk / Space | Continuous; 3-band counter-rotating return panning |
| 4A | `x_space_chop` | `0..1` | `0` | `-` | Desk / Space | Continuous; rhythmic Euclidean/syncopated gate on space |
| 4B | `x_resonator` | `0..1` | `0` | `-` | Tone / Space | Continuous; chord-tuned 4-band resonator on drums/noise |
| 4C | `x_glitch_catch` | `0..1` | `0` | `-` | Story / Dub | Continuous; conductor-triggered beat-synced stutter catches |
| 4D | `x_fx_listen` | `0..1` | `0` | `-` | Desk / Space | Continuous; transient ring-mod flares, bass ripple, spring shudder |
| 4D | `x_tape_age` | `0..1` | `0` | `-` | Desk / Echo | Continuous; tape snags, L/R azimuth drift, reverse pre-swells |
| 5A | `x_spotlight` | `0..1` | `0` | `-` | Story | Continuous; solo duets, skeleton pockets, ghost-shadows-only |
| 5B | `x_relay` | `0..1` | `0` | `-` | Story | Continuous; 16–32 bar voice ↔ synth/horn trading conversations |
| 5C | `x_volume_story` | `0..1` | `0` | `-` | Story | Continuous; 16-bar creeping swells, dominance swaps, room vacuum |
| 5D | `x_plot_twist` | `0..1` | `0` | `-` | Story | Continuous; once-per-track fakeout, half-time flip, 3-act arc, encore |
| 6A | `x_world_rhythm` | `0..1` | `0` | `riddim,snap` | Drums / Groove | Snap picker: Classic, Brazil, West Africa, Gnawa, Bruk, Euclidean |
| 6B | `x_mutate` | `0..1` | `0` | `riddim` | Drums / Groove | Continuous; evolving 2-bar cells returning to home anchor |
| 6C | `x_exotic_scale` | `0..1` | `0` | `riddim,snap` | Chords / Melody | Snap picker: Classic, Hijaz, Double Harmonic, Tension+Microtonal |
| 6D | `x_wildcard` | `0..1` | `0` | `-` | Story / Wander | Continuous; probability a track gets one announced surprise twist |

**Wander candidates (after Eli's ears confirm them):** `x_resonator`,
`x_space_chop`, `x_stereo_move`, `x_mic_collage`, `echo.pingpong`,
`x_fx_listen` — all continuous tone/space dials that will sound incredible
slowly breathing across tracks!

---

## 10. Eight "Out-There" Experimental Prototype Presets

Never touch `e1`, `plain`, `bare`, or `biokinetics`. Once batches come online,
spin up **candidate playground presets** (built via `scripts/make-preset.py`)
to test extreme combinations as complete musical worlds before touching any
existing preset:

1. **`eski grime v2`** (from `grime`): `x_lead_weird` = Eski Zap,
   `x_lead_style` = Ostinato, `x_vocode_inst` = 0.6 (Voice→Synth),
   `x_mic_collage` = 0.5, `x_glitch_catch` = 0.4, `x_break_clap` = 0,
   `x_spotlight` = 0.7, `x_plot_twist` = 0.8 (Fakeout Drop!). *Goal: turn
   Eli's least-favorite preset ("cheesy and boring") into a ferocious highlight.*
2. **`zion choir`** (from `dub plate`): `x_mic_synth` = 0.7 (Vocal Grain Pad),
   `x_mic_choir` = 0.75, `x_mic_collage` = 0.5, `x_world_rhythm` = Brazil/Gnawa,
   `echo.pingpong` = 0.85, `x_tape_age` = 0.5, `x_relay` = 0.7 (Voice ↔ Horn).
   *Goal: literal Neuromancer Zion orbital broadcast cooked from Eli's voice.*
3. **`iron tunnel`** (from `dark rumble`): `x_lead_weird` = Bowed Industrial
   Metal, `x_lead_style` = Fog Calls, `x_resonator` = 0.6, `x_vocode_inst` =
   0.5 (Drum-Talk), `x_stereo_story` = 0.9, `x_volume_story` = 0.8,
   `x_fx_listen` = 0.65. *Goal: cavernous, metallic, hypnotic Berghain dread.*
4. **`acid throat`** (from `acid warehouse`): `x_lead_weird` = Throat Acid,
   `x_lead_style` = Ostinato, `x_mutate` = 0.7, `x_space_chop` = 0.6,
   `x_exotic_scale` = Hijaz, `x_stereo_move` = 0.75. *Goal: gargling, talking,
   desert-psychedelic warehouse acid.*
5. **`berlin ghost`** (from `berlin chord`): `x_resonator` = 0.7,
   `x_spectral_pan` = 0.8, `echo.pingpong` = 0.8, `x_space_chop` = 0.45,
   `x_spotlight` = 0.8 (Ghost Shadows Only!), `x_volume_story` = 0.8.
   *Goal: hyper-spacious, frequency-unraveling dub techno where the drums sing.*
6. **`gnawa sub`** (from `deep 140`): `x_world_rhythm` = Gnawa Lope,
   `x_exotic_scale` = Hijaz, `x_lead_weird` = Chaos Horn, `x_lead_style` =
   Sparks, `x_relay` = 0.8 (Voice ↔ Chaos Horn), `x_stereo_story` = 0.8.
   *Goal: hypnotic North-African-meets-London 140 sub pressure.*
7. **`glitch box`** (from `footwork`): `x_lead_weird` = Subharmonium,
   `x_lead_style` = Sparks, `x_mic_collage` = 0.85 (heavy ratchets + reverse),
   `x_glitch_catch` = 0.75, `x_world_rhythm` = Bruk/Euclidean,
   `x_stereo_move` = 0.9. *Goal: wild, kinetic, polyrhythmic footwork/IDM.*
8. **`alien drift`** (from `psydub`): `x_lead_weird` = Alien Swarm,
   `x_lead_style` = Fog Calls, `x_spectral_pan` = 0.85, `x_exotic_scale` =
   Tension+Microtonal, `x_vocode_inst` = 0.5 (Formant Stepper), `x_tape_age`
   = 0.6. *Goal: weightless, deep-space psychedelic immersion.*

---

## 11. Build Order, A/B Testing & Ruthless Shoot-Down Plan

Build one batch at a time — **never build all six before Eli hears Batch 1**.
Every batch follows the repo's exact loop (`AGENTS.md`, `ab/THESES.md`):

### Recommended Build Sequence (Highest Fun-per-Hour First)
1. **Batch 2 (Weird Synths + `x_lead_style`) + Batch 1C (Drum-Talk &
   Voice-Plays-Beast Vocoder):** Immediately answers Eli's two loudest asks
   from today (*"weird/ugly synths"* and *"vocoder as instrument"*) and gives
   `grime`, `techno`, `dark rumble`, `dubstep`, and `footwork` fresh teeth.
2. **Batch 1A/1B/1D (Voice Collage, Vocal Grain Synth, Ghost Choir):**
   Supercharges the voice instrument Eli already loved today.
3. **Batch 3 (Ping-Pong Echo, Kinetic Stereo, Stereo Collapse & Drop
   Explosion, Spectral Pan):** Transforms the entire catalog's physical
   dimension on both headphones and the living room speakers.
4. **Batch 4 (Singing Resonator, Space Chopper, Glitch Catch, Reactive FX):**
   Turns the mixing desk into a living co-performer.
5. **Batch 5 (Story 2.0: Spotlights, Relays, Creeping Swells, Plot Twists):**
   Gives every 4-minute track unforgettable narrative peaks.
6. **Batch 6 (Global Grooves, Mutating Cells, Exotic Scales, Wildcard Slot):**
   Locks in long-term hours-of-listening anti-repetition.

### Verification & A/B Shoot-Down Protocol
Before presenting any feature to Eli on `/ab`:
1. **Dual-engine voice/FX parity:** Compare single notes (`scripts/dev-voices.py`)
   and solo strip renders (`scripts/dev-compare.py`) between SC and Rust —
   within ±1 dB across audible bands, `< 25 Hz` unchanged, peak/RMS matched.
2. **Zero-at-rest & safety:** `scripts/test.sh dials::`, `scripts/test.sh
   safety`, `scripts/test.sh parity::`, plus `scripts/check-safety.py` for any
   batch touching `desk.scd` feedback/returns.
3. **Follow `ab/THESES.md` A/B rules of thumb:**
   - Always run `scripts/ab.py try` first to verify the new feature actually
     fires in the chosen bars (never waste Eli's time on a silent dial!).
   - Push the new voice/FX forward in diagnostic clips (supporting layers
     `-5` to `-8 dB`) so he hears the exact timbre clearly, then follow up with
     a full-mix clip.
   - Pair **one conservative setting (35–50%)** against **one unhinged setting
     (85–100%)** alongside the baseline (`0%`) — Eli frequently loves the
     unhinged idea *as a wander target or rare twist* even when 100% all track
     is too much!
4. **Shoot-down rule (zero sunk-cost fallacy):**
   - If Eli marks a weird synth, twist, or effect *"cheesy"*, *"annoying"*, or
     *"neither is right"* across 2 genres/variants, **kill it or delete the
     slot cleanly** rather than leaving half-baked dials cluttering the board.
   - If he says *"cool, but not all track"* → route it into **`x_relay`**,
     **`x_spotlight`**, or **`x_wildcard`** (rare per-track surprise) instead
     of raising it permanently on presets!

---

## 12. Quick-Reference: "What Could Go Wildest?" (Top 5 High-Reward Bets)

If we only pick **five** experiments to prototype in the very next session to
test how far Eli wants to push the envelope:

1. **Drum-Talk Vocoder (`x_vocode_inst`, Drum-Talk mode) + Voice-Plays-Beast
   Vocoder:** Reuses `sdNews`'s 18-band vocoder, directly builds what Eli
   asked for today, and sounds unlike anything else in `spacedub`.
2. **Feedback-FM Chaos Horn + Bowed Industrial Metal + Eski Zap (`x_lead_weird`)
   paired with Hypnotic Ostinato (`x_lead_style`):** Immediately rescues
   `grime`, `techno`, `dark rumble`, and `footwork` from generic synth leads.
3. **Singing Chord Resonator on Hats & Drums (`x_resonator`):** Tiny DSP
   footprint, massive psychedelic/dub-techno payoff — makes every drum groove
   hum ghostly chords in key.
4. **Stereo Collapse → Drop Explosion (`x_stereo_story`) + Ping-Pong Echo
   (`echo.pingpong`):** Instant physical goosebumps on every drop across the
   whole machine.
5. **Solo Spotlights ("Bass + Voice Duet" & "Ghost Shadows Only") + The
   Fakeout Drop (`x_spotlight`, `x_plot_twist`):** Immediate, unmistakable
   narrative drama Eli will notice within 10 seconds of listening.

---

## 13. Critique of the Implementation (`2bcc555` → `163a94e`)

Audited 2026-12-31 against the nine implementation commits (`2bcc555` through
`163a94e`), `engine/`, `web/crates/spacedub-core/src/`, `config/presets/`,
`config/dials.tsv`, `ab/THESES.md`, and `ab/answers.jsonl`.

### Verdict

**Strong, disciplined execution overall — with four real live-engine bugs that
should be fixed before Eli runs these presets in the living room.**

The implementing agent delivered almost the entire six-batch spec in dual-engine
parity, got Eli through 57 A/B questions with zero "cheesy/annoying" rejections,
kept all eight playground presets, and invented two genuinely good extensions
from his feedback (per-track **Pools** and **ranged Wander**). That said,
shipping everything in one marathon pass left behind a couple of nasty
interaction bugs, a safety-filter shortcut, and an unverified SC-vs-Rust DSP
gap.

---

### What Went Well

1. **Bug-first discipline:** Fixed the `++ clapKit` bug in `engine/seq.scd`
   (`2bcc555`) before building anything new.
2. **Clean dual-engine architecture & zero-at-rest discipline:** All 24 core
   dials, 3 follow-up switches, and 6 pool dials are registered via
   `config/dials.tsv`, rest cleanly at `0` (or `1` for no-op switches), use
   independent PRNG salts, and have dual-engine note/script parity verified in
   `parity.rs` (cases 71–80, passages 102–108) plus sub/ceiling tests in
   `tests/suite/creative.rs`.
3. **High-signal adaptation to Eli's A/B answers (`163a94e`):** Turning Eli's
   repeated *"wander"* answers into **Pools** (`x_lead_weird_b/_c`,
   `x_lead_style_b`, `x_world_rhythm_b/_c`, `x_exotic_scale_b`) and
   **bounded/fractional Wander** (`wr(...)` for `echo.pingpong`,
   `x_space_chop`, `x_fx_listen`, `x_resonator`) was a much smarter design
   response than freezing static preset values.
4. **Honest audit trail:** `ab/THESES.md` explicitly documents where the build
   diverged from the spec, which preset edits were agent guesses, and what
   was not yet measured against SuperCollider — zero sweeping under the rug.
5. **Effective Story 2.0 placement:** Running Story 2.0 and re-placing
   `x_sit_out` in a final conductor pass *after* drop-clearing passes solved
   the pruning problem cleanly without perturbing existing scripts at rest.

---

### Real Bugs & Traps Found in the Code (Fix First)

#### 1. Critical: `x_mic_synth` silently hijacks and kills all weird/synth leads on `techno` and `halftime`
- **Where:** `engine/seq.scd:55` and `web/crates/spacedub-core/src/music/seq.rs:887`,
  interacting with `config/presets/techno.yaml` (`x_mic_synth: 0.4` alongside
  `x_lead_weird: 0.42`, `_b: 0.75`, `_c: 0.95`, `x_lead_rough: 0.5`) and
  `config/presets/halftime.yaml` (`x_mic_synth: 0.9` alongside
  `x_lead_synth: 0.25`).
- **What happens:** Whenever `x_mic_synth > 0` and mic recordings are loaded
  (`clips[\mic]` non-empty), `note()` intercepts `voice == \melodica`, calls
  `micSynth`, and **returns without calling `band.note(\melodica, ...)`**.
- **Impact:** In Eli's living room (where `recordings/` is loaded), **Throat,
  Eski Zap, Swarm, and Rough lead will never play on `techno`**, and the square
  lead will never play on `halftime` — every lead note becomes `sdMicSynth`.
  Meanwhile, on the browser version without mic clips, `techno` plays the weird
  leads instead, so the two engines play completely different lead instruments.
  The A/B clips missed this because the weird leads were auditioned with
  `x_mic_synth = 0` and `x_mic_synth` was auditioned separately.
- **Compounding design bug:** `x_mic_synth` is registered as a continuous `0..1`
  dial, yet its numeric value is never used as volume, wet/dry blend, or
  probability — it is secretly a 3-state switch (`0` = off, `(0, 0.5]` = 100%
  lead replacement, `(0.5, 1]` = 100% lead replacement + 100% pad layer).
  Saving `0.4` on `techno` (and in `WILD`) does the exact same thing as `0.01`
  or `0.5`.
- **Fix:** Either route `x_mic_synth` through the lead pool / `x_lead_weird`
  (or make its `0..0.5` range a per-visit or per-note probability/blend rather
  than a 100% hijack), and make its value actually scale level or probability.

#### 2. Critical: Pre-strip bus taps leak muted/receded/spotlighted drums into the new desk machines
- **Where:** `engine/desk.scd:1175-1185` (`inBus[\hat]`, `inBus[\snare]`,
  `inBus[\perc]`, `inBus[\kick]`, `inBus[\bass]`, `inBus[\mic]`) and
  `web/crates/spacedub-core/src/dsp/engine.rs:536` (`taps`).
- **What happens:** All four reactive machines (`sdResonator`, `sdVocodeInst`,
  `sdListenA`, `sdListenB`) tap the strips' **input buses** *ahead* of
  `sdStrip` (before `fader`, `mute`, and `ride`). Because the conductor drops
  and fades voices via `.mute` and `.ride` while the sequencer keeps sending
  notes to `inBus`:
  - **`sdResonator`** (which writes straight to `deskBus`, bypassing every
    strip, mute, ride, and `x_space_duck`!) keeps ringing at full level from
    muted hats/snares/perc during drops, breakdowns, `sit out`, `bass and
    voice` spotlights, and `shadows only`! It also ignores the spec's
    guardrail to let `x_space_duck` dip it on kicks.
  - **`sdVocodeInst`** (Drum-Talk mode) keeps playing chord bursts driven by
    muted drums.
  - **`sdListenA`** keeps rattling the spring tank from muted kicks/snares.
  - **`sdListenB`** keeps triggering ring-mod flares on the echo from muted
    snares.
- **Fix:** Tap post-mute/post-ride (or multiply each tap by the strip's
  `(1 - mute) * ride`), and route `sdResonator` onto a return/strip (or duck
  it with `x_space_duck`) so spotlights, washes, and drops actually silence it.

#### 3. Safety deviation: `sdListenB` / `Listen::react` uses 24 dB/oct HPF after ring modulation instead of 48 dB/oct
- **Where:** `engine/desk.scd:901` and
  `web/crates/spacedub-core/src/dsp/creative.rs:248`.
- **Why it matters:** Section 2 of this spec — and `sdRingMod`'s own explicit
  warning comment in `engine/desk.scd:606` (`4.do { wet = HPF.ar(wet, 160) }`)
  — mandates **48 dB/oct** after ring modulation because a 420 Hz carrier
  multiplying 380–460 Hz echo content generates 0–40 Hz difference tones right
  in the subwoofer danger band. `sdListenB` and `Listen::react` only cascade
  two HPFs (24 dB/oct). Even though `creative.rs` tests pass on `techno`, add
  the other two HPF stages so it matches `sdRingMod`'s safety margin.

#### 4. DSP bug: `sdGlitch` / `Glitch` mode 0 (Pitch Escalator) reads past the frozen slice into live audio
- **Where:** `engine/desk.scd:877` and
  `web/crates/spacedub-core/src/dsp/creative.rs:175`.
- **What happens:** Mode 0 advances the read offset as `ph * (2 ** (k / 6))`
  without wrapping modulo `ln`. On repeats `k >= 1` (`rate > 1`), `start + at`
  runs past `start + ln` into newer samples written to the ring buffer during
  the catch itself. Wrap `at` as `(ph * rate) % ln` (or clamp/fade within the
  slice).
- **Related:** `sdGlitch` sits across the entire `deskBus > 180 Hz` (catching
  kick clicks and bass harmonics) and triggers from the sequencer on 8-bar
  boundaries rather than conductor-aware drop/phrase boundaries (12–24 bar
  cooldown).

#### 5. Conflict: `echo.pingpong` crossfades away `echo.head2`
- **Where:** `engine/desk.scd:397` and
  `web/crates/spacedub-core/src/dsp/desk.rs:702`.
- **What happens:** `mix = mix * (1 - pp) + [d, dR] * 1.4 * pp` fades out the
  entire single-loop `mix` — including the second tape head `d2`. On `techno`
  (`echo.head2: 0.78`, `echo.pingpong: 0.65`, wandering to `0.8`), 65–80% of
  the second head disappears. (Also note that feeding `d` into `dR` at unity
  and closing `fb` through `dR` halves the effective per-repeat decay rate
  compared to mono echo — musically fine since Eli liked q252, just worth
  knowing when setting `echo.fb`.)

---

### Unverified Parity & Spec Shortcuts Worth Addressing

- **SuperCollider vs. Rust audio parity is mostly unmeasured on the desk
  machines:** Only the 6 weird leads (`batch7.txt`, with `sdLeadThroat` still
  up to 5 dB off in moving bands) and the 3 late switches were compared across
  engines. `sdResonator`, `sdVocodeInst`, `sdSpecPan`, `sdChop`, `sdGlitch`,
  `sdListenA/B`, and `sdMicSynth` were never run through `scripts/dev-compare.py`.
  `sdResonator` is especially risky because it uses `Ringz` — which `STATE.md`
  explicitly flags for a known 2× level mismatch between SC and Rust. Eli only
  heard **Rust** renders in `/ab`, so the living-room SC engine may sound
  meaningfully different on those machines until measured.
- **Unfinished spec details (mostly documented honestly in `ab/THESES.md`):**
  - `x_vocode_inst` mode 0 (Voice-Plays-Beast) does not mute the dry voice
    (`x_mic_inst`), layering raw voice on top of the vocoder.
  - `x_relay` does not pan its two voices (`-0.35` / `+0.35`) and cannot pair
    the drum-talk vocoder or acid sequence when no mic is loaded.
  - `x_mutate` skips `x_seq` (acid) and `x_micro` (clicks); `x_world_rhythm`
    skips `x_perc` (hand drums); `x_exotic_scale` skips `arp`, `sdResonator`,
    and the microtonal drift on `drone`/`sigh`/`sdLeadSwarm`.
  - `x_fx_listen` triggers ring-mod flares on *every* snare over `0.06` rather
    than on conductor echo throws, and uses a static +4 dB chamber high-shelf
    for bass ripple instead of nudging tunnel/phaser colour.
  - `x_stereo_story` only runs during builds/drops (`bi[\active]`) and skips
    narrowing in sparse pockets / widening on choir blooms and washes.
  - `x_world_rhythm` pool on `techno` and `tech house` left the primary
    `x_world_rhythm` at `0.0`, which leaves Brazil on `x_mic_inst` (via
    `x_mic_brazil: 1`) but drops `x_lead_style`, `x_space_chop`, and
    `x_vocode_src` back to Classic (`pal = 0`) on half the tracks.
  - `x_wildcard` does not filter out beat-heavy guests (`glitch catches`,
    `the drums talk`) on beatless/ambient presets.
  - `x_plot_twist` fakeout fix (q262, leaving bass out of the fakeout) has the
    bass land on beat 1 while drums/chords arrive 2–4 beats late — never
    re-auditioned after changing it, so verify Eli meant that and not "skip
    fakeout cuts on bass-led grooves".
  - `sdChop` lacks `PauseSelf.kr` (minor idle CPU in SC).

---

### Recommended Fix-Forward Order

1. **Fix `x_mic_synth` hijacking `melodica`** (and make its `0..1` range
   meaningful) so `techno` and `halftime` actually play their saved weird/synth
   leads when mic clips are present.
2. **Gate reactive taps (`sdResonator`, `sdVocodeInst`, `sdListenA/B`) by strip
   mute/ride** and duck/route `sdResonator` so drops and spotlights stay clean.
3. **Add the 3rd & 4th HPF stages (48 dB/oct) to `sdListenB` / `Listen::react`**
   and wrap `at % ln` in `sdGlitch` / `Glitch` mode 0.
4. **Run `scripts/dev-compare.py` on `sdResonator` (check `Ringz` gain!),
   `sdVocodeInst`, `sdMicSynth`, `sdListenB`, `sdSpecPan`, and `sdGlitch`** to
   make sure the living-room SC engine matches the Rust `/ab` clips Eli
   approved.
5. **Preserve `echo.head2` when `echo.pingpong > 0`**, and re-audition the
   updated bass-on-the-one fakeout drop (q262) plus `acid throat`'s lead swap
   (q274).

---

## 14. What was done about section 13 (2026-12-31, night)

In both engines, the notes compared (`parity.rs`, passages 112 to 116,
and the fifteen fixtures the changes moved). None of it has been heard.

**The five bugs**

1. `x_mic_synth` is now a share: the voice has the lead in that share of
   thirty-two-bar stretches (drawn from the riddim's seed) and the
   preset's own lead has the rest; 100% is what every value over 0 was.
   Over 50% the pad has its layer, as before. `techno` (40) plays its
   throat, zap and swarm in six stretches of ten; `halftime` (90) its
   square lead in one of ten.
2. The machines that listen to the drums (`sdResonator`, `sdVocodeInst`,
   `sdListenA`/`B`) hear each strip by how open it is: its mute and the
   conductor's ride, not its fader (`gateBus` in `sdStrip`, `Strip::open`).
   A drum that is cut, faded out or in a spotlight's shadow no longer
   rings them. The singing drums dip with the returns on the kick
   (`x_space_duck`). They still go straight to the desk.
3. `sdListenB` / `Listen::react` have four high-passes (48 dB an octave)
   after the ring modulator, as `sdRingMod` has.
4. The glitch catch's rising repeats wrap inside the slice. No catch in
   a break or in the breath before a drop.
5. The ping-pong takes the place of the first head's sound only: the
   second head (`echo.head2`) is heard over it.

**Measured between the engines** (`scripts/dev-compare.py`, techno, the
machine alone, wander off): the vocoder played by the drums within
0.4 dB in every band over 160 Hz; the spectral pan within 0.8; the
glitch catch within 0.6; the echo with the listening flare within 0.7;
the ping-pong with the second head within 0.9. The singing drums within
0.4 dB over 400 Hz and between -1.5 and +3.2 dB in 160 to 400 Hz over
three takes (one take of SuperCollider differs from the next by 1.7
there: a quarter-second resonance is a band 1.4 Hz wide). No doubling.
Not measured: the voice as a synth (it needs a recording on the dev
engine), and the spring's share of the listening effects.

**The shortcuts, built**

- `x_vocode_mute` (rests at 1): where the voice opens the vocoder its own
  notes go to the vocoder only.
- `x_listen_throws` (rests at 0, which is what he chose in q258): the
  flare opens on the conductor's throws into the echo, for the echo's
  time, and not on every loud snare.
- `x_relay_sides` (rests at 1): a relay's first voice 0.35 to the left,
  its second as far right.
- `x_mutate_wide` (rests at 1): the evolving cell on the acid sequence
  and the clicks too.
- `x_scale_wide` (rests at 1): with Hijaz or the double harmonic, the
  arpeggio and the chord the singing drums and the vocoder are tuned to
  move into the scale.
- The groove palette on the hand drums' talking drum. The stereo story
  in two spotlights (narrow in the skeleton, wide in the shadows).
- `techno` and `tech house`: the palette's own choice is Brazil (0.2,
  was 0), so a track that draws it has the chopper and the ostinato on
  the voice's figures.
- The wildcard draws no guest made of the drums where Beatless is at a
  half or more. `sdChop` pauses itself when open.

**Left at first, then built on 2027-01-01**

The reasons given here for leaving five parts were that each was more
work, and for the drift that the spec gave no amounts. Eli asked
whether that was reason enough; it was not, and they are built, each
with a dial that rests at 0 (`spec.md`, "The five the creative batch had
left"):

- `x_relay_wide`: a relay where there is no recording has the acid
  sequence as its first voice where that is up, or else the vocoder as
  an instrument, and the lead answers. The script says where the
  sequence or the vocoder waits (a new gesture, `hold`).
- `x_listen_ripple`: the bass's level brightens the tunnel's ringing
  (its loop's low-pass, not its tuning) and moves the chords' phaser
  up. The chamber's lift stays as it was.
- `x_just`: the sigh's notes and the swarm's toward pure intervals over
  the root (the major third 14 cents down, the minor third 16 up). The
  drone's notes were pure already. The amounts are the agent's.
- `x_stereo_blooms`: a quarter wider for a choir's bloom and through
  the wash.
- `x_glitch_spare`: the kick's strip and the three bass strips play on
  through a catch. Their echoes are caught, and so is what the drum
  bus adds to the kick.

Not in these: the acid line and the vocoder have no side in a relay
(the lead is to the right, they stay where they are), and a bloom's
width is the four sixteenths after its shadows start, not their whole
length.

- The fakeout (q262) and `acid throat`'s lead (q274) are questions for
  him, in `docs/LISTENING.md`.
