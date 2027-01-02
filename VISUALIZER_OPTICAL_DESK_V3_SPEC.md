# Spacedub Visualizer — Optical Desk v3 Spec (Chromatic Alchemy, Wild Hats & Live Tuning Lab)

Status: **Next-steps specification (2027-01-01)**, written from Eli's live-motion feedback on Optical Desk Pass 3 (`4ac744a`, [12_optical_desk.js](panel/static/viz/worlds/12_optical_desk.js)).

> **Hard invariant (unchanged):** **60 fps is non-negotiable** on MacBook Pro and phone (`< 1%` late frames, zero consecutive misses, zero raymarching, zero 3D geometry, zero per-frame allocations, dynamic governed resolution via `engine.js`). No thin hairlines, no boxy polygons, always lush OKLab color — never milky white fog, never blurry gray soup.

---

## 1. Critique of Pass 3 (`4ac744a`) Against Eli's Feedback

Pass 2 and Pass 3 nailed the core liquid motion (*"the movement is wonderful"*, *"trending right"*), fixed the center hole, wired all 25 strips + 60 Hz analyser + pitch mapping, and held 1.65–1.9 ms on desktop GPU. Reading the shaders line by line explains **every single flaw** Eli just spotted in motion:

### 1.1 "The white filter that sort of blooms over everything — is that based on one of the chorus type sounds or something? It's too white, too diffuse."

**Yes — it is a triple stack of chord/pad/wet/bloom brightening that bleaches the whole picture toward milky white:**

1. **`post.js` Global Low-Knee Bloom (`knee = 0.2`, `uBloom = 0.9`):**
   In `panel/static/viz/post.js` (`L291`) and `engine.js` (`L381`), the bloom pass extracts **everything above `0.2` linear luminance** — which is almost the entire illuminated painting (`OKLab L = 0.50–0.88` → `0.15–0.75` linear!) — blurs it across 3 octaves, and adds `0.9 * glow` back across the whole screen. Because `uHeartC` is pale near-white (`L = 0.88–0.90`) and ACES desaturates bright values to white, this literally coats the entire frame in a diffuse milky veil.
2. **Chords (`stab`, `organ`) & `uHeartC` Additive Light Wash Out the Dry Plate:**
   In `12_optical_desk.js` (`L343–370`):
   - `stab` mixes 70% of the screen (`smoothstep(-0.7, 0.9, ...)`) directly toward near-white `uTone[3]` (`L = 0.88–0.90`) plus `+0.04` lightness.
   - `organ` mixes `0.9 * body` toward `uOrganC` (`L = min(0.86, tones[3] + 0.12)`) plus `+0.04` lightness — turning the liquid bodies themselves pale.
   - `emit` then adds `uHeartC` on top for `uHeart * pc.a * 0.35`, `crest`, `sheen`, `spring`, and `rain`, pushing linear RGB over `1.0` into ACES's white knee.
3. **The Wet Return (`tCanvas`) Diffuses 60×/Sec Into Milky Fog and Adds Linearly:**
   - Every 16th-note hat dumps pale `sparkC` (`L = 0.86`, gain `9–11`) into `tCanvas`; `sigh`/`drone` fills 60% of the frame height; all visitor colors are averaged 50% with near-white `tones[9]`.
   - `ADVECT` runs a 4-tap blur (`uDiff = 0.04 + 0.1*soft + 0.35*chamber + 0.3*cloud + 0.45*washed`) **60 times per second**, turning all those pale deposits into one diffuse milky blanket.
   - `VIEW` (`L377`) then **adds** `col += wet * uWet` linearly over the plate — double-bleaching the image and feeding even more white into `post.js`'s `0.2`-knee bloom!

### 1.2 "The hats are still not obvious enough. Do something wild and obvious with them."

Why Pass 3's "hats as rain" still faded into the background:
- The rain rings (`uDrop`, `L305–312`) only displace UV by `0.026` (~2.5% of screen) over a soft gradient, and their pale `0.22 * rain` emission disappears straight into the milky bloom/wet fog.
- The surface shiver (`uFine.x = 0.006 * hatLv`) is ~0.6% of screen height — practically invisible on a phone or across a room.
- Sparks (`overlay`) are tiny pale additive dots (`size = 0.028`) that wash out over bright backgrounds — and Eli preferred **no spark overlay** at all!
- **Takeaway:** Hats are the crisp, electric rhythmic skeleton of dub/house/techno/jungle. Polite tiny ripples and faint dust motes will never read as loud as the bass and lava-lamp bodies. Hats need **bold, high-contrast chromatic/optical punctuation** (using the same crisp-vs-organic thrill that made Eli love the glitch row-cut!).

### 1.3 "The best look was motion and detail all the way up, fully clear/soft all the way down, no overlays."

Look at what those settings (`motion = 1.5`, `detail = 1.5`, `soft = 0`, `Look = Clear`, `Sparks = off`) actually told the shader:
- `soft = 0` → `uLod = 0` (sharpest plate mip!) and minimum `uDiff` (least wet-bus fog!).
- `detail = 1.5` → crispest fine grain & hat relief.
- `motion = 1.5` → strongest audio-driven shoves & warps (`shoveK = 1.5`), while idling stayed controlled (`mA = 1.1`).
- `Clear` + `Sparks: off` → zero blurry overlay lenses and zero floating screensaver dust.
- **Takeaway:** Our resting defaults (`soft = 0.5`, `motion = 1.0`, `detail = 1.0`, heavy `0.2`-knee bloom, blurry wet bus) are calibrated **far too soft, hazy, and timid**. Crisp, jewel-saturated, high-contrast liquid materiality with bold musical motion should be the **default**!

