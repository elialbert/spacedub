# Spacedub Visualizer — Track Plate & Optical Dub Desk Spec (Approach A)

> **The first pass's spec, kept as the record. `11_flow.js`, which it names, was removed on 2027-01-02 (`VISUALIZER_SPEC.md`, section 15): the moods are in `panel/static/viz/moods.js`. What the Desk is now is `VISUALIZER_OPTICAL_DESK_V3_SPEC.md` and the header of `12_optical_desk.js`.**

Status: **Built as a prototype, 2027-01-01** (`STATE.md` says how, what was measured, and where the build departs from this paper). Originally a **proposal / prototype spec** for a new selectable visualizer world (`12_optical_desk.js`, beside `Flow`), leaving all existing worlds untouched until Eli compares them in motion.

## 1. The Idea: An Optical Dub Mixing Desk

Spacedub's audio engine is a full riddim playing underneath a **dub mixing desk** that mutes, filters, sweeps, throws into echo, strikes a spring, freezes a cloud, and rides feedback.

This visualizer applies the exact same architecture to light and color:

1. **The Track Plate (the "Dry Tape"):** At the start of every riddim, a fast one-shot GPU pass deterministically paints a **bespoke abstract canvas** (`tPlateColor`) and its matching **optical topology map** (`tPlateField`: flow vectors, depth relief, and pigment edges) directly from that exact track's musical DNA — its `seed`, `preset` feel, `root`/`mode`, `chords`, `bass` line contour, `skeleton`, `bpm`, and `swing`.
2. **The Optical Dub Desk (Channel-by-Channel Transformations):** Every active musical channel and aux bus owns **one distinct, non-overlapping optical transformation** acting directly on that Track Plate and on a small **Wet Return Bus** (`tCanvas` — literal optical feedback for echo, cloud, and visitor pigment).
3. **Honest Causality:** When a channel is muted or drops out of the arrangement, its transformation literally disappears. When you ride a fader, open echo runaway, freeze the cloud, or sweep the bus filter on the Board, the picture answers directly because the desk *is* the renderer.

**Hard constraints (inherited from `11_flow.js` and Eli's rules):**
- **60 fps is non-negotiable.** Zero ray-stepping, zero 3D geometry, zero MSAA, zero per-frame allocations, dynamic resolution scaling via `engine.js`'s governor.
- **Always pleasing to the eye.** Rich 5-tone OKLab color fields (never dead black, never neon rainbow, never blurry gray soup), soft organic curves with tactile internal detail, zero hard polygon lines (preserving only the deliberate glitch row-cut Eli likes).
- **100% offline & deterministic.** Zero external APIs or image models; works identically in `panel/` and the offline `web/` PWA. *(And because `tPlateColor` is a standard texture slot, an optional AI-generated abstract painting from a future Approach B can plug into the exact same desk shader later.)*

---

## 2. Architecture & Render Pipeline

Three lightweight GPU stages, fitting cleanly into `panel/static/viz/engine.js` and `canvas.js` as a `painted: true, direct: true, steady: true` world:

```
  [ ONCE PER TRACK — 2 tiny offscreen draws (~0.4 ms total) ]
    viz_score + signature + dna
         │
         ▼
    Track Fingerprint (compact deterministic uniform struct + 1D bass/chord data)
         ├──► BAKE_COLOR  ──► tPlateColor  (1024×576, 768×432 LOW, RGBA16F/RGBA8)
         └──► BAKE_FIELD  ──► tPlateField  ( 512×288, 384×216 LOW, RGBA8)
                                            R,G = flow vector (vx, vy)
                                            B   = depth/relief (0 deep .. 1 near)
                                            A   = pigment edge / shimmer mask

  [ EVERY FRAME ]
    1. WET BUS (60 Hz fixed-rate via canvas.js, 640×360 / 448×252 LOW)
       ADVECT reads tCanvas(prev) + tPlateField
         • Advects pigment along track's own flow field (tPlateField.RG)
         • Echo throws, ping-pong pan, runaway swirl, cloud freeze, snare blooms,
           visitor ink streams, and selective bright-crest bleed
         • Exponential decay + OKLab-like cooling + shoulder compression (no whiteout)

    2. OPTICAL DUB DESK VIEW (direct, dynamic governed resolution VW×VH)
       VIEW reads tPlateColor + tPlateField + tCanvas + tiny mip-mapped tGrain
         • Applies each active channel's optical operator in its own visual bandwidth
         • Composites Dry Plate + Wet Return Bus + Master Desk automation
         • Outputs linear light into post.js (Clear / Watercolor / Oil / Liquid Glass / Ink)
```

### Why Two Baked Textures (`tPlateColor` + `tPlateField`)?
Warping a flat RGB bitmap with generic sine waves quickly looks like a Photoshop filter on a JPEG. Baking a paired **topology map (`tPlateField`)** from the same track equations solves this completely:
- **Real parallax & relief:** Bass warps and kick waves displace near foreground strata (`B ≈ 1`) differently from deep ground (`B ≈ 0`), and chord glazes light the directional relief derived from `tPlateField.B` gradients.
- **Track-native motion:** Echo trails, snare blooms, and visitor ink streams in `tCanvas` literally flow along `tPlateField.RG` — the currents painted by *this track's* harmony and bass contour.
- **Sparkle without noise:** Hi-hats glint strictly along `tPlateField.A` (where two washes meet and pigment pools), giving tactile detail without lighting up empty space.

---

## 3. Baking the Track Plate: From Exact Track DNA to Paint

When a new track begins (`score.seed` or structural track identity changes, and `PIN` is off), JS builds a deterministic **Track Fingerprint** from `score`, `signature`, and `fs.dna` (no private data, pure allowlisted fields from `VISUALIZER_SPEC.md` §11).

### 3.1 Extracting Musical DNA (Deterministic JS, Zero Allocations After Init)

Pack the track's own musical material into uniforms (and one tiny `32×1` `DataTexture` `tPhrase` holding the track's actual bass & chord contours):

