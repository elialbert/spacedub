# Next Steps — Artistic Expression & Technical Priorities

Written 2026-12-26 following the code/loudness audit ([`BUGS.md`](BUGS.md)).
Eli's ears decide what stays.

---

## Status (2026-12-26, the day's third session)

**Everything in sections 1 and 2 below is built, each thing behind a
control** in the panel's Experiments section, except the two bugs named at
the end. The table of controls is in `spec.md` ("Experiments"); what each
was measured to do is in `STATE.md`. Nothing has been heard. Sections 1 to
3 are the first agent's notes, unchanged, for the reasoning.

### How to add a control

(Since 2026-12-30 a dial's numbers are written once, in
`config/dials.tsv`, and the page's line is in `panel/static/dials.js`:
`AGENTS.md`, "A dial is written once", is the list of what to touch.
Steps 1 and 2 as they were:)

1. `ctx[\deskAdd].(\name, lo, hi, default, { |v| ... })` once the desk has
   started (see `clock.scd` `begin`), or `add.(...)` in `desk.scd`. It is
   saved with the tuning and remembered across restarts.
2. One line in `build()` in `panel/static/index.html`, inside the
   Experiments block: `ctl('parentId', 'name', 'Label', 'pct')` for a
   fader, `toggle('parentId', 'name', 'Label ', 'on', 'off', true)` for a
   switch.
3. Where it is read decides when it is heard:
   - **In `playStep` (`seq.scd`)** by `get.(\name)`: heard on the next note.
   - **In the generator (`riddim.scd`)**: add it to `feelDefault`, to
     `feelNow` and the cache key in `clock.scd`, and to `r[\feel]`, or the
     riddim is not written again when it moves.
   - **In the conductor's script**: add it to the key in `ensure`
     (`conductor.scd`), or the script is not written again.
   - **A hand control the conductor moves** (anything saved with the
     tuning): take it with `lend.(key)` in `desired`, and it is given back
     when `desired` stops naming it.
4. **At its default the music must be what it was, note for note.** New
   random choices draw from a generator of their own
   (`rngMake.(seedMix.(seed, someNumber))`), the same number of draws
   whatever the dial says, never from `rnd` or `rf`, or every existing
   riddim and script moves.
5. Check on the private engine (`STATE.md`) with `/sd/dev/dump` before
   and after, at a fixed clock, that the default changes nothing and the
   control changes what it should. Tell Eli what it changed.

### Left

| What | Why |
| --- | --- |
| Thump when a high-pass crosses 21 Hz (BUGS 9) | The new sweeps avoid it instead: they are on voices with nothing that low, and the kick's is set a step before the hit and released after the drum has rung out. The whole-mix sweep still has it. |
| Spring's chirp path (BUGS 15) | Needs `scripts/build-dsp.sh`; Eli called the spring "fun" as it is. |
| ~~Phrygian is silent on one-chord riddims~~ | Built 2026-12-27 behind a dial, off at 0: `x_b2_bass`, a passing flat second in the bass (`spec.md`, "Contemporary dub"). |
| A real four-bar phrase | Today's is the two-bar phrase with its fourth bar empty. A third bar of its own would need the planner's mutations to know about four bars. |

## 1. Artistic & Expressive Range

