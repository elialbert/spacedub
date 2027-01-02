# Spacedub Visualizer — Creative Direction (Fresh Start)

> **Flow, which this document set out, was built and then removed on 2027-01-02 with every other world but the Optical Desk (`VISUALIZER_SPEC.md`, section 15). Its moods are the Desk's (`panel/static/viz/moods.js`). Kept as the record.**

> *"i want to be able to load a viz and see an-ever changing field of color, pleasing to the eye, interacting with the music. whether that takes the form of a world with moving elements, or something else entirely, is not as important - probably it should be both, shifting around."*

This document sets out a brand-new creative direction for the spacedub visualizer, starting from what actually happened across the `visualizer` branch (`7a0e5e8` through `a368ea4`, `VISUALIZER_SPEC.md`, `CRITIQUE.md`, and `CRITIQUE_2.md`). It covers the **creative side only** — what you see, how it feels, how color and form behave, and how the music plays it — leaving technical architecture and framerate work separate.

---

## 1. The Thesis: A Living Field of Color That Dreams Up Forms

Stop designing the visualizer as **ten miniature 3D architectural sets** viewed in a dark room.

Start designing it as **a living, ever-changing field of color that continuously dreams up organic forms, horizons, and moving elements — and dissolves them back into pure color.**

Spacedub itself is not a jukebox of static tracks; it is a continuously operating dub machine where layers enter, mutate, echo into wash, and vanish on timescales from beats to hours. Its visualizer should feel the same way:

- **Color is the protagonist, not accent lighting on dark geometry.** You open `VIZ` and immediately enter a deep, saturated, eye-pleasing field of shifting hues — rich, warm, luminous, comfortable in a dark room, never dead black and never harsh neon glare.
- **Both pure field and moving world, continuously shifting.** Sometimes the screen is pure liquid color, mist, and slow-folding light (Rothko / Turrell / overhead liquid-light projections). As the groove deepens or a drop lands, curved forms, parallax horizons, floating elements, and gravitational lenses coalesce out of the color. On breakdowns and washes, they melt back into luminous atmosphere — and emerge next time as something different.
- **Played by the music, not twitching to it.** Spacedub already knows the entire track ahead of time (builds, breaths, fakeouts, drops, key changes, visitors, echo throws, brakes, freezes). Every musical voice has an expressive personality inside the color field, punctuated by occasional crisp, graphic desk interruptions (like the horizontal row-cut you already liked).
- **Tactile and painterly by nature, never blocky polygons patched over with blur.** Zero boxy buildings, zero hard floor seams, zero wireframe cages, zero blurry gray mush. Soft silhouettes with rich internal detail and genuine analog materiality.

---

## 2. Postmortem: How the Creative Side Became a Mess

Reading the full commit trail and both critiques makes the root problem unmistakable. Every technical headache was downstream of a creative premise that fought against what your eyes actually wanted.

### What Your Feedback Actually Said

Putting every note from the branch side by side reveals a remarkably consistent taste:

| What you rejected | What you loved |
| --- | --- |
| *"aliasing and shapes a little rough/simplistic"* (Zion v1) | *"gravity well very cool"* — curved, optical, non-architectural depth |
| *"still blocky"* / *"still a little blocky"* (Zion v2–v3) | *"a way to add overlay effects on top and cycle thru them, like a watercolor filter"* → *"some of the effects are great"* |
| *"avoid angles. avoid really thin lines for all of them"* | *"give it more wash, more moving color, more fuzz, less hard lines"* |
| *"still seeing hard lines here and there; they really don't work well"* | The glitch catch's horizontal row-cut: *"this actually looked great"* |
| *"the bottom of the columns have ugly hard lines under every setting"* | Ever-changing fields of color, pleasing to the eye, shifting between world and abstraction |
| *"not too soft"* (when blur/painted canvas erased all texture) | |
| *"burning too much cpu/gpu. on the other hand it's not even looking all that good."* | |

### The Four Creative Traps We Fell Into

