# Spacedub Visualizer — Optical Desk v2 Spec (Living Liquid Plate)

Status: **Next-steps specification (2027-01-01)**, written directly from Eli's first live-motion feedback on the Optical Desk prototype (`b8bbc46`, `VISUALIZER_OPTICAL_DESK_SPEC.md`, `panel/static/viz/worlds/12_optical_desk.js`).

> **Built, 2027-01-01 (its first slice):** `STATE.md` says what was built, what was measured, and where the build departs from this paper and why (the bodies are lenses and not drawn wax; the paint is carried by them and not along the plate's current; nothing follows pitch; several of section 6.1 C's knobs wait).

> **Built, 2027-01-01, night (a third pass, from his word on the first slice in motion):** the hats are rain on the liquid, pitch is a place and a colour (the bass's and the chords' from the score, the tune's heard through the analyser), the track's sections move the view and the current, every hit shoves the bodies, and section 6.1 C's knobs are in but the panel's second tap (6.2). `STATE.md` has it.

> **Hard invariant (unchanged):** **60 fps is non-negotiable** on MacBook Pro and phone (`< 1%` late frames, zero consecutive misses, zero raymarching, zero per-frame allocations, dynamic governed resolution via `engine.js`). No thin lines, no hard polygon corners, always rich 5-tone OKLab color (never dead black, never muddy gray soup, never whiteout).

---

## 1. Eli's Feedback vs. Current Implementation (Root-Cause Audit)

Every one of Eli's five observations maps directly to concrete mechanisms in `12_optical_desk.js` and `director.js`:

| # | Eli's Thought | What the Current Code (`b8bbc46`) Actually Does | Root Cause | v2 Next Step |
| --- | --- | --- | --- | --- |
| **1** | *"the image is too static it should actually flow sort of lava lamp style. its flowing should be driven by the melodic visitors/instruments."* | `tPlateA/B` is baked once per track and sampled at one static `uv1`. Camera drift (`cx`/`cy`) oscillates at `0.031 rad/s` (~200 s period — imperceptible). All UV warps (`d`) are tiny (`<= 0.04`) and snap straight back after each hit. Wet bus `uVel` is `0.11` with ~0.7 s decay, and takes **zero** input from melodies or visitors. | The dry painting itself has **no continuous internal motion**, and flow speed is purely tempo/build-driven rather than melody-driven. | **Living Liquid Plate:** (a) Dual-phase continuous flow advection of `tPlate` along `tField.RG`, plus (b) an analytical **Lava-Lamp Convection Field** (6–7 buoyant, merging/splitting viscous oil masses refracting the Plate in OKLab), whose thermal speed, buoyancy, and steering are directly driven by melodic instruments and visitors. |
| **2** | *"in general melodic elements are way too subtle in the viz."* | (1) `director.js` `STRIPS` omits `melodica`, `horn`, `siren`, `sigh`, `drone`, `perc`, `growl`, `mid`, and `tape` stems even though both engines already send all 26 meters! (2) `micinst` reveals are silently dropped by `director.js`. (3) **Sparse-hit meter bug:** `pres[n]` decays over `0.7 s` and multiplies attacks; a sparse `stab`/`skank`/`snare` every 2–4 s fires while `pres` is near `0`, choking the hit before the 10 Hz meter arrives! (4) `stab`/`organ` blend `uTone[1]`/`uTone[2]` onto a plate already made of `uTone[1]`/`uTone[2]`. (5) Visitors add only `0.005–0.013/step` in `ADVECT`, with `horn` and `sigh/drone` centered half off-screen! | Missing strip telemetry, sparse-hit meter choking, low-contrast same-tone chord tints, and tiny faint visitor smudges. | Read all 25 musical strips + fix `micinst` + decouple **desk fader/mute gate** (`inp.desk`) from **live meter boost** + wire 60 Hz real-time audio spectrum (`SD.analyser()`). Give chords and visitors bold, distinct fluid-driving and luminous OKLab roles across the active canvas. |
| **3** | *"the flashing ( i think its hats?) is too distracting, maybe some effect on top instead? sparkles? confetti?"* | Each `HAT` event adds `exp(-dot(a,a)/0.06)` (radius `0.245` screen heights — nearly half the screen tall!) × `(0.08 + 2.0 * gn.r)` × `uHeartC` directly to `emit` for `90 ms`, triggering `post.js` bloom (`knee = 0.2`) 8–16 times/sec at random positions. Secondary flash culprits: `spaceChop` toggles a square wave at **8 Hz** on 19+ presets (`x_space_chop = 0.4`), `snare` `sheen` flashes a `0.56`-radius disc for `100 ms`, and `kick` flashes a `0.22`-radius disc at center for `90 ms`. | High-frequency drum hits are rendered as giant, short-lived area flashes baked into bloomed `emit`. | Remove giant area flashes from `VIEW` and tame `spaceChop` 8 Hz flicker. Add a **1-draw-call GPU Foreground Sparkle & Confetti Overlay** (`world.overlay(...)`, 96–160 soft-edged bokeh sparkles / rounded tumbling confetti petals, `< 0.06 ms`), spawned cleanly by hats, shakers, `perc`, and high-frequency audio flux with graceful `0.6–1.6 s` drift and twinkle. |
| **4** | *"the bass being a hole in the center is something, but not quite wgat i want. its movement is cool and strong enough. but id love a wy for it to be a more coherent part of the underlying image somehow."* | `Orbital basin` (`uArch == 1`, heavily favored by `steppers`, `gravity_well`, `ferrofluid`, `zion_orbital`, deep/reese presets) bakes a dark circular pit (`fPool = 0.9 * exp(-sq(R/0.15))`, `fNear = -0.35`) right at `uFocal`. Held bass (`uDeepen`) darkens low-`B` right inside that pit (`c.x *= 1 - 0.2 * uDeepen * (1 - B)`), and `kick` ALWAYS punches radially outward from `uCentre` — turning bass + kick into a pulsing dark bullseye hole in the middle of the picture. | Low-end energy is concentrated into a fixed circular dark cavity at screen center instead of moving the painting's own forms. | Retire `Orbital basin`'s literal dark center pit (replace with asymmetric **Tidal Eddy** currents). Keep the **strong, physical movement**, but make **bass** the deep mass, gravity, buoyant swell, and viscous stretching of the **lava-lamp bodies and whole liquid plate**, and make **kick** a coherent traveling pressure heave radiating along the active liquid mass / archetype axis with no dark hole punched at its origin. |
| **5** | *"in general im hoping for more interaction and movement from more audio signal to end up in the viz"* | `12_optical_desk.js` never reads `L.subRms`, `L.peak`, `L.limiterGr`, `F.chordTurn`, `F.chordApproach`, `F.flip`, `F.hollow`, `X.recede`, `X.smear`, `X.swell`, `pat.hat[2]` (openness), live desk filter/echo/phaser/chorus/ring knobs, `growl`/`mid`/`melodica`/`horn`/`siren`/`sigh`/`drone`/`perc`/`tape` strip meters, or `SD.analyser()` (already wired in `web/app/bridge.js`!). | Rich real-time audio signals (meters, FFT spectrum, desk controls, conductor states, score details) are already generated by the engine but dropped before the shader. | Build a **Full-Spectrum Audio Signal Layer** in `director.js` (all 25 strip meters + 60 Hz `fs.audio` 5-band FFT/centroid/flux when `AnalyserNode` is available + clean fallback synthesis + live desk knob/fader reads + unused score/conductor cues) so every audible layer visibly interacts with the fluid, light, and sparkles. |

---

## 2. Pillar 1 — The Living Liquid Plate (Lava-Lamp Flow Driven by Melodies)

### 2.1 Upgrading the Metaphor: From "Printed Poster" to "Overhead Liquid-Light Plate"
The core Optical Desk idea — painting a deterministic Track Plate from each track's musical DNA (`seed`, `root`/`mode`, chord intervals, bass contour, skeleton, feel dials) — stays intact. What changes is the **material**: instead of a rigid print that briefly jiggles on drum hits, the Track Plate is **dyed immiscible oil and warm illuminated liquid suspended on an optical plate** (matching `VISUALIZER_CREATIVE_DIRECTION.md` §3 Pillar 4).

To stay razor-sharp (never blurring into gray fluid-sim mud) AND rock-solid at 60 fps, the liquid motion combines **two lightweight GPU mechanisms** inside `VIEW`:

#### A. Dual-Phase Continuous Plate Flow (No Static Wallpaper, No Blur Drift)
Instead of sampling `tPlate` at one frozen `uv1`, the base Track Plate flows continuously along its own topology (`tField.RG`) plus a slow convective curl:
- Maintain a monotonic, melody-accelerated phase `uPlateFlow` (advanced in JS: `plateFlow += real * flowRate`).
- Sample `tPlate` at two half-cycle offset advections:
  - `p0 = fract(uPlateFlow)`, `p1 = fract(uPlateFlow + 0.5)`
  - `w = abs(2.0 * p0 - 1.0)` (smooth triangle blend: `smoothstep(0.0, 1.0, w)`)
  - `uvA = uv1 - flowDir * (p0 - 0.5) * flowSpan`
  - `uvB = uv1 - flowDir * (p1 - 0.5) * flowSpan`
  - Blend in OKLab (`lmix`) so colors never muddy during half-cycle handoffs.
- **Performance guard:** During the 1.8 s track-to-track crossfade (`uMix > 0.001`), temporarily drop to single-phase sampling per plate so total plate texture fetches stay `<= 2` at all times.
- **Bonus:** External Approach B paintings loaded via `setPlateTexture(tex)` automatically flow smoothly along their derived `tField.RG` currents too!

#### B. Analytical Lava-Lamp Convection Field (Coalescing Viscous Oil Masses)
Layered coherently *into* the same `VIEW` pass (not pasted flat on top!) is a **6-body smooth metaball / viscous-wax scalar field** `M(sp)` with exact closed-form analytical gradient `∇M(sp)`:

```glsl
// 6 buoyant liquid-oil bodies: uBlobPos[i] = (x, y, radius, heat), uBlobTint[i] = (hueShift, depthBias, aspectStretch, phase)
float M = 0.0;
vec2 gradM = vec2(0.0);
vec3 blobWeight = vec3(0.0); // tracks weighted warm/cool/heart dominance across merging bodies
for (int i = 0; i < 6; i++) {
  vec2 q = sp - uBlobPos[i].xy;
  // Gentle organic distortion from the track's own current field so blobs are never rigid circles
  q += fl * (0.06 * uBlobPos[i].z) + vec2(q.y, -q.x) * (0.12 * sin(uFlowT * 0.4 + uBlobTint[i].w));
  q.x /= uBlobTint[i].z; // buoyant vertical/horizontal stretching as blobs rise or shear
  float r2 = uBlobPos[i].z * uBlobPos[i].z;
  float denom = dot(q, q) + 0.18 * r2;
  float contrib = r2 / denom;
  M += contrib;
  gradM += (-2.0 * r2 / (denom * denom)) * q; // exact analytical normal (zero extra samples!)
  blobWeight += contrib * vec3(uBlobPos[i].w, uBlobTint[i].x, uBlobTint[i].y);
}
```

Why this looks unmistakably like a **lava lamp** and stays **coherent with the Track Plate**:
1. **True merging, necking, and splitting:** Because `M` sums smooth inverse-quadratic potentials, two blobs passing near each other naturally reach out, form a glowing viscous bridge/neck, coalesce into one larger undulating body, and pinch cleanly apart as thermal currents pull them in different directions.
2. **Optical coherence (made of the Plate, not stickers):**
   - `body = smoothstep(0.75, 1.35 + 0.35 * uSoft, M)` defines the thick interior of the liquid wax/oil mass (always soft-edged, zero hard lines).
   - `rim = smoothstep(0.55, 1.0, M) * smoothstep(1.55, 0.95, M)` defines the translucent pooled-pigment boundary meniscus.
   - **Refraction:** `gradM` bends the `tPlate` sampling coordinates inside and around the blobs (`uvRefract = uv1 - clamp(gradM, -2.5, 2.5) * 0.045 * body * uMove`), so the Track Plate's marbled strata and grain visibly lens, stretch, and curve *through* every moving lava-lamp lobe!
   - **5-Tone OKLab Materiality:** Inside `body`, the fluid shifts richly between the mood's Primary Wash, Counter-Wash, and Luminous Heart (`lmix`) based on local `heat` (`blobWeight.x / M`), while `rim` pools slightly richer chroma (`c.yz *= 1.0 + 0.25 * rim`) and catches directional chord light via `dot(normalize(gradM), uLight)`.
3. **Zero GPU threat:** 6 iterations of simple 2D vector arithmetic (`dot`, division) with zero texture reads inside the loop = **~0.12–0.18 ms** on desktop GPU.

### 2.2 Melodic-Driven Lava-Lamp Physics (CPU Update, Zero Allocations)
The 6 liquid-oil bodies run a lightweight, deterministic, frame-rate-independent thermal simulation in `update()` (6 pre-allocated objects `{ x, y, vx, vy, r, heat, phase, stretch }`):
- **Thermal Buoyancy (Lava-Lamp Cycle):**
  - Each blob has a `heat` value (`0..1`). Warm blobs (`heat > 0.5`) gently rise; cool blobs near the top lose heat and sink; blobs near the bottom reheat from the "lamp base" — creating continuous, hypnotic, never-repeating convective circulation even during quiet ambient stretches.
  - Soft pairwise repulsion/attraction + gentle circulation along the track's own archetype flow (`driftA` / `tField` bias) keeps blobs continuously crossing, merging, and separating across the full frame (adapted cleanly to portrait aspect ratios!).
- **Melodic Instruments & Visitors Directly Drive the Lamp:**
  - **Melodic Energy (`melDrive` = combined live activity of `melodica`, `horn`, `siren`, `stab`, `skank`, `organ`, `sigh`, `drone`, `voice`, plus `fs.audio.mid` & `presence`):**
    - Directly scales convective flow velocity (`1.0×` at rest → up to `3.2×` during active melodic passages) and accelerates `uPlateFlow`!
    - Injects **thermal bursts** into the blobs' `heat`, causing resting blobs to swell, elongate (`stretch`), detach, and rise into active circulation!
  - **Melodic Pitch / Spectral Centroid (`fs.audio.centroid` + active chord/bass register):**
    - Raises or lowers the neutral buoyancy line (`yEquilibrium`) so high melodic runs pull the glowing liquid masses buoyantly upward and brighten their translucent cores, while low warm chords let them settle into deep lush pools.
  - **Chord Changes (`F.chordTurn` / `F.chordApproach`):**
    - Smoothly rotates the circulation torque and nudges blobs across each other so every harmonic change visibly turns the lava-lamp tide.
  - **Visitors (`melodica`, `horn`, `siren`, `sigh`, `drone`, `voice`/`micinst`):**
    - Each active visitor physically **steers** 1–2 assigned blobs (e.g. `melodica` leads a luminous sinuous pair weaving across mid-frame; `siren` pulls a sweeping orbital current; `horn` pushes a warm broad swell from the flank; `sigh`/`drone` lifts the whole lamp buoyantly upward) while simultaneously painting bold, rich flowing ink into the Wet Bus (`tCanvas`)!
  - **Reduced Motion (`ctx.reduced`):** Freezes blob translation and plate advection; expresses melodic heat and chord harmony through calm internal OKLab luminosity and color temperature breathing.

---

## 3. Pillar 2 — Making Melodic Elements Bold, Distinct & Unmistakable

### 3.1 Fixing the Three Silent Bugs Suppressing Melodies Today

1. **Fix Sparse-Hit Meter Choking (`12_optical_desk.js`):**
   - *Old bug:* `pres[n]` multiplied every score attack (`stab`, `skank`, `organ`, `snare`, `kick`) by `L.strip[n] / 0.5` with a `0.7 s` decay. Any instrument with `> 1 s` between hits (dub stabs, one-drop snares, skanks, horns) had `pres ≈ 0` at onset and missed the attack waiting for a 10 Hz meter!
   - *Fix:* Split channel drive into **two honest factors**:
     - **Desk Gate (`gate[n]`):** Read directly from `inp.desk` (`strip + '.mute'` and `strip + '.fader'`, when available): `0` when muted or fader at floor, scaling smoothly with fader position (`0..1.35`). So pulling a fader down or muting a strip on the Board STILL silences that channel immediately and honestly!
     - **Live Energy (`energy[n]`):** Combine `max(scoreEnvelope * gate[n], liveMeter[n])` (and `fs.audio` band energy where applicable). Result: scored sparse hits (`stab`, `skank`, `organ`, `snare`) ALWAYS land with full crisp timing on frame 0, fader mutes silence them immediately, fader boosts amplify them, AND un-scored live playing (melodic visitors, acid squelch, live mic, loaded tapes) drives the visuals directly via `liveMeter[n]` + 60 Hz FFT!

2. **Expand `director.js` Strip Telemetry from 12 to All 25 Musical Strips:**
   Update `STRIPS` in `panel/static/viz/director.js` to read every active strip already emitted in `meters[6..]`:
   ```js
   const STRIPS = [
     'bass', 'growl', 'mid',
     'kick', 'snare', 'hat', 'perc',
     'stab', 'skank', 'organ',
     'melodica', 'horn', 'siren', 'sigh', 'drone',
     'mic', 'news',
     'tape', 'tdrums', 'tbass', 'tvocals', 'tother',
     'echo', 'spring', 'chamber',
   ];
   ```

3. **Fix `micinst` Visitor Drop (`director.js`):**
   `viz.rs` emits `"v":"micinst"` on `reveal` gestures when the voice-as-an-instrument plays (`x_mic_inst`), which `director.js` currently ignores because `VISITORS` only lists `'voice'`. Map `g.v === 'micinst'` into `V.voice` (or a dedicated `V.micinst` summed into the vocal-melodic channel).

### 3.2 Bold, Non-Overlapping Visual Vocabulary for Every Melodic Voice

No more tinting `uTone[1]` onto a plate already painted in `uTone[1]`. Every melodic voice gets **both** a **motion/flow contribution** (lava-lamp physics) AND a **high-contrast, pleasing OKLab color/light contribution**:

| Melodic Voice | Motion / Flow Role (Lava Lamp & Plate) | Optical / Color Role (Dry + Wet Bus) |
| --- | --- | --- |
| **`stab`** | Launches a broad **thermal current sweep** from the chord's azimuth (`uLight`), pushing nearby lava-lamp blobs and accelerating plate flow for `~0.9 s`. | Pours a rich, unmistakable **directional warm-heart & iridescent counter-hue glaze** across the raised blob contours (`gradM`) and relief (`f1.b`), plus a soft glowing core lift (`+0.12` OKLab `L` on lit slopes) so every dub chord visibly lights the room. |
| **`skank`** | Injects crisp, syncopated **alternating lateral shear eddies** (left on odd offbeats, right on even offbeats) that gently rock and pinch the liquid menisci. | High-chroma **chromatic rim accent** along both the lava-lamp blob boundaries (`rim`) and plate seams (`f1.a`), alternating warm/cool hue split left ↔ right with a slightly fuller decay (`0.22 s` instead of `0.14 s`) so offbeats read rhythmically without flashing. |
| **`organ`** | Sustains gentle **internal thermal convection** (buoyant upward lift inside mid-depth blobs) that keeps the liquid breathing and turning while chords hold. | **Luminous inner pocket glow:** warms the translucent interiors of the lava-lamp bodies with a contrasting harmonizing tone (shifted `+35°` in OKLab from the primary wash so it ALWAYS contrasts!) and subtle undulating rotary/phaser shimmer when `x_chorus`/`phaser` is active. |
| **`chordTurn` / `chordApproach`** | `chordApproach` subtly builds lateral current tension in the last beat before a change; `chordTurn` rotates the convective circulation angle and shifts blob target heights. | Smoothly rotates palette warmth (`±12°` OKLab) and sweeps light direction (`uLight`) noticeably on every new chord bar. |
| **`melodica` / Synth & Weird Leads** (`strip.melodica` + `Vs.melodica` + `audio.presence`) | **Hero flow driver:** Directly steers the fastest, most fluid lava-lamp current across mid-frame, stretching and splitting blobs along its path; vertical height tracks `fs.audio.centroid` (or live meter contour) so the path visibly **sings up and down with pitch**! | Paints a **vivid, unmistakable silk-ribbon pigment stream** in `tCanvas` (3× stronger deposit rate than v1, wider soft core `0.07`, rich Luminous Heart + emerald/gold counter-hue) that rides the plate's currents and echoes into trailing ribbons. |
| **`horn`** (`strip.horn` + `Vs.horn`) | Broad, stately **buoyant pressure wave** entering cleanly inside the frame (`x = ±0.35`, NOT off-screen at `-0.5 * ext.x`!) that swells and nudges the nearest lava-lamp masses across the canvas. | Deep, warm **molten amber-copper luminous wash** blooming into `tCanvas` and glazing the blob rims as it sweeps across. |
| **`siren`** (`strip.siren` + `Vs.siren`) | Creates a smooth **traveling vortex swirl** orbiting through the active frame, visibly curling the lava-lamp necks and pulling trailing wet ink into a curved arc. | Sweeping **curved searchlight ribbon** (larger, soft luminous wake rather than a tiny mechanical dot) in vivid coral/gold accent tint, trailing long cooling echoes in `tCanvas`. |
| **`sigh` / `drone`** (`strip.sigh`, `strip.drone` + `Vs.sigh`, `Vs.drone` + `X.swell`) | Expands global buoyancy and softens surface tension so the lava-lamp masses grow large, translucent, and weightless across the whole frame (NOT pinned off the bottom edge!). | Wide, enveloping **atmospheric luminous veil** rising smoothly through the mid-and-upper canvas in translucent twilight-aqua/violet counter-wash. |
| **`voice` / `mic` / `micinst` / `news`** (`strip.mic`, `strip.news`, `Vs.voice`) | Pulses smooth **concentric buoyant ripples** radiating from an active off-center focal point inside the frame, gently vibrating blob edges in sync with speech/vocal syllables (`strip.mic`/`news` + `audio.presence`). | Warm refractive **vocal-resonance rings** and glowing inner halo blooms in `tCanvas` (100% abstract, zero text). |
| **`growl` / `mid` / Acid Squelch** (`strip.growl`, `strip.mid`, `dna.acid`, `dna.reese`) | Drives lively **internal viscous undulation & surface-wave folding** along the lava-lamp blob contours (`q` wobble) — making dubstep growls, Reese basses, and acid squelches visibly churn and ripple inside the liquid bodies! | Shifts **iridescent hue-splitting** along the blob menisci (`rim`) in proportion to `strip.growl` + `audio.centroid`, giving harmonic bass/acid textures electric visual richness without neon clutter. |

---

## 4. Pillar 3 — Replacing Distracting Flashing with Foreground Sparkles / Confetti

### 4.1 Removing All Distracting Area Flashes
1. **Remove `uHat` giant area flash from `VIEW`:** Delete the `0.245`-radius `glint * seam * (0.08 + 2.0 * gn.r)` flash loop in `12_optical_desk.js`. Hats no longer flash the background painting or trigger broad bloom halos.
2. **Tame secondary flash sources:**
   - **`kick`:** Remove the sharp `0.6 * a * exp(-k.x / 0.09) * exp(-sq(rp / 0.22))` 90 ms center flash; replace with smooth traveling refractive compression & gentle crest luminosity (`tau = 0.24 s`).
   - **`snare`:** Replace the huge `0.56`-radius 100 ms white-hot `sheen` flash with a slightly slower, richer **OKLab color bloom** (`tau = 0.28 s` dry + lush flowing pigment in `tCanvas`) that feels like warm dyed ink blooming in water rather than a camera strobe.
   - **`spaceChop`:** Stop strobing the entire outer frame on a hard 8 Hz square wave whenever `x_space_chop > 0`. Instead, scale chop visibility by actual audible wet/chop modulation, smooth its envelope (`tau = 0.08 s`), and apply it gently to the **wet return trails** (`-40%` soft rhythmic breathing bands) rather than strobing the dry background plate.

### 4.2 Dedicated Foreground Sparkle & Confetti Overlay (`world.overlay`)
Instead of baking hat motion into the liquid background, render a **dedicated foreground particle layer** floating *above* the liquid-light canvas — creating instant, magical foreground/background depth!

#### Architecture (60 FPS Safe: 1 Draw Call, `< 0.06 ms` GPU Cost)
- Add a clean 1-line optional hook in `panel/static/viz/engine.js` right after `paint.view(...)`:
  ```js
  paint.view(post.flat, SW / SH, VW, VH);
  if (world.overlay) world.overlay(post.flat, SW / SH, VW, VH);
  ```
- Inside `12_optical_desk.js`, allocate a single reusable `THREE.InstancedBufferGeometry` (a unit quad) with **`MAX_PARTICLES = 144`** (96 on `LOW` tier) instances — **zero allocations after `init()`**, updated in place in a flat `Float32Array` attribute buffer each frame, rendered in **1 single additive/premultiplied-alpha draw call** into `post.flat` at `(0, 0, VW, VH)` (so particles automatically inherit `post.js` Looks, soft bloom, tone mapping, and dynamic resolution scaling!).
- Because each particle is only `~8–28 px` wide, total overdraw is `< 2%` of the screen — virtually free even on Retina MacBooks and 3× phones.

#### Visual Design ("Sparkles / Confetti", Soft & Tasteful — Zero Hard Polygons!)
Each particle has a continuous `shape` parameter (`0..1`) rendered analytically in its tiny quad fragment shader:
- **`shape ≈ 0` — Optical Bokeh Sparkle** *(closed hats, fine high-freq air, spring shimmer)*: creamy circular out-of-focus light mote with a warm luminous pin-center and a soft 4-lobe radial diffraction twinkle (`pow(cos(2θ), 2)` gently tapered so there are zero thin lines!).
- **`shape ≈ 1` — Soft Luminous Confetti Petal / Lozenge** *(open hats, shakers, claps, `perc`, melodic peaks)*: softly feathered rounded elliptical petal/pill that gently **flutters and tumbles** as it drifts (simulated 3D flutter via smooth scale oscillation `0.35 + 0.65 * abs(cos(spin))` + subtle specular catch-light when face-on!).
- **Color Discipline (Always Harmonious, Never Garish):** Every particle draws its color from the active track's **5-tone OKLab palette** — Luminous Heart (`uTone[3]`), lightened Primary Wash (`uTone[1]`), lightened Counter-Wash (`uTone[2]`), and soft iridescent pastel shifts (`±25°`) — so sparkles and confetti always look like they belong to the painting's light world!

#### Audio-Driven Spawning & Gentle Physics
First, expose **`evs[i][2]` (duration / openness)** on `HAT` and `SNARE` events in `director.js` (`e.dur`, already present in `viz_score`!). Then:
- **Closed Hi-Hat** (`HAT` event with short `dur < 0.35`, or high-freq `audio.air` onset): spawns **2–3 small crisp bokeh sparkles** (`r = 0.008–0.015`, life `0.55–0.9 s`) near the bright crests/rims of the active lava-lamp bodies, twinkling smoothly up (`35 ms` attack — never a jarring pop!) and drifting gently along the local fluid flow.
- **Open Hi-Hat / Shaker** (`HAT` event with longer `dur >= 0.35` or sustained `audio.air` energy): releases a **graceful fluttering shower of 5–8 soft colorful confetti motes** (`r = 0.014–0.026`, life `1.0–1.8 s`) that arc gently outward and float lazily across the foreground, tumbling and catching warm glints.
- **Hand Percussion / Machine Perc** (`strip.perc` / `Vs.perc` bursts): spawns warm golden-amber buoyant ember-confetti motes drifting upward from the active flow spine.
- **Spring Reverb Strike (`X.springStrike`):** releases a brief shimmering cascade of tiny pinpoint water-glint sparkles across the mid-frame.
- **Drop Return (`F.dropSecs < 0.2`):** releases a celebratory, unhurried rising veil of 16–24 soft confetti petals drifting slowly outward across the newly opened canvas (graceful, never explosive clutter).
- **Cloud Freeze (`X.cloudFreeze`):** suspends all active sparkles and confetti mid-air in glittering stillness!
- **Tape Brake (`X.tapeBrake`):** slows particle drift and lets them gently settle downward before springing back on release.
- **Knobs & Accessibility:**
  - `detail` knob (`0..1.5`) scales sparkle/confetti density and crispness (`0` = subtle minimal dust; `1` = balanced sparkles & confetti; `1.5` = lush festive drift).
  - `reducedMotion`: holds particles stationary with slow gentle fade-in/out twinkle (no flying motion).

---

## 5. Pillar 4 — Coherent, Integrated Bass & Kick Weight (Retiring the Center Hole)

Eli's note here is gold: *"the bass being a hole in the center is something, but not quite wgat i want. its movement is cool and strong enough. but id love a wy for it to be a more coherent part of the underlying image somehow."*

### 5.1 Retiring the Center Hole
1. **Rework Archetype 1 (`Orbital basin` → `Tidal eddy`):**
   - In `BAKE` (`12_optical_desk.js` lines 84–96), remove the circular central dark pit (`fPool = 0.9 * exp(-sq(R / 0.15))`, `fTrough`, `fNear = -0.35 * exp(-sq(R / 0.18))`).
   - Replace it with an **asymmetric sweeping spiral current / S-curve tidal eddy** whose dark shadowed troughs curve gracefully *around* and *through* the composition rather than forming a circular black hole at `uFocal`.
2. **Remove dark-pit concentration on bass hold:**
   - Instead of darkening only `1.0 - B` (which targeted the dark center pit), let held bass enrich **chromatic saturation and deep translucent contrast across the entire lower-depth strata and lava-lamp troughs** (warm/cool chromatic shadow shift in OKLab rather than crushing lightness to black at one spot).

### 5.2 Making Bass & Kick Coherent, Physical Parts of the Flowing Liquid
Preserve the **bold, unmistakable physical strength** Eli praised, channeled coherently through the whole image:

- **Sub & Bass (`notes.bassHold`, `notes.bassPitch`, `notes.bassSlideLean`, `live.subRms`, `strip.bass`, `audio.sub`):**
  1. **Coherent Viscous Swell of the Lava-Lamp Bodies:** Strong sub/bass energy physically **swells the volume and fullness** (`+18–28%` radius & refractive lens depth) of the active lava-lamp masses so the whole liquid body visibly breathes with the bassline's weight — no separate hole object required!
  2. **Gravitational Axis & Pitch Buoyancy:** `notes.bassPitch` smoothly tilts the entire liquid's gravitational axis and shifts the vertical equilibrium of the heavy lower strata and large oil masses (`low sub = heavy settled gravity`, `higher bass notes = buoyant upward lift`).
  3. **Slide Lean & Current Bend:** `notes.bassSlideLean` leans the entire lava-lamp cluster and underlying Track Plate smoothly sideways ahead of pitch glides, while `bassHold + subRms` bends the Track Plate strongly along its own natural `tField.RG` flow vectors (`~1.6×` stronger cohesive flow displacement than v1, smoothly damped so it feels heavy and liquid, never jittery).
  4. **Growl / Mid-Bass / Wobble (`strip.growl`, `strip.mid`, `dna.reese`, `audio.lowMid`):** Drives coherent **internal undulating wave-folds** along the boundaries of the lava-lamp masses so heavy dubstep wobbles and house/techno basslines literally ripple the liquid's body.

- **Kick (`KICK` events + `notes.kickAnticipate` + `strip.kick`):**
  1. **No fixed center hole-punch:** Instead of always emitting a circular ring from a dark dot at `uCentre`, each kick launches a **coherent traveling structural wave** aligned with the active composition:
     - *Stratified Horizon:* a bold horizontal-curved buoyant swell rolling smoothly upward from the lower strata through the lava-lamp bodies.
     - *Tidal Eddy / Braided Currents:* a sweeping refractive pressure surge flowing outward along the main liquid spine / from the drifting centroid of the largest lava-lamp mass (which moves smoothly across the frame — never parked as a dark bullseye!).
     - *Layered Veils:* a deep undulating ripple parting and lifting the translucent vertical curtains and oil blobs.
  2. **Tactile Strength Preserved:** Keep strong refractive displacement (`0.05–0.065`) and a brief buoyant expansion of the lava-lamp blobs (`+10%` elastic heave on onset, `0.5`-step gentle pre-onset crouch from `kickAnticipate`) so every kick lands with undeniable weight in the painting itself.

---

## 6. Pillar 5 — Full-Spectrum Audio Signal Pipeline

To fulfill *"more interaction and movement from more audio signal to end up in the viz"*, expand the signal pipeline cleanly in two phases so Phase 1 ships immediately with **zero Rust/SuperCollider engine changes** and full parity:

### 6.1 Phase 1: Complete Browser-Side Signal Extraction (Immediate, Zero Engine Changes)

#### A. Real-Time 60 Hz Audio Spectrum (`fs.audio` in `director.js` + `viz.js`)
In the browser engine (`web/`), `SD.analyser()` (`web/app/bridge.js` line 439) ALREADY taps the live master audio output with a `4096`-point FFT! (And on `panel/`, if the user is listening via the browser stream `<audio>` element, we can optionally attach a non-invasive `AnalyserNode` tap if same-origin/unlocked; otherwise it gracefully falls back.)
- Pre-allocate one `Uint8Array(2048)` (or `Float32Array`) in `viz.js` / `director.js` — **zero per-frame allocations**.
- Once per frame (`~0.04 ms` CPU!), read frequency bins and compute into `fs.audio`:
  - `hasFft`: `0` or `1` (whether real 60 Hz FFT audio is feeding this frame).
  - **5 perceptual frequency bands (normalized `0..1`, fast attack / musical release):**
    - `sub` (`20–85 Hz`) → reinforces coherent bass liquid weight & lava-lamp swell.
    - `lowMid` (`85–280 Hz`) → reinforces warm bass harmonics, kick body, lower-blob thickness.
    - `mid` (`280–1500 Hz`) → reinforces chords, organ, warm melodic body, convective flow speed.
    - `presence` (`1500–5000 Hz`) → catches melodica, synth/weird leads, horn, acid squelch, vocal formants, snare snap at **full 60 Hz** → directly steers melodic lava-lamp flow & wet ribbon brightness!
    - `air` (`5000–16000 Hz`) → catches hats, shakers, cymbals, spring/chamber sheen → directly drives foreground sparkle/confetti twinkle & micro-spawning!
  - **`centroid` (`0..1`):** Spectral brightness center of mass → captures real-time **filter sweeps, acid squelch, phaser sweeps, and melodic pitch register** at 60 Hz! Drives lava-lamp vertical buoyancy and iridescent meniscus temperature!
  - **`flux` (`0..1`) & `melFlux` (`0..1`):** Positive frame-to-frame spectral increase (total and mid+presence only) → catches un-scored melodic note onsets, vocal phrases, acid runs, and loaded-tape hits at 60 Hz!
  - **Seamless Fallback (`hasFft === 0`):** When playing on `panel/` through room speakers only or in offline `dev.html`, `director.js` populates the exact same `fs.audio` fields from the 25 strip meters (`L.strip.*`), `L.subRms`, `fs.notes`, `fs.events`, and `desk` filter/squelch state so the shader always reads one unified interface with zero dead branches!

#### B. Full 25-Strip Meters + Honest Desk Gate (`director.js`)
- Read all 25 strips (`bass`, `growl`, `mid`, `kick`, `snare`, `hat`, `perc`, `stab`, `skank`, `organ`, `melodica`, `horn`, `siren`, `sigh`, `drone`, `mic`, `news`, `tape`, `tdrums`, `tbass`, `tvocals`, `tother`, `echo`, `spring`, `chamber`) into `fs.live.strip`.
- Also compute `fs.live.gate[n]` from `inp.desk` (`n + '.mute'`, `n + '.fader'`) so fader/mute honesty works instantaneously even on sparse hits.
- Map **Tape Stems** cleanly so external audio files (`tape`, `tdrums`, `tbass`, `tvocals`, `tother`) play the Optical Desk too:
  - `tbass` → bass liquid weight & swell
  - `tdrums` → kick/snare wave + sparkle spawns
  - `tvocals` / `tother` / `tape` → melodic lava-lamp thermal flow & glowing wet pigment streams!

#### C. Live Desk Controls & Unused Score/Conductor Cues
Wire the rich signals ALREADY present in `inputs.desk`, `score`, and `director.js` that `12_optical_desk.js` currently ignores:
- **`L.subRms`, `L.peak`, `L.limiterGr`:** `subRms` directly enriches bass swell; `limiterGr` adds warm analog optical compression/saturation heat when the master bus is pushing hard.
- **`inp.desk` live FX controls:**
  - `bus_sweep` / `desk.sweep` → lifts fluid buoyancy and translucent airiness directly when Eli turns the sweep knob.
  - `echo.fb` & `echo.time` → directly scales wet bus trail persistence and repeat spacing.
  - `x_chorus` / strip `phaser` → adds smooth iridescent chroma phase-drift along the lava-lamp rims.
  - `x_ring` / `x_resonator` / `x_tunnel` → adds subtle crystalline shimmer / deeper concentric echo resonance in the wet bus.
- **Unused Conductor & Score Cues:**
  - `F.chordTurn` / `F.chordApproach` → rotates lava-lamp circulation & shifts light direction.
  - `F.flip` → smoothly reverses convective swirl direction!
  - `F.hollow` → opens breathing negative space between lava-lamp bodies so foreground sparkles stand out cleanly.
  - `X.recede` → eases blobs gently back into calmer, deeper ground tones.
  - `X.smear` → temporarily boosts wet-bus flow stretch and diffusion.
  - `X.swell` → rises buoyant thermal lift across the whole frame.
  - `pat.hat[2]` (`e.dur`) → distinguishes closed-hat sparkles from open-hat confetti showers.
  - Active `pat.bass[block]` phrase (not just `pat.bass[0]`) → reflects bass-phrase density shifts in the lava-lamp's live restlessness across sections of the track!

### 6.2 Phase 2 (Optional Follow-Up): Dual-Engine Speaker-Only Telemetry Upgrade
*Only build Phase 2 if Eli tests Phase 1 on `panel/` (SuperCollider → room speakers, where no browser `AnalyserNode` exists) and still wants tighter 60 Hz note-level reactivity there:*
- Extend `/sd/meter` (in both `engine/desk.scd` and `web/crates/spacedub-core/src/dsp/engine.rs` to preserve dual-engine parity) with **4 lightweight master spectral band RMS values** (low-mid, mid, presence, air) or bump meter rate from 10 Hz → 20–30 Hz while the visualizer is open, and/or emit lightweight melodic visitor pitch/onset summaries in `viz_score`.
- Phase 1 requires **zero** SuperCollider or Rust changes and already unlocks full 60 Hz FFT reactivity on `web/` plus all 25 strip meters + instant desk fader/mute honesty on both `web/` and `panel/`!

---

## 7. Performance Budget, Polish & File Touchpoints

### 7.1 GPU & CPU Budget (Keeping the 60 FPS Invariant)
Measured baseline of v1 on RTX 2070 (2231×1255): `VIEW` = `0.96 ms`, `ADVECT` = `0.17 ms` (`1.13 ms` total, vs. Flow's `2.3–6.0 ms`).

| Stage | v1 Cost (RTX 2070) | v2 Expected Cost | Why It Stays Fast |
| --- | --- | --- | --- |
| Track Plate Bake (`BAKE`) | ~0.4 ms once/track | ~0.4 ms once/track | Unchanged cadence; `Tidal eddy` is simpler math than `Orbital basin`. |
| Wet Return (`ADVECT`, 640×360 @ 60 Hz) | 0.17 ms | ~0.20 ms | Same resolution & 60 Hz fixed step; richer visitor deposits. |
| Living Liquid View (`VIEW`, governed VW×VH) | 0.96 ms | ~1.30–1.50 ms | Dual-phase plate read (`<= 2` taps) + 6-body analytical metaball loop (pure ALU, no textures/raymarch). |
| Foreground Sparkles/Confetti (`overlay`) | — | ~0.05 ms | 1 instanced draw call, 96–144 tiny soft quads (`< 2%` screen area). |
| CPU (`director.js` + `12_optical_desk.js`) | < 0.25 ms | < 0.45 ms | 1 pre-allocated FFT read + 6 blob updates + 144 particle updates, zero allocations. |
| **Total World Pass** | **1.13 ms** | **~1.55–1.75 ms** | **Still ~30–50% faster than Flow**, leaving wide margin on MacBook Pro & phone! |

### 7.2 Bonus Polish Item (From `STATE.md`)
- **Portrait Phone Framing:** Fix `uCrop` magnification on upright phones (`aspect < 1`) where v1 zoomed 6× into a narrow slice of the plate. Use balanced aspect-aware plate scaling (`k = portrait ? 0.85 : 0.72 / Math.max(ex / ASP, ey)`) and distribute the 6 lava-lamp blobs vertically along `[-0.85, +0.85]` in portrait so upright phones look composed and lush rather than soft and zoomed-in.

### 7.3 Exact File Touchpoints (Phase 1)

| File | Scope of Change |
| --- | --- |
| `panel/static/viz/director.js` | Add all 25 strips to `STRIPS`; add `fs.live.gate` from `inp.desk`; fix `micinst` reveal mapping; store `e.dur` on `HAT`/`SNARE`/`CHORD` events; add `fs.audio` (`hasFft`, `sub`, `lowMid`, `mid`, `presence`, `air`, `centroid`, `flux`, `melFlux`) fed by optional `inp.analyser` with clean fallback synthesis. |
| `panel/static/viz.js` | Pass `inputs.analyser = WASM && SD.analyser ? SD.analyser() : null` (only while visualizer is open; zero cost when closed). |
| `panel/static/viz/engine.js` | Call `if (world.overlay) world.overlay(post.flat, SW / SH, VW, VH);` directly after `paint.view(...)` (1 line; zero impact on any other world). |
| `panel/static/viz/worlds/12_optical_desk.js` | Implement Living Liquid Plate (dual-phase plate flow + 6-body analytical lava-lamp metaballs with melodic thermal physics), coherent bass/kick integration (retire `Orbital basin` center hole → `Tidal eddy`), bold melodic/chord/visitor roles + sparse-hit meter fix, remove giant flashes + tame `spaceChop`, add 1-draw-call `overlay` Sparkle & Confetti particle system, fix portrait crop, wire all unused desk/conductor/tape signals. |
| `web/test/viz-time.mjs` | Add unit assertions for `e.dur`, `micinst` visitor reveal, expanded 25 `STRIPS`, `fs.live.gate`, and `fs.audio` fallback synthesis. |
| `web/test/viz-harness.mjs` | Run and verify the full Optical Desk harness section (including quality resize `HIGH → LOW → HIGH`, context loss/restore, revision no-rebake, external plate texture, portrait phone, 4 tracks 4 paintings, and overlay disposal). |

---

## 8. Phased Implementation Order & Acceptance Checks

### Build Order (Small, Verifiable Steps)
1. **Signal Plumbing (`director.js`, `viz.js`, `web/test/viz-time.mjs`):** Expand to 25 strips, fix `micinst`, add `fs.live.gate`, `e.dur`, and `fs.audio` (60 Hz `SD.analyser()` + fallback). Verify `node web/test/viz-time.mjs` passes.
2. **Engine Overlay Hook & Sparkle/Confetti Layer (`engine.js`, `12_optical_desk.js`):** Add `world.overlay`, remove giant hat/snare/kick flashes & tame `spaceChop`, build the 144-particle instanced sparkle/confetti overlay with closed-hat vs. open-hat/perc/spring/drop behaviors.
3. **Living Liquid Plate & Coherent Low-End (`12_optical_desk.js`):** Replace `Orbital basin`'s dark center pit with `Tidal eddy`; add dual-phase plate flow + 6-body analytical lava-lamp metaball field with OKLab refraction; move bass & kick coherently into the liquid bodies and archetype-aligned pressure waves; fix portrait crop.
4. **Bold Melodic Choreography & Full Desk/Conductor Integration (`12_optical_desk.js`):** Connect all melodic instruments (`stab`, `skank`, `organ`, `melodica`, `horn`, `siren`, `sigh`, `drone`, `voice`/`micinst`, `growl`/`mid`, `tape` stems) and `fs.audio` spectral bands/centroid/flux to lava-lamp thermal buoyancy, circulation steering, bold OKLab glazes, and vivid Wet Bus ribbons; wire `F.chordTurn`, `F.flip`, `F.hollow`, `X.recede`, `X.smear`, `X.swell`, and live desk FX dials.
5. **Verification & Build:**
   - Run `node web/test/viz-time.mjs`, `node web/test/viz-harness.mjs` (Optical Desk + regression), and `node web/test/viz.mjs`.
   - Benchmark GPU pass timing (`GPU=1 PERF=...`) to verify `< 2.0 ms` total and `< 1%` late frames (with `SKIP=1` track changes).
   - Rebuild served bundle (`SPACEDUB_NO_OFFLINE=1 web/build-web.sh`) for Eli's live-motion check on MacBook & phone.

### Eli's Live-Motion Acceptance Checklist (The Real Judge)
1. **Lava-Lamp Life:** Does the canvas continuously flow, merge, stretch, and separate organically like warm dyed oil — visibly accelerating, lifting, and turning when melodic instruments and visitors play?
2. **Melodic Presence:** When `melodica`, `horn`, `siren`, `stab`, `skank`, `organ`, `acid`, or `voice` plays, can you immediately *see* it driving the liquid and color without having to squint?
3. **Zero Distracting Flashing (Sparkles/Confetti Feel):** Is the distracting hat/region strobe completely gone, replaced by pleasant, floating foreground sparkles and soft confetti motes that feel distinct from the fluid?
4. **Coherent Bass Weight:** Does bass + kick still feel bold and strong — now clearly moving and swelling the underlying liquid image itself rather than punching a dark hole in the center?
5. **Whole-Mix Interaction & 60 FPS:** Do fader mutes, filter sweeps, echo throws, dubstep growls, visitors, and drops all clearly talk to the picture while holding a silky 60 fps on MacBook and phone?
