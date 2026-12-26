# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

**Milestones 1 to 4 are built. Only milestone 1 has been heard**
(2026-12-26). Eli dubbed the reference record by hand and said it was fun
and that the effects could be stronger; the return levels were raised
after that. He then went out and asked the agent to carry on alone, so
milestones 2, 3 and 4 were built against measurements, with no ears:

| # | What | Where | Heard? |
| --- | --- | --- | --- |
| 1 | Desk, echo, spring, chamber, Dub and Desk tabs | `engine/desk.scd`, `dsp/` | Yes: "fun", wants stronger effects. No formal yes yet. |
| 2 | Seven voices, a hand-written riddim | `engine/band.scd`, `riddim.scd`, `seq.scd` | No |
| 3 | Conductor, marks, rendering | `engine/conductor.scd`, `scripts/render.py` | No |
| 4 | Riddim generator, the day's clock, Hold and Skip | `engine/riddim.scd`, `clock.scd` | No |
| 5 | Voices 9 to 13, phaser, reveal gesture | not started | |

Recuts, versions and the time-of-day lean (milestone 5 in the spec) are
already in the clock and the conductor.

## Waiting on Eli

In this order, each a yes or no. All from the Listen and Dub tabs.

1. **Milestone 2.** Listen tab: turn the conductor off, start the band.
   It plays the hand-written riddim, dry and full. Worth nodding to on
   the sub? Every voice's sound and level is a guess: say which are wrong.
2. **Milestone 3.** Conductor on, leave it for half an hour. Use Mark
   when something is right or wrong.
3. **Milestone 4.** Tap "Playing the hand-written riddim" to switch to the
   broadcast. Skip moves to the next riddim. Is any riddim a dud?
4. Is the sub amp's 150 Hz low-pass switched in? (`spec.md` section 15.)

## Eli's bonus list (asked for 2026-12-26, not started)

His words: "make the control panel permanent on the server, start/stop,
button to record audio that gets auto mixed in subtly, other random
inputs same as what my personal website uses, some library news inputs
that get vocoded in". Before building, ask him:

- **Permanent panel**: the panel is already a systemd user service that
  starts at login. Does he mean surviving a reboot without logging in
  (`loginctl enable-linger`, which he runs), a home-screen app, or a
  stable name in place of the Tailscale address?
- **Start/stop**: the band has Start/Stop on Listen and Dub. Does he mean
  one for the whole machine (services), or is that enough?
- **Record button**: record from the phone's microphone, presumably, into
  the desk's spare input, mixed in quietly by the conductor. This is the
  first recorded sound in the output: `spec.md` section 1 says none in
  version one, so change the spec in the same commit.
- **Random inputs "same as my personal website"**: find out what the site
  uses. Do not guess.
- **Library news, vocoded**: which library, which feed, and text to speech
  with what? A vocoder needs a carrier (the chord stab is the obvious one).

## What is running

Three systemd user services: `spacedub-engine`, `spacedub-stream`,
`spacedub-panel`. The speakers are linked. The engine starts silent: band
stopped, tape stopped, room tone off, speaker volume -40 dB.

- Panel: `http://<tailscale address>:8460/` (`tailscale ip -4`), tabs at
  `/#dub`, `/#desk`, `/#cal`
- Stream: `http://<tailscale address>:8461/stream.mp3`
- Logs: `journalctl --user -u spacedub-engine -f`. The panel logs every
  button the phone presses, not slider moves.

**Before restarting the engine, read the panel log.** Eli may be using it,
and a restart stops the music and drops his speaker volume and unsaved desk
settings. An agent once stopped his calibration tone this way.

## How to work without ears, and without the speakers

There is a private engine for development. It runs beside the real one
under its own names and ports, and has no route to the speakers:

```
SPACEDUB_INSTANCE=dev scripts/run-engine.sh &
cd panel
SPACEDUB_INSTANCE=dev uv run python ../scripts/check-safety.py   # 32 checks
SPACEDUB_INSTANCE=dev uv run python ../scripts/render.py OUT.wav 60 +3600
SPACEDUB_INSTANCE=dev uv run python ../scripts/dev-capture.py 20 OUT.wav
SPACEDUB_INSTANCE=dev uv run --frozen python server.py           # panel on :8470
pkill -f "main.scd dev"; pkill -f "H spacedub_dev"               # stop it
```