1. **The Procedural 3D Architecture Trap.**
   `VISUALIZER_SPEC.md` framed the visualizer around 10 literal 3D rooms: brutalist concrete skyscrapers (`Zion Orbital`), a giant spinning vinyl dub-plate with tape reels and brass springs (`Tape Cathedral`), a glass pavilion (`Chromatic Pavilion`), a spiky metal ball in a laser bunker (`Ferrofluid Monolith`), a wireframe city, giant folded-horn speakers.
   Procedural 3D architecture built in shader code without a 3D artist almost always reads as blocky programmer art — straight edges, awkward intersections where columns meet floors, rigid primitives. The branch spent commit after commit trying to sand down corners, hide column feet in mist, and run a global edge-blurring filter over every pixel just to conceal the fact that the underlying subjects were hard-edged 3D buildings.

2. **The Dark-Room Two-Color Prison.**
   `presets.js` locked every one of the 67 presets into a nearly black void (`#020408`–`#0b0705`) plus just two fixed colors (`primary` and `accent`) with a tiny ±28° key-change tint. That isn't a *field of color* — it's a black room with two LEDs. Stay on one preset for 20 minutes and the color never truly goes anywhere.

3. **The Static Diorama Lock-In.**
   One preset meant one fixed world and one fixed gimmick forever. Even when the branch pivoted away from buildings toward `Gravity Well`, it immediately locked onto **one single dark diorama** (`08c_gravity_tide`: a black aperture hanging over dark iron filings) and spent two full critique cycles polishing ray-intersection ledges on a single crest. Even if `08c` runs at a flawless 120 fps tomorrow, staring at the same dark hole over a purple tide for half an hour is still static and narrow.

4. **Engineering-First Evaluation ("Prove It in Grayscale").**
   `CRITIQUE.md` made a smart point about rhythmic legibility (*"make a silent grayscale loop first"*), and `08c` leaned all the way into it. That mindset treats visuals as a diagnostic readout of five drum lanes rather than an artwork. Legible musicality matters — **but color, beauty, mood, and visual surprise are the whole reason you open a visualizer.**

---

## 3. The New Creative Direction: Four Pillars

### Pillar 1: Color Is the Protagonist

In this direction, color is not a tint applied to dark geometry. **The entire frame is a luminous, layered chromatic field.**

#### Five-Tone Painterly Palettes (Not `(bg, primary, accent)`)
Every active color mood is built like a painting or a piece of cinema color grading, with five coordinated roles:

1. **Deep Ground** — Never dead `#000000`. Rich dark-room anchor tones: midnight indigo, smoked plum, deep forest ink, warm espresso-umber, abyssal petrol. Comfortable in a dark room while still feeling unmistakably *colored*.
2. **Primary Wash** — Broad atmospheric body color covering large regions of the frame (warm ochre, deep cerulean, dusty terracotta, jade moss, twilight violet).
3. **Counter-Wash** — A harmonizing second field color that folds, drifts, and interleaves with the primary wash, creating lush intermediate transitions across the whole screen.
4. **Luminous Heart** — High-energy radiant tone reserved for crests, focal light, and fresh musical attacks (molten honey, coral peach, pale seafoam, ice apricot, electric gold).
5. **Chromatic Shadow** — A contrasting dark tint for troughs, negative space, and occluded channels — warm shadows inside cool fields, cool shadows inside warm fields — so depth stays lush and never goes muddy gray.

#### Perceptual Color Hygiene (Always Pleasing, Never Mud or Winamp)
- **No muddy midpoints:** Blending between distant hues (e.g., cobalt blue into warm amber) must route through perceptual color harmony (OKLCH-style hue arcs — passing through luminous rose, plum, or gold) rather than linear RGB gray-brown soup.
- **No neon-rainbow soup:** At any given moment, the palette stays curated and cohesive (analogous, split-complementary, or twilight-triad). Richness comes from **layered translucency and tonal depth**, not throwing all six rainbow colors at maximum saturation onto the screen at once.
- **Dark-room luminance discipline, upgraded:** Instead of "90% black screen with dim streaks," keep *mean visual weight* warm and calm (never blinding `#FFFFFF` glare), while letting rich, medium-deep luminous color fill 70–85% of the canvas. Think Mark Rothko lit softly in a dim gallery, or James Turrell's Skyspaces at dusk.

