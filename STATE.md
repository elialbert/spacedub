# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

Milestone 0 is built and running as three systemd user services, **with the
speakers not linked** (`link_speakers: false` in `config/system.yaml`).
Nothing has been played through the speakers yet. The phone side works:

- Panel: `http://<tailscale address>:8460/`
- Stream: `http://<tailscale address>:8461/stream.mp3`

`scripts/check-safety.py` passes all 22 checks against the engine's output
ports: filters, caps, ceiling, limiter, Yield, watchdog.

Not yet tried on a real phone: the page and background stream playback. It
was checked with headless Chrome and a WebSocket client on the desktop.

## Waiting on Eli

1. Open the panel on the phone. Listen tab, "Phone only", then Calibrate,
   unlock, play a sine. Say whether the tone and the controls work.
2. Say when to link the speakers. Then an agent sets `link_speakers: true`,
   restarts the engine, and confirms the links. The engine is silent until a
   tone is started from the Calibrate tab, and starts at -40 dB.
3. Calibrate, at the desktop: ears, a hand at the port, the hardware knobs.
   Fill in the Results form and save. An agent commits
   `config/calibration.yaml` and sets `subsonic_hz` from it.
4. With a tone playing, press the system volume keys. Does the tone follow?
5. Play a film with the engine running. Does the engine yield, and does the
   film sound right?

## Milestone 0, what is left

- Steps 1, 3, 4, 5 and the Calibrate tab are done.
- Step 2: the stream links are live. The hardware links are written and
  wait on `link_speakers`.
- Step 6: calibration itself. Step 7: film and volume-key checks.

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