| Source in `viz_score` / `signature` / `dna` | What It Determines on the Track Plate |
| --- | --- |
| **`signature` + `root` + `mode` + `seed`** | **5-Tone OKLab Palette** (`uTone[0..4]`: Deep Ground, Primary Wash, Counter-Wash, Luminous Heart, Chromatic Shadow). Genre/preset biases the curated mood family (reusing `11_flow.js`'s 16 curated OKLab moods), `root` rotates the hue gently by circle of fifths, and `mode` shapes tonal contrast (`phrygian`: deeper shadow & hotter heart; `dorian`: balanced cool/warm; `ionian`/`mixolydian`: brighter golden wash; `aeolian`: nocturnal). |
| **`chords` & `chord_bars`** | **Harmonic Resonance Structure.** Extract 4 normalized harmonic ratios from the primary chord's semitone intervals (e.g. minor 7th `[0,3,7,10]` vs Phrygian `[0,1,7,10]` vs sus/ninths) and progression length. These ratios directly set the wave numbers, interference angles, and layered arc proportions painted into `tPlateColor` and `tPlateField`. Different chords literally paint different geometric harmonies. |
| **`pat.bass[0]` (main bass phrase)** | **Strata & Basin Topography (`tPhrase` row 0).** Rasterize the track's 1–4 bar bassline into 32 smooth samples: pitch height → undulating horizontal/radial elevation contour; note density & rests → number and width of dark basins vs. raised folds; slide count (`slide == 1`) → sinuous sweep/curvature of the flow field `tPlateField.RG`. A heavy sparse 4-note one-drop bass paints wide, calm rolling basins; a busy rolling 16th-note grime/acid bass paints dense, braided folds. |
| **`skeleton` + `bpm` + drum density (`pat.kick`, `pat.snare`, `pat.hat`)** | **Painting School / Compositional Archetype (4 organic families, no hard angles):**<br>1. **Stratified Horizon** *(favored by slow / `onedrop` / sparse / ambient)* — wide Rothko-like layered horizontal washes, deep calm lower basin, veiled luminous upper horizon.<br>2. **Orbital Basin** *(favored by `steppers` / heavy sub / dubstep)* — off-center swirling pool with sweeping curved currents and a velvety shadowed channel.<br>3. **Braided Currents** *(favored by `rockers` / breaks / fast `bpm`)* — sweeping diagonal river-like bands folding across each other with lively eddies.<br>4. **Layered Veils** *(favored by high chord density / house / melodic)* — overlapping translucent sweeping arcs and vertical-diagonal light curtains.<br>*(Genre/skeleton biases the archetype; `seed` picks the focal center, angle, and asymmetry so no two tracks look identical.)* |
| **`dna.deep`, `sig.fog`** | Negative-space ratio: how much of the plate is deep colored ground & chromatic shadow vs. luminous wash. |
| **`dna.crunch`, `sig.grain`** | Pigment granulation, wet-on-wet feathered boundary edges, and subtle marbled mineral sediment baked into `tPlateColor`. |
| **`dna.synth`, `dna.acid`, `dna.reese`** | Chromatic fold richness and iridescent hue-split along wash seams (`tPlateField.A`). |
| **`dna.sparse`** | Layer count and simplicity (sparse presets paint clean, bold monumental forms; busy presets paint richer multi-layered washes). |

### 3.2 Preventing the "Static Wallpaper" Effect
A baked plate must stay alive over a 4–6 minute track without ever looking frozen:
1. **Seamless breathing crop:** `tPlateColor` and `tPlateField` are baked with smooth periodic / soft-mirrored outer margins (or toroidal wrapping where the archetype is continuous), and the desk gently drifts its sampling window along the track's own slow current (`uDriftUv`) and phrase sway (`phrase8Phase`) — revealing fresh regions of the painting across the track.
2. **Three-Third Evolution (`fs.thirdF`: `0 → 2`):** As the riddim progresses from `TIGHT → DUBBY → DEEP`, the desk gradually shifts the dry/wet balance toward deeper wet trails, richer shadow depth, and subtle OKLab hue rotation (`harmonicHue` + slow phrase turn).
3. **Smooth Track-to-Track Transition:** Keep **two** plate slots (`plateA` / `plateB`, or crossfade through the wet bus across `airlockVoid` / `washDissolve`). When a new track starts mid-session or on `Skip`, bake the new plate in 1 offscreen frame (~0.4 ms) and cross-dissolve smoothly over 1.2–2.5 s (or across the airlock) — zero black flash, zero frame drop.
4. **Live Re-Bake Guard:** Only re-bake when `score.seed` or structural track identity (`seed + root + mode + skeleton + chords.length`) changes — never on `Build Now` or tempo warp revisions (so pressing Build & Drop never resets the painting!).

---

## 4. The Optical Dub Desk: Non-Overlapping Channel Transformations

This is the core rule that prevents **muddy tie-dye soup**: every channel occupies a distinct **spatial frequency, layer, or temporal role**. No two channels fight over the same visual mechanism.

### 4.1 Honest Hybrid Drive (Live Meters + Heard-Time Events)
Each channel combines two signals:
- **Attack / timing precision:** From `fs.events` (age-evaluated on every display frame, frame-rate independent) and `fs.notes` / `fs.fx`.
- **Audible presence / fader honesty:** When `fs.live.fresh > 0.5` (real playback on `panel/` or `web/`), modulate each channel's drive by its live strip meter `fs.live.strip[ch]` (fast attack, ~0.25 s release floor so a live fader mute smoothly silences that channel's visual transformation, while a fader boost amplifies it!). When `fs.live.fresh <= 0.5` (offline `dev.html` fixture mode), rely on the score's own `fs.off` mute mask and `fs.events` strengths so the harness still shows every channel cleanly.