#### Three Timescales of Chromatic Change
The field never freezes in one palette:
- **Beat / Bar (local temperature play):** A fresh snare or chord briefly warms or cools a local region; a bass note deepens the ground hue beneath it; echo repeats cool in color as they recede.
- **Phrase / Key Change / Version (16–32 bars):** The balance between Primary Wash and Counter-Wash slowly turns, and the palette glides toward a neighboring harmony. On an actual `keys` modulation in the score, the color temperature begins shifting 2 bars early and settles on the downbeat.
- **Track / Airlock / Station / Hour (long arc):** Every new riddim draws a fresh palette from a curated library of **16–20 distinct Chromatic Moods** (e.g., *Saffron & Indigo*, *Velvet Dusk*, *Biolume Reef*, *Copper Lagoon*, *Rose & Obsidian*, *Polar Aurora*, *Moss & Honey*, *Volcanic Plum*, *Glacial Apricot*, *Smoked Emerald*). Even on the exact same preset, successive tracks breathe new color worlds.

---

### Pillar 2: The Field ↔ World Continuum ("Both, Shifting Around")

Instead of choosing between "abstract color screensaver" and "3D world with moving elements," the visualizer treats them as **two ends of one continuous spectrum** and moves freely between them:

```
  PURE COLOR FIELD  ◄──────────►  OPTICAL PHENOMENON  ◄──────────►  DREAM WORLD
  (Layered washes,                (Lensed curves,                   (Soft horizons,
   drifting pigment,               blooming ink,                     drifting canopies,
   Rothko / Turrell                aurora ribbons,                   floating lanterns,
   atmospheres)                    rippled glass)                    mirrored plains)
```

- **No walled-off 3D silos.** Every visual mode is built from the same organic, curve-first, edge-free vocabulary: soft gradients, flowing fields, translucent veils, refractive curves, luminous particles/flecks, and atmospheric depth.
- **Form emerges from color and returns to color.** A track doesn't sit in one static scene from start to finish:
  - During an **intro or quiet stretch**, you may see pure billowing fields of shifting color with fine drifting grain.
  - As the **groove locks in**, moving elements and depth crystallize directly out of that color — a reflective horizon rises, glowing ribbons begin weaving in parallax, or a gravitational lens pulls the color field into swirling currents.
  - During a **breakdown**, structural elements soften, thin out, and open into expansive translucent atmosphere.
  - On a **build → drop**, tension gathers color and form inward, holds for the breath, and unleashes a newly framed composition or a fresh surge of kinetic moving elements.
  - During a **wash → airlock**, forms sublimate back into pure lingering color, which shifts hue and seamlessly births a *different* visual motif for the next track — **no abrupt cuts to black.**
- **Composition never stays parked in the middle.** Across phrases (every 16–32 bars), focal balance, horizon height, scale, flow direction, and symmetry slowly drift (off-center left → enveloping diagonal → sweeping low horizon → centered bloom). Look away for two minutes and look back: the screen feels recognizably connected to the music, yet genuinely transformed.

---

### Pillar 3: Musicality as Expression, Not Twitching

Spacedub's predictive score (`viz_score` + `VizDirector`) is already built and is a rare superpower. Keep it — and use it for **poetic, musical choreography** instead of mechanical meter-bouncing or full-screen camera pumping.

