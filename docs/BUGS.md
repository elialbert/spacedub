# Bug & Subwoofer Loudness Audit

Full code audit of `spacedub` on `main` (commit `bf0d88c`, 2026-12-26).

## Status (later the same day)

A second agent went through Part 2, checked each item against the code and
fixed what was a bug. The numbers are Part 2's.

- **Gone with the speaker volume** (the main volume is the volume now, and
  the engine no longer reads or cancels it): 1, 2, 5, 7, 39, and the volume
  parts of 44 and 45.
- **Fixed:** 3, 4, 6 (the detector now takes each channel's power; the
  filter sections were left where they are), 10, 11, 12, 13, 14, 16, 18,
  19, 20 (the day is dealt again only once a dial has rested a quarter of
  a second), 21, 22, 23, 24, 28, 29, 30, 31, 32, 33 (the retry and the
  4:00 turn; the sun's reference was left), 34, 35 (one snapshot for all
  the packets), 36, 37 (not the mid-frame join), 38, 40, 41, 42, 43, 44
  (the stuck slider and the chamber's unit), 45, 46 (not the trim).
- **Also found:** a dial moved for the first time was never remembered
  ("Index out of range" on every `/sd/p`), and the room tone's hiss and
  crackle were far too loud once the volume changed. Both fixed.
- **Left for Eli's ear, because they change the sound:** 9 and 15. And 26
  and 27, which are small.
- **Behind a control in the panel's Experiments, off until he turns it
  on** (the third session): 8 (`bus_makeup`), 17 (`x_mono_bass`), 25
  (part of `x_causal`).
- **Not heard or tried on the phone:** 40 and 41 were written from the
  description and checked only for syntax.

Part 1 lists all reasons the subwoofer may not sound loud enough. Part 2 lists
every bug found across the engine, DSP, panel, outside inputs, frontend, and
scripts, grouped by area and ordered roughly by severity.

---

## Part 1 — Why the subwoofer might not sound loud enough

Multiple gain-staging, DSP, arrangement, and system-routing factors compound to
put the subwoofer roughly **15–20 dB below** commercial tracks played through
the same desktop and hardware knobs:

1. **Bypassing PipeWire's `bassboost` filter chain (system routing)**
   - Normal desktop music playback routes through PipeWire's `bassboost`
     filter chain, which applies a **+6.0 dB low-shelf boost at 110 Hz**
     (`Q = 0.7`) straight to the hardware sink.
   - `spacedub` intentionally bypasses `bassboost` (`spec.md` §3). Combined
     with commercial masters sitting near −8 to −10 LUFS vs `spacedub`'s
     −19 to −21 LUFS, the sub receives far less voltage at the same preamp and
     sub-amp knob positions.

2. **`sdDeskOut` divides by `drive`, hard-capping the entire desk at −6 dBFS (`engine/desk.scd:217`)**
   - `sig = (sig * drive).tanh / drive;`
   - With default `bus_drive = 6 dB` (`drive = 2.0`), the desk's maximum
     possible output peak is `1 / 2.0 = 0.5` (**−6.0 dBFS**).
   - Turning `bus_drive` *up* lowers the ceiling further (**−12 dBFS** at
     12 dB drive, **−18 dBFS** at 18 dB drive). Even with +2 dB glue makeup
     afterward, sustained mix levels stay well below the −1 dBFS limiter and
     the −9 dBFS sub-band RMS thermal ceiling.

3. **Very conservative bass gain staging + high crest factor (`engine/band.scd:59`, `engine/seq.scd:280`)**
   - Inside `sdBass`, the saturated waveform is scaled by `* 0.32`
     (**−9.9 dB**). `band_trim` subtracts another **−8.0 dB** (`0.398`). Note
     velocity (`0.7–1.0`) and plan dynamics (`0.8–1.05`) take another 0–3 dB.
   - A bass note enters the desk around **−19 dBFS peak / −21 to −22 dBFS RMS**.
     In the saved mark clip (`renders/mark-20261226-110033.wav`), total peak
     was −2.0 dBFS while 35–70 Hz sub RMS was only **−19.2 dBFS** — more than
     **10 dB below** `sub_rms_ceiling_db` (−9 dBFS), with a ~17 dB crest
     factor.
   - Meanwhile, `sdKick` at default `crunch = 0.5` peaks ~8.5 dB hotter than
     `sdBass` (−10.7 vs −19.3 dBFS), so drums/transients eat the headroom and
     hit the glue compressor while the sub sits far below it.

4. **Default `bass_presence = 0.7` cuts the sub fundamental by 3.4 dB (`engine/band.scd:55-58`)**
   - For notes ≤ 60 Hz (almost every root, D1–B1), `SinOsc.ar(f)` is scaled by
     `1 - (p * 0.35)` (−2.4 dB at default `0.7`, −3.7 dB at `1.0`), and the
     added 2nd/3rd harmonics (`0.9 * p` and `0.45 * p`) drive `.tanh` harder,
     compressing the fundamental further.
   - Measured on F1 (43.65 Hz): `bass_presence = 0.7` drops the 44 Hz
     fundamental by **−3.4 dB** (from −19.7 to −23.1 dBFS) and total bass RMS
     by **−1.2 dB**. At `1.0`, the 44 Hz fundamental drops **−7.2 dB**.
   - If the Rockville RPA9's **150 Hz low-pass** is switched in (still
     unconfirmed), those upper harmonics are attenuated by the sub amp anyway,
     leaving a net loss at the subwoofer.

