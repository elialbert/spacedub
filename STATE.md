# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

**Milestone 0 is done** (2026-12-26). Eli confirmed the phone stream, tones
on the sub, the volume-key compensation, D1 on the sub, and Yield with
Spotify playing.

**Next: milestone 1, desk and effects** (`spec.md` sections 5 and 13). Done
when dubbing a record by hand from the phone, on the speakers, sounds like
dub to Eli.

## What is running

Three systemd user services: `spacedub-engine`, `spacedub-stream`,
`spacedub-panel`. The speakers are linked. The engine is silent until a
tone is started from the Calibrate tab and starts at -40 dB.

- Panel: `http://<tailscale address>:8460/` (`tailscale ip -4`)
- Stream: `http://<tailscale address>:8461/stream.mp3`
- Logs: `journalctl --user -u spacedub-engine -f`. The panel logs every
  command the phone sends.

Restarting the engine service is safe at any time: it comes back silent.

## Settled at milestone 0

- Subsonic filter: 6th-order Butterworth at 35 Hz. Port tuning unknown, so
  never lower it. **Lowest bass root: D1 (36.7 Hz).**
- Speaker ceiling -6 dB, referenced to system volume 76%. Eli found that
  level "good, not too loud". Raising it is his call.
- The engine cancels out the system volume keys.
- The sub audibly plays mids. A crossover is wanted eventually
  (`spec.md` section 15). Until then keep desk returns and mids clean.
- Everything else: `config/calibration.yaml`.

## Milestone 1, suggested order

1. **Tape in.** Play a file into the desk. The reference track is at
   `reference/01 - 192000 (Jungle Fresh).flac` (Spacemonkeyz vs. Gorillaz,
   5:28, 44.1 kHz, gitignored). It needs resampling to 48 kHz. Start with
   the stereo file; `demucs` is not installed (`uv tool install demucs`, a
   few GB) and the 4-stem split can follow once the desk works.
2. **Strips.** Fader, mute, sweepable high-pass, three sends, writing to the
   mix bus the master already reads (`mixBus` in `engine/main.scd`).
3. **Tape echo** in SuperCollider, then **chamber**, then the **Faust
   spring**. Returns come back as strips. High-pass the sends and returns.
4. **Master additions**: shared saturation in front, glue compression
   before the RMS ceiling. Do not reorder or stack the protective stages.
5. **Room tone** voice.
6. **Dub and Desk tabs** in the panel, with OSC for every control.
7. Eli dubs the record by hand on the speakers and says yes or no.

`engine/main.scd` is one file and will need splitting as this grows.

## How to test without ears, and without the speakers

`scripts/check-safety.py` measures the safety bus from the engine's output
ports (26 checks). It refuses to run while the speakers are linked. To run
it, or to try any engine change:

```
systemctl --user stop spacedub-engine spacedub-panel
SPACEDUB_SPEAKERS=0 scripts/run-engine.sh &      # nothing reaches the speakers
(cd panel && uv run python ../scripts/check-safety.py)
# kill that sclang and its scsynth, then:
systemctl --user start spacedub-engine spacedub-panel
```

Run it after any change to the master bus. For anything else, capture
outputs 3-4 the same way the script does and look at levels and spectra.
With the engine service running, any sound an agent starts goes to the
speakers: use the unlinked engine for experiments.

## Waiting on Eli

Nothing. Nice to have: the hardware knob positions typed into the Results
form on the Calibrate tab.

## Known gotchas

- **The subsonic filter is one 6th-order Butterworth split over three
  sections** (Qs 0.518, 1.932, 0.707). Don't add or stack sections: three
  identical ones cost 8 dB at D1.
- **`LeakDC` defaults to a corner near 38 Hz at 48 kHz.** Always pass a
  coefficient (0.9995 is about 4 Hz).
- **sclang has no operator precedence.** `a + b * c` is `(a + b) * c`.
- **Yield counts any running playback stream**, silent or not, other than
  this project, Easy Effects, the bass boost and event sounds. Confirmed
  with Spotify. Untested with a paused browser tab.
- **`sclang` listens for UDP on all interfaces.** Handlers drop anything
  not from 127.0.0.1. Register new handlers through the `on` helper.
- **The phone is iOS Chrome.** The page was only otherwise tested in desktop
  headless Chrome. Controls sit where they are used: Eli missed a slider
  that was on the other tab.
- **Scripts run from `panel/` write files there.** Keep scratch output out
  of the repo.
- **Deterministic randomness in `sclang`:** write a small self-contained
  generator. `sclang` integers are 32-bit, so keep the arithmetic inside
  that.
- **PortedPlugins is not packaged.** Build from source if its tape model is
  wanted.