#### How Each Musical Element Plays the Visuals
- **Sub-Bass (Weight & Tide):** The slow physical mass of the picture. Deepens troughs, tilts broad color swells, bends curved horizons, and leans smoothly *ahead* of bass slides so the field anticipates pitch movement.
- **Kick (Buoyant Pulse, Never Screen-Zoom):** Sends a clean tactile wave or pocket of displaced color outward through whatever forms are present — parting pigment, heaving buoyant elements, or illuminating a traveling crest. No cheap whole-screen brightness/zoom throb.
- **Snare & Clap (Expressive Brushstroke):** Parts a curving swath in the field or drops a vivid bloom of luminous accent color that expands and heals slowly back into the wash.
- **Hi-Hats & Fine Percussion (Surface Shimmer):** Delicate glints, caustic sparkles, or tiny bokeh catch-lights dancing *only* along existing edges and crests — adding high-frequency life without brightening the whole screen.
- **Chords, Skank & Organ (Weather & Light Direction):** Broad, sweeping shifts in illumination angle and translucent color washes pouring in from the edges.
- **Echo Throws & Ping-Pong (Receding Color Trails):** Visible impressions of the triggering hit that step deeper into space (and bounce left ↔ right when ping-pong is active), shrinking and cooling in hue with every repeat.
- **Visitors (`melodica`, `horn`, `perc`, `siren`, `sigh`, `drone`, `voice`, `mic`, `news`):** Each visitor enters the frame from off-screen as an unmistakable **guest presence** with its own hue accent and motion grammar — a warm glowing silk ribbon weaving across a cool field for `melodica`, a sweeping soft light-arc for `siren`, slow concentric vocal ripples for `voice`/`mic` — lingering for its phrase and dissolving cleanly when it exits.

#### Anticipation & Decisive Desk Punctuation
Soft, flowing beauty gets sleepy if it never surprises you. Two things keep it riveting:
1. **Predictive tension and release:**
   - *Breakdown approach:* Moving elements gently thin and float outward; the color field opens into wide breathing room.
   - *Build:* Currents accelerate and draw inward; color saturates and condenses toward a focal horizon or aperture.
   - *Pre-drop breath:* Flow halts cleanly for the exact gap (`2–8` steps) while a single luminous thread or crescent holds the tension.
   - *Fakeout:* A brief teasing opening — a slit of radiant light or partial unfurling — that closes right back into suspense until the real return opens the entire canvas.
   - *Tape brake:* Motion genuinely slows into heavy, syrupy downward drag before snapping elastically back into flow.
   - *Cloud freeze:* Drifting pigment and floating forms crystallize in place like blown glass while light continues shimmering softly across them.
2. **Brief Graphic Contrast (Honoring the Glitch Row-Cut):**
   Your reaction to the horizontal row-cut on `auxcatch`/`catchcut` (*"this actually looked great"*) is a vital creative insight. Against a lush, curved, painterly field of color, **a brief, crisp, decisive graphic interruption feels electric.** Keep the row-cut on glitch catches, and treat desk shocks (`ghostThrow` brief negative-space inversion, `spaceChop` crisp rhythmic light shutters, `springStrike` brief high-frequency liquid tremor) with the same sharp, purposeful restraint — sudden, tactile, unmistakably tied to the dub desk, then gone.

---

### Pillar 4: Tactile Materiality ("Soft With Soul, Never Blurry Mush")

Every aesthetic critique you gave points to the same target: **soft boundaries paired with crisp, legible internal life.**

Think of the physical media that naturally achieve this — zero polygons, zero razor wireframes, zero out-of-focus mud:

- **Overhead Liquid-Light Projections (1960s/70s Joshua Light Show):** Immiscible pools of rich dyed oil and water swirling, dividing, and recombining. Boundaries are 100% curved and organic, yet color separation and internal filaments are razor-clear and mesmerizing.
- **Wet-on-Wet Watercolor & Alcohol Ink:** Soft outer washes paired with delicate **pigment pooling, fine granulation, and feathered edges** where one hue meets another.
- **Optical Glass & Anamorphic Bokeh:** Creamy, glowing out-of-focus orbs of pure color layered against sharp, fine caustic light threads and curved refractive distortion.
- **Atmospheric Paint & Cinema Halation:** Light bleeding gently around its warmest cores, textured by subtle paper tooth or analog film grain — never flat sterile digital gradients.

