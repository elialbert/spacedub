# Spacedub Visualizer — Next Steps for the Optical Desk

Written 2027-01-02 after a full creative and technical sweep of the live Optical Desk implementation (`panel/static/viz/worlds/12_optical_desk.js`, `director.js`, `engine.js`, `post.js`, `canvas.js`, `lab.js`, `moods.js`, `presets.js`, `viz.js`, and `web/crates/spacedub-core/src/viz.rs`).

> **Built on 2027-01-02, the same day, on the branch `visualizer`** (what stands is in
> `VISUALIZER_OPTICAL_DESK_V3_SPEC.md`, section 8, and `STATE.md`). Everything below is built
> except: the bundled gallery of plates (7.3: there are no pictures to bundle; the Lab's **Image**
> button takes any picture from a file), and the panel's meters are still ten a second (4.4: the
> eight bands are in them, a higher rate is not). Section 1's fourth guardrail gave way to Eli's
> word of the same day ("be sparing on the new lab dials but add them when you need my input"):
> each new thing has one dial in the Lab's first group, and at nothing is as it was.

> **Core thesis:** The Optical Desk is already the right foundation — a bespoke track painting (`tPlate` + `tField`), a dyed pigment wet return (`tCanvas`), and channel-by-channel optical operators running at a rock-solid 60 fps. We do **not** need new 3D worlds, new UI clutter, or another twenty Lab sliders. We can unlock dramatically more **creative variety, musical reactivity, and visual surprise** by deepening the optical-bench physics we already have and wiring the rich musical signals the engine is *already* emitting.

---

## 1. Hard Guardrails (What Does Not Change)

Every proposal below stays strictly inside what makes the Optical Desk work:

1. **Stay on the Optical Bench.** Everything is liquid, pigment, light, refraction, caustics, lenses, and glass — never blocky 3D architecture, never thin wireframe lines, never Winamp equalizer bars.
2. **60 fps is non-negotiable.** Current desktop `VIEW` pass sits at ~1.7–2.9 ms and `ADVECT` at ~0.2 ms. Most high-impact ideas below cost **0.00 ms per frame** (they live in the one-shot 0.4 ms `BAKE` pass or CPU `update()`), and the few shader additions stay under ~0.15 ms pure ALU with zero raymarching and zero per-frame allocations.
3. **No white veil, no muddy soup.** All color math stays in OKLab (`lmix` + `uClean` + `rgbG` + high-knee bloom). Depth comes from *contrast, hue rotation, and raking shadow* — never from adding pale light.
4. **No Lab dial bloat.** Eli's rule holds: *we already have enough dials.* New capabilities should be driven automatically by the music, the preset's DNA, and the track's arc — or enrich existing choices (`ARCHETYPES`, `FLOW_TOPOS`, `MOODS`) without cluttering the bar or drawer.

---

## 2. What the Code Sweep Found (Why Variety & Reactivity Hit a Ceiling Today)

Reading the current visualizer code end-to-end reveals six concrete bottlenecks that explain why the Desk — even though it moves beautifully — can start feeling familiar over a long session:

1. **All tracks share the same 4 sine-wave paintings (`BAKE`).**
   `12_optical_desk.js` has only four schools (`Stratified horizon`, `Tidal eddy`, `Braided currents`, `Layered veils`), and all four run through the exact same 4-sine interference equation (`s1..s4`). After 10–15 tracks, the eye recognizes the same wavy interference grain underneath every palette. Worse, `Tidal eddy` has a corner singularity that locks its section pan to `0.22` instead of `1.0`.
2. **All 67 presets share one identical optical tuning.**
   `presets.js` carries `fog`, `pace`, `scale`, `bloom`, `grain`, and `twist` for every preset, yet `12_optical_desk.js` ignores almost all of it except `sig.world` (genre mood lean), `sig.fog`, and `sig.grain`. `ambient dub`, `techno`, `ragga jungle`, `dub plate`, and `piano house` all get the exact same kick ring depth, hat style, marbling curl, wet decay, and body behavior (aside from the handful of dials in `WF` that Wander moves).