5. **Output attenuation: remembered volume (`−5 dB`), system volume (`70%` vs `76%` ref), and broken upward compensation (`engine/main.scd:211`, `state/volume.txt`)**
   - `state/volume.txt` is currently at **−5.0 dB**.
   - The hardware sink is currently at **70%** (below `system_volume_ref_pct: 76`
     -> **−2.14 dB** on `wpctl`'s cubic scale).
   - Because `speaker_ceiling_db` is `0` (`ceilAmp = 1.0`), `comp.clip(0, 1 / ceilAmp)`
     clamps `compAmp` to `<= 1.0` (0 dB), so the engine refuses to compensate
     upward even when `vol_db < 0` leaves unused digital headroom (Bug 2
     below). Together, that loses **−7.14 dB** at the output right now.
   - Additionally, if the volume slider is pushed all the way to `0.0 dB`,
     Bug 1 resets it to **−40 dB** on the next engine restart.

6. **Subsonic filter loss on the weighted lowest roots + split-filter bump (`engine/main.scd:173-191`, `engine/riddim.scd:124`)**
   - The 35 Hz 6th-order Butterworth HPF removes **−2.0 dB** at D1 (36.7 Hz)
     and **−1.2 dB** at Eb1 (38.9 Hz), and the generator picks roots `<= F1`
     twice as often as higher roots. (Do not lower `subsonic_hz` without
     finding port tuning.)
   - Because the resonant `Q = 1.9319` section runs *before* the glue
     compressor and sub-RMS detector while the `Q = 0.7071` section runs
     *after*, 37–45 Hz energy is +1.0 to +1.25 dB hotter inside the dynamics
     detectors than at the output.

7. **Full-band glue compressor without sidechain HPF, and no kick-to-bass ducking (`engine/main.scd:179`)**
   - Any snare, kick, stab, or echo peak exceeding `glue_thresh` (−12 dBFS)
     ducks the entire mix — including the sub-bass — with a 250 ms release.
   - Without kick-to-bass ducking (`spec.md` §5, unbuilt), simultaneous kick
     and bass hits can partially cancel or push transients into `sdDeskOut` /
     `Compander`.

8. **Sparse bass duty cycle & frequent sub-muting (`engine/conductor.scd:127`, `engine/riddim.scd`, `engine/band.scd:53`)**
   - 4 of the 8 conductor arrangement drop types mute the bass body
     (`\bassdrop`, `\subout` ×2, `\drumsonly` — 50% of all drops), and
     `\subout` mutes `bass` for **5–10 bars** (up to ~30 s at slow tempos).
   - Default `feel_sparse = 0.65`, `restOdd`, short `pulse`/`drone` lengths
     (a `drone` bar can be just 4 sixteenths = 1 beat out of 4), and soft
     bass attacks (`0.03–0.12 s`) keep the sub's average duty cycle low.
   - `sdBass` is polyphonic with a ~171 ms release at default `deep = 0.65`,
     so consecutive bass notes overlap and can partially phase-cancel on
     transitions instead of playing monophonically.

9. **Unverified hardware settings (`config/calibration.yaml`, `STATE.md`)**
   - `amp_filter` (high-pass on the medium speakers' amp) is still unset: the
     mains' small subs play the same bass as the 15" sub, risking room-level
     phase cancellation and limiting preamp level before the mains distort.
   - `sub_dial`, `preamp_gain`, `preamp_bass`, and the RPA9's 150 Hz low-pass
     switch position are unrecorded.

---

## Part 2 — All Bugs Found

### Engine: Master Bus & Plumbing (`engine/main.scd`)

1. **Speaker volume at `0 dB` ceiling resets to `−40 dB` on restart** (`engine/main.scd:123-126`)
   - `if(v.isNaN.not and: { v < 0 })` uses strict `< 0`. Since
     `speaker_ceiling_db` was raised to `0`, setting the slider to `0.0 dB`
     writes `0.0` to `state/volume.txt`, which fails `v < 0` on restart and
     silently resets speaker volume to `startDb` (`−40 dB`). Also,
     `File.readAllString(volPath).asFloat` returns `0.0` for an empty/corrupt
     file, so numeric validity should be checked explicitly rather than via
     `v < 0`.

2. **System volume compensation is permanently blocked from turning up when `speaker_ceiling_db == 0`, even when `vol_db < 0`** (`engine/main.scd:211-215, 325`)
   - `compAmp = LagUD.kr(comp.clip(0, 1 / ceilAmp), 1, 0.05);`
   - At `ceilDb = 0`, `1 / ceilAmp == 1.0`, so `compAmp` is capped at 0 dB
     even when `vol_db` is e.g. −5 dB (leaving 5 dB of digital headroom).
     Instead of clamping `comp` alone against `1 / ceilAmp`, the combined gain
     `volAmp * compAmp` should be capped at `1.0` (with the existing final
     `.clip2((ceilAmp * compAmp).min(1))` preserving the ceiling). Likewise
     `comp_db` on line 325 reports `compDb.min(ceilDb.neg)`, always showing
     `0.0` when system volume is below `sysRef`.

3. **Speaker volume and desk dials silently fail to persist on a fresh checkout** (`engine/main.scd:377-382`, `engine/desk.scd:89-96`)
   - Neither `main.scd` (`state/volume.txt`) nor `desk.scd`
     (`state/desk-last.yaml`) creates the gitignored `state/` directory
     (`File.mkdir(root +/+ "state")`) before opening the file for writing.
     Without `config/local.yaml` (which lets `outside.py` create `state/`),
     both writes fail silently (`f.isOpen` is `false`).

4. **Mark ring-buffer capture races with live recording and async disk write** (`engine/main.scd:441-450`, `panel/server.py:209-225`)
   - `ringBuf.write(path, "wav", "int24")` runs asynchronously on `scsynth`'s
     NRT thread while `sdRing` (`BufWr.ar`) keeps overwriting `ringBuf` in
     place. `pos` is sampled *before* `b_write` begins, so by the time
     `b_write` finishes, `Phasor` has overwritten samples just past `pos`
     (which `unroll()` puts at the start of the clip -> audible splice/shift).
   - `/sd/marked` is sent immediately rather than in `ringBuf.write`'s
     completion action; `panel/server.py` guesses with `time.sleep(2)` and
     overwrites `path` non-atomically.

5. **Synchronous `pollSysVol` blocks `sclang`'s `SystemClock` twice a second** (`engine/main.scd:487-504`)
   - `sysVolCmd.unixCmdGetStdOut` blocks the single `sclang` interpreter
     thread every 0.5 s while spawning `/bin/sh` -> `pw-cli` -> `awk` ->
     `wpctl`. Any PipeWire stall > 150 ms delays note scheduling; a stall
     > 2 s trips the `scsynth` watchdog and mutes the speakers.

6. **Sub-band RMS detector averages stereo before squaring (misses out-of-phase 100–160 Hz energy) and sits between split Butterworth sections** (`engine/main.scd:173-191`)
   - Between 100 Hz (mono split) and 160 Hz (sub-RMS split), `(subLo[0] + subLo[1]) * 0.5`
     cancels out-of-phase stereo content.
   - Placing the `Q = 1.9319` high-pass section before `Compander` and the
     sub-RMS detector (and `Q = 0.7071` after) exposes both dynamics stages
     to a +1.25 dB resonant bump around 38–44 Hz that is not present at the
     output.

7. **Dead `ctx[\volReset]` helper left behind** (`engine/main.scd:387-391`)
   - `ctx[\volReset]` is never called anywhere (and if it were, it does not
     mark `volDirty = true`, so `state/volume.txt` would stay stale).

---

### Engine: Desk & Effects (`engine/desk.scd`, `dsp/SdSpring.dsp`)

8. **`sdDeskOut` saturation divides by `drive`, capping output at `−bus_drive` dBFS** (`engine/desk.scd:217`)
   - `(sig * drive).tanh / drive` caps output at −6 dBFS with default
     `bus_drive = 6 dB`, and makes loud parts *quieter* as drive increases
     (see Part 1 #2).

9. **HPF bypass crossfade on strips and master sweep causes sub-bass phase cancellation** (`engine/desk.scd:124-127, 214-217`)
   - Linearly crossfading dry signal with a 4th-order Butterworth HPF
     (`180°` phase shift at 21 Hz, ~90–140° across 30–60 Hz) during the 50 ms
     transition around 21 Hz produces a phase-cancellation dip/thump whenever
     a sweep or strip HPF engages/disengages.

10. **Buffer memory leak and 1.5 s blackout window in `setClips`** (`engine/desk.scd:476-490`)
    - Calling `setClips` a second time within 1.5 s sees `old = clips[which]`
      as `[]`, so every `Buffer` allocated by the first call is permanently
      leaked on `scsynth` when the first timer's `clipPaths[which] == paths`
      check fails.
    - Buffers rejected by the `numFrames > 9600 and: { numChannels == 1 }`
      filter are dropped without calling `.free`.
    - Setting `clips[which] = []` immediately creates a 1.5 s window where
      `micPlay`/`newsPlay` silently drop triggers.
    - Similarly, `tapeBufs` rejected for `numChannels != 2` (`desk.scd:268`)
      are discarded without `.do(_.free)`.

11. **Saving tuning while the conductor runs persists transient gesture values into `config/desk.yaml`** (`engine/desk.scd:439-453`)
    - `save` writes live `values[key]` for every parameter not in `noSave`,
      including conductor-driven sends, smeared `echo.time`, and `echo.fb`
      (e.g. `0.94` during wash-out/airlock). Also `File(presetPath, "w")` is
      written without checking `f.isOpen`.

12. **`/sd/desk/reset` leaves conductor `overrides` and `applied` desynchronized** (`engine/desk.scd:529-540`)
    - Resetting every dial does not clear `overrides` or `applied` in
      `conductor.scd`. Any previously overridden control stays locked out from
      the conductor, and resetting conductor-owned controls (`echo.fb`,
      sends, `echo.time`) overwrites the conductor's state without `applied`
      knowing.

13. **`/sd/release` kills the conductor's active throw or runaway whenever any client disconnects or switches tabs** (`engine/desk.scd:430-436`, `panel/server.py:325`, `panel/static/index.html:552`)
    - `release` zeroes *every* non-zero throw and `echo.runaway`, regardless of
      whether the user or the conductor activated it. Switching tabs on the
      phone or closing a browser tab interrupts an in-progress conductor throw
      or wash-out runaway (causing an audible stutter until the next step
      re-applies it).

14. **`sdTape` position jumps briefly on seek** (`engine/desk.scd:547-550, 573-576`)
    - `tapeSeek` is updated in `sclang` before `scsynth` processes `t_seek`,
      so any in-flight `/sd/tapepos` reply computes `(newTapeSeek + oldSweep) % tapeDur`.

15. **`SdSpring.dsp` high-chirp loop lacks a high-pass filter and mismatches its decay time; stale comments** (`dsp/SdSpring.dsp:6-8, 16, 25, 38-40`)
    - `high()` feeds full-range input (no high-pass at `fc`) into 200
      first-order allpasses (`a = -0.6`), mixing full-band downward-chirped
      energy into the tank.
    - `high()` uses `loopGain(td) * 0.95` calculated for loop duration `td`,
      not its actual duration (`td / 2.3` + 800 samples of allpass DC delay),
      so its decay does not match `decay` (and `* 0.95` caps its RT60 far
      below 8 s).
    - Comments invert the low-band dispersion physics (`a > 0` in `ap(K, a)`
      delays frequencies near `fc` *more* than low frequencies, per Välimäki
      et al., not "low frequencies more than high ones") and cite a
      non-existent path `engine/ext/SdSpring.sc` (actual: `dsp/SdSpring.sc`).

---

### Engine: Band, Riddim, Sequencer, Conductor & Clock

16. **`sdGrowl` hard-kills ghost tails early, causing audible clicks** (`engine/band.scd:106-109`)
    - The ghost envelope lasts `hold + 0.05 + 2.2 = hold + 2.25 s`, while the
      freeing `EnvGen` (`doneAction: 2`) ends at `hold + 0.3 + (ghost * 3.2) + 0.4`.
    - Whenever `0 < ghost < 0.5` (most ghost notes, since the 5-personality
      blend averages `ghost ≈ 0.26`), the synth is freed while `ring` is still
      audible.

17. **`sdBass` notes overlap instead of playing monophonically** (`engine/band.scd:53`)
    - At default `deep = 0.65`, release is 171 ms, so adjacent bass notes
      overlap at low frequencies, causing phase cancellation or +6 dB doubling
      on transitions. Similarly, `riddim.scd:339` (`\dur` merge) does not
      clamp merged durations, allowing notes > 16 steps to overlap the next
      downbeat.

18. **`r[\patterns][\bass]` is dead on generated riddims, corrupting marks and `/sd/dev/gen`** (`engine/riddim.scd:274, 371-397`, `engine/seq.scd:107-112, 154, 346-353`)
    - Generated riddims create `r[\patterns][\bass]` from `rb` (`q`) but
      exclusively play `r[\bassPhrases]` (created from `rp`).
    - `sendRiddim` strips `plan`/`bassPhrases` and sends `r[\patterns][\bass]`
      to the panel, so `marks/marks.jsonl` records the **wrong bass pattern**
      (verified in the existing mark: `"name": "... slide bass"` alongside a
      `pulse` pattern in `riddim.patterns.bass`).
    - `/sd/dev/gen` only checks the frequency bounds of `r[\patterns][\bass]`,
      never testing `r[\bassPhrases]`.

19. **Pending conductor `SystemClock.sched` callbacks fire *after* Stop / Skip / `cond_auto = 0`** (`engine/conductor.scd:298-335`)
    - `apply` and `\strike` schedule callbacks up to ~200 ms ahead via
      `SystemClock.sched(when, ...)` without checking whether the band is
      still running, `cond_auto` is still on, or the same riddim is still
      playing.
    - Pressing **STOP** while a step is in the 200 ms lookahead window clears
      `room_on = 0`, mutes, throws, and `echo.runaway`, and then the pending
      callback fires up to 200 ms later and turns **`room_on` back to `1`**
      (flipping the UI's big button back to STOP and leaving room tone
      playing) or leaves a mute/throw/runaway/sweep stuck on.

20. **Dragging character dials synchronously regenerates 60–90 full riddims per notch, risking audio stutter or watchdog mute** (`engine/clock.scd:82-96`)
    - `find.(now)` calls `layout.(day, tint, feel)` whenever `feel_slow`,
      `feel_sparse`, `feel_static`, `feel_restless`, or `feel_bass` crosses a
      0.05 step.
    - `layout` synchronously runs the full 8-bar boredom planner (40–60
      blocks of phrase copies, sorts, and renders) for all ~60–90 riddims in
      the day on `sclang`'s single `SystemClock` thread, even though only
      `bpm`/`bars` are needed for the timetable and only one riddim is
      playing. A fast slider drag can stall `sclang` long enough to drop notes
      or trigger the 2 s watchdog mute.

21. **Stopping and later starting on a newer riddim skips `sendRiddim`, saving the wrong riddim in marks** (`engine/seq.scd:115-126, 238-252`)
    - While stopped, `sendBand` (every 0.5 s) mutates `riddim` directly to
      follow the broadcast without calling `sendRiddim.()`.
    - When `start` subsequently calls `setRiddim`, `riddim[\seed] != r[\seed]`
      is `false` because `sendBand` already updated `riddim`, so
      `sendRiddim.()` is never called — leaving the panel's `riddim` dict
      stuck on an earlier riddim.

22. **Moving a character dial while playing double-triggers lookahead notes and clobbers manual `echo.time`** (`engine/seq.scd:123-124, 214-223`)
    - When `feel_sparse`, `feel_static`, `feel_restless`, or `feel_bass`
      changes, `tick` re-enters `setRiddim` and resets
      `nextStep = ((now - riddimStart) / stepDur).ceil`, rewinding past
      steps already scheduled within the 150 ms `lookahead` and scheduling
      them a second time (+6 dB double hits).
    - `setRiddim` also unconditionally calls `ctx[\deskSet].('echo.time', stepDur * 3)`
      and `tape_bpm`, overwriting manual overrides even when `cond_auto == 0`.

23. **Conductor calls `ctx[\schedule].(seq.now)` instead of using `riddimStart` from `seq.scd`** (`engine/conductor.scd:325`)
    - Because `seq.scd` schedules 150 ms ahead of `seq.now`, looking up
      `ctx[\schedule].(seq.now)[\start]` at a riddim boundary can pair the
      new riddim with the old riddim's `start` (or vice versa), and repeats a
      schedule lookup on every 16th note.

24. **Manual desk edits while `cond_auto == 0` are still captured as conductor `overrides`** (`engine/conductor.scd:369-378`)
    - `onManual` checks `owned.includes(key) and: { seq.running }` without
      checking `isAuto.()`. Touching dials while the conductor is off locks
      them in `overrides`, so re-enabling the conductor ignores them until
      "Give the desk back" is pressed.

25. **Conductor throws and runaway ignore simultaneous mutes / `plan[\off]`** (`engine/conductor.scd:158-186`)
    - `\throw` can target a voice muted by a simultaneous `\mute` gesture or
      removed by `plan[\off]` (since sends are post-mute, nothing is sent
      while the UI claims a throw is active).
    - `\runaway` feeds `snare.throw_echo` even during `\bassroom` (snare
      muted), running away on room tone alone.
    - `\sweep` jumps abruptly from 20 Hz to 60 Hz on its first step (`conductor.scd:259`).

26. **`/sd/dev/goto` uses the wrong `stepDur` when `offset != 0`** (`engine/seq.scd:364-367`)
    - Computes `pos` against the unshifted (`wallNow - offset`) riddim, then
      multiplies `bar` by the currently loaded (shifted) riddim's `stepDur`,
      landing on the wrong bar if tempos differ.

27. **Minor engine issues**
    - `engine/clock.scd:102`: `riddims.hand` allocates a fresh copy of the
      entire hand-riddim Event ~40 times/sec while `band_hand == 1`.
    - `engine/seq.scd:139-161`: `back` (chord attenuation) and `character`
      are computed *before* `crunch`/`deep`/`organic` wander drift is added.
    - `engine/seq.scd:101`: custom `json` serializer wraps strings with
      `.quote` without escaping embedded `"` or `\`.
    - `engine/riddim.scd:370`: passing-note growth (`e[3] < 0.8`) also raises
      intentional quiet velocity accents in `pulse` style (`0.75`, `0.7`).
    - `engine/clock.scd:42` & `engine/conductor.scd:46`: `tzOffset` is read
      once at startup (disagreeing with `outside.py`'s DST-aware `day_number()`
      by 1 hour across DST changes; already noted in `STATE.md`).

---

### Panel, Outside Inputs & Stream Relay (`panel/*.py`)

28. **Cross-site WebSocket / localhost CSRF can unlock calibration and drive the subwoofer** (`panel/server.py:308-327, 569-571`)
    - The panel binds `127.0.0.1:8460` (for `tailscale serve`) and never
      validates the `Origin` header on `/ws`, `POST /api/calibration`,
      `POST /api/record`, or `DELETE /api/recordings`.
    - Because browsers do not enforce CORS on WebSocket handshakes, any
      untrusted webpage open in Eli's desktop browser can connect to
      `ws://127.0.0.1:8460/ws`, send `unlock: true`, `speakers: true`,
      `volume: 0`, and fire a 20 Hz bypass calibration tone into the bridged
      subwoofer (or wipe recordings/calibration).

29. **`stream_proxy` blocks the `asyncio` event loop with a synchronous `tailscale` subprocess on every request** (`panel/server.py:467`)
    - Calls `tailscale_ip()` (synchronous `subprocess.run`) on every
      `/stream.mp3` connection instead of reusing `host` resolved at startup.
      Also crashes with 500 if Tailscale briefly fails.

30. **`save_mark` blocks the event loop with `git` subprocesses and collides within the same second** (`panel/server.py:173-206`)
    - `git_commit()` runs two synchronous `subprocess.run` calls inside the
      WebSocket handler.
    - `mark_id` uses 1-second resolution (`%Y%m%d-%H%M%S`), so marking twice
      in one second overwrites the same WAV while `unroll()` is processing it.

31. **Timed-out child processes are never killed (orphan `ffmpeg` / 350 MB `news_tts.py` leaks)** (`panel/outside.py:234, 276, 290`, `panel/server.py:362`)
    - `asyncio.wait_for(proc.wait(), ...)` and `asyncio.wait_for(proc.communicate(), ...)`
      cancel the coroutine on `TimeoutError` without calling `proc.kill()` and
      `await proc.wait()`. In `take_recording`, a partial `rec-*.wav` is also
      left behind on timeout.

32. **`news_loop` wipes all working headlines on a single transient `library_cmd` error** (`panel/outside.py:287-298`)
    - `proc.returncode` is never checked. If `library_cmd` fails and prints
      nothing, `titles` is empty and `news_loop` deletes all existing
      `news-*.wav` files and leaves headlines empty for an hour.

33. **Hourly `lean_loop` bugs at 4:00 AM, on failed fetches, and in `solar_ref` decay** (`panel/outside.py:135-140, 165-182`, `panel/server.py:421`)
    - After 4:00 AM, `lean_loop` pops `warm` and `light` but leaves
      yesterday's daily `ex`/`med`/`f` pushes in `density`/`wetness`/`tension`
      for up to an hour, and drops the colour tint until the next hourly tick.
    - Setting `last = time.time()` *before* fetching means a transient fetch
      failure waits a full hour to retry.
    - `solar_ref` is multiplied by `0.98` every hour (including overnight),
      giving a ~34-hour half-life rather than tracking "the most seen in an
      hour" (`spec.md` §16).
    - When the engine restarts, `alive_ticker()` resends `/sd/desk/hello` and
      clips, but does **not** immediately resend `lean_*` (up to 30 s gap).

34. **Concurrent recording uploads collide on 1-second timestamp filenames** (`panel/outside.py:225-236`)
    - Two `/api/record` requests in the same second share `.in-<stamp>` and
      `rec-<stamp>.wav`; the first `finally` block deletes `.in-<stamp>` while
      the second `ffmpeg` is reading it.

35. **`on_spec` broadcasts ~7 full snapshots on connect/restart, and `on_strips` is vulnerable to UDP reordering** (`panel/server.py:122-136`)
    - `desk.scd` sends `/sd/spec` in ~7 chunks of 30 parameters; `on_spec`
      broadcasts a full `snapshot()` per chunk, triggering ~7 full DOM
      rebuilds in `index.html`.
    - If `/sd/strips` arrives after `/sd/spec` on a strip-layout change,
      `on_strips` wipes `spec` and the panel silently drops all `/sd/p`
      commands (`if k in spec`).

36. **`watcher()` `sink_id` and `wpctl` parsing fragility** (`panel/server.py:351-356, 398-405`)
    - `sink_id` does not filter `obj.get("type") == "PipeWire:Interface:Node"`.
    - If `wpctl get-volume` prints non-numeric output, `float(parts[1])`
      raises `ValueError` and skips the `/sd/yielding` refresh for that cycle.

37. **`stream_relay.py` misses `BrokenPipeError` and has no write timeout on stalled mobile sockets** (`panel/stream_relay.py:60-72`)
    - `except (ConnectionResetError, asyncio.CancelledError)` does not catch
      `BrokenPipeError`/`OSError`, logging unhandled tracebacks on abrupt
      disconnects.
    - `await resp.write(chunk)` has no timeout, so a half-open mobile TCP
      socket stalls its handler until OS TCP timeout. New listeners also join
      at arbitrary 2048-byte boundaries (mid-MP3 frame).

38. **Stale header written on every calibration save** (`panel/server.py:37-38`, `config/calibration.yaml:4-5`)
    - `CAL_HEADER` writes `# Nothing reads lowest_usable_hz or port_tuning_hz automatically yet.`,
      even though `engine/main.scd:268` reads `lowest_usable_hz`.

---

### Frontend (`panel/static/index.html`)

39. **Stop button text contradicts actual behavior** (`panel/static/index.html:758`)
    - Displays *"Stop takes down the band, the tape and the room tone, and
      puts the speaker volume back to its quiet start"*, even though Stop
      leaves speaker volume unchanged (commit `1a89157`).

40. **Hold buttons flap on iOS Chrome and break on multi-touch; `unlock` leaks timers** (`panel/static/index.html:587-596, 845-856`)
    - `hold()` does not track `pointerId` (a second touch re-fires `down()`
      and either release ends the hold) and lacks a non-passive `touchstart`
      `preventDefault()`, which on iOS WebKit allows gesture recognition to
      fire `pointercancel` ~50 ms after press — matching the ~50 ms hold
      flapping noted in `STATE.md`.
    - `unlock`'s `pointerdown` starts a new `setInterval` without clearing an
      existing `holdT`, leaking an interval on double/multi-touch.

41. **`MediaRecorder` errors leave the microphone active and the Record button permanently stuck** (`panel/static/index.html:775-791`)
    - No `try/catch` around `new MediaRecorder(...)` / `rec.start()` and no
      `rec.onerror` handler. If either fails, `stream` tracks are never
      stopped and `recState` remains stuck in `'asking'` or `'on'`.

42. **Audio reconnect timers stack when toggling stream rapidly** (`panel/static/index.html:538-539`)
    - `error` and `ended` schedule `setTimeout(() => wantAudio && audioOn(true), 2000)`
      without storing/clearing the timer handle, so toggling stream off and
      back on within 2 s causes duplicate reconnects.

43. **Dead `reg('band_hand', ...)` wiped by `build()`** (`panel/static/index.html:617, 797`)
    - `reg('band_hand', () => renderTape())` runs once at load, then `build()`
      deletes every key in `ctls` on the first `state` message. (Currently
      masked because `renderDesk` always calls `renderTape()`.)

44. **Minor UI issues** (`panel/static/index.html`)
    - `dragging[id]` / `drag` flags stay `true` forever if `input` fires
      without a matching `change` (e.g. tab switch mid-drag).
    - `chamber.time` uses unit `'x'` instead of `'s'` (line 701).
    - Volume displays `'off'` at `<= -60 dB`, while the engine only mutes at
      `<= -80 dB` (lines 468, 472, 477, 482 vs `main.scd:117`).
    - `castTxt` rounds small skip offsets to `"0 minutes from the broadcast"`
      (line 728), and `silentTxt` still points users to the Dub tab for the
      band (line 510).

---

### Scripts (`scripts/*`)

45. **`check-safety.py` misses 4 strips, misses Bug 2, and leaks temp dirs** (`scripts/check-safety.py:77, 196-197, 245-248, 318-320`)
    - `STRIPS` omits `growl`, `mid`, `mic`, and `news`, so those strips are
      never stress-tested or reset.
    - `sysvol_20` is only tested with `vol == CEIL` (`0 dB`), missing the
      broken upward compensation when `vol < CEIL` (Bug 2).
    - `tempfile.mkdtemp()` directory is never removed; `i_sync = next(...)`
      raises `StopIteration` if no sync tone is captured.

46. **`render.py` doesn't normalize engine mode or clean up on error** (`scripts/render.py:45-60`)
    - Starts `/sd/band play` without ensuring `cond_auto = 1`,
      `band_hand = 0`, and `unhold`, and lacks `try/finally` to stop the band
      and reset `/sd/dev/clock` if capture fails.
    - Uses a fixed `atrim=start=1.5` rather than syncing to onset, producing
      a file ~`seconds + 1` long instead of `seconds`.

---

### Found by the browser port (2026-12-26)

47. **FIXED. The conductor lost gestures, the wash and the airlock among them** (`engine/conductor.scd`, "Gestures that cause each other")
    - `out = out.reject { ... }` turned the script from a List into an
      Array: in sclang `List.reject` answers an Array, with room for as
      many items as the List had, rounded up to a power of two. Everything
      after it (`out.addAll(more)`, `out.addAll(vis)`, the wash, the
      airlock) adds in place while there is room and then adds nothing,
      because `Array.add` on a full array answers a new one and nobody
      kept it.
    - Only with `x_causal` on, which Eli's `e1` has. Whatever was added
      last went first: the airlock, the wash, the visitors' reveals, the
      ghosts.
    - Measured on 2026-12-26's day with `spacedub-cli lost`: at `e1` as
      saved, 7 of 91 riddims had no wash-out or no airlock gesture. With
      the visitors at 50%, 27 riddims lost gestures and 661 of 3,373
      reveals never happened; the riddim that was playing when this was
      found had lost every one of its reveals.
    - Found because one of eleven dumps had exactly 256 gestures.
    - Fix: `.asList` after the `reject`. The Rust port has the same
      scripts either way: `SC_ARRAY_QUIRK` in
      `web/crates/spacedub-core/src/music/conductor.rs` writes them the
      old way, for reading an old mark.

### Found while building builds and drops (2026-12-28)

48. **FIXED. A strip the conductor had pulled down stayed down when the conductor was switched off** (`engine/conductor.scd`, `cond_auto`; `controller.rs`, `Func::CondAuto`)
    - The conductor's own gain on a strip (`ride`: a ghost throw takes a
      voice's dry sound out, a receding pulls it back) was put back to 0
      on Stop and on Reset, and when the conductor was switched off only
      if it had also borrowed a control. Switched off in the middle of a
      ghost throw with nothing borrowed, the voice stayed 60 dB down, and
      `ride` has no fader on the panel to bring it back with.
    - The breath before a drop (`x_drop_gap`) uses the same control on the
      three returns, where it would have left the echo, the spring and
      the chamber silent. Found by asking what would happen there.
    - Fix: switching the conductor off sets every ride to 0, in both
      engines. `tests/drops.rs` switches it off in the middle of a breath.

49. **FIXED. The clap was 3 dB quieter in SuperCollider than in the browser** (`engine/band.scd`, `sdClap`)
    - `Balance2` is equal power: with the clap in the middle each side is
      3 dB down. The browser engine's port had the middle at full level,
      and that is the level `tests/house.rs` set the clap against the
      snare by.
    - Found by comparing the build's roll on the two engines, each on the
      snare's strip alone: every band the clap is in was 2.3 to 3.0 dB
      lower in SuperCollider, in the roll and in the plain backbeat after
      it. With the clap off the two agreed.
    - Fix: `Balance2` at a level of the square root of two, and the
      browser engine's clap now pans by the same law (it only ever played
      in the middle before). Measured again: within 0.4 dB in every band.
    - Every preset with a clap is 3 dB louder on it in SuperCollider than
      it was. Not heard.

50. **FIXED. The browser engine cut snare notes short** (`dsp/band.rs`, the pools)
    - It had six snare voices, and when all were sounding a new note took
      the oldest one's place. A roll into the echo (`x_stutter`) over
      ghost notes and a backbeat is more than six.
    - Found because five of eight presets rendered differently once the
      pool was made larger for the build's roll, with every new dial at
      0, and to the same samples again with it at six.
    - Fix: ten snares, eight claps, four sweeps.

51. **FIXED. The bass layer took level away from the bass** (`engine/band.scd`, `sdHouseBass`; `dsp/band.rs`, `HouseBass`)
    - The layer (`x_bass_layer`) is high-passed twice at 85 Hz so that
      the sub stays the body's. Two second-order high-passes turn what
      is near their corner half a turn ahead, and the layer's lowest
      octave is where the body's own second harmonic is: the two were
      in opposition, and the sum was less than the body alone.
    - Found by measuring, as `JUNGLE_DNB_PLAN.md` asked before leaning on
      the reese: the bass, its character and the layer alone, 70 to
      160 Hz. On `deep house` the organ at 100% took 2.4 dB off, the
      pluck 1.4 and the reese 1.5; on `dub plate` 0.2 dB at 30%.
    - Fix: the layer is turned over (its polarity), in both engines. The
      band now rises with the dial on every preset and kind measured
      (`deep house`, organ at 100%: 2.3 dB up, where it was 2.4 down),
      35 to 70 Hz does not move, and SuperCollider measures within
      0.1 dB of the browser engine. `tests/jungle.rs` holds it.
    - Every preset with the layer up has a little more from 70 to 160 Hz
      than it had (`deep house`, `tech house`, `piano house`, `club 128`,
      `ukg bounce` and others). Not heard. The limits hold with it.

52. **FIXED. The skank's chop was a click in front of the kick** (`engine/seq.scd`, `playStep`; `music/seq.rs`)

    Found from Eli's mark of 2026-12-29, 12:43, on a steppers riddim of
    `dub plate` ("a weird little click right in front of the main kick,
    on some beats"). The drums are played late by the riddim's lag and
    the skank is not, and Shared pocket moved the skank earlier still:
    where a kick shared the skank's step (a steppers, four on the floor,
    a kick version with a hit on two or four) the chop was 10 to 14 ms
    ahead of the kick and was heard as a click on its front. The chop is
    now sent at the kick's moment on a step where a kick plays, in both
    engines. `docs/NEW_GROUND_PLAN.md`, section 4.9, has the diagnosis;
    `tests/ground6.rs`, `the_skank_goes_with_the_kick`, counts it.

53. **FIXED before it was heard. A preset loaded with the tempo lift up left a control of the conductor's behind** (`engine/seq.scd`, `tick`; `music/seq.rs`, `seq_tick`)

    New with the tempo lift (`x_lift`) and found by `tests/swap.rs` the
    day it was built. The map from a step to its time was worked out
    again inside a step, so on the tick after a preset load the first
    step was sent by the old map and the rest by the new, all at once
    and late; a move of the conductor's that was given back at once then
    landed before the one it should have followed, and the kick's
    high-pass stayed at 260 Hz. The map is refreshed at the top of every
    tick.

## The review of 2026-12-29 (after the new-ground plan, More bass and the board)

Six readers went through the day's work, one each for the sequencer, the
conductor, the voices, the desk, the pages and the presets, and Eli's mark
of 15:11 found one more. None of them found anything that reaches the sub.
What was a bug is below; what was left is at the end.

54. **FIXED. Every clip of a Mark was thirty seconds of nothing** (`engine/desk.scd`, `sdRingMod`; `engine/main.scd`, `sdRing`)
    - The ring modulator (batch 7, in `main` at 14:38) was given the name
      of the synth that keeps the last thirty seconds for a Mark. The
      later definition took the earlier one's place, so the Mark's synth
      was a second ring modulator on bus 0 at 0%, which pauses itself, and
      the buffer was never written.
    - Found from his mark of 15:11 ("a weird half second silence"): its
      clip is digital silence from end to end. The mark of 12:43 has sound.
    - Fix: the modulator is `sdRingMod`. On the dev engine a Mark's clip
      peaks at -3.7 dBFS with the band playing.
    - The silence he heard could not be looked at for that reason. The
      script of that riddim has nothing at those bars that takes the whole
      band out (a ghost on the skank alone, three quarters of a second),
      and no log has a fault: the kitchen's stream is the likelier cause.

55. **FIXED before it was heard. A dial of time moved under a riddim left drums cut or the sweep up** (`engine/seq.scd`, `tick`; `engine/conductor.scd`, the `\remap` hook; `music/seq.rs`, `music/conductor.rs`)
    - A sibling of 53. The map from a step to its time changes when
      `x_lift` or `x_rit` is moved by hand, and with the lift up when any
      dial moves the main drop (Density, Wetness, Tension, a visitor's).
      The conductor's moves already on their way were timed by the old
      map and landed after the next step's, which the conductor then
      believed.
    - `tests/swap.rs`, `a_dial_of_time_moved_and_put_back_leaves_nothing_behind`:
      with the fix out, the lift moved and put back on `dub plate` left
      the kick, snare, hat and four more strips cut, and `bus_sweep` at
      86 Hz, half a minute on.
    - Fix: a map that has changed under the same riddim drops the moves
      on their way (a Build & drop in hand stays), and where the new map
      puts the next step later the band waits for it and does not play
      steps a second time.

56. **FIXED. A borrowed control stayed the conductor's after a preset load** (`engine/conductor.scd`, `onReset`; `music/conductor.rs`, `cond_on_reset`)
    - Older than today. A control the conductor had at the moment of a
      load or a reset (a strip's high-pass mid sweep, the chamber's time
      in a version) that the new preset never borrows stayed in its list.
      The station then never moved that dial, and a hand on it was
      counted as taking it from the conductor.
    - Fix: the list is emptied on a reset; the next step fills it.

57. **FIXED. The first sixteenth of every riddim was never played** (`engine/seq.scd`, `tick`; `music/seq.rs`, `seq_tick`)
    - Older than today. A riddim is only seen to have begun on the first
      tick after its start, and its next step was counted up from "now":
      step 1. The kick and the bass on the one of the first bar, and the
      conductor's move for it, were skipped at every change of riddim
      that was not a Start.
    - Fix: counted from "now" less what a step may be late (30 ms), as
      the next lines of the tick already allow. Not heard.

58. **FIXED. Under the boom bap every 808 had the kick's weight on its front** (`engine/seq.scd`, `kickHere`; `music/seq.rs`)
    - New with the 808. The test for "a kick is written here" answered
      yes on every step of the boom bap, where the kick goes with the
      bass: on the first only of notes a sixteenth apart, and not on a
      step the backbeat has. The later notes of a run had the heavy front
      (2.5 times the body, over a quarter of a second) with no kick
      written, which is what the light front was made to remove. Off the
      break, a kick that a half-time drop takes out counted too.
    - Fix: the test is the break's own rule for the kick. `sc_perf_73`
      (`chill hip hop`, the 808 at 50%) moved: eight notes now have the
      light front.

59. **FIXED. With the conductor off, the slowing ended early and the band came back at tempo** (`engine/seq.scd`, `warpFor`; `music/seq.rs`, `warp_for`)
    - New with `x_rit`. The slowing ends where the wash has every voice
      out, and the wash is the conductor's: with it off the whole band
      played on at full tempo for one to two bars after slowing to 70%.
    - Fix: with the conductor off the slowing runs into the airlock.

60. **FIXED. Chorus, the ring modulator and the tunnel took 160 Hz out of what they were on, between 0 and 5% of the dial** (`engine/desk.scd`; `dsp/desk.rs`)
    - Each mixes the strip with itself split in two at 160 Hz (200 for
      the ring) and put together, by the dial's first twentieth. The two
      are half a turn apart at the crossover, and half and half they
      cancel there: a null at 2.5%, 6 dB down from 105 to 245 Hz. The
      station mixes these dials by the riddim, so a turn between a preset
      at 0 and one at 20% could hold a riddim there. (The tunnel's is
      older than today.)
    - Fix: all of the split as soon as the dial is off nought (by 0.06%).
      At 5% and over nothing has changed. Not measured, by the arithmetic.

61. **FIXED. `dancehall` never played its hook** (`config/presets/dancehall.yaml`)
    - The horn's dial was at 50% and the melodica's at 0, and the hook
      and its answer are only let in with the melodica. Melodica 45%
      (as `ukg bounce` has beside a horn at 50%). `sc_dump_49` moved.
      Not heard.

62. **FIXED. Totally random dealt Grime in A and B as a dial** (`engine/desk.scd`; `controller.rs`, `deal_dial`)
    - It is a switch. Dealt between 15 and 50% the page showed it on and
      the engines had it off, and it came up in more than half the deals.

63. **FIXED. Small things in the reporting and the board**
    - SuperCollider's strip meters read a short hit up to 20 dB under the
      browser's: a level with a 0.3 s fall, read ten times a second. It
      is now the peak of the tenth of a second before
      (`engine/desk.scd`, `sdStrip`).
    - The meter's reply waited on a second reply from the server and
      could be sent twice or not at all; the six numbers go at once
      again, with the strips' levels as last read (`engine/main.scd`).
    - The board's OUTPUT selector chose from a key or the wheel while it
      had the focus, and "Speakers" is its first choice: it answers a
      press only. It also holds what was chosen for three seconds and no
      longer shows the old output until the engine answers.
    - Two short pulls on a knob counted as a double click and put it
      back to the preset. The dots on what is in the hand went out for
      good after a reconnect. Lamps were left off the board when the
      page's list came before its values. The step lamps counted from
      the moment the board was opened. The board redrew sixty times a
      second while shut, on phones too.
    - "Keep playing with the screen locked" took the board's spectrum
      away until a reload (`web/app/bridge.js`).
    - The panel sent `board.js` with no word on caching, beside a page
      that is never kept: a new page could run an old board
      (`panel/server.py`). `/board` is kept for offline (`web/app/sw.js`).
    - The key shown while stopped was worked out from the last riddim
      played (`sendBand`, both engines).
    - The square's level envelope was read once a control block in
      SuperCollider (`Select.kr`), and the wobble's answer came up seven
      times slower in the browser than there (`dsp/band.rs`).
    - The flanger's loop ran through denormals as it died away in the
      browser (`dsp/desk.rs`).
    - `web/test/browser.mjs`: "a preset loads" could not fail (`|| true`),
      and the level after Start failed when the run began in an airlock.
      `tests/ground5.rs` read presets saved on this machine.
      `scripts/make-preset.py` would write over a preset, his four among
      them.

64. **FIXED. The band stopped for a second or two after a character dial was moved** (`engine/clock.scd`, `find`; SuperCollider only)
    - Eli, 2026-12-29, on `ukg bounce`: "i'm getting marked pauses in the
      music when i adjust off the one, odd cycles, tempo lift- is this
      expected?"
    - Off the one and Odd cycles are character dials: when one comes to
      rest the day's riddims are written again (some three hundred of
      them). That was done in one go on the thread that plays the notes,
      which it held for 1.3 to 2.2 seconds; every step due in that time
      was left out as late, and the band stopped for as long. The dev
      engine's capture had 1.0 to 2.2 s of nothing after each of four
      moves.
    - While the band plays the new day is now dealt behind it, a riddim
      at a time, with each wait taken to a few milliseconds past the real
      clock; the old day plays until the new one is whole (about two
      seconds after the dial rests) and is then swapped in. With the band
      stopped the day is dealt at once, as it was, so a dump asked for
      after a dial is the new day's. The same four moves leave no gap and
      the tick is never 30 ms behind.
    - A first try waited 2 ms after each riddim. A riddim takes longer
      than that to write, so the routine was always the most overdue
      thing on the clock and ran ahead of every tick: the band fell 0.85
      s behind and still dropped out.
    - Not the tempo map, which was the first suspect (the lift was at
      55%): the gaps are there with the lift at 0. The browser engine
      deals a day in a few milliseconds and has no gap
      (`tests/keepplace.rs`).
    - **The clip of his mark at 17:06 is not this.** The same thirteen
      quiet seconds come out of the browser engine at that moment with
      the mark's dials and nothing moved: it is the script's outro on
      that track (the bass out from bar 120, the kick from 128, the wash
      from 136). Whether sixteen bars without the bass is too long an
      ending is a question for him (`docs/LISTENING.md`).
    - Tempo lift is a dial of time and not a character dial: moving it
      moves the map under the band, which can still jump or wait a beat
      or two (53, 55, and the dial's own line on the page). Not changed.

65. **FIXED. The board's strip meters stood at nought** (`engine/desk.scd`, `sdStrip`; SuperCollider only; found by another session reading the code)
    - Since the review's commit of 15:44 (63), on any engine started
      after it. The reading was latched by an audio-rate impulse one
      sample long, read once a control block of 64 samples: the latch
      fired only if the impulse fell on that sample, which it did not.
    - The trigger is at control rate now, and the peak is put back to the
      signal one sample after the block's reading is taken. On the dev
      engine the kick's strip read above nought in 359 of 400 readings
      over forty seconds of `ukg bounce`, and every strip that played had
      a level. Nothing in the signal path.

**Left, for his ear or for another day:**

- Footwork in threes on a swung riddim: the hits that fall inside an odd
  sixteenth take the riddim's swing and the others do not, so the threes
  are uneven (`x_break_kind` at the top of the second set, not at double
  time). The code's own note says the threes have nothing to lean; which
  is meant is a matter of the sound.
- Mixolydian with house chords and the piano up plays a half-diminished
  chord on its third degree in about one block in five. Dorian and
  Phrygian have always had the like.
- Mono bass cuts the last note of the echo's two-bar figure
  (`x_echo_bass`) against the plan's next bar, two steps early.
- A pad, a drone or a sigh that runs into the slowing ends by the length
  of the step it began on, up to 0.6 s early.
- The browser's reese steps its level once every 64 samples, and the
  wobble's score moves it further in a step than anything did before.
- With the conductor switched off in mid gesture, a cut, a throw or a
  runaway stays where it had them (each has a control on the page).
- The engine's lamp on the board turns the engine on or off with one
  press. It asks first only when something is playing.
- `scripts/dev-compare.py` waits a fixed four seconds for its capture
  and has the time zone written in.
- SuperCollider's siren has more under 160 Hz than the browser's (found
  2026-12-30 with `scripts/dev-voices.py`, a note at a time): -60 dB
  against -106 on a sweep, and with two notes in turn -44 against -61,
  with peaks 7.6 dB higher. `Pulse` and `Saw` there are made from
  impulses and thump when their pitch jumps; the browser's are not. The
  siren's strip has a high-pass at 300 Hz, so little of it reaches the
  mix. The newer siren (the only one since 2026-12-30) has its own high-passes and is
  the same in both. Not changed: it is the old voice in both engines.
- `web/test/browser.mjs`'s check that the board lights a recording's
  key failed in two runs of five on 2026-12-30 (it was one in three).
  It was the test: Chrome's fake microphone beeps with quiet between,
  a piece is cut from anywhere in the recording, and one from the quiet
  lights nothing. The check asks for up to four pieces now (three runs
  of three passed).

## Found by the critique of the creative batch (2026-12-31, night)

`MORE_CREATIVE_SOUNDS.md`, sections 13 and 14. All in both engines.

- The voice as a synth (`x_mic_synth`) took every note of the lead at
  any value over 0, so `techno` and `halftime` never played the leads
  saved beside it where there were recordings. The dial is a share of
  thirty-two-bar stretches now.
- The singing drums, the vocoder as an instrument and the listening
  effects heard the drums ahead of their strips, so a drum the
  conductor had cut or faded still rang them through a drop, a sit-out
  and a spotlight. Each strip now says how open it is.
- The listening effects' ring modulator had 24 dB an octave of
  high-pass after it where the ring modulator itself has 48.
- The glitch catch's rising repeats read past the slice into what was
  written during the catch.
- The ping-pong faded the second echo head out with the first.

## A borrowed dial taken for the hand's (2027-01-01)

Found by `swap::a_swap_leaves_the_desk_where_the_new_preset_has_it` once
the presets had the wildcard. The conductor raises a dial for a gesture
(a plot twist's acts: the chopped space, the singing drums). If the
track's lean was worked out again in that time (a hand on any dial it
depends on, a preset loaded), `centre` read the dial where the gesture
had it and not where it rests, so a dial at 0 was "up": the wander gave
it a place, and it stayed there for the rest of the track. Both engines
had it. Fixed in `centre` (`music/lean.rs`) and `leanCentre`
(`engine/desk.scd`).


## The sweep of 2027-01-01

Eli: "please do a wide and deep bug sweep and fix anything you find".
Six readers, one each for the note generators, the conductor, the
sound, the panel, the browser version and the tooling, and the extended
tier run. Fixed, in both engines where both had it:

**The music**

- **A preset loaded was remembered as if a hand had set every dial**
  (`preset_load`, `loadPreset`), so where that preset was the one
  loaded a change to its file was not heard: the old numbers came back
  over the new file at every start, in the browser after every push,
  until the preset was chosen again. A load now forgets what the hand
  left; only what is moved after it is kept over the file.
  `swap::a_preset_changed_since_it_was_loaded_is_heard_at_the_next_start`.
  (A `state/desk-last.yaml` or a browser from before the fix still has
  every dial: choose the preset once.)
- **Numbers from `hash` that went together.** `hash` is a straight line
  in its salt, so a second number beside a first that is under a
  threshold has only part of its range. The wandering clap at 0.3 never
  took the clap away (always "half hands, half machine"); no track had
  two of the now-and-then clap, shaker and clave, and the clave's draw
  was the wandering clap's; a glitch catch was in two of its four ways
  and always on the last beat; the evolving cell never flipped a note
  to the flat second and never ratcheted a flipped one; a tape snag was
  always on the ninth or tenth sixteenth, 1.8 to 1.9 semitones deep,
  in runs three bars apart; the collage's ratchet was always four hits
  and its droop always 5 to 6 semitones; the lead's sparks and its
  ostinato kept to part of their figures, three bars in a cycle; the
  voice as an instrument with the conductor off came in a cycle of
  three phrases. Those draws are `hashM` / `hash_m` now, which mixes
  its three numbers first. Not changed, because it moves the kicks of
  presets he has heard: `x_kick_ver`'s two thirds (salts 91 and 92).
- **Under an exotic scale the hook ended on the fourth or the tritone**
  a third of the time (`motifOf` took the fourth place of the five for
  the fifth), and a grace note came from under the note, up to an
  octave (`stepUp` looked in the riddim's own five).
- **Stop in a plot twist's act** left the chopped space, the ping-pong
  or the resonator at the track's place and not the preset's, as the
  hand's from then on (the lean let go before the conductor gave back).
  `swap::stop_in_a_plot_twist_leaves_the_borrowed_dials_at_the_presets`.
- **For a sixth of a second after the conductor gives a dial back** the
  desk still has the gesture's value: a Save in that time wrote it into
  the preset (a kick's high-pass at 260 Hz), a lean worked out then took
  it for the hand's, and the station setting the dial was overwritten
  when the old value landed.
- **A headline moved into a drop that lay in the wash** was spoken in
  the wash.
- **Browser only: after a pause or a sleep** the conductor's moves
  already on their way landed after the new place's first and stayed
  (a filter up, a strip muted, about one resume in five); and where the
  browser did not say the sound had stopped, the band played behind
  the broadcast until its riddim ended.

**The panel**

- **Start pressed while the engine was up but had not named its band**
  left the page on STARTING, with Stop and the power button dead, until
  the panel was restarted (`show_with_power` never cleared `busy`).
- Start or Stop on a page that had lost the panel said "Done" and sent
  nothing.
- The A/B page kept every clip it had decoded (a long sitting ended
  with the tab thrown away) and played the old sound of a question
  rendered again; Enter twice wrote two answers.
- The panel said the engine holds 24 recordings and the engine keeps
  16: with more than 16 the play key played a neighbour.
- A panel stopped while converting a recording left half a file on the
  list; the stream through the panel said 200 with nothing in it when
  the relay was down; `x_tight_drops`, a switch, was not marked `snap`.

**The browser version**: a full disk left Record, Bring in files and
Mark waiting for ever (no `onabort`); headlines saved while the speech
was busy were not spoken; a preset file named `e1` brought in took the
starting tuning's place for good; a recording with a sample that is no
number stopped every later load of recordings.

**The tooling**

- `scripts/ab.py`: two writers of the queue at once lost one's work or
  gave two questions one id (a lock now); a file with one bad question
  queued the ones before it and stopped (all checked first now); a
  question rendered again took the first clip's seconds for its length;
  a question copied from the queue kept `retired`; B and C the same as
  each other were queued; it exited 0 with questions left out.
- `spacedub-cli` took a dial that does not exist, a value that is no
  number and a flag it does not know, and rendered something else.
  It ends with a message now, and so do `set-preset.py` and
  `make-preset.py` for a key that is no dial.
- `scripts/test.sh NAME` passed when no test had that name;
  `check-dials.py` compared against a binary that might be older than
  the table; `dev-engine.sh` looked for its engine by words that were
  also in the command line of the shell asking; the safety tier played
  the starting tuning under the name "random"; `.claude/` was not
  ignored.
- `ground5::the_hiss_and_the_crackle...` (extended) had not been told
  of `berlin ghost`.

Found and left, with why, in `STATE.md`.

**Later the same day**, at his word, four of those left:

- **The kick's versions** (`x_kick_ver`): whether a third has another
  kick was `hash(seed, ver, 91)` and which of the four was
  `hash(seed, 1, 92)`, a fixed distance from it. With the first under
  the dial the second had a sliver of its range: at 20% the middle
  third was one variation on 97% of the tracks that had any. The
  second (and the last third's) is `hashM` / `hash_m`.
- **The subject on the locked styles** (`x_subject`, Bass style 6 and
  up): a chapter makes two notes softer and shorter, and the next
  block's "a passing note that has stayed grows" lifted anything under
  0.8 by 0.15, so the soft half was gone after one block of eight
  bars. Those two notes are kept out of that rule for the chapter.
- **The panel under another site's name** (DNS rebinding): a GET was
  answered whatever `Host` said, so a page of a site that had pointed
  its name at this machine could read the state, the marks and the
  A/B answers. `same_origin` refuses a name that is not the machine's.
- **`scripts/post-fixtures.py`** went on to the next case after one
  the engine had not answered in 45 seconds, and the late answer was
  that next case's fixture.
