# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

**Milestones 1 to 4 and the bonus list are built. Only milestone 1 has
been heard** (2026-12-26). Everything after it was built against
measurements, with no ears.

| # | What | Where | Heard? |
| --- | --- | --- | --- |
| 1 | Desk, echo, spring, chamber, Dub and Desk tabs | `engine/desk.scd`, `dsp/` | Yes: "fun", wants stronger effects. No formal yes yet. |
| 2 | Seven voices, a hand-written riddim | `engine/band.scd`, `riddim.scd`, `seq.scd` | No |
| 3 | Conductor, marks, rendering | `engine/conductor.scd`, `scripts/render.py` | No |
| 4 | Riddim generator, the day's clock, Hold and Skip | `engine/riddim.scd`, `clock.scd` | No |
| B | Bonus list: HTTPS and home-screen app, whole-show Start / Stop, the lean from the website's numbers, the record button, vocoded headlines | `panel/outside.py`, `news_tts.py`, `spec.md` section 16 | No |
| 5 | Voices 9 to 13, phaser, reveal gesture | not started | |

**Tuning to Eli's ear has started** (2026-12-26). After a few minutes of
the broadcast he asked for "crunchier, sparser, a lot slower, deeper, less
synth, less melodic". Each word is now a dial under "Character" on the
Listen tab (`spec.md` section 6), with defaults that are a first guess in
his direction. He heard them: "sounded really cool", but the bass was
only ever one sustained note and Less melodic did little. Two causes,
both fixed: the sparse rhythms left the dial nothing to change, and a
dial that did not change the tempo was not heard until the next riddim.
The bass got five styles, and he liked all five. He asked for more
variety, slow and constant, and no silence between riddims ("the eternal
flame in a synagogue"), then passed on a note of seven ideas to "code
in" (`spec.md` section 6, "The bass is the protagonist"). All built, none
heard: the bass as a clean body plus a character that morphs between
five personalities, notes with a life, a phrase that mutates and
remembers, a second bass, a Sub out gesture, and a plan driven by a model
of boredom. Dials added: Wander, Restless. Next: he listens. Things to
ask about: the character's level against the body (`growl` fader), how
loud the wash's runaway is, and whether changes come too often or too
seldom (Restless).

Recuts, versions and the time-of-day lean (milestone 5 in the spec) are
already in the clock and the conductor.

The bonus list was built to the readings in [`ANSWERS.md`](ANSWERS.md).
Eli decided one thing himself: recordings go through the desk and so onto
the phone stream too.

## Levels (2026-12-26)

Eli ran the speaker volume at -20 with the preamp gain turned up, and
heard hiss and little bass. Measured: the mix peaks at the limiter but
sits near -21 LUFS, so at -20 it reached the DAC about 28 dB under a
commercial record. The bass was a bare sine at 37 to 70 Hz. Built, not
heard: the Bass presence dial (`spec.md` section 6). Advice given: run
the speaker volume near its top and turn the preamp gain down to
suit. With the hiss gone that was too quiet, so he had the speaker volume
and the cancelling of the volume keys taken out: the main volume is the
volume now. Against Spotify at the same main volume the mix is still
about 7 dB quieter, because it is sparse. Next if he wants it: a denser
mix under the same peak.

## Bugs (2026-12-26)

Another agent wrote `BUGS.md` and `NEXT_STEPS.md`. Most of the bugs are
fixed: the status is at the top of `BUGS.md`. Not tried on the phone: the
hold buttons and the Record button's error handling. The panel now
refuses sockets and changes asked for by another site's page.

## Dials and next steps (2026-12-26)

Eli moved Less melodic from 74% to 29% and heard nothing change. He was
right: it gave the same bass line but for one note. It now does more
below its default. The other generator dials (Sparser, Restless) work the
same way, by moving the odds of single choices, and may be as hard to
hear: not looked into. A first batch from `NEXT_STEPS.md` is built and
unheard (its status is at the top of that file).

## Waiting on Eli

In this order. All from the Listen and Dub tabs.

1. **Open `https://<machine name>:8448/` on the phone and Add to Home
   Screen.** (`scripts/serve-https.sh` prints the address.) Does it load,
   does "Phone only" play, does Record ask for the microphone?
2. **Milestone 2.** Conductor off, start the band. It plays the
   hand-written riddim, dry and full. Worth nodding to on the sub? Every
   voice's sound and level is a guess: say which are wrong.
3. **Milestone 3.** Press START (band with the conductor on), leave it for
   half an hour. Use Mark when something is right or wrong.
4. **Milestone 4.** The broadcast now plays by default. Skip moves to the
   next riddim. Is any riddim a dud? Which Character dials are wrong?
5. **The bonus list, by ear.** Each has a switch under "From outside".
   - Record something. Is its echo too loud, too quiet, too often? (`mic`
     strip on the Desk tab; a piece about every 80 seconds.)
   - "Say one now": can the headline be made out at all, and should it
     be? (`news` strip; one every two or three minutes.)
   - The lean cannot be heard as such. Which way each number pushes is a
     guess (table in `spec.md` section 16): say if any should differ.
6. Is the sub amp's 150 Hz low-pass switched in? (`spec.md` section 15.)
7. Do the hold buttons feel reliable on the phone?

Choices made for him that he may want otherwise:

- **Recordings last 24 hours**, twelve at most.
- **Headlines are titles of today's articles and podcast episodes**, in a
  British male Kokoro voice (`news_voice` in `config/local.yaml`).
- **`ANSWERS.md` is committed**, and this repo is public. It names his
  other projects and says what his website's numbers are. He offered to
  make the repo private; nothing built here needs that.

## What is running

Three systemd user services: `spacedub-engine`, `spacedub-stream`,
`spacedub-panel`. The speakers are linked. The engine starts silent: band
stopped, tape stopped, room tone off.

- Panel: `https://<machine name>:8448/` (`tailscale serve`, set up once
  with `scripts/serve-https.sh`, survives reboots) and
  `http://<tailscale address>:8460/` (`tailscale ip -4`). Tabs at `/#dub`,
  `/#desk`, `/#cal`. The HTTPS name needs Tailscale's DNS on the phone;
  the plain address is the fallback, without the microphone.
- `config/local.yaml` (gitignored) says where the lean, the library tool
  and the Kokoro model are. Without it those three are off.
- The panel logs "lean:" with its numbers and "news: N lines", never a
  title.
- Stream: `http://<tailscale address>:8461/stream.mp3`
- Logs: `journalctl --user -u spacedub-engine -f`. The panel logs every
  button the phone presses, not slider moves.

**Before restarting the engine, read the panel log.** Eli may be using it,
and a restart stops the music. His dials
survive (`state/desk-last.yaml`); read that file to see where he left
them. An agent once stopped his calibration tone this way.

## How to work without ears, and without the speakers

There is a private engine for development. It runs beside the real one
under its own names and ports, and has no route to the speakers:

```
SPACEDUB_INSTANCE=dev scripts/run-engine.sh &
cd panel
SPACEDUB_INSTANCE=dev uv run python ../scripts/check-safety.py   # 28 checks
SPACEDUB_INSTANCE=dev uv run python ../scripts/render.py OUT.wav 60 +3600
SPACEDUB_INSTANCE=dev uv run python ../scripts/dev-capture.py 20 OUT.wav
SPACEDUB_INSTANCE=dev uv run --frozen python server.py           # panel on :8470
pkill -f "main.scd dev"; pkill -f "H spacedub_dev"               # stop it
```

- Its OSC port is 57151. `/sd/p name value` sets any desk control,
  `/sd/band play|stop|skip|hold`, `/sd/tape play|stop|seek`.
- `/sd/show start|stop`, `/sd/mic/play`, `/sd/news/play`.
- The dev panel has its own `recordings-dev/` and `state/lean-dev.json`.
  Delete them when done. To test the record button, post a file:
  `curl -X POST --data-binary @x.webm http://127.0.0.1:8470/api/record`.
  Headless Chrome with `--use-fake-device-for-media-stream
  --use-fake-ui-for-media-stream` records a test tone from the page.
- **Stop the dev panel before `check-safety.py`**: it tells the engine
  once a second that nothing is yielding, and the Yield check fails.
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
- **The engine has no volume.** The computer's main volume sets its level,
  as for any app (Eli's word, 2026-12-26). So Start is as loud as the
  main volume says: still never press it for him.
- The engine never starts making sound by itself. Keep it that way until
  Eli asks for a machine that plays on boot.

## Known gotchas

- **The Slower dial re-deals the day's timetable.** The music jumps when
  it moves, sometimes into an airlock (silence for up to 30 s: Skip).
  Sparser, Less melodic and the Bass buttons rewrite the riddim in place. Hold keeps the riddim it was given: let go and hold
  again to hear a new setting.
- **The room tone's hiss is at -70 dB and its crackle is off.** Eli heard
  both as faults. The sliders are on the Desk tab.
- **The Character defaults made the dry band 2 dB louder**, so
  `band_trim` went from -6 to -8 dB.
- **"Now playing" names the chapter's style**, which is wrong for a few
  blocks after an old phrase comes back from another chapter.
- **`check-safety.py` fails "ends silent" if run straight after a
  render**: the tails are still there. Run it on a fresh dev engine.
- **The band with the conductor peaks at the limiter (-1 dBFS)** on some
  generated riddims (seen in a capture, 2026-12-26). Not looked into.
- **The lean changes the day's keys, not its timetable.** Two listings of
  `/sd/dev/day` differ in key if `lean_on` or the day's colours differ.
- **Gesture scripts gained two kinds** (`recording`, `headline`) from a
  random generator of their own, so the older gestures did not move.
- **The vocoder's and the recordings' levels were set by measurement**
  against the dry band (-18 dB RMS): each about 10 dB under it.
- **A moved clock used to flood the server with notes** ("too many
  nodes"). The sequencer now starts again from now if it is more than a
  second behind.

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