*(Small improvement in `director.js`: tag each `CHORD` event in `fs.events` with its sub-voice `sub: 0=stab | 1=skank | 2=organ` from `SOURCES` slots `3/4/5` so the desk distinguishes all three chord instruments even in fixture mode without meters!)*

### 4.2 The Channel-to-Transform Matrix

| Channel / Bus | Layer & Bandwidth | Exact Optical Transformation | When Silent / Muted |
| --- | --- | --- | --- |
| **`bass`** | **Dry Plate — Macro UV Warp** | Low-frequency liquid lensing along `tPlateField.RG`. Note pitch (`notes.bassPitch`) shifts focal basin depth and vertical gravity; sustained hold (`notes.bassHold`) pulls foreground relief (`tPlateField.B`) taut; upcoming slides (`notes.bassSlideLean`) lean the entire foreground strata smoothly sideways toward the next note. When `dna.reese` / wobble is active, adds slow phase-locked fluid undulation along the basin. | Plate rests in its calm, unbent natural composition. |
| **`kick`** | **Dry Plate — Medium Radial Pulse** | Each `KICK` event (up to 4 active by age) launches a clean concentric displacement wave from the Plate's focal center (traveling outward with exponential decay and finite Gaussian width). Foreground relief (`tPlateField.B`) heaves slightly more than background, giving tactile depth, plus a brief soft crest highlight on frame 0 so the hit lands immediately. `notes.kickAnticipate` adds a tiny 0.5-step inward crouch before onset. **No whole-screen camera zoom or exposure pump.** | Zero radial waves; surface stays calm. |
| **`snare`** | **Dry Shear + Wet Bus — Mid-Scale Bloom** | Each `SNARE` event (up to 3 active by age) applies a brief, soft **curved directional shear** along the Plate's local flow tangent (alternating sides on successive hits, curved—never straight diagonals!) AND deposits a fresh bloom of the **Luminous Heart** tone (`uTone[3]`) into the **Wet Bus** (`tCanvas`) that then drifts along `tPlateField.RG` and heals cleanly. | No directional shears or fresh heart blooms. |
| **`hat`** | **Dry Plate — Micro Specular Shimmer** | Each `HAT` event (up to 4 active by age) catches tiny, fleeting bright glints *strictly masked by* `tPlateField.A` (pigment seams) × `tGrain` (mip-mapped dust texture). High-frequency life along existing structure; never brightens flat areas. | Velvety matte surface, zero high-freq sparkle. |
| **`stab`** | **Dry Plate — Broad Directional Light** | Sweeps a rich, slow-decaying **directional glaze** across the Plate from an angle keyed to `F.chordIndex` and chord interval spread, catching directional shading derived from `tPlateField.B` (relief gradient) so foreground folds catch warm light while troughs stay shaded. | Even ambient lighting; no directional chord sweeps. |
| **`skank`** | **Dry Plate — Crisp Chromatic Rim Lift** | Short, rhythmic offbeat saturation and warm/cool chroma accent strictly along the Plate's mid-depth boundaries (`tPlateField.A`), alternating subtly left/right across offbeats. | Syncopated chromatic accent vanishes. |
| **`organ`** | **Dry Plate — Inner Pocket Breath** | Soft, low-contrast breathing warmth inside the Plate's mid-tone washes (`Primary ↔ Counter` OKLab shift), gently undulating in the mid-depth band (`tPlateField.B ∈ [0.3, 0.7]`). | Mid-tone washes stay steady. |
| **`echo` (aux bus)** | **Wet Bus (`tCanvas`) — Literal Optical Feedback** | **The heart of the dub desk.** Active `ECHO` throws (`fs.events` `ECHO`, `fx.echoThrow`) deposit smaller, receding impressions of the last hit into `tCanvas`, offset left↔right when `dna.pingpong > 0` (`fx.echoPan`) and stepping deeper along `tPlateField.RG`. Feedback retention scales with `strip.echo` and `fx.runaway`: during **`echo.runaway`**, retention approaches unity (`~0.96/s`) and adds gentle vortex curl to advection so pigment trails self-oscillate into rich, swirling luminous ribbons (shoulder-compressed in OKLab so they deepen in color instead of clipping to white!). | Wet echo trails decay cleanly away; picture reads crisp and dry. |
| **`spring` (aux bus)** | **Dry + Wet — High-Freq Standing-Wave Ripple** | `fx.springStrike` / `fx.springRing` (and sustained `strip.spring`) excites a damped, shimmering concentric micro-refraction across the Plate—like light vibrating across a struck tray of water. | Zero metallic shimmer/ripple. |
| **`chamber` / `cloud`** | **Wet Bus (`tCanvas`) — Diffusion & Crystallization** | `strip.chamber` and `dna.cloud` blend gentle 4-tap advection diffusion into `tCanvas`, letting pigment trails bloom softly into atmospheric mist. **`fx.cloudFreeze`** drops advection velocity and decay near zero—literally freezing all trails in mid-air like blown glass while soft specular frost sheen rises across them! | Crisp, un-diffused trails; normal fluid transport. |
| **`visitors` + `mic` / `news`** | **Wet Bus (`tCanvas`) — Guest Pigment Streams** | Visitors inject distinct, unmistakable colored streams into `tCanvas` so they **travel through the same echo, spring, and bass warps as the audio**:<br>• `melodica`: sinuous golden-emerald ribbon weaving across mid-frame.<br>• `horn`: warm broad flare entering from one flank.<br>• `siren`: curved sweeping searchlight arc circling the focal center.<br>• `perc`: localized bright pigment droplets scattering along crests.<br>• `sigh` / `drone`: wide translucent mist entering from the deep border.<br>• `voice` / `mic` / `news`: concentric warm refractive rings radiating gently from off-center (strictly abstract, zero text). | No guest streams in the wet bus. |

