# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

**Read this first (2026-12-26, mid-morning).** Eli went out for a few hours
and asked the agent to carry on alone. Milestones 2 and 3 were built while
he was away and nothing in them has been heard: the band
(`engine/band.scd`), a hand-written riddim (`engine/riddim.scd`), the
sequencer (`engine/seq.scd`), the conductor (`engine/conductor.scd`), marks
and `scripts/render.py`. The band is stopped when the engine starts. The
rest of this file predates that and is being rewritten.

Develop on the private engine, which runs beside the real one and cannot
reach the speakers: `SPACEDUB_INSTANCE=dev scripts/run-engine.sh`, then
`SPACEDUB_INSTANCE=dev` in front of `check-safety.py`, `dev-capture.py`,
`render.py` and `server.py` (panel on port 8470).


**Milestone 1 is built and has not been heard** (2026-12-26). It is done
when dubbing a record by hand from the phone, on the speakers, sounds like
dub to Eli. Everything below "Waiting on Eli" is the next step.

Built: tape in (the reference track, as four demucs stems), strips, tape
echo, Faust spring, chamber, room tone, bus drive, glue compression, and
the Dub and Desk tabs. What each one is: `spec.md` section 5, "As built at
milestone 1". Every default is a first guess made without ears.

## Waiting on Eli

1. Open the panel, Dub tab. Press Play, raise the speaker volume.
2. Dub it: cut channels, hold the throws, strike the spring, hold Runaway,
   ride the sweep and the feedback.
3. Say what is wrong in plain words ("echo too bright", "spring sounds like
   a tin can", "throws too quiet"). Tune on the Desk tab, press Save
   tuning, and tell the agent to commit `config/desk.yaml`.
4. Yes or no on milestone 1.

Nice to have: the hardware knob positions in the Results form on Calibrate.

## What is running

Three systemd user services: `spacedub-engine`, `spacedub-stream`,
`spacedub-panel`. The speakers are linked. The engine starts silent: tape
stopped, room tone off, speaker volume -40 dB.

- Panel: `http://<tailscale address>:8460/` (`tailscale ip -4`), tabs at
  `/#dub`, `/#desk`
- Stream: `http://<tailscale address>:8461/stream.mp3`
- Logs: `journalctl --user -u spacedub-engine -f`. The panel logs every
  button the phone presses, not slider moves.

Restarting the engine service is safe at any time, but **check the panel
log first**: Eli may be in the middle of using it, and a restart drops his
speaker volume and his unsaved desk settings.

## Likely next work, after Eli's verdict

- Whatever he says about the sound. Expect the spring and the echo's tone
  to need the most work. The spring is a textbook model that nobody has
  listened to.
- Not built from `spec.md` section 5: phaser, kick-to-bass ducking,
  low-pass on the sends. From section 10: band meters, Mark.
- The tape's tempo is a parameter (`tape_bpm`, 145, measured). The echo
  time buttons use it.

## Settled at milestone 0

- Subsonic filter: 6th-order Butterworth at 35 Hz. Port tuning unknown, so
  never lower it. **Lowest bass root: D1 (36.7 Hz).**
- Speaker ceiling -6 dB, referenced to system volume 76%. Raising it is
  Eli's call.
- The engine cancels out the system volume keys.
- The sub audibly plays mids. A crossover is wanted eventually
  (`spec.md` section 15).
- Everything else: `config/calibration.yaml`.

## How to test without ears, and without the speakers

`scripts/check-safety.py` measures the safety bus from the engine's output
ports (32 checks, the last four with the desk driven as hard as it goes).
It refuses to run while the speakers are linked. To run it, or to try any
engine change:

```
systemctl --user stop spacedub-engine spacedub-panel
SPACEDUB_SPEAKERS=0 scripts/run-engine.sh &      # nothing reaches the speakers
(cd panel && uv run python ../scripts/check-safety.py)
# kill that sclang and its scsynth, then:
systemctl --user start spacedub-engine spacedub-panel
```

Run it after any change to the master bus or the desk's signal path. To
look at a sound: drive the unlinked engine over OSC (`/sd/p name value`,
`/sd/tape play`, `/sd/dev/in strip freq db`) and record with
`scripts/dev-capture.py`. The panel runs fine against an unlinked engine,
and headless Chrome can screenshot it.

## Known gotchas

- **The subsonic filter is one 6th-order Butterworth split over three
  sections** (Qs 0.518, 1.932, 0.707). Don't add or stack sections.
- **`LeakDC` defaults to a corner near 38 Hz at 48 kHz.** Always pass a
  coefficient (0.9995 is about 4 Hz).
- **sclang has no operator precedence.** `a + b * c` is `(a + b) * c`.
- **Sends are after the fader.** A strip with its fader down sends nothing
  unless its "sends before the fader" switch is on.
- **Saturation makes harmonics.** A loud 20 Hz tone through the bus drive
  comes out with 60 and 100 Hz in it, which the subsonic filter rightly
  passes. Measure filters with quiet tones.
- **A runaway from near silence is slow**: it grows a few dB per repeat.
- **`faust2supercollider` writes an empty class file** (it wants Ruby).
  `dsp/SdSpring.sc` is written by hand and must match the control order in
  the `.dsp`.
- **Captures start about 1.5 s before the links are made.** Line up
  measurements on a sync burst, not on wall-clock time.
- **Yield counts any running playback stream** other than this project,
  Easy Effects, the bass boost and event sounds. Untested with a paused
  browser tab.
- **`sclang` listens for UDP on all interfaces.** Handlers drop anything
  not from 127.0.0.1. Use the `on` helper (`onDesk` in `desk.scd`).
- **The phone is iOS Chrome.** The Dub and Desk tabs have only been seen in
  desktop headless Chrome. The hold buttons use pointer capture and are
  the part most likely to misbehave on the phone.
- **Scripts run from `panel/` write files there.** Keep scratch output out
  of the repo.
- **Deterministic randomness in `sclang`:** write a small self-contained
  generator, inside 32-bit integers.
- **PortedPlugins is not packaged.** Build from source if its tape model is
  wanted.