3. **Rich score and desk signals are emitted, then dropped on the floor.**
   - **`mixout` and `mixin`** (the DJ mix between tracks, including `g.v` for the teased incoming voice!) are written into `viz_score` by both engines — and **completely ignored** by `director.js`.
   - **`F.breakdownFlavor` (`0 / 1 / 2`)** is computed every frame in `director.js` and **never read** by `12_optical_desk.js`.
   - **`score.swing`** is in `viz_score` and **never read** anywhere.
   - **Live desk knobs** like `bus_sweep` (manual filter sweep!), `x_pump`, `x_reverse`, `x_cloud_pitch`, and individual phasers (`x_phase_chords`, `x_phase_echo`, `x_phase_hat`) are never read (`X.sweep` only fires on scripted sweeps, not when you turn the sweep knob by hand!).
   - **`F.half`** (half-time drop), **`X.recede`**, **`X.ghostThrow`**, **`F.arrive`**, and **`F.fakeHold`** have minimal, almost shy responses compared to how dramatic they sound.
4. **The lead stylus and vocoder bars use rough approximations where richer live data is available.**
   - The lead stylus sweeps blindly back and forth on a fixed 4-bar sine wave (`styX = 0.78 * hx * sin(TAU * barF / 4)`) instead of moving with actual melodic phrasing and note changes (`Au.noteAge`, `Au.noteStep`).
   - `director.js` collapses the browser's 1024-bin FFT into just **5 bands**, and `12_optical_desk.js` linearly interpolates those 5 bands into the **8 vocoder glass bars** — smearing adjacent formants together.
5. **Plate transitions and wet-bus stamps are uniform.**
   - Switching plates (`tPlateA` → `tPlateB`) is a flat linear opacity crossfade (`mix(plateA, plateB, uMix)`), which briefly flattens contrast.
   - Every wet-bus deposit (`uDep[0..7]`) is an identical circular Gaussian dot (`exp(-dot(a,a)/r^2)`), whether it came from a crisp snare hit, a receding echo, or a singing melody note.
6. **Station Day ↔ Night barely reaches the Desk's colors.**
   `viz.js` interpolates `SIGNATURES` for `st.station.mix`, which only nudges `fog` and `grain` — the actual `MOODS` palette and contrast stay untouched as day turns into night.

---

## 3. Pillar 1 — Richer Track Plates & Liquid Transitions (Zero Per-Frame GPU Cost)

Because `BAKE` runs **once per track** (~0.4 ms), we can dramatically expand the visual universe of the Optical Desk with **0.00 ms impact on frame rate**.

