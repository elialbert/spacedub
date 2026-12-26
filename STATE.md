# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

Milestone 0 is built and running as three systemd user services. **The
speakers are linked** (`link_speakers: true`, 2026-12-26, at Eli's word):
engine outputs 1-2 go straight to the hardware sink. The engine is silent
until a tone is started from the Calibrate tab, and starts at -40 dB.

- Panel: `http://<tailscale address>:8460/`
- Stream: `http://<tailscale address>:8461/stream.mp3`

The phone side is confirmed by Eli on an iPhone: stream, unlock, tones,
stop. He heard a 50 Hz tone on the speakers at the old limits and found it
quiet, so at his word the limits went up: speaker ceiling -6 dB, filtered
tone cap -10 dB. The bypass tone cap stays at -20 dB.

The engine now cancels out the system volume keys (reference 76%).
`scripts/check-safety.py` passes all 24 checks. It refuses to run while the
speakers are linked: stop the engine service and run a second engine with
`SPACEDUB_SPEAKERS=0`.

## Waiting on Eli

First calibration session done, 2026-12-26: see `config/calibration.yaml`.
Levels feel right at the current limits, the volume-key compensation works
by ear, and the sub audibly bleeds mids. Still open:

1. The sub's real floor and the port tuning. 39 Hz was the lowest tone he
   heard well, but the 35 Hz filter was in the path, so that is the filter,
   not the sub. Needs bypass on, quiet, a hand at the port. Until this is
   done `subsonic_hz` stays at 35.
2. Hardware knob positions, written into the Results form.
3. Pink noise to set the sub dial against the speakers.
4. Play a film with the engine running. Does the engine yield, and does the
   film sound right?

## Known gotchas

- **The safety filters are 36 dB/oct at 35 Hz in total**, which costs about
  8 dB at D1 (36.7 Hz). Bass roots get their level back when calibration
  moves `subsonic_hz` down, not before.
- **`LeakDC` defaults to a corner near 38 Hz at 48 kHz.** Always pass a
  coefficient (0.9995 is about 4 Hz).
- **Yield counts any running playback stream**, silent or not, other than
  this project, Easy Effects, the bass boost and event sounds. Untested
  against a real film or browser tab that is paused but open.
- **`sclang` listens for UDP on all interfaces.** Handlers drop anything
  not from 127.0.0.1.
- **Run `check-safety.py` with the panel stopped** and the speakers not
  linked. It refuses to run otherwise. Run it after any change to the
  master bus.
- **Deterministic randomness in `sclang`:** write a small self-contained
  generator. `sclang` integers are 32-bit, so keep the arithmetic inside
  that.
- **PortedPlugins is not packaged.** Build from source if its tape model is
  wanted at milestone 1.
- **The first sound through the speakers is the riskiest moment.** See the
  subwoofer rules in `AGENTS.md`.
