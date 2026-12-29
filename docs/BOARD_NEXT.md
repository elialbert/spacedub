# The board: what comes next

The board (`panel/static/board.js`; `spec.md`, "The board") shows every
control and every control can be played. What it lacks is life that is
not a control moving: it cannot show which voices are sounding, or the
beat, or the sound itself. Eli asked for these first (2026-12-29).

Almost all of it needs the engines to report more than they do, in both
(`engine/` and `web/`), which is why none of it was done on the `board`
branch: that branch touched no engine code. The page and the board
already take whatever arrives; the work is in the reporting.

## How things reach the board now

Both pages get the same messages (the panel over its socket from
`panel/server.py`, the browser version from `web/app/bridge.js`):

- `meter`, ten times a second: `[speakers peak, stream peak, sub RMS,
  limiter gain, gate, tone frequency]`. SuperCollider: `SendReply` at
  `engine/main.scd:217`, passed on at `:493`. Browser:
  `sd_engine_meter` in `web/app/worklet.js:94`.
- `band` (bar, bars, tempo, name), `cond` (the conductor's numbers,
  sent once a bar by SuperCollider) and `now` (a line of text about the
  bar), as they change.
- `desk`, whenever parameters change.

The board reads the meters by wrapping the page's `meters()`, and the
rest from `st` five times a second in `tick()`.

## 1. A level on every strip

The biggest gap. The faders move but nothing shows what is playing: a
cut voice and a sounding one look the same apart from the lamp.

**What the engines send.** One number a strip, the peak after the fader
and the mute, in the order of `st.strips` (26 today), ten or more times
a second. The simplest form is a new message beside `meter`:

    { t: 'levels', v: [0.12, 0.0, 0.31, ...] }   // linear peak, a strip each

- SuperCollider: a `PeakFollower` or `Amplitude` on each strip's output
  in `engine/desk.scd`, gathered into one `SendReply` (26 values in one
  message, not 26 messages), handed on by `main.scd` and mapped in
  `panel/server.py` as `/sd/levels`. The cost at control rate is small,
  but measure it against the engine's budget.
- Browser: the strips are mixed in the Rust core; keep a peak for each
  over the block and give it out beside the six numbers of
  `sd_engine_meter` (a second call, or a longer array). `worklet.js`
  posts it and `bridge.js` emits it as `levels`.
- The fall is drawn on the page (a fast rise, a fall of about 300 ms),
  so the engines send plain peaks.

**What the board does with it.** A ladder of lamps beside each fader's
slot, green to amber to red, in the strip's own column: there is room
for one 5 px wide to the right of the slot. Nothing else moves. A strip
that is cut shows nothing, which is right.

**Worth having with it:** the three returns' levels are already strips
(`echo`, `spring`, `chamber`), so the returns light up when a throw
lands, which is the thing most worth seeing on a dub desk.

## 2. The beat

The board shows the bar of eight, which moves once every two to four
seconds. A lamp on the beat, and one on each sixteenth of the bar,
would make the desk look as if it is playing.

**Without the engines:** the page knows the tempo and is told when each
bar starts (`band` arrives a bar), so the board can run its own clock
from the last bar line. This is a guess between bar lines and it is
wrong on the phone stream, which runs seconds behind; on the browser
version and beside the speakers it would be near enough. A cheap first
version, and frontend only.

**With them:** a `beat` message on each beat (the bar and the beat in
it), or the engine's time of the next bar line in `band`, so the page
can count exactly. The browser version has the audio clock
(`AudioContext.currentTime`) to count against; the panel has nothing
better than the time the message arrives.

**Lamps for what is playing.** The visitors' buttons should light while
their visitor plays, the Strike button when the spring is struck by the
conductor, Build & drop through a build. The `now` line and
`cond.gestures` say some of this in words already (the board could
match the words, which is fragile); better is a short list of what is
active in `cond`, by name.

## 3. A picture of the sound

A third screen: a spectrum, or a scope, of the output.

- **Browser version:** frontend only. An `AnalyserNode` on the output
  in `bridge.js` (`SD.context()` is the `AudioContext`), read on each
  animation frame while the board is open. Draw 48 or 64 bands on a log
  scale as bars in the screen's green.
- **SuperCollider panel:** the page has no audio except the phone
  stream, which is late. Either the engine sends bands (an FFT on the
  server and 32 magnitudes in a `SendReply` ten to twenty times a
  second, which is a real cost) or the panel's page shows the spectrum
  only when the stream is on, from the `<audio>` element through an
  `AnalyserNode`, and says it is a few seconds behind. The second is
  free and may be enough.
- The sub matters most on this machine: give the bottom octaves (25 to
  160 Hz) more of the width than a plain log scale would.

Where it goes: the second screen has room to spare beside "hands on the
desk", or the two screens become three by taking width from the meters.

## 4. Which controls are in the hand

Built, as a guess: a white dot on a control the conductor was playing
that a hand took. The engines send only the count (`cond.overrides`),
so the board marks the controls touched last when the count goes up,
and SuperCollider sends the count once a bar, so the dot can be a bar
late and can land on the wrong one of two controls touched together.
A hand on the phone is not seen at all.

**To make it exact:** send the names. In `cond`, beside `overrides`, a
list of the keys (`engine/conductor.scd`, `sendCond`, which has the
`overrides` set; the Rust `cond.overrides` in `controller.rs`), and
send it when a hand takes a control, not only on the bar. The board
then replaces `took()` and the guessing with the list.

## 5. Smaller things, frontend only

- The echo-time pads (1/4, 1/8 dot and so on), tap tempo and the two
  halving buttons, in the Tape echo unit.
- The tape's transport and its place, as a small deck.
- Saving a preset, A/B and Totally random, in the presets' plate.
- The station's two presets and its mix.
- The output switch and the power button on the SuperCollider panel.
- A closer view of one strip under the pointer: the strip's knobs are
  20 px at 1080p.

Calibrate stays off the board on purpose: it is behind a two-second
lock because its tones can go below the subsonic filter, and a dense
desk is the wrong place for it.

## Order

1. The strip levels (both engines, then twenty lines on the board).
2. The beat, counted on the page first; the exact one when the engines
   are open anyway for 1.
3. The spectrum in the browser version, then on the panel from the
   stream.
4. The names of the controls in the hand, with 1 or 2, since it is the
   same message.