### 3.1 Four New Painting Schools (4 → 8 Distinct Optical Media)
Keep the existing four schools (and smooth out `Tidal eddy`'s corner wrap so it can pan freely), and add four genuinely different seamless-toroidal plate generators that stay 100% soft-edged and painterly:

1. **Oil-on-Glass Cells (Joshua Light Show):** Smooth-minimum (`smin`) toroidal Voronoi pools with rich pooled-pigment membranes between immiscible cells. Driven by `pat.bass` rest ratio and `uHarm` chord ratios — looks unmistakably like an overhead liquid-light projection plate. *(Favored by acid, dubstep, techno, psy, playgrounds.)*
2. **Mineral Agate / Geode Strata:** Concentric domain-warped bands with deep folded pockets and fine crystalline mineral seams (`tField.a`). Pairs extraordinarily well with Eli's `grain = 2` and `cleanMix = 0.82` settings. *(Favored by deep dub, dub techno, dark rumble, minimal.)*
3. **Cymatic Interference Pools:** Multi-center harmonic wave interference whose wavelengths come directly from `uHarm` (the track's actual chord intervals!), producing lush, glowing water-basin interference caustics and soft nodal ridges. *(Favored by melodic, house, choir, ambient, phrygian.)*
4. **Combed Ebru Marbling:** Two-pass analytical comb-drag and feathering baked straight into `tPlate` (alternating shear strokes + spiral pin-drags keyed to `seed` and `skeleton`), giving the dry plate authentic Turkish/Suminagashi marbled veins before the real-time currents even start moving it. *(Favored by jungle, rockers, dub disco, roots dub.)*

**Why this matters:** Pressing `Skip` or `SHIFT` stops giving you "another wavy gradient in different colors" and starts giving you genuinely distinct physical media — all driven by the exact same Optical Desk.

### 3.2 Liquid Current-Driven Plate Dissolves (Replacing Flat Opacity Fades)
Replace `pc = mix(plateA, plateB, uMix)` with an optical **relief-and-current dissolve** driven by `tFieldA.b` (depth) + `uMix`:
- **On a chapter evolution or major drop:** the new painting wells up first through the deep basins (`B < uMix`) and spreads outward across the crests, with a thin rich chroma seam right along the advancing edge (`4 * m * (1 - m)`).
- **On a track transition (`mixout` / `Skip`):** the new plate sweeps in along the active flow topology's current, as if fresh dyed oil is displacing the old dish.
- **Cost:** ~4 lines of GLSL, zero extra texture reads, zero muddy mid-fade washout.

---

## 4. Pillar 2 — Deeper Musical Reactivity (Wiring What the Engine Already Knows)

This is the highest-leverage reactivity upgrade: making the picture answer the **actual arrangement, transitions, phrasing, and live knob twists** of spacedub.

### 4.1 Choreograph the Mix Between Tracks (`mixout` / `mixin` + Tease)
Both engines already emit `mixout` and `mixin` gestures (with `v` carrying the teased voice). Right now they are ignored.
- **Read `mixout` and `mixin` in `director.js`** (`F.mixOut`, `F.mixIn`, `F.teaseVoice`).
- **During the drum bridge (`mixout`):** instead of fading into a wash mist (which doesn't happen on a mixed track!), keep the groove crisp and dry, gently pull the old plate's wet trails into longer echoed ribbons (`x_mix_echo`), and when the **tease** (`g.v`: melodica, horn, or sigh) enters over the last 4 bars, let it paint a **vivid foreign-hued filament** — previewing the color temperature of the incoming track inside the outgoing one!
- **Across the handoff (`mixin`):** trigger the liquid current dissolve (Section 3.2) smoothly across the boundary so the new track flows straight out of the old track's groove with zero dead air.

### 4.2 Give Every Structural Gesture Its Own Unmistakable Drama
Make the arrangement feel like a film score instead of slight tweaks to gain and saturation:

| Musical Moment | Current Visual Response | Proposed Optical Desk Upgrade |
| --- | --- | --- |
| **`F.breakdownFlavor` (`0 / 1 / 2`)** | Unused! All 3 look identical. | **Flavor 0 (Open / Spacious):** gentle zoom-out + wide atmospheric mist; **Flavor 1 (Filtered / Submerged):** deeper chromatic shadow + slow upward buoyancy; **Flavor 2 (Stripped / Dubby):** high-contrast velvet dry plate where only the wet echo ribbons glow. |
| **`F.half` (Half-Time Drop)** | Kick -30%, `speed * 0.55`. | **Heavy gravity shift:** pull all 6 oil bodies lower and wider (`aspectStretch`), deepen the kick ring (`1.3×` slower, heavier push), drop relief contrast into dense molten weight so half-time *feels* twice as heavy. |
| **`F.fakeHold` (Fakeout Drop)** | Small horizontal light bar + outer dim. | **False break:** on the nominal downbeat, the rising tide front flashes open and snaps back down into vacuum tension while the kick ring pulls tight outward, holding breath until the true return detonates. |
| **`X.ghostThrow`** | `dry * 0.65`, `wet * 1.5`. | **Negative-space shadow flip:** briefly plunge the dry plate into velvety dark chroma (`dry * 0.35`, deeper shadows) while sharpening and intensifying the wet dye & pigment seams — so for one beat you see *only the echo's ghost*. |
| **`X.recede`** | `sat * 0.85`, `dry * 0.88`. | **Cavernous pullback:** smoothly ease `uZoom` below `1.0` (`0.88`), open chamber mist (`uDiff`), and cool peripheral color temperature toward the deep shadow tone. |
| **`X.tapeBrake` & `brakeSnap`** | `post.js` vertical sag + slow time. | **Syrupy optical drag:** add warm amber tape-saturation tilt + downward gravitational advection pull in `ADVECT` during the brake, followed by an elastic upward recoil on `brakeSnap`. |
| **`F.arrive` (Track Intro)** | Gain fades `0.6 → 1.0`. | **Optical unfolding:** begin tighter in the plate's deep ground with calm bodies, and smoothly open contrast, relief, and body size as the first 8 bars bring instruments in. |

### 4.3 Phrase-Driven Melody Drawing & Real 8-Band Vocoder Formants
- **Upgrade `fs.audio` from 5 bands to 8 log-spaced bands** (same single FFT loop in `director.js`, zero allocations, ~0.01 ms). Feed all 8 directly into `V.uVoc[0..7]` so the **8 vocoder glass bars** genuinely articulate low-to-high vocal formants instead of interpolating 5 smeared bands.
- **Make the Lead Stylus Follow Musical Phrasing:** Instead of sweeping `styX` on a fixed 4-bar sine wave regardless of whether the lead is playing staccato bursts or long held notes, advance the stylus's horizontal arc **proportional to melodic activity and real note onsets** (`Au.noteAge === 0` nudges forward in the direction of `Au.noteStep`; held notes linger and swirl gently in place; big octave leaps arc boldly across the frame). Now the ink ribbon actually *draws the melody's shape*.
- **Wire Live Performance Dials That Are Currently Ignored:**
  - **`bus_sweep` (manual filter sweep):** normalize `bus_sweep` Hz alongside scripted `X.sweep` so sweeping the filter on the Board immediately lifts the liquid and turns the low ground airy!
  - **`x_pump` (sidechain pump):** add a subtle, smooth mid-tone duck-and-breathe synced to the kick on house/techno presets where pump is active.
  - **`x_reverse`:** smoothly reverse local flow advection / eddy spin when reverse FX engages.
  - **`x_phase_chords` / `x_phase_echo` / `x_phase_hat`:** fold all three into `D.chorus` iridescence (currently only `x_phaser` and `x_chorus` are read).
  - **`x_cloud_pitch`:** add gentle upward buoyant shimmer drift in the wet bus when pitched cloud is on.
  - **`score.swing` & `score.skeleton`:** let `swing` modulate the elastic lope of the body shoves and hat-figure walk, and let `skeleton` (`onedrop` / `rockers` / `steppers`) bias the directional gravity of snare lurches and body homes.
- **Distinguish Two Remaining Unmapped Voices:**
  - **Breakbeats (`x_break`, `x_break_chop`):** when a chopped break is active, add brief curved micro-slit refractive offsets on accented break hits (a softer, liquid cousin of the glitch row-cut) so jungle and DnB feel kinetic and sliced.
  - **Hand Percussion (`perc`):** upgrade `uVis[3]` from tiny hashed dots in `ADVECT` to small, tactile **clustered water-dimple ripples** on the surface oil (smaller and warmer than hats' mercury ripples), making nyabinghi and dub percussion immediately legible.

### 4.4 Optional Follow-Up: Bringing 60 Hz Spectral Detail to the Living-Room Panel
Right now `Au.has === 1` only in the browser WASM engine (`web/`). On the SuperCollider `panel/` (room speakers), `director.js` falls back to 10 Hz strip meters and score approximations, so pitch tracking and real 8-band vocoder bars don't work there.
- *Clean future upgrade (small dual-engine parity task):* append **8 lightweight spectral band peaks** (8 floats, ~32 bytes) to `/sd/meter` only while a visualizer client is connected, or optionally bump meter rate to 20–30 Hz when VIZ is open. Zero audio change, gives the living-room speakers the same liquid responsiveness as the browser engine.

---

## 5. Pillar 3 — Greater Variety Across Genres, Presets & Long Sessions (Zero New Dials)

### 5.1 Genre & Preset Optical Profiles ("Desk Character")
Directly answers Eli's note in `STATE.md`: *"whether the ring should be half that for some kinds of music, and whether a preset should have its own Lab values one day."*

Instead of adding preset-management UI, add a quiet, automatic **Genre / Preset Character Profile** in `presets.js` (6–8 clean archetypes keyed by genre + `sig.twist` + `bpm` + `x_beatless`) that gently biases the *baseline* optical character **underneath** Eli's Lab dials (so his Lab adjustments still act as multipliers/overrides on top, and `Reset` always works predictably):

| Musical Family | Automatic Optical Character Bias |
| --- | --- |
| **Roots Dub & Nyabinghi** | Deep slow kick ring (`1.0×`), warm mineral grain, longer dyed echo trails (`wetDecay +25%`), softer mercury ripples, favors *Stratified horizon* / *Combed Ebru* / *Mineral agate*. |
| **Deep Dub & Dub Techno** | Rich velvet shadows, deeper wet marbling (`curlAmt +15%`), moderate ring (`0.75×`), strong chord raking light, favors *Mineral agate* / *Tidal eddy* / *Layered veils*. |
| **House, Garage & Disco** | Snappy lighter ring (`0.6×` on 4-on-the-floor so it grooves instead of hammering), brighter chromatic chord splits, buoyant upwelling bodies, playful open-hat drama, favors *Cymatic pools* / *Layered veils*. |
| **Techno, Electro & Acid** | Tight crisp ring (`0.75×`), leans hats toward `prism` / `combo` or `glass` on machine kits, stronger curl & oil-slick iridescence on acid lines, crisp high contrast, favors *Oil-on-glass cells* / *Mineral agate*. |
| **Jungle, DnB & Footwork** | Fast nimble ring (`0.55×`), sharper snare lurches & braided currents, snappy high-velocity ribbon trails, favors *Braided currents* / *Combed Ebru*. |
| **Dubstep, Grime & Halftime** | Maximum ring weight (`1.15×`), deep body lens & wobble contour folding, dramatic raking chiaroscuro, favors *Oil-on-glass cells* / *Tidal eddy*. |
| **Ambient, Downtempo & Beatless** | Ring fades cleanly out (`0.25×` or `0` when beatless), ultra-calm luminous caustics, long meditative mist trails, richer slow harmonic color breathing, favors *Cymatic pools* / *Stratified horizon*. |

*(And `presets.js`'s existing unused `twist` tags — `'flutter'`, `'rings'`, `'prism'`, `'mercury'`, `'tunnel'`, `'iris'`, `'bauhaus'`, `'symmetry'` — can finally whisper subtle preset-specific personality into each plate!)*

### 5.2 True Three-Act Visual Evolution (`Tight → Dubby → Deep`)
Right now a 5-minute track shifts mood across Acts 1–3 (`actF`), pans sections, and changes flow topology — but its *material texture* stays roughly the same from minute 0 to minute 5. Tie a cohesive physical arc to `fs.thirdF` + `fs.block.chap`:
- **Act I (Tight):** Dry plate forward, crispest mineral grain, tight focused bodies, restrained wet trails, zero symmetry fold — establishing the track's painting cleanly.
- **Act II (Dubby):** Wet marbling opens up, bodies grow more refractive and interactive, chord splits widen, flowing caustics intensify, visitors leave longer braided ribbons.
- **Act III (Deep):** Maximum visual richness — deeper plate magnification, oil-slick iridescence along seams, spiral/kaleido topologies more willing to engage on peaks, dramatic chiaroscuro lighting — before sublimating into atmospheric mist in the wash (or weaving directly into the next track on `mixout`).

### 5.3 Expanded Curated Mood Library + Station Day ↔ Night Color Arc
- **Mood audit & expansion (`moods.js`):**
  - First, audit the 16 existing moods for any complementary pairs that still tend toward mud even with `cleanMix = 0.82` (tuning their secondary wash hues by 10–15° onto cleaner OKLab jewel arcs).
  - Add **8 new high-craft moods** covering rich aesthetic territories currently missing:
    - *Chiaroscuro Gold & Ink* (warm obsidian + burnished ochre + smoked umber — classic nocturnal dub)
    - *Iridescent Petrol* (wet-asphalt charcoal + peacock cyan + deep violet + copper)
    - *Cinnabar & Slate* (cool stormy slate + rich vermilion lacquer + pale ivory-peach)
    - *Jade & Bone* (deep malachite ink + celadon wash + warm bone heart)
    - *Cobalt & Vermilion* (gallery-grade ultramarine + deep crimson-coral)
    - *Ultraviolet Moss* (forest shadow + muted chartreuse + deep plum)
    - *Amber Monochrome* (Rothko warm tonal study: espresso, burnt sienna, honey, ember — zero clashing complement!)
    - *Nocturne Sapphire* (pure deep twilight blues and pale silver-aqua — meditative monochrome-cool!)
- **Connect `The Station` (`station.mix`) to the Desk's color world:**
  Pass `station.mix` (`0 = Day` → `1 = Night`) into `12_optical_desk.js` so day tracks lean toward luminous warm/analogous lightness (`L + 0.04`, golden key light) and gradually deepen over hours into velvet nocturnal moods (`L - 0.05`, cooler shadow depth, richer jewel contrast).

### 5.4 Two New Flow Topologies + Soft 3-Fold / 6-Fold Symmetry
- **Finish the deferred 3-fold / 6-fold soft mirror** (noted as unbuilt in `STATE.md`): a smooth polar-angle fold with a soft core radius (`sqrt(r*r + 0.04)`) so there is never a pinched center singularity or hard seam — turning high-energy peaks, psy, and acid passages into hypnotic organic stained-glass rosettes!
- **Add 2 new flow topologies** to `FLOW_TOPOS` (using the exact same zero-cut `flowP` glided parameter system, zero extra cost!):
  - **`Thermal columns` (Rayleigh–Bénard Convection):** alternating warm rising plumes and cool sinking columns that visibly pull oil bodies upward like a true heated lava lamp.
  - **`Spiral shear` (Differential Orbital Flow):** inner liquid rotates faster than outer liquid, stretching wet-bus echoes and visitor ribbons into sweeping astronomical spiral arms!

---

## 6. Pillar 4 — True Optical-Bench Physics (Light, Caustics & Ink Craft)

These are small, surgical shader upgrades (~0.05–0.15 ms pure ALU each) that elevate the **optical beauty and physical believability** of the Desk without changing its identity.

### 6.1 Analytical Flow Caustics (Sunlit-Water Light Focusing, Zero Textures)
Right now, liquid warps (`sw`, `flowV`, `lens`) only move UV coordinates. In real optics, whenever a refracting liquid surface bends rays inward (negative divergence of displacement `∇·d < 0`), **light physically concentrates into glowing caustic ribbons**, and where rays diverge (`∇·d > 0`), light thins into rich shadow!
- Because `sw` and `flowV` are smooth analytical sine/vortex sums, we can compute their **exact divergence in ~6 lines of pure ALU** (zero extra texture reads!).
- Multiply that subtle focusing factor into local jewel chroma & lightness (`c.x *= 1 + k * caustic`, `c.yz *= 1 + 1.4 * k * caustic`, clamped softly so it never clips to white).
- **Result:** Wherever waves, bodies, and currents fold together, luminous jewel caustics naturally shimmer along the folds — like light passing through real moving oil and water on an optical projector!

### 6.2 Dual-Source Optical Lighting (Sculptural Depth Without Brightness)
Right now `uLight` is only really felt during `stab` hits (otherwise relief shading is a flat `0.1 * uRelief * shade`).
- Add a soft, continuous **rim / backlight opposite `uLight`** (`coolCounterTone` grazing the steep edges of the 6 oil bodies `rim` and plate relief `tField.b` slopes) paired with the warm orbiting chord key light.
- Keeps mean luminance dark-room comfortable while giving the 6 buoyant liquid bodies unmistakable 3D glass-meniscus dimensionality!

### 6.3 Calligraphic Wet-Bus Brush Stamps & Crisp Ebru Filaments (`ADVECT`)
Currently all 8 wet-bus deposit slots (`uDep[0..7]`) paint identical soft circles, and trails soften gently over time.
- **Oriented Elliptical Stamps:** Pass an orientation/stretch along the local flow or hit angle (reusing/packing a small uniform) so:
  - **Snares** stamp sweeping, curved calligraphic brushstrokes across their side of the frame.
  - **Echo repeats** stamp progressively narrower, curved crescent wakes receding inward.
  - **Lead notes** stamp tapering ink-quill strokes aligned with the stylus's travel vector.
- **Curl-Perpendicular Filament Sharpening (when dry/crisp):** When `chamber` and `cloud` are low (`uDiff < 0.04`), add a tiny chroma-preserving contrast nudge along thin pigment trails so wet ink stretches into delicate, razor-crisp **Japanese Suminagashi / Turkish Ebru threads** instead of dissolving into faint smudges — then still blooms seamlessly into atmospheric mist the moment `chamber`, `cloud`, or `wash` opens!

### 6.4 Occasional Drifting Optical Glass Elements
In the spirit of the voice iris and vocoder glass bars (pure refraction + hue turn, zero added white light), allow select sections or moods to gently drift **one subtle architectural optical glass piece** across the plate:
- e.g., a single **wide, soft-edged anamorphic glass band** (gently stretching and prism-warming what flows behind it on house/techno sections), or a **slow-drifting convex magnifying lens** floating over quiet ambient sections.
- Always soft-edged, always low-key, fading completely flat on quiet moments or when another signature effect (vocoder/iris/tide) takes the stage so the screen never gets busy.

---

## 7. Pillar 5 — Optional Craft & Delight (Low Priority / Cherry-Pick Later)

Three self-contained extras that enhance the Optical Desk nicely once the core upgrades above feel great:

1. **Tactile Liquid Touch (Direct Finger/Mouse Stirring):**
   On a phone, tablet, or desktop, dragging across the open canvas (outside `#vizBar` and `#vizLab`) injects a gentle swirl into `twistU` and drops a faint matching dyed ink ribbon into `tCanvas` — literally letting you dip a finger into the Optical Desk's liquid dish! A quick tap still wakes/hides the bar; zero cost when untouched; zero UI needed.
2. **Three Desk-Native Optical Surface Modes (Reinventing "Looks"):**
   The old `post.js` looks (`Watercolour`, `Oil`, `Dream`, `Liquid glass`, `Ink trails`) were designed to soften blocky 3D meshes and blurred the Desk too much. Later, we could replace them with **3 crisp, zero-veil optical surface lenses** built specifically for the Desk — *Liquid Glass* (current default), *Wet Lithograph* (fine cold-press paper tooth + subtle pigment pooling at wash boundaries, zero blur), and *Fluted Lens* (gentle curved glass ribs breathing with section energy) — selectable in Lab or gently paired per track.
3. **Curated External Plate Gallery (`setPlateTexture` — Approach B):**
   `12_optical_desk.js` already has `setPlateTexture()` and the `DERIVE` shader built and tested (`DERIVE` converts any image into OKLab + flow + depth + seams in 0.3 ms). Adding a tiny optional "Drop an image" affordance inside `LAB` (or a small set of 4–6 bundled macro abstract plates: agate slice, macro alcohol ink, oil slick, nebula) would let Eli play the entire Optical Dub Desk over real photography or paintings with almost zero new code.

---

## 8. Suggested Phased Roadmap (Bite-Sized, Never Overwhelming)

Rather than building everything at once, each slice below is **independent, 1–2 hours of focused work, verifiable with stills + `viz-harness.mjs` + `viz-time.mjs`**, and immediately noticeable to the eye:

| Phase | Slice | What Changes Visually | GPU Cost | Touched Files |
| --- | --- | --- | --- | --- |
| **Phase 1** *(Biggest immediate variety jump)* | **4 New Plate Schools + Liquid Plate Dissolve** | Every track skip opens a genuinely new physical medium (Oil Cells, Agate Geode, Cymatic Pools, Combed Ebru) and melts between plates along currents instead of flat crossfades. | **+0.00 ms/frame** (one-shot `BAKE` only) | `12_optical_desk.js` |
| **Phase 2** *(Biggest reactivity jump)* | **Full Musical Cue Pass + 8-Band FFT + Phrase-Driven Stylus** | Mix transitions (`mixout`/`mixin` + tease), all 3 breakdown flavors, heavy half-time drops, dramatic fakeout/ghost/recede/brake, live `bus_sweep`, real 8-band vocoder bars, and a lead stylus that draws actual melody phrasing. | **+0.02 ms/frame** | `director.js`, `12_optical_desk.js` |
| **Phase 3** *(Long-session & genre depth)* | **Genre Optical Profiles + 8 New Moods + 3-Act Arc + 2 Topologies & 3-Fold Mirror** | Ambient, dub, house, techno, jungle, and dubstep each have their own instinctive optical feel; tracks evolve across 3 true material acts; Station Day↔Night shifts the palette; 3-fold organic kaleido & spiral/convection flows join the rotation. | **+0.03 ms/frame** | `presets.js`, `moods.js`, `viz.js`, `12_optical_desk.js` |
| **Phase 4** *(Optical-bench craft)* | **Analytical Flow Caustics + Dual Lighting + Calligraphic Wet Stamps** | Real sunlit-water light focusing along liquid folds, sculptural meniscus rim light on oil bodies, and sweeping calligraphic ink strokes in the wet bus. | **+0.12 ms/frame** | `12_optical_desk.js` |
| **Phase 5** *(Optional polish)* | **Touch Stirring, Panel 8-Band Spectral Parity, or Drop-an-Image Plate** | Playable liquid touch, living-room speaker 60 Hz spectral parity with the browser engine, and optional photo/painting plates via `setPlateTexture()`. | **+0.00–0.05 ms** | `viz.js`, `12_optical_desk.js` (+ `engine/` & `spacedub-core` only for panel spectral parity) |

### Where to Start?
If we only pick **two slices** next: **Phase 1 (New Plate Schools + Liquid Dissolves)** + **Phase 2 (Musical Cues, Mix Transitions, 8-Band FFT & Phrase Stylus)** will deliver the single biggest leap in both **creative variety** and **musical reactivity** while keeping the frame time virtually identical and adding **zero** new UI or Lab dials.