### 4.3 Master Desk Effects & Predictive Structure (`fs.fx` & `fs.future`)
The dub desk's master strip and `VizDirector`'s future horizon act as **master automation** over the Dry/Wet mix (every pose smoothly time-eased to prevent single-frame jumps):

| Desk / Score Cue | Master Optical Action |
| --- | --- |
| **`fx.ghostThrow`** | Briefly ducks Dry Plate brightness (`-35%`) while boosting Wet Bus (`+50%`) — literally muting the dry signal and showing only the wet echo! |
| **`fx.spaceChop`** | Rhythmic dark negative-space shutter bands (`16th`-grid gated by `fx.spaceChop`) carving clean breathing slices out of the Wet Bus and outer wash. |
| **`fx.sweep` (`bus_sweep`)** | Visual high-pass: lifts deep ground shadow (`tPlateField.B` low becomes airy and translucent) and elevates vertical drift while brightening upper highlights. |
| **`fx.tapeBrake` / `brakeSnap`** | Advection velocity slows smoothly to `0.08×` with vertical optical sag (via `post.js` `uSag`), snapping elastically back into flow on release. |
| **`fx.glitchCatch`** | Keeps `post.js`'s horizontal row-cut (`uSlice`) exactly as Eli liked it — crisp graphic punctuation against the painterly desk. |
| **`F.breakdownApproach` → `inBreakdown`** | Softens foreground relief contrast, lowers dry saturation slightly, opens wide atmospheric diffusion so the painting feels spacious and suspended. |
| **`F.buildTension`** | Gently scales inward toward the focal basin (`1.0 → 1.18×`), accelerates flow along `tPlateField.RG`, deepens contrast and heart luminescence. |
| **`F.preDropBreath`** | Freezes flow cleanly for the resolved `gap`, dims outer Plate while illuminating one crisp glowing seam (`tPlateField.A` crest) holding suspense. |
| **`F.fakeHold`** | Briefly flashes open a narrow luminous slit/bloom on the nominal downbeat and closes right back into suspense until the real return. |
| **`F.dropSecs` / `F.dropW` (True Return)** | Smoothly unwinds lens tension over `~180 ms` (continuous position & slope, no single-frame snap!), launches a wide radial return wave across the Plate, rotates Primary ↔ Counter wash balance for the new phrase, and opens the Wet Bus. |
| **`F.washDissolve` → `F.airlockVoid`** | Progressively raises Wet Bus diffusion and lowers Dry Plate contrast so the painting melts into pure lingering color mist; cools to deep tinted quiet across the airlock while the next track's Plate bakes and fades in. |
| **`F.harmonicHue` (`keys` modulation)** | Smoothly rotates the Plate & Wet Bus OKLab hue over the 2 bars leading into a key change, locking into the new color temperature on the downbeat. |