#### Reimagining the "Looks" (Surface Treatments)
You asked for cycling painterly effects and loved them. Instead of using them as a post-hoc band-aid to hide polygonal corners on 3D buildings, treat **Surface Treatments** as genuine, lightweight artistic lenses that cycle slowly on quiet phrase boundaries (or let you pin your favorite):
- **Luminous (Clean):** Pure liquid light, soft optical halation, fine internal flecks and caustics.
- **Watercolor:** Wandering wet washes, gentle pigment pooling along color boundaries, subtle cold-press paper texture.
- **Oil / Impasto:** Soft directional brushwork following the field's own flow vectors — like a living painting in motion.
- **Liquid Glass:** Viewing the color field through slowly rippling, fluted translucent glass that stretches and splits hues into soft prisms.
- **Lingering Ink:** Longer painterly trails where moving elements leave ribbons of cooling pigment suspended behind them.

---

## 4. The Visual Repertoire: Seven Morphing Movements

Rather than 10 genre-locked 3D rooms, the visualizer has a cohesive repertoire of **7 distinct Visual Movements** spanning the full continuum from pure color field to habitable moving world. Every movement is built to look gorgeous on its own *and* to dissolve effortlessly into any other movement through shared color washes.

### 1. Chromatic Tide *(Pure Color Field)*
- **What you see:** Vast, slow-folding strata and buoyant pools of 4–5 harmonizing colors — like dyed ink unfolding in warm illuminated water or an endless Rothko-meets-Turner sky. Where washes overlap, translucent intermediate hues and delicate marbled currents appear.
- **What moves:** Slow drifting boundary fronts, subtle eddies of fine luminous dust riding the currents, soft blooming pockets of warmth.
- **Musical feel:** Bass tilts and swells the deep strata; chords wash wide glazes of secondary color across the frame; snares bloom vivid contrasting pigment pools; builds gather the horizontal washes into tall luminous compression.

### 2. Orbital Lens *(Optical Phenomenon — The Evolved Gravity Well)*
- **What you see:** Keeps what made Gravity Well magnetic, freed from dark monochrome gloom. A curved gravitational aperture floats inside a rich, multi-colored luminous tide. Far currents bend dramatically over and around the lens in sweeping colorful arcs while near folds carry fine sparkling flecks across the foreground, separated by velvet chromatic shadow lanes.
- **What moves:** Orbiting foreground ribbons, glowing ember flecks streaming along curved paths, lensed light arcs sweeping around the focal dark.
- **Musical feel:** Bass slides pull the whole current laterally; kicks send unmistakable lensing ripples outward; echo throws circle the aperture in fading colored reflections; pre-drop breath draws the entire field around a single glowing crescent before the drop flings a sweeping wave open.

### 3. Caustic Canopy *(Submerged World / Field Hybrid)*
- **What you see:** Looking up through deep, jewel-toned liquid or luminous mist at an undulating canopy of sunlit/moonlit caustics. Shifting golden, aqua, coral, or violet light webs dance over soft drifting translucent forms — buoyant bell-like veils and silken light curtains suspended at layered depths.
- **What moves:** Translucent floating forms drifting in genuine multi-layer parallax, slow rising streams of creamy bokeh orbs, rippling overhead caustic filaments.
- **Musical feel:** Sublime for dub, downtempo, ambient, liquid, and breakdowns. Hats ignite sparkling intersections along the caustic web; bass gives the buoyant forms a slow, heavy heave; visitors glide across as luminous silk trails; cloud freeze suspends the whole canopy in glittering stillness.

### 4. Horizon Mirage *(Dream World)*
- **What you see:** An endlessly gliding painterly landscape with zero blocky buildings and zero hard seams. Smooth, softly contoured cloud-dunes or an obsidian-mirror water plain stretching toward a huge, breathing low sun or veiled moon. Saturated twilight color fills the entire sky and doubles in shimmering, rippling reflections below.
- **What moves:** Gliding atmospheric strata, rhythmic light-waves and acoustic pressure rings skimming across the reflective plain, drifting distant lanterns/spores.
- **Musical feel:** Kick launches glowing ripples gliding along the water; chord stabs ignite soft vertical aurora-like light reflections; glide pace scales naturally with tempo (meditative at 55 BPM, exhilarating at 170 BPM); tape brake drags the mirrored horizon into syrupy slow motion.