### 1.4 "There have got to be ways to carefully, intelligently bring more motion/color/change in with the changing sound elements."

Why Pass 3 still feels visually narrower than the music over a 5-minute track:
1. **Frozen Track Palette & Geometry:** `tPlate` is baked once with 1 fixed mood and 1 fixed archetype. Section changes only pan `±0.25` UV (`±0.11` in `Tidal eddy`!) and zoom `1.0–1.16×`.
2. **Timid Body Contrast (`0.24 * body`):** The CPU carefully steers 6 bodies to bass notes, chord roots, and heard melody pitch, yet `VIEW` (`L336`) only blends them at `24%` into the same tones as the background — hiding half the musical motion we already computed!
3. **Too Many Instruments Sharing One Mechanism:** Bass, kick, snare, stab, skank, and leads all shove the same 6 faint blobs. Without distinct **optical grammars** (marbling drag, raking chiaroscuro light, chromatic hue-folding, prism cuts, topology morphing), your eye can't read the full richness of the mix.
4. **No Live Tuning Visibility:** Eli had to guess whether the white bloom came from chorus, chords, wet bus, or bloom — and had only 3 coarse sliders (`soft`, `motion`, `detail`) to explore the space.

---

## 2. Pillar 1 — Kill the White Wash & Re-Center Around Crisp Jewel Materiality

### 2.1 High-Knee Optical Bloom (`post.js` + `engine.js`)
- Expose `uBloomKnee` on `post.js`'s `mDown` pass (or per-world bloom config `{ bloomAmt, bloomKnee }`), keeping existing worlds at `0.2` so nothing regresses.
- For Optical Desk v3, default to **`bloomKnee = 0.85`**, **`bloomAmt = 0.22`** (both live-tunable in the Debug Lab!). Only genuine hot jewel crests get a tight optical halation — **zero diffuse milky haze over midtones**.

### 2.2 Crisp Ebru-Marbling Wet Bus & Chromatic Dye Compositing (`ADVECT` + `VIEW`)
Stop turning `tCanvas` into milky fog and stop adding white light linearly onto `col`:
- **Near-zero default wet diffusion (`wetDiff = 0.015`):** Trails stay **razor-crisp and fluid** like Japanese Suminagashi / Turkish Ebru marbling — only turning misty when `chamber`, `cloud`, `breakdown`, or `wash` genuinely opens up!
- **Saturated, deeper wet deposits:** Stop averaging visitor/hat/snare inks 50% with near-white `L = 0.88`. Deposit rich mid-high chroma OKLab colors (`L = 0.62–0.74`, high `C`) and store wet pigment cleanly.
- **Chromatic Dye Compositing (Default `wetBlend = Dye`, switchable to `Screen` / `Additive` in Lab):**
  Instead of `col += wet * uWet` (which clips straight into ACES white), blend `wet` into `col` via **luminance-aware chromatic mixing + soft highlight lift**:
  - Where `wet` lands, it **dyes** the underlying liquid richly toward the wet pigment's saturated hue (preserving deep contrast and texture!) and adds only a restrained, shoulder-compressed specular lift (`wet / (1.0 + 1.4 * lum(col))`) — so overlapping snares, echoes, and visitors deepen into glowing stained glass instead of bleaching to white!

### 2.3 Saturated Chiaroscuro Chords (Zero White Bleaching)
- **`stab`:** Instead of washing 70% of the frame toward white `uTone[3]`, `stab` casts **dramatic raking directional light** across the relief gradient (`grd + gradM`) — warming lit slopes into high-chroma molten gold/amber/coral (deepening shadow slopes by `-12%` at the same time so contrast *rises* instead of flattening to white!).
- **`organ`:** Instead of brightening bodies to pale `L = 0.86`, `organ` drives a **deep, saturated jewel-core harmonic glow** (`L = 0.58–0.70`, `1.45×` chroma, `+45°` OKLab hue rotation from Primary Wash) pulsing organically inside the liquid bodies.
- **Crisp resting defaults:** Default `plateSharp = 1.0` (`uLod = 0` at `soft = 0`), `contrast = 1.15`, `chroma = 1.25`, `Sparks = off` by default (hats now live dramatically inside the optical engine itself, with optional bold shards available!).

---

## 3. Pillar 2 — Wild, Unmistakable Hats (4 Switchable Optical Modes + Combo)

Hats get their own dedicated, bold, non-white optical grammar in `VIEW` (zero bloom-bleaching, 60 fps, switchable live in the Debug Lab and bar so Eli can audition and combine them!).

Each hat hit (from `score.pat.hat` with `e.dur` openness, PLUS `fs.audio.airFlux` for unscored breaks/tapes) advances a discrete rhythmic counter `hatIdx` and drives up to 8 active hat slots (`uDrop[0..7]`):

