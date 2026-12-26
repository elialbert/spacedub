# STATE.md

State of play. Overwrite this file whenever the state changes, and keep it
short. History is in `git log`.

## Now

**Eli is listening and tuning by ear** (2026-12-26). The broadcast plays
on the speakers, he moves dials on the panel and says what he hears.
Milestones 1 to 4 and the bonus list are built (`spec.md`); milestone 5's
voices 9 to 13 and the reveal gesture are not started.

What he has said so far, newest first:

- **"We'll build all the others with on/off or faders so I can properly
  experiment."** This is the next job: see "Next" below.
- The dials "sound largely the same". He was right about Less melodic
  (fixed below its default). Sparser and Restless work the same way, by
  moving the odds of single choices, and have not been looked into.
- Hiss, then crackle: both were the room tone, both heard as faults. The
  hiss is at -70 dB and the crackle is off.
- "Definitely plenty loud now", after the speaker volume was taken out.
  The computer's main volume is the engine's volume.
- He could hardly hear the bass: it was a bare sine at 37 to 70 Hz. The
  Bass presence dial gives it harmonics. He has not said how it sounds.
- Earlier: "crunchier, sparser, a lot slower, deeper, less synth, less
  melodic" (the Character dials), liked all five bass styles, wants slow
  constant variety and no silence between riddims.

Built today and not yet commented on by him: Bass presence, the first
batch from `NEXT_STEPS.md` (listed at the top of that file), the bug
fixes (`BUGS.md`, status at the top), the hold-button and Record fixes
on the phone.

## Next: everything left in NEXT_STEPS.md, each behind a control

The plan, with a control name and a place in the code for every item, is
at the top of [`NEXT_STEPS.md`](NEXT_STEPS.md) ("Handoff"). The rules Eli
set and the ones that follow from today:

- **Every new behaviour has a switch or a fader on the panel, and at off
  or zero the music is exactly what it is today.** He wants to turn one
  thing on and hear what it does.
- **The first batch needs controls too.** It was built at fixed amounts
  before he asked for this. Only the echo's width has a fader.
- **Tell him what each control did to the notes or the sound in a
  render**, in numbers or a printed plan. A dial that changes nothing on
  the riddim playing is what made him doubt all of them.
- **Do not restart the engine while the show plays** unless he says so.
  The panel log's last `"show"` command says whether it is playing. A
  fault he reports can often be fixed at once without a restart:
  `/sd/p name value` to port 57141 sets a control on the live engine.

## Waiting on Eli

1. How does the bass sound with Bass presence? (Character, Listen tab.)
2. Do the hold buttons work on the phone now, and does the panel load
   over HTTPS? The panel checks who is asking since today
   (`same_origin` in `panel/server.py`): if the phone's page cannot
   connect, look there first.
3. Is the sub amp's 150 Hz low-pass switched in? It would take the top
   off the bass's new harmonics. (`spec.md` section 15.)
4. Anything in the first batch he likes or wants gone.

Choices made for him that he may want otherwise:

- **Recordings last 24 hours**, twelve at most.
- **Headlines are titles of today's articles and podcast episodes**, in a
  British male Kokoro voice (`news_voice` in `config/local.yaml`).
- **`ANSWERS.md` is committed**, and this repo is public.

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