### 5. Fluid Bloom *(Optical Phenomenon — Liquid Light & Organic Form)*
- **What you see:** Overhead liquid-light show meets slow-breathing botanical/cellular forms. Translucent overlapping petals, droplets, and concentric lobes of rich color expand, split, merge, and breathe like layered stained glass in motion — creating luminous jewel tones wherever layers cross.
- **What moves:** Expanding and dividing color cells, orbiting focal blooms, delicate spore-trails spiraling gently outward.
- **Musical feel:** Hypnotic for house, techno, psy, dubstep wobble, and playgrounds. Wobble and acid lines organically sculpt the undulating lobe contours; snares spark crisp new blooms off-center; space-chop carves rhythmic dark breathing between overlapping petals.

### 6. Aurora Veils *(World / Field Hybrid)*
- **What you see:** Weightless, towering curtains of luminous color folding and billowing through deep atmospheric haze — like standing inside the northern lights. Multiple translucent ribbons sweep across the frame at different depths, carrying soft vertical light-grain and glowing color gradients.
- **What moves:** Sweeping curved ribbons weaving in and out of mist, fine suspended dust motes that catch fire only when a veil passes over them.
- **Musical feel:** Built for melody, reverb tails, stereo movement, and visitors. Echo throws and ping-pong physically sweep curtains left-to-right; chord progressions shift the fold height and warmth; spring strikes send a shimmering ripple racing down every veil; washes unspool the curtains into pure glowing fog.

### 7. Refractive Glass *(Abstract Kinetic Optics)*
- **What you see:** A lush, continuously evolving field of rich moving color viewed through a living sheet of curved, fluted, or softly rippled glass. Broad glowing color orbs and sweeps glide behind the glass while rhythmic refractive waves bend, stretch, and prism-split them into hypnotic, tactile light patterns.
- **What moves:** Gliding optical ridges, syncopated wave ripples, luminous bokeh spheres drifting behind the refractive surface.
- **Musical feel:** Effortlessly kinetic for house, UKG, minimal, techno, and dub techno. Four-on-the-floor or shuffled grooves pulse cleanly across the fluted ridges; glitch catches produce razor-crisp horizontal optical offsets; drops sweep the refractive distortion open into pure radiant clarity.

---

## 5. What a 15-Minute Listening Session Feels Like

To test whether this creative direction actually delivers what you asked for, picture opening `VIZ` while spacedub is playing:

1. **Minute 0 — Open `VIZ`:** No black void, no sluggish preroll, no clunky 3D corridor. Within half a second, the screen is bathed in warm smoked-indigo, burnt apricot, and soft gold — **Chromatic Tide** gently billowing in time with the groove, textured like wet pigment with fine drifting flecks catching the hi-hats.
2. **Minute 2 — The Groove Deepens:** As the riddim enters its middle third, the upper and lower washes part along a curved horizon; a soft veiled glow rises in the distance and shimmering reflections begin gliding beneath you (**Chromatic Tide** has seamlessly become **Horizon Mirage** without a single cut). Every bass slide leans the warm reflection; an echo throw sends three cooling teal impressions receding toward the horizon.
3. **Minute 4 — A Visitor & a Glitch:** A melodica visitor enters — a glowing emerald-gold silk ribbon drifts across the sky, weaving over the horizon for 8 bars before dissolving into mist. Half a minute later, a brief `auxcatch` slices four horizontal rows sideways for a heartbeat, snapping back cleanly into the soft painterly flow.
4. **Minute 6 — Breakdown, Fakeout, Drop:** Eight bars before the breakdown, the horizon dissolves upward into open **Caustic Canopy** mist; the palette cools toward deep sapphire, seafoam, and warm rose. During the build, light webs draw inward toward a bright focal point. On the pre-drop breath, motion suspends completely for two beats. On the fakeout, a brief golden slit flashes open and closes. On the real drop, the entire frame bursts outward into **Orbital Lens** — rich amethyst, copper, and pale honey curving around a sweeping dark channel, flecks streaming across the foreground in lockstep with the kick.
5. **Minute 10 — Wash & Next Track:** The riddim washes out; the lens softens into pure glowing amber and rose watercolor haze. Through the airlock, the haze cools into midnight teal, coral, and soft silver — and as the next track's drums land, overlapping luminous **Fluid Bloom** petals begin breathing and dividing across the glass.
6. **Minute 14 — You Hit `PIN`:** The combination of a deep emerald-and-copper **Aurora Veil** under the **Liquid Glass** surface hits a mood you love. You tap the screen, hit `PIN`, and let that exact look and composition dance with the rest of the track until you unpin it.