---

## 5. Wet Bus Stability & Color Discipline

To guarantee the persistent Wet Bus (`tCanvas`) always looks like **lush living pigment** rather than muddy gray or blown-out white:

1. **Additive pigment only, never whole-frame feedback:** `tCanvas` does *not* copy the entire Dry Plate back into itself every frame. Only *time-bearing* elements deposit into it: snare blooms, echo repeats, visitor ink streams, runaway trails, and a tiny selective knee bleed (`smoothstep(0.65, 1.2, lum)`) from the brightest moving crests.
2. **Color-preserving cooling:** As pigment ages in `tCanvas`, it decays exponentially by real elapsed time (`exp(-decay * dt)`), drifts slightly toward the palette's Counter-Wash / Shadow hue so old trails look cool behind hot fresh attacks, and passes through a soft saturation-preserving shoulder (`c / (1.0 + 0.8 * max(c.r, max(c.g, c.b)))`) so runaway feedback saturates richly instead of burning out to white.
3. **Zero-frame-rate dependence:** `tCanvas` runs at `rate: 60` (via `engine.js`'s existing fixed-step accumulator, max 3 steps/frame), depositing attack integrals via `tail(A, tau, a0, age)` from `director.js`. The `VIEW` shader advects its `tCanvas` sample forward by the leftover sub-step fraction (`uResid`) along `tPlateField.RG`, so 30 Hz, 60 Hz, and 120 Hz look identical and never step or judder.
4. **OKLab mixing everywhere:** Reuse the chroma-preserving `lmix()` OKLab helpers from `11_flow.js` for both Plate baking and desk color shifts so complementary hues cross through glowing intermediate tones rather than muddy gray-brown.

---

## 6. Controls, Knobs & Integration Touchpoints

Keep changes to existing infrastructure tiny and non-invasive:

| File | Minimal Change |
| --- | --- |
| `panel/static/viz/worlds/12_optical_desk.js` | **New file.** Complete self-contained world exporting `{ id: 'optical_desk', name: 'Optical Desk', genre: 'All', painted: true, direct: true, steady: true, create }`. |
| `panel/static/viz/engine.js` | Pass `getScore: () => director.score()` inside `w.init({ ... })` (1 property added; zero behavior change for any existing world). |
| `panel/static/viz/director.js` | Store `sub` (`0` stab, `1` skank, `2` organ) on `CHORD` entries in `fs.events` (already known from `SOURCES` slots 3/4/5) so `stab`, `skank`, and `organ` trigger independently even without live meters. |
| `panel/static/viz/presets.js` | Add `optical_desk` to `WORLDS` selector list so Eli can pick it right beside `Flow` (and test it against any preset!). Do **not** change default preset mappings yet. |
| `web/app/sw.js` | Add `./viz/worlds/12_optical_desk.js` to offline PWA cache list. |

### How Existing Bar Controls Map to Optical Desk
- **`soft` (0..1):** Broadens wash boundaries and pigment-edge width during Plate sampling & wet diffusion (leaving interior grain readable).
- **`motion` (0..1.5):** Scales bass UV warp, kick wave displacement, snare shear, and wet-bus flow speed.
- **`detail` (0..1.5):** Scales pigment granulation, `tPlateField.A` seam definition, and hat micro-glint crispness.
- **`PIN`:** Locks the current Track Plate, palette, and slow crop drift (still letting every channel transform dance live on the pinned painting!).
- **`Looks` (`Clear`, `Watercolour`, `Oil`, `Dream`, `Liquid glass`, `Ink trails`):** Works out of the box via `post.js` — Clear is the clean reference; Watercolor / Liquid Glass / Oil act as physical lenses over the Optical Desk.
- **Reduced motion:** Freezes UV warps, shears, radial displacement, and flow advection; expresses every channel honestly through calm localized luminance, hue temperature, and soft shimmer.

### Extension Point for Future Approach B (External / AI-Generated Paintings)
Expose a clean optional method `world.setPlateTexture(texture)` (or internal helper) that swaps `tPlateColor` and runs a 1-pass `DERIVE_FIELD` shader over the new texture (computing smooth luminance gradients → `tPlateField.A` edges, blurred elevation → `tPlateField.B` depth, and curl of luminance → `tPlateField.RG` flow vectors). Nothing in `ADVECT` or `VIEW` has to change if Eli later wants to feed real generated paintings into the exact same Optical Dub Desk.

---

## 7. Verification & Acceptance Criteria

Before promoting `Optical Desk` beyond an experimental world in the selector:

1. **Automated Correctness & Time Invariance (`node web/test/viz-time.mjs`, `node web/test/viz-harness.mjs`, `node web/test/viz.mjs`):**
   - Zero shader compile warnings/errors, clean `quality()` live resize (`HIGH → LOW → HIGH`) with plate & wet bus preserved, clean WebGL context restore (`lost()` re-bakes Plate cleanly), clean `dispose()` of `tPlateColor`, `tPlateField`, `tPhrase`, `tGrain`, and bake materials.
   - Pose continuity across bar 32, 44, and 44.5 returns (no single-frame snap in lens scale, light angle, or gain).
   - `dev.html?world=optical_desk&preset=...` renders cleanly at held bars (`bar=16`, `32`, `44`, `44.5`, `64`) and in live play (`?play=1`).

2. **Four Honest Creative Checks (for Eli's eyes in motion on MacBook & phone):**
   - **Track Identity Test:** Press `Skip` 4 times on the *same* preset (e.g., `dub plate` or `dubstep`). Each track should immediately produce a recognizably distinct, attractive painting shaped by its actual harmony, bass contour, and skeleton — not the same picture in a slightly different tint.
   - **Channel Honesty (Solo / Mute) Test:** On the Board (or via `/sd/p`), mute/unmute `bass`, `kick`, `snare`, `hat`, `stab`/`skank`, and trigger `echo.runaway`, `cloud.freeze`, `bus_sweep`, and `auxcatch` one by one. Each channel's specific transformation should clearly appear when active and disappear when muted.
   - **5-Minute Life Test:** Watch one full riddim from bar 0 through breakdown, fakeout, drop, visitors, and wash. Verify it stays lush, ever-changing, and free of muddy gray soup or static-wallpaper fatigue.
   - **60 fps Performance Gate (`/?viz&vizstats`):** Sustained 60+ fps on MacBook Pro and phone (`< 1%` late frames, zero consecutive misses across returns and track skips, Plate bake hitch invisible `< 1 ms`).