Ideas for widening the sonic and musical range while staying true to the
target sound (*Rhythm & Sound / Ghost Dubs weight, Neuromancer's Zion,
"bass maximalism, arrangement minimalism", "hypnotic without being
predictable"*):

### Sharpen the 5 bass personalities (`engine/seq.scd:38-55`)
- Currently `character` blends all five personalities simultaneously via
  `drift ** 3` normalized and scaled around the mean, so the bass almost
  always sits in an averaged middle (a little grit, pluck, bell, and
  resonance at once) instead of inhabiting distinct sonic worlds.
- **Next step**: Use a much sharper weighting (higher power or softmax) or
  slow-walk between *pairs* of personalities with genuine dwell time at
  extremes, so "abyssal" can be pure dark sub for 16 bars before slowly
  surfacing into liquid resonance or dry plucked wood.

### Break out of 2-bar, beat-1-locked bass phrases (`engine/riddim.scd:180-224, 300-395`)
- Currently every generated bass phrase is 2 bars long and protects step `0`
  from ever being moved or dropped (`anyNote` skips `e[0] == 0`).
- **Next step**:
  - Allow **empty downbeats** (phrases starting on the "and" of 1 or beat 2,
    letting the one-drop on beat 3 anchor the pocket).
  - Support **4-bar phrases** (including phrases with an empty bar 4 for the
    echo tail to answer) and **polymetric / asymmetric cycles** (3-bar or
    5-beat bass figures against the 4/4 drum grid).

### Add slow timbre & micro-dynamic motion to drums and chords (`engine/riddim.scd`, `engine/seq.scd:190-206`)
- Currently drums repeat fixed 1-bar velocities (and `feel_sparse` drops the
  only 4th-bar snare fill), while `stab` and `skank` keep static `cutoff`,
  `bright`, and chord voicings for the entire 10–20 minute riddim.
- **Next step**: Couple `stab` cutoff, `hat` decay/brightness, `snare`
  rim-vs-body (`tone`), and drum velocities to slow `drift()` curves or the
  conductor's `tension`/`wetness`. A dub chord whose low-pass filter opens
  over 32 bars and closes again delivers Rhythm & Sound motion without
  adding notes.

### Open up the desk effects (`engine/desk.scd:142-200`, `engine/conductor.scd:224-280`)
- **Stereo depth in the echo**: `sdEcho` currently outputs dual-mono
  (`d ! 2`), stacking repeats dead center on top of the bass and snare. Add a
  subtle stereo offset, second tap, or gentle ping-pong on the returns while
  `sdMaster` keeps `< 100 Hz` strictly mono.
- **Conductor control over FX colour**: Have the conductor slowly shape
  `echo.hi`/`echo.lo`, `echo.wow`/`flutter`, `spring.decay`, `chamber.lpf`,
  and individual strip HPFs (per-channel sweeps, as noted in `spec.md` §8),
  darkening at night and opening up into runaways/payoffs.
- **More throw targets**: Let the conductor occasionally throw a single
  `growl`, `mid`, or high-passed `kick` hit into the echo or spring, not
  only `snare`/`stab`/`skank`/`hat`.

### Move the conductor beyond independent binary mutes (`engine/conductor.scd:106-205`)
- **Fader riding ("receding into the room")**: Instead of only 0 dB vs hard
  mute, allow scenes where dry faders pull down 6–12 dB while pre-fader
  sends stay open, leaving phantom echoes/chamber without the dry attack.
- **Causal gesture grammar**: Coordinate gestures rather than rolling them
  independently on 4-bar boundaries — e.g. a `sweep` or `runaway` landing on
  the exact bar the bass returns, or a "ghost throw" that sends a single
  snare/stab hit to echo while muting its dry channel.

### Dark harmonic color & psychedelic movement (`engine/riddim.scd:132`, `spec.md` §5–6)
- **Phrygian mode**: Add Phrygian (flat 2nd) alongside Aeolian and Dorian
  (especially at night or high tension) for darker Ghost Dubs / Scientist
  harmonic gravity without adding complexity.
- **Phaser**: Build the planned hat phaser (and optionally allow subtle
  phasing on the stab or echo return) to supply psychedelic motion without
  melodic clutter.

### Blend "From outside" sources deeper into the dub space (`engine/desk.scd:225-247`, `engine/conductor.scd:205-221`)
- **Recordings (`mic`)**: Occasionally play slices at half-speed or pitched
  down a fifth (tape varispeed) so vocal fragments dissolve into the echo.
- **Headlines (`news`)**: Preferentially schedule `\news` during sparser
  drops (`chordsout` / `bassroom`) so the vocoded chord sits in negative
  space instead of colliding with active chord bars.

---

## 2. Subwoofer Loudness & Gain Staging (from `BUGS.md` Part 1)

Check against any concurrent volume changes before applying:

1. **Fix `sdDeskOut` drive ceiling (`engine/desk.scd:217`)**: Remove or
   compensate the `/ drive` division on `(sig * drive).tanh / drive` so
   default `bus_drive = 6 dB` stops hard-capping the entire mix at −6 dBFS
   (and raising drive doesn't make the mix quieter).
2. **Re-stage bass vs. drums & headroom (`engine/band.scd:59`, `engine/seq.scd:280`)**:
   Reduce the ~17 dB crest factor so the 35–70 Hz band sits closer to the
   −9 dBFS `sub_rms_ceiling_db` (currently ~−19 dBFS in the saved mark) and
   `sdBass` isn't ~8.5 dB below `sdKick`. Consider a low-shelf boost inside
   the engine (since `spacedub` bypasses PipeWire's +6 dB `bassboost` shelf)
   and verify `bass_presence` doesn't hollow out the fundamental when the
   sub amp's 150 Hz low-pass is in.
3. **Sidechain HPF on glue compressor & kick-to-bass ducking (`engine/main.scd:179`, `spec.md` §5)**:
   Prevent drum/stab transients from ducking the sub-bass, and keep kick and
   bass out of each other's way.
4. **Monophonic `sdBass` & drop balance (`engine/band.scd:53`, `engine/conductor.scd:127`)**:
   Prevent overlapping bass note releases (~171 ms) from phase-cancelling on
   transitions, and check by ear whether muting `bass` in 50% of conductor
   drops (including 5–10 bar `\subout`s) leaves the sub absent too often.
5. **Hardware calibration items (`config/calibration.yaml`)**: Confirm
   whether the RPA9's 150 Hz low-pass is switched in, set the medium
   speakers' amp high-pass filter (`amp_filter`) to stop acoustic
   cancellation with the 15" sub, and record the hardware knob positions.

---

## 3. High-Priority Bugs to Fix (see `BUGS.md` Part 2 for all 46)

**All of this section is done** (see the status at the top of `BUGS.md`).
The volume item went away with the speaker volume itself.

- **Security / sub safety**: Validate `Origin` on `/ws` and `POST`/`DELETE`
  endpoints bound to `127.0.0.1:8460` so desktop browser tabs cannot unlock
  Calibrate and drive the subwoofer (`panel/server.py`).
- **Speaker volume persistence at `0 dB`**: Fix `v < 0` rejecting `0.0` in
  `state/volume.txt`, and create `state/` before writing (`engine/main.scd`,
  `engine/desk.scd`).
- **Conductor post-Stop callbacks**: Cancel or gate pending
  `SystemClock.sched` lookahead callbacks on Stop / Skip / `cond_auto = 0`
  so `room_on`, mutes, and `echo.runaway` don't flip back on after Stop
  (`engine/conductor.scd`).
- **Watchdog risk when dragging Character dials**: Decouple day timetable
  calculation (`bpm`/`bars`) from full 8-bar boredom plan generation so
  dragging sliders doesn't synchronously generate 60–90 full riddims on
  `sclang`'s main thread (`engine/clock.scd`).
- **Accurate marks**: Make `sendRiddim` + `marks/marks.jsonl` capture the
  actual playing bass phrase (not dead `r[\patterns][\bass]`), fix
  `sendBand` suppressing `sendRiddim` on Start, and use `ringBuf.write`'s
  completion action instead of a 2 s sleep (`engine/riddim.scd`,
  `engine/seq.scd`, `engine/main.scd`, `panel/server.py`).
- **iOS Chrome hold buttons & Record error recovery**: Track `pointerId` +
  non-passive `touchstart` `preventDefault()` in `hold()`, clear timer on
  `unlock` re-entry, and guard `MediaRecorder` startup/errors so the mic
  doesn't stay hot (`panel/static/index.html`).
- **Resource & reliability hygiene**: Free leaked `Buffer`s in `setClips`,
  don't let `/sd/release` interrupt conductor throws/runaways, kill timed-out
  subprocesses in `outside.py`/`server.py`, check `library_cmd` exit status
  before wiping `news_files`, cache `tailscale_ip()` for `stream_proxy`, and
  update `check-safety.py`'s `STRIPS` list.