You never had to tweak a softness slider, pick a genre room, or look at a framerate counter. You just saw a living, shifting, gorgeous field of color dancing with the music.

---

## 6. Genre Affinities & Effortless Controls

### Genres as Gentle Gravity, Not a Jail
Spacedub's 67 presets and 10 genres still matter — they give the visualizer **musical intuition** without trapping you in one scene:
- **Pace & physicality** come directly from the music's tempo, density, and `dna` (`deep`, `crunch`, `acid`, `reese`, `sparse`, `beatless`).
- **Chromatic Territory & Movement Affinity** lean toward each genre's soul while still wandering freely:
  - *Roots dub & Deep dub:* Warm analog & twilight territories (ochre, emerald, smoked indigo, copper); favors *Chromatic Tide*, *Aurora Veils*, *Horizon Mirage*, *Orbital Lens*.
  - *Downtempo & Ambient:* Oceanic & dusk territories (abyssal teal, lavender, peach, biolume aqua); favors *Caustic Canopy*, *Chromatic Tide*, *Aurora Veils*.
  - *House & Garage:* Radiant midnight-glamour territories (cobalt, warm amber, rose, coral, mint); favors *Refractive Glass*, *Horizon Mirage*, *Fluid Bloom*.
  - *Techno & Playgrounds:* High-contrast sculptural color territories (mercury, crimson, acid chartreuse, electric cyan, violet); favors *Refractive Glass*, *Fluid Bloom*, *Orbital Lens*.
  - *Dubstep & Grime:* Deep luminous weight territories (indigo, violet, glacial cyan, copper, emerald); favors *Orbital Lens*, *Fluid Bloom*, *Chromatic Tide*.
  - *Jungle, DnB & Dancehall:* Kinetic warm-to-electric territories (solar gold, crimson, midnight cyan, rose, ultraviolet); favors *Horizon Mirage*, *Aurora Veils*, *Refractive Glass*.
- **The Station (Day ↔ Night):** Smoothly glides the active Chromatic Territory from brighter dusk/warm harmonies toward deeper nocturnal harmonies as `station.mix` moves from day to night.

### Clean, Art-First Chrome (Ghost Bar)
Keep the canvas 100% pure during viewing. When the auto-hiding ghost bar wakes on tap/mouse move, keep it calm and intuitive — **creative choices, not a graphics-engineer control panel**:

1. **`BOARD`** — exit visualizer.
2. **Journey selector:** `Flow` *(default: smoothly shifts across both fields and worlds)* · `Fields` *(pure color & optical phenomena)* · `Worlds` *(horizons, canopies, lenses, veils)* · or pick any of the 7 Movements directly.
3. **Palette button / selector:** `Auto` *(genre-guided drift)* · `Roam` *(unrestricted color journey)* · or a one-tap **`Shift`** button to gently glide into a new palette/composition right now if you feel like a fresh mood.
4. **Look selector:** `Auto` *(gentle cycling on quiet phrases)* · `Luminous` · `Watercolor` · `Oil` · `Liquid Glass` · `Ink`.
5. **`PIN`** — holds the current movement, palette, and composition in place.
6. **Play/Stop** & **Fullscreen**.

*(Keep diagnostic stats, quality tiers, and shader tuning dials behind `?vizstats` / `dev.html` rather than cluttering the normal viewing bar.)*

---

## 7. What Stays, What Goes, and How This Meets the Technical Side

