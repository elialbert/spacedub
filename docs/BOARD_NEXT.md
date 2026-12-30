# The board: what comes next

The board (`panel/static/board.js`; `spec.md`, "The board") shows every
control, every control can be played, and since 2026-12-29 it has the
life that is not a control moving: a meter on every strip, the steps of
the bar, lamps on the visitors, a picture of the sound, and exact marks
on the controls in the hand. `spec.md` says how each is made. This file
is what is left.

## First: run the SuperCollider side

The strip levels and `cond.hands` were added to `engine/desk.scd`,
`engine/main.scd` and `engine/conductor.scd` without being run: the dev
engine was in use. They compile. Before the live engine is restarted on
them, load them on the dev engine, start the band and check:

- `/sd/meter` reaches the panel with 32 numbers (six, then 26 levels),
  and the levels follow the strips (cut one: its level goes to nought).
- `/sd/cond` ends in the names of the controls in the hand, and the
  panel's `cond` message has `hands`.
- The engine's load is as it was: 26 `Amplitude` followers at audio rate
  and one `getn` of 26 values ten times a second are the whole cost.
- `scripts/check-safety.py` still passes (nothing in the signal path
  changed, but it is the check).

## What could be better in what was built

- **The steps are counted on the page** from when the bar's message
  arrives, so they wander by the network's delay and are wrong on the
  phone's stream. For exact steps the engines would send the time of the
  bar line (the browser version has the audio clock to count against),
  or a message a beat. A bar in triplets still shows sixteen steps.
- **The visitors' lamps read the conductor's words** (`cond.gestures`):
  a visitor is lit while its name is in the list. A list of what is
  active by name, apart from the words meant for reading, would not
  break when the words change. The Strike button has no lamp, since
  nothing says when the conductor strikes the spring.
- **The panel has no spectrum**, only the level over time. The stream's
  `<audio>` element through an `AnalyserNode` would give one a few
  seconds late, but an element joined to an `AudioContext` plays only
  through it, the stream is on another port over plain HTTP (so the
  analyser would be given silence and the stream muted), and the stream
  is how Eli listens on the phone: not worth the risk untried. The other
  way is for scsynth to send bands (an FFT and some 32 magnitudes in a
  `SendReply`), which is a real cost to measure first.
- **The strip meters are peaks, a tenth of a second at a time.** The
  browser engine sends the true peak of each tenth; SuperCollider sends
  a follower's value as it is when read, which can miss a short hit
  between two readings. A `Peak` reset on each reading would catch it.

## Added on 2026-12-29 (branch `worktree-wander-board`)

The dials' kinds (timetable, riddim, sound) in colour and in order; the
tempo with a BPM down, a BPM up and Pin; and "Say one now" and the strip's
name lit while a recording or a headline sounds. `spec.md`, "The board".
Left for later: the OUT meter reads nothing on "Phone only" (it is after
the output switch), which looks broken and could be dimmed or named
SPEAKERS.

## Still not on the board

- The echo-time pads (1/4, 1/8 dot and so on), tap tempo and the two
  halving buttons, in the Tape echo unit.
- The tape's transport and its place, as a small deck.
- Saving a preset, A/B and Totally random, in the presets' plate.
- The station's two presets and its mix.
- A closer view of one strip under the pointer: the strip's knobs are
  20 px at 1080p.

Calibrate stays off the board on purpose: it is behind a two-second
lock because its tones can go below the subsonic filter, and a dense
desk is the wrong place for it.
