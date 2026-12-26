# Review of Recent Changes, New Bugs & Next Creative Ideas

Read-only review of commits `d473ec3` through `860fc42` plus the current
uncommitted work-in-progress (`config/presets/`, `engine/desk.scd`,
`panel/server.py`, `panel/static/index.html`) on 2026-12-26. Left unstaged
so it does not collide with the active agent.

---

## Status (2026-12-26, later the same day)

Worked through by the next agent. What was done is in `spec.md` (section 6,
"New ideas: the second batch") and `STATE.md`. In short:

- **Section 2, bugs:** 1 to 10 fixed. Of 5, "saving a preset does not
  update it in memory" was already fixed when this was read. 11: the tab
  bar's type now shrinks before a word is cut, the stale line is gone, and
  the Lab-only balance controls are on the Desk tab too. 12: the `goto`,
  the mono bass at a block's edge and the lean after an engine restart are
  fixed. **Not done:** the duck being a step behind a mute, the comb in
  `echo.width` at 50%, planning a day's riddims lazily, and the two bugs
  `STATE.md` already defers.
- **Section 3, ideas:** built behind controls on the Lab tab ("New
  ideas"): the four visitors with reveals, the second echo head, the strip
  phaser, the tape brake, chord voicings, the drummer's hands, octave drops
  and tails, stronger versions, the A/B button, reversed slices and pulsing
  headlines. The four it left were built later the same day ("Newest
  ideas" on the Lab tab; `spec.md`, "Newest ideas: the third batch" and
  "The station"): the counter-line as a horn that answers the melodica,
  feedback in the phaser, kick patterns that change by version, and the
  time-of-day drift between presets.

The text below is the review as it was written.

---

## 1. How the other agent did

**Really well overall — unusually disciplined work.**

- **Audited `BUGS.md` critically instead of blindly patching**: Verified each
  item against the live code and even caught a real bug missed in the first
  audit (`parseYAMLFile`'s dictionary couldn't accept new keys, so dials
  moved for the first time were never written to `state/desk-last.yaml`).
- **Cleanly simplified the volume architecture**: Removing the software
  speaker volume / `sysvol.sh` compensation (per your call) cut ~230 lines
  of complexity and solved the loudness/hiss problem cleanly.
- **Built all 20 experiments behind controls with bit-exact regression
  checks**: Adding `/sd/dev/dump` to prove defaults changed zero notes or
  gestures, and measuring every experiment quantitatively, caught two real
  issues before you ever had to hear them (20 ms kick duck was too short;
  `w ** 9` barely changed persona dominance, leading to the normalized
  climb to `** 40`).
- **Smart phone UX additions**: The 7-tab reorganization, preset system with
  10 curated starter presets, stream-lag spinner (`busy()` / `showWait`),
  and iOS `hold()` fixes (`pointerId` + non-passive `touchstart`) are all
  thoughtful quality-of-life improvements.
- **Safety & security respected**: Added `same_origin` middleware to block
  localhost CSRF/WebSocket hijacking, updated `check-safety.py` for all 20
  strips + sub-band FFT verification under 160 Hz, and kept every safety
  limit intact.

---

## 2. Bugs to fix (new & lingering)

### High impact

1. **Phrygian reuses the exact same RNG seed (`6160`) as `rf` (`engine/riddim.scd:95, 138`)**
   - Line 95 creates `rf = rngMake.(ctx[\seedMix].(seed, 6160))`, whose first
     draw downgrades `steppers` -> `rockers` -> `onedrop` under `sparse`.
   - Line 138 draws `rngMake.(ctx[\seedMix].(seed, 6160)).value` to decide
     Phrygian — getting the **exact same random number**.
   - Result: Phrygian riddims are artificially coupled to sparse one-drop
     downgrades (whenever `x_phrygian <= sparse * 0.5`, *every* Phrygian
     riddim is forced to one-drop; even at your `e1` tuning, Phrygian can
     almost never be `steppers`). Fix: use a distinct salt (e.g. `6161`).

2. **Phrygian never appears in "Now playing" (`engine/riddim.scd:369`)**
   - `seq.scd:302` puts `"phrygian"` into the OSC `key` field (which the UI
     does not display), while `riddim.scd:369` still writes
     `if(r[\mode] == \dorian) { "minor (dorian)" } { "minor" }` for
     `r[\name]`. So the phone always shows `"minor"` even on Phrygian
     riddims.

3. **Borrow/return race in `conductor.scd` can permanently poison `kick.hpf` or FX dials (`engine/conductor.scd:441-460`)**
   - When a borrowed control ends, `giveBack` immediately removes it from
     `base` and schedules the restore `set.(key, val)` for `when + 0.02`
     (~200 ms later).
   - If another `kick thinned` throw lands within the lookahead window (or
     `x_fx_colour` toggles `>0 -> 0 -> >0` within 200 ms), `lend` sees
     `base[key].isNil` and reads `get.(key)` **before** the scheduled restore
     fires — latching `260 Hz` as the new `base['kick.hpf']` so the kick
     stays thin permanently until reset.
   - Fix: track the logical resting value independently of the delayed
     `SystemClock` callback (or keep `base[key]` until the restore actually
     runs / cancel pending restores on re-lend).

4. **Loading a preset or resetting does not bump `epoch`, letting pending conductor callbacks corrupt the newly loaded preset (`engine/conductor.scd:570-575`, `engine/desk.scd:494-509`)**
   - `ctx[\onReset]` clears `overrides`, `applied`, and `base`, **without**
     incrementing `epoch` (or resetting `*.ride = 0`).
   - Loading e.g. `plain` (`x_fx_colour = 0`) while `e1` (`x_fx_colour = 0.55`)
     is playing lets any already-scheduled `SystemClock` callback from the
     next ~200 ms fire *after* `loadPreset`, overwriting `echo.hi`,
     `spring.decay`, or `*.ride` on the newly loaded preset and sticking
     there.

5. **Multiple state bugs in the work-in-progress preset system (`engine/desk.scd`, `panel/server.py`)**
   - **Restart + Reset reverts to `config/desk.yaml`, not the loaded preset**
     (`desk.scd:77, 511`): On boot, `preset` is loaded from `config/desk.yaml`
     even if `state/preset.txt` says `"deep night"`. Pressing "Back to the
     preset as saved" after a restart resets to `desk.yaml` (`e1`) while
     still claiming `"deep night"` is active.
   - **Reset does not clear `presetDirty` or call `sendPreset.()`**
     (`desk.scd:625-639`): Pressing "Back to the preset as saved" leaves the
     `*` / "with changes since" badge stuck on.
   - **Saving a preset does not update `preset` in memory**
     (`desk.scd:655-667`): After "Save over this one" or "Save as new",
     pressing Reset reverts to the *old* in-memory `preset`, not what you
     just saved.
   - **Deleting the active preset leaves it shown as active**
     (`panel/server.py:318-322`): `preset_delete` unlinks the file without
     notifying the engine, so the UI still shows the deleted preset name as
     currently loaded.
   - **Startup `presetDirty` check is one-sided** (`desk.scd:521-529`): Only
     compares keys present in the YAML file, ignoring parameters absent from
     an older preset file that differ from their built-in default.

6. **Phone stream `pause` listener fights Lock Screen / AirPods pause, and `lag` can lock START/STOP for 30 s (`panel/static/index.html:559-574`)**
   - Line 570: `pause` restarts `audioOn(true)` after 1.5 s whenever
     `wantAudio && recState === 'idle'` — meaning pausing from iOS Lock
     Screen, Control Center, or headphones immediately resumes playback 1.5 s
     later. (It should only resume after `recBtn` finishes, not on every
     `pause` event.)
   - Lines 559–567: `lag` accumulates every `waiting`/`stalled` duration up
     to 30 s and never decays back down, which can lock the `START/STOP`
     button (`showWait`) for up to 30 s after a brief Wi-Fi hiccup.

### Medium / Minor

7. **`x_causal` leaves orphaned `kick thinned` HPF gestures when dropping a muted kick throw (`engine/conductor.scd:187-197, 298`)**
   - `out.reject` removes the `\throw` for a muted kick, but leaves its
     paired `type: \set, key: 'kick.hpf', val: 260` behind. Also, line 317
     (`feed` voice fallback) can pick a voice (`skank`/`hat`/`stab`) whose
     pattern is empty under `sparse` or turned off by `plan[\off]`.

8. **`ctl()` sliders still lack drag-unstuck listeners (`panel/static/index.html:644-657`)**
   - `slider()` got `['pointerup', 'pointercancel', 'blur']` to clear
     `dragging[id]`, but `ctl()` (used for all Character, Lab, Dub, and Desk
     sliders) only clears `drag` in `change`, so switching tabs mid-drag can
     still leave a slider ignoring engine updates and preset loads.

9. **`renderPresets()` rebuilds preset buttons on every `state` snapshot (`panel/static/index.html:429, 898`)**
   - Any volume key change or Yield watcher update broadcasts `state`,
     wiping and rebuilding `pQuick` and `pList` DOM nodes mid-tap (and
     clearing any `.wait` spinner on them). Guard with a signature check like
     `build()`.

10. **Spinner `busy()` fires on hold pads and cancelled `confirm()` buttons (`panel/static/index.html:578-581`)**
    - Triggering on global `pointerdown` puts `.wait` spinners on Dub hold
      pads (`dThrow*`, `dRunaway`, `dTap`) and on Reset/Save/Delete buttons
      even when the user hits Cancel in the confirmation dialog.

11. **7-tab nav bar tightness on iPhone + minor UI leftovers (`panel/static/index.html`)**
    - 7 buttons in one flex row gives ~46 px per tab on a 375–390 px iPhone
      (check whether `"Outside"` wraps/clips on your phone).
    - Line 521 (`silentTxt`) still says *"The band, the tape and the desk are
      on the Dub tab."*
    - `bus_makeup`, `glue_sc_hpf`, `bass_shelf_db`, and `duck_db` live only
      on Lab, while `echo.width` lives only on Desk.

12. **Small lingering items from earlier**
    - `engine/seq.scd:466`: `/sd/dev/goto` still multiplies `bar` by the
      shifted riddim's `stepDur` rather than the unshifted riddim's bar
      length.
    - `engine/seq.scd:183`: `x_mono_bass` looks up `at.(bassPat, bar + 1)`
      within the current block, missing the first note of the *next* block at
      bar 7 -> 8 boundaries.
    - `engine/seq.scd:199`: `duck` checks `get.('kick.mute')`, which on the
      exact first step of a `bassroom` drop/return is one lookahead step
      behind the conductor's scheduled mute.
    - `engine/desk.scd:180`: `echo.width` at `0.5` sums dry `d` 50/50 with
      `AllpassN(d)`, introducing a slight comb-filter notch (~58 / 88 Hz
      spacing) compared to `width = 1.0` or a true stereo tap.
    - `panel/server.py:478`: `alive_ticker` still doesn't resend `lean_*`
      immediately on engine restart (up to 30 s delay).
    - `engine/desk.scd:672` / `engine/clock.scd:97`: `layout` still builds
      full 40–60 block plans for all ~60–90 riddims synchronously after the
      250 ms debounce (works, though lazy per-riddim planning would remove
      any pause at 4:00 AM or after slider moves).
    - Still intentionally deferred per `STATE.md`: 21 Hz HPF crossfade thump
      (`BUGS.md` #9) and `SdSpring.dsp` high-chirp path (`BUGS.md` #15).

---

## 3. More creative ideas (tuned to what your `e1` settings say you like)

Your saved `e1` tuning (`config/desk.yaml`) is a great signal of your taste:
you pushed **`feel_restless` (89%), `feel_wander` (85%), `x_drift` (82%),
and `x_persona` (78%)** high; pulled `feel_slow`, `feel_sparse`,
`feel_static`, and `feel_organic` *down* to ~30–38% (you like motion, two
chords, and synth colour); turned **all four switches ON** (`x_causal`,
`x_mono_bass`, `x_news_drops`, `glue_sc_hpf`); and liked **`x_fx_colour`
(55%), `x_varispeed` (45%), `x_poly` (41%), `x_phrygian` (33%), and
`x_kick_throw` (32%)**, while keeping `bass_presence` modest (24%) +
gentle low shelf (`+2.3 dB`) and kick duck (`2.8 dB`).

Given that, here are the highest-leverage creative directions next:

### 1. Milestone 5 "visitor" voices behind the `Reveal` gesture (`spec.md` §6, §8)
Right now the band has no melodic lead, no hand percussion, no human-like
voice, and no siren. Since you like high `Restless` and `Less melodic` down
around 30%, sparse voices that stay hidden ~85% of the time and **surface
only for 4–8 bar `Reveal` gestures** (drenched in echo/spring) will open a
whole new world without crowding the groove:
- **Melodica / reed hook (Voice 9)** — Augustus Pablo / *East of the River
  Nile* feel: breathy reed with slow pitch vibrato, a 3–5 note minor or
  Phrygian motif that appears once every few minutes and dissolves into the
  echo.
- **Tuned hand percussion (Voice 10)** — Nyabinghi funde/repeater or woody
  bongo + shaker entering only during `bassroom` drops or Versions 2–3,
  giving organic syncopation completely out of the sub's way.
- **Wordless formant sigh (Voice 11)** — Breathy vowel-filtered chord tone
  ("ah" -> "oo" morph over 2 bars), buried in the chamber, honoring Gibson's
  *"cooked from libraries of pop"* with pure synthesis.
- **Dub siren / tape-stop punctuation (Voice 13)** — Classic analog
  LFO-swept siren straight into the echo + spring right before a drop payoff
  or riddim arrival.

### 2. Multi-head Space Echo (RE-201 style) & a real strip phaser
- **Multi-head stereo tape echo**: Instead of a single mono head spread via
  comb allpasses (`echo.width`), add a second tap (e.g. dotted-8th L +
  quarter or triplet R, selectable or slowly crossfaded by the conductor per
  version). True rhythmic stereo echo is transformative on headphones and
  wide rooms while `< 100 Hz` stays mono.
- **Continuous feedback phaser**: The current per-note `sdHat` phaser only
  moves high frequencies by ~0.8 dB on a 35 ms hit. Putting a real stereo
  LFO phaser with feedback (`0.5–0.7`) on the `hat` strip — or as a
  shared insert/send that `stab`, `skank`, and the `echo` return can tap —
  unlocks genuine Scientist / Rhythm & Sound / Black Ark psychedelic swirl.
- **Tape-brake / pitch-dive gesture**: A rare conductor gesture at a drop
  return or transition that briefly bends the echo or a chord downward like
  a hand touching a turntable platter.

### 3. Deeper rhythmic & harmonic life inside a riddim
- **Chord voicing & inversion drift**: `chordHz` currently packs every stab
  and skank into the exact same closed-position octave. Drifting between
  drop-2, open, and suspended/add9 voicings across bars or versions makes
  1- and 2-chord dubs feel far more spacious and alive.
- **Drummer micro-dynamics & version evolution**: Add quiet 16th-note ghost
  snares/rims, occasional kick-pattern variation between versions (e.g. a
  syncopated ghost kick on the "and" of 4 in Version 2), and subtle
  per-hit velocity/timing breathing (rather than one constant `lag`).
- **Sub-bass octave drops & pitch tails**: On keys above F1 where room
  exists above D1 (36.7 Hz), occasionally drop a phrase's anchor note an
  octave for dramatic physical weight, or add a subtle downward pitch bend
  on the tail of a long drone note.

### 4. Make Versions 1, 2, and 3 truly distinct — plus Preset Morphing
- **Real A-side / B-side / Dub-plate arcs**: Right now Versions 1–3 only
  nudge `density`/`wetness`/`tension` slightly. Giving each version its own
  character — Version 1 tighter and grounded, Version 2 dubby (recedes,
  ghost throws, strip sweeps, hand percussion), Version 3 deep/alien (long
  chamber, higher `x_persona`, varispeed voices, melodica/formant reveals) —
  turns each 15-minute riddim into a full 12-inch disco mix.
- **Time-of-day preset drift / "Station mode"**: Now that you have named
  presets (`e1`, `deep night`, `ghost room`, `pressure`, `odd time`,
  `phrygian`), you could optionally let the engine slowly interpolate
  between a daytime preset and a late-night preset over the clock — plus a
  quick **A/B toggle** button on the Sound tab for ear-testing two presets
  back to back.

### 5. Push "From outside" further into the psychedelic texture
- **Reverse tape slices on `mic`**: Alongside half-speed and down-a-fifth
  varispeed (`x_varispeed`), occasionally playing a slice **backwards**
  (`rate = -0.5` or `-1` from the end of the slice) into the echo and
  chamber turns phone voice snippets into pure psychedelic dub texture while
  making family voices even more subliminal.
- **Rhythmic carrier on `news`**: Gently pulsing or phasing the vocoder's
  saw carrier in sync with `stepDur` (subtle 8th/16th tremolo or slow filter
  sweep) locks the talking headlines into the riddim's pocket.
