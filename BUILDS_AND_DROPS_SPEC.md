# Builds, Breakdowns & Drops — Builder Specification

> **Built 2026-12-28**, all three batches, in both engines. What is in the
> machine is written up in `spec.md`, "Builds and drops: the seventh
> batch", with what was measured; `STATE.md` says what to listen for. Where
> the build departs from this document:
>
> - **Breakdowns are a pass at the end of `makeScript`** (after the
>   visitors are merged, before the wash), and what they clear is every
>   big gesture from four bars before to the end of the sixteen-bar peak,
>   not only mutes to eight bars after. Section 4.1 has it before the
>   merge and narrower.
> - **`BuildInfo` is worked out when it is asked for**, from the script's
>   breakdowns, the dials and one number for each drop (`hb`). The breath's
>   length and the sound in it are not stored in the script, so they follow
>   the dial at once and exist for dub drops and for "Build & drop now".
> - **The mix's high-pass in a build tops out at 60 × 28^dial Hz** (60 Hz
>   at 0, 1680 at full), not 420 × 4^dial: that one jumped to 420 Hz the
>   moment the dial left 0.
> - **In a breakdown the stab plays even where the plan has it sitting
>   out**, and through the eight bars after a drop asked for by hand no
>   dub drop of the script's is played.
> - **In the breath the sequencer plays nothing** but the one sound in it
>   (4.6 only cut the strips).
> - **With Breakdowns or Pitched riser up the risers into every sixteenth
>   bar are gone**, not only those into `chordsout` and `subout` returns.
> - **The spring is never struck on a breakdown's return** (the pass that
>   clears the peak takes the strike with it); on a dub drop's return it is
>   left out over 30% of Drop impact, as written.
> - **"Build & drop now" with the conductor off** plays only the notes.
> - **Zero at default** holds for every script, note and sample, except
>   that the larger pools of voices (2.5) change five presets' renders by
>   themselves: the old pool of six snares was cutting notes short.
> - The optional presets of section 6 (`dub tech`, `acid warehouse`, `dark
>   rumble`, `ukg bounce`) were left alone, as it says.

Written 2026-12-28. Design and implementation specification for adding real
multi-bar **breakdowns, builds, pre-drop breaths, and drop payoffs** to
`spacedub` (both SuperCollider and Rust/WASM), exposed as **six separate,
composable dials** plus one momentary performance button.

Centred on the House presets (`deep house`, `tech house`, `piano house`,
`club 128`), and modular enough that individual dials also work cleanly on
`dub tech`, `acid warehouse`, `dark rumble`, `darkpsy`, `ukg bounce`, or dub
presets without forcing a whole genre aesthetic.