You asked whether we might need to redo both the technical and creative sides. From a creative standpoint, the split is clean:

### Keep (Already Built & Valuable)
- **Dual-engine `viz_score` and clock sync** (`VISUALIZER_SPEC.md` §11) — this is what lets the visualizer *anticipate* the music instead of flinching after the beat.
- **`VizDirector` (`director.js`)** — event-age attacks (`fs.events`), predictive curves (`buildTension`, `preDropBreath`, `fakeHold`, `dropSecs`, `washDissolve`, `visitors`, `harmonicHue`), and desk FX signals. All of it translates directly to this new direction.
- **`viz.js` overlay shell** — the top `VIZ` button, `V` shortcut, `/?viz` deep link, wake lock, zero-cost teardown when closed.
- **Validated creative wins** — the painterly **Looks** concept, the **glitch row-cut**, and the **curved optical lensing** feel from Gravity Well.

### Retire (Creatively)
- **The 10 literal 3D architectural world designs** (`01_tape_cathedral`, `02_zion_orbital`, `04_chromatic_pavilion`, `05_ferrofluid_monolith`, `08_gravity_well`, and the unbuilt wireframe city / sound system specs).
- **The 67 static dark-void 2-color swatches** in `presets.js` (replace with the 5-tone Chromatic Moods + genre affinities).
- **The "one fixed diorama per preset" structure** (including pouring more creative energy into perfecting a single grayscale black-hole heightfield).

### A Useful Creative–Technical Bonus
Notice why the technical side has been such a fight: the worst GPU costs and visual artifacts on this branch (4× MSAA on 200 instanced towers, 56-step raymarchers, ray-intersected heightfield ledges, four-level global edge-blur hacks trying to hide polygon corners) were **all caused by trying to force hard-edged 3D architecture and 3D ray-intersection surfaces to look soft.**

A creative direction built natively out of **layered color fields, smooth analytical curves, soft luminous particles/veils, fluid/wave fields, and optical refraction** has *no hard polygon corners to hide* and *no brittle ray-intersection crests to crack*. If Fable is rebuilding or tuning the rendering pipeline, this creative direction asks for far less brute-force 3D geometry and lets the GPU budget go directly into **silky framerate, rich color math, and lush tactile surfaces.**

---

## 8. How to Start (Creative Proof Before Building All Seven)

Don't build 7 movements blind from stills again. Prove the *soul* of the new direction in **one small vertical slice** first:

1. **Build the 5-Tone Perceptual Palette Engine + 12 Curated Chromatic Moods** with smooth, mud-free drifting across bars, key changes, and tracks.
2. **Build just TWO contrasting movements first — one Pure Field (`Chromatic Tide`) and one Moving World/Phenomenon (`Horizon Mirage` or `Caustic Canopy`) — plus the seamless color-wash morph between them.**
3. **Wire the full musical vocabulary** (bass weight, kick ripple, snare bloom, hat shimmer, chord weather, echo trails, visitor guest color, build/breath/fakeout/drop arc, and the glitch row-cut) plus 2–3 native Looks (`Luminous`, `Watercolor`, `Liquid Glass`).
4. **Judge it the only way that counts: Eli watching it in motion for 10 minutes with music playing**, on laptop and phone.

### The Creative Bar (What "Good" Means)
Skip grayscale diagnostic checklists as the primary goal. Ask four simple questions while actually listening:
1. **First-second pleasure:** When you click `VIZ`, is the color field immediately gorgeous and inviting to look at?
2. **Alive with the music:** Can you feel the bass, groove, echo throws, builds, drops, and visitors playing the colors and forms — without it feeling twitchy or exhausting?
3. **Ever-changing:** Five minutes later, has the picture meaningfully transformed in color, framing, and form (field ↔ world) without ever feeling jarring?
4. **Leave-it-on test:** Just like spacedub's original audio bar (*"Would I leave it on all day?"*) — would you genuinely leave this running on a screen across the room while the music plays?

Once those two movements and the morph between them pass that test on your screens, build out the remaining five movements in the exact same language.