- Its OSC port is 57151. `/sd/p name value` sets any desk control,
  `/sd/band play|stop|skip|hold`, `/sd/tape play|stop|seek`.
- Development-only messages: `/sd/dev/goto bar`, `/sd/dev/clock seconds`,
  `/sd/dev/script` and `/sd/dev/day` (post the conductor's script and the
  day's riddims to the log), `/sd/dev/gen n`, `/sd/dev/in strip freq db`.
- Run `check-safety.py` after any change to the master bus or the desk's
  signal path, then restart the dev engine: the check moves its controls.
- `render.py` writes a spectrogram. Look at it: drops, throws and the
  wash-out are all visible.
- Headless Chrome can screenshot the dev panel:
  `google-chrome --headless=new --screenshot=x.png http://<addr>:8470/#dub`.
- Voice levels were set by comparing band spectra with the stems of the
  reference record in `reference/tape/`. That is the only yardstick so far.

## Settled

- Subsonic filter: 6th-order Butterworth at 35 Hz. Port tuning unknown, so
  never lower it. **Lowest bass note: D1 (36.7 Hz)**, read from
  `config/calibration.yaml` by the band and the generator.
- Speaker ceiling -6 dB, referenced to system volume 76%. Eli's call.
- The engine cancels out the system volume keys.
- The engine never starts making sound by itself. Keep it that way until
  Eli asks for a machine that plays on boot.

## Known gotchas

- **The subsonic filter is one 6th-order Butterworth split over three
  sections** (Qs 0.518, 1.932, 0.707). Don't add or stack sections.
- **`LeakDC` defaults to a corner near 38 Hz at 48 kHz.** Always pass a
  coefficient (0.9995 is about 4 Hz).
- **sclang has no operator precedence.** `a + b * c` is `(a + b) * c`.
- **sclang variable names start with a lower-case letter**, and an Event
  key named `generate` did not answer as a method. Call Event functions
  whose names might clash as `ev[\name].(nil, args)`.
- **The band and the tape both have a bass.** Tape stem strips are
  `tdrums`, `tbass`, `tvocals`, `tother`.
- **Sends are after the fader.** A strip with its fader down sends nothing
  unless its "sends before the fader" switch is on.
- **The effects need hot sends.** The music is 90% bass by energy and the
  sends are high-passed. Each effect has 12 dB of input gain for this.
- **The conductor's script depends on the hour**, so the same riddim gets
  a different script at night. Two listings made in different loops of
  the hand riddim will not match. That is intended.
- **Seeds must not be neighbours.** The random generator is linear:
  `seedMix` in `riddim.scd` breaks that up. Use it to derive seeds.
- **Saturation makes harmonics.** Measure filters with quiet tones.
- **`faust2supercollider` writes an empty class file** (it wants Ruby).
  `dsp/SdSpring.sc` is written by hand and must match the `.dsp`.
- **Captures start about 1.5 s before the links are made.**
  `render.py` trims it; in your own scripts, line up on a sync burst.
- **Rendering is in real time.** The spec asked for faster. That needs the
  engine rebuilt for SuperCollider's offline mode and has not been done.
- **The time zone is read once at engine start.** After a clock change the
  4:00 day boundary is an hour out until a restart.
- **Yield counts any running playback stream** other than this project,
  Easy Effects, the bass boost and event sounds.
- **`sclang` listens for UDP on all interfaces.** Handlers drop anything
  not from 127.0.0.1. Use the `on` helper, or `ctx[\onDesk]`.
- **The phone is iOS Chrome.** New tabs are only ever seen in desktop
  headless Chrome first. The panel log shows some hold buttons going on
  and off within 50 ms: possibly taps, possibly the hold flapping on iOS.
  Ask Eli whether holds feel reliable.
- **Scripts run from `panel/` write files there.** Keep scratch out of
  the repo.
- **`pkill -f "python server.py"` matches the real panel too.** Stop a dev
  panel by its PID.