**Core principle:** Every new dial rests at `0` (off, zero CPU overhead,
bit-exact identical to today's output). All existing parity fixtures
(`cd web && cargo test --release`), `e1.yaml`, and non-updated presets remain
unchanged.

---

## 1. Diagnosis: Why the Current House Setup Cannot Really "Drop"

The House batch (`spec.md` §6, 2026-12-27) gave `spacedub` the right voices
and groove: locked four-on-the-floor (`x_four_floor`), 120–128 BPM
(`x_house_bpm`), kick punch (`x_kick_punch`), stereo clap (`x_clap`), shuffle
(`x_shuffle`), club pocket (`x_pocket`), house bass styles 11–13 (`house roll`,
`organ house`, `deep sub`), keyboard bass layers (`x_bass_layer` /
`x_bass_kind`), diatonic/planed two-bar chord riffs (`x_house_chords`,
`x_riff_busy`, `x_piano`), chord sidechain pump (`x_pump`), congas (`x_congas`),
shaker (`x_shaker`), vocal chops (`x_vox`), and a noise riser (`x_riser`).

What is missing is **arrangement physics**. Today the conductor is still a
dub-subtraction engine:

1. **No house breakdown mute type.**
   In `engine/conductor.scd` (`makeScript`), drops are drawn from:
   `[\bassdrop, \subout, \subout, \drumsonly, \bassroom, \chordsout, \chordsout, \drumsbass]`.
   - `bassdrop` leaves the kick pounding.
   - `subout` (2× weight) leaves the kick, `growl`, and `mid` (`houseBass`) playing.
   - `chordsout` (2× weight) and `drumsbass` leave kick + bass playing.
   - `bassroom` leaves the bass playing; `drumsonly` cuts the chords.
   **Not a single gesture removes kick + bass together while keeping chords,
   piano, vocal chops, and visitors floating.** Without removing low-end
   gravity first, there is nothing to drop back into.

2. **Choppy 4-bar dub pacing instead of 16/32-bar club arcs.**
   The conductor rolls dice every 4 bars with a 4-bar minimum full stretch, and
   the house presets push `cond_density` high (`+0.30` to `+0.42`). That
   produces rare, short (2–4 bar) dub cutouts rather than patient 16–32 bar
   grooves opening into 8- or 16-bar breakdowns.

3. **No coordinated escalation (rolls, filter-open, wash, pitched lift).**
   - `x_stutter` only plays a 1-beat turnaround fill on random 4th bars
     (`bar % 4 == 3`) and always fires `\snare`, never `\clap`.
   - `x_riser` is pure band-passed white noise (`sdSweep`), sitting low
     (`sigh.fader` is `-8` to `-12 dB` in the house presets) and firing on
     every mute return—including `chordsout` and `subout` where the kick never
     stopped.
   - `sdStab` cutoff and `sdPiano` brightness only drift on slow 26–32 bar
     random waves (`dr2`); nothing closes them down in a breakdown and opens
     them toward the peak.
   - `bus_sweep` only attaches 35% of the time via `x_causal`, with no
     coordinated chamber wash swell.

4. **No pre-drop silence / breath.**
   Everything runs flush into step 0 of the return, and `echo`/`chamber` tails
   bleed straight across the downbeat. Cutting the build + wet tails for the
   final 1–4 steps (optionally spotlighting a single dry vocal chop, clap, or
   MC line) is one of the highest-impact tools in house music.

5. **No post-drop payoff (and accidental anticlimax from the 8-bar plan).**
   Returning from a mute merely restores the prior state—and because the 8-bar
   plan (`riddim[\plan]`) independently benches `\hat` or `\stab` in `off`, a
   drop can land straight into a block with the hats or chords sitting out.

*(Free bonus we already have: `x_pump` and `x_space_duck` only fire when the
kick is unmuted (`mutedAt(\kick, n).not`). The moment a breakdown mutes the
kick, chords and room tails automatically stop pumping and sustain smoothly—
then snap straight back into sidechain pumping on bar 1 of the drop!)*

---

## 2. Architectural Guardrails

Every change in this spec must obey the repo's invariants:

1. **Dual-engine parity is mandatory.** Every dial, gesture, note, and DSP
   addition is implemented identically in SuperCollider (`engine/*.scd`) and
   Rust/WASM (`web/crates/spacedub-core/src/`). Register new parameters in
   `params.rs` in the exact order `engine/desk.scd` / `conductor.scd` /
   `seq.scd` register them.
2. **Zero-at-default invariant.** With all six new dials at `0`, every existing
   dump, played-note trace, and render must be **bit-for-bit unchanged**.
   All existing parity fixtures (`cd web && cargo test --release`) pass
   untouched.
3. **Dedicated PRNG streams with fixed draw counts.**
   Never draw from an existing generator. Reserve fresh salts:
   - Conductor (`engine/conductor.scd` & `music/conductor.rs`):
     - `rDrop`: `rngMake.((sSeed * 67.0) + 4519)` — breakdown placement, length,
       flavour, breath width, drop cue choice.
     - `rBuild`: `rngMake.((sSeed * 71.0) + 4817)` — snare build pattern,
       pitched riser octave/mode, filter-open curve.
   - Sequencer (`engine/seq.scd` & `music/seq.rs`):
     - `hash` salts `277`, `281`, `283`, `293` (current highest is `271`).
   Every new conductor pass draws the exact same count of random numbers per
   candidate window regardless of dial position (unless gated strictly on a
   self-contained post-pass whose generator is never shared with anything
   else).
4. **Subwoofer protection is sacred.**
   - Never alter `config/safety.yaml`, `safety.rs`, the 35 Hz 6th-order
     subsonic HPF, the 100 Hz mono split, the −9 dBFS sub-band RMS ceiling, or
     the −1 dBFS peak limiter.
   - `sdSweep` (noise + pitched riser + impact crash) stays strictly high-passed
     at `>= 220–250 Hz`.
   - `sdSnare` and `sdClap` build rolls stay high-passed above sub range
     (`sdClap >= 400 Hz`; `sdSnare` body only shifts *upward* in pitch during
     builds).
   - The optional sub-safe drop impact boom (`x_drop_impact`) plays on the
     `kick` strip using `safeHz`, starts at or above `lowestHz`, is capped so
     a drop downbeat never drives the sub band above `-9 dBFS` RMS or peaks
     above `-1 dBFS`, and triggers the normal kick duck so kick + boom + bass
     never stack constructively.
   - Updated presets must never raise `bass_shelf_db`, `bus_makeup`,
     `bass.fader`, `glue_makeup`, or `band_trim` above `e1`'s values.
5. **CPU budget & WASM voice pools.**
   - Zero new always-on strips or heavy per-strip UGens. FX return choking
     reuses the `ride` control **already compiled** into `sdStrip` / `Strip`
     (0% extra DSP CPU).
   - Bump Rust/WASM voice pools in `web/crates/spacedub-core/src/dsp/band.rs`
     so fast 32nd-note build rolls and overlapping riser+crash hits never
     voice-steal:
     - `snare`: `6 -> 10`
     - `clap`: `3 -> 8`
     - `sweep`: `3 -> 4`
   - Keep `node web/test/smoke.mjs 30` under `12%` audio-thread load.
6. **Clean `Totally random` integration.**
   All six new saved dials start with `x_`, so `deal_dial` (`controller.rs`)
   and `dealDial` (`desk.scd`) automatically treat them as optional experiments
   (off 45% of the time). `build_now` is non-saved (`keep = false`), so it is
   excluded from presets and random deals.
7. **Restart/jump safety.**
   `build_now` manual builds clear on `\stop`, `\jump`, preset load, and
   `onReset` (matching `manual` visitor reveals and `epoch` cancellation).
   Borrowed controls (e.g., `chamber.lpf`, FX `ride`, `bus_sweep`) always
   restore cleanly through `giveBack` / `restoring` on Stop, Jump, or Auto off.

---

## 3. Control Surface: Six Separate Dials + One Button

All six dials are `0.0 .. 1.0`, default `0.0`, saved in presets. One momentary
button (`build_now`) is `0/1`, default `0`, not saved.

| # | UI Name | Param Key | Range / Def | Saved | Dials Tab Group | What it does (standalone & combined) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | **Breakdowns** | `x_breakdown` | `0..1` (`0`) | Yes | The conductor | Schedules 16-bar-aligned floor-out breakdowns (kick + bass + growl + mid out, chords/vox/visitors floating) followed by guaranteed full-band post-drop peak windows (`plan.off` cleared). |
| 2 | **Snare build** | `x_snare_build` | `0..1` (`0`) | Yes | Drums & groove | Accelerating snare/clap build roll (`1/4 → 1/8 → 1/16 → 1/32`) over the last 4 or 8 bars before a drop return, climbing in pitch, brightness, and velocity; respects `x_clap`. |
| 3 | **Filter build** | `x_build_filter` | `0..1` (`0`) | Yes | The conductor | Coordinated timbral & spatial tension ramp across a breakdown/build: chords/piano/acid start dark and open wide, `bus_sweep` HPF climbs smoothly, and chamber wash swells into the peak. |
| 4 | **Pitched riser** | `x_pitch_riser` | `0..1` (`0`) | Yes | Visitors | In-key rising synth sweep (detuned saw + sine climbing 1–2 octaves above the riddim's root on the `sigh` strip) leading into drop returns; pairs with or stands in for `x_riser`. |
| 5 | **Pre-drop breath** | `x_drop_gap` | `0..1` (`0`) | Yes | The conductor | Cuts the build, chords, and wet FX tails (`echo`/`chamber`/`spring` `ride`) for the final 1–4 steps before beat 1 of a drop, optionally firing one dry spotlight cue (vocal chop, clap, or MC fragment) in the silence. |
| 6 | **Drop impact** | `x_drop_impact` | `0..1` (`0`) | Yes | Drums & groove | Gives beat 1 of a drop physical weight: crisp downlifter/crash burst, tight sub-safe boom on `kick`, and post-drop energy lift (holding back congas during the break so they slam in on the 1, lifting peak dynamics). |
| — | **Build & drop now** | `build_now` | `0/1` (`0`) | No | The conductor & More → Dub | Momentary trigger: starts a 4-bar breakdown/build → breath → drop on the next bar line (using the active build dials; see §4.7). |

### Composability Examples
- **Deep house** (`x_breakdown` 0.55, `x_build_filter` 0.70, `x_snare_build` 0.15, `x_pitch_riser` 0.25, `x_drop_gap` 0.35, `x_drop_impact` 0.45): Long, hypnotic filter-and-wash breakdowns with almost no snare roll, a subtle 1-beat breath, and a warm re-entry.
- **Tech house** (`x_breakdown` 0.80, `x_snare_build` 0.80, `x_build_filter` 0.65, `x_pitch_riser` 0.55, `x_drop_gap` 0.85, `x_drop_impact` 0.80): Crisp 8-bar floor-out breakdowns, tight rising clap/snare builds, hard 2-beat dry-room vacuum with a solo vocal chop, and a massive bass+conga slam.
- **Piano house** (`x_breakdown` 0.75, `x_snare_build` 0.65, `x_build_filter` 0.75, `x_pitch_riser` 0.70, `x_drop_gap` 0.60, `x_drop_impact` 0.75): Exposed bright 1990 piano breakdown opening up in reverb, soaring octave riser, snare build, euphoric drop.
- **Dub tech / Dark rumble** (`x_breakdown` 0.45, `x_build_filter` 0.80, `x_snare_build` 0.0, `x_pitch_riser` 0.0, `x_drop_gap` 0.50, `x_drop_impact` 0.50): Zero EDM clichés—pure cavernous filter-open + wet-wash choke + dark sub impact.
- **Any dub preset (`e1`, `pressure`, `black ark`)** with just `x_drop_gap: 0.4` turned up by hand: Adds a crisp 1-beat reverb/echo vacuum before regular dub drop returns without changing the dub rhythm or adding breakdowns.

---

## 4. Detailed Technical Specification

### 4.1 Macro Breakdown & Peak Arc (`x_breakdown`)

#### Gesture types added to `conductor.scd` / `conductor.rs`
1. **`\breakdown`** (`type: \mute`, `name: \breakdown`, `from`, `to`, `voices`, `buildFrom`, `gapSteps`, `cueKind`, `flavor`)
   - Note: Using `type: \mute` (or a dedicated `type: \breakdown` that `mutedAt` and `desired` treat as a mute) lets existing `mutedAt`, `isBassReturn`, `x_news_drops`, `x_freeze`, and `x_drone` understand it automatically. **Recommended:** Use a dedicated `type: \breakdown` so `x_causal` doesn't accidentally slap a conflicting random `bus_sweep` or `runaway` onto it, while explicitly including `\breakdown` in `mutedAt`, `isBassReturn`, `x_news_drops`, and `x_freeze`.
   - **`voices` muted during the breakdown:**
     - Always muted: `[\kick, \bass, \growl, \mid]` (the entire low-end floor).
     - Depending on `flavor` (drawn from `rDrop`):
       - `0` (**Open chords break**, 50%): `[\kick, \bass, \growl, \mid]` — hats/shaker keep a light shimmer or drop in the second half.
       - `1` (**Full floor & hats out**, 35%): `[\kick, \bass, \growl, \mid, \hat]` — pure harmonic/vocal suspension.
       - `2` (**Floating half-break**, 15%): first half mutes `[\kick, \bass, \growl, \mid, \hat, \snare]`, second half (`buildFrom .. to`) opens `\snare` back up for the build roll.
     - Important: `\snare` must be **unmuted** during `[buildFrom, to - gapSteps)` whenever `x_snare_build > 0`, so the snare/clap build roll is always heard!
2. **`\peak`** (`type: \peak`, `name: 'drop peak'`, `from: dropStep`, `to: (dropStep + peakBars * 16).min(washStart * 16)`)
   - Lasts `16` bars (or `8` bars if the riddim is short / close to `washStart`).
   - Tells `seq.scd` / `seq.rs` via `buildInfo(bar)` that the band is in a **post-drop peak**:
     - Overrides `blk[\off]` so `\hat` and `\stab` are **never** benched by the 8-bar plan during the peak.
     - Raises effective `dyn` floor to `dyn.max(1.0)` (and `1.04` when `x_drop_impact > 0.5`).
     - Tells `x_vox` and `x_congas` to engage cleanly during the peak (see §4.6).

#### Placement & spacing algorithm (in `makeScript`, after base gestures, before `vis` merge)
Only executes when `x_breakdown > 0` (at `0`, `rDrop` is never even needed to alter `out`, or `rDrop` draws nothing that mutates `out`).

- **Grid:** Candidate anchor points are 16-bar boundaries: `b = 16, 32, 48, ...` while `(b + 16) <= washStart`.
- **Target count & spacing:**
  - At `x_breakdown` from `0.01` to `1.0`:
    - Minimum groove between breakdowns: `minGroove = (48 - (32 * x_breakdown)).round` quantized to 16-bar multiples → `48` bars (low), `32` bars (mid), `16` bars (high, i.e., `16`–`32` bars of full groove between breakdowns).
    - Per-window odds at each eligible 16-bar boundary `b`: `p = 0.25 + (0.65 * x_breakdown)`.
    - Guarantee at least one breakdown on a riddim of `>= 64` bars when `x_breakdown >= 0.4` (if none placed by `washStart - 32`, place one at `((washStart * 0.55) / 16).floor * 16`).
- **Breakdown length (`lenBars`) & build span (`buildBars`):**
  - Low `x_breakdown (< 0.35)`: `lenBars` chosen from `[4, 8]`, `buildBars = lenBars.min(4)`.
  - Mid `x_breakdown (0.35..0.75)`: `lenBars` chosen from `[8, 8, 12, 16]`, `buildBars = if (lenBars >= 12) { 8 } else { 4 }`.
  - High `x_breakdown (> 0.75)`: `lenBars` chosen from `[8, 12, 16, 16]`, `buildBars = if (lenBars >= 12) { 8 } else { 4 }`.
  - Breakdown runs from `from = (dropBar - lenBars) * 16` to `to = dropBar * 16`, where `dropBar` lands squarely on a **16-bar boundary** (e.g., bars `24–32 → drop on 32`, or bars `48–64 → drop on 64`)! Landing drops on 16-bar boundaries aligns naturally with `x_congas`, `x_vox`, `x_house_chords` shift changes, and `riddim` 8-bar plan blocks.
- **Clearing colliding dub mutes:**
  - Remove any ordinary `type: \mute` gesture (and its paired `\clearsub` / `\strike`) whose `[from, to]` overlaps `[breakdown.from - 64, breakdown.to + 128]` (i.e. 4 bars before the breakdown through 8 bars after the drop). This prevents choppy dub dropouts right before a breakdown or right after a big drop!
  - Also suppress `x_causal` from adding random `bus_sweep` or moving `runaway` onto a `\breakdown` when `x_build_filter > 0` (since `x_build_filter` owns the breakdown's filter trajectory cleanly).

---

### 4.2 Target Return Selection (Shared Contract for All Build Dials)

To ensure every individual build dial works **both** with `x_breakdown > 0`
**and** standalone when `x_breakdown == 0` (e.g. on `dub tech`, `club 128`, or
`e1`), define a single deterministic helper `dropTargets(script)` in
`conductor.scd` / `conductor.rs`:

1. **Primary targets:** All `\breakdown` gestures (always included).
2. **Secondary targets (existing floor-out dub drops):** All `\mute` gestures
   of length `>= 4` bars (`to - from >= 64`) whose `name` is in
   `[\bassdrop, \bassroom, \drumsonly]` (i.e., drops where bass or drums
   actually left — explicitly excluding `chordsout`, `subout`, `drumsbass`, and
   `clearsub` so builds never fire when the kick & bass never stopped!).
   - When `x_breakdown > 0`, secondary targets only trigger builds if they are at
     least 16 bars away from any `\breakdown`.
   - When `x_breakdown == 0` and any of `x_snare_build`, `x_build_filter`,
     `x_pitch_riser`, `x_drop_gap`, or `x_drop_impact` is `> 0`, secondary
     targets act as the drop anchors!
3. **Existing `x_riser` compatibility:**
   - When **all** six new dials are `0`, `dropInfo(bar)` returns the **exact**
     existing result (all `\mute != \clearsub` of `>= 2` bars) so parity tests
     stay 100% untouched.
   - When `x_breakdown > 0` or `x_pitch_riser > 0`, `dropInfo(bar)` scopes
     riser returns to `dropTargets` (plus manual `build_now`), eliminating
     wasted risers on `chordsout`/`subout`.

#### `buildInfo(n)` / `buildInfoBar(bar)` Contract (Conductor → Sequencer)
Passed from `conductor` to `seq` on every step (matching `dropInfo` / `revealsAt`):

```text
BuildInfo {
    in_break:   bool,   // inside a breakdown (or secondary target when x_build_filter > 0)
    in_build:   bool,   // inside [buildFrom, dropStep - gapSteps)
    in_gap:     bool,   // inside [dropStep - gapSteps, dropStep)
    in_peak:    bool,   // inside a post-drop peak window
    break_prog: f64,    // 0.0 -> 1.0 across the entire breakdown
    build_prog: f64,    // 0.0 -> 1.0 across [buildFrom, dropStep)
    build_bars: usize,  // 4 or 8 (total build length in bars)
    build_step: usize,  // 0 .. (build_bars * 16 - 1), step index into the build
    gap_steps:  usize,  // 0, 2, 4, or 8 steps of pre-drop breath
    gap_step:   usize,  // step index inside the gap (0 on first gap step)
    cue_kind:   u8,     // 0 none, 1 vox chop, 2 solo clap, 3 chord stab, 4 mc/mic
    drop_now:   bool,   // true on exact step == dropStep (bar 1, step 0 of the drop)
    riser_start: usize, // 0 none, 4 start 4-bar riser, 8 start 8-bar riser
    impact_amp: f64,    // 0..1 intensity for the drop downbeat
}
```

Both `conductor.scd` and `conductor.rs` compute `BuildInfo` purely from
`(script, manualBuilds, n)` — zero mutable step-to-step state, so seeking or
joining mid-build lands on the exact right roll rate, filter opening, and gap!

---

### 4.3 Accelerating Snare / Clap Build (`x_snare_build`)

Triggered in `playStep` when `x_snare_build > 0` (or `manualBuild` active) and
`bInfo.in_build` is true (and `!bInfo.in_gap` and `!inLock`):

#### Subdivision staircase
Let `bLen = bInfo.build_bars` (`4` or `8`), `k = bInfo.build_step` (`0 .. bLen*16 - 1`),
`barInBuild = k / 16`, `st = k % 16`, and `prog = k / (bLen * 16)`:

- **4-bar build (`bLen == 4`):**
  - **Bar 0** (quarters): fire on `st in [0, 4, 8, 12]` (1 hit).
  - **Bar 1** (eighths): fire on `st in [0, 2, 4, 6, 8, 10, 12, 14]` (1 hit).
  - **Bar 2** (sixteenths): fire on every `st` `0..15` (1 hit).
  - **Bar 3** (32nds / double-time climax):
    - If `x_snare_build < 0.45`: stay on sixteenths (gentler deep/house build).
    - If `x_snare_build >= 0.45`: first half (`st 0..7`) sixteenths, second half
      (`st 8..15`) **32nd notes** (two hits per step: `t` and `t + 0.5 * stepDur`),
      stopping cleanly whenever `bInfo.in_gap` begins!
    - Optional flavor (30% of builds from `rBuild` when `x_snare_build >= 0.7`):
      **triplet burst** on bar 3 beats 3–4 (3 hits per beat: `0, 1/3, 2/3` of
      quarter note) before the gap.

- **8-bar build (`bLen == 8`):**
  - Bars 0–1: half notes (`st in [0, 8]`) or quiet quarters (`st in [0, 4, 8, 12]`).
  - Bars 2–3: quarter notes (`[0, 4, 8, 12]`).
  - Bars 4–5: eighth notes (`even steps`).
  - Bar 6: sixteenth notes (every step).
  - Bar 7: sixteenths → 32nds (same threshold as Bar 3 above).

#### Rising pitch, tightness, velocity & clap blending
- **Velocity ramp:** `vel = (0.30 + 0.70 * prog.powf(1.35)) * (0.45 + 0.55 * x_snare_build) * trim`,
  with a subtle beat accent (`×1.12` on `st % 4 == 0`) so the groove stays
  anchored even during 16ths/32nds.
- **Decay tightening:** `decay = lerp(0.14, 0.045, prog)` — hits get crisper
  and tighter as subdivisions double so 32nds never smear into mud.
- **Pitch rise:** Add an optional `pitch` parameter (default `1.0`) to both
  `sdSnare` and `sdClap` (and Rust `Snare`/`Clap` via `np::PITCH`, slot `14` —
  unused by both voices!):
  - In `sdSnare`: multiply `rim` resonator frequencies and `body` sine sweep by
    `pitch.clip(0.5, 2.5)` and `noise` BPF center by `pitch.sqrt`.
  - In `sdClap`: multiply the two BPF centers (`1250`, `2600`) by
    `pitch.clip(0.5, 2.5)` (always staying `>= 400 Hz`).
  - Over the build: `pitch = 1.0 + (prog.squared * 0.75 * x_snare_build)` (up to
    roughly a major 6th / minor 7th lift at the top of the roll).
- **Respecting `x_clap`:**
  - When `x_clap > 0`, split the roll between `\clap` and `\snare` using the
    existing `x_clap` ratio (`snare` at `1 - 0.75 * x_clap`, `clap` at
    `x_clap`), with slight alternating pan (`±0.12 * prog`) on 16ths/32nds for
    club width.
- **Suppressing double-hits:** While `bInfo.in_build` is true and
  `x_snare_build > 0`, skip normal written `p[\snare]`, `x_ghosts` snare taps,
  and `x_stutter` turnaround rolls so the build roll owns the snare strip
  cleanly.
- **Normal `tone` climb:** `snare.tone = lerp(0.45, 0.95, prog)` so rimshots
  open into full snare crack as tension peaks.

---

### 4.4 Timbral & Spatial Tension Build (`x_build_filter`)

Operates across both the conductor (`desired`) and the sequencer (`playStep`)
whenever `x_build_filter > 0` and `bInfo.in_break` (or `bInfo.in_build`) is
true:

1. **Chord / Piano / Acid filter-open ramp (in `playStep`):**
   - Let `bf = x_build_filter` and `p = bInfo.break_prog` (`0 -> 1` across the
     breakdown/build).
   - Define a smooth curve `openCurve = (p * p * (3 - 2 * p))` (smoothstep) or
     `p.powf(1.4)` so tension accelerates toward the end:
     - **`sdStab` cutoff multiplier:** `lerp(1 - 0.68 * bf, 1 + 1.15 * bf, openCurve)`
       (at `bf = 1.0`: starts muffled at `0.32×` cutoff ≈ 400 Hz, opens bright to
       `2.15×` ≈ 2800 Hz right before the drop!).
     - **`sdPiano` brightness offset:** `bright = (baseBright - 0.45 * bf + 0.90 * bf * openCurve).clip(0, 1)`
       (muffled hammer at breakdown start → bright classic 90s house slam at
       build peak).
     - **`sdAcid` (`x_seq`) cutoff & resonance:** cutoff multiplied by
       `lerp(1 - 0.55 * bf, 1 + 1.1 * bf, openCurve)`, resonance nudged up by
       `+0.18 * bf * openCurve`.
   - On `bInfo.in_peak` (first 8–16 bars after the drop): keep a slight brightness
     lift (`cutoff × (1 + 0.2 * bf)`, `bright + 0.1 * bf`) so the post-drop
     groove feels opened up compared to pre-breakdown.

2. **Mix HPF tension sweep (`bus_sweep`, in `conductor` `desired`):**
   - Active during `bInfo.in_build` (the final 4 or 8 bars before the drop),
     releasing sharply back to `20 Hz` on `dropStep` (or at the start of
     `in_gap` if a vocal/clap cue plays in the gap so the cue stays full-bodied!).
   - Frequency trajectory:
     `topHz = (420 * (4.0 ** bf)).clip(250, 1800)` (gentler than dub sweeps so
     it thins the mix cleanly without turning brittle),
     `bus_sweep = 60 * ((topHz / 60) ** (bInfo.build_prog ** 1.35))`.
   - Respects existing `overrides` if Eli grabs the Master HPF on the Dub tab.

3. **Chamber & Echo wash swell (in `conductor` `desired`):**
   - Across `[buildFrom, dropStep - gapSteps)`:
     - Push `stab.send_chamber`, `snare.send_chamber`, and `melodica.send_chamber`
       upward along `x2 = bInfo.build_prog.squared`:
       `send = lerp(baseSend, baseSend.max(-4.0), x2 * bf)`.
     - Borrow `chamber.lpf` via `lend('chamber.lpf')` and brighten it by up to
       `+1.0` octave (`× (2 ** (0.85 * bf * x2))`, clipped to `10 kHz`) so the
       reverb shimmer rises with the build, then snap it back to `base` on the
       drop!
     - Slightly open `echo.fb` toward `0.78` (`lerp(baseFb, baseFb.max(0.78), x2 * bf * 0.7)`)
       during the build (never runaway), then drop back to resting `echo.fb` on
       the drop.

---

### 4.5 Pitched Riser (`x_pitch_riser`)

Extends the existing `sdSweep` / `Sweep` synth (on the `sigh` strip — zero new
strips, zero extra idle CPU):

#### SynthDef / Rust `Sweep` extension
Add two optional parameters to `sdSweep` (defaults `0` so existing `x_riser`
noise sweeps are bit-for-bit identical!):
- `pitchMix` (`np::TONE`, default `0.0`, range `0..1`): level of the pitched
  synth riser layer.
- `rootHz` (`np::FREQ`, default `220.0`, range `120..880`): starting frequency
  (riddim root transposed into `220–440 Hz` range).
- `octaves` (`np::SHAPE`, default `1.0`, range `0.5..2.0`): how many octaves
  the pitch climbs (1.0 or 2.0 octaves over `dur`).
- `noiseMix` (`np::OPEN`, default `1.0`, range `0..1`): allows `x_pitch_riser`
  to sound cleanly even when `x_riser` is `0`!

DSP for the pitched layer (when `pitchMix > 0.001`):
- Pitch envelope: `f = rootHz * (2 ** (octaves * prog.powf(1.25)))` (accelerating
  exponential climb into the drop).
- Rising vibrato/detune for tension: two detuned saws (`±0.6%` expanding to
  `±1.4%` with `prog`) + a clean sine an octave up, modulated by a subtle LFO
  whose rate speeds up (`2 Hz → 10 Hz` with `prog`).
- Filtered through a resonant low-pass opening from `f * 1.6` to `f * 5.0`
  (capped at `9 kHz`, `rq 0.45`) and **strictly high-passed at `240 Hz`**
  (2-stage HPF so zero sub bleed).
- Level envelope: `prog.squared` (rises smoothly into the climax, ends with a
  tight `10 ms` fade-out at `dur` so it cuts razor-clean into `x_drop_gap` or
  the drop downbeat).
- Mixed with the existing white-noise BPF sweep:
  `sig = (noiseSig * noiseMix) + (pitchSig * pitchMix * 0.55)`.

#### Triggering in `seq.scd` / `seq.rs`
- Fires when `bInfo.riser_start > 0` (`4` or `8` bars before `dropStep`),
  with duration shortened by `bInfo.gap_steps`:
  `dur = ((bInfo.riser_start * 16) - bInfo.gap_steps).max(8) * stepDur`.
  - Notice how clean that is: the riser **automatically stops at the start of the
    pre-drop breath** instead of bleeding across the silence!
- If both `x_riser > 0` and `x_pitch_riser > 0`: fire one unified `sdSweep`
  with `noiseMix = x_riser`, `pitchMix = x_pitch_riser` (or separate calls if
  `x_riser` is on its old path when all new dials are 0).
- Pitch target: `rootHz = (riddim[\root] + 36).midicps` (kept in `220..440 Hz`),
  `octaves = if (bInfo.riser_start >= 8) { 2.0 } else { 1.0 }`.

---

### 4.6 Pre-Drop Breath & Wet-Tail Choke (`x_drop_gap`)

One of the defining signatures of house and club music.

#### Breath width (`gapSteps`)
Chosen per drop from `rDrop` scaled by `x_drop_gap`:
- `x_drop_gap == 0`: `0` steps (off).
- `0.01 .. 0.35`: `2` steps (half a beat — tight subtle breath on "and" of 4).
- `0.35 .. 0.75`: `4` steps (full beat 4 — classic club bar-turn vacuum).
- `0.75 .. 1.00`: `4` or `8` steps (1 or 2 beats — dramatic big-room/tech-house
  suspension, using `8` steps on 8/16-bar breakdowns and `4` on 4-bar builds).

#### What happens during `[dropStep - gapSteps, dropStep)`
1. **Band silence (conductor `desired`):**
   - Mute all active rhythm & chord strips: `kick`, `bass`, `growl`, `mid`,
     `snare`, `hat`, `stab`, `skank`, `organ`, `perc`, `sigh` — **except** the
     strip carrying the chosen pre-drop spotlight cue (if any).
   - Snap `bus_sweep` back to `20 Hz` at the start of the gap so the spotlight
     cue sounds raw, close, and full-frequency.
2. **Wet FX tail choke (0% extra DSP CPU!):**
   - Register `echo.ride`, `spring.ride`, and `chamber.ride` as non-saved
     parameters (`-60..0 dB`, default `0`) in `desk.scd` and `params.rs`
     (matching the existing `BAND` strip `ride` parameters — `sdStrip` and Rust
     `Strip` already process `ride` on every strip!).
   - Actually, since `ride` has a `60 ms` lag while `mute` has an `8 ms` lag:
     - For `echo.ride`, `spring.ride`, `chamber.ride`: set to `-60 dB` across
       the gap (or mute `echo.mute`/`chamber.mute`/`spring.mute` with `8 ms`
       fade, and unmute `20 ms` early right before `dropStep`, just like
       `bass.mute` / `kick.mute` already do in `apply`!).
     - **Design recommendation:** Use `echo.ride`/`chamber.ride`/`spring.ride`
       with `-48 * x_drop_gap` dB (so the choke depth scales smoothly with the
       dial!) AND dip `echo.fb` to `0.15` for the last 2 steps of the gap so
       the old build echo doesn't ring back in after bar 1. Keep `echo.ride`
       lag fast (`12 ms` when dropping, or expose `ride` on FX strips and let
       the conductor start the choke 1 step early if needed). Even simpler and
       sharper: `sdStrip` `ride` already exists with `60 ms` lag—at 125 BPM, 1
       step is `120 ms`, so setting `echo.ride = -60` and `chamber.ride = -60`
       at `dropStep - gapSteps` sucks the entire reverb/echo room completely
       dry inside half a sixteenth, then opens cleanly on `dropStep`!
   - Remember: clear `echo.ride`, `spring.ride`, `chamber.ride` back to `0` on
     `\stop`, `\jump`, `cond_auto` off, and `onReset`.
3. **Pre-drop spotlight cue (`cueKind`, in `playStep` when `bInfo.in_gap`):**
   When `gapSteps >= 4` and `rDrop` rolls `< (0.25 + 0.65 * x_drop_gap)`:
   - Pick from the voices that fit the active preset:
     - **`1` — Dry vocal chop** (preferred when `x_vox > 0.1`): plays 1 or 2
       short formant chops (`sdVox`) at `gap_step == 0` (and optionally `gap_step == 2`
       if `gapSteps == 8`), centered (`pan = 0`), high presence, with `melodica`
       unmuted for the gap.
     - **`2` — Solo spotlight clap** (preferred when `x_clap > 0.3`): single dry
       clap on beat 4 (`gap_step == 0`, or on the "and" of 4 when `gapSteps == 2`),
       `snare` strip unmuted for that hit only.
     - **`3` — Single chord stab / piano hit** (preferred when `x_piano > 0.3` or
       `x_house_chords > 0.3`): one crisp, open-filter tonic chord stab on
       `gap_step == 0`, `stab` strip unmuted.
     - **`4` — MC / recording phrase** (only when `x_mc > 0.3` or
       `x_mic_more > 0.3` AND `clipCount > 0`): triggers one short vocoder or
       recorded-voice chop into the gap!
   - When `gapSteps == 2` (or roll misses): **pure dead silence** for 1–2 beats
     before bar 1 slams in (often the most powerful choice of all).

---

### 4.7 Drop Impact & Post-Drop Lift (`x_drop_impact`)

Fires on `bInfo.drop_now` (step 0 of bar 1 of the drop) and shapes the
following `bInfo.in_peak` window (8–16 bars):

1. **Impact Crash / Downlifter (`sigh` strip):**
   - Plays a crisp downlifter on `sdSweep` (`fall = 1`, `dur = 16 * stepDur` or
     `24 * stepDur`, `lo = 500`, `hi = 11000`, `amp = (0.55 + 0.45 * x_drop_impact) * trim`).
   - Add a short metallic crash splash at the front of `sdSweep` when `fall > 0.5`
     and `impact > 0` (`np::ACCENT` / `impact` arg, default `0` so existing
     `x_riser` downlifters are untouched): high-passed (`> 4.5 kHz`) stereo
     noise burst with `0.35 s` exponential decay mixed into the front of the
     fall. Gives a real cymbal crash attack on beat 1.

2. **Sub-safe Impact Boom (`kick` strip):**
   - On `bInfo.drop_now`, when `x_drop_impact > 0.15`, enhance the downbeat
     `sdKick` note (rather than stacking a second bass synth on top of the kick,
     which could exceed headroom!):
     - Increase `decay` slightly (`× (1 + 0.45 * x_drop_impact)`) and `sweep`
       depth (`× (1 + 0.25 * x_drop_impact)`), landing strictly on `f >= lowestHz * 1.08`.
     - Because it's the *same* `sdKick` synth (just a bigger downbeat hit on
       bar 1), peak level stays bounded by `sdKick`'s `.tanh * 0.5`, sub energy
       stays above `35 Hz`, and `ctx[\duck]` automatically carves space out of
       the bass, chords, and reverb!
   - Optionally add a tiny mid-band impact thump (`180 → 65 Hz`, `90 ms` sine,
     `HPF 60 Hz`) inside `sdKick` scaled by `impact` (`0..1`), giving chest-hit
     punch on both the home theater sub and phone speakers.

3. **Arrangement contrast (Before vs. After the drop):**
   - **During a breakdown (`bInfo.in_break`):** when `x_drop_impact > 0.25`,
     hold back `x_congas` and the 16th-note top-loop of `x_drive_hat` (leaving
     only sparse offbeat open hats or silence), so the breakdown feels wide and
     uncluttered.
   - **During the post-drop peak (`bInfo.in_peak`):**
     - `x_congas` and `x_drive_hat` re-enter immediately at full energy on
       bar 1.
     - `x_vox` probability lifts by `+0.20 * x_drop_impact` during the peak so
       the vocal hook rides the drop.
     - `bassRet` is already armed (via `bassQuiet >= 8`), so the first bass note
       and `houseBass` layer hit at `4 ms` crisp attack and full `dyn.max(1)`.
     - Suppress the dub spring `\strike` on `\breakdown` returns when
       `x_drop_impact > 0.3` (a spring crash on a house drop sounds muddy next
       to a clean cymbal/impact hit).

---

### 4.8 Manual Performance Trigger (`build_now`)

- Parameter: `build_now`, `0..1`, default `0`, `save = false`.
- Behaviour when triggered (`x > 0.5` while `running`):
  - Schedules a manual `\breakdown` entry in `manualBuilds` starting at the
    **next bar line**: `from = ceil((nextStep + 1) / 16) * 16`, length `4` bars
    (`64` steps) if triggered mid-groove (or `8` bars if triggered twice within
    a bar? Keep it simple: **4-bar build → drop** on single press so Eli hears
    the full build + breath + drop within ~8 seconds at 124 BPM!).
  - Uses the active settings of all 6 dials; if **all** of `x_snare_build`,
    `x_build_filter`, `x_pitch_riser`, `x_riser`, and `x_drop_gap` are `0` when
    pressed manually, defaults the manual trigger to a sensible built-in demo
    build (`build_filter = 0.6`, `snare_build = 0.6`, `drop_gap = 0.5`,
    `drop_impact = 0.6`) so pressing "Build & drop now" on *any* preset always
    does something unmistakably audible!
  - Immediately clears any competing active mute during those 4 bars and adds an
    8-bar `\peak` after the drop.
  - Cleared on `\stop`, `\jump`, and `onReset`.

---

## 5. Dual-Engine Implementation Map

### SuperCollider (`engine/`)
| File | Changes |
| --- | --- |
| [engine/desk.scd](file:///home/eli/Projects/spacedub/engine/desk.scd) | Register `<fx>.ride` (`-60..0`, def `0`, `keep: false`) for `[\echo, \spring, \chamber]` alongside `BAND` strips. |
| [engine/band.scd](file:///home/eli/Projects/spacedub/engine/band.scd) | Add `pitch = 1` to `sdSnare` and `sdClap`; add `pitchMix = 0, rootHz = 220, octaves = 1, noiseMix = 1, impact = 0` to `sdSweep`; add `impact = 0` to `sdKick`. |
| [engine/conductor.scd](file:///home/eli/Projects/spacedub/engine/conductor.scd) | Register `x_breakdown`, `x_build_filter`, `x_drop_gap`, `build_now` (and include `x_breakdown`, `x_snare_build`, `x_build_filter`, `x_pitch_riser`, `x_drop_gap`, `x_drop_impact` in `ensure` `key` where script-affecting). Add `\breakdown` & `\peak` generation (`rDrop`, `rBuild`) in `makeScript`; update `desired` for breakdown mutes, build HPF sweep, chamber wash swell, `chamber.lpf` brighten, and gap FX `ride` choke + `echo.fb` dip; expose `ctx[\buildInfo]` and update `ctx[\dropInfo]` / `ctx[\mutedAt]` / `ctx[\isBassReturn]` / `\stop` / `\jump` / `onReset`. |
| [engine/seq.scd](file:///home/eli/Projects/spacedub/engine/seq.scd) | Register `x_snare_build`, `x_pitch_riser`, `x_drop_impact`. Read `bInfo = ctx[\buildInfo].(n)` in `playStep`; override `off` & lift `dyn` during `in_peak`; gate `x_congas` & 16th `x_drive_hat` during `in_break`; run snare/clap staircase roll during `in_build`; apply `x_build_filter` cutoff/brightness ramps to `stab`/`piano`/`acidStab`; trigger pitched+noise `sdSweep` on `riser_start`; trigger gap spotlight cue on `in_gap`; trigger impact crash + kick boom on `drop_now`; update `/sd/now` status strings (`"breakdown"`, `"build"`, `"pre-drop breath"`, `"drop peak"`). |

### Rust / WASM (`web/crates/spacedub-core/src/`)
| File | Changes |
| --- | --- |
| [events.rs](file:///home/eli/Projects/spacedub/web/crates/spacedub-core/src/events.rs) | Add `np::PITCH` (slot `14`, free on `Snare` & `Clap`), `np::IMPACT` (slot `13`, free on `Kick` & `Sweep`; `Sweep` also reuses `FREQ`, `TONE`, `SHAPE`, `OPEN` — zero increase to `np::N`!). No new `ctl::*` slots needed since `S_RIDE` already exists on all 26 strips! |
| [params.rs](file:///home/eli/Projects/spacedub/web/crates/spacedub-core/src/params.rs) | Register `echo.ride`, `spring.ride`, `chamber.ride` (exact same loop as `BAND`), plus the 6 new dials and `Func::BuildNow` in exact SC registration order. |
| [dsp/band.rs](file:///home/eli/Projects/spacedub/web/crates/spacedub-core/src/dsp/band.rs) | Mirror `Snare`/`Clap` `pitch`, `Sweep` pitched riser + crash impact, `Kick` drop impact; bump voice pools (`snare: 10`, `clap: 8`, `sweep: 4`). |
| [music/conductor.rs](file:///home/eli/Projects/spacedub/web/crates/spacedub-core/src/music/conductor.rs) | Bit-exact port of `rDrop`, `rBuild`, `\breakdown`, `\peak`, `BuildInfo`, `desired` wash/sweep/gap-choke, `manual_builds`, dump formatting (zero lines added when `x_breakdown == 0` so old dumps remain identical!). |
| [music/seq.rs](file:///home/eli/Projects/spacedub/web/crates/spacedub-core/src/music/seq.rs) | Bit-exact port of `playStep` changes, `Now` text, and `build_now` hook. |
| [controller.rs](file:///home/eli/Projects/spacedub/web/crates/spacedub-core/src/controller.rs) | Wire `Func::BuildNow`, ensure `cond_on_reset` / `cond_jump` clear `manual_builds` and FX `ride`s; verify `deal_dial` covers all 6 `x_*` dials cleanly. |

### UI (`panel/static/index.html` & `web/app/index.html`)
- **Dials tab:**
  - *The conductor* (`dCond`): add **Breakdowns** (`x_breakdown`), **Filter build** (`x_build_filter`), **Pre-drop breath** (`x_drop_gap`), and a **Build & drop now** button.
  - *Drums & groove* (`dDrums`): add **Snare build** (`x_snare_build`), **Drop impact** (`x_drop_impact`).
  - *Visitors* (`dVisit`): add **Pitched riser** (`x_pitch_riser`) right below **Riser** (`x_riser`), and update `x_riser`'s one-line description to reflect drop-anchored risers.
- **More → Dub tab:**
  - Add a **Build & drop** performance button beside *Spring Strike* and *Runaway* so it's reachable one tap away while jamming live.
- **Now playing:**
  - Shows `breakdown`, `build`, `pre-drop breath`, and `drop peak` clearly in the active gestures / bar-status line.

---

## 6. Preset Recipes & House Preset Upgrades

All presets keep `bass_shelf_db`, `bus_makeup`, `bass.fader`, `glue_makeup`,
and `band_trim` at or below `e1`. Classic dub presets (`e1`, `plain`, `bare`,
`black ark`, `nyabinghi`, `dub plate`, `pressure`, etc.) keep all six new dials
at `0.0`.

| Preset | `x_breakdown` | `x_snare_build` | `x_build_filter` | `x_pitch_riser` | `x_drop_gap` | `x_drop_impact` | Additional House preset polish |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **`tech house`** | `0.80` | `0.80` | `0.65` | `0.55` | `0.85` | `0.80` | Lift `sigh.fader` `-8 -> -4 dB` so risers & crashes cut clearly. |
| **`piano house`** | `0.75` | `0.65` | `0.75` | `0.70` | `0.60` | `0.75` | Lift `sigh.fader` `-10 -> -5 dB`. |
| **`deep house`** | `0.55` | `0.15` | `0.70` | `0.25` | `0.35` | `0.45` | Lift `sigh.fader` `-10 -> -6 dB`; keep `x_snare_build` gentle so deep house stays hypnotic, not EDM. |
| **`club 128`** | `0.65` | `0.55` | `0.70` | `0.40` | `0.65` | `0.65` | Lift `sigh.fader` `-12 -> -6 dB`. |
| **`dub tech`** *(optional)* | `0.40` | `0.00` | `0.75` | `0.00` | `0.45` | `0.40` | Pure cavernous filter/wash breakdowns, zero snare rolls. |
| **`acid warehouse`** *(optional)* | `0.60` | `0.50` | `0.85` | `0.30` | `0.70` | `0.70` | Acid line opens wide into the drop + hard dry breath. |
| **`dark rumble`** *(optional)* | `0.45` | `0.25` | `0.80` | `0.00` | `0.65` | `0.65` | Industrial rumble drops & filter swells. |
| **`ukg bounce`** *(optional)* | `0.45` | `0.35` | `0.40` | `0.20` | `0.75` | `0.55` | Tight 1-beat vocal-chop drop gaps before the 2-step bass drops back. |

*(Only modify the first four house presets initially unless Eli also wants the
four optional techno/garage presets updated in the same pass.)*

---

## 7. Staged Build Plan

Built cleanly in **three verifiable batches**, each compilable, testable, and
parity-checked on its own:

### Batch 1 — Conductor Arcs, Filter Build & Pre-Drop Breath
- Add `echo.ride`, `spring.ride`, `chamber.ride`.
- Implement `x_breakdown`, `x_build_filter`, `x_drop_gap`, and `build_now` in
  both SC and Rust (`conductor`, `seq`, `params`, `controller`).
- Wire `BuildInfo`, `\breakdown`, `\peak` (plan `off` override), chord/piano/acid
  filter-open ramp, `bus_sweep` build lift, chamber wash swell, FX-strip `ride`
  vacuum, and gap spotlight cues.
- **Check:** All existing 68+ Rust tests still pass with zero fixture changes;
  new dump checks verify breakdown placement on 16-bar boundaries and zero
  colliding dub mutes.

### Batch 2 — Snare/Clap Staircase Build, Pitched Riser & Drop Impact
- Add `pitch` to `sdSnare`/`sdClap`, pitched riser + crash splash to `sdSweep`,
  and drop impact to `sdKick` in both engines; bump Rust voice pools.
- Implement `x_snare_build`, `x_pitch_riser`, and `x_drop_impact` in `seq` and
  `conductor`.
- **Check:** Per-voice SC vs. Rust level parity (within 1–1.5 dB across bands);
  32nd-note clap/snare build renders with zero voice stealing or clicks.

### Batch 3 — UI, Presets, Tests & Docs
- Add the six dials + `Build & drop now` button to `panel/static/index.html`
  and `web/app/index.html`.
- Update the house presets (`deep house`, `tech house`, `piano house`,
  `club 128`, plus any optional presets Eli approves) and regenerate only the
  affected SC parity fixtures (`sc_perf_10..12`, etc. — leaving `e1` and plain
  fixtures untouched).
- Add `web/crates/spacedub-core/tests/drops.rs`, extend `tests/safety.rs`,
  rebuild `web/dist`, run `cargo test --release`, `smoke.mjs`, and muted
  `browser.mjs`.
- Update `spec.md` §6 and `STATE.md`.

---

## 8. Verification & Measurement Plan (Measuring Without Ears)

Because agents cannot hear the output, every dial must be proven objectively
before handing it to Eli to listen:

1. **Zero-at-default proof:**
   - Render 45 s of `e1` and `plain` before and after the build: SHA-256 of
     rendered PCM must be identical.
   - All existing `sc_dump_*` and `sc_perf_*` fixtures pass untouched when the
     six new dials are `0`.
2. **SC ↔ Rust parity (`tests/drops.rs` + dev SC engine):**
   - Dump a full riddim on `tech house`, `piano house`, and `deep house` from
     both `SPACEDUB_INSTANCE=dev` and Rust: line-for-line identical gestures,
     breakdowns, builds, gaps, and peaks.
   - Compare `/sd/dev/perf` across an 8-bar breakdown → build → breath → 4-bar
     drop passage: identical note times, pitches, and arguments.
   - Solo-strip level comparison between dev SC and `spacedub-cli` for the
     rising clap/snare build, pitched riser, impact crash, and impact kick
     (target: within 1 dB per frequency band).
3. **Acoustic & envelope measurements (`tests/drops.rs`):**
   - **Breakdown floor drop:** Sub band (`35–100 Hz`) drops by `>= 20 dB` during
     `in_break` relative to the preceding groove, while mid/high chord band
     (`250 Hz–4 kHz`) stays active.
   - **Filter build climb:** Spectral centroid of the `stab` strip rises
     monotonically from bar 1 of the breakdown to the final bar of the build
     (e.g., `+50%` to `+150%` centroid increase at `x_build_filter: 1.0`).
   - **Snare build escalation:** Event density on `snare` strip doubles across
     the build bars (4 → 8 → 16 → 24/32 hits per bar) and spectral centroid
     rises with `pitch`.
   - **Pre-drop breath contrast:** Total mix RMS during the last half of a
     silent gap (`x_drop_gap: 1.0`, cue suppressed) drops by `>= 12 dB` below
     the preceding build bar, confirming the FX `ride` choke actually cleared
     the chamber/echo tails.
   - **Drop impact slam:** First bar of the drop (`drop_now`) restores sub band
     (`35–100 Hz`) within 1 dB of full groove on beat 1 with `plan.off` never
     benching `hat` or `stab`.
4. **Subwoofer safety & stability (`tests/safety.rs` + `check-safety.py`):**
   - Drive all six new dials at `1.0` simultaneously on `tech house`,
     `piano house`, `deep house`, and `acid warehouse` (plus worst-case shelf +
     makeup + raised faders):
     - True/sample peak `<= -1.00 dBFS`
     - Sub-band RMS (`< 160 Hz`) `<= -9.0 dBFS`
     - Subsonic energy (`< 25 Hz`) `<= -40 dBFS`
   - Swap presets mid-breakdown and mid-gap (`tests/swap.rs`): verify FX `ride`
     and borrowed `chamber.lpf` / `bus_sweep` never stick.
   - Performance: `node web/test/smoke.mjs 30` `< 12%` audio thread; muted
     `node web/test/browser.mjs` passes with the new dials and button.
5. **Listening guide for Eli once built:**
   - Load `tech house`, press **Build & drop now**, then solo-toggle each of the
     six dials (`Breakdowns`, `Snare build`, `Filter build`, `Pitched riser`,
     `Pre-drop breath`, `Drop impact`) from `0%` to `100%` to judge:
     - Are the snare/clap build pitch rise and 32nd-note ending musical or too
       cheesy/EDM?
     - Is the pitched riser sitting at the right level vs. the noise riser?
     - Does the pre-drop FX vacuum feel punchy or too abrupt?
     - Does the drop downbeat slam cleanly on the 15" sub without feeling
       boomy or over-compressed?
     - Do `deep house` vs. `tech house` vs. `piano house` feel distinct in how
       they build and drop?
