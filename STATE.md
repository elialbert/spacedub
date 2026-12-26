# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

Nothing is built. The spec is agreed. **Next: milestone 0 (plumbing)**, see
`spec.md` section 13.

## Waiting on Eli

- Run the `apt` line in `spec.md` section 4.
- Be at the desktop for calibration (end of milestone 0). It needs his ears,
  his hand at the sub's port, and the hardware knobs.

## Milestone 0, in order

1. Confirm `sclang` runs headless (`QT_QPA_PLATFORM=offscreen`) and `scsynth`
   starts under `pw-jack` with 4 outputs at 48 kHz.
2. Connect outputs 1–2 straight to the hardware sink, bypassing Easy Effects
   and the bass boost. Outputs 3–4 go to a new virtual sink for the stream.
   Make these links by name and re-make them on restart.
3. Master safety bus and watchdog first, before any tone reaches the
   speakers: 35 Hz subsonic filter, low limiter ceiling, low start level.
4. Panel skeleton on the Tailscale address: output switch, speaker volume
   with the config-file ceiling, Yield.
5. Stream to the phone.
6. Calibrate tab behind its unlock. Then calibrate with Eli and fill in
   `config/calibration`.
7. Check a film with the engine running and yielding. Check what the system
   volume keys control.

## Known gotchas

- **ffmpeg serves one HTTP client at a time.** For more than one listener, or
  reconnects, the panel should relay ffmpeg's output to clients. MP3 is the
  simplest format for this.
- **Deterministic randomness in `sclang`:** write a small self-contained
  generator. `sclang` integers are 32-bit, so keep the arithmetic inside
  that.
- **PortedPlugins is not packaged.** Build from source if its tape model is
  wanted at milestone 1.
- **The first sound through the speakers is the riskiest moment.** See the
  subwoofer rules in `AGENTS.md`.