### Mode 1 — `Prism Cuts` *(Default Wild Mode — Crisp Chromatic Dispersion Bands)*
- Every hat snaps a **curved optical prism lens / caustic cut** across a dynamic chord of the canvas (positioned along the section's rhythmic Lissajous/arc figure and angled smoothly along the local fluid flow — curved, zero jagged polygon edges!).
- **How it looks (zero white flash!):** Inside the narrow sweeping prism band, the shader performs a **3-channel OKLab/RGB chromatic dispersion split** (sampling `tPlate` at `+offset` for warm red/gold, `0` for mid, `-offset` for electric cyan/violet!) paired with a **crisp refractive jump (`0.08–0.14` UV shear)** and a thin dark velvet shadow edge on the trailing side.
- **Closed hat:** razor-snappy tight curved prism flash (`width = 0.035`, `decay = 0.16 s`) that clicks cleanly along the 16th-note groove like refracted crystal.
- **Open hat (`e.dur >= 0.35`):** launches a **wide sweeping liquid-prism curtain** (`width = 0.11`, traveling across half the screen over `0.55 s`) that bends and rainbow-splits the painting as it glides through!

### Mode 2 — `Mercury Ripples` *(High-Contrast Liquid Impact Shockwaves)*
- Upgrades Pass 3's subtle rain into **bold, unmistakable liquid-mercury impact crowns**:
  - `4×` stronger refractive lens displacement (`0.10–0.15` UV heave) with **double-wave concentric ridges** (primary crest + trailing trough).
  - **Chromatic inversion ring (not white!):** Inside the ring crest, the liquid's OKLab hue rotates sharply (`+110°` to `+150°` complementary flash!) with a dark velvety outer trough (`-28%` lightness) — so every single 8th/16th hat pops with vivid jewel contrast against ANY background color!
  - Open hats spawn a wide, slow-expanding **kaleidoscopic refraction halo** that folds the painting inside its wake.

### Mode 3 — `Stepped Glass` *(Quantized Optical Step-Sequencer Ribs)*
- Inspired directly by Eli's love of the glitch row-cut's crisp rhythmic punctuation:
- Each hat hit **discretely steps** (`hatStep++`, snapped over `25 ms`) a set of **curved fluted Fresnel glass ribs** sweeping across the active band of the frame — shifting the refractive offset, rib phase, and opposing chromatic tint **one crisp notch per hat hit**!
- Open hats widen the fluted aperture and send a shimmering harmonic wave across all ribs; when hats drop out (mute/breakdown), the glass smoothly melts completely flat back into pure liquid.

### Mode 4 — `Chromatic Shards` *(Reimagined Bold Overlay — Optional)*
- Replaces faint white dust motes with **bold, high-saturation jewel-colored liquid droplets / crescent arcs / iridescent lozenges** rendered in a crisp **dark-haloed / glowing-core** instanced pass (so they pop cleanly even over bright areas without washing to white!).
- Arranged along a **choreographed rhythmic arc / orbital step-sequencer** that visibly traces the 16th-note pattern across the frame; closed hats stamp crisp vivid jewel droplets, open hats fling sweeping shimmering confetti crescents.

### Mode 5 — `Combo` *(Prism Cuts + Mercury Ripples)*
- Closed hats fire tight **Prism Cuts** while open hats & accented hits burst **Mercury Ripples** — giving instant visual separation between closed-hat tick and open-hat splash!

---

## 4. Pillar 3 — Wild Creativity: Living Chromatic Alchemy, Suminagashi Marbling & Evolving Topologies

To bring dramatically more **intelligent motion, color, and transformation** from the changing sound elements — without ever sacrificing 60 fps or turning into random chaos:

### 4.1 Real-Time Recursive Curl Marbling (Zero-Blur Suminagashi Fluid)
Upgrade `VIEW`'s domain warp from 3 gentle sine waves into a **2-octave audio-sculpted curl marbling field** (`< 0.15 ms` pure ALU!):
- **Octave 1 (Macro Tectonic Flow):** Large sweeping S-folds and buoyant plumes driven by **bass contour, sub weight, and section topology**.
- **Octave 2 (Recursive Fine Filaments):** Evaluates a second curl warp *at the already-warped coordinates* (`q2 = q1 + curl(q1)`), producing genuine **oil-on-water marbling swirls, paisley hooks, and crisp folded pigment veins** — driven directly by **melodic energy (`mel`), `growl`/`mid`/`acid`, and live 60 Hz `fs.audio.mid + pres + melFlux`**!
- **Drag-Through-Water Stylus for Leads (`melodica`, `horn`, `siren`, `voice`, `audio.note`):**
  When a melodic voice plays, its active body leaves a **velocity-coupled swirl wake** in both `VIEW` (higher body contrast `0.65` instead of `0.24`, crisp pooled chromatic rims!) and `ADVECT` (tight, low-diffusion, high-chroma marbled ink filaments), visibly **stirring** the painting at the exact pitch height (`Au.semi` / `centroid`)!

### 4.2 Five Switchable / Auto-Morphing Flow Topologies (Ending "Going in a Circle")
Instead of one fixed circular drift all track, every **8-bar section (`fs.block.i`)** and every **drop/breakdown** smoothly transitions the liquid's physics between **5 distinct flow topologies** (also selectable manually in the Debug Lab!):

1. **`Marbling Drift`** — Parallel shearing rivers moving in opposing alternating bands (like combing paint on water); chord changes flip shear axis `90°`.
2. **`Twin Vortex`** — Two counter-rotating dipole eddies driven by the bass & chord bodies, pulling pigment into dramatic figure-8 infinity loops.
3. **`Radial Upwelling`** — Buoyant convective plumes blooming outward from the active bass/melodic core and curling back around the edges like a heated lava lamp.
4. **`Cross-Tide`** — Interlocking diagonal standing currents that reverse cleanly on `F.flip` and swing on every `F.chordTurn`.
5. **`Kaleido-Fold`** *(favored on peaks, acid/psy/techno, drops, or manually via `kaleido` dial)* — Smooth, curved 2-fold or 3-fold optical mirror symmetry (using soft `abs`-smoothing `sqrt(x*x + eps)` so there is **NEVER a hard seam line!**), turning the flowing liquid into mesmerizing organic stained-glass symmetry during intense passages and unfolding cleanly back into open flow on breakdowns!

### 4.3 Dynamic Chromatic Alchemy (Color Worlds That Evolve With Harmony & Chapters)
Never stay locked to one static 5-tone tint for 5 minutes:
1. **Split-Wheel Chord Color Folding (`chordRoot`, `chordSpan`, `chordTurn`):**
   On every chord change, rotate **Primary Wash** and **Counter-Wash** in *opposite* directions on the OKLab hue wheel (scaled by `chordColor` dial and chord interval tension — minor/phrygian pushes deeper dramatic split-complements; major/mixolydian opens warm luminous analogous harmonies!). The whole color balance visibly breathes and shifts with the chord progression!
2. **Chapter / Third Mood Journey (`fs.block.chap`, `fs.thirdF`):**
   Instead of baking one mood forever, pick a **3-mood harmonic arc** from `MOODS` at track start (e.g. Act 1: *Saffron & Indigo* → Act 2: *Volcanic Plum* → Act 3: *Ember & Teal*) and smoothly cross-remap the plate's OKLab tones (`tPlate` stores OKLab directly!) in `VIEW` via an analytic OKLab basis transform — **zero rebake hitch**, yet the entire color world genuinely journeys across the track!
3. **Chapter / Major-Drop Plate Evolution:**
   On major returns (`F.dropW >= 0.75`) or chapter transitions when `PIN` is off, optionally bake an evolved Track Plate into the inactive slot (new archetype or fresh harmonic phase from the same track's DNA) and cross-dissolve seamlessly right through the return wave!
4. **Silky Oil-Slick Chromatic Solarization (`solarize`):**
   Driven by `dna.acid`, `strip.growl`, `strip.mid`, `F.flip`, and high `fs.audio.centroid`: smoothly folds high-chroma pigment boundaries through a soft sinusoidal OKLab iridescent curve (`sin(k * c.yz)`) — creating liquid-bismuth / soap-film iridescence along the marbling folds without clipping to white!

### 4.4 Clearer Instrument-to-Visual Separation (So Every Sound Is Legible)
| Audio Element | Distinct, Non-Overlapping v3 Action |
| --- | --- |
| **`bass` + `sub` + `tbass`** | Deep tectonic marbling stretch + swells heavy liquid bodies (now bold & clearly visible!) + tilts gravitational axis with `bassPitch` + leans ahead of slides. |
| **`growl` + `mid` + `acid` + `reese`** | High-frequency internal contour folding (wobble ripples along body edges) + oil-slick iridescent `solarize` sheen along rims. |
| **`kick`** | Coherent buoyant heave of all liquid bodies + bold refractive wave from active heavy body (no dark hole, no white flash). |
| **`snare` + `clap`** | Alternating-side curved Suminagashi marbling shear + rich, saturated (non-white!) dyed-ink bloom in the crisp wet bus. |
| **`hat` + `airFlux`** | **Wild & unmistakable:** Prism Cuts / Mercury Ripples / Stepped Glass / Chromatic Shards (closed = snappy tight; open = wide sweeping). |
| **`stab`** | Dramatic **raking chiaroscuro spotlight** across relief + bodies (lit crests glow rich saturated gold/coral; troughs deepen — zero white wash!) + thermal surge. |
| **`skank`** | Crisp offbeat **alternating left/right complementary rim flare** + opposing lateral eddy rock. |
| **`organ`** | Deep saturated **jewel-core inner glow** (`+45°` OKLab contrast) + upward buoyant convection inside bodies. |
| **`melodica` / `leads` / `audio.note`** | **Suminagashi stylus:** sweeps across frame at live heard pitch height, dragging swirling marbled color vortices & crisp dyed ribbons in its wake! |
| **`horn`** | Broad, warm molten-copper swelling current sweeping from flank to center, expanding and warming every body it crosses. |
| **`siren`** | Sweeping curved orbital vortex that twists nearby marbling veins into bright spirals. |
| **`sigh` / `drone` / `swell`** | Buoyant weightless uplift + deep atmospheric twilight veil (saturated translucent tint, never milky white!). |
| **a voice recording: `mic` / `micinst`** (as built, 2027-01-02) | **An iris in one place.** A round lens that opens as wide as the voice is loud, the painting inside it seen nearer and turned another colour, with a soft dark rim; a ring leaves it on each syllable (the loudness leaving its own slow average behind; on the eighth notes where nothing can be heard). |
| **the vocoder: `news`** (the vocoded headlines, `x_mc`; and the vocoder as an instrument, `x_vocode_inst`, which sounds on the same strip) | **A row of eight upright bars of glass across the frame**, each a rounded rod as tall and as thick as its band speaks, turned another colour, flat when it is quiet. Low to high across the frame by the analyser's bands where the page has one (`fs.audio`); in turn, in time, where it has not. |
| **the rising wash into a drop** (the score's builds, `F.buildTension`; stronger where `x_riser` or `x_pitch_riser` is up or the sigh's strip is heard) | **A tide's front** that climbs the frame from under it over the build, narrower as the drop nears; what it has covered is lifted and another colour. On the drop it breaks: it runs out over the top, wilder, in two thirds of a second. |
| **`echo` / `runaway` / `spring` / `chamber` / `cloud.freeze` / `glitchCatch`** | Echo = crisp receding marbled repeats (runaway curls into jewel vortex); Spring = standing liquid water-tray ripple; Chamber/Cloud = smooth transition from crisp marbling to atmospheric mist (Freeze crystallizes mid-motion); Glitch = crisp horizontal row-cut. |

---

## 5. Pillar 4 — The Live Debug & Tuning Lab (`LAB`)

Eli specifically asked to **emphasize adding a bunch of debug dials**. This is a first-class feature of v3 — designed so Eli can explore, isolate sounds, dial in his exact favorite aesthetic in real time, and share exact parameter snapshots back with us.

### 5.1 UX & Architecture (Zero Cost When Closed, Zero Allocations)
- **Trigger:** A **`LAB`** toggle button in `#vizBar` (beside `SHIFT`, or auto-open via `?vizlab=1`).
- **Layout:** A sleek, semi-transparent collapsible drawer anchored to the right edge on desktop (`290 px` wide, scrollable, backdrop blur) and a compact half-height swipeable/collapsible sheet at the bottom on phones — **leaving the canvas visible live while you turn every dial!**
- **Interaction:** Moving any dial updates a flat `knobs.lab` dictionary (`engine.setLab(key, val)`) immediately on the next frame (zero shader recompiles, zero allocations) and persists to `localStorage` (`sd_viz_lab_v3`).
- **Zero-drag when closed:** The mini telemetry HUD only updates while the Lab drawer is actually open.

### 5.2 Complete Debug Dial Inventory (Organized Into 5 Collapsible Sections)

#### A. Quick Actions Bar (Pinned at Top of Lab Drawer)
- **`A/B`** toggle: Instantly flip between Eli's current tweaked Lab values and v3 stock defaults!
- **`Copy JSON`**: Copies all modified (or full) Lab dial values as clean compact JSON to clipboard so Eli can paste his exact sweet-spot recipe into chat.
- **`Reset`**: Resets all Lab dials (and solo/mutes) to v3 defaults.
- **`Re-Bake`**: Immediately paints a fresh plate variation for the current track.
- **`Next Flow`**: Steps to the next Flow Topology (`Marbling Drift → Twin Vortex → Radial Upwelling → Cross-Tide → Kaleido-Fold`).

#### B. Optics, Clarity & Fog Controls *(Direct cure for the white bloom!)*
| Dial Key | Label | Range | v3 Default | What It Controls |
| --- | --- | --- | --- | --- |
| `bloomAmt` | Bloom Amount | `0.0 – 1.5` | `0.22` | `post.js` glow strength (0 = completely off) |
| `bloomKnee` | Bloom Knee | `0.1 – 2.0` | `0.85` | Brightness threshold before bloom triggers |
| `wetMix` | Wet Return | `0.0 – 1.5` | `0.75` | Wet marbling canvas visibility |
| `wetDiff` | Wet Blur | `0.0 – 0.5` | `0.015` | Wet bus diffusion (0 = razor-crisp marbling) |
| `wetDecay` | Wet Trail Life | `0.2 – 3.5` | `1.1` | Persistence multiplier for wet ink trails |
| `wetBlend` | Wet Blend | `dye / screen / add` | `dye` | Chromatic dye vs screen vs legacy additive |
| `contrast` | Contrast | `0.6 – 1.8` | `1.15` | Midtone punch & velvet shadow depth |
| `chroma` | Saturation | `0.5 – 2.0` | `1.25` | Global OKLab chroma richness |
| `plateSharp` | Crispness | `0.0 – 1.0` | `1.0` | Plate mip sharpness (`1` = `uLod 0`) |
| `grain` | Mineral Grain | `0.0 – 2.0` | `1.0` | Tactile pigment sediment grain |

#### C. Wild Hats Lab
| Dial Key | Label | Range | v3 Default | What It Controls |
| --- | --- | --- | --- | --- |
| `hatMode` | Hat Style | `prism / mercury / glass / shards / combo / off` | `combo` | Active wild hat optical engine |
| `hatGain` | Hat Punch | `0.0 – 2.5` | `1.25` | Overall hat visual prominence |
| `hatWarp` | Hat Refraction | `0.0 – 2.5` | `1.2` | Lens shear / shockwave displacement |
| `hatChroma` | Hat Prism Split | `0.0 – 2.5` | `1.3` | RGB/OKLab dispersion & hue-inversion punch |
| `hatSpread` | Hat Scale | `0.4 – 2.0` | `1.0` | Width/reach of prism cuts & ripples |
| `hatShiver` | Surface Step | `0.0 – 2.5` | `0.75` | Stepped high-freq surface refraction |
| `hatOpen` | Open Hat Drama | `0.5 – 2.5` | `1.5` | Extra sweep & size on open hats |

#### D. Liquid Motion, Marbling & Topology
| Dial Key | Label | Range | v3 Default | What It Controls |
| --- | --- | --- | --- | --- |
| `flowTopo` | Flow Topology | `auto / drift / vortex / radial / cross / kaleido` | `auto` | Force or section-auto fluid choreography |
| `idleFlow` | Idle Drift | `0.0 – 2.0` | `0.45` | Baseline liquid motion when quiet |
| `melFlow` | Melody Speed | `0.0 – 3.0` | `1.5` | How strongly melodies/visitors speed up flow |
| `curlAmt` | Marbling Curl | `0.0 – 2.5` | `1.15` | 2-octave Suminagashi domain-warp twisting |
| `bodyVis` | Body Contrast | `0.0 – 2.5` | `1.2` | Visibility & color richness of the 6 oil bodies |
| `bodyLens` | Body Lens | `0.0 – 2.5` | `1.2` | Optical refraction depth of the bodies |
| `shoveAmt` | Hit Shoves | `0.0 – 2.5` | `1.2` | Physical impulse from drums/chords |
| `kaleido` | Kaleido Fold | `0.0 – 1.0` | `0.0` | Smooth curved symmetry fold (`auto` boosts on peaks) |
| `sectionJump` | Section Morph | `0.0 – 2.0` | `1.0` | How strongly 8-bar sections pan/zoom/re-choreograph |

#### E. Sound-Channel Gains + Solo (`S`) / Mute (`M`) Diagnostic Matrix
Every major audio driver gets a **`0.0 – 2.5` gain slider** + **`S` (Solo)** + **`M` (Mute)** toggle right inside the Lab! Soloing `stab`, `organ`, `hat`, `bass`, or `visitors` lets Eli see **in 1 second** exactly what each sound is doing to the screen:
- `chBass` (Bass + Sub)
- `chKick` (Kick)
- `chSnare` (Snare + Clap)
- `chHat` (Hats + Air)
- `chStab` (Chord Stab)
- `chSkank` (Chord Skank)
- `chOrgan` (Organ)
- `chVis` (Melodic Visitors & Leads)
- `chEcho` (Echo + Runaway)
- `chFx` (Spring + Chorus + Ring + Tunnel + Sweep)
- `pitchAmt` (Pitch → Position & Hue)
- `chordColor` (Split-Wheel Chord Color & Chapter Mood Drift)
- `solarize` (Acid / Growl Oil-Slick Iridescence)
- `fftDrive` (60 Hz Live Analyser Reactivity)

#### F. Live Signal Telemetry Mini-HUD (Inside Lab Drawer)
A tiny, ultra-clean live readout block at the top/bottom of the Lab drawer updating at ~12 Hz *only while open*:
- **Audio Bands:** `SUB`, `LOW`, `MID`, `PRES`, `AIR`, `CENT`, `NOTE` (e.g. `D4 82%`)
- **Active Channels:** `BASS`, `KICK`, `SNARE`, `HAT`, `STAB`, `SKANK`, `ORG`, `MEL`, `HORN`, `SIREN`, `SIGH`, `GROWL`
- **Desk State:** Current `School`, `Mood (Act)`, `Section #`, `Flow Topology`, `Hat Mode`, `GPU ms / Scale %`.

---

## 6. 60 FPS GPU Budget & File Touchpoints

### 6.1 Performance Budget (Keeping the 60 FPS Invariant)
Baseline Pass 3 on RTX 2070 (2231×1255): `VIEW` = `1.65–1.9 ms`, `ADVECT` = `0.20 ms`.

| Feature in v3 | GPU Cost Impact | How It Stays Fast |
| --- | --- | --- |
| High-knee `post.js` bloom (`uBloomKnee`) | **0.00 ms** (same pass, cleaner threshold!) | Reuses existing `DOWN` uniform `uKnee`. |
| Chromatic `Dye` wet compositing | **+0.02 ms** | Simple vector arithmetic in `VIEW` replacing `col += wet`. |
| 2-octave recursive curl marbling + `Kaleido-Fold` | **+0.12 ms** | Pure ALU trig (`sin/cos`) on 2D coords, zero extra textures. |
| Wild Hats (`Prism Cuts` / `Mercury` / `Stepped Glass`) | **+0.15 ms** (when hats active; `Prism` does 2 tiny nearby plate taps only inside the narrow prism band via branchless weight or single-loop guard!) | Keep `uDrop` loop `<= 8`, zero heavy pow/atan, skip extra chromatic taps when `prismMask < 0.01`! |
| Dynamic OKLab mood-arc & split-wheel chord color | **+0.02 ms** | Pure 3×3 / 2D rotation math on `c` in `VIEW`; zero rebakes! |
| Debug Lab Drawer (`LAB`) | **0.00 ms GPU** (`0.00 ms CPU` when closed) | Flat uniform values; DOM HUD only ticks while drawer is open. |
| **Target Total World Pass (RTX 2070)** | **~1.9 – 2.2 ms** | Still faster than Flow (`2.3–6.0 ms`), protected by `engine.js`'s dynamic resolution governor & `LOW` tier! |

### 6.2 File Touchpoints

| File | Scope of Change |
| --- | --- |
| `panel/static/viz/post.js` | Expose `uBloomKnee` (default `0.2`, configurable via `post.setBloomKnee(v)` so existing worlds are 100% unchanged and Optical Desk uses `0.85` / Lab dial). |
| `panel/static/viz/engine.js` | Add `knobs.lab` + `setLab(k, v)` / `resetLab()` / `getLab()` + pass per-world `bloomAmt`/`bloomKnee` overrides from `world.optics()` (if defined) into `post.js` cleanly. |
| `panel/static/viz/viz.js` | Add the collapsible **`LAB`** Debug & Tuning Drawer (all 5 groups, Solo/Mute channel matrix, `A/B`, `Copy JSON`, `Reset`, `Re-Bake`, `Next Flow`, live 12 Hz Signal HUD, `localStorage` persistence). Re-center Optical Desk default `soft` / `Sparks` cleanly. |
| `panel/static/viz/worlds/12_optical_desk.js` | Implement Optical Desk v3: crisp Ebru wet bus + Dye compositing, saturated chiaroscuro chords, 4 wild hat modes (`Prism Cuts`, `Mercury Ripples`, `Stepped Glass`, `Chromatic Shards`, `Combo`), 2-octave curl marbling + Suminagashi lead stylus, 5 auto-morphing flow topologies (incl. smooth `Kaleido-Fold`), 3-mood chapter color journey + split-wheel chord color folding + acid/growl `solarize`, full `knobs.lab` + Solo/Mute matrix integration + `world.telemetry()` snapshot for the Lab HUD. |
| `panel/static/viz/dev.html` | Support `?lab=1` and URL overrides for `hatMode`, `flowTopo`, `wetBlend` for rapid visual verification. |
| `web/test/viz-time.mjs` & `web/test/viz-harness.mjs` | Verify zero shader errors across all 5 `hatMode`s, all 5 `flowTopo`s, all 3 `wetBlend`s, Lab solo/mute & `A/B` reset, GPU pass timing `<= 2.2 ms`, and `< 1%` late frames. |

---

## 7. Phased Build & Verification Order

1. **Phase A — Kill the White Wash + Crisp Materiality (`post.js`, `engine.js`, `12_optical_desk.js`):**
   Wire `bloomKnee` (`0.85`) and `bloomAmt` (`0.22`) override; switch wet bus to low-diffusion (`0.015`) crisp marbling + OKLab `Dye` compositing; convert `stab` & `organ` to high-contrast saturated chiaroscuro & jewel-core glow; default `Sparks = off` and crisp `plateSharp = 1.0`.
2. **Phase B — Wild Hats Engine (`12_optical_desk.js`):**
   Implement `Prism Cuts`, `Mercury Ripples`, `Stepped Glass`, bold `Chromatic Shards`, and `Combo` mode (default `combo`), with unmistakable closed-vs-open hat contrast and zero white bleaching.
3. **Phase C — Chromatic Alchemy, Curl Marbling & 5 Flow Topologies (`12_optical_desk.js`):**
   Add 2-octave recursive curl marbling, higher-contrast visible bodies + Suminagashi lead stylus wake, 5 section-morphing flow topologies (including smooth-seam `Kaleido-Fold`), 3-mood chapter color arc, split-wheel chord color folding, and acid/growl oil-slick `solarize`.
4. **Phase D — Live Debug & Tuning Lab (`viz.js`, `engine.js`, `12_optical_desk.js`):**
   Build the full collapsible `LAB` drawer with all 30+ tuning dials, per-channel Solo/Mute toggles, `A/B`, `Copy JSON`, `Reset`, `Re-Bake`, `Next Flow`, and the 12 Hz live Signal Telemetry HUD.
5. **Phase E — Test, Benchmark & Ship:**
   - Run `node web/test/viz-time.mjs`, `ONLY=desk node web/test/viz-harness.mjs`, and `node web/test/viz.mjs`.
   - Benchmark GPU pass timing (`GPU=1 PERF=...`, verify `< 2.2 ms` and `< 1%` late frames).
   - Rebuild served bundle (`SPACEDUB_NO_OFFLINE=1 web/build-web.sh`) so Eli can jump straight in, play with the `LAB` dials, and paste back his favorite tuning JSON!

---

## 8. After v3: the next steps, built (2027-01-02)

[`VISUALIZER_NEXT_STEPS.md`](VISUALIZER_NEXT_STEPS.md) is the brief. What stands, by file:

**The plate** (`worlds/12_optical_desk.js`, `BAKE`). Eight schools: the four of waves, and four
that are each another medium, which take the place of most of the waves (`own`, `a1`..`a4`):
**oil on glass** (a soft partition of the plate into pools of many sizes, pigment in the
membranes between), **mineral agate** (bands round the hills of a slow land), **cymatic pools**
(rings from three places in the ratios of the track's chord), **combed ebru** (stripes combed
one way and the other, then across, then pinned). Every count in a school is a whole number of
turns round the plate: a half turn is a seam. The eddy's corners and the middles of its edges
are calm washes, so a section may cross its plate. The music leans the school a little, the
preset's family more, the seed decides; the Lab's **Painting school** holds one.

**Between two plates** there is no fade. Painted over again, the new plate wells up through
the old one's deep ground; a new track's sweeps in along the first river's way (`uMixD`), with
the pigment gathered along the front.

**The director** (`director.js`) reads the mix between tracks (`mixOut`, `mixIn`, `tease`,
`teaseVoice`), eight bands (`audio.b8`: the analyser's, or the panel's meters'), the swing and
the skeleton, the high-pass as it stands (`fx.sweepNow`), and of the desk the pump, the three
phasers, the cloud's pitch, the recordings played backwards, the break, a beatless line.

**What the Desk answers** (the Lab's **New reactions**; 0 is as it was):

| The music | The picture |
| --- | --- |
| a breakdown, open | drawn back a little, the wet a mist |
| a breakdown, filtered | deeper and richer, the bodies and the wet floating up |
| a breakdown, stripped | the dry plate down to velvet, sharp, and the wet standing out |
| half-time | the bodies lower, wider and larger, the ring slower and deeper (it was fainter) |
| a fakeout | the tide flashes to the top, snaps down and stands low and narrow; the ring stands tight to the frame with no kick; the true return breaks it |
| a ghost throw | the dry plate to a third, the wet crisp and strong |
| a recede | drawn back, misted, the edges of the frame deeper |
| the tape brake | the wet pulled down as the tape slows, sprung back on the snap, the bodies with it |
| the intro | begun near and calm with no bodies to speak of, opened over its bars |
| a way out into the next track | no wash; the trails longer; in the tease a ribbon of ink from the far side of the wheel, and the whole wet lets go of the plate's hue |
| a way in | no dip to the dark |
| a hand on the sweep | the liquid lifts, as for the script's sweep |
| the pump | the bodies duck on the kick |
| recordings backwards | the currents run the other way |
| a pitched cloud | the wet rises, or sinks |
| a chopped break | each accented hit a slit: a short bent cut of glass |
| the hand drums | a cluster of three dimples by the second heavy body, and their ink there |
| swing | the hats' figure lopes; a shove comes back slower |
| the skeleton | a one drop's snare sinks the bodies and they live lower; rockers rock them sideways; steppers step them up |
| the tune, heard | each new note takes the stylus on, right for up and left for down, further for a leap |
| the vocoder | its eight bars are the sound's own eight bands |

**Families** (`presets.js`, `FAMILIES`, `TWISTS`; the Lab's **Genre character**). Eleven, by
genre and for a few presets by name; a beatless line is ambient. Each multiplies some of the
Lab's dials under the hand (the ring 1 for roots, 0.75 for deep and techno, 0.6 for house, 0.55
for jungle, 1.15 for dubstep, 0.25 for ambient), favours two or three schools, names a hat
style for the Lab's new **Auto** choice, and has a few leans with no dial. A preset's `twist`
is laid over its family. Nothing is kept per preset and Reset is still Reset.

**Acts** (**Three-act arc**): the first is tight (less wet, more grain, smaller bodies), the
second dubby (more wet, more lens, the chords turn the colour further, more caustics), the
third deep (nearer, an oil-slick on the seams, more relief, the fold more willing at a return).

**Colour.** Twenty-four moods (`moods.js`); the three on a teal and an orange have a redder
orange, so that half way between is nearer nothing than olive. The Station's hour reaches the
colours (**Station day and night**): day lighter and a little gold, night deeper, richer, bluer.

**Currents.** Seven topologies: thermal columns (a wave whose crests stand upright: up in one
column and down in the next) and spiral shear (one wide eddy and a tight fast core at the
middle, drawn in). An eddy's place is glided as its strength is. **Fold symmetry**: the fold
may be a rosette of three or six (the angle folded by a rounded triangle wave; the middle left
as it is, so nothing is pinched).

**The bench.** **Caustics**: the divergence of the swells and of the bodies' lenses is known
exactly, and where the surface gathers, the colour is richer and a shade lighter (never white:
the lightness gives way where the picture is light already). **Rim light**: a second light
opposite the chord's, turning the far rim toward the counter wash. **Ink craft**: a deposit is
a stroke (`uDepD`: its way, how far drawn out, how bent, whether tapered), and a crisp wet is
read as threads. (Sharpening the wet in its own canvas was not done: it is fed back sixty
times a second and would ring.) **Drifting glass**: in about a third of sections one band or
one magnifier, flat whenever the bars, the iris, the tide or the fold is up. **Surface**:
liquid glass, a wet lithograph, a fluted lens.

**Hands.** A drag across the picture stirs it (the siren's twist, borrowed while the siren
is silent) and leaves ink; a tap is still a tap. The Lab's **Image** plays the Desk over a
picture from a file (`engine.setPlateImage`); it never leaves the browser.

**The Lab** has its new dials first and an **Archive** last, folded away: every dial that has
rested where it was first put.

**The vocoder's bars** have ten dials of their own (Eli, the same day: "i'd love to play with
them in the lab a bit"): strength, how many across, width, height, ends, refraction, colour
turn, rim shade, sway, and a walk across the frame. At rest they are as they were.

**Cost**, on this desktop's RTX 2070 (`GPU=1 PERF=`): see `STATE.md` for the numbers of the day.
